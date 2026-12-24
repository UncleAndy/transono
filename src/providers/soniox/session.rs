//! [`SonioxSession`] — composed Soniox STT-translation + TTS session.

use std::collections::VecDeque;

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::stream::BoxStream;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::audio::output::BoxSink;
use crate::audio::{
    Audio, AudioCodecs, AudioDecoder, AudioEncoder, EncodedAudio, Pipeline, Pipelines,
};
use crate::core::error::{CoreError, Result, TransportError};
use crate::core::session::Session;
use crate::core::session_event::SessionEvent;
use crate::core::transport::{Transport, TransportData};
use crate::core::{provider::ProviderSession, websocket::WebSocketTransport};
use crate::providers::soniox::{
    SonioxConfig, decode_stt_event, decode_tts_event, stt_start_request, tts_start_request,
    tts_text_request,
};
use tokio_tungstenite::tungstenite::Message;

const TTS_STREAM_ID: &str = "translation";

/// Live Soniox speech translation session (STT translation + TTS cascade).
///
/// Sends the STT start request on connect; input PCM16 is sent as binary
/// WebSocket frames. Final translated tokens are forwarded to a Soniox TTS
/// stream and returned as 24 kHz PCM16 base64 audio chunks.
pub struct SonioxSession {
    closed: bool,
    encoder: Option<Box<dyn AudioEncoder>>,
    decoder: Box<dyn AudioDecoder>,
    stt: WebSocketTransport,
    tts: WebSocketTransport,
    ready_rx: watch::Receiver<bool>,
    pending: VecDeque<SessionEvent>,
    config: SonioxConfig,
    tts_stream_active: bool,
}

struct SonioxSender {
    encoder: Box<dyn AudioEncoder>,
    writer_tx: mpsc::Sender<Message>,
}

impl SonioxSender {
    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        let pcm = audio.to_pcm()?;
        let encoded = self.encoder.encode(&pcm)?;
        let message = Message::Binary(encoded.bytes().clone());
        self.writer_tx
            .send(message)
            .await
            .map_err(|_| CoreError::Transport(TransportError::ConnectionClosed))?;
        Ok(())
    }
}

impl ProviderSession for SonioxSession {
    fn spawn(
        mut self,
        mut capture_stream: BoxStream<'static, Audio>,
        mut playback_sink: BoxSink<'static, Audio, CoreError>,
        pipelines: Pipelines,
        cancel: CancellationToken,
        event_tx: Option<mpsc::UnboundedSender<SessionEvent>>,
    ) -> JoinHandle<Result<Pipelines>> {
        tokio::spawn(async move {
            let stats = pipelines.stats.clone();
            let mut input_pipeline = pipelines.input;
            let mut output_pipeline = pipelines.output;

            let encoder = self
                .encoder
                .take()
                .ok_or_else(|| CoreError::Internal("encoder missing".to_string()))?;
            let mut sender = SonioxSender {
                encoder,
                writer_tx: self.stt.clone_sender(),
            };
            let mut ready_rx = self.ready_rx.clone();

            let cancel_input = cancel.clone();
            let input_task: JoinHandle<Result<Box<dyn Pipeline>>> = tokio::spawn(async move {
                while !*ready_rx.borrow() {
                    tokio::select! {
                        _ = cancel_input.cancelled() => return Ok(input_pipeline),
                        changed = ready_rx.changed() => {
                            if changed.is_err() {
                                return Ok(input_pipeline);
                            }
                        }
                    }
                }

                loop {
                    tokio::select! {
                        _ = cancel_input.cancelled() => break,
                        audio = capture_stream.next() => {
                            match audio {
                                Some(audio) => {
                                    let Some((audio, _)) = input_pipeline.process_stream(audio)? else {
                                        continue;
                                    };

                                    tokio::select! {
                                        _ = cancel_input.cancelled() => break,
                                        res = sender.send_audio(audio) => {
                                            if let Err(e) = res {
                                                eprintln!("Soniox send error: {}", e);
                                                break;
                                            }
                                        }
                                    }
                                }
                                None => break,
                            }
                        }
                    }
                }

                Ok(input_pipeline)
            });

            loop {
                tokio::select! {
                    _ = cancel.cancelled() => break,

                    event = self.next_event() => {
                        let event = match event {
                            Ok(e) => e,
                            Err(e) => {
                                if !cancel.is_cancelled() {
                                    eprintln!("Soniox transport error: {}", e);
                                }
                                break;
                            }
                        };

                        match event {
                            SessionEvent::SessionStarted(_) | SessionEvent::SessionConfigured(_) => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(event);
                                }
                            }
                            SessionEvent::Audio(audio) => {
                                let Some((audio, pipeline_duration)) = output_pipeline.process_stream(audio)? else {
                                    continue;
                                };

                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::Audio(audio.clone()));
                                }

                                let total_latency = audio.capture_timestamp().elapsed();
                                if total_latency > std::time::Duration::from_millis(500) {
                                    eprintln!(
                                        "High E2E latency: total={:?}, pipeline={:?}",
                                        total_latency,
                                        pipeline_duration
                                    );
                                }

                                tokio::select! {
                                    _ = cancel.cancelled() => break,
                                    res = playback_sink.send(audio) => {
                                        res.map_err(|e| CoreError::Internal(format!("playback sink error: {}", e)))?;
                                    }
                                }
                            }
                            SessionEvent::Text(delta) => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::Text(delta));
                                }
                            }
                            SessionEvent::InputText(delta) => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::InputText(delta));
                                }
                            }
                            SessionEvent::RequestStarted
                            | SessionEvent::RequestFinished => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(event);
                                }
                            }
                            SessionEvent::ResponseStarted => {
                                stats.set_output_active(true);
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::ResponseStarted);
                                }
                            }
                            SessionEvent::ResponseFinished => {
                                stats.set_output_active(false);
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::ResponseFinished);
                                }
                            }
                        }
                    }
                }
            }

            cancel.cancel();
            self.close().await?;

            let input_pipeline = input_task
                .await
                .map_err(|e| CoreError::Internal(format!("input task panicked: {}", e)))??;

            Ok(Pipelines {
                input: input_pipeline,
                output: output_pipeline,
                stats,
                pool: pipelines.pool,
            })
        })
    }
}

impl SonioxSession {
    /// Open STT and TTS WebSockets and send their start requests.
    ///
    /// # Errors
    ///
    /// Returns protocol/transport errors if either handshake or initial
    /// message fails, or codec errors for unsupported formats.
    pub async fn connect(config: &SonioxConfig) -> Result<Self> {
        let stt_request = config.request(&config.stt_endpoint)?;
        let tts_request = config.request(&config.tts_endpoint)?;
        let mut stt = WebSocketTransport::connect(stt_request).await?;
        let tts = WebSocketTransport::connect(tts_request).await?;
        let formats = config.audio_formats();

        let start = stt_start_request(config)?;
        stt.send(TransportData::Text(Bytes::from(start))).await?;

        let pending = VecDeque::from([SessionEvent::SessionStarted(
            "Soniox translation session started".to_string(),
        )]);

        Ok(Self {
            closed: false,
            encoder: Some(AudioCodecs::encoder(&formats.input)?),
            decoder: AudioCodecs::decoder(&formats.output)?,
            stt,
            tts,
            ready_rx: watch::channel(true).1,
            pending,
            config: config.clone(),
            tts_stream_active: false,
        })
    }

    fn map_audio(&mut self, data: &str) -> Result<SessionEvent> {
        let encoded = EncodedAudio::new(
            self.decoder.format().clone(),
            Bytes::copy_from_slice(data.as_bytes()),
        )?;
        let pcm = self.decoder.decode(&encoded)?;
        let audio = Audio::from_pcm(&pcm)?;
        Ok(SessionEvent::Audio(audio))
    }

    async fn send_tts_config(&mut self, config: &SonioxConfig) -> Result<()> {
        let json = tts_start_request(config, TTS_STREAM_ID)?;
        self.tts
            .send(TransportData::Text(Bytes::from(json)))
            .await?;
        self.tts_stream_active = true;
        Ok(())
    }

    async fn send_tts_chunk(&mut self, text: &str) -> Result<()> {
        let json = tts_text_request(text, TTS_STREAM_ID, false)?;
        self.tts
            .send(TransportData::Text(Bytes::from(json)))
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Session for SonioxSession {
    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }
        let encoder = self
            .encoder
            .as_mut()
            .ok_or_else(|| CoreError::Internal("encoder taken".to_string()))?;
        let pcm = audio.to_pcm()?;
        let encoded = encoder.encode(&pcm)?;
        self.stt
            .send(TransportData::Binary(encoded.bytes().clone()))
            .await
    }

    async fn next_event(&mut self) -> Result<SessionEvent> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }

        loop {
            if let Some(event) = self.pending.pop_front() {
                return Ok(event);
            }

            tokio::select! {
                data = self.stt.recv() => {
                    let data = data?;
                    let TransportData::Text(text) = data else {
                        continue;
                    };
                    let s = std::str::from_utf8(text.as_ref())
                        .map_err(|e| CoreError::Internal(e.to_string()))?;
                    let event = decode_stt_event(s)?;
                    if let Some(error) = event.error_summary() {
                        return Err(CoreError::Internal(error));
                    }
                    if event.finished {
                        self.pending.push_back(SessionEvent::ResponseFinished);
                    }
                    for token in event.tokens {
                        let is_translation = token.translation_status.as_deref() == Some("translation");
                        if !token.is_final || token.text.is_empty() {
                            continue;
                        }
                        if is_translation {
                            if !self.tts_stream_active {
                                let config = self.config.clone();
                                self.send_tts_config(&config).await?;
                            }
                            self.send_tts_chunk(&token.text).await?;
                            self.pending.push_back(SessionEvent::Text(token.text));
                        } else {
                            self.pending.push_back(SessionEvent::InputText(token.text));
                        }
                    }
                }
                data = self.tts.recv() => {
                    let data = data?;
                    let TransportData::Text(text) = data else {
                        continue;
                    };
                    let s = std::str::from_utf8(text.as_ref())
                        .map_err(|e| CoreError::Internal(e.to_string()))?;
                    let event = decode_tts_event(s)?;
                    if let Some(error) = event.error_summary() {
                        return Err(CoreError::Internal(error));
                    }
                    if let Some(audio) = event.audio.filter(|a| !a.is_empty()) {
                        let mapped = self.map_audio(&audio)?;
                        self.pending.push_back(mapped);
                    }
                    if event.audio_end {
                        self.pending.push_back(SessionEvent::ResponseFinished);
                    }
                    if event.terminated {
                        self.tts_stream_active = false;
                    }
                }
            }
        }
    }

    async fn close(&mut self) -> Result<()> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }
        self.closed = true;
        let _ = self.stt.send(TransportData::Text(Bytes::new())).await;
        let _ = self.stt.close().await;
        let _ = self.tts.close().await;
        Ok(())
    }
}

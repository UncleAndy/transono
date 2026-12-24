//! [`XaiSession`] — xAI Grok Voice Realtime translation session.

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
use crate::core::protocol::Protocol;
use crate::core::session::Session;
use crate::core::session_event::SessionEvent;
use crate::core::transport::{Transport, TransportData};
use crate::core::{provider::ProviderSession, websocket::WebSocketTransport};
use crate::providers::xai::{
    InputAudioAppend, SessionUpdateCommand, XaiCommand, XaiConfig, XaiProtocol, XaiServerEvent,
};
use tokio_tungstenite::tungstenite::{Message, Utf8Bytes};

/// Live xAI Grok Voice translation WebSocket session.
///
/// Sends `session.update` immediately after connecting; capture audio is held
/// until the server acknowledges with `session.updated` (or `session.created`).
pub struct XaiSession {
    closed: bool,
    encoder: Option<Box<dyn AudioEncoder>>,
    decoder: Box<dyn AudioDecoder>,
    transport: WebSocketTransport,
    protocol: XaiProtocol,
    ready_tx: watch::Sender<bool>,
    ready_rx: watch::Receiver<bool>,
    pending: VecDeque<SessionEvent>,
    last_input_transcript: String,
}

struct XaiSender {
    encoder: Box<dyn AudioEncoder>,
    writer_tx: mpsc::Sender<Message>,
    protocol: XaiProtocol,
}

impl XaiSender {
    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        let pcm = audio.to_pcm()?;
        let encoded = self.encoder.encode(&pcm)?;
        let command = XaiCommand::InputAudio(InputAudioAppend::new(encoded.bytes().clone()));
        let data = self.protocol.encode(&command)?;
        let message = match data {
            TransportData::Text(data) => {
                Message::Text(unsafe { Utf8Bytes::from_bytes_unchecked(data) })
            }
            TransportData::Binary(data) => Message::Binary(data),
        };

        self.writer_tx
            .send(message)
            .await
            .map_err(|_| CoreError::Transport(TransportError::ConnectionClosed))?;

        Ok(())
    }
}

impl ProviderSession for XaiSession {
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
            let mut sender = XaiSender {
                encoder,
                writer_tx: self.transport.clone_sender(),
                protocol: self.protocol.clone(),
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
                                                eprintln!("xAI send error: {}", e);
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
                                    eprintln!("xAI transport error: {}", e);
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

impl XaiSession {
    /// Open the Grok Realtime WebSocket and send `session.update`.
    ///
    /// # Errors
    ///
    /// Returns protocol/transport errors if the handshake or update send fails,
    /// or codec errors if the configured audio formats are unsupported.
    pub async fn connect(config: &XaiConfig) -> Result<Self> {
        let request = config.request()?;
        let mut transport = WebSocketTransport::connect(request).await?;
        let formats = config.audio_formats();
        let protocol = XaiProtocol;
        let (ready_tx, ready_rx) = watch::channel(false);

        let update = XaiCommand::SessionUpdate(SessionUpdateCommand::from_config(config));
        let data = protocol.encode(&update)?;
        transport.send(data).await?;

        Ok(Self {
            closed: false,
            encoder: Some(AudioCodecs::encoder(&formats.input)?),
            decoder: AudioCodecs::decoder(&formats.output)?,
            transport,
            protocol,
            ready_tx,
            ready_rx,
            pending: VecDeque::new(),
            last_input_transcript: String::new(),
        })
    }

    async fn send(&mut self, command: XaiCommand) -> Result<()> {
        let data = self.protocol.encode(&command)?;
        self.transport.send(data).await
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

    fn map_event(&mut self, event: XaiServerEvent) -> Result<Vec<SessionEvent>> {
        let mut events = Vec::new();

        match event.event_type.as_str() {
            "session.created" | "session.updated" => {
                if !*self.ready_rx.borrow() {
                    let _ = self.ready_tx.send(true);
                }
                events.push(SessionEvent::SessionStarted(
                    "xAI Grok Voice session configured".to_string(),
                ));
            }
            "response.output_audio.delta" => {
                if let Some(data) = event.delta.or(event.audio) {
                    if !data.is_empty() {
                        events.push(self.map_audio(&data)?);
                    }
                }
            }
            "response.output_audio_transcript.delta" | "response.output_text.delta" => {
                if let Some(text) = event.delta.filter(|text| !text.is_empty()) {
                    events.push(SessionEvent::Text(text));
                }
            }
            "conversation.item.input_audio_transcription.updated" => {
                let update = event.transcript.or(event.delta).unwrap_or_default();
                if !update.is_empty() {
                    let delta =
                        if let Some(prefix) = update.strip_prefix(&self.last_input_transcript) {
                            prefix.to_string()
                        } else {
                            update.clone()
                        };
                    self.last_input_transcript = update;
                    if !delta.is_empty() {
                        events.push(SessionEvent::InputText(delta));
                    }
                }
            }
            "response.created" => events.push(SessionEvent::ResponseStarted),
            "response.done" | "response.output_audio.done" => {
                events.push(SessionEvent::ResponseFinished);
            }
            "input_audio_buffer.speech_started" => events.push(SessionEvent::RequestStarted),
            "input_audio_buffer.speech_stopped" | "input_audio_buffer.committed" => {
                events.push(SessionEvent::RequestFinished);
            }
            "error" => {
                if let Some(error) = event.error {
                    return Err(CoreError::Internal(error.summary()));
                }
            }
            _ => {}
        }

        Ok(events)
    }
}

#[async_trait]
impl Session for XaiSession {
    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }
        if !*self.ready_rx.borrow() {
            return Err(CoreError::Internal(
                "xAI session is not configured".to_string(),
            ));
        }

        let encoder = self
            .encoder
            .as_mut()
            .ok_or_else(|| CoreError::Internal("encoder taken".to_string()))?;
        let pcm = audio.to_pcm()?;
        let encoded = encoder.encode(&pcm)?;

        self.send(XaiCommand::InputAudio(InputAudioAppend::new(
            encoded.bytes().clone(),
        )))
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

            let data = self.transport.recv().await?;
            let event = self.protocol.decode(data)?;
            let events = self.map_event(event)?;
            self.pending.extend(events);
        }
    }

    async fn close(&mut self) -> Result<()> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }

        self.closed = true;
        let _ = self.transport.close().await;
        Ok(())
    }
}

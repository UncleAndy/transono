//! [`SpeechmaticsSession`] — Speechmatics realtime translation session.

use std::collections::VecDeque;

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::stream::BoxStream;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::audio::output::BoxSink;
use crate::audio::{Audio, AudioCodecs, AudioEncoder, Pipeline, Pipelines};
use crate::core::error::{CoreError, Result, TransportError};
use crate::core::session::Session;
use crate::core::session_event::SessionEvent;
use crate::core::transport::{Transport, TransportData};
use crate::core::{provider::ProviderSession, websocket::WebSocketTransport};
use crate::providers::speechmatics::{
    SpeechmaticsConfig, decode_server_message, end_of_stream_request, start_recognition_request,
};
use tokio_tungstenite::tungstenite::Message;

/// Live Speechmatics realtime translation session.
///
/// Waits for `RecognitionStarted` before streaming binary PCM16 audio; emits
/// `InputText` for source transcripts and `Text` for translated results.
pub struct SpeechmaticsSession {
    closed: bool,
    encoder: Option<Box<dyn AudioEncoder>>,
    transport: WebSocketTransport,
    ready_tx: watch::Sender<bool>,
    ready_rx: watch::Receiver<bool>,
    pending: VecDeque<SessionEvent>,
}

struct SpeechmaticsSender {
    encoder: Box<dyn AudioEncoder>,
    writer_tx: mpsc::Sender<Message>,
}

impl SpeechmaticsSender {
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

impl ProviderSession for SpeechmaticsSession {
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
            let mut sender = SpeechmaticsSender {
                encoder,
                writer_tx: self.transport.clone_sender(),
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
                                                eprintln!("Speechmatics send error: {}", e);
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
                                    eprintln!("Speechmatics transport error: {}", e);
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
                            SessionEvent::RequestStarted | SessionEvent::RequestFinished => {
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

impl SpeechmaticsSession {
    /// Open the Speechmatics WebSocket and send `StartRecognition`.
    ///
    /// # Errors
    ///
    /// Returns protocol/transport errors on handshake/send failure, or codec
    /// errors for unsupported audio formats.
    pub async fn connect(config: &SpeechmaticsConfig) -> Result<Self> {
        let request = config.request()?;
        let mut transport = WebSocketTransport::connect(request).await?;
        let formats = config.audio_formats();
        let (ready_tx, ready_rx) = watch::channel(false);

        let start = start_recognition_request(config)?;
        transport
            .send(TransportData::Text(Bytes::from(start)))
            .await?;

        Ok(Self {
            closed: false,
            encoder: Some(AudioCodecs::encoder(&formats.input)?),
            transport,
            ready_tx,
            ready_rx,
            pending: VecDeque::new(),
        })
    }

    fn map_message(
        &mut self,
        message: crate::providers::speechmatics::SpeechmaticsMessage,
    ) -> Result<Vec<SessionEvent>> {
        let mut events = Vec::new();
        if let Some(error) = message.error_summary() {
            return Err(CoreError::Internal(error));
        }
        match message.message.as_str() {
            "RecognitionStarted" => {
                let _ = self.ready_tx.send(true);
                events.push(SessionEvent::SessionStarted(
                    "Speechmatics translation session started".to_string(),
                ));
            }
            "AddPartialTranscript" | "AddTranscript" => {
                let text = message.transcript_text();
                if !text.is_empty() {
                    events.push(SessionEvent::InputText(text));
                }
            }
            "AddPartialTranslation" | "AddTranslation" => {
                let text = message.translation_text();
                if !text.is_empty() {
                    events.push(SessionEvent::Text(text));
                }
            }
            "EndOfUtterance" => events.push(SessionEvent::RequestFinished),
            "EndOfTranscript" => events.push(SessionEvent::ResponseFinished),
            _ => {}
        }
        Ok(events)
    }
}

#[async_trait]
impl Session for SpeechmaticsSession {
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
        self.transport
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
            let data = self.transport.recv().await?;
            let TransportData::Text(text) = data else {
                continue;
            };
            let s = std::str::from_utf8(text.as_ref())
                .map_err(|e| CoreError::Internal(e.to_string()))?;
            let message = decode_server_message(s)?;
            let events = self.map_message(message)?;
            self.pending.extend(events);
        }
    }

    async fn close(&mut self) -> Result<()> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }
        self.closed = true;
        let _ = self
            .transport
            .send(TransportData::Text(Bytes::from_static(
                end_of_stream_request().as_bytes(),
            )))
            .await;
        let _ = self.transport.close().await;
        Ok(())
    }
}

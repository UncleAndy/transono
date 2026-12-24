//! [`AssemblyAiSession`] — AssemblyAI streaming translation session.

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
use crate::providers::assemblyai::{AssemblyAiConfig, decode_event};
use tokio_tungstenite::tungstenite::Message;

/// Live AssemblyAI streaming translation session.
///
/// Waits for `Begin` before streaming binary PCM16 audio; final `Turn` events
/// become `InputText`, and `LLMGatewayResponse` translations become `Text`.
pub struct AssemblyAiSession {
    closed: bool,
    encoder: Option<Box<dyn AudioEncoder>>,
    transport: WebSocketTransport,
    ready_tx: watch::Sender<bool>,
    ready_rx: watch::Receiver<bool>,
    pending: VecDeque<SessionEvent>,
}

struct AssemblyAiSender {
    encoder: Box<dyn AudioEncoder>,
    writer_tx: mpsc::Sender<Message>,
}

impl AssemblyAiSender {
    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        let pcm = audio.to_pcm()?;
        let encoded = self.encoder.encode(&pcm)?;
        self.writer_tx
            .send(Message::Binary(encoded.bytes().clone()))
            .await
            .map_err(|_| CoreError::Transport(TransportError::ConnectionClosed))?;
        Ok(())
    }
}

impl ProviderSession for AssemblyAiSession {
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
            let mut sender = AssemblyAiSender {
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
                                                eprintln!("AssemblyAI send error: {}", e);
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
                                    eprintln!("AssemblyAI transport error: {}", e);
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

impl AssemblyAiSession {
    /// Open the AssemblyAI streaming WebSocket.
    ///
    /// # Errors
    ///
    /// Returns protocol/transport errors on handshake failure, or codec errors
    /// for unsupported audio formats.
    pub async fn connect(config: &AssemblyAiConfig) -> Result<Self> {
        let request = config.request()?;
        let transport = WebSocketTransport::connect(request).await?;
        let formats = config.audio_formats();
        let (ready_tx, ready_rx) = watch::channel(false);

        Ok(Self {
            closed: false,
            encoder: Some(AudioCodecs::encoder(&formats.input)?),
            transport,
            ready_tx,
            ready_rx,
            pending: VecDeque::new(),
        })
    }

    fn map_event(
        &mut self,
        event: crate::providers::assemblyai::AssemblyAiEvent,
    ) -> Result<Vec<SessionEvent>> {
        let mut events = Vec::new();
        match event.event_type.as_str() {
            "Begin" => {
                let _ = self.ready_tx.send(true);
                events.push(SessionEvent::SessionStarted(
                    "AssemblyAI translation session started".to_string(),
                ));
            }
            "Turn" => {
                if event.end_of_turn {
                    if let Some(text) = event.transcript.filter(|text| !text.is_empty()) {
                        events.push(SessionEvent::InputText(text));
                    }
                }
            }
            "LLMGatewayResponse" => {
                if let Some(text) = event.translation_text() {
                    events.push(SessionEvent::Text(text));
                    events.push(SessionEvent::ResponseFinished);
                }
            }
            "Termination" => {
                events.push(SessionEvent::ResponseFinished);
            }
            "Error" => {
                return Err(CoreError::Internal(event.error_summary()));
            }
            _ => {}
        }
        Ok(events)
    }
}

#[async_trait]
impl Session for AssemblyAiSession {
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
            let event = decode_event(s)?;
            let events = self.map_event(event)?;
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
                br#"{"type":"Terminate"}"#,
            )))
            .await;
        let _ = self.transport.close().await;
        Ok(())
    }
}

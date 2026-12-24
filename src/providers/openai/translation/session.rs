//! [`TranslationSession`] — live OpenAI speech-translation WebSocket session.

use async_trait::async_trait;
use futures_util::stream::BoxStream;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::audio::output::BoxSink;
use crate::audio::{
    Audio, AudioCodecs, AudioDecoder, AudioEncoder, EncodedAudio, Pipeline, Pipelines,
};
use crate::core::error::CoreError;
use crate::core::protocol::Protocol;
use crate::core::session::Session;
use crate::core::session_event::SessionEvent;
use crate::core::transport::Transport;
use crate::core::{error::Result, provider::ProviderSession, websocket::WebSocketTransport};

use crate::providers::openai::translation::ProtocolCommand::SessionUpdate;
use crate::providers::openai::translation::{
    AudioConfig, AudioInputConfig, AudioOutputConfig, InputAudioTranscription, ProtocolEvent,
    SessionAudioBufferAppend, SessionConfig, TranslationProtocol, TranslationSessionUpdateEvent,
    commands::ProtocolCommand, config::OpenAITranslationConfig,
};

use crate::core::transport::TransportData;
use tokio_tungstenite::tungstenite::{Message, Utf8Bytes};

/// Live OpenAI speech-translation WebSocket session.
///
/// Implements [`ProviderSession`] for line-level capture→playback bridging and
/// [`Session`] for lower-level push/pull use. After [`Self::connect`], the first
/// server `session.created` triggers a `session.update` with target language and
/// optional input transcription from [`OpenAITranslationConfig`].
///
/// This is the session type used by the `transono` binary for realtime speech
/// translation lines.
pub struct TranslationSession {
    closed: bool,

    encoder: Option<Box<dyn AudioEncoder>>,
    decoder: Box<dyn AudioDecoder>,

    transport: WebSocketTransport,
    protocol: TranslationProtocol,

    config: OpenAITranslationConfig,
}

struct TranslationSender {
    encoder: Box<dyn AudioEncoder>,
    writer_tx: mpsc::Sender<Message>,
    protocol: TranslationProtocol,
}

impl TranslationSender {
    async fn send(&mut self, command: ProtocolCommand) -> Result<()> {
        let data = self.protocol.encode(&command)?;
        let message = match data {
            TransportData::Text(data) => {
                Message::Text(unsafe { Utf8Bytes::from_bytes_unchecked(data) })
            }
            TransportData::Binary(data) => Message::Binary(data),
        };
        self.writer_tx.send(message).await.map_err(|_| {
            CoreError::Transport(crate::core::error::TransportError::ConnectionClosed)
        })?;
        Ok(())
    }

    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        let pcm = audio.to_pcm()?;
        let encoded = self.encoder.encode(&pcm)?;

        self.send(ProtocolCommand::SessionInputAudioBufferAppend(
            SessionAudioBufferAppend {
                event_type: "session.input_audio_buffer.append",
                audio: encoded.bytes().clone(),
            },
        ))
        .await?;

        Ok(())
    }
}

impl ProviderSession for TranslationSession {
    fn spawn(
        mut self,
        mut capture_stream: BoxStream<'static, Audio>,
        mut playback_sink: BoxSink<'static, Audio, CoreError>,
        pipelines: Pipelines,
        cancel: CancellationToken,
        event_tx: Option<mpsc::UnboundedSender<SessionEvent>>,
    ) -> JoinHandle<Result<Pipelines>> {
        tokio::spawn(async move {
            // Split pipelines so input/output can run on separate tasks.
            let stats = pipelines.stats.clone();
            let mut input_pipeline = pipelines.input;
            let mut output_pipeline = pipelines.output;

            // Build the sender used by the capture (input) task.
            let mut sender = TranslationSender {
                encoder: self.encoder.take().expect("encoder missing"),
                writer_tx: self.transport.clone_sender(),
                protocol: self.protocol.clone(),
            };

            let cancel_input = cancel.clone();
            let input_task: JoinHandle<Result<Box<dyn Pipeline>>> = tokio::spawn(async move {
                loop {
                    tokio::select! {
                        _ = cancel_input.cancelled() => break,
                        audio = capture_stream.next() => {
                            match audio {
                                Some(audio) => {
                                    let Some((audio, _)) = input_pipeline.process_stream(audio)? else {
                                        // Pipeline not ready yet — keep polling.
                                        continue;
                                    };

                                    // Send encoded audio directly from the input task.
                                    tokio::select! {
                                        _ = cancel_input.cancelled() => break,
                                        res = sender.send_audio(audio) => {
                                            if let Err(e) = res {
                                                eprintln!("Error sending audio: {}", e);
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
                    _ = cancel.cancelled() => {
                        break;
                    }

                    event = self.next_event() => {
                        let event = match event {
                            Ok(e) => e,
                            Err(e) => {
                                if !cancel.is_cancelled() {
                                    eprintln!("Transport error: {}", e);
                                }
                                break;
                            }
                        };
                        match event {
                            SessionEvent::SessionStarted(_) => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::SessionStarted("Translation session started".to_string()));
                                }
                                // Send session config via `session.update`.
                                // `input_audio_transcription` enables source-language ASR
                                // alongside translated audio/transcript:
                                //   "transcription": { "model": "whisper-1" }
                                self.send(SessionUpdate(
                                    TranslationSessionUpdateEvent {
                                        event_type: "session.update",
                                        session: SessionConfig {
                                            audio: AudioConfig {
                                                input: Some(
                                                    AudioInputConfig {
                                                        format: None,
                                                        input_audio_transcription: Some(InputAudioTranscription {
                                                            model: "whisper-1".to_string(),
                                                        }),
                                                    }
                                                ),
                                                output: AudioOutputConfig {
                                                    format: None,
                                                    language: self.config.lang.clone(),
                                                },
                                            },
                                        },
                                    },
                                )).await?;
                            }
                            SessionEvent::SessionConfigured(_) => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::SessionConfigured("Translation session configured".to_string()));
                                }
                            }
                            SessionEvent::Audio(audio) => {
                                let Some((audio, pipeline_duration)) = output_pipeline.process_stream(audio)? else {
                                    continue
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

                            SessionEvent::RequestStarted => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::RequestStarted);
                                }
                            }

                            SessionEvent::RequestFinished => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::RequestFinished);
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
                            SessionEvent::InputText( delta ) => {
                                if let Some(tx) = &event_tx {
                                    let _ = tx.send(SessionEvent::InputText(delta));
                                }
                            }
                        }
                    }
                }
            }

            self.close().await?;

            // Reassemble pipelines after the input task finishes.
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

impl TranslationSession {
    /// Open a Translation WebSocket and prepare PCM encode/decode for the config formats.
    ///
    /// # Errors
    ///
    /// Returns protocol errors if the handshake request cannot be built, transport
    /// errors if the WebSocket connect fails, or codec errors if encoder/decoder
    /// construction fails for [`OpenAITranslationConfig::audio_formats`].
    pub async fn connect(config: &OpenAITranslationConfig) -> Result<Self> {
        let request = config.request()?;

        let transport = WebSocketTransport::connect(request).await?;

        let formats = config.audio_formats();

        Ok(Self {
            closed: false,
            transport,
            protocol: TranslationProtocol::new(),
            encoder: Some(AudioCodecs::encoder(&formats.input)?),
            decoder: AudioCodecs::decoder(&formats.output)?,
            config: config.clone(),
        })
    }

    async fn send(&mut self, command: ProtocolCommand) -> Result<()> {
        let data = self.protocol.encode(&command)?;

        self.transport.send(data).await
    }

    fn map_audio(&mut self, delta: String) -> Result<SessionEvent> {
        let encoded = EncodedAudio::new(self.decoder.format().clone(), delta.into_bytes().into())?;

        let pcm = self.decoder.decode(&encoded)?;

        let audio = Audio::from_pcm(&pcm)?;

        Ok(SessionEvent::Audio(audio))
    }

    fn map_event(&mut self, event: ProtocolEvent) -> Result<Option<SessionEvent>> {
        match event {
            ProtocolEvent::SessionCreated { .. } => Ok(Some(SessionEvent::SessionStarted(
                "Translation session created".to_string(),
            ))),
            ProtocolEvent::SessionUpdated { .. } => Ok(Some(SessionEvent::SessionConfigured(
                "Translation session configured".to_string(),
            ))),
            ProtocolEvent::SessionOutputAudioDelta { delta } => Ok(Some(self.map_audio(delta)?)),
            ProtocolEvent::SessionOutputTranscriptDelta { delta } => {
                Ok(Some(SessionEvent::Text(delta)))
            }
            ProtocolEvent::SessionInputTranscriptDelta { delta } => {
                Ok(Some(SessionEvent::InputText(delta)))
            }
            ProtocolEvent::Error { error, .. } => {
                eprintln!("Error: {}", error);
                Err(CoreError::Internal(error.summary()))
            }
            ProtocolEvent::Unknown => Ok(None),
        }
    }
}

#[async_trait]
impl Session for TranslationSession {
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

        self.send(ProtocolCommand::SessionInputAudioBufferAppend(
            SessionAudioBufferAppend {
                event_type: "session.input_audio_buffer.append",
                audio: encoded.bytes().clone(),
            },
        ))
        .await?;

        Ok(())
    }

    async fn next_event(&mut self) -> Result<SessionEvent> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }

        loop {
            let data = self.transport.recv().await?;

            let event = self.protocol.decode(data.clone())?;

            if let Some(event) = self.map_event(event)? {
                return Ok(event);
            }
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

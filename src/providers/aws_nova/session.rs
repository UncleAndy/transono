//! [`AwsNovaSession`] — Nova Sonic HTTP/2 bidirectional event-stream session.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::stream::BoxStream;
use futures_util::{SinkExt, StreamExt};
use h2::RecvStream as H2RecvStream;
use http::Request;
use rustls::pki_types::ServerName;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio_rustls::TlsConnector;
use tokio_util::sync::CancellationToken;

use crate::audio::output::BoxSink;
use crate::audio::{
    Audio, AudioCodecs, AudioDecoder, AudioEncoder, EncodedAudio, Pipeline, Pipelines,
};
use crate::core::error::{CoreError, ProtocolError, Result, TransportError};
use crate::core::provider::ProviderSession;
use crate::core::session::Session;
use crate::core::session_event::SessionEvent;
use crate::providers::aws_nova::eventstream::{
    decode_message, decode_response_chunk, encode_inner_event,
};
use crate::providers::aws_nova::protocol::{
    audio_content_start_event, audio_input_event, content_end_event, decode_event,
    event_error_summary, extract_audio_output, extract_text_output, is_completion_end,
    is_content_end, is_session_end, prompt_end_event, prompt_start_event, session_end_event,
    session_start_event, system_content_start_event, text_input_event,
};
use crate::providers::aws_nova::sigv4::{encode_path, sign_bedrock_request};
use crate::providers::aws_nova::{
    AwsNovaConfig, eventstream::NovaEventSigner, eventstream::SharedNovaSigner,
};

const PROMPT_NAME: &str = "transono";
const SYSTEM_CONTENT_NAME: &str = "system-prompt";
const AUDIO_CONTENT_NAME: &str = "audio-input";

enum NovaOutbound {
    Frame(Bytes),
    End,
}

enum NovaInbound {
    Data(Bytes),
    Error(CoreError),
}

struct NovaTransport {
    writer_tx: mpsc::Sender<NovaOutbound>,
    reader_rx: mpsc::Receiver<NovaInbound>,
    signer: SharedNovaSigner,
}

impl NovaTransport {
    async fn connect(config: &AwsNovaConfig) -> Result<Self> {
        let host = config.host();
        let raw_path = format!(
            "/model/{}/invoke-with-bidirectional-stream",
            config.model_id
        );
        let encoded_path = encode_path(&raw_path);
        let (authorization, amz_date, request_signature) = sign_bedrock_request(
            &host,
            &raw_path,
            &config.region,
            &config.access_key,
            &config.secret_access_key,
            config.session_token.as_deref(),
        );

        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let mut tls_config = rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        tls_config.alpn_protocols = vec![b"h2".to_vec()];
        let connector = TlsConnector::from(Arc::new(tls_config));
        let server_name = ServerName::try_from(host.clone())
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        let tcp = TcpStream::connect((host.as_str(), 443))
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        let tls = connector
            .connect(server_name, tcp)
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        let (mut h2_client, connection) = h2::client::handshake(tls)
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        tokio::spawn(async move {
            let _ = connection.await;
        });

        let uri = format!("https://{host}{encoded_path}");
        let mut builder = Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/vnd.amazon.eventstream")
            .header("host", host.as_str())
            .header("x-amz-content-sha256", "STREAMING-AWS4-HMAC-SHA256-EVENTS")
            .header("x-amz-date", amz_date)
            .header("authorization", authorization);
        if let Some(token) = &config.session_token {
            builder = builder.header("x-amz-security-token", token.as_str());
        }
        let request = builder
            .body(())
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        let (response_future, mut send_stream) = h2_client
            .send_request(request, false)
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;

        let (writer_tx, mut writer_rx) = mpsc::channel::<NovaOutbound>(256);
        tokio::spawn(async move {
            while let Some(outbound) = writer_rx.recv().await {
                match outbound {
                    NovaOutbound::Frame(frame) => {
                        send_stream.reserve_capacity(frame.len());
                        let _ = std::future::poll_fn(|cx| send_stream.poll_capacity(cx)).await;
                        if send_stream.send_data(frame, false).is_err() {
                            break;
                        }
                    }
                    NovaOutbound::End => {
                        let _ = send_stream.send_data(Bytes::new(), true);
                        break;
                    }
                }
            }
        });

        let (reader_tx, reader_rx) = mpsc::channel::<NovaInbound>(64);
        tokio::spawn(async move {
            let response = match response_future.await {
                Ok(response) => response,
                Err(e) => {
                    let _ = reader_tx
                        .send(NovaInbound::Error(CoreError::Protocol(
                            ProtocolError::Other(e.to_string()),
                        )))
                        .await;
                    return;
                }
            };
            if !response.status().is_success() {
                let mut body: H2RecvStream = response.into_body();
                let mut error_bytes = Vec::new();
                while let Some(chunk) = body.data().await {
                    if let Ok(data) = chunk {
                        error_bytes.extend_from_slice(&data);
                        if error_bytes.len() > 4096 {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&error_bytes).to_string();
                let _ = reader_tx
                    .send(NovaInbound::Error(CoreError::Internal(format!(
                        "AWS Nova HTTP error: {}",
                        text
                    ))))
                    .await;
                return;
            }
            let mut body: H2RecvStream = response.into_body();
            let mut buffer = Vec::new();
            while let Some(chunk) = body.data().await {
                let data = match chunk {
                    Ok(data) => data,
                    Err(e) => {
                        let _ = reader_tx
                            .send(NovaInbound::Error(CoreError::Protocol(
                                ProtocolError::Other(e.to_string()),
                            )))
                            .await;
                        return;
                    }
                };
                buffer.extend_from_slice(&data);
                loop {
                    match decode_message(&buffer) {
                        Ok(Some((message, consumed))) => {
                            buffer.drain(..consumed);
                            match decode_response_chunk(&message) {
                                Ok(Some(inner)) => {
                                    if reader_tx
                                        .send(NovaInbound::Data(Bytes::from(inner)))
                                        .await
                                        .is_err()
                                    {
                                        return;
                                    }
                                }
                                Ok(None) => {}
                                Err(e) => {
                                    let _ = reader_tx.send(NovaInbound::Error(e)).await;
                                    return;
                                }
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            let _ = reader_tx.send(NovaInbound::Error(e)).await;
                            return;
                        }
                    }
                }
            }
        });

        let signer = Arc::new(Mutex::new(NovaEventSigner::new(
            &request_signature,
            &config.secret_access_key,
            &config.region,
        )));

        Ok(Self {
            writer_tx,
            reader_rx,
            signer,
        })
    }

    async fn send_json(&self, json: &str) -> Result<()> {
        let inner = encode_inner_event(json.as_bytes());
        let frame = self
            .signer
            .lock()
            .map_err(|_| CoreError::Internal("signer lock poisoned".to_string()))?
            .sign_event(&inner);
        self.writer_tx
            .send(NovaOutbound::Frame(frame))
            .await
            .map_err(|_| CoreError::Transport(TransportError::ConnectionClosed))?;
        Ok(())
    }

    fn signer_clone(&self) -> SharedNovaSigner {
        Arc::clone(&self.signer)
    }

    fn writer_clone(&self) -> mpsc::Sender<NovaOutbound> {
        self.writer_tx.clone()
    }

    async fn recv_inner(&mut self) -> Result<Bytes> {
        match self.reader_rx.recv().await {
            Some(NovaInbound::Data(bytes)) => Ok(bytes),
            Some(NovaInbound::Error(error)) => Err(error),
            None => Err(CoreError::Transport(TransportError::ConnectionClosed)),
        }
    }

    async fn close(&self) -> Result<()> {
        let _ = self.send_json(&prompt_end_event(PROMPT_NAME)).await;
        let _ = self.send_json(&session_end_event()).await;
        let empty = self
            .signer
            .lock()
            .map_err(|_| CoreError::Internal("signer lock poisoned".to_string()))?
            .sign_empty();
        let _ = self.writer_tx.send(NovaOutbound::Frame(empty)).await;
        let _ = self.writer_tx.send(NovaOutbound::End).await;
        Ok(())
    }
}

struct NovaSender {
    encoder: Box<dyn AudioEncoder>,
    writer_tx: mpsc::Sender<NovaOutbound>,
    signer: SharedNovaSigner,
}

impl NovaSender {
    async fn send_audio(&mut self, audio: Audio) -> Result<()> {
        let pcm = audio.to_pcm()?;
        let encoded = self.encoder.encode(&pcm)?;
        let base64 = encoded
            .as_str()
            .map_err(|e| CoreError::Internal(e.to_string()))?;
        let json = audio_input_event(PROMPT_NAME, AUDIO_CONTENT_NAME, base64);
        let inner = encode_inner_event(json.as_bytes());
        let frame = self
            .signer
            .lock()
            .map_err(|_| CoreError::Internal("signer lock poisoned".to_string()))?
            .sign_event(&inner);
        self.writer_tx
            .send(NovaOutbound::Frame(frame))
            .await
            .map_err(|_| CoreError::Transport(TransportError::ConnectionClosed))?;
        Ok(())
    }
}

/// Live AWS Nova Sonic speech-to-speech session.
pub struct AwsNovaSession {
    closed: bool,
    encoder: Option<Box<dyn AudioEncoder>>,
    decoder: Box<dyn AudioDecoder>,
    transport: NovaTransport,
    ready_rx: watch::Receiver<bool>,
    pending: VecDeque<SessionEvent>,
}

impl ProviderSession for AwsNovaSession {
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
            let mut sender = NovaSender {
                encoder,
                writer_tx: self.transport.writer_clone(),
                signer: self.transport.signer_clone(),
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
                                                eprintln!("AWS Nova send error: {}", e);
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
                                    eprintln!("AWS Nova transport error: {}", e);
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

impl AwsNovaSession {
    /// Open the HTTP/2 bidirectional stream and send the initial Nova events.
    ///
    /// # Errors
    ///
    /// Returns protocol/transport errors on TLS, HTTP/2, or initial send
    /// failure, or codec errors for unsupported audio formats.
    pub async fn connect(config: &AwsNovaConfig) -> Result<Self> {
        let transport = NovaTransport::connect(config).await?;
        let formats = config.audio_formats();
        let encoder = AudioCodecs::encoder(&formats.input)?;
        let decoder = AudioCodecs::decoder(&formats.output)?;

        transport.send_json(&session_start_event()).await?;
        transport
            .send_json(&prompt_start_event(config, PROMPT_NAME))
            .await?;
        transport
            .send_json(&system_content_start_event(
                PROMPT_NAME,
                SYSTEM_CONTENT_NAME,
            ))
            .await?;
        transport
            .send_json(&text_input_event(
                PROMPT_NAME,
                SYSTEM_CONTENT_NAME,
                &config.effective_instructions(),
            ))
            .await?;
        transport
            .send_json(&content_end_event(PROMPT_NAME, SYSTEM_CONTENT_NAME))
            .await?;
        transport
            .send_json(&audio_content_start_event(
                PROMPT_NAME,
                AUDIO_CONTENT_NAME,
                config.input_sample_rate,
            ))
            .await?;

        let pending = VecDeque::from([SessionEvent::SessionStarted(
            "AWS Nova Sonic session started".to_string(),
        )]);

        Ok(Self {
            closed: false,
            encoder: Some(encoder),
            decoder,
            transport,
            ready_rx: watch::channel(true).1,
            pending,
        })
    }

    fn map_audio(&mut self, base64_audio: &str) -> Result<SessionEvent> {
        let encoded = EncodedAudio::new(
            self.decoder.format().clone(),
            Bytes::copy_from_slice(base64_audio.as_bytes()),
        )?;
        let pcm = self.decoder.decode(&encoded)?;
        let audio = Audio::from_pcm(&pcm)?;
        Ok(SessionEvent::Audio(audio))
    }

    fn map_event(&mut self, bytes: &[u8]) -> Result<Vec<SessionEvent>> {
        let event = decode_event(bytes)?;
        let mut events = Vec::new();
        if let Some(error) = event_error_summary(&event) {
            return Err(CoreError::Internal(error));
        }
        if let Some(audio) = extract_audio_output(&event) {
            if !audio.is_empty() {
                events.push(self.map_audio(audio)?);
            }
        }
        if let Some((role, content)) = extract_text_output(&event) {
            if !content.is_empty() && content != "{ \"interrupted\" : true }" {
                if role == "USER" {
                    events.push(SessionEvent::InputText(content));
                } else {
                    events.push(SessionEvent::Text(content));
                }
            } else if content == "{ \"interrupted\" : true }" {
                events.push(SessionEvent::ResponseFinished);
            }
        }
        if is_completion_end(&event) || is_content_end(&event) {
            events.push(SessionEvent::ResponseFinished);
        }
        if is_session_end(&event) {
            events.push(SessionEvent::ResponseFinished);
        }
        Ok(events)
    }
}

#[async_trait]
impl Session for AwsNovaSession {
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
        let base64 = encoded
            .as_str()
            .map_err(|e| CoreError::Internal(e.to_string()))?;
        let json = audio_input_event(PROMPT_NAME, AUDIO_CONTENT_NAME, base64);
        self.transport.send_json(&json).await
    }

    async fn next_event(&mut self) -> Result<SessionEvent> {
        if self.closed {
            return Err(CoreError::Internal("session closed".to_string()));
        }
        loop {
            if let Some(event) = self.pending.pop_front() {
                return Ok(event);
            }
            let bytes = self.transport.recv_inner().await?;
            let events = self.map_event(&bytes)?;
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

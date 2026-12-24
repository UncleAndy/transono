//! Connection config and HTTP session initiation for Gladia Live.

use std::env;
use std::sync::Arc;

use bytes::Bytes;
use http::Uri;
use serde::{Deserialize, Serialize};
use symphonia::core::audio::{AudioSpec, Channels, Position};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use crate::audio::{
    AudioCodec, AudioContainer, BinaryEncoding, EncodedAudioFormat, Endianness, PcmFormat,
};
use crate::core::error::{CoreError, ProtocolError, Result};
use crate::core::provider::AudioFormats;

/// Connection and session-init defaults for Gladia Live translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GladiaConfig {
    /// API key (`GLADIA_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// HTTPS URL for `POST /v2/live` session initiation.
    pub init_url: String,
    /// Target translation language code.
    pub target_language: String,
    /// Optional source language code.
    pub source_language: Option<String>,
    /// Input sample rate in Hz for raw PCM16 audio.
    pub input_sample_rate: u32,
    /// Translation model (`base`, `batch`, or `enhanced`).
    pub translation_model: String,
}

impl Default for GladiaConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            init_url: "https://api.gladia.io/v2/live".to_string(),
            target_language: "en".to_string(),
            source_language: None,
            input_sample_rate: 16_000,
            translation_model: "base".to_string(),
        }
    }
}

impl GladiaConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `GLADIA_API_KEY`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `GLADIA_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("GLADIA_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "GLADIA_API_KEY environment variable required!".to_string(),
                ));
            }
        };
        Ok(Self {
            api_key,
            ..Self::default()
        })
    }

    /// Set the target translation language code.
    pub fn with_target_language(&mut self, language: &str) -> &mut Self {
        self.target_language = language.to_string();
        self
    }

    /// Set the optional source language code.
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = Some(language.to_string());
        self
    }

    /// Build the session-init JSON request body.
    pub fn init_body(&self) -> Result<String> {
        let request = crate::providers::gladia::protocol::SessionInitRequest::from_config(self);
        serde_json::to_string(&request).map_err(|e| ProtocolError::Json(e).into())
    }

    /// Initiate a live session with `POST /v2/live` and return the WebSocket URL.
    ///
    /// # Errors
    ///
    /// Returns transport/protocol errors on connection, HTTP, or JSON failure.
    pub(crate) async fn initiate(&self) -> Result<String> {
        let uri: Uri = self
            .init_url
            .parse()
            .map_err(|e: http::uri::InvalidUri| ProtocolError::Other(e.to_string()))?;
        let host = uri
            .host()
            .ok_or_else(|| ProtocolError::Other("Gladia init URL has no host".to_string()))?;
        let port = uri.port_u16().unwrap_or(443);
        let path = uri
            .path_and_query()
            .map(|pq| pq.as_str())
            .unwrap_or("/v2/live");
        let body = self.init_body()?;

        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let tls_config = rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        let connector = TlsConnector::from(Arc::new(tls_config));
        let server_name = rustls::pki_types::ServerName::try_from(host.to_string())
            .map_err(|e| ProtocolError::Other(e.to_string()))?;

        let stream = TcpStream::connect((host, port))
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        let mut tls = connector
            .connect(server_name, stream)
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;

        let request = format!(
            "POST {} HTTP/1.1\r\nHost: {}\r\nx-gladia-key: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            path,
            host,
            self.api_key,
            body.len(),
            body
        );
        tls.write_all(request.as_bytes())
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
        tls.flush()
            .await
            .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;

        let mut response = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = tls
                .read(&mut buf)
                .await
                .map_err(|e| CoreError::Protocol(ProtocolError::Other(e.to_string())))?;
            if n == 0 {
                break;
            }
            response.extend_from_slice(&buf[..n]);
            if response.len() > 1_048_576 {
                return Err(CoreError::Protocol(ProtocolError::Other(
                    "Gladia init response too large".to_string(),
                )));
            }
        }

        let split = response
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .ok_or_else(|| {
                ProtocolError::Other("Gladia init response has no header".to_string())
            })?;
        let head = std::str::from_utf8(&response[..split])
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        let status = head
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse::<u16>().ok())
            .ok_or_else(|| ProtocolError::Other("Gladia init status is missing".to_string()))?;
        let body_text = std::str::from_utf8(&response[split + 4..])
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        if !(200..300).contains(&status) {
            return Err(CoreError::Protocol(ProtocolError::Other(format!(
                "Gladia init HTTP {}: {}",
                status,
                body_text.chars().take(300).collect::<String>()
            ))));
        }

        let parsed: InitResponse = serde_json::from_str(body_text).map_err(ProtocolError::Json)?;
        Ok(parsed.url)
    }

    /// Encoded formats: raw PCM16 binary input; text-only dummy 24 kHz output.
    pub fn audio_formats(&self) -> AudioFormats {
        let input = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Binary,
            AudioSpec::new(
                self.input_sample_rate,
                Channels::Positioned(Position::FRONT_CENTER),
            ),
        );
        let output = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(24_000, Channels::Positioned(Position::FRONT_CENTER)),
        );
        AudioFormats::new(input, output)
    }
}

#[derive(Debug, Deserialize)]
struct InitResponse {
    url: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats_use_raw_input_and_dummy_output() {
        let cfg = GladiaConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.input.encoding(), BinaryEncoding::Binary);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }

    #[test]
    fn test_init_body_contains_translation_config() {
        let mut cfg = GladiaConfig::default();
        cfg.with_target_language("es").with_source_language("en");
        let json: serde_json::Value =
            serde_json::from_str(&cfg.init_body().expect("body builds")).expect("JSON");
        assert_eq!(json["encoding"], "wav/pcm");
        assert_eq!(json["bit_depth"], 16);
        assert_eq!(json["sample_rate"], 16_000);
        assert_eq!(json["realtime_processing"]["translation"], true);
        assert_eq!(
            json["realtime_processing"]["translation_config"]["target_languages"][0],
            "es"
        );
        assert_eq!(json["language_config"]["languages"][0], "en");
    }
}

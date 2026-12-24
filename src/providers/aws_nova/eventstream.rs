//! Amazon Event Stream framing and SigV4 event signing.
//!
//! Request frames are signed event-stream messages wrapping an inner event
//! frame; response frames are unsigned event-stream messages whose payload is
//! `{"bytes":"<base64 inner json>"}`.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use sha2::{Digest, Sha256};

use crate::core::error::{CoreError, ProtocolError, Result};
use crate::providers::aws_nova::sigv4::{hmac_sha256, signing_key};

/// Header value types used by the event stream codec.
#[derive(Debug, Clone)]
pub enum EventHeaderValue {
    /// UTF-8 string header.
    String(String),
    /// Binary header.
    Bytes(Vec<u8>),
    /// Timestamp header encoded as milliseconds since Unix epoch.
    TimestampMillis(i64),
}

/// One decoded Amazon Event Stream message.
#[derive(Debug, Clone, Default)]
pub struct EventStreamMessage {
    /// `:message-type` header, if present.
    pub message_type: Option<String>,
    /// `:event-type` or `:exception-type` header, if present.
    pub event_type: Option<String>,
    /// Raw payload bytes.
    pub payload: Vec<u8>,
}

/// Encode a set of headers into the event stream header block.
pub fn encode_headers(headers: &[(&str, EventHeaderValue)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, value) in headers {
        out.push(name.len() as u8);
        out.extend_from_slice(name.as_bytes());
        match value {
            EventHeaderValue::String(text) => {
                out.push(7);
                out.extend_from_slice(&(text.len() as u16).to_be_bytes());
                out.extend_from_slice(text.as_bytes());
            }
            EventHeaderValue::Bytes(bytes) => {
                out.push(6);
                out.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
                out.extend_from_slice(bytes);
            }
            EventHeaderValue::TimestampMillis(millis) => {
                out.push(8);
                out.extend_from_slice(&millis.to_be_bytes());
            }
        }
    }
    out
}

/// Encode one Amazon Event Stream message with prelude and message CRCs.
pub fn encode_message(headers: &[(&str, EventHeaderValue)], payload: &[u8]) -> Bytes {
    let headers_bytes = encode_headers(headers);
    let total_length = 16 + headers_bytes.len() + payload.len();
    let headers_length = headers_bytes.len();

    let mut message = Vec::with_capacity(total_length);
    message.extend_from_slice(&(total_length as u32).to_be_bytes());
    message.extend_from_slice(&(headers_length as u32).to_be_bytes());
    let prelude_crc = crc32fast::hash(&message);
    message.extend_from_slice(&prelude_crc.to_be_bytes());
    message.extend_from_slice(&headers_bytes);
    message.extend_from_slice(payload);
    let message_crc = crc32fast::hash(&message);
    message.extend_from_slice(&message_crc.to_be_bytes());
    Bytes::from(message)
}

/// Decode one complete message from `buffer`, returning the message and bytes consumed.
pub fn decode_message(buffer: &[u8]) -> Result<Option<(EventStreamMessage, usize)>> {
    if buffer.len() < 12 {
        return Ok(None);
    }
    let total_length = u32::from_be_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]) as usize;
    let headers_length = u32::from_be_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]) as usize;
    let prelude_crc = u32::from_be_bytes([buffer[8], buffer[9], buffer[10], buffer[11]]);
    if total_length < 16 || total_length > 16 * 1024 * 1024 {
        return Err(CoreError::Protocol(ProtocolError::Other(format!(
            "invalid event stream total length: {total_length}"
        ))));
    }
    if buffer.len() < total_length {
        return Ok(None);
    }
    let expected_prelude = crc32fast::hash(&buffer[..8]);
    if expected_prelude != prelude_crc {
        return Err(CoreError::Protocol(ProtocolError::Other(
            "event stream prelude CRC mismatch".to_string(),
        )));
    }
    let expected_crc = crc32fast::hash(&buffer[..total_length - 4]);
    let stored_crc = u32::from_be_bytes([
        buffer[total_length - 4],
        buffer[total_length - 3],
        buffer[total_length - 2],
        buffer[total_length - 1],
    ]);
    if expected_crc != stored_crc {
        return Err(CoreError::Protocol(ProtocolError::Other(
            "event stream message CRC mismatch".to_string(),
        )));
    }
    if 12 + headers_length > total_length - 4 {
        return Err(CoreError::Protocol(ProtocolError::Other(
            "invalid event stream headers length".to_string(),
        )));
    }

    let header_bytes = &buffer[12..12 + headers_length];
    let mut message = EventStreamMessage::default();
    let mut pos = 0usize;
    while pos < header_bytes.len() {
        if pos + 1 > header_bytes.len() {
            break;
        }
        let name_len = header_bytes[pos] as usize;
        pos += 1;
        if pos + name_len + 1 > header_bytes.len() {
            break;
        }
        let name = std::str::from_utf8(&header_bytes[pos..pos + name_len])
            .map_err(|e| ProtocolError::Other(e.to_string()))?
            .to_string();
        pos += name_len;
        let value_type = header_bytes[pos];
        pos += 1;
        let value = match value_type {
            0 => {
                if pos < header_bytes.len() {
                    pos += 1;
                }
                None
            }
            1 => {
                if pos < header_bytes.len() {
                    pos += 1;
                }
                None
            }
            2 => {
                if pos + 1 > header_bytes.len() {
                    break;
                }
                pos += 1;
                None
            }
            3 => {
                if pos + 2 > header_bytes.len() {
                    break;
                }
                pos += 2;
                None
            }
            4 => {
                if pos + 4 > header_bytes.len() {
                    break;
                }
                pos += 4;
                None
            }
            5 => {
                if pos + 8 > header_bytes.len() {
                    break;
                }
                pos += 8;
                None
            }
            6 => {
                if pos + 2 > header_bytes.len() {
                    break;
                }
                let len = u16::from_be_bytes([header_bytes[pos], header_bytes[pos + 1]]) as usize;
                pos += 2;
                if pos + len > header_bytes.len() {
                    break;
                }
                pos += len;
                None
            }
            7 => {
                if pos + 2 > header_bytes.len() {
                    break;
                }
                let len = u16::from_be_bytes([header_bytes[pos], header_bytes[pos + 1]]) as usize;
                pos += 2;
                if pos + len > header_bytes.len() {
                    break;
                }
                let text = std::str::from_utf8(&header_bytes[pos..pos + len])
                    .map_err(|e| ProtocolError::Other(e.to_string()))?
                    .to_string();
                pos += len;
                Some(text)
            }
            8 => {
                if pos + 8 > header_bytes.len() {
                    break;
                }
                pos += 8;
                None
            }
            9 => {
                if pos + 16 > header_bytes.len() {
                    break;
                }
                pos += 16;
                None
            }
            _ => break,
        };
        if name == ":message-type" {
            message.message_type = value;
        } else if name == ":event-type" || name == ":exception-type" {
            message.event_type = value;
        }
    }

    message.payload = buffer[12 + headers_length..total_length - 4].to_vec();
    Ok(Some((message, total_length)))
}

/// Stateful signer for request event-stream frames.
pub struct NovaEventSigner {
    prior_hex: String,
    secret_key: String,
    region: String,
    service: String,
}

impl NovaEventSigner {
    /// Create a signer chained from the initial HTTP request signature.
    pub fn new(initial_signature_hex: &str, secret_key: &str, region: &str) -> Self {
        Self {
            prior_hex: initial_signature_hex.to_string(),
            secret_key: secret_key.to_string(),
            region: region.to_string(),
            service: "bedrock".to_string(),
        }
    }

    /// Sign one inner event frame into an outer signed event frame.
    pub fn sign_event(&mut self, inner: &[u8]) -> Bytes {
        let now = utc_now();
        let timestamp = format_amz_date(&now);
        let date8 = &timestamp[..8];
        let scope = format!("{date8}/{}/bedrock/aws4_request", self.region);
        let encoded_date_headers =
            encode_headers(&[(":date", EventHeaderValue::TimestampMillis(now.millis))]);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256-PAYLOAD\n{}\n{}\n{}\n{}\n{}",
            timestamp,
            scope,
            self.prior_hex,
            hex::encode(Sha256::digest(&encoded_date_headers)),
            hex::encode(Sha256::digest(inner))
        );
        let key = signing_key(&self.secret_key, date8, &self.region, &self.service);
        let signature = hmac_sha256(&key, string_to_sign.as_bytes());
        let signature_hex = hex::encode(signature);
        let headers = vec![
            (":date", EventHeaderValue::TimestampMillis(now.millis)),
            (
                ":chunk-signature",
                EventHeaderValue::Bytes(signature.to_vec()),
            ),
        ];
        self.prior_hex = signature_hex;
        encode_message(&headers, inner)
    }

    /// Sign the final empty event frame.
    pub fn sign_empty(&mut self) -> Bytes {
        let now = utc_now();
        let timestamp = format_amz_date(&now);
        let date8 = &timestamp[..8];
        let scope = format!("{date8}/{}/bedrock/aws4_request", self.region);
        let encoded_date_headers =
            encode_headers(&[(":date", EventHeaderValue::TimestampMillis(now.millis))]);
        let empty_hash = hex::encode(Sha256::digest(b""));
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256-PAYLOAD\n{}\n{}\n{}\n{}\n{}",
            timestamp,
            scope,
            self.prior_hex,
            hex::encode(Sha256::digest(&encoded_date_headers)),
            empty_hash
        );
        let key = signing_key(&self.secret_key, date8, &self.region, &self.service);
        let signature = hmac_sha256(&key, string_to_sign.as_bytes());
        let signature_hex = hex::encode(signature);
        let headers = vec![
            (":date", EventHeaderValue::TimestampMillis(now.millis)),
            (
                ":chunk-signature",
                EventHeaderValue::Bytes(signature.to_vec()),
            ),
        ];
        self.prior_hex = signature_hex;
        encode_message(&headers, &[])
    }
}

/// Shared signer wrapper for transport and input tasks.
pub type SharedNovaSigner = std::sync::Arc<Mutex<NovaEventSigner>>;

/// Build an unsigned inner event frame for a JSON event payload.
pub fn encode_inner_event(json_payload: &[u8]) -> Bytes {
    encode_message(
        &[
            (
                ":message-type",
                EventHeaderValue::String("event".to_string()),
            ),
            (":event-type", EventHeaderValue::String("chunk".to_string())),
            (
                ":content-type",
                EventHeaderValue::String("application/json".to_string()),
            ),
        ],
        json_payload,
    )
}

/// Decode an Amazon Event Stream response message's payload into inner JSON bytes.
pub fn decode_response_chunk(message: &EventStreamMessage) -> Result<Option<Vec<u8>>> {
    match message.message_type.as_deref() {
        Some("event") => {
            if message.event_type.as_deref() != Some("chunk") {
                return Ok(None);
            }
            let parsed: serde_json::Value =
                serde_json::from_slice(&message.payload).map_err(ProtocolError::Json)?;
            let bytes = parsed
                .get("bytes")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| ProtocolError::Other("chunk payload has no bytes".to_string()))?;
            let decoded = base64_simd::STANDARD
                .decode_to_vec(bytes)
                .map_err(|e| ProtocolError::Other(e.to_string()))?;
            Ok(Some(decoded))
        }
        Some("exception") | Some("error") => {
            let payload = String::from_utf8_lossy(&message.payload).to_string();
            Err(CoreError::Protocol(ProtocolError::Other(format!(
                "{}: {}",
                message.event_type.as_deref().unwrap_or("error"),
                payload
            ))))
        }
        _ => Ok(None),
    }
}

/// Current UTC time in milliseconds/timestamp parts.
#[derive(Debug, Clone, Copy)]
pub struct UtcNow {
    /// Milliseconds since Unix epoch.
    pub millis: i64,
    /// Year.
    pub year: i32,
    /// Month (1–12).
    pub month: u32,
    /// Day (1–31).
    pub day: u32,
    /// Hour.
    pub hour: u32,
    /// Minute.
    pub minute: u32,
    /// Second.
    pub second: u32,
}

/// Current UTC time.
pub fn utc_now() -> UtcNow {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    UtcNow {
        millis: (secs as i64) * 1000 + (duration.subsec_millis() as i64),
        year,
        month,
        day,
        hour: (rem / 3600) as u32,
        minute: ((rem % 3600) / 60) as u32,
        second: (rem % 60) as u32,
    }
}

/// Format `YYYYMMDDTHHMMSSZ` for SigV4.
pub fn format_amz_date(now: &UtcNow) -> String {
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        now.year, now.month, now.day, now.hour, now.minute, now.second
    )
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eventstream_roundtrip_message() {
        let frame = encode_message(
            &[(":message-type", EventHeaderValue::String("event".into()))],
            b"hello",
        );
        let buffer = frame.to_vec();
        let (message, consumed) = decode_message(&buffer)
            .expect("decodes")
            .expect("complete message");
        assert_eq!(consumed, buffer.len());
        assert_eq!(message.message_type.as_deref(), Some("event"));
        assert_eq!(message.payload, b"hello");
    }

    #[test]
    fn eventstream_crc_error_detected() {
        let mut frame = encode_message(
            &[(":message-type", EventHeaderValue::String("event".into()))],
            b"hello",
        )
        .to_vec();
        let last = frame.len() - 1;
        frame[last] ^= 0xff;
        assert!(decode_message(&frame).is_err());
    }

    #[test]
    fn response_chunk_decodes_base64_bytes() {
        let inner = br#"{"event":{"sessionEnd":{}}}"#;
        let payload = serde_json::json!({"bytes": base64_simd::STANDARD.encode_to_string(inner)});
        let message = EventStreamMessage {
            message_type: Some("event".into()),
            event_type: Some("chunk".into()),
            payload: serde_json::to_vec(&payload).expect("json"),
        };
        let decoded = decode_response_chunk(&message)
            .expect("decodes")
            .expect("event");
        assert_eq!(decoded, inner);
    }

    #[test]
    fn amz_date_format_is_correct() {
        let now = utc_now();
        let formatted = format_amz_date(&now);
        assert_eq!(formatted.len(), 16);
        assert!(formatted.ends_with('Z'));
    }
}

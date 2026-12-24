//! SigV4 request signing helpers for Bedrock HTTP/2 requests.

use sha2::{Digest, Sha256};

use crate::providers::aws_nova::eventstream::format_amz_date;
use crate::providers::aws_nova::eventstream::utc_now;

/// HMAC-SHA256 helper.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut key_block = [0u8; 64];
    if key.len() > 64 {
        let digest = Sha256::digest(key);
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner_pad = [0x36u8; 64];
    let mut outer_pad = [0x5cu8; 64];
    for i in 0..64 {
        inner_pad[i] ^= key_block[i];
        outer_pad[i] ^= key_block[i];
    }
    let inner = Sha256::new()
        .chain_update(inner_pad)
        .chain_update(data)
        .finalize();
    let outer = Sha256::new()
        .chain_update(outer_pad)
        .chain_update(&inner)
        .finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&outer);
    out
}

/// Derive the SigV4 signing key for a date/region/service.
pub fn signing_key(secret_key: &str, date8: &str, region: &str, service: &str) -> [u8; 32] {
    let k_date = hmac_sha256(format!("AWS4{secret_key}").as_bytes(), date8.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    hmac_sha256(&k_service, b"aws4_request")
}

/// SigV4 canonical URI encoding for a path (preserving `/`).
pub fn encode_path(path: &str) -> String {
    let mut out = String::new();
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

/// Build the SigV4 signed headers for a Bedrock event-stream request.
///
/// Returns `(authorization, x_amz_date, signature_hex)`.
pub fn sign_bedrock_request(
    host: &str,
    path: &str,
    region: &str,
    access_key: &str,
    secret_key: &str,
    session_token: Option<&str>,
) -> (String, String, String) {
    let now = utc_now();
    let amz_date = format_amz_date(&now);
    let date8 = &amz_date[..8];
    let scope = format!("{date8}/{region}/bedrock/aws4_request");
    let payload_hash = "STREAMING-AWS4-HMAC-SHA256-EVENTS";

    let mut header_names = vec!["content-type", "host", "x-amz-content-sha256", "x-amz-date"];
    if session_token.is_some() {
        header_names.push("x-amz-security-token");
    }
    header_names.sort_unstable();

    let mut canonical_headers = String::new();
    for name in &header_names {
        let value = match *name {
            "content-type" => "application/vnd.amazon.eventstream",
            "host" => host,
            "x-amz-content-sha256" => payload_hash,
            "x-amz-date" => amz_date.as_str(),
            "x-amz-security-token" => session_token.unwrap_or(""),
            _ => "",
        };
        canonical_headers.push_str(&format!("{}:{}\n", name, value.trim()));
    }
    let signed_headers = header_names.join(";");
    let canonical_request = format!(
        "POST\n{}\n\n{}\n{}\n{}",
        encode_path(path),
        canonical_headers,
        signed_headers,
        payload_hash
    );
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{}\n{}",
        amz_date,
        scope,
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );
    let key = signing_key(secret_key, date8, region, "bedrock");
    let signature = hmac_sha256(&key, string_to_sign.as_bytes());
    let signature_hex = hex::encode(signature);
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
        access_key, scope, signed_headers, signature_hex
    );
    (authorization, amz_date, signature_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_matches_rfc4231_case_1() {
        let mac = hmac_sha256(&[0x0b; 20], b"Hi There");
        assert_eq!(
            hex::encode(mac),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn path_encodes_model_colon() {
        assert_eq!(
            encode_path("/model/amazon.nova-2-sonic-v1:0/invoke-with-bidirectional-stream"),
            "/model/amazon.nova-2-sonic-v1%3A0/invoke-with-bidirectional-stream"
        );
    }

    #[test]
    fn signed_request_has_expected_prefix() {
        let (auth, date, sig) =
            sign_bedrock_request("host", "/path", "us-east-1", "AKID", "SECRET", None);
        assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=AKID/"));
        assert!(auth.contains("SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date"));
        assert_eq!(date.len(), 16);
        assert_eq!(sig.len(), 64);
    }
}

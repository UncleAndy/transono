//! Nova Sonic JSON event builders and response helpers.

use serde_json::{Value, json};

use crate::providers::aws_nova::config::AwsNovaConfig;

/// Build the `sessionStart` event.
pub fn session_start_event() -> String {
    json!({
        "event": {
            "sessionStart": {
                "inferenceConfiguration": {
                    "maxTokens": 1024,
                    "topP": 0.9,
                    "temperature": 0.7
                },
                "turnDetectionConfiguration": {
                    "endpointingSensitivity": "HIGH"
                }
            }
        }
    })
    .to_string()
}

/// Build the `promptStart` event.
pub fn prompt_start_event(config: &AwsNovaConfig, prompt_name: &str) -> String {
    json!({
        "event": {
            "promptStart": {
                "promptName": prompt_name,
                "textOutputConfiguration": {"mediaType": "text/plain"},
                "audioOutputConfiguration": {
                    "mediaType": "audio/lpcm",
                    "sampleRateHertz": config.output_sample_rate,
                    "sampleSizeBits": 16,
                    "channelCount": 1,
                    "voiceId": config.voice_id,
                    "encoding": "base64",
                    "audioType": "SPEECH"
                }
            }
        }
    })
    .to_string()
}

/// Build the `contentStart` event for a SYSTEM text instruction.
pub fn system_content_start_event(prompt_name: &str, content_name: &str) -> String {
    json!({
        "event": {
            "contentStart": {
                "promptName": prompt_name,
                "contentName": content_name,
                "type": "TEXT",
                "interactive": true,
                "role": "SYSTEM",
                "textInputConfiguration": {"mediaType": "text/plain"}
            }
        }
    })
    .to_string()
}

/// Build a `textInput` event.
pub fn text_input_event(prompt_name: &str, content_name: &str, text: &str) -> String {
    json!({
        "event": {
            "textInput": {
                "promptName": prompt_name,
                "contentName": content_name,
                "content": text
            }
        }
    })
    .to_string()
}

/// Build a `contentEnd` event.
pub fn content_end_event(prompt_name: &str, content_name: &str) -> String {
    json!({
        "event": {
            "contentEnd": {
                "promptName": prompt_name,
                "contentName": content_name
            }
        }
    })
    .to_string()
}

/// Build the `contentStart` event for USER audio input.
pub fn audio_content_start_event(
    prompt_name: &str,
    content_name: &str,
    input_sample_rate: u32,
) -> String {
    json!({
        "event": {
            "contentStart": {
                "promptName": prompt_name,
                "contentName": content_name,
                "type": "AUDIO",
                "interactive": true,
                "role": "USER",
                "audioInputConfiguration": {
                    "mediaType": "audio/lpcm",
                    "sampleRateHertz": input_sample_rate,
                    "sampleSizeBits": 16,
                    "channelCount": 1,
                    "audioType": "SPEECH",
                    "encoding": "base64"
                }
            }
        }
    })
    .to_string()
}

/// Build an `audioInput` event for one base64 PCM16 chunk.
pub fn audio_input_event(prompt_name: &str, content_name: &str, base64_pcm: &str) -> String {
    json!({
        "event": {
            "audioInput": {
                "promptName": prompt_name,
                "contentName": content_name,
                "content": base64_pcm
            }
        }
    })
    .to_string()
}

/// Build the `promptEnd` event.
pub fn prompt_end_event(prompt_name: &str) -> String {
    json!({"event": {"promptEnd": {"promptName": prompt_name}}}).to_string()
}

/// Build the `sessionEnd` event.
pub fn session_end_event() -> String {
    json!({"event": {"sessionEnd": {}}}).to_string()
}

/// Decode an inner Nova event JSON payload.
pub fn decode_event(bytes: &[u8]) -> crate::core::error::Result<Value> {
    serde_json::from_slice(bytes).map_err(|e| crate::core::error::ProtocolError::Json(e).into())
}

/// Extract base64 audio from a `textOutput`/`audioOutput` event, if present.
pub fn extract_audio_output(event: &Value) -> Option<&str> {
    event
        .get("event")?
        .get("audioOutput")?
        .get("content")?
        .as_str()
}

/// Extract text and role from a `textOutput` event.
pub fn extract_text_output(event: &Value) -> Option<(String, String)> {
    let output = event.get("event")?.get("textOutput")?;
    let content = output.get("content")?.as_str()?.to_string();
    let role = output
        .get("role")
        .and_then(Value::as_str)
        .unwrap_or("ASSISTANT")
        .to_string();
    Some((role, content))
}

/// Whether this event marks completion of a response.
pub fn is_completion_end(event: &Value) -> bool {
    event
        .get("event")
        .and_then(|value| value.get("completionEnd"))
        .is_some()
}

/// Whether this event marks the end of a content block.
pub fn is_content_end(event: &Value) -> bool {
    event
        .get("event")
        .and_then(|value| value.get("contentEnd"))
        .is_some()
}

/// Whether this event marks the end of a session.
pub fn is_session_end(event: &Value) -> bool {
    event
        .get("event")
        .and_then(|value| value.get("sessionEnd"))
        .is_some()
}

/// Format an event-level error object for display.
pub fn event_error_summary(event: &Value) -> Option<String> {
    let error = event.get("error")?;
    Some(match error {
        Value::String(message) => message.clone(),
        value => value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Nova error")
            .to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_and_prompt_events_have_expected_fields() {
        let cfg = AwsNovaConfig::default();
        let start: Value = serde_json::from_str(&session_start_event()).expect("json");
        assert!(start["event"]["sessionStart"].is_object());

        let prompt: Value = serde_json::from_str(&prompt_start_event(&cfg, "p1")).expect("json");
        assert_eq!(prompt["event"]["promptStart"]["promptName"], "p1");
        assert_eq!(
            prompt["event"]["promptStart"]["audioOutputConfiguration"]["sampleRateHertz"],
            24_000
        );
        assert_eq!(
            prompt["event"]["promptStart"]["audioOutputConfiguration"]["voiceId"],
            "matthew"
        );
    }

    #[test]
    fn audio_events_have_expected_fields() {
        let start: Value =
            serde_json::from_str(&audio_content_start_event("p1", "a1", 16_000)).expect("json");
        assert_eq!(start["event"]["contentStart"]["type"], "AUDIO");
        assert_eq!(
            start["event"]["contentStart"]["audioInputConfiguration"]["sampleRateHertz"],
            16_000
        );

        let input: Value =
            serde_json::from_str(&audio_input_event("p1", "a1", "AAAA")).expect("json");
        assert_eq!(input["event"]["audioInput"]["content"], "AAAA");
    }

    #[test]
    fn response_helpers_extract_audio_and_text() {
        let audio = serde_json::json!({"event":{"audioOutput":{"content":"AAAA"}}});
        assert_eq!(extract_audio_output(&audio), Some("AAAA"));

        let text = serde_json::json!({"event":{"textOutput":{"role":"USER","content":"hi"}}});
        assert_eq!(
            extract_text_output(&text),
            Some(("USER".to_string(), "hi".to_string()))
        );

        let done = serde_json::json!({"event":{"completionEnd":{}}});
        assert!(is_completion_end(&done));
    }
}

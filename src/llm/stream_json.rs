//! Lecture des lignes émises par `claude -p --output-format stream-json`.
//! Format relevé sur le CLI.

use serde_json::Value;

use crate::screen::Shot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliEvent {
    /// `stream_event` / `content_block_delta` / `text_delta`.
    TextDelta(String),
    /// `stream_event` / `message_stop` : le texte est complet.
    MessageStop,
    /// Event `assistant` synthétique portant une erreur d'API.
    ApiError(String),
    /// Event `result` : fin du tour côté CLI.
    TurnEnd { is_error: bool, text: String },
    /// `stream_event` / `message_start` : tokens d'entrée de l'appel (cache compris).
    InputTokens(u64),
    /// Tout le reste (init, status, rate_limit_event, doublon `assistant`...).
    Other,
}

/// Construit la ligne à écrire sur stdin pour un message utilisateur.
pub fn user_message_line(content: &str, image: Option<&Shot>) -> String {
    let content = match image {
        // Format vérifié le 2026-11-11 : bloc image en base64 avant le texte.
        Some(shot) => serde_json::json!([
            {
                "type": "image",
                "source": { "type": "base64", "media_type": shot.media_type, "data": shot.base64 },
            },
            { "type": "text", "text": content },
        ]),
        None => serde_json::json!(content),
    };
    let message = serde_json::json!({
        "type": "user",
        "message": { "role": "user", "content": content },
    });
    format!("{message}\n")
}

pub fn parse_line(line: &str) -> CliEvent {
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return CliEvent::Other;
    };
    match value["type"].as_str() {
        Some("stream_event") => {
            let event = &value["event"];
            match event["type"].as_str() {
                Some("content_block_delta") if event["delta"]["type"] == "text_delta" => {
                    match event["delta"]["text"].as_str() {
                        Some(text) => CliEvent::TextDelta(text.to_string()),
                        None => CliEvent::Other,
                    }
                }
                Some("message_stop") => CliEvent::MessageStop,
                Some("message_start") => {
                    let usage = &event["message"]["usage"];
                    let tokens: u64 = [
                        "input_tokens",
                        "cache_creation_input_tokens",
                        "cache_read_input_tokens",
                    ]
                    .iter()
                    .filter_map(|key| usage[*key].as_u64())
                    .sum();
                    if tokens > 0 {
                        CliEvent::InputTokens(tokens)
                    } else {
                        CliEvent::Other
                    }
                }
                _ => CliEvent::Other,
            }
        }
        Some("assistant") => {
            let is_error = value["is_api_error_message"].as_bool().unwrap_or(false)
                || value.get("error").is_some_and(|e| !e.is_null());
            if is_error {
                let text = value["message"]["content"][0]["text"]
                    .as_str()
                    .or_else(|| value["error"].as_str())
                    .unwrap_or("erreur d'API sans message");
                CliEvent::ApiError(text.to_string())
            } else {
                CliEvent::Other
            }
        }
        Some("result") => CliEvent::TurnEnd {
            // `subtype` vaut "success" même en erreur : seul `is_error` compte.
            is_error: value["is_error"].as_bool().unwrap_or(false),
            text: value["result"].as_str().unwrap_or_default().to_string(),
        },
        _ => CliEvent::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Lignes relevées en phase 0, raccourcies.

    #[test]
    fn text_delta() {
        let line = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Le dernier nombre"}},"session_id":"4d7e","parent_tool_use_id":null,"uuid":"x","api_message_id":"msg_01"}"#;
        assert_eq!(
            parse_line(line),
            CliEvent::TextDelta("Le dernier nombre".into())
        );
    }

    #[test]
    fn text_delta_keeps_newlines() {
        let line = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"1\n2\n3\n4"}}}"#;
        assert_eq!(parse_line(line), CliEvent::TextDelta("1\n2\n3\n4".into()));
    }

    #[test]
    fn message_start_gives_input_tokens() {
        let line = r#"{"type":"stream_event","event":{"type":"message_start","message":{"model":"claude-haiku-5-5","role":"assistant","content":[],"usage":{"input_tokens":2,"cache_creation_input_tokens":999,"cache_read_input_tokens":40}}},"ttft_ms":760}"#;
        assert_eq!(parse_line(line), CliEvent::InputTokens(1041));
    }

    #[test]
    fn message_stop() {
        let line = r#"{"type":"stream_event","event":{"type":"message_stop"},"session_id":"4d7e"}"#;
        assert_eq!(parse_line(line), CliEvent::MessageStop);
    }

    #[test]
    fn other_stream_events_are_ignored() {
        for line in [
            r#"{"type":"stream_event","event":{"type":"message_start","message":{"role":"assistant","content":[]}},"ttft_ms":760}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_stop","index":0}}"#,
            r#"{"type":"stream_event","event":{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"input_tokens":2}}}"#,
            r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"hm"}}}"#,
        ] {
            assert_eq!(parse_line(line), CliEvent::Other, "{line}");
        }
    }

    #[test]
    fn normal_assistant_message_is_ignored() {
        let line = r#"{"type":"assistant","message":{"model":"claude-haiku-5-5","role":"assistant","content":[{"type":"text","text":"1\n2\n3\n4\n5"}],"usage":{"input_tokens":2}},"parent_tool_use_id":null,"session_id":"4d7e"}"#;
        assert_eq!(parse_line(line), CliEvent::Other);
    }

    #[test]
    fn synthetic_api_error() {
        let line = r#"{"type":"assistant","message":{"model":"<synthetic>","role":"assistant","content":[{"type":"text","text":"Failed to authenticate: OAuth session expired and could not be refreshed"}]},"session_id":"68f0","error":"authentication_failed","is_api_error_message":true}"#;
        assert_eq!(
            parse_line(line),
            CliEvent::ApiError(
                "Failed to authenticate: OAuth session expired and could not be refreshed".into()
            )
        );
    }

    #[test]
    fn result_success() {
        let line = r#"{"type":"result","subtype":"success","is_error":false,"result":"Paris","duration_ms":2667,"total_cost_usd":0.0004}"#;
        assert_eq!(
            parse_line(line),
            CliEvent::TurnEnd {
                is_error: false,
                text: "Paris".into()
            }
        );
    }

    #[test]
    fn result_error_despite_success_subtype() {
        let line = r#"{"duration_api_ms":0,"is_error":true,"num_turns":1,"subtype":"success","terminal_reason":"api_error","result":"Failed to authenticate: x","type":"result"}"#;
        assert_eq!(
            parse_line(line),
            CliEvent::TurnEnd {
                is_error: true,
                text: "Failed to authenticate: x".into()
            }
        );
    }

    #[test]
    fn system_and_unknown_lines_are_ignored() {
        for line in [
            r#"{"type":"system","subtype":"init","session_id":"4d7e","tools":[],"model":"claude-haiku-5-5"}"#,
            r#"{"type":"system","subtype":"status","status":"requesting"}"#,
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed"}}"#,
            r#"{"type":"system","subtype":"post_turn_summary","status_category":"completed"}"#,
            "pas du json",
            "",
        ] {
            assert_eq!(parse_line(line), CliEvent::Other, "{line}");
        }
    }

    #[test]
    fn user_line_with_image_puts_the_image_block_first() {
        let shot = Shot {
            media_type: "image/jpeg",
            base64: "QUJD".into(),
            jpeg: b"ABC".to_vec(),
            width: 1,
            height: 1,
            source: "test".into(),
        };
        let line = user_message_line("Que fait ce code ?", Some(&shot));
        assert_eq!(line.matches('\n').count(), 1);
        let value: Value = serde_json::from_str(line.trim_end()).unwrap();
        let content = &value["message"]["content"];
        assert_eq!(content[0]["type"], "image");
        assert_eq!(content[0]["source"]["type"], "base64");
        assert_eq!(content[0]["source"]["media_type"], "image/jpeg");
        assert_eq!(content[0]["source"]["data"], "QUJD");
        assert_eq!(content[1]["type"], "text");
        assert_eq!(content[1]["text"], "Que fait ce code ?");
    }

    #[test]
    fn user_line_escapes_content() {
        let line = user_message_line("Il a dit \"oui\"\nPuis non.", None);
        assert!(line.ends_with('\n'));
        assert_eq!(line.matches('\n').count(), 1, "une seule ligne physique");
        let value: Value = serde_json::from_str(line.trim_end()).unwrap();
        assert_eq!(value["type"], "user");
        assert_eq!(value["message"]["role"], "user");
        assert_eq!(value["message"]["content"], "Il a dit \"oui\"\nPuis non.");
    }
}

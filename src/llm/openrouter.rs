//! Backend de secours : `POST /api/v1/chat/completions` en SSE.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use futures::StreamExt;
use serde_json::Value;
use tokio::sync::mpsc;

use super::{EventStream, LlmBackend, LlmEvent, Prompt, receiver_stream};
use crate::config::OpenRouterConfig;
use crate::stt::API_KEY_VAR;

/// Clé saisie dans Réglages pendant que l'app tourne.
static ENTERED: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

pub fn set_api_key(key: String) {
    *ENTERED.write().unwrap_or_else(|e| e.into_inner()) = Some(key);
}

/// Clé saisie dans Réglages, sinon celle de l'environnement.
pub fn api_key() -> Option<String> {
    ENTERED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .or_else(|| std::env::var(API_KEY_VAR).ok())
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
}

pub struct OpenRouterBackend {
    http: reqwest::Client,
    cfg: OpenRouterConfig,
    api_key: String,
}

impl OpenRouterBackend {
    /// Lit la clé dans l'environnement. Elle n'est jamais loguée.
    pub fn from_env(cfg: OpenRouterConfig) -> Result<Self> {
        let api_key = api_key()
            .with_context(|| format!("{API_KEY_VAR} absente : la renseigner dans .env"))?;
        Self::with_key(cfg, api_key)
    }

    /// Pour un secours facultatif : sans clé, un appel échoue avant tout envoi.
    pub fn optional(cfg: OpenRouterConfig) -> Result<Self> {
        Self::with_key(cfg, api_key().unwrap_or_default())
    }

    fn with_key(cfg: OpenRouterConfig, api_key: String) -> Result<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_millis(cfg.connect_timeout_ms))
            .build()
            .context("création du client HTTP")?;
        Ok(Self { http, cfg, api_key })
    }
}

impl LlmBackend for OpenRouterBackend {
    fn name(&self) -> &'static str {
        "openrouter"
    }

    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        if self.api_key.is_empty() {
            bail!("openrouter : aucune clé, rien n'est envoyé");
        }
        let user_content = match &prompt.image {
            // Format vérifié le 2026-11-11 : bloc image_url en data URL avant le texte.
            Some(shot) => serde_json::json!([
                {
                    "type": "image_url",
                    "image_url": { "url": format!("data:{};base64,{}", shot.media_type, shot.base64) },
                },
                { "type": "text", "text": prompt.user },
            ]),
            None => serde_json::json!(prompt.user),
        };
        let mut body = serde_json::json!({
            "model": self.cfg.model,
            "stream": true,
            "max_tokens": self.cfg.max_tokens,
            "messages": [
                { "role": "system", "content": prompt.system },
                { "role": "user", "content": user_content },
            ],
        });
        if !self.cfg.reasoning {
            body["reasoning"] = serde_json::json!({ "enabled": false });
        }
        crate::usage::openrouter_call();
        let response = self
            .http
            .post(&self.cfg.endpoint)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .context("openrouter : envoi de la requête")?;
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            let excerpt: String = text.chars().take(300).collect();
            bail!("openrouter : HTTP {status} : {excerpt}");
        }

        let (tx, rx) = mpsc::channel(64);
        tokio::spawn(async move {
            let mut bytes = response.bytes_stream();
            let mut buffer: Vec<u8> = Vec::new();
            while let Some(chunk) = bytes.next().await {
                let chunk = match chunk {
                    Ok(chunk) => chunk,
                    Err(err) => {
                        let _ = tx
                            .send(Err(anyhow!("openrouter : flux interrompu : {err}")))
                            .await;
                        return;
                    }
                };
                buffer.extend_from_slice(&chunk);
                while let Some(end) = buffer.iter().position(|&b| b == b'\n') {
                    let line: Vec<u8> = buffer.drain(..=end).collect();
                    let line = String::from_utf8_lossy(&line);
                    let item = match parse_sse_line(line.trim_end()) {
                        SseItem::Text(text) => Ok(LlmEvent::Text(text)),
                        SseItem::Error(message) => Err(anyhow!("openrouter : {message}")),
                        SseItem::Done => return,
                        SseItem::Usage {
                            cost,
                            input_tokens,
                            output_tokens,
                        } => {
                            crate::usage::openrouter_reported(cost, input_tokens, output_tokens);
                            continue;
                        }
                        SseItem::Ignore => continue,
                    };
                    let failed = item.is_err();
                    // Envoi impossible : le consommateur a lâché le flux, on arrête la requête.
                    if tx.send(item).await.is_err() || failed {
                        return;
                    }
                }
            }
        });
        Ok(receiver_stream(rx))
    }
}

#[derive(Debug, PartialEq)]
pub enum SseItem {
    Text(String),
    /// Décompte de l'appel, envoyé dans le dernier bloc.
    Usage {
        cost: f64,
        input_tokens: u64,
        output_tokens: u64,
    },
    Error(String),
    Done,
    Ignore,
}

pub fn parse_sse_line(line: &str) -> SseItem {
    let Some(data) = line.strip_prefix("data:") else {
        // Lignes vides, commentaires (`: OPENROUTER PROCESSING`), champs `event:`...
        return SseItem::Ignore;
    };
    let data = data.trim();
    if data == "[DONE]" {
        return SseItem::Done;
    }
    let Ok(value) = serde_json::from_str::<Value>(data) else {
        return SseItem::Ignore;
    };
    if let Some(error) = value.get("error").filter(|e| !e.is_null()) {
        let message = error["message"].as_str().unwrap_or("erreur sans message");
        return SseItem::Error(message.to_string());
    }
    if let Some(text) = value["choices"][0]["delta"]["content"]
        .as_str()
        .filter(|t| !t.is_empty())
    {
        return SseItem::Text(text.to_string());
    }
    match value.get("usage").filter(|u| u.is_object()) {
        Some(usage) => SseItem::Usage {
            cost: usage["cost"].as_f64().unwrap_or(0.0),
            input_tokens: usage["prompt_tokens"].as_u64().unwrap_or(0),
            output_tokens: usage["completion_tokens"].as_u64().unwrap_or(0),
        },
        None => SseItem::Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn without_a_key_nothing_is_sent() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let cfg = OpenRouterConfig {
            endpoint: format!("http://{}", server.local_addr().unwrap()),
            ..Default::default()
        };
        let backend = OpenRouterBackend::with_key(cfg, String::new()).unwrap();
        let prompt = Prompt {
            system: String::new(),
            user: "secret".into(),
            image: None,
        };
        assert!(backend.stream(prompt).await.is_err());
        assert!(server.accept().is_err(), "aucune connexion attendue");
    }

    #[test]
    fn content_delta() {
        let line = r#"data: {"id":"gen-1","choices":[{"index":0,"delta":{"role":"assistant","content":"Bonjour"},"finish_reason":null}]}"#;
        assert_eq!(parse_sse_line(line), SseItem::Text("Bonjour".into()));
    }

    #[test]
    fn done_marker() {
        assert_eq!(parse_sse_line("data: [DONE]"), SseItem::Done);
    }

    #[test]
    fn comments_blank_and_empty_deltas_are_ignored() {
        for line in [
            "",
            ": OPENROUTER PROCESSING",
            "event: message",
            r#"data: {"choices":[{"delta":{"role":"assistant","content":""}}]}"#,
            r#"data: {"choices":[{"delta":{},"finish_reason":"stop"}]}"#,
            "data: pas du json",
        ] {
            assert_eq!(parse_sse_line(line), SseItem::Ignore, "{line}");
        }
    }

    #[test]
    fn usage_block() {
        // Dernier bloc relevé le 2026-11-11.
        let line = r#"data: {"choices":[{"delta":{"role":"assistant","content":""},"finish_reason":null}],"usage":{"prompt_tokens":46,"completion_tokens":252,"total_tokens":298,"cost":0.0001306}}"#;
        assert_eq!(
            parse_sse_line(line),
            SseItem::Usage {
                cost: 0.0001306,
                input_tokens: 46,
                output_tokens: 252
            }
        );
    }

    #[test]
    fn error_payload() {
        let line = r#"data: {"error":{"code":429,"message":"Rate limit exceeded"}}"#;
        assert_eq!(
            parse_sse_line(line),
            SseItem::Error("Rate limit exceeded".into())
        );
    }
}

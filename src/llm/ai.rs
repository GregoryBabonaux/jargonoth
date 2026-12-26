//! Fournisseur choisi pour les explications : Claude, Codex ou OpenRouter.

use std::sync::Arc;

use anyhow::{Result, bail};

use super::claude_cli::ClaudeCliBackend;
use super::codex::{CodexBackend, CodexServer};
use super::openrouter::{self, OpenRouterBackend};
use super::switch::SwitchBackend;
use super::{EventStream, LlmBackend, Prompt};
use crate::config::{ClaudeConfig, Config, OpenRouterConfig, Provider};

#[derive(Clone)]
pub enum Ai {
    Claude(Arc<ClaudeCliBackend>),
    /// Claude puis OpenRouter, selon le mode de l'overlay.
    WithFallback(Arc<SwitchBackend>),
    Codex(Arc<CodexBackend>),
    OpenRouter(Arc<OpenRouterBackend>),
}

impl Ai {
    /// Ce fournisseur, sans secours.
    pub fn alone(cfg: &Config, provider: Provider, model: &str) -> Result<Self> {
        let model = model.to_string();
        Ok(match provider {
            Provider::Claude => Self::Claude(Arc::new(ClaudeCliBackend::new(ClaudeConfig {
                model,
                ..cfg.llm.claude.clone()
            }))),
            Provider::Codex => {
                let server = CodexServer::shared(&cfg.llm.codex.command);
                Self::Codex(Arc::new(CodexBackend::new(server, model)))
            }
            Provider::OpenRouter => {
                if openrouter::api_key().is_none() {
                    bail!("clé OpenRouter absente : la renseigner dans Réglages");
                }
                let cfg = OpenRouterConfig {
                    model,
                    ..cfg.llm.openrouter.clone()
                };
                Self::OpenRouter(Arc::new(OpenRouterBackend::from_env(cfg)?))
            }
        })
    }

    /// Prépare le premier appel, pour les fournisseurs qui démarrent un programme.
    pub fn prewarm(&self, system: &str) -> Result<()> {
        match self {
            Self::Claude(claude) => claude.prewarm(system),
            Self::Codex(codex) => {
                codex.prewarm(system);
                Ok(())
            }
            Self::WithFallback(_) | Self::OpenRouter(_) => Ok(()),
        }
    }
}

impl LlmBackend for Ai {
    fn name(&self) -> &'static str {
        match self {
            Self::Claude(b) => b.name(),
            Self::WithFallback(b) => b.name(),
            Self::Codex(b) => b.name(),
            Self::OpenRouter(b) => b.name(),
        }
    }

    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        match self {
            Self::Claude(b) => b.stream(prompt).await,
            Self::WithFallback(b) => b.stream(prompt).await,
            Self::Codex(b) => b.stream(prompt).await,
            Self::OpenRouter(b) => b.stream(prompt).await,
        }
    }
}

//! Choix du backend LLM, modifiable pendant que l'app tourne (raccourci de l'overlay).

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use anyhow::{Result, bail};

use super::claude_cli::ClaudeCliBackend;
use super::fallback::FallbackBackend;
use super::openrouter::OpenRouterBackend;
use super::{EventStream, LlmBackend, Prompt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Les deux backends partent ensemble, le premier qui répond est gardé.
    Race,
    /// `claude` d'abord, OpenRouter en secours.
    Claude,
    /// OpenRouter d'abord, `claude` en secours.
    OpenRouter,
    /// `claude` sans aucun secours : le texte ne part pas chez OpenRouter. Le raccourci de
    /// changement de backend ne permet pas d'en sortir.
    ClaudeOnly,
    /// Fournisseur choisi dans Réglages, sans secours.
    CodexOnly,
    OpenRouterOnly,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Race => "course",
            Self::Claude => "claude",
            Self::OpenRouter => "openrouter",
            Self::ClaudeOnly => "claude seul",
            Self::CodexOnly => "codex",
            Self::OpenRouterOnly => "openrouter seul",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Race => Self::Claude,
            Self::Claude => Self::OpenRouter,
            Self::OpenRouter => Self::Race,
            Self::ClaudeOnly | Self::CodexOnly | Self::OpenRouterOnly => self,
        }
    }

    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Claude,
            2 => Self::OpenRouter,
            3 => Self::ClaudeOnly,
            4 => Self::CodexOnly,
            5 => Self::OpenRouterOnly,
            _ => Self::Race,
        }
    }
}

/// Mode courant, partagé entre le pipeline et l'interface.
#[derive(Debug)]
pub struct ModeCell(AtomicU8);

impl ModeCell {
    pub fn new(mode: Mode) -> Arc<Self> {
        Arc::new(Self(AtomicU8::new(mode as u8)))
    }

    pub fn get(&self) -> Mode {
        Mode::from_u8(self.0.load(Ordering::Relaxed))
    }

    /// Passe au mode suivant et le renvoie.
    pub fn cycle(&self) -> Mode {
        let next = self.get().next();
        self.0.store(next as u8, Ordering::Relaxed);
        next
    }
}

pub struct SwitchBackend {
    mode: Arc<ModeCell>,
    claude: Arc<ClaudeCliBackend>,
    race: FallbackBackend<ClaudeCliBackend, OpenRouterBackend>,
    claude_first: FallbackBackend<ClaudeCliBackend, OpenRouterBackend>,
    openrouter_first: FallbackBackend<OpenRouterBackend, ClaudeCliBackend>,
}

impl SwitchBackend {
    pub fn new(
        mode: Arc<ModeCell>,
        claude: Arc<ClaudeCliBackend>,
        openrouter: Arc<OpenRouterBackend>,
        first_token_timeout: Duration,
    ) -> Self {
        Self {
            mode,
            claude: Arc::clone(&claude),
            race: FallbackBackend::new(
                Arc::clone(&claude),
                Arc::clone(&openrouter),
                first_token_timeout,
                true,
            ),
            claude_first: FallbackBackend::new(
                Arc::clone(&claude),
                Arc::clone(&openrouter),
                first_token_timeout,
                false,
            ),
            openrouter_first: FallbackBackend::new(openrouter, claude, first_token_timeout, false),
        }
    }
}

impl LlmBackend for SwitchBackend {
    fn name(&self) -> &'static str {
        self.mode.get().label()
    }

    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        match self.mode.get() {
            Mode::Race => self.race.stream(prompt).await,
            Mode::Claude => self.claude_first.stream(prompt).await,
            Mode::OpenRouter => self.openrouter_first.stream(prompt).await,
            Mode::ClaudeOnly => self.claude.stream(prompt).await,
            mode => bail!("{} ne passe pas par Claude", mode.label()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_goes_through_the_three_modes() {
        let cell = ModeCell::new(Mode::Race);
        assert_eq!(cell.get(), Mode::Race);
        assert_eq!(cell.cycle(), Mode::Claude);
        assert_eq!(cell.cycle(), Mode::OpenRouter);
        assert_eq!(cell.cycle(), Mode::Race);
        assert_eq!(cell.get(), Mode::Race);
    }

    #[test]
    fn claude_only_cannot_be_left() {
        let cell = ModeCell::new(Mode::ClaudeOnly);
        assert_eq!(cell.get(), Mode::ClaudeOnly);
        assert_eq!(cell.cycle(), Mode::ClaudeOnly);
        assert_eq!(cell.get(), Mode::ClaudeOnly);
    }

    #[test]
    fn a_single_provider_mode_cannot_be_left() {
        for mode in [Mode::OpenRouterOnly, Mode::CodexOnly] {
            assert_eq!(ModeCell::new(mode).cycle(), mode);
        }
    }

    #[test]
    fn labels() {
        assert_eq!(Mode::Race.label(), "course");
        assert_eq!(Mode::Claude.label(), "claude");
        assert_eq!(Mode::OpenRouter.label(), "openrouter");
    }

    #[test]
    fn cell_starts_in_the_given_mode() {
        assert_eq!(ModeCell::new(Mode::OpenRouter).get(), Mode::OpenRouter);
        assert_eq!(ModeCell::new(Mode::Claude).get(), Mode::Claude);
    }
}

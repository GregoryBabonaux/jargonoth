//! Forme des suggestions : une réponse à lire, ou une anti-sèche pour la formuler soi-même.
//! Le choix se change pendant que l'app tourne (raccourci de l'overlay).

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use serde::Deserialize;
use tokio::sync::Notify;

/// Ce qui déclenche une suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, clap::ValueEnum)]
pub enum Detection {
    /// Seulement les questions et les demandes de l'interlocuteur.
    #[serde(rename = "questions")]
    #[value(name = "questions")]
    Questions,
    /// Tout ce qui appelle une réaction : questions, relances d'un mot, objections, problèmes
    /// exposés par l'interlocuteur, invitations à parler.
    #[default]
    #[serde(rename = "discussion")]
    #[value(name = "discussion")]
    Discussion,
}

impl Detection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Questions => "questions seulement",
            Self::Discussion => "discussion",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, clap::ValueEnum)]
pub enum Style {
    /// Une réponse rédigée, à dire telle quelle.
    #[default]
    #[serde(rename = "reponse")]
    #[value(name = "reponse")]
    Answer,
    /// Les notions à aborder, une par ligne : la personne formule la réponse elle-même.
    #[serde(rename = "antiseche")]
    #[value(name = "antiseche")]
    CheatSheet,
}

impl Style {
    pub const ALL: [Self; 2] = [Self::Answer, Self::CheatSheet];

    /// Identifiant stable : config, ligne de commande, événements envoyés à l'interface.
    pub fn id(self) -> &'static str {
        match self {
            Self::Answer => "reponse",
            Self::CheatSheet => "antiseche",
        }
    }

    /// Nom affiché.
    pub fn label(self) -> &'static str {
        match self {
            Self::Answer => "réponse",
            Self::CheatSheet => "anti-sèche",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.id() == id)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Answer => Self::CheatSheet,
            Self::CheatSheet => Self::Answer,
        }
    }

    /// Rang dans [`Style::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::CheatSheet,
            _ => Self::Answer,
        }
    }
}

/// Style courant, partagé entre le pipeline et l'interface.
#[derive(Debug, Default)]
pub struct StyleCell {
    value: AtomicU8,
    changed: Notify,
}

impl StyleCell {
    pub fn new(style: Style) -> Arc<Self> {
        Arc::new(Self {
            value: AtomicU8::new(style as u8),
            changed: Notify::new(),
        })
    }

    pub fn get(&self) -> Style {
        Style::from_u8(self.value.load(Ordering::Relaxed))
    }

    /// Passe à l'autre style et le renvoie.
    pub fn toggle(&self) -> Style {
        let next = self.get().next();
        self.value.store(next as u8, Ordering::Relaxed);
        self.changed.notify_one();
        next
    }

    /// Rend la main au prochain changement de style.
    pub async fn changed(&self) {
        self.changed.notified().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_alternates_between_the_two_styles() {
        let cell = StyleCell::new(Style::Answer);
        assert_eq!(cell.get(), Style::Answer);
        assert_eq!(cell.toggle(), Style::CheatSheet);
        assert_eq!(cell.get(), Style::CheatSheet);
        assert_eq!(cell.toggle(), Style::Answer);
        assert_eq!(StyleCell::default().get(), Style::Answer);
    }

    #[test]
    fn ids_round_trip() {
        for style in Style::ALL {
            assert_eq!(Style::parse(style.id()), Some(style));
            assert_eq!(Style::ALL[style.index()], style);
        }
        assert_eq!(Style::parse("autre"), None);
    }

    #[test]
    fn config_value() {
        #[derive(Deserialize)]
        struct Wrapper {
            style: Style,
        }
        let parsed: Wrapper = toml::from_str("style = \"antiseche\"").unwrap();
        assert_eq!(parsed.style, Style::CheatSheet);
        assert!(toml::from_str::<Wrapper>("style = \"autre\"").is_err());
    }
}

use crate::style::{Detection, Style};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub vad: VadConfig,
    pub stt: SttConfig,
    pub llm: LlmConfig,
    pub assistant: AssistantConfig,
    pub meeting: MeetingConfig,
    pub screen: ScreenConfig,
    pub overlay: OverlayConfig,
    pub admin: AdminConfig,
    pub mcp: McpConfig,
    pub audience: AudienceConfig,
}

/// Mode partagé : ce que voit et entend toute la salle.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AudienceConfig {
    /// Fond de la carte posée sur l'écran, de 0 (transparent) à 1 (opaque).
    pub opacity: f64,
    /// Nom du micro. Vide, ou débranché : celui du système.
    pub microphone: String,
}

impl Default for AudienceConfig {
    fn default() -> Self {
        Self {
            opacity: 0.85,
            microphone: String::new(),
        }
    }
}

impl AudienceConfig {
    /// En dessous, le texte ne se lit plus sur une diapositive claire.
    const READABLE: f64 = 0.7;

    pub fn readable_opacity(&self) -> f64 {
        self.opacity.clamp(Self::READABLE, 1.0)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct McpConfig {
    /// Ce que les IA branchées en MCP peuvent lire.
    pub access: Shared,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shared {
    #[default]
    Nothing,
    /// Réunions et vidéos de l'historique.
    Listenings,
    /// Les entretiens aussi : écoutes, parcours, documents, annonces, dossiers.
    Everything,
}

impl Shared {
    fn id(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::Listenings => "listenings",
            Self::Everything => "everything",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AdminConfig {
    /// Dossier des profils et des sessions.
    pub data_dir: String,
    /// Modèle passé au CLI `claude` pour rédiger les fiches et les dossiers.
    pub claude_model: String,
    /// Modèle OpenRouter utilisé si `claude` échoue.
    pub openrouter_model: String,
    /// Durée maximale d'une génération.
    pub timeout_s: u64,
    /// Langue des menus et des fiches : `fr`, `en`, ou `auto` jusqu'au premier lancement, qui prend
    /// celle de l'ordinateur.
    pub interface: String,
}

impl Default for AdminConfig {
    fn default() -> Self {
        Self {
            data_dir: "data".to_string(),
            claude_model: "sonnet".to_string(),
            openrouter_model: "anthropic/claude-sonnet-5.5".to_string(),
            timeout_s: 180,
            interface: "fr".to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OverlayConfig {
    /// Taille de la fenêtre, en pixels logiques. `height` est la hauteur de départ.
    pub width: f64,
    pub height: f64,
    /// La fenêtre grandit avec son contenu, jusqu'à cette hauteur.
    pub max_height: f64,
    /// Écart avec le bord de l'écran.
    pub margin: f64,
    /// Opacité du fond, de 0 (transparent) à 1 (opaque).
    pub opacity: f64,
    /// Exclut la fenêtre des captures et des partages d'écran.
    pub content_protected: bool,
    pub toggle_shortcut: String,
    pub mode_shortcut: String,
    /// Bascule entre réponse à lire et anti-sèche.
    pub style_shortcut: String,
    pub clear_shortcut: String,
    /// Demande une carte sur ce qui vient d'être dit.
    pub card_shortcut: String,
    pub quit_shortcut: String,
    /// Écrit le journal de chaque écoute réelle (ce qui a été entendu et affiché) dans le
    /// dossier de données, pour pouvoir analyser une session après coup.
    pub journal: bool,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            width: 540.0,
            height: 360.0,
            max_height: 900.0,
            margin: 24.0,
            opacity: 0.92,
            content_protected: true,
            toggle_shortcut: "ctrl+alt+h".to_string(),
            mode_shortcut: "ctrl+alt+b".to_string(),
            style_shortcut: "ctrl+alt+s".to_string(),
            clear_shortcut: "ctrl+alt+c".to_string(),
            card_shortcut: "ctrl+alt+x".to_string(),
            quit_shortcut: "ctrl+alt+q".to_string(),
            journal: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScreenConfig {
    /// Joint une capture d'écran à chaque appel au LLM. Aussi activable avec `--screen`.
    pub enabled: bool,
    /// Capture la première fenêtre visible dont le titre contient ce texte.
    /// Vide : capture un écran entier.
    pub window_title: String,
    /// Écran à capturer quand `window_title` est vide. -1 : écran principal.
    pub monitor: i32,
    /// Zone gardée dans la capture : [gauche, haut, largeur, hauteur] en fractions de 0 à 1.
    /// Vide : toute la capture.
    pub region: Vec<f64>,
    /// Largeur maximale de l'image envoyée, en pixels. 0 : pas de réduction.
    pub max_width: u32,
    pub jpeg_quality: u8,
}

impl Default for ScreenConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            window_title: String::new(),
            monitor: -1,
            region: Vec::new(),
            max_width: 1280,
            jpeg_quality: 80,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AssistantConfig {
    /// Contexte personnel injecté dans le system prompt. Fichier optionnel.
    pub context_file: String,
    /// Durée de transcript envoyée au LLM avec chaque segment.
    pub transcript_window_s: u64,
    /// N'appelle pas le LLM pour un segment qui ne peut pas contenir de question
    /// (ni « ? », ni mot interrogatif, ni tournure de demande).
    pub prefilter: bool,
    /// Deux segments séparés par moins que ce silence appartiennent à la même prise de parole :
    /// leurs réponses s'affichent l'une sous l'autre au lieu de se remplacer.
    pub turn_gap_ms: u64,
    /// Forme des suggestions au démarrage : réponse à lire (`reponse`) ou notions à aborder pour
    /// la formuler soi-même (`antiseche`). Aussi réglable avec `--style`.
    pub style: Style,
    /// Ce qui déclenche une suggestion : `discussion` (tout ce qui appelle une réaction) ou
    /// `questions` (seulement les questions et les demandes). Aussi réglable avec `--detection`.
    pub detection: Detection,
}

impl Default for AssistantConfig {
    fn default() -> Self {
        Self {
            context_file: "context.md".to_string(),
            transcript_window_s: 180,
            prefilter: true,
            turn_gap_ms: 2500,
            style: Style::Answer,
            detection: Detection::Discussion,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MeetingConfig {
    /// Qui écrit les explications et repère les sujets, en réunion et en vidéo.
    pub provider: Provider,
    /// Accord pour envoyer une écoute confidentielle à Codex, donc à OpenAI.
    pub codex_in_codir: bool,
    /// Durée de transcript sur laquelle porte une carte à la demande.
    pub card_window_s: u64,
    /// Modèle de la CLI `claude` pour les cartes.
    pub claude_model: String,
    /// Modèle qui repère, en direct, les sujets à expliquer.
    pub detection_model: String,
    pub codex: ModelPair,
    pub openrouter: ModelPair,
    /// Langue des explications.
    pub language: Written,
}

/// Langue dans laquelle les explications sont écrites.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Written {
    #[default]
    Fr,
    En,
}

impl Written {
    fn id(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Claude,
    Codex,
    OpenRouter,
}

impl Provider {
    /// Nom de la section du fichier de configuration.
    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::OpenRouter => "openrouter",
        }
    }
}

/// Modèle qui explique et modèle qui repère.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelPair {
    pub card: String,
    pub detection: String,
}

impl ModelPair {
    pub fn new(card: &str, detection: &str) -> Self {
        Self {
            card: card.to_string(),
            detection: detection.to_string(),
        }
    }
}

impl MeetingConfig {
    pub fn models(&self, provider: Provider) -> ModelPair {
        match provider {
            Provider::Claude => ModelPair::new(&self.claude_model, &self.detection_model),
            Provider::Codex => self.codex.clone(),
            Provider::OpenRouter => self.openrouter.clone(),
        }
    }

    /// Fournisseur réellement utilisé. Une écoute confidentielle ne va jamais chez OpenRouter, et
    /// chez Codex seulement avec un accord explicite.
    pub fn provider_for(&self, confidential: bool) -> Provider {
        match self.provider {
            _ if !confidential => self.provider,
            Provider::Codex if self.codex_in_codir => Provider::Codex,
            _ => Provider::Claude,
        }
    }
}

impl Default for MeetingConfig {
    fn default() -> Self {
        Self {
            provider: Provider::default(),
            codex_in_codir: false,
            card_window_s: 180,
            claude_model: "claude-opus-5-6".to_string(),
            detection_model: "claude-sonnet-5-6".to_string(),
            codex: ModelPair::new("gpt-6.2-sol", "gpt-6-luna"),
            openrouter: ModelPair::new(
                "anthropic/claude-sonnet-5.5",
                "anthropic/claude-sonnet-5.5",
            ),
            language: Written::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LlmConfig {
    /// Délai maximal avant le premier token, par backend.
    pub first_token_timeout_ms: u64,
    /// Lance les deux backends en parallèle et garde le premier qui répond.
    pub race: bool,
    pub claude: ClaudeConfig,
    pub openrouter: OpenRouterConfig,
    pub codex: CodexConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CodexConfig {
    /// Nom ou chemin du programme. Sans lui, celui de l'app de bureau est cherché.
    pub command: String,
}

impl Default for CodexConfig {
    fn default() -> Self {
        Self {
            command: "codex".to_string(),
        }
    }
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            first_token_timeout_ms: 3000,
            race: true,
            claude: ClaudeConfig::default(),
            openrouter: OpenRouterConfig::default(),
            codex: CodexConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClaudeConfig {
    pub command: String,
    pub model: String,
    /// Valeur passée à `--effort`. Vide : le flag n'est pas passé.
    /// "low" évite la phase de réflexion, qui retarde le premier token de 1 à 1,5 s.
    pub effort: String,
    /// Nombre d'appels servis par un même process avant son remplacement.
    pub respawn_every: u32,
    /// Retard artificiel avant l'envoi, pour tester la bascule. 0 en usage normal.
    pub debug_delay_ms: u64,
}

impl Default for ClaudeConfig {
    fn default() -> Self {
        Self {
            command: "claude".to_string(),
            model: "haiku".to_string(),
            effort: "low".to_string(),
            respawn_every: 1,
            debug_delay_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OpenRouterConfig {
    pub endpoint: String,
    pub model: String,
    pub max_tokens: u32,
    /// false : demande au modèle de répondre sans phase de réflexion.
    pub reasoning: bool,
    pub connect_timeout_ms: u64,
}

impl Default for OpenRouterConfig {
    fn default() -> Self {
        Self {
            endpoint: "https://openrouter.ai/api/v1/chat/completions".to_string(),
            model: "anthropic/claude-haiku-5.5".to_string(),
            max_tokens: 400,
            reasoning: false,
            connect_timeout_ms: 5000,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VadConfig {
    pub threshold: f32,
    pub end_silence_ms: u32,
    pub min_speech_ms: u32,
    pub max_segment_ms: u32,
    /// Au-delà de cette durée, un silence plus court suffit à fermer le segment.
    pub soft_max_ms: u32,
    /// Silence qui ferme un segment ayant dépassé `soft_max_ms`.
    pub soft_silence_ms: u32,
    pub pre_roll_ms: u32,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            threshold: 0.5,
            end_silence_ms: 500,
            min_speech_ms: 500,
            max_segment_ms: 12_000,
            soft_max_ms: 5_000,
            soft_silence_ms: 250,
            pre_roll_ms: 200,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SttConfig {
    pub backend: SttBackend,
    pub endpoint: String,
    pub model: String,
    /// Langue parlée (`fr`, `en`…), ou `auto`.
    pub language: String,
    pub warmup: bool,
    pub timeout_ms: u64,
    /// N'accepte qu'un fournisseur qui ne conserve pas l'audio.
    pub zero_retention: bool,
    pub local: LocalSttConfig,
}

/// Où l'audio est transcrit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SttBackend {
    /// Sur cette machine, avec whisper.cpp.
    Local,
    #[default]
    OpenRouter,
}

impl SttBackend {
    fn id(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::OpenRouter => "openrouter",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LocalSttConfig {
    /// Dossier du modèle, et de `whisper-server` s'il n'est pas dans le PATH.
    pub dir: String,
    pub model: String,
}

impl Default for LocalSttConfig {
    fn default() -> Self {
        Self {
            dir: "whisper".to_string(),
            model: "ggml-large-v3-turbo-q5_0.bin".to_string(),
        }
    }
}

impl Default for SttConfig {
    fn default() -> Self {
        Self {
            backend: SttBackend::default(),
            endpoint: "https://openrouter.ai/api/v1/audio/transcriptions".to_string(),
            model: "mistralai/voxtral-mini-transcribe-3-0".to_string(),
            language: "fr".to_string(),
            warmup: true,
            timeout_ms: 15_000,
            zero_retention: false,
            local: LocalSttConfig::default(),
        }
    }
}

impl Config {
    /// Charge le fichier s'il existe, sinon renvoie les valeurs par défaut.
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            tracing::warn!(
                "{} introuvable, valeurs par défaut utilisées",
                path.display()
            );
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("lecture de {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("analyse de {}", path.display()))
    }
}

/// Pour ouvrir la fenêtre même si le fichier est illisible : valeurs par défaut et message d'erreur.
pub fn load_or_default(path: &Path) -> (Config, Option<String>) {
    match Config::load(path) {
        Ok(cfg) => (cfg, None),
        Err(err) => (Config::default(), Some(format!("{err:#}"))),
    }
}

/// Enregistre des valeurs (chemin dans le fichier, valeur), sans toucher au reste ni aux commentaires.
pub fn save_values(path: &Path, values: &[(&[&str], toml_edit::Value)]) -> Result<()> {
    let mut text = if path.exists() {
        std::fs::read_to_string(path).with_context(|| format!("lecture de {}", path.display()))?
    } else {
        String::new()
    };
    for (keys, value) in values {
        text = with_value(&text, keys, value.clone())
            .with_context(|| format!("modification de {}", path.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("écriture de {}", path.display()))
}

fn with_value(text: &str, keys: &[&str], mut value: toml_edit::Value) -> Result<String> {
    let mut doc: toml_edit::DocumentMut = text.parse()?;
    let (key, sections) = keys.split_last().context("clé vide")?;
    let mut table = doc.as_table_mut();
    for name in sections {
        table = table
            .entry(name)
            .or_insert(toml_edit::table())
            .as_table_mut()
            .with_context(|| format!("[{name}] n'est pas une section"))?;
    }
    if let Some(old) = table.get(key).and_then(|item| item.as_value()) {
        *value.decor_mut() = old.decor().clone();
    }
    table[*key] = toml_edit::Item::Value(value);
    Ok(doc.to_string())
}

pub fn save_stt_backend(path: &Path, backend: SttBackend) -> Result<()> {
    save_values(path, &[(&["stt", "backend"], backend.id().into())])
}

/// Langues proposées dans Réglages pour ce qui est écouté.
const HEARD: [&str; 3] = ["fr", "en", AUTO];
/// La transcription reconnaît elle-même la langue.
pub const AUTO: &str = "auto";

pub fn save_languages(
    path: &Path,
    interface: Written,
    heard: &str,
    written: Written,
) -> Result<()> {
    if !HEARD.contains(&heard) {
        bail!("langue inconnue : « {heard} »");
    }
    save_values(
        path,
        &[
            (&["admin", "interface"], interface.id().into()),
            (&["stt", "language"], heard.into()),
            (&["meeting", "language"], written.id().into()),
        ],
    )
}

pub fn save_mcp(path: &Path, access: Shared) -> Result<()> {
    save_values(path, &[(&["mcp", "access"], access.id().into())])
}

pub fn save_content_protected(path: &Path, hidden: bool) -> Result<()> {
    save_values(path, &[(&["overlay", "content_protected"], hidden.into())])
}

pub fn save_audience(path: &Path, microphone: &str, opacity: f64) -> Result<()> {
    save_values(
        path,
        &[
            (&["audience", "microphone"], microphone.into()),
            (&["audience", "opacity"], opacity.into()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_audience_settings_are_added_to_an_older_file() {
        let path = std::env::temp_dir().join(format!("visio-salle-{}.toml", std::process::id()));
        std::fs::write(&path, "[overlay]\nopacity = 0.5\n").unwrap();
        assert_eq!(Config::load(&path).unwrap().audience.opacity, 0.85);
        save_audience(&path, "Micro \"de table\"", 0.2).unwrap();
        let cfg = Config::load(&path).unwrap();
        assert_eq!(cfg.audience.microphone, "Micro \"de table\"");
        assert_eq!(cfg.audience.readable_opacity(), 0.7);
        assert_eq!(cfg.overlay.opacity, 0.5);
        std::fs::remove_file(&path).unwrap();
    }

    fn with_stt_backend(text: &str, backend: SttBackend) -> Result<String> {
        with_value(text, &["stt", "backend"], backend.id().into())
    }

    #[test]
    fn the_overlay_can_be_shown_in_captures_and_hidden_again() {
        let path = std::env::temp_dir().join(format!("visio-overlay-{}.toml", std::process::id()));
        std::fs::write(&path, include_str!("../config.toml")).unwrap();
        for hidden in [false, true] {
            save_content_protected(&path, hidden).unwrap();
            assert_eq!(
                Config::load(&path).unwrap().overlay.content_protected,
                hidden
            );
        }
        // Ligne à ligne : l'enregistrement remplace les fins de ligne Windows.
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(saved.lines().eq(include_str!("../config.toml").lines()));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn languages_are_saved_and_checked() {
        let path = std::env::temp_dir().join(format!("visio-langues-{}.toml", std::process::id()));
        std::fs::write(&path, include_str!("../config.toml")).unwrap();
        assert_eq!(Config::load(&path).unwrap().meeting.language, Written::Fr);
        // Livré « auto » ; un réglage d'avant ce choix reste en français.
        assert_eq!(Config::load(&path).unwrap().admin.interface, "auto");
        assert_eq!(Config::default().admin.interface, "fr");
        save_languages(&path, Written::En, "auto", Written::En).unwrap();
        assert!(save_languages(&path, Written::Fr, "xx", Written::Fr).is_err());
        let cfg = Config::load(&path).unwrap();
        assert_eq!(
            (
                &*cfg.admin.interface,
                &*cfg.stt.language,
                cfg.meeting.language
            ),
            ("en", "auto", Written::En)
        );
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_confidential_meeting_never_goes_to_openrouter() {
        let mut m = MeetingConfig {
            provider: Provider::OpenRouter,
            ..Default::default()
        };
        assert_eq!(m.provider_for(true), Provider::Claude);
        assert_eq!(m.provider_for(false), Provider::OpenRouter);
        m.provider = Provider::Codex;
        assert_eq!(m.provider_for(true), Provider::Claude);
        m.codex_in_codir = true;
        assert_eq!(m.provider_for(true), Provider::Codex);
    }

    #[test]
    fn a_nested_value_is_saved_without_touching_comments() {
        let shipped = include_str!("../config.toml");
        let text = with_value(shipped, &["meeting", "codex", "card"], "gpt-x".into()).unwrap();
        assert!(text.contains("# Paramètres de Jargonoth."));
        let cfg: Config = toml::from_str(&text).unwrap();
        assert_eq!(cfg.meeting.codex.card, "gpt-x");
        // Fichier d'avant ces réglages : la section est créée.
        let old = "[meeting]\ncard_window_s = 60 # gardé\n";
        let text = with_value(old, &["meeting", "provider"], "codex".into()).unwrap();
        assert!(text.contains("60 # gardé"));
        let cfg: Config = toml::from_str(&text).unwrap();
        assert_eq!(cfg.meeting.provider, Provider::Codex);
    }

    #[test]
    fn partial_file_keeps_defaults() {
        let cfg: Config = toml::from_str("[vad]\nend_silence_ms = 400\n").unwrap();
        assert_eq!(cfg.vad.end_silence_ms, 400);
        assert_eq!(cfg.vad.min_speech_ms, 500);
        assert_eq!(cfg.stt.language, "fr");
    }

    #[test]
    fn transcription_choice_is_saved_without_touching_the_rest() {
        let shipped = include_str!("../config.toml");
        for backend in [SttBackend::OpenRouter, SttBackend::Local] {
            let text = with_stt_backend(shipped, backend).unwrap();
            let cfg: Config = toml::from_str(&text).unwrap();
            assert_eq!(cfg.stt.backend, backend);
            let changed = shipped.lines().zip(text.lines()).filter(|(a, b)| a != b);
            assert!(changed.count() <= 1);
            assert_eq!(shipped.lines().count(), text.lines().count());
        }
        let cfg: Config =
            toml::from_str(&with_stt_backend("", SttBackend::Local).unwrap()).unwrap();
        assert_eq!(cfg.stt.backend, SttBackend::Local);
        // Une configuration d'avant ce choix continue de passer par OpenRouter.
        let old: Config = toml::from_str("[stt]\nlanguage = \"fr\"\n").unwrap();
        assert_eq!(old.stt.backend, SttBackend::OpenRouter);
    }

    #[test]
    fn a_broken_file_is_reported_and_left_alone() {
        let path = std::env::temp_dir().join(format!("visio-casse-{}.toml", std::process::id()));
        std::fs::write(&path, "[vad\n").unwrap();
        let (cfg, error) = load_or_default(&path);
        assert_eq!(cfg.vad.end_silence_ms, 500);
        assert!(error.unwrap().contains("analyse de"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[vad\n");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn unknown_key_is_rejected() {
        assert!(toml::from_str::<Config>("[vad]\nend_silence = 400\n").is_err());
    }

    #[test]
    fn repo_config_file_parses() {
        let text = include_str!("../config.toml");
        let cfg: Config = toml::from_str(text).unwrap();
        assert_eq!(cfg.stt.model, "mistralai/voxtral-mini-transcribe-3-0");
        assert_eq!(cfg.assistant.context_file, "context.md");
        assert!(!cfg.screen.enabled);
        assert!(cfg.overlay.content_protected);
        assert_eq!(cfg.admin.data_dir, "data");
        assert_eq!(cfg.admin.claude_model, "sonnet");
        assert_eq!(cfg.overlay.toggle_shortcut, "ctrl+alt+h");
        assert_eq!(cfg.screen.max_width, 1280);
        assert_eq!(cfg.assistant.transcript_window_s, 180);
        assert!(cfg.assistant.prefilter);
        assert_eq!(cfg.assistant.turn_gap_ms, 2500);
        assert_eq!(cfg.assistant.style, Style::Answer);
        assert_eq!(cfg.assistant.detection, Detection::Discussion);
        assert_eq!(cfg.overlay.style_shortcut, "ctrl+alt+s");
        assert_eq!(cfg.llm.first_token_timeout_ms, 3000);
        assert!(cfg.llm.race);
        assert_eq!(cfg.meeting.card_window_s, 180);
        assert_eq!(cfg.meeting.claude_model, "claude-opus-5-6");
        assert_eq!(cfg.meeting.provider, Provider::Claude);
        assert!(!cfg.meeting.codex_in_codir);
        for provider in [Provider::Codex, Provider::OpenRouter] {
            let default = MeetingConfig::default().models(provider);
            assert_eq!(cfg.meeting.models(provider), default);
        }
        assert_eq!(cfg.overlay.card_shortcut, "ctrl+alt+x");
        assert_eq!(cfg.llm.claude.respawn_every, 1);
        assert_eq!(cfg.llm.claude.effort, "low");
        assert!(!cfg.llm.openrouter.reasoning);
        assert_eq!(cfg.llm.claude.debug_delay_ms, 0);
        assert_eq!(cfg.llm.openrouter.model, "anthropic/claude-haiku-5.5");
    }
}

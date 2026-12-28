//! Commandes de la page Réglages, et ce qu'il faut pour qu'une écoute puisse démarrer.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use tauri::Emitter;

use crate::admin::{AdminState, CommandResult, text};
use crate::categories::{self, Category};
use crate::config::{Config, ModelPair, Provider, SttBackend, save_values};
use crate::groups::{self, Group};
use crate::live;
use crate::llm::ai::Ai;
use crate::llm::{codex, in_path, openrouter};
use crate::meeting::{self, Field, Shown};
use crate::models::{self, HfFile, Offer};
use crate::stt::{API_KEY_VAR, local};

type State<'a> = tauri::State<'a, AdminState>;

fn load(state: &State) -> Result<Config> {
    Config::load(&state.config_path)
}

// ---------------------------------------------------------------- IA

#[derive(Serialize)]
pub struct AiSettings {
    provider: Provider,
    claude: ModelPair,
    codex: ModelPair,
    openrouter: ModelPair,
    codex_in_codir: bool,
    /// La clé elle-même n'est jamais envoyée à la page.
    has_key: bool,
    /// Ce qui manque à chaque fournisseur, vide s'il est prêt.
    missing: [(Provider, String); 3],
}

fn missing(cfg: &Config, provider: Provider) -> String {
    match provider {
        Provider::Claude => match in_path(&cfg.llm.claude.command) {
            None => "Claude introuvable : installer Claude Code et s'y connecter".to_string(),
            // Un script ne peut pas recevoir une consigne de plusieurs lignes.
            Some(p) if p.extension().is_some_and(|e| e == "cmd") => {
                "Claude Code est installé avec npm : installer sa version native".to_string()
            }
            Some(_) => String::new(),
        },
        Provider::Codex => codex::locate(&cfg.llm.codex.command)
            .err()
            .map(|err| err.to_string())
            .unwrap_or_default(),
        Provider::OpenRouter if openrouter::api_key().is_none() => {
            "Clé OpenRouter à renseigner".to_string()
        }
        _ => String::new(),
    }
}

fn ai_settings_for(cfg: &Config) -> AiSettings {
    let meeting = &cfg.meeting;
    AiSettings {
        provider: meeting.provider,
        claude: meeting.models(Provider::Claude),
        codex: meeting.models(Provider::Codex),
        openrouter: meeting.models(Provider::OpenRouter),
        codex_in_codir: meeting.codex_in_codir,
        has_key: openrouter::api_key().is_some(),
        missing: [Provider::Claude, Provider::Codex, Provider::OpenRouter]
            .map(|p| (p, missing(cfg, p))),
    }
}

#[tauri::command]
pub fn ai_settings(state: State) -> CommandResult<AiSettings> {
    text(load(&state).map(|cfg| ai_settings_for(&cfg)))
}

#[tauri::command]
pub fn save_ai(
    state: State,
    provider: Provider,
    models: ModelPair,
    codex_in_codir: bool,
) -> CommandResult<()> {
    text((|| {
        let (card, detection) = (models.card.trim(), models.detection.trim());
        if card.is_empty() || detection.is_empty() {
            bail!("choisir un modèle pour expliquer et un pour repérer");
        }
        let id = provider.id();
        let (card_key, detection_key): (&[&str], &[&str]) = match provider {
            Provider::Claude => (
                &["meeting", "claude_model"],
                &["meeting", "detection_model"],
            ),
            _ => (&["meeting", id, "card"], &["meeting", id, "detection"]),
        };
        save_values(
            &state.config_path,
            &[
                (&["meeting", "provider"], id.into()),
                (&["meeting", "codex_in_codir"], codex_in_codir.into()),
                (card_key, card.into()),
                (detection_key, detection.into()),
            ],
        )
    })())
}

/// Contenu du fichier `.env` avec cette clé, le reste inchangé.
fn with_key(env: &str, key: &str) -> Result<String> {
    let key = key.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    if key.is_empty() || !key.chars().all(allowed) {
        bail!("cette clé contient des caractères inattendus");
    }
    let line = format!("{API_KEY_VAR}={key}");
    let mut lines: Vec<&str> = env.lines().collect();
    let place = lines
        .iter()
        .position(|l| l.split('=').next().map(str::trim) == Some(API_KEY_VAR));
    match place {
        Some(i) => lines[i] = &line,
        None => lines.push(&line),
    }
    Ok(lines.join("\n") + "\n")
}

/// Clé enregistrée dans ce fichier `.env`.
pub fn saved_key(path: &Path) -> Option<String> {
    let (_, key) = dotenvy::from_path_iter(path)
        .ok()?
        .flatten()
        .filter(|(name, key)| name == API_KEY_VAR && !key.trim().is_empty())
        .last()?;
    Some(key)
}

#[tauri::command]
pub fn save_api_key(key: String) -> CommandResult<()> {
    text((|| {
        let path = Path::new(".env");
        let old = match std::fs::read_to_string(path) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
            other => other.context("lecture de .env")?,
        };
        std::fs::write(path, with_key(&old, &key)?).context("écriture de .env")?;
        openrouter::set_api_key(key.trim().to_string());
        Ok(())
    })())
}

#[derive(Serialize)]
pub struct ModelChoice {
    id: String,
    label: String,
}

/// Modèles essayés avec cette app, par rôle.
const TESTED_CARD: [&str; 2] = ["claude-opus-5-6", "gpt-6.2-sol"];
const TESTED_DETECTION: [&str; 4] = [
    "claude-opus-5-6",
    "claude-sonnet-5-6",
    "gpt-6.2-sol",
    "gpt-6-luna",
];

#[derive(Serialize)]
pub struct ModelList {
    models: Vec<ModelChoice>,
    tested_card: &'static [&'static str],
    tested_detection: &'static [&'static str],
    /// À signaler à la personne, vide sinon.
    warning: String,
}

fn openrouter_choices(list: &serde_json::Value) -> Vec<ModelChoice> {
    let price = |v: &serde_json::Value| {
        let dollars: f64 = v.as_str().and_then(|p| p.parse().ok()).unwrap_or(0.0);
        dollars * 1e6
    };
    let writes_text = |m: &&serde_json::Value| {
        let kinds = m["architecture"]["output_modalities"].as_array();
        kinds.is_some_and(|k| k.iter().any(|v| v == "text"))
    };
    let mut choices: Vec<ModelChoice> = list["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(writes_text)
        .filter_map(|m| {
            Some(ModelChoice {
                id: m["id"].as_str()?.to_string(),
                label: format!(
                    "{} ({:.2} $ / {:.2} $ par million de tokens)",
                    m["name"].as_str()?,
                    price(&m["pricing"]["prompt"]),
                    price(&m["pricing"]["completion"])
                ),
            })
        })
        .collect();
    choices.sort_by(|a, b| a.id.cmp(&b.id));
    choices
}

#[tauri::command]
pub async fn ai_models(state: State<'_>, provider: Provider) -> CommandResult<ModelList> {
    let cfg = text(load(&state))?;
    let mut warning = String::new();
    let plain = |id: &str| ModelChoice {
        id: id.to_string(),
        label: String::new(),
    };
    let models = match provider {
        Provider::Claude => ["claude-opus-5-6", "claude-sonnet-5-6", "claude-haiku-5-5"]
            .map(plain)
            .into(),
        Provider::Codex => {
            let server = codex::CodexServer::shared(&cfg.llm.codex.command);
            let ids = text(server.models().await)?;
            let files = server.personal_instructions(&cfg.meeting.codex.card).await;
            if let Ok(files) = files
                && !files.is_empty()
            {
                warning = format!(
                    "Codex ajoute vos consignes personnelles à chaque explication : {}",
                    files.join(", ")
                );
            }
            ids.iter().map(|id| plain(id)).collect()
        }
        Provider::OpenRouter => text(
            async {
                let url = "https://openrouter.ai/api/v1/models";
                let list = models::client()?.get(url).send().await?;
                anyhow::Ok(openrouter_choices(&list.error_for_status()?.json().await?))
            }
            .await,
        )?,
    };
    Ok(ModelList {
        models,
        tested_card: &TESTED_CARD,
        tested_detection: &TESTED_DETECTION,
        warning,
    })
}

#[derive(Serialize)]
pub struct Trial {
    card_ms: u64,
    fields: Vec<Field>,
    detection_ms: u64,
    subject: Option<String>,
}

/// Un repérage sur la dernière phrase, puis une explication.
async fn trial(
    cfg: &Config,
    provider: Provider,
    models: &ModelPair,
    category: &Category,
    lines: &[String],
) -> Result<Trial> {
    const LIMIT: Duration = Duration::from_secs(45);
    let last = lines.last().context("aucune phrase à essayer")?;
    let trial = async {
        let detection = Ai::alone(cfg, provider, &models.detection)?;
        let started = Instant::now();
        let subject = live::detect_once(&detection, category, cfg.meeting.language, last).await?;
        let detection_ms = started.elapsed().as_millis() as u64;
        let card = Ai::alone(cfg, provider, &models.card)?;
        let system = meeting::system_prompt(cfg, Some(category));
        let started = Instant::now();
        let fields = meeting::generate(
            &card,
            &system,
            lines,
            &Shown::default(),
            None,
            cfg.meeting.language,
            |_| {},
        )
        .await?;
        Ok(Trial {
            card_ms: started.elapsed().as_millis() as u64,
            fields,
            detection_ms,
            subject,
        })
    };
    let done = tokio::time::timeout(LIMIT, trial).await;
    done.context("pas de réponse à temps").and_then(|r| r)
}

/// Essaie des modèles sur des phrases inventées.
#[tauri::command]
pub async fn try_ai(
    state: State<'_>,
    provider: Provider,
    models: ModelPair,
) -> CommandResult<Trial> {
    let lines = [
        "Sur la base de données, les écritures ralentissent depuis lundi.",
        "Je propose un index partiel sur les commandes non payées, ça évite de toucher au reste.",
    ]
    .map(str::to_string);
    let cfg = text(load(&state))?;
    let category = &categories::originals()[0];
    text(trial(&cfg, provider, &models, category, &lines).await)
}

// ---------------------------------------------------------------- catégories

#[derive(Serialize)]
pub struct Categories {
    list: Vec<Category>,
    /// Une catégorie d'origine manque ou a changé : proposer de les rétablir.
    altered: bool,
}

#[tauri::command]
pub fn categories(state: State) -> CommandResult<Categories> {
    let list = text(load(&state).and_then(|cfg| categories::load(&categories::path(&cfg))))?;
    Ok(Categories {
        altered: categories::altered(&list),
        list,
    })
}

#[tauri::command]
pub fn save_category(state: State, category: Category) -> CommandResult<()> {
    text(load(&state).and_then(|cfg| categories::save(&categories::path(&cfg), category)))
}

/// Les groupes à qui l'on donne cours.
#[tauri::command]
pub fn groups(state: State) -> CommandResult<Vec<Group>> {
    text(load(&state).and_then(|cfg| groups::load(&groups::path(&cfg))))
}

#[tauri::command]
pub fn save_group(state: State, group: Group) -> CommandResult<Group> {
    text(load(&state).and_then(|cfg| groups::save(&groups::path(&cfg), group)))
}

#[tauri::command]
pub fn delete_group(state: State, id: String) -> CommandResult<()> {
    text(load(&state).and_then(|cfg| groups::delete(&groups::path(&cfg), &id)))
}

/// Ce que l'enseignant a coché à la fin d'un cours.
#[tauri::command]
pub fn learn(state: State, id: String, words: Vec<String>) -> CommandResult<()> {
    text(load(&state).and_then(|cfg| groups::learn(&groups::path(&cfg), &id, &words)))
}

#[tauri::command]
pub fn delete_category(state: State, id: String) -> CommandResult<()> {
    text(load(&state).and_then(|cfg| categories::delete(&categories::path(&cfg), &id)))
}

#[tauri::command]
pub fn restore_categories(state: State) -> CommandResult<()> {
    text(load(&state).and_then(|cfg| categories::restore(&categories::path(&cfg))))
}

/// Essaie une catégorie, enregistrée ou non, sur une phrase de la personne.
#[tauri::command]
pub async fn try_category(
    state: State<'_>,
    category: Category,
    said: String,
) -> CommandResult<Trial> {
    let cfg = text(load(&state))?;
    let provider = cfg.meeting.provider_for(category.confidential);
    let models = cfg.meeting.models(provider);
    let lines: Vec<String> = Some(said.trim().to_string())
        .filter(|s| !s.is_empty())
        .into_iter()
        .collect();
    text(trial(&cfg, provider, &models, &category, &lines).await)
}

// ---------------------------------------------------------------- Whisper

/// Un téléchargement à la fois ; `true` demande son arrêt.
static DOWNLOAD: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

struct Slot(Arc<AtomicBool>);

impl Slot {
    fn take() -> Result<Self> {
        let mut current = DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner());
        if current.is_some() {
            bail!("un téléchargement est déjà en cours");
        }
        let cancel = Arc::<AtomicBool>::default();
        *current = Some(Arc::clone(&cancel));
        Ok(Self(cancel))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        *DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

#[tauri::command]
pub fn cancel_download() {
    if let Some(cancel) = &*DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner()) {
        cancel.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone, Serialize)]
struct Progress {
    name: String,
    done: u64,
    total: Option<u64>,
}

/// Prévient la page, dix fois par seconde au plus.
fn reporter(window: tauri::WebviewWindow, name: String) -> impl Fn(u64, Option<u64>) {
    let last = Mutex::new(None::<Instant>);
    move |done, total| {
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        if Some(done) == total || last.is_none_or(|t| t.elapsed() > Duration::from_millis(100)) {
            *last = Some(Instant::now());
            let name = name.clone();
            let _ = window.emit("telechargement", Progress { name, done, total });
        }
    }
}

fn whisper_dir(cfg: &Config) -> PathBuf {
    PathBuf::from(&cfg.stt.local.dir)
}

#[derive(Serialize)]
pub struct WhisperModels {
    used: String,
    installed: Vec<models::Installed>,
    /// Modèles proposés qui ne sont pas encore là.
    catalog: Vec<Offer>,
}

#[tauri::command]
pub fn whisper_models(state: State) -> CommandResult<WhisperModels> {
    let cfg = text(load(&state))?;
    let installed = models::installed(&whisper_dir(&cfg));
    let catalog = models::CATALOG
        .iter()
        .map(models::Entry::offer)
        .filter(|o| !installed.iter().any(|i| i.name == o.name))
        .collect();
    Ok(WhisperModels {
        used: cfg.stt.local.model,
        installed,
        catalog,
    })
}

#[tauri::command]
pub async fn hf_files(input: String) -> CommandResult<Vec<Offer>> {
    text(models::offers(&input).await)
}

async fn fetch_model(window: tauri::WebviewWindow, dir: &Path, offer: &Offer) -> Result<()> {
    let slot = Slot::take()?;
    let file = HfFile::new(&offer.repo, &offer.file)?;
    let name = models::local_name(&file);
    let report = reporter(window, name.clone());
    let sha256 = Some(offer.sha256.as_str()).filter(|s| !s.is_empty());
    models::download(
        &file.url(),
        &dir.join(name),
        sha256,
        true,
        report,
        Arc::clone(&slot.0),
    )
    .await
}

#[tauri::command]
pub async fn get_model(
    window: tauri::WebviewWindow,
    state: State<'_>,
    offer: Offer,
) -> CommandResult<()> {
    let cfg = text(load(&state))?;
    text(fetch_model(window, &whisper_dir(&cfg), &offer).await)
}

#[tauri::command]
pub fn use_model(state: State, name: String) -> CommandResult<()> {
    text((|| {
        let cfg = load(&state)?;
        models::usable(&whisper_dir(&cfg), &name)?;
        save_values(
            &state.config_path,
            &[(&["stt", "local", "model"], name.into())],
        )
    })())
}

#[tauri::command]
pub fn delete_model(state: State, name: String) -> CommandResult<()> {
    text((|| {
        let cfg = load(&state)?;
        models::delete(&whisper_dir(&cfg), &name, &cfg.stt.local.model)
    })())
}

// ---------------------------------------------------------------- premier lancement

#[derive(Serialize)]
pub struct Readiness {
    /// Fournisseur utilisé, et celui d'une catégorie confidentielle.
    usual: Provider,
    confidential: Provider,
    /// Ce qui manque à chacun des fournisseurs utilisés, absent si rien ne manque.
    ai_missing: Vec<(Provider, String)>,
    /// Ce qui manque à la transcription, vide si elle est prête.
    transcription_missing: String,
    /// Le son partirait chez OpenRouter : interdit pour une catégorie confidentielle.
    online_audio: bool,
    /// L'app sait installer ce qui manque : taille à télécharger, en octets.
    setup_bytes: Option<u64>,
    nvidia: bool,
}

/// Moteur et modèle à installer, s'il en manque.
fn to_install(cfg: &Config) -> (Option<models::Engine>, Option<Offer>) {
    let nvidia = models::has_nvidia();
    let engine = (cfg!(windows) && local::program(&cfg.stt.local).is_none())
        .then(|| models::engine_for(nvidia));
    let model = models::usable(&whisper_dir(cfg), &cfg.stt.local.model)
        .is_err()
        // Sans carte NVIDIA, le modèle par défaut serait trop lent.
        .then(|| models::CATALOG[usize::from(!nvidia && cfg!(windows))].offer());
    (engine, model)
}

#[tauri::command]
pub fn readiness(state: State) -> CommandResult<Readiness> {
    let cfg = text(load(&state))?;
    let [usual, confidential] = [false, true].map(|c| cfg.meeting.provider_for(c));
    let mut ai_missing = vec![(usual, missing(&cfg, usual))];
    if confidential != usual {
        ai_missing.push((confidential, missing(&cfg, confidential)));
    }
    ai_missing.retain(|(_, gap)| !gap.is_empty());
    let transcription_missing = match cfg.stt.backend {
        SttBackend::Local => local::locate(&cfg.stt.local)
            .err()
            .map(|err| format!("{err:#}"))
            .unwrap_or_default(),
        SttBackend::OpenRouter if openrouter::api_key().is_none() => {
            "Clé OpenRouter à renseigner".to_string()
        }
        SttBackend::OpenRouter => String::new(),
    };
    let (engine, model) = to_install(&cfg);
    let bytes = engine.map_or(0, |e| e.bytes) + model.map_or(0, |m| m.bytes);
    let local = cfg.stt.backend == SttBackend::Local && !transcription_missing.is_empty();
    let can_install = local && (cfg!(windows) || local::program(&cfg.stt.local).is_some());
    Ok(Readiness {
        usual,
        confidential,
        ai_missing,
        transcription_missing,
        online_audio: cfg.stt.backend == SttBackend::OpenRouter,
        setup_bytes: (can_install && bytes > 0).then_some(bytes),
        nvidia: models::has_nvidia(),
    })
}

/// Installe le moteur et le modèle qui manquent.
#[tauri::command]
pub async fn setup_transcription(
    window: tauri::WebviewWindow,
    state: State<'_>,
) -> CommandResult<()> {
    let result = async {
        let cfg = load(&state)?;
        let dir = whisper_dir(&cfg);
        let (engine, model) = to_install(&cfg);
        if let Some(engine) = engine {
            let slot = Slot::take()?;
            let archive = dir.join("moteur.zip");
            let report = reporter(window.clone(), "moteur de transcription".to_string());
            let cancel = Arc::clone(&slot.0);
            models::download(
                engine.url,
                &archive,
                Some(engine.sha256),
                false,
                report,
                cancel,
            )
            .await?;
            let (from, to) = (archive.clone(), dir.clone());
            let unpacked =
                tokio::task::spawn_blocking(move || models::unpack_engine(&from, &to)).await;
            let _ = std::fs::remove_file(&archive);
            unpacked??;
        }
        if let Some(offer) = model {
            fetch_model(window, &dir, &offer).await?;
            save_values(
                &state.config_path,
                &[(&["stt", "local", "model"], offer.name.into())],
            )?;
        }
        Ok(())
    };
    text(result.await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_key_replaces_the_old_line_only() {
        let text = with_key("AUTRE=1\nOPENROUTER_API_KEY=ancienne\n", " nouvelle ").unwrap();
        assert_eq!(text, "AUTRE=1\nOPENROUTER_API_KEY=nouvelle\n");
        assert_eq!(with_key("", "k").unwrap(), "OPENROUTER_API_KEY=k\n");
        assert!(with_key("", "a\nB=1").is_err());
        assert!(with_key("", "  ").is_err());
    }

    #[test]
    fn the_saved_key_is_found_whatever_the_line_looks_like() {
        let file = std::env::temp_dir().join(format!("visio-cle-{}.env", std::process::id()));
        assert_eq!(saved_key(&file), None);
        let env = with_key("export OPENROUTER_API_KEY=ancienne\nAUTRE=1\n", "nouvelle").unwrap();
        std::fs::write(&file, env).unwrap();
        assert_eq!(saved_key(&file).as_deref(), Some("nouvelle"));
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn settings_never_carry_the_key() {
        openrouter::set_api_key("sk-secret".into());
        let page = serde_json::to_string(&ai_settings_for(&Config::default())).unwrap();
        assert!(!page.contains("sk-secret"));
        assert!(page.contains(r#""has_key":true"#), "{page}");
    }

    #[test]
    fn only_models_that_write_text_are_offered() {
        let list = serde_json::json!({ "data": [
            { "id": "b/texte", "name": "Texte", "architecture": { "output_modalities": ["text"] },
              "pricing": { "prompt": "0.000003", "completion": "0.000015" } },
            { "id": "a/image", "name": "Image", "architecture": { "output_modalities": ["image"] } },
        ] });
        let choices = openrouter_choices(&list);
        assert_eq!(choices.len(), 1);
        assert_eq!(
            choices[0].label,
            "Texte (3.00 $ / 15.00 $ par million de tokens)"
        );
    }

    #[test]
    fn one_download_at_a_time() {
        let slot = Slot::take().unwrap();
        assert!(Slot::take().is_err());
        cancel_download();
        assert!(slot.0.load(Ordering::Relaxed));
        drop(slot);
        assert!(Slot::take().is_ok());
    }
}

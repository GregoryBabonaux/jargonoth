//! Fenêtre principale : lancement d'une écoute, profil (connaissances, documents -> fiche),
//! sessions d'entretien (fiche de poste -> dossier) et réglages.

use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use base64::Engine;
use serde::Serialize;
use tauri::{WebviewUrl, WebviewWindowBuilder};

use crate::about;
use crate::account;
use crate::audio::capture::{self, Capture};
use crate::config::{self, Config, Shared, SttBackend, Written};
use crate::extract;
use crate::generate::Generator;
use crate::history;
use crate::home::{self, Listening};
use crate::live;
use crate::settings;
use crate::store::{Profile, Session, Source, Store};

pub struct AdminState {
    store: Store,
    generator: Generator,
    /// Fichier de configuration à transmettre à l'écoute lancée depuis cette fenêtre.
    pub config_path: PathBuf,
    data_dir: PathBuf,
    /// Ce que la personne dit connaître ou non.
    knowledge: PathBuf,
    /// Ce qui a empêché de lire la configuration à l'ouverture.
    startup_error: Option<String>,
}

/// Les commandes renvoient leurs erreurs sous forme de texte affichable.
pub type CommandResult<T> = Result<T, String>;

pub fn text<T>(result: Result<T>) -> CommandResult<T> {
    result.map_err(|err| format!("{err:#}"))
}

#[derive(Serialize)]
struct Overview {
    profiles: Vec<Profile>,
    sessions: Vec<Session>,
    data_dir: String,
}

#[tauri::command]
fn overview(state: tauri::State<AdminState>) -> Overview {
    Overview {
        profiles: state.store.list_profiles(),
        sessions: state.store.list_sessions(),
        data_dir: state.data_dir.display().to_string(),
    }
}

#[tauri::command]
fn startup_error(state: tauri::State<AdminState>) -> Option<String> {
    state.startup_error.clone()
}

#[tauri::command]
fn knowledge(state: tauri::State<AdminState>) -> CommandResult<String> {
    text(live::read_knowledge(&state.knowledge))
}

#[tauri::command]
fn save_knowledge(state: tauri::State<AdminState>, text: String) -> CommandResult<()> {
    self::text(live::save_knowledge(&state.knowledge, &text))
}

/// Lance l'écoute d'une réunion ou d'une vidéo.
#[tauri::command]
fn start(
    window: tauri::WebviewWindow,
    state: tauri::State<AdminState>,
    id: String,
    title: String,
    shared: Option<crate::listen::Shared>,
    lesson: Option<home::Lesson>,
    auto: bool,
) -> CommandResult<()> {
    let what = Listening::Meeting {
        id,
        title,
        shared,
        lesson,
        auto,
    };
    let args = home::arguments(&what, &state.config_path);
    text(home::launch(window, args))
}

#[derive(Serialize)]
struct Audience {
    microphones: Vec<String>,
    /// Vide : celui du système.
    microphone: String,
    opacity: f64,
}

/// Dans un fil à part : la lecture des périphériques peut prendre un moment.
#[tauri::command(async)]
fn audience(state: tauri::State<AdminState>) -> CommandResult<Audience> {
    let chosen = text(Config::load(&state.config_path))?.audience;
    Ok(Audience {
        microphones: capture::microphones().unwrap_or_default(),
        opacity: chosen.readable_opacity(),
        microphone: chosen.microphone,
    })
}

#[tauri::command]
fn save_audience(
    state: tauri::State<AdminState>,
    microphone: String,
    opacity: f64,
) -> CommandResult<()> {
    text(config::save_audience(
        &state.config_path,
        &microphone,
        opacity,
    ))
}

/// Le micro essayé avant une écoute, avec le nom demandé. Rien n'en est gardé ni envoyé.
#[derive(Default)]
struct MicTest(Mutex<Option<(String, Capture)>>);

/// Volume le plus fort depuis le dernier appel, de 0 à 1. Zéro tout rond : le micro est muet.
#[tauri::command(async)]
fn microphone_level(test: tauri::State<MicTest>, name: String) -> CommandResult<f32> {
    let mut test = test.0.lock().unwrap_or_else(|e| e.into_inner());
    if !test.as_ref().is_some_and(|(n, c)| *n == name && !c.lost()) {
        // D'abord fermer l'autre.
        *test = None;
        let capture = text(capture::start(capture::Source::Microphone, &name))?;
        *test = Some((name, capture));
    }
    Ok(test
        .iter()
        .flat_map(|(_, c)| c.audio.try_iter())
        .fold(0.0, peak))
}

fn peak(before: f32, block: Vec<f32>) -> f32 {
    block.iter().fold(before, |max, s| max.max(s.abs()))
}

#[tauri::command(async)]
fn stop_microphone(test: tauri::State<MicTest>) {
    *test.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[derive(Serialize)]
struct Transcription {
    backend: SttBackend,
}

/// Relu à chaque fois : le fichier peut aussi être modifié à la main.
#[tauri::command]
fn transcription(state: tauri::State<AdminState>) -> CommandResult<Transcription> {
    let stt = text(Config::load(&state.config_path))?.stt;
    Ok(Transcription {
        backend: stt.backend,
    })
}

#[tauri::command]
fn set_transcription(state: tauri::State<AdminState>, backend: SttBackend) -> CommandResult<()> {
    text(config::save_stt_backend(&state.config_path, backend))
}

#[derive(Serialize)]
struct Languages {
    interface: String,
    heard: String,
    written: Written,
    /// Le modèle utilisé sur cet ordinateur ne connaît bien que le français.
    french_model: bool,
}

#[tauri::command]
fn languages(state: tauri::State<AdminState>) -> CommandResult<Languages> {
    let cfg = text(Config::load(&state.config_path))?;
    Ok(Languages {
        french_model: cfg.stt.backend == SttBackend::Local
            && cfg.stt.local.model.contains("french"),
        interface: cfg.admin.interface,
        heard: cfg.stt.language,
        written: cfg.meeting.language,
    })
}

#[tauri::command]
fn set_languages(
    state: tauri::State<AdminState>,
    interface: Written,
    heard: String,
    written: Written,
) -> CommandResult<()> {
    text(config::save_languages(
        &state.config_path,
        interface,
        &heard,
        written,
    ))
}

/// La petite fenêtre est-elle absente des captures et des partages d'écran ?
#[derive(Serialize)]
struct McpAccess {
    access: Shared,
    /// Programme que le client MCP doit lancer.
    program: String,
}

#[tauri::command]
fn mcp_access(state: tauri::State<AdminState>) -> CommandResult<McpAccess> {
    text((|| {
        Ok(McpAccess {
            access: Config::load(&state.config_path)?.mcp.access,
            program: std::env::current_exe()?.display().to_string(),
        })
    })())
}

#[tauri::command]
fn set_mcp_access(state: tauri::State<AdminState>, access: Shared) -> CommandResult<()> {
    text(config::save_mcp(&state.config_path, access))
}

#[tauri::command]
fn overlay_hidden(state: tauri::State<AdminState>) -> CommandResult<bool> {
    Ok(text(Config::load(&state.config_path))?
        .overlay
        .content_protected)
}

#[tauri::command]
fn set_overlay_hidden(state: tauri::State<AdminState>, hidden: bool) -> CommandResult<()> {
    text(config::save_content_protected(&state.config_path, hidden))
}

#[tauri::command]
fn create_profile(state: tauri::State<AdminState>, name: String) -> CommandResult<Profile> {
    text(state.store.create_profile(&name))
}

#[tauri::command]
fn rename_profile(
    state: tauri::State<AdminState>,
    slug: String,
    name: String,
) -> CommandResult<Profile> {
    text(state.store.rename_profile(&slug, &name))
}

#[tauri::command]
fn delete_profile(state: tauri::State<AdminState>, slug: String) -> CommandResult<()> {
    text(state.store.delete_profile(&slug))
}

/// Ajoute un fichier (contenu en base64) au profil.
#[tauri::command]
fn add_file(
    state: tauri::State<AdminState>,
    profile: String,
    name: String,
    data: String,
) -> CommandResult<Source> {
    text((|| {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data.as_bytes())
            .context("fichier illisible")?;
        let content = extract::from_file(&name, &bytes)?;
        let title = name
            .rsplit_once('.')
            .map_or(name.as_str(), |(stem, _)| stem);
        state
            .store
            .add_source(&profile, "fichier", title, &name, &content)
    })())
}

#[tauri::command]
async fn add_url(
    state: tauri::State<'_, AdminState>,
    profile: String,
    url: String,
) -> CommandResult<Source> {
    let (title, content) = text(extract::from_url(&url).await)?;
    text(
        state
            .store
            .add_source(&profile, "web", &title, url.trim(), &content),
    )
}

#[tauri::command]
fn add_text(
    state: tauri::State<AdminState>,
    profile: String,
    title: String,
    text: String,
) -> CommandResult<Source> {
    let content = extract::clean(&text);
    if content.chars().count() < 20 {
        return Err("le texte est trop court".to_string());
    }
    let title = if title.trim().is_empty() {
        "Notes"
    } else {
        title.trim()
    };
    self::text(
        state
            .store
            .add_source(&profile, "texte", title, "saisie", &content),
    )
}

#[tauri::command]
fn remove_source(
    state: tauri::State<AdminState>,
    profile: String,
    id: String,
) -> CommandResult<()> {
    text(state.store.remove_source(&profile, &id))
}

#[tauri::command]
fn get_fiche(state: tauri::State<AdminState>, profile: String) -> CommandResult<String> {
    text(state.store.fiche(&profile))
}

#[tauri::command]
fn save_fiche(
    state: tauri::State<AdminState>,
    profile: String,
    markdown: String,
) -> CommandResult<()> {
    text(state.store.save_fiche(&profile, &markdown))
}

/// Rédige la fiche à partir des documents du profil et l'enregistre.
#[tauri::command]
async fn generate_fiche(
    state: tauri::State<'_, AdminState>,
    profile: String,
) -> CommandResult<String> {
    let info = text(state.store.profile(&profile))?;
    let sources = text(state.store.sources_with_text(&profile))?;
    let fiche = text(state.generator.fiche(&info.name, &sources).await)?;
    text(state.store.save_fiche(&profile, &fiche))?;
    Ok(fiche)
}

#[tauri::command]
fn create_session(
    state: tauri::State<AdminState>,
    title: String,
    profile: String,
    poste: String,
) -> CommandResult<Session> {
    text(state.store.create_session(&title, &profile, &poste))
}

#[tauri::command]
fn delete_session(state: tauri::State<AdminState>, slug: String) -> CommandResult<()> {
    text(state.store.delete_session(&slug))
}

#[derive(Serialize)]
struct SessionTexts {
    poste: String,
    dossier: String,
}

#[tauri::command]
fn session_texts(state: tauri::State<AdminState>, slug: String) -> CommandResult<SessionTexts> {
    Ok(SessionTexts {
        poste: text(state.store.poste(&slug))?,
        dossier: text(state.store.dossier(&slug))?,
    })
}

#[tauri::command]
fn save_poste(state: tauri::State<AdminState>, slug: String, text: String) -> CommandResult<()> {
    self::text(state.store.save_poste(&slug, &text))
}

#[tauri::command]
fn save_dossier(
    state: tauri::State<AdminState>,
    slug: String,
    markdown: String,
) -> CommandResult<()> {
    text(state.store.save_dossier(&slug, &markdown))
}

/// Texte d'une offre d'emploi publiée sur le web.
#[tauri::command]
async fn fetch_page(url: String) -> CommandResult<String> {
    let (title, content) = text(extract::from_url(&url).await)?;
    Ok(format!("{title}\n\n{content}"))
}

/// Rédige le dossier d'entretien à partir de la fiche du profil et de la fiche de poste.
#[tauri::command]
async fn generate_dossier(
    state: tauri::State<'_, AdminState>,
    slug: String,
) -> CommandResult<String> {
    let session = text(state.store.session(&slug))?;
    let fiche = text(state.store.fiche(&session.profile))?;
    let poste = text(state.store.poste(&slug))?;
    let dossier = text(
        state
            .generator
            .dossier(&session.title, &fiche, &poste)
            .await,
    )?;
    text(state.store.save_dossier(&slug, &dossier))?;
    Ok(dossier)
}

#[tauri::command(async)]
fn history(state: tauri::State<AdminState>) -> CommandResult<Vec<history::Listening>> {
    text(history::list(&state.data_dir))
}

#[tauri::command(async)]
fn past_listening(
    state: tauri::State<AdminState>,
    id: String,
) -> CommandResult<history::Listening> {
    text(history::read(&state.data_dir, &id))
}

#[tauri::command]
fn rename_listening(
    state: tauri::State<AdminState>,
    id: String,
    title: String,
) -> CommandResult<()> {
    text(history::rename(&state.data_dir, &id, &title))
}

#[tauri::command]
fn set_video(
    state: tauri::State<AdminState>,
    id: String,
    title: String,
    address: String,
) -> CommandResult<()> {
    text(history::set_video(&state.data_dir, &id, &title, &address))
}

#[tauri::command(async)]
fn open_video(youtube: String, at: Option<u64>) -> CommandResult<()> {
    text(crate::video::open(&youtube, at))
}

#[tauri::command]
fn delete_listening(state: tauri::State<AdminState>, id: String) -> CommandResult<()> {
    text(history::delete(&state.data_dir, &id))
}

/// Lance l'écoute sur cette session.
#[tauri::command]
fn launch(
    window: tauri::WebviewWindow,
    state: tauri::State<AdminState>,
    slug: String,
    screen: bool,
    style: String,
) -> CommandResult<()> {
    text((|| {
        let style = crate::style::Style::parse(&style)
            .with_context(|| format!("forme de suggestion inconnue : {style}"))?;
        // Vérifie avant de lancer que la session a de quoi répondre.
        state.store.context_for_session(&slug)?;
        let what = Listening::Interview {
            slug,
            style,
            screen,
            journal: history::new_path(&state.data_dir)?,
        };
        home::launch(window, home::arguments(&what, &state.config_path))
    })())
}

/// Ouvre la fenêtre principale. Bloque jusqu'à sa fermeture.
pub fn run(config_path: PathBuf) -> Result<()> {
    let (cfg, error) = config::load_or_default(&config_path);
    let runtime = tokio::runtime::Runtime::new().context("démarrage du runtime")?;
    tauri::async_runtime::set(runtime.handle().clone());
    // Chemin complet : c'est celui qu'on montre à la personne pour retrouver ses fichiers.
    let data_dir = PathBuf::from(&cfg.admin.data_dir);
    let data_dir = std::path::absolute(&data_dir).unwrap_or(data_dir);
    let state = AdminState {
        store: Store::new(&data_dir),
        generator: Generator::new(&cfg),
        config_path,
        data_dir,
        knowledge: live::knowledge_path(&cfg),
        startup_error: error,
    };

    tauri::Builder::default()
        .manage(state)
        .manage(MicTest::default())
        .invoke_handler(tauri::generate_handler![
            overview,
            startup_error,
            knowledge,
            save_knowledge,
            start,
            audience,
            save_audience,
            microphone_level,
            stop_microphone,
            transcription,
            set_transcription,
            languages,
            set_languages,
            mcp_access,
            set_mcp_access,
            overlay_hidden,
            set_overlay_hidden,
            create_profile,
            rename_profile,
            delete_profile,
            add_file,
            add_url,
            add_text,
            remove_source,
            get_fiche,
            save_fiche,
            generate_fiche,
            create_session,
            delete_session,
            session_texts,
            save_poste,
            save_dossier,
            fetch_page,
            generate_dossier,
            launch,
            history,
            past_listening,
            rename_listening,
            set_video,
            open_video,
            delete_listening,
            settings::ai_settings,
            settings::save_ai,
            settings::save_api_key,
            settings::ai_models,
            settings::try_ai,
            settings::categories,
            settings::save_category,
            settings::delete_category,
            settings::restore_categories,
            settings::try_category,
            settings::groups,
            settings::save_group,
            settings::delete_group,
            settings::learn,
            settings::whisper_models,
            settings::hf_files,
            settings::get_model,
            settings::cancel_download,
            settings::use_model,
            settings::delete_model,
            settings::readiness,
            settings::setup_transcription,
            about::version,
            about::open_link,
            account::account,
            account::install_ai,
            account::connect_ai,
            account::cancel_connect,
        ])
        .setup(|app| {
            WebviewWindowBuilder::new(app, "admin", WebviewUrl::App("admin.html".into()))
                .title("Jargonoth")
                .inner_size(1180.0, 800.0)
                .min_inner_size(900.0, 600.0)
                .build()?;
            Ok(())
        })
        .run(crate::overlay::context())
        .context("exécution de la fenêtre principale")?;

    drop(runtime);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_level_is_the_loudest_sample() {
        let blocks = [vec![0.0, -0.4], vec![], vec![0.1]];
        assert_eq!(blocks.into_iter().fold(0.0, super::peak), 0.4);
    }

    /// Un nom déclaré dans deux scripts empêche toute la page de s'afficher.
    #[test]
    fn the_page_scripts_share_no_name() {
        let names = |text: &str| -> std::collections::HashSet<String> {
            text.lines()
                .map(|l| l.strip_prefix("async ").unwrap_or(l))
                .filter_map(|l| {
                    ["function ", "const ", "let "]
                        .iter()
                        .find_map(|k| l.strip_prefix(k))
                })
                .map(|l| {
                    l.chars()
                        .take_while(|c| c.is_alphanumeric() || "_$".contains(*c))
                        .collect()
                })
                .collect()
        };
        let scripts = [
            names(include_str!("../ui/admin.html")),
            names(include_str!("../ui/langue.js")),
            names(include_str!("../ui/monstre.js")),
            names(include_str!("../ui/scenes.js")),
            names(include_str!("../ui/reglages.js")),
            names(include_str!("../ui/depart.js")),
            names(include_str!("../ui/categories.js")),
            names(include_str!("../ui/historique.js")),
            names(include_str!("../ui/mcp.js")),
            names(include_str!("../ui/apropos.js")),
        ];
        let mut seen = std::collections::HashSet::new();
        for name in scripts.iter().flatten() {
            assert!(seen.insert(name), "{name} est déclaré deux fois");
        }
        assert!(
            ["show", "showSettings", "showStart"]
                .iter()
                .all(|n| seen.contains(&n.to_string()))
        );
    }
}

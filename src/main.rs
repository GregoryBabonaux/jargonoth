mod about;
mod account;
mod admin;
mod audio;
mod banner;
mod bench;
mod categories;
mod config;
mod detect;
mod eval;
mod extract;
mod generate;
mod groups;
mod history;
mod home;
mod listen;
mod live;
mod llm;
mod mcp;
mod meeting;
mod meeting_eval;
mod models;
mod overlay;
mod prompt;
mod screen;
mod settings;
mod stage;
mod store;
mod stt;
mod style;
mod transcript;
mod ui;
mod usage;
mod video;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use futures::StreamExt;

use config::{Config, Provider};
use listen::ListenOptions;
use llm::claude_cli::ClaudeCliBackend;
use llm::fallback::FallbackBackend;
use llm::openrouter::OpenRouterBackend;
use llm::switch::{Mode, ModeCell};
use llm::{LlmBackend, LlmEvent, Prompt};
use ui::Sink;

/// Assistant visio : écoute le son système, repère les questions et suggère une réponse.
#[derive(Parser, Debug)]
#[command(version)]
struct Args {
    /// Fichier de configuration.
    #[arg(long, default_value = "config.toml")]
    config: PathBuf,

    /// Rejoue un fichier WAV au lieu de capturer le son système.
    #[arg(long)]
    wav: Option<PathBuf>,

    /// Enregistre chaque segment envoyé au STT en WAV dans ce dossier (diagnostic).
    #[arg(long)]
    dump_segments: Option<PathBuf>,

    /// Rejoue ce WAV en temps réel et affiche le tableau des latences par étape et par backend.
    #[arg(long)]
    bench: Option<PathBuf>,

    /// Avec --bench : nombre de rejeux du fichier.
    #[arg(long, default_value_t = 5)]
    runs: u32,

    /// Avec --wav : rejoue le fichier aussi vite que possible au lieu du temps réel.
    /// Les délais affichés n'ont alors plus de sens.
    #[arg(long)]
    fast: bool,

    /// Joint une capture d'écran à chaque appel au LLM (voir [screen] dans la config).
    /// L'image est envoyée à Anthropic et à OpenRouter.
    #[arg(long)]
    screen: bool,

    /// Écrit dans ce fichier tout ce qui est affiché (segments, suggestions, délais),
    /// une ligne JSON par événement. Utile avec l'overlay, qui n'écrit rien dans le terminal.
    #[arg(long)]
    log_events: Option<PathBuf>,

    /// Forme des suggestions : `reponse` (une réponse à lire) ou `antiseche` (les notions à
    /// aborder, une par ligne, pour la formuler soi-même). Par défaut, celle de la config.
    #[arg(long, value_enum)]
    style: Option<style::Style>,

    /// Ce qui déclenche une suggestion : `discussion` (tout ce qui appelle une réaction) ou
    /// `questions` (seulement les questions et les demandes). Par défaut, celui de la config.
    #[arg(long, value_enum)]
    detection: Option<style::Detection>,

    /// Transcrit seulement, sans demander de suggestion au LLM.
    #[arg(long)]
    no_suggest: bool,

    /// Répond avec le contexte de cette session d'entretien (profil + dossier), créée
    /// dans l'administration.
    #[arg(long)]
    session: Option<String>,

    /// Répond avec la fiche de ce profil, sans session d'entretien.
    #[arg(long, conflicts_with = "session")]
    profile: Option<String>,

    /// Écoute une réunion ou une vidéo : des cartes d'explication à la demande, aucune
    /// suggestion de réponse. Une catégorie confidentielle (`codir`) ne laisse aucun journal et n'utilise pas OpenRouter.
    #[arg(long, value_enum, conflicts_with_all = ["session", "profile"])]
    reunion: Option<String>,

    /// Avec --reunion : titre de l'écoute dans l'historique.
    #[arg(long, requires = "reunion")]
    titre: Option<String>,

    /// Avec --reunion : explications en direct dès le départ (sinon, bouton de l'overlay).
    #[arg(long, requires = "reunion")]
    direct: bool,

    /// Avec --reunion : explications automatiques destinées à tous les participants, sur le micro,
    /// le son de l'ordinateur, ou les deux.
    #[arg(long, requires = "reunion", value_enum)]
    partage: Option<listen::Shared>,

    /// Avec --partage : le groupe à qui l'on donne cours, créé dans l'app. Les explications
    /// s'adaptent à lui et les derniers mots restent à l'écran.
    #[arg(long, requires = "partage")]
    groupe: Option<String>,

    /// Avec --groupe : la notion que l'enseignant explique lui-même. Elle n'est jamais expliquée.
    #[arg(long, requires = "groupe")]
    aujourdhui: Option<String>,

    /// Demande une carte à ces instants, en secondes séparées par des virgules (test sans clavier).
    #[arg(long, value_delimiter = ',')]
    cartes_a: Vec<f32>,

    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Affiche les suggestions dans une fenêtre flottante au lieu du terminal.
    Overlay,
    /// Affiche les suggestions dans le terminal.
    Terminal,
    /// Ouvre la fenêtre principale, comme un lancement sans option.
    Admin,
    /// Serveur MCP (stdio) : laisse Claude, Codex ou un autre client lire les écoutes passées.
    /// À lancer par ce client ; l'accès s'active dans l'app, rubrique MCP.
    Mcp,
    /// Lancé par l'app elle-même : tient whisper-server en marche tant qu'elle vit.
    #[command(name = stt::local::GUARD, hide = true)]
    Guard {
        program: PathBuf,
        model: PathBuf,
        port: u16,
        secret: String,
    },
    /// Prépare un profil et, si une fiche de poste est donnée, une session, sans passer par
    /// la fenêtre d'administration. Les fiches produites restent à relire.
    Prepare {
        /// Nom de la personne.
        name: String,

        /// Document à verser au profil (PDF, Word .docx, texte, Markdown, HTML). Répétable.
        #[arg(long)]
        file: Vec<PathBuf>,

        /// Adresse d'un article à verser au profil. Répétable.
        #[arg(long)]
        url: Vec<String>,

        /// Fichier texte de la fiche de poste : crée aussi une session d'entretien.
        #[arg(long)]
        poste: Option<PathBuf>,

        /// Titre de la session (poste, entreprise).
        #[arg(long, requires = "poste")]
        title: Option<String>,
    },
    /// Mesure la détection des questions sur des dialogues étiquetés (sans audio).
    Eval {
        /// Fichiers JSON de dialogues étiquetés (voir tests/fixtures/eval_*.json).
        files: Vec<PathBuf>,

        /// Nombre de passes par fichier.
        #[arg(long, default_value_t = 1)]
        passes: u32,

        /// Backend interrogé : openrouter, claude ou course.
        #[arg(long, default_value = "openrouter")]
        backend: String,
    },
    /// Mesure les cartes sur des dialogues de réunion étiquetés (sans audio).
    EvalCartes {
        /// Fichiers JSON (voir tests/fixtures/reunion_*.json).
        files: Vec<PathBuf>,

        /// Nombre de passes par fichier.
        #[arg(long, default_value_t = 1)]
        passes: u32,

        /// Backend interrogé : claude, codex ou openrouter.
        #[arg(long, default_value = "claude")]
        backend: String,

        /// Affiche toutes les cartes, pas seulement celles qui ont un défaut.
        #[arg(long)]
        tout: bool,
    },
    /// Enregistre la capture d'écran telle qu'elle serait envoyée au LLM, pour la vérifier.
    Shot {
        /// Fichier JPEG de sortie.
        output: PathBuf,
    },
    /// Affiche la suggestion que l'app proposerait pour une phrase entendue, sans audio (test).
    /// Tient compte de --style, --profile et --session.
    Suggest {
        /// La phrase de l'interlocuteur, telle qu'elle serait transcrite.
        segment: String,

        /// Remplace le system prompt de l'app par le contenu de ce fichier (comparaison de formats).
        #[arg(long)]
        system_file: Option<PathBuf>,

        /// Affiche le system prompt au lieu d'interroger le modèle.
        #[arg(long)]
        dump_system: bool,
    },
    /// Envoie une question aux backends LLM et affiche la réponse en streaming (test).
    Ask {
        question: String,

        /// System prompt utilisé pour ce test.
        #[arg(
            long,
            default_value = "Tu es un assistant concis. Réponds en français."
        )]
        system: String,

        /// Attente après le lancement du process claude, pour qu'il soit prêt.
        #[arg(long, default_value_t = 1500)]
        warmup_ms: u64,

        /// Nombre de fois où la question est posée.
        #[arg(long, default_value_t = 1)]
        repeat: u32,
    },
}

fn main() -> Result<()> {
    home::complete_path();
    // Double-clic : pas d'option, et pas forcément le bon dossier courant.
    let from_icon = std::env::args_os().len() == 1;
    if from_icon {
        home::enter_app_dir();
    }
    // Absence de .env tolérée : la clé peut venir de l'environnement.
    let _ = dotenvy::dotenv();
    if from_icon && let Some(key) = settings::saved_key(std::path::Path::new(".env")) {
        // Celle saisie dans Réglages passe avant une variable de Windows.
        llm::openrouter::set_api_key(key);
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,ort=warn")),
        )
        .with_writer(std::io::stderr)
        .init();

    let mut args = Args::parse();
    if from_icon {
        #[cfg(windows)]
        home::close_own_console();
    }
    if from_icon || matches!(args.command, Some(Cmd::Admin)) {
        return admin::run(args.config);
    }
    if matches!(args.command, Some(Cmd::Terminal)) {
        // Même chemin que les options d'écoute données sans commande.
        args.command = None;
    }
    if let Some(Cmd::Guard {
        program,
        model,
        port,
        secret,
    }) = &args.command
    {
        return stt::local::guard(program, model, *port, secret);
    }
    if matches!(args.command, Some(Cmd::Mcp)) {
        home::go_to_app_dir();
        return mcp::serve(&args.config);
    }
    let mut cfg = Config::load(&args.config)?;
    cfg.screen.enabled |= args.screen;
    if let Some(style) = args.style {
        cfg.assistant.style = style;
    }
    if let Some(detection) = args.detection {
        cfg.assistant.detection = detection;
    }
    let category = match &args.reunion {
        Some(id) => Some(categories::find(
            categories::load(&categories::path(&cfg))?,
            id,
        )?),
        None => None,
    };
    let confidential = category.as_ref().is_some_and(|c| c.confidential);
    let group = match &args.groupe {
        Some(id) => Some(groups::Audience::new(
            groups::find(&groups::path(&cfg), id)?,
            args.aujourdhui.as_deref().unwrap_or_default(),
        )?),
        None => None,
    };
    if let Some(path) = &args.log_events {
        ui::open_event_log(path).with_context(|| format!("création de {}", path.display()))?;
    } else if auto_journal(&cfg, &args, confidential) {
        // Une écoute réelle laisse toujours une trace : sans elle, impossible de comprendre
        // après coup ce que l'outil a entendu, ignoré ou raté.
        let path = history::new_path(std::path::Path::new(&cfg.admin.data_dir))?;
        ui::open_event_log(&path).with_context(|| format!("création de {}", path.display()))?;
        tracing::info!("journal de l'écoute : {}", path.display());
        #[cfg(windows)]
        if category.is_some() {
            video::follow();
        }
    }
    if let Some(title) = &args.titre {
        ui::log(&history::title(title));
    }
    if let Some(slug) = &args.session
        && let Ok(session) = store::Store::new(&cfg.admin.data_dir).session(slug)
    {
        // Pour la page Historique seulement : rien ne change à l'écran.
        ui::log(&ui::UiEvent::Status {
            text: format!("{}{}", history::INTERVIEW, session.title),
        });
    }
    if confidential && cfg.stt.backend == config::SttBackend::OpenRouter {
        anyhow::bail!(
            "écoute confidentielle : le son partirait chez OpenRouter. Choisir la transcription sur cet ordinateur dans Réglages"
        );
    }
    let options = ListenOptions {
        wav: args.wav.clone(),
        fast: args.fast,
        dump_segments: args.dump_segments.clone(),
        no_suggest: args.no_suggest,
        context: prepared_context(&cfg, &args)?,
        style: style::StyleCell::new(cfg.assistant.style),
        meeting: category,
        card_request: Arc::default(),
        cards_at: args.cartes_a.clone(),
        live: match args.partage {
            Some(_) => live::Live::for_audience(group),
            None => live::Live::new(&cfg, args.direct, confidential)?,
        },
        shared: args.partage,
    };
    let mode = ModeCell::new(match args.reunion {
        Some(_) => meeting_mode(
            cfg.meeting.provider_for(confidential),
            confidential,
            llm::openrouter::api_key().is_some(),
        ),
        None => interview_mode(cfg.llm.race, llm::openrouter::api_key().is_some()),
    });

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("démarrage du runtime")?;

    let listening = matches!(args.command, Some(Cmd::Overlay))
        || (args.command.is_none() && args.bench.is_none());
    let result = run_command(args, cfg, options, mode, runtime);
    if listening {
        for line in usage::snapshot().summary() {
            tracing::info!("consommation - {line}");
        }
    }
    result
}

/// En entretien, sans clé OpenRouter, Claude répond seul.
fn interview_mode(race: bool, has_key: bool) -> Mode {
    match (has_key, race) {
        (false, _) => Mode::ClaudeOnly,
        (true, true) => Mode::Race,
        (true, false) => Mode::Claude,
    }
}

/// En réunion, pas de course : OpenRouter la gagne toujours, avec des cartes moins justes. Sans clé,
/// ou en écoute confidentielle, Claude se passe de secours.
fn meeting_mode(provider: Provider, confidential: bool, has_key: bool) -> Mode {
    match provider {
        Provider::Claude if confidential || !has_key => Mode::ClaudeOnly,
        Provider::Claude => Mode::Claude,
        Provider::Codex => Mode::CodexOnly,
        Provider::OpenRouter => Mode::OpenRouterOnly,
    }
}

/// Une écoute réelle dans l'overlay laisse un journal, sauf si elle est confidentielle :
/// dans ce cas seul un `--log-events` explicite écrit quelque chose.
fn auto_journal(cfg: &Config, args: &Args, confidential: bool) -> bool {
    cfg.overlay.journal
        && matches!(args.command, Some(Cmd::Overlay))
        && args.wav.is_none()
        && !confidential
}

fn run_command(
    args: Args,
    cfg: Config,
    options: ListenOptions,
    mode: Arc<ModeCell>,
    runtime: tokio::runtime::Runtime,
) -> Result<()> {
    match args.command {
        // La fenêtre doit vivre sur le thread principal, hors du runtime.
        Some(Cmd::Mcp) => unreachable!("traité au début de main"),
        Some(Cmd::Guard { .. }) => unreachable!("traité au début de main"),
        Some(Cmd::Terminal) => unreachable!("remplacé au début de main"),
        Some(Cmd::Overlay) if options.shared.is_some() => banner::run(cfg, options, mode, runtime),
        Some(Cmd::Overlay) => overlay::run(cfg, options, mode, runtime),
        Some(Cmd::Admin) => unreachable!("traité au début de main"),
        Some(Cmd::Prepare {
            name,
            file,
            url,
            poste,
            title,
        }) => runtime.block_on(prepare(
            &cfg,
            &name,
            &file,
            &url,
            poste.as_deref(),
            title.as_deref(),
        )),
        Some(Cmd::Shot { output }) => shot(&cfg, &output),
        Some(Cmd::Eval {
            files,
            passes,
            backend,
        }) => runtime.block_on(eval::run(&cfg, &files, passes.max(1), &backend)),
        Some(Cmd::EvalCartes {
            files,
            passes,
            backend,
            tout,
        }) => runtime.block_on(meeting_eval::run(
            &cfg,
            &files,
            passes.max(1),
            &backend,
            tout,
        )),
        Some(Cmd::Suggest {
            segment,
            system_file,
            dump_system,
        }) => runtime.block_on(suggest(
            &cfg,
            &segment,
            options.context.as_ref().map(|(_, text)| text.as_str()),
            system_file.as_deref(),
            dump_system,
        )),
        Some(Cmd::Ask {
            question,
            system,
            warmup_ms,
            repeat,
        }) => runtime.block_on(run_ask(&cfg, &question, &system, warmup_ms, repeat)),
        None => match &args.bench {
            Some(wav) => runtime.block_on(bench::run(&cfg, wav, args.runs.max(1))),
            None => runtime.block_on(listen::run(cfg, options, Sink::Terminal, mode)),
        },
    }
}

/// Crée un profil à partir de documents, rédige sa fiche, puis prépare une session si une
/// fiche de poste est fournie.
async fn prepare(
    cfg: &Config,
    name: &str,
    files: &[PathBuf],
    urls: &[String],
    poste: Option<&std::path::Path>,
    title: Option<&str>,
) -> Result<()> {
    let store = store::Store::new(&cfg.admin.data_dir);
    let generator = generate::Generator::new(cfg);
    let profile = store.create_profile(name)?;
    println!("profil créé : {}", profile.slug);

    for path in files {
        let bytes =
            std::fs::read(path).with_context(|| format!("lecture de {}", path.display()))?;
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("document");
        let text = extract::from_file(file_name, &bytes)?;
        let title = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or(file_name);
        let source = store.add_source(&profile.slug, "fichier", title, file_name, &text)?;
        println!(
            "  document : {} ({} caractères)",
            source.title, source.chars
        );
    }
    for url in urls {
        let (title, text) = extract::from_url(url).await?;
        let source = store.add_source(&profile.slug, "web", &title, url, &text)?;
        println!("  page : {} ({} caractères)", source.title, source.chars);
    }

    let started = Instant::now();
    let sources = store.sources_with_text(&profile.slug)?;
    let fiche = generator.fiche(&profile.name, &sources).await?;
    store.save_fiche(&profile.slug, &fiche)?;
    println!(
        "fiche rédigée en {:.0} s ({} mots), à relire : {}/profiles/{}/fiche.md",
        started.elapsed().as_secs_f32(),
        fiche.split_whitespace().count(),
        cfg.admin.data_dir,
        profile.slug
    );

    if let Some(path) = poste {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("lecture de {}", path.display()))?;
        let title = title.unwrap_or("Entretien");
        let session = store.create_session(title, &profile.slug, &text)?;
        let started = Instant::now();
        let dossier = generator.dossier(&session.title, &fiche, &text).await?;
        store.save_dossier(&session.slug, &dossier)?;
        println!(
            "session créée : {} ; dossier préparé en {:.0} s ({} mots), à relire : {}/sessions/{}/dossier.md",
            session.slug,
            started.elapsed().as_secs_f32(),
            dossier.split_whitespace().count(),
            cfg.admin.data_dir,
            session.slug
        );
        println!(
            "pour écouter avec ce contexte : jargonoth --session {} overlay",
            session.slug
        );
    }
    Ok(())
}

/// Contexte demandé par `--session` ou `--profile`, lu dans le dossier de données.
fn prepared_context(cfg: &Config, args: &Args) -> Result<Option<(String, String)>> {
    let store = store::Store::new(&cfg.admin.data_dir);
    if let Some(slug) = &args.session {
        let session = store.session(slug)?;
        let text = store.context_for_session(slug)?;
        return Ok(Some((format!("session « {} »", session.title), text)));
    }
    if let Some(slug) = &args.profile {
        let profile = store.profile(slug)?;
        let text = store.context_for_profile(slug)?;
        return Ok(Some((format!("profil « {} »", profile.name), text)));
    }
    Ok(None)
}

fn shot(cfg: &Config, output: &std::path::Path) -> Result<()> {
    let started = Instant::now();
    let shot = screen::capture(&cfg.screen)?;
    let took = started.elapsed();
    std::fs::write(output, &shot.jpeg)
        .with_context(|| format!("écriture de {}", output.display()))?;
    println!(
        "{} : {} ({}x{}, {} Ko, capture en {} ms)",
        output.display(),
        shot.source,
        shot.width,
        shot.height,
        shot.jpeg.len() / 1024,
        took.as_millis()
    );
    Ok(())
}

/// Test manuel des backends LLM : pose une question et affiche la réponse au fil de l'eau.
/// Suggestion pour une phrase donnée en texte : même prompt et même filtre que pendant l'écoute.
async fn suggest(
    cfg: &Config,
    segment: &str,
    context: Option<&str>,
    system_file: Option<&std::path::Path>,
    dump_system: bool,
) -> Result<()> {
    let system = match system_file {
        Some(path) => std::fs::read_to_string(path)
            .with_context(|| format!("lecture de {}", path.display()))?,
        None => prompt::for_language(
            prompt::system_prompt(cfg.assistant.style, cfg.assistant.detection, context, false),
            &cfg.stt.language,
        ),
    };
    if dump_system {
        println!("{system}");
        return Ok(());
    }
    let backend = OpenRouterBackend::from_env(cfg.llm.openrouter.clone())?;
    let mut stream = backend
        .stream(prompt::build(&system, &[], segment, &[]))
        .await?;
    let mut gate = prompt::SkipGate::for_segment(segment);
    let mut shown = String::new();
    while let Some(item) = stream.next().await {
        if let LlmEvent::Text(text) = item?
            && let Some(out) = gate.push(&text)
        {
            shown.push_str(&out);
        }
    }
    if let Some(out) = gate.finish() {
        shown.push_str(&out);
    }
    if shown.trim().is_empty() {
        println!("SKIP");
    } else {
        println!("{}", shown.trim());
    }
    Ok(())
}

async fn run_ask(
    cfg: &Config,
    question: &str,
    system: &str,
    warmup_ms: u64,
    repeat: u32,
) -> Result<()> {
    let claude = Arc::new(ClaudeCliBackend::new(cfg.llm.claude.clone()));
    claude.prewarm(system)?;
    let openrouter = Arc::new(OpenRouterBackend::from_env(cfg.llm.openrouter.clone())?);
    let backend = FallbackBackend::new(
        claude,
        openrouter,
        Duration::from_millis(cfg.llm.first_token_timeout_ms),
        cfg.llm.race,
    );
    tokio::time::sleep(Duration::from_millis(warmup_ms)).await;

    for round in 1..=repeat {
        let image = if cfg.screen.enabled {
            let screen_cfg = cfg.screen.clone();
            let shot = tokio::task::spawn_blocking(move || screen::capture(&screen_cfg))
                .await
                .context("tâche de capture")??;
            println!(
                "[capture : {} ({}x{}, {} Ko)]",
                shot.source,
                shot.width,
                shot.height,
                shot.jpeg.len() / 1024
            );
            Some(Arc::new(shot))
        } else {
            None
        };
        let prompt = Prompt {
            system: system.to_string(),
            user: question.to_string(),
            image,
        };
        let started = Instant::now();
        let mut first_token = None;
        let mut stream = backend.stream(prompt).await?;
        let mut failed = false;
        while let Some(item) = stream.next().await {
            match item {
                Ok(LlmEvent::Text(text)) => {
                    first_token.get_or_insert_with(|| started.elapsed());
                    print!("{text}");
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                }
                Ok(LlmEvent::Restart { backend, cause }) => {
                    println!("\n[réponse interrompue ({cause}), reprise par {backend}]");
                }
                Err(err) => {
                    println!("\n[échec] {err:#}");
                    failed = true;
                }
            }
        }
        println!();
        match first_token {
            Some(first) if !failed => println!(
                "[appel {round}/{repeat} : premier token {} ms, réponse complète {} ms]",
                first.as_millis(),
                started.elapsed().as_millis()
            ),
            _ => println!("[appel {round}/{repeat} : pas de réponse complète]"),
        }
        if round < repeat {
            // Laisse le process suivant démarrer.
            tokio::time::sleep(Duration::from_millis(warmup_ms)).await;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_board_meeting_leaves_no_automatic_journal() {
        let cfg = Config::default();
        let args = |line: &str| Args::try_parse_from(line.split(' ')).unwrap();
        assert!(auto_journal(&cfg, &args("app overlay"), false));
        assert!(auto_journal(&cfg, &args("app --reunion x overlay"), false));
        assert!(!auto_journal(&cfg, &args("app --reunion x overlay"), true));
        assert!(!auto_journal(&cfg, &args("app --wav a.wav overlay"), false));
    }

    #[test]
    fn an_interview_works_without_an_openrouter_key() {
        assert_eq!(interview_mode(true, false), Mode::ClaudeOnly);
        assert_eq!(interview_mode(false, false), Mode::ClaudeOnly);
        assert_eq!(interview_mode(true, true), Mode::Race);
        assert_eq!(interview_mode(false, true), Mode::Claude);
    }

    #[test]
    fn the_mode_follows_the_provider() {
        use Provider::{Claude, Codex, OpenRouter};
        assert_eq!(meeting_mode(Claude, false, true), Mode::Claude);
        assert_eq!(meeting_mode(Claude, true, true), Mode::ClaudeOnly);
        assert_eq!(meeting_mode(Claude, false, false), Mode::ClaudeOnly);
        assert_eq!(meeting_mode(Codex, true, true), Mode::CodexOnly);
        assert_eq!(meeting_mode(OpenRouter, false, true), Mode::OpenRouterOnly);
    }

    #[test]
    fn what_the_window_launches_is_a_valid_command() {
        let parse = |what| {
            let line = home::arguments(&what, std::path::Path::new("c.toml"));
            Args::try_parse_from(std::iter::once("app".into()).chain(line)).unwrap()
        };
        for id in ["codir", "point-client"] {
            let args = parse(home::Listening::Meeting {
                id: id.into(),
                title: String::new(),
                shared: None,
                lesson: None,
                auto: true,
            });
            assert!(args.direct && args.partage.is_none());
            let args = parse(home::Listening::Meeting {
                id: id.into(),
                title: "- Point « Q3 » --direct".into(),
                shared: Some(listen::Shared::LesDeux),
                lesson: Some(home::Lesson {
                    group: "6e".into(),
                    today: " -- la TVA ".into(),
                }),
                auto: false,
            });
            assert_eq!(args.partage, Some(listen::Shared::LesDeux));
            assert_eq!(args.reunion.as_deref(), Some(id));
            assert_eq!(args.groupe.as_deref(), Some("6e"));
            assert_eq!(args.aujourdhui.as_deref(), Some("-- la TVA"));
            assert_eq!(args.titre.as_deref(), Some("- Point « Q3 » --direct"));
            assert!(!args.direct);
            assert!(matches!(args.command, Some(Cmd::Overlay)));
        }
        let args = parse(home::Listening::Interview {
            slug: "poste".into(),
            style: style::Style::CheatSheet,
            screen: true,
            journal: "j.jsonl".into(),
        });
        assert_eq!(args.session.as_deref(), Some("poste"));
        assert_eq!(args.style, Some(style::Style::CheatSheet));
        assert!(args.screen && matches!(args.command, Some(Cmd::Overlay)));
    }

    #[test]
    fn a_meeting_does_not_mix_with_an_interview() {
        assert!(Args::try_parse_from(["app", "--reunion", "codir", "--session", "x"]).is_err());
        assert!(Args::try_parse_from(["app", "--partage", "micro"]).is_err());
        assert!(Args::try_parse_from(["app", "--reunion", "video", "--groupe", "6e"]).is_err());
        let shared = ["app", "--reunion", "codir", "--partage", "les-deux"];
        assert_eq!(
            Args::try_parse_from(shared).unwrap().partage,
            Some(listen::Shared::LesDeux)
        );
    }
}

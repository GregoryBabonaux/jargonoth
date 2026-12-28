//! Lancement d'une écoute depuis la fenêtre principale, dans un process séparé, et mise en place
//! de l'environnement quand l'app est ouverte par un double-clic.

use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use clap::ValueEnum;
use tauri::Emitter;

use crate::listen::Shared;
use crate::stt::API_KEY_VAR;
use crate::style::Style;

/// Un cours : l'identifiant du groupe, et la notion que l'enseignant explique lui-même.
#[derive(serde::Deserialize)]
pub struct Lesson {
    pub group: String,
    pub today: String,
}

/// Ce que la fenêtre principale peut lancer.
pub enum Listening {
    Meeting {
        /// Identifiant de la catégorie.
        id: String,
        /// Pour la retrouver dans l'historique. Vide : aucun.
        title: String,
        /// Explications montrées à tous, sur ces sources.
        shared: Option<Shared>,
        /// Ceux qui les lisent sont un groupe connu.
        lesson: Option<Lesson>,
        /// Explique sans attendre qu'on le demande.
        auto: bool,
    },
    Interview {
        slug: String,
        style: Style,
        screen: bool,
        journal: PathBuf,
    },
}

/// Options de la commande correspondante.
pub fn arguments(what: &Listening, config: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["--config".into(), config.into()];
    match what {
        Listening::Meeting {
            id,
            title,
            shared,
            lesson,
            auto,
        } => {
            args.extend(["--reunion".into(), id.into()]);
            if let Some(source) = shared.as_ref().and_then(ValueEnum::to_possible_value) {
                args.extend(["--partage".into(), source.get_name().into()]);
                if let Some(Lesson { group, today }) = lesson {
                    args.extend(["--groupe".into(), group.into()]);
                    if !today.trim().is_empty() {
                        args.push(format!("--aujourdhui={}", today.trim()).into());
                    }
                }
            }
            if *auto {
                args.push("--direct".into());
            }
            if !title.trim().is_empty() {
                // En un seul morceau : un titre peut commencer par un tiret.
                args.push(format!("--titre={}", title.trim()).into());
            }
        }
        Listening::Interview {
            slug,
            style,
            screen,
            journal,
        } => {
            args.extend(["--session".into(), slug.into()]);
            args.extend(["--style".into(), style.id().into()]);
            args.extend(["--log-events".into(), journal.into()]);
            if *screen {
                args.push("--screen".into());
            }
        }
    }
    args.push("overlay".into());
    args
}

/// Dossier du projet (config.toml, .env, whisper, data) à partir de l'emplacement du programme.
fn project_dir(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .skip(1)
        .find(|dir| dir.join("config.toml").is_file())
        .map(Path::to_path_buf)
}

/// Dossier de travail de l'app : le projet quand elle y a été compilée, sinon un dossier de
/// l'utilisateur dans `local`.
fn app_dir(exe: &Path, local: &Path) -> PathBuf {
    project_dir(exe).unwrap_or_else(|| local.join("com.jargonoth.desktop"))
}

/// Crée le dossier et y met les réglages livrés, sans jamais remplacer ceux qui y sont.
fn prepare_dir(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    let config = dir.join("config.toml");
    if !config.exists() {
        std::fs::write(&config, include_str!("../config.toml"))
            .with_context(|| format!("écriture de {}", config.display()))?;
    }
    Ok(())
}

fn local_data() -> Option<PathBuf> {
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    }
    let home = std::env::home_dir()?;
    Some(if cfg!(target_os = "macos") {
        home.join("Library").join("Application Support")
    } else {
        home.join(".local").join("share")
    })
}

/// Un double-clic ne part pas du bon dossier : s'y placer.
pub fn enter_app_dir() {
    if Path::new("config.toml").is_file() {
        return;
    }
    go_to_app_dir();
}

/// Dossier de l'app, où que le programme ait été lancé.
pub fn go_to_app_dir() {
    if let (Ok(exe), Some(local)) = (std::env::current_exe(), local_data()) {
        let dir = app_dir(&exe, &local);
        // En cas d'échec, la fenêtre s'ouvre avec les valeurs par défaut.
        let _ = prepare_dir(&dir).and_then(|()| Ok(std::env::set_current_dir(dir)?));
    }
}

/// `path` complété par les dossiers où `claude`, `codex` et `whisper-server` s'installent.
fn with_install_dirs(path: &OsStr, home: Option<PathBuf>) -> Option<OsString> {
    let mut dirs: Vec<PathBuf> = std::env::split_paths(path).collect();
    dirs.extend(home.map(|h| h.join(".local").join("bin")));
    if cfg!(windows) {
        dirs.extend(local_data().map(|d| d.join("Programs/OpenAI/Codex/bin")));
    }
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    std::env::join_paths(dirs).ok()
}

/// Lancée par un double-clic, l'app peut recevoir un PATH incomplet. À appeler avant tout thread.
pub fn complete_path() {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    // L'installateur y met les DLL Visual C++, dont le moteur de transcription a aussi besoin.
    dirs.extend(
        std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.to_path_buf())),
    );
    let path = std::env::join_paths(dirs).unwrap_or(path);
    if let Some(path) = with_install_dirs(&path, std::env::home_dir()) {
        // SAFETY: appelée au tout début de `main`, aucun autre thread ne lit l'environnement.
        unsafe { std::env::set_var("PATH", path) };
    }
}

/// `key` : la clé OpenRouter peut avoir changé depuis l'ouverture de l'app.
fn listening_command(args: &[OsString], key: Option<&str>) -> Result<Command> {
    let mut command = Command::new(std::env::current_exe().context("chemin de l'application")?);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    if let Some(key) = key {
        command.env(API_KEY_VAR, key);
    }
    Ok(command)
}

/// Lance l'écoute et masque la fenêtre. Elle revient à la fin, avec l'événement `retour` : un texte
/// vide, ou ce qui a empêché l'écoute.
pub fn launch(window: tauri::WebviewWindow, args: Vec<OsString>) -> Result<()> {
    let key = crate::llm::openrouter::api_key();
    let mut command = listening_command(&args, key.as_deref())?;
    let mut child = command.spawn().context("lancement de l'écoute")?;

    // Seule la dernière ligne est gardée, pour dire pourquoi l'écoute n'a pas démarré.
    let last = Arc::new(Mutex::new(String::new()));
    if let Some(stderr) = child.stderr.take() {
        let last = Arc::clone(&last);
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).split(b'\n').map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line).trim().to_string();
                if !line.is_empty() {
                    *last.lock().unwrap_or_else(|e| e.into_inner()) = line;
                }
            }
        });
    }

    window.hide()?;
    std::thread::spawn(move || {
        let failed = !child.wait().is_ok_and(|status| status.success());
        let mut message = String::new();
        if failed {
            // Laisse arriver la fin de la sortie d'erreur.
            std::thread::sleep(Duration::from_millis(200));
            let last = last.lock().unwrap_or_else(|e| e.into_inner());
            message = format!("Arrêt imprévu. {last}");
        }
        let _ = window.emit("retour", message);
        let _ = window.show();
        let _ = window.set_focus();
    });
    Ok(())
}

/// Ferme le terminal que Windows ouvre avec l'app, sauf si elle a été lancée depuis un terminal.
#[cfg(windows)]
pub fn close_own_console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
        fn FreeConsole() -> i32;
    }
    let mut list = [0u32; 2];
    // SAFETY: le tableau a la taille annoncée, et FreeConsole ne prend aucun argument.
    unsafe {
        if GetConsoleProcessList(list.as_mut_ptr(), 2) == 1 {
            FreeConsole();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_dirs_come_after_the_existing_path() {
        let old = std::env::join_paths(["a", "b"]).unwrap();
        let path = with_install_dirs(&old, Some(PathBuf::from("home"))).unwrap();
        let dirs: Vec<_> = std::env::split_paths(&path).collect();
        let bin = Path::new("home").join(".local").join("bin");
        assert_eq!(dirs[..3], [PathBuf::from("a"), PathBuf::from("b"), bin]);
    }

    #[test]
    fn a_meeting_starts_the_overlay() {
        let what = Listening::Meeting {
            id: "codir".into(),
            title: " ".into(),
            shared: None,
            lesson: Some(Lesson {
                group: "6e".into(),
                today: String::new(),
            }),
            auto: false,
        };
        let args = arguments(&what, Path::new("c.toml"));
        assert_eq!(
            args,
            ["--config", "c.toml", "--reunion", "codir", "overlay"]
        );
    }

    #[test]
    fn an_interview_keeps_its_options() {
        let mut what = Listening::Interview {
            slug: "poste".into(),
            style: Style::Answer,
            screen: true,
            journal: "j.jsonl".into(),
        };
        let expected = [
            "--config",
            "c.toml",
            "--session",
            "poste",
            "--style",
            "reponse",
            "--log-events",
            "j.jsonl",
            "--screen",
            "overlay",
        ];
        assert_eq!(arguments(&what, Path::new("c.toml")), expected);
        if let Listening::Interview { screen, .. } = &mut what {
            *screen = false;
        }
        assert!(!arguments(&what, Path::new("c.toml")).contains(&"--screen".into()));
    }

    #[test]
    fn the_listening_process_receives_the_new_key() {
        let command = listening_command(&[], Some("nouvelle")).unwrap();
        let key = command.get_envs().find(|(name, _)| *name == API_KEY_VAR);
        assert_eq!(key.unwrap().1.unwrap(), "nouvelle");
        let command = listening_command(&[], None).unwrap();
        assert_eq!(command.get_envs().count(), 0);
    }

    #[test]
    fn an_update_keeps_the_settings() {
        let dir = std::env::temp_dir().join(format!("visio-dossier-{}", std::process::id()));
        prepare_dir(&dir).unwrap();
        let config = dir.join("config.toml");
        assert!(crate::config::load_or_default(&config).1.is_none());
        std::fs::write(&config, "[vad]\n").unwrap();
        prepare_dir(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(&config).unwrap(), "[vad]\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_project_is_found_from_the_program() {
        let root = std::env::temp_dir().join(format!("visio-accueil-{}", std::process::id()));
        let release = root.join("target").join("release");
        std::fs::create_dir_all(&release).unwrap();
        std::fs::write(root.join("config.toml"), "").unwrap();
        let local = root.join("local");
        assert_eq!(app_dir(&release.join("app"), &local), root);
        // Installée ailleurs, elle travaille dans le dossier de l'utilisateur.
        let elsewhere = std::env::temp_dir().join("visio-sans-projet").join("app");
        assert_eq!(
            app_dir(&elsewhere, &local),
            local.join("com.jargonoth.desktop")
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}

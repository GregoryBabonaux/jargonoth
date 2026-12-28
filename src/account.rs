//! Premier lancement : trouver, installer et connecter le programme qui relie l'app à une IA.
//!
//! L'app ne voit ni mot de passe ni jeton : les programmes officiels ouvrent le navigateur et gardent
//! leur connexion eux-mêmes.

use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use tokio::process::Command;
use tokio::sync::Notify;

use crate::admin::{AdminState, CommandResult, text};
use crate::config::{Config, Provider};
use crate::llm::{codex, in_path, no_window, openrouter};
use crate::models;
use crate::stt::API_KEY_VAR;

const STATUS_LIMIT: Duration = Duration::from_secs(10);
/// Le temps de retrouver son mot de passe.
const LOGIN_LIMIT: Duration = Duration::from_secs(600);
const INSTALL_LIMIT: Duration = Duration::from_secs(900);

/// Ce qui change d'un programme à l'autre. Installateurs : pages d'installation de Claude Code et de
/// Codex, lues le 28 décembre 2026.
struct Tool {
    command: &'static str,
    installer: &'static str,
    status: &'static [&'static str],
    login: &'static [&'static str],
}

const CLAUDE: Tool = Tool {
    command: "claude",
    installer: if cfg!(windows) {
        "https://claude.ai/install.ps1"
    } else {
        "https://claude.ai/install.sh"
    },
    status: &["auth", "status"],
    login: &["auth", "login"],
};
const CODEX: Tool = Tool {
    command: "codex",
    installer: if cfg!(windows) {
        "https://chatgpt.com/codex/install.ps1"
    } else {
        "https://chatgpt.com/codex/install.sh"
    },
    status: &["login", "status"],
    login: &["login"],
};

fn tool(provider: Provider) -> Result<&'static Tool> {
    match provider {
        Provider::Claude => Ok(&CLAUDE),
        Provider::Codex => Ok(&CODEX),
        Provider::OpenRouter => bail!("OpenRouter n'a rien à installer"),
    }
}

/// Programme prêt à lancer. Un script npm (`.cmd`) ne convient pas pour Claude.
fn program(cfg: &Config, provider: Provider) -> Option<PathBuf> {
    match provider {
        Provider::Claude => in_path(&cfg.llm.claude.command)
            .filter(|p| p.extension().is_none_or(|extension| extension != "cmd")),
        Provider::Codex => codex::locate(&cfg.llm.codex.command).ok(),
        Provider::OpenRouter => None,
    }
}

/// Commande à taper soi-même dans un terminal. Le chemin complet évite d'en rouvrir un.
fn login_line(tool: &Tool, program: Option<&Path>) -> String {
    let arguments = tool.login.join(" ");
    match program {
        Some(path) if cfg!(windows) => format!("& \"{}\" {arguments}", path.display()),
        Some(path) => format!("\"{}\" {arguments}", path.display()),
        None => format!("{} {arguments}", tool.command),
    }
}

fn install_line(tool: &Tool) -> String {
    if cfg!(windows) {
        format!("irm {} | iex", tool.installer)
    } else {
        format!("curl -fsSL {} | bash", tool.installer)
    }
}

fn quiet(program: &Path) -> Command {
    let mut command = Command::new(program);
    no_window(&mut command);
    command
        .env_remove(API_KEY_VAR)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    command
}

/// Le programme dit-il clairement que personne n'est connecté ? Une réponse inconnue (vieille version,
/// panne) ne bloque pas : l'essai d'une explication tranchera.
fn signed_out(provider: Provider, output: &Output) -> bool {
    if output.status.success() {
        return false;
    }
    let said = String::from_utf8_lossy(&output.stdout);
    match provider {
        Provider::Claude => serde_json::from_str::<serde_json::Value>(&said)
            .is_ok_and(|status| status["loggedIn"] == false),
        _ => (said + String::from_utf8_lossy(&output.stderr)).contains("Not logged in"),
    }
}

async fn connected(provider: Provider, program: &Path) -> bool {
    let Ok(tool) = tool(provider) else {
        return true;
    };
    let status = quiet(program).args(tool.status).output();
    match tokio::time::timeout(STATUS_LIMIT, status).await {
        Ok(Ok(output)) => !signed_out(provider, &output),
        _ => true,
    }
}

#[derive(Serialize)]
pub struct Account {
    installed: bool,
    connected: bool,
    /// Pour qui préfère le faire dans un terminal. Vides pour OpenRouter.
    install_line: String,
    login_line: String,
}

async fn look(cfg: &Config, provider: Provider) -> Account {
    let Ok(tool) = tool(provider) else {
        return Account {
            installed: true,
            connected: openrouter::api_key().is_some(),
            install_line: String::new(),
            login_line: String::new(),
        };
    };
    let program = program(cfg, provider);
    Account {
        installed: program.is_some(),
        connected: match &program {
            Some(path) => connected(provider, path).await,
            None => false,
        },
        install_line: install_line(tool),
        login_line: login_line(tool, program.as_deref()),
    }
}

#[tauri::command]
pub async fn account(
    state: tauri::State<'_, AdminState>,
    provider: Provider,
) -> CommandResult<Account> {
    let cfg = text(Config::load(&state.config_path))?;
    Ok(look(&cfg, provider).await)
}

/// Télécharge l'installateur officiel puis le lance. Pas de `irm | iex` : ce serait un terminal caché
/// qui exécute ce qu'il reçoit, ce que les antivirus bloquent.
async fn run_installer(url: &str) -> Result<()> {
    let script = async {
        let answer = models::client()?.get(url).send().await?;
        anyhow::Ok(answer.error_for_status()?.bytes().await?)
    }
    .await
    .context("téléchargement de l'installateur")?;

    let extension = if cfg!(windows) { "ps1" } else { "sh" };
    let name = format!("jargonoth-{}.{extension}", uuid());
    let file = std::env::temp_dir().join(name);
    std::fs::write(&file, &script).with_context(|| format!("écriture de {}", file.display()))?;

    let mut command = quiet(Path::new(if cfg!(windows) {
        "powershell.exe"
    } else {
        "/bin/bash"
    }));
    if cfg!(windows) {
        command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
    }
    command.arg(&file).env("CODEX_NON_INTERACTIVE", "1");
    let done = tokio::time::timeout(INSTALL_LIMIT, command.output()).await;
    let _ = std::fs::remove_file(&file);

    let output = done
        .context("l'installation a pris trop de temps")?
        .context("lancement de l'installateur")?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        let cause = said.lines().map(str::trim).find(|line| !line.is_empty());
        bail!(
            "l'installation n'a pas abouti : {}",
            cause.unwrap_or("aucune explication")
        );
    }
    Ok(())
}

/// Nom de fichier impossible à deviner : le script est exécuté.
fn uuid() -> String {
    use std::hash::{BuildHasher, Hasher, RandomState};
    let random = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", random(), random())
}

#[tauri::command]
pub async fn install_ai(
    state: tauri::State<'_, AdminState>,
    provider: Provider,
) -> CommandResult<()> {
    let result = async {
        run_installer(tool(provider)?.installer).await?;
        let cfg = Config::load(&state.config_path)?;
        program(&cfg, provider)
            .context("l'installation s'est terminée, mais le programme reste introuvable")?;
        Ok(())
    };
    text(result.await)
}

/// Une connexion à la fois : une nouvelle, ou « Annuler », arrête celle qui attend.
static LOGIN: Mutex<Option<Arc<Notify>>> = Mutex::new(None);

fn replace_login(next: Option<Arc<Notify>>) {
    let mut current = LOGIN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(waiting) = std::mem::replace(&mut *current, next) {
        waiting.notify_one();
    }
}

#[tauri::command]
pub fn cancel_connect() {
    replace_login(None);
}

/// Ouvre le navigateur et attend que la personne s'y connecte. `false` si elle a annulé.
async fn login(program: &Path, tool: &Tool) -> Result<bool> {
    let stop = Arc::new(Notify::new());
    replace_login(Some(Arc::clone(&stop)));
    let waiting = quiet(program).args(tool.login).output();
    tokio::select! {
        done = tokio::time::timeout(LOGIN_LIMIT, waiting) => {
            done.context("personne ne s'est connecté à temps")?
                .with_context(|| format!("lancement de {}", program.display()))?;
            Ok(true)
        }
        () = stop.notified() => Ok(false),
    }
}

#[tauri::command]
pub async fn connect_ai(
    state: tauri::State<'_, AdminState>,
    provider: Provider,
) -> CommandResult<bool> {
    let result = async {
        let cfg = Config::load(&state.config_path)?;
        let path =
            program(&cfg, provider).context("programme introuvable : l'installer d'abord")?;
        if !login(&path, tool(provider)?).await? {
            return Ok(false);
        }
        if !connected(provider, &path).await {
            bail!("la connexion n'a pas abouti");
        }
        // Un serveur lancé avant la connexion garderait l'ancien compte.
        codex::CodexServer::forget();
        Ok(true)
    };
    text(result.await)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(code: i32, stdout: &str, stderr: &str) -> Output {
        #[cfg(unix)]
        let status = std::os::unix::process::ExitStatusExt::from_raw(code << 8);
        #[cfg(windows)]
        let status = std::os::windows::process::ExitStatusExt::from_raw(code as u32);
        Output {
            status,
            stdout: stdout.into(),
            stderr: stderr.into(),
        }
    }

    #[test]
    fn only_a_clear_answer_means_signed_out() {
        use Provider::{Claude, Codex};
        assert!(!signed_out(Claude, &answer(0, r#"{"loggedIn":true}"#, "")));
        assert!(signed_out(Claude, &answer(1, r#"{"loggedIn":false}"#, "")));
        assert!(signed_out(
            Codex,
            &answer(1, "", "WARNING: x\nNot logged in\n")
        ));
        assert!(!signed_out(
            Codex,
            &answer(0, "Logged in using ChatGPT", "")
        ));
        // Une vieille version, ou une panne : on ne prétend pas savoir.
        for provider in [Claude, Codex] {
            assert!(!signed_out(provider, &answer(1, "", "unknown command")));
        }
    }

    #[test]
    fn the_line_to_type_works_without_a_new_terminal() {
        assert_eq!(login_line(&CLAUDE, None), "claude auth login");
        let line = login_line(&CODEX, Some(Path::new("dossier avec espace/codex")));
        assert!(
            line.ends_with("\"dossier avec espace/codex\" login"),
            "{line}"
        );
        assert_eq!(line.starts_with("& "), cfg!(windows));
    }

    #[tokio::test]
    async fn a_new_login_stops_the_one_that_waits() {
        const WAITS: Tool = Tool {
            command: "",
            installer: "",
            status: &[],
            login: if cfg!(windows) {
                &["-n", "30", "127.0.0.1"]
            } else {
                &["30"]
            },
        };
        let slow = Path::new(if cfg!(windows) { "ping" } else { "sleep" });
        let started = std::time::Instant::now();
        let first = tokio::spawn(login(slow, &WAITS));
        tokio::time::sleep(Duration::from_millis(200)).await;
        let second = tokio::spawn(login(slow, &WAITS));
        assert!(!first.await.unwrap().unwrap());
        cancel_connect();
        assert!(!second.await.unwrap().unwrap());
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    /// Installe pour de vrai : à lancer avec un dossier personnel jetable (`USERPROFILE` ou `HOME`).
    #[tokio::test]
    #[ignore]
    async fn the_official_installer_runs_without_a_terminal() {
        run_installer(CLAUDE.installer).await.unwrap();
        let bin = std::env::home_dir().unwrap().join(".local").join("bin");
        let name = format!("claude{}", std::env::consts::EXE_SUFFIX);
        let program = bin.join(name);
        assert!(program.is_file(), "{}", program.display());
    }
}

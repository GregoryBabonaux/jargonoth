//! Backend `claude` : un process CLI lancé en avance, piloté en stream-json.
//!
//! Un process garde l'historique de la conversation. Pour que chaque appel ne dépende
//! que du prompt fourni, le process est remplacé tous les `respawn_every` appels, et le
//! remplaçant est lancé en avance pour l'appel suivant.

use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::mpsc;

use super::stream_json::{CliEvent, parse_line, user_message_line};
use super::{EventStream, LlmBackend, LlmEvent, Prompt, receiver_stream};
use crate::config::ClaudeConfig;

struct Process {
    system: String,
    child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    uses: u32,
}

type Slot = Arc<Mutex<Option<Process>>>;

pub struct ClaudeCliBackend {
    cfg: ClaudeConfig,
    slot: Slot,
}

impl ClaudeCliBackend {
    pub fn new(cfg: ClaudeConfig) -> Self {
        Self {
            cfg,
            slot: Arc::new(Mutex::new(None)),
        }
    }

    /// Lance un process en avance pour ce system prompt.
    pub fn prewarm(&self, system: &str) -> Result<()> {
        let process = spawn(&self.cfg, system)?;
        store(&self.slot, process);
        Ok(())
    }
}

impl LlmBackend for ClaudeCliBackend {
    fn name(&self) -> &'static str {
        "claude"
    }

    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        let ready = take(&self.slot).filter(|p| p.system == prompt.system);
        let process = match ready {
            Some(process) => process,
            None => {
                tracing::info!("claude : aucun process prêt, démarrage à froid");
                spawn(&self.cfg, &prompt.system)?
            }
        };
        let (tx, rx) = mpsc::channel(64);
        tokio::spawn(drive(
            process,
            prompt,
            tx,
            self.cfg.clone(),
            Arc::clone(&self.slot),
        ));
        Ok(receiver_stream(rx))
    }
}

fn take(slot: &Slot) -> Option<Process> {
    slot.lock().unwrap_or_else(|e| e.into_inner()).take()
}

fn store(slot: &Slot, process: Process) {
    // S'il y avait déjà un process, il est lâché ici et tué (`kill_on_drop`).
    *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(process);
}

/// Ligne de commande.
fn spawn(cfg: &ClaudeConfig, system: &str) -> Result<Process> {
    let mut command = Command::new(&cfg.command);
    super::no_window(&mut command);
    if !cfg.effort.is_empty() {
        command.args(["--effort", &cfg.effort]);
    }
    let mut child = command
        .args([
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--system-prompt",
            system,
            "--tools",
            "",
            "--model",
            &cfg.model,
            "--strict-mcp-config",
            "--setting-sources",
            "",
            "--disable-slash-commands",
            "--no-session-persistence",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("lancement de `{}`", cfg.command))?;
    let stdin = child.stdin.take().context("stdin du process claude")?;
    let stdout = child.stdout.take().context("stdout du process claude")?;
    tracing::info!("claude : process lancé (pid {})", child.id().unwrap_or(0));
    Ok(Process {
        system: system.to_string(),
        child,
        stdin,
        lines: BufReader::new(stdout).lines(),
        uses: 0,
    })
}

/// Ce qu'il advient du process après un tour.
enum Outcome {
    /// Tour terminé proprement, le process peut resservir.
    Reusable,
    /// Process à remplacer (quota atteint, annulation, erreur ou mort).
    Replace,
}

async fn drive(
    mut process: Process,
    prompt: Prompt,
    tx: mpsc::Sender<Result<LlmEvent>>,
    cfg: ClaudeConfig,
    slot: Slot,
) {
    let outcome = run_turn(&mut process, &prompt, tx, &cfg).await;
    process.uses += 1;
    if matches!(outcome, Outcome::Reusable) {
        store(&slot, process);
        return;
    }
    let system = process.system.clone();
    let _ = process.child.start_kill();
    let _ = process.child.wait().await;
    match spawn(&cfg, &system) {
        Ok(next) => store(&slot, next),
        Err(err) => tracing::warn!("claude : relance impossible : {err:#}"),
    }
}

async fn run_turn(
    process: &mut Process,
    prompt: &Prompt,
    tx: mpsc::Sender<Result<LlmEvent>>,
    cfg: &ClaudeConfig,
) -> Outcome {
    if cfg.debug_delay_ms > 0 {
        tracing::warn!(
            "claude : retard artificiel de {} ms (debug_delay_ms)",
            cfg.debug_delay_ms
        );
        tokio::time::sleep(Duration::from_millis(cfg.debug_delay_ms)).await;
    }
    if tx.is_closed() {
        // Appel annulé avant l'envoi : le process n'a rien reçu, il reste propre.
        process.uses = process.uses.saturating_sub(1);
        return Outcome::Reusable;
    }
    crate::usage::claude_call();
    let line = user_message_line(&prompt.user, prompt.image.as_deref());
    let written = async {
        process.stdin.write_all(line.as_bytes()).await?;
        process.stdin.flush().await
    }
    .await;
    if let Err(err) = written {
        let _ = tx
            .send(Err(anyhow!("claude : écriture sur stdin : {err}")))
            .await;
        return Outcome::Replace;
    }

    let last_use = process.uses + 1 >= cfg.respawn_every.max(1);
    // `None` une fois le texte complet ou une erreur transmise.
    let mut tx = Some(tx);
    loop {
        let line = match process.lines.next_line().await {
            Ok(Some(line)) => line,
            Ok(None) => {
                if let Some(tx) = tx.take() {
                    let _ = tx
                        .send(Err(anyhow!(
                            "claude : process terminé avant la fin de la réponse"
                        )))
                        .await;
                }
                return Outcome::Replace;
            }
            Err(err) => {
                if let Some(tx) = tx.take() {
                    let _ = tx
                        .send(Err(anyhow!("claude : lecture de stdout : {err}")))
                        .await;
                }
                return Outcome::Replace;
            }
        };
        match parse_line(&line) {
            CliEvent::TextDelta(text) => {
                if let Some(open) = &tx
                    && open.send(Ok(LlmEvent::Text(text))).await.is_err()
                {
                    // Le consommateur a lâché le flux : génération annulée.
                    return Outcome::Replace;
                }
            }
            CliEvent::MessageStop => {
                tx = None;
                if last_use {
                    // Inutile d'attendre l'event `result` (1 à 2,5 s) pour un process jeté.
                    return Outcome::Replace;
                }
            }
            CliEvent::ApiError(message) => {
                if let Some(tx) = tx.take() {
                    let _ = tx.send(Err(anyhow!("claude : {message}"))).await;
                }
                return Outcome::Replace;
            }
            CliEvent::TurnEnd { is_error, text } => {
                if let Some(tx) = tx.take() {
                    let _ = tx
                        .send(Err(anyhow!(
                            "claude : tour terminé sans texte complet : {text}"
                        )))
                        .await;
                    return Outcome::Replace;
                }
                return if is_error || last_use {
                    Outcome::Replace
                } else {
                    Outcome::Reusable
                };
            }
            CliEvent::InputTokens(tokens) => crate::usage::claude_input(tokens),
            CliEvent::Other => {}
        }
    }
}

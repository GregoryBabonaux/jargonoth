//! Backend `codex` : un seul `codex app-server` pour toute l'app, piloté en JSON, une ligne par
//! message. Chaque appel a sa conversation neuve, préparée d'avance, et les réponses de plusieurs
//! appels arrivent mêlées : elles sont triées par conversation.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, oneshot};

use super::{EventStream, LlmBackend, LlmEvent, Prompt};
use crate::stt::API_KEY_VAR;

/// Coupe tout ce qui n'est pas la conversation : outils, extensions, mémoire, recherche, et le
/// programme personnel (`notify`) qui recevrait chaque réponse.
const OPTIONS: [&str; 7] = [
    "features.plugins=false",
    "features.apps=false",
    "features.shell_tool=false",
    "features.memories=false",
    "features.hooks=false",
    "web_search=\"disabled\"",
    "notify=[]",
];
/// Réponse à une demande de service (démarrage, nouvelle conversation), pas à une question. Plus court
/// que les délais du direct et des cartes : c'est lui qui fait remplacer un programme bloqué.
const REPLY_TIMEOUT: Duration = Duration::from_millis(if cfg!(test) { 300 } else { 8000 });

#[derive(Debug, PartialEq)]
enum Message {
    Delta {
        thread: String,
        text: String,
    },
    Done {
        thread: String,
    },
    Failed {
        thread: String,
        cause: String,
    },
    Reply {
        id: u64,
        result: Result<Value, String>,
    },
    /// Demande du serveur (autorisation, outil) : toujours refusée.
    Request {
        id: Value,
    },
    Other,
}

fn parse_message(line: &str) -> Message {
    let Ok(mut value) = serde_json::from_str::<Value>(line) else {
        return Message::Other;
    };
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let Some(method) = value["method"].as_str() else {
        let Some(id) = value["id"].as_u64() else {
            return Message::Other;
        };
        let result = match value.get("error") {
            Some(error) => Err(text(&error["message"])),
            None => Ok(value["result"].take()),
        };
        return Message::Reply { id, result };
    };
    if value.get("id").is_some() {
        return Message::Request {
            id: value["id"].clone(),
        };
    }
    let params = &value["params"];
    let thread = text(&params["threadId"]);
    match method {
        "item/agentMessage/delta" => Message::Delta {
            thread,
            text: text(&params["delta"]),
        },
        "turn/completed" => match &params["turn"]["error"] {
            Value::Null => Message::Done { thread },
            error => Message::Failed {
                thread,
                cause: text(&error["message"]),
            },
        },
        _ => Message::Other,
    }
}

/// Le `codex.exe` le plus récent parmi ceux livrés avec l'app de bureau (un dossier par version).
fn newest(bin: &Path) -> Option<PathBuf> {
    std::fs::read_dir(bin)
        .ok()?
        .filter_map(|entry| {
            let path = entry.ok()?.path().join("codex.exe");
            let date = path.metadata().ok()?.modified().ok()?;
            Some((date, path))
        })
        .max()
        .map(|(_, path)| path)
}

/// Programme à lancer : `command` dans le PATH, sinon celui de l'app de bureau sous Windows.
pub fn locate(command: &str) -> Result<PathBuf> {
    super::in_path(command)
        .or_else(|| {
            let local = std::env::var_os("LOCALAPPDATA")?;
            newest(&Path::new(&local).join("OpenAI").join("Codex").join("bin"))
        })
        .context("Codex introuvable : installer l'app Codex et s'y connecter")
}

type Reader = Box<dyn AsyncRead + Send + Unpin>;
type Writer = Box<dyn AsyncWrite + Send + Unpin>;
type Open = Box<dyn Fn() -> Result<(Reader, Writer, Option<Child>)> + Send + Sync>;

/// À qui remettre ce qui arrive. Vidé quand le programme s'arrête : ceux qui attendent l'apprennent.
#[derive(Default)]
struct Routes {
    closed: bool,
    replies: HashMap<u64, oneshot::Sender<Result<Value, String>>>,
    threads: HashMap<String, mpsc::UnboundedSender<Message>>,
}

struct Connection {
    routes: Arc<Mutex<Routes>>,
    outbox: mpsc::UnboundedSender<Value>,
    ids: AtomicU64,
    /// Arrêté avec la connexion (`kill_on_drop`).
    _child: Option<Child>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Plus rien à attendre de ce programme : le prochain appel en lancera un autre.
fn close(routes: &Mutex<Routes>) {
    *lock(routes) = Routes {
        closed: true,
        ..Routes::default()
    };
}

impl Connection {
    async fn open(reader: Reader, mut writer: Writer, child: Option<Child>) -> Result<Arc<Self>> {
        let routes = Arc::new(Mutex::new(Routes::default()));
        let (outbox, mut waiting) = mpsc::unbounded_channel::<Value>();
        tokio::spawn(async move {
            while let Some(message) = waiting.recv().await {
                let line = format!("{message}\n");
                if writer.write_all(line.as_bytes()).await.is_err() || writer.flush().await.is_err()
                {
                    break;
                }
            }
        });
        let refusals = outbox.downgrade();
        let shared = Arc::clone(&routes);
        tokio::spawn(async move {
            let mut lines = BufReader::new(reader).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let message = parse_message(&line);
                match message {
                    Message::Reply { id, result } => {
                        if let Some(waiting) = lock(&shared).replies.remove(&id) {
                            let _ = waiting.send(result);
                        }
                    }
                    Message::Request { id } => {
                        if let Some(outbox) = refusals.upgrade() {
                            let error = json!({ "code": -32601, "message": "non pris en charge" });
                            let _ = outbox.send(json!({ "id": id, "error": error }));
                        }
                    }
                    Message::Delta { ref thread, .. }
                    | Message::Done { ref thread }
                    | Message::Failed { ref thread, .. } => {
                        if let Some(inbox) = lock(&shared).threads.get(thread) {
                            let _ = inbox.send(message);
                        }
                    }
                    Message::Other => {}
                }
            }
            close(&shared);
        });
        let connection = Arc::new(Self {
            routes,
            outbox,
            ids: AtomicU64::new(1),
            _child: child,
        });
        let client = json!({ "name": "jargonoth", "title": "Jargonoth", "version": env!("CARGO_PKG_VERSION") });
        connection
            .call("initialize", json!({ "clientInfo": client }))
            .await?;
        connection.send(json!({ "method": "initialized" }));
        // Les options ne couvrent que le fichier personnel : une configuration de l'ordinateur peut
        // en ajouter. Le programme dit lui-même ce qui reste.
        no_tool_left(&connection.call("mcpServerStatus/list", json!({})).await?)?;
        Ok(connection)
    }

    fn is_open(&self) -> bool {
        !lock(&self.routes).closed
    }

    fn send(&self, message: Value) {
        let _ = self.outbox.send(message);
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value> {
        let id = self.ids.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        {
            let mut routes = lock(&self.routes);
            if routes.closed {
                bail!("codex : programme arrêté");
            }
            routes.replies.insert(id, tx);
        }
        self.send(json!({ "id": id, "method": method, "params": params }));
        tokio::time::timeout(REPLY_TIMEOUT, rx)
            .await
            .map_err(|_| {
                close(&self.routes);
                anyhow!("codex : pas de réponse à {method}")
            })?
            .map_err(|_| anyhow!("codex : programme arrêté"))?
            .map_err(|cause| anyhow!("codex : {cause}"))
    }
}

pub struct CodexServer {
    open: Open,
    slot: tokio::sync::Mutex<Option<Arc<Connection>>>,
}

/// Dossier de travail vide : Codex n'a rien à y lire.
fn empty_dir() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join("jargonoth-codex");
    std::fs::create_dir_all(&dir).with_context(|| format!("création de {}", dir.display()))?;
    Ok(dir)
}

/// Options qui coupent les serveurs d'outils (MCP) personnels de `config`, le `config.toml` de Codex.
/// Une phrase piégée entendue dans une vidéo pourrait sinon s'en servir, sans confirmation.
fn without_personal_tools(config: &str) -> Result<Vec<String>> {
    let config: toml::Table = config.parse().context("configuration de Codex illisible")?;
    let servers = config.get("mcp_servers").and_then(toml::Value::as_table);
    servers
        .into_iter()
        .flat_map(|t| t.keys())
        .map(|name| {
            let plain = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
            if !name.chars().all(plain) {
                bail!("Codex : impossible de couper l'outil personnel « {name} »");
            }
            Ok(format!("mcp_servers.{name}.enabled=false"))
        })
        .collect()
}

fn no_tool_left(status: &Value) -> Result<()> {
    let servers = status["data"]
        .as_array()
        .context("Codex : liste des outils illisible")?;
    let active = |s: &&Value| s["tools"].as_object().is_none_or(|t| !t.is_empty());
    if let Some(server) = servers.iter().find(active) {
        bail!("Codex : l'outil personnel {} reste actif", server["name"]);
    }
    Ok(())
}

fn personal_config() -> Result<String> {
    let dir = std::env::var_os("CODEX_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(std::env::home_dir()?.join(".codex")))
        .context("dossier personnel introuvable")?;
    match std::fs::read_to_string(dir.join("config.toml")) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        other => other.context("lecture de la configuration de Codex"),
    }
}

fn spawn(command: &str) -> Result<(Reader, Writer, Option<Child>)> {
    let program = locate(command)?;
    let mut process = Command::new(&program);
    process.arg("app-server");
    for option in OPTIONS {
        process.args(["-c", option]);
    }
    for option in without_personal_tools(&personal_config()?)? {
        process.args(["-c", &option]);
    }
    super::no_window(&mut process);
    let mut child = process
        .current_dir(empty_dir()?)
        .env_remove(API_KEY_VAR)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("lancement de {}", program.display()))?;
    let writer = Box::new(child.stdin.take().context("stdin de codex")?);
    let reader = Box::new(child.stdout.take().context("stdout de codex")?);
    Ok((reader, writer, Some(child)))
}

static SHARED: Mutex<Option<(String, Arc<CodexServer>)>> = Mutex::new(None);

impl CodexServer {
    /// Le prochain appel lancera un programme neuf, avec le compte du moment.
    pub fn forget() {
        *lock(&SHARED) = None;
    }

    /// Le même programme pour les cartes et le repérage.
    pub fn shared(command: &str) -> Arc<Self> {
        let mut shared = lock(&SHARED);
        match &*shared {
            Some((name, server)) if name == command => Arc::clone(server),
            _ => {
                let name = command.to_string();
                let server = Arc::new(Self::new(Box::new(move || spawn(&name))));
                *shared = Some((command.to_string(), Arc::clone(&server)));
                server
            }
        }
    }

    fn new(open: Open) -> Self {
        Self {
            open,
            slot: tokio::sync::Mutex::new(None),
        }
    }

    /// Connexion en cours, ou une neuve si le programme s'est arrêté.
    async fn connection(&self) -> Result<Arc<Connection>> {
        let mut slot = self.slot.lock().await;
        if let Some(open) = slot.as_ref().filter(|c| c.is_open()) {
            return Ok(Arc::clone(open));
        }
        let (reader, writer, child) = (self.open)()?;
        let connection = Connection::open(reader, writer, child).await?;
        *slot = Some(Arc::clone(&connection));
        Ok(connection)
    }

    /// Modèles proposés à ce compte.
    pub async fn models(&self) -> Result<Vec<String>> {
        let connection = self.connection().await?;
        let list = connection.call("model/list", json!({})).await?;
        let models = list["data"].as_array().context("liste de modèles")?;
        Ok(models
            .iter()
            .filter(|m| m["hidden"] != true)
            .filter_map(|m| m["model"].as_str().map(str::to_string))
            .collect())
    }

    /// Fichiers de consignes personnelles (AGENTS.md) que Codex ajoute de lui-même.
    pub async fn personal_instructions(&self, model: &str) -> Result<Vec<String>> {
        let thread = Thread::start(self, model, "Réponds : ok").await?;
        Ok(thread.instructions.clone())
    }
}

/// Conversation prête à recevoir sa question. Fermée quand on la lâche.
struct Thread {
    system: String,
    id: String,
    connection: Arc<Connection>,
    inbox: mpsc::UnboundedReceiver<Message>,
    instructions: Vec<String>,
    /// Réponse en cours, à interrompre si personne ne l'attend plus.
    turn: Option<String>,
}

impl Thread {
    async fn start(server: &CodexServer, model: &str, system: &str) -> Result<Self> {
        let connection = server.connection().await?;
        let started = connection
            .call(
                "thread/start",
                json!({
                    "model": model,
                    "baseInstructions": system,
                    "developerInstructions": "",
                    "ephemeral": true,
                    "sandbox": "read-only",
                    "approvalPolicy": "never",
                    "cwd": empty_dir()?,
                }),
            )
            .await?;
        let id = started["thread"]["id"]
            .as_str()
            .context("codex : conversation sans identifiant")?
            .to_string();
        let (tx, inbox) = mpsc::unbounded_channel();
        lock(&connection.routes).threads.insert(id.clone(), tx);
        let sources = started["instructionSources"].as_array();
        Ok(Self {
            system: system.to_string(),
            id,
            connection,
            inbox,
            instructions: sources
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect(),
            turn: None,
        })
    }

    async fn ask(&mut self, text: &str) -> Result<()> {
        crate::usage::codex_call();
        let started = self
            .connection
            .call(
                "turn/start",
                json!({
                    "threadId": self.id,
                    "effort": "low",
                    "input": [{ "type": "text", "text": text }],
                }),
            )
            .await?;
        self.turn = started["turn"]["id"].as_str().map(str::to_string);
        Ok(())
    }

    /// Morceau suivant de la réponse, `None` à la fin.
    async fn next(&mut self) -> Option<Result<LlmEvent>> {
        match self.inbox.recv().await {
            Some(Message::Delta { text, .. }) => Some(Ok(LlmEvent::Text(text))),
            Some(Message::Failed { cause, .. }) => {
                self.turn = None;
                Some(Err(anyhow!("codex : {cause}")))
            }
            Some(_) => {
                self.turn = None;
                None
            }
            None => Some(Err(anyhow!("codex : programme arrêté pendant la réponse"))),
        }
    }
}

impl Drop for Thread {
    fn drop(&mut self) {
        lock(&self.connection.routes).threads.remove(&self.id);
        let tell = |method: &str, params: Value| {
            let id = self.connection.ids.fetch_add(1, Ordering::Relaxed);
            self.connection
                .send(json!({ "id": id, "method": method, "params": params }));
        };
        if let Some(turn) = self.turn.take() {
            tell(
                "turn/interrupt",
                json!({ "threadId": self.id, "turnId": turn }),
            );
        }
        tell("thread/unsubscribe", json!({ "threadId": self.id }));
    }
}

pub struct CodexBackend {
    server: Arc<CodexServer>,
    model: String,
    ready: Arc<Mutex<Option<Thread>>>,
}

impl CodexBackend {
    pub fn new(server: Arc<CodexServer>, model: String) -> Self {
        Self {
            server,
            model,
            ready: Arc::default(),
        }
    }

    /// Prépare en arrière-plan la conversation du prochain appel.
    pub fn prewarm(&self, system: &str) {
        let (server, ready) = (Arc::clone(&self.server), Arc::clone(&self.ready));
        let (model, system) = (self.model.clone(), system.to_string());
        tokio::spawn(async move {
            match Thread::start(&server, &model, &system).await {
                Ok(thread) => *lock(&ready) = Some(thread),
                Err(err) => tracing::warn!("codex : préparation impossible : {err:#}"),
            }
        });
    }
}

impl LlmBackend for CodexBackend {
    fn name(&self) -> &'static str {
        "codex"
    }

    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        if prompt.image.is_some() {
            bail!("codex : les captures d'écran ne sont pas prises en charge");
        }
        let ready = lock(&self.ready)
            .take()
            .filter(|t| t.system == prompt.system && t.connection.is_open());
        let mut thread = match ready {
            Some(thread) => thread,
            None => Thread::start(&self.server, &self.model, &prompt.system).await?,
        };
        thread.ask(&prompt.user).await?;
        self.prewarm(&prompt.system);
        let answer = futures::stream::unfold(Some(thread), |thread| async move {
            let mut thread = thread?;
            let event = thread.next().await?;
            // Rien ne suit une erreur.
            let rest = event.is_ok().then_some(thread);
            Some((event, rest))
        });
        Ok(Box::pin(answer))
    }
}

#[cfg(test)]
mod tests {
    use futures::StreamExt;

    use super::*;

    #[test]
    fn a_recorded_turn_gives_the_card_text() {
        let (mut text, mut done) = (String::new(), false);
        for line in include_str!("../../tests/fixtures/codex_tour.jsonl").lines() {
            match parse_message(line) {
                Message::Delta { text: part, .. } => text.push_str(&part),
                Message::Done { .. } => done = true,
                Message::Failed { cause, .. } => panic!("{cause}"),
                _ => {}
            }
        }
        assert!(text.starts_with("À comprendre"), "{text}");
        assert!(done);
    }

    #[test]
    fn failures_and_requests_are_recognised() {
        let failed = r#"{"method":"turn/completed","params":{"threadId":"t","turn":{"status":"failed","error":{"message":"quota atteint"}}}}"#;
        assert_eq!(
            parse_message(failed),
            Message::Failed {
                thread: "t".into(),
                cause: "quota atteint".into()
            }
        );
        let asked = r#"{"id":"a1","method":"item/commandExecution/requestApproval","params":{}}"#;
        assert_eq!(parse_message(asked), Message::Request { id: json!("a1") });
        assert_eq!(parse_message("pas du json"), Message::Other);
    }

    /// Serveur factice : `answer` reçoit les questions et rend les lignes à envoyer. `None` : le
    /// programme s'arrête.
    fn fake(
        answer: impl Fn(&[(String, String)]) -> Option<Vec<Value>> + Send + Sync + 'static,
    ) -> Arc<CodexServer> {
        let answer = Arc::new(answer);
        Arc::new(CodexServer::new(Box::new(move || {
            let (ours, theirs) = tokio::io::duplex(64 * 1024);
            let (reader, writer) = tokio::io::split(ours);
            let answer = Arc::clone(&answer);
            tokio::spawn(async move {
                let (input, mut output) = tokio::io::split(theirs);
                let mut lines = BufReader::new(input).lines();
                let (mut threads, mut asked) = (0, Vec::new());
                while let Ok(Some(line)) = lines.next_line().await {
                    let request: Value = serde_json::from_str(&line).unwrap();
                    let mut result = json!({});
                    let mut more = Vec::new();
                    match request["method"].as_str().unwrap() {
                        "mcpServerStatus/list" => result = json!({ "data": [] }),
                        "thread/start" => {
                            threads += 1;
                            result = json!({ "thread": { "id": format!("t{threads}") } });
                        }
                        "turn/start" => {
                            let params = &request["params"];
                            let text = |v: &Value| v.as_str().unwrap().to_string();
                            asked.push((
                                text(&params["threadId"]),
                                text(&params["input"][0]["text"]),
                            ));
                            result = json!({ "turn": { "id": "u" } });
                            match answer(&asked) {
                                Some(lines) => more = lines,
                                None => return,
                            }
                        }
                        _ => {}
                    }
                    let reply = json!({ "id": request["id"], "result": result });
                    for message in std::iter::once(reply).chain(more) {
                        let _ = output.write_all(format!("{message}\n").as_bytes()).await;
                    }
                }
            });
            Ok((Box::new(reader), Box::new(writer), None))
        })))
    }

    fn delta(thread: &str, text: &str) -> Value {
        json!({ "method": "item/agentMessage/delta", "params": { "threadId": thread, "delta": text } })
    }

    fn done(thread: &str) -> Value {
        json!({ "method": "turn/completed", "params": { "threadId": thread, "turn": { "error": null } } })
    }

    async fn ask(backend: &CodexBackend, text: &str) -> Result<String> {
        let mut stream = backend
            .stream(Prompt {
                system: "consigne".into(),
                user: text.into(),
                image: None,
            })
            .await?;
        let mut out = String::new();
        while let Some(event) = stream.next().await {
            if let LlmEvent::Text(text) = event? {
                out += &text;
            }
        }
        Ok(out)
    }

    #[tokio::test]
    async fn two_cards_do_not_mix() {
        // Répond aux deux questions à la fois, morceaux entrelacés.
        let server = fake(|asked| {
            let [(a, qa), (b, qb)] = asked else {
                return Some(Vec::new());
            };
            Some(vec![
                delta(a, &format!("{qa}1")),
                delta(b, &format!("{qb}1")),
                delta(a, &format!("{qa}2")),
                delta(b, &format!("{qb}2")),
                done(b),
                done(a),
            ])
        });
        let backend = CodexBackend::new(server, "m".into());
        let (first, second) = tokio::join!(ask(&backend, "a"), ask(&backend, "b"));
        assert_eq!(
            (first.unwrap(), second.unwrap()),
            ("a1a2".into(), "b1b2".into())
        );
    }

    #[tokio::test]
    async fn a_dead_server_fails_the_card_and_restarts() {
        let server = fake(|asked| {
            let (thread, text) = asked.last().unwrap();
            (text != "tombe").then(|| vec![delta(thread, "ok"), done(thread)])
        });
        let backend = CodexBackend::new(server, "m".into());
        let error = ask(&backend, "tombe").await.unwrap_err().to_string();
        assert!(error.contains("codex"), "{error}");
        assert_eq!(ask(&backend, "repart").await.unwrap(), "ok");
    }

    #[tokio::test]
    async fn a_stuck_server_is_replaced() {
        let started = Arc::new(AtomicU64::new(0));
        let count = Arc::clone(&started);
        let working = fake(|asked| {
            let (thread, _) = asked.last().unwrap();
            Some(vec![delta(thread, "ok"), done(thread)])
        });
        let server = CodexServer::new(Box::new(move || {
            if count.fetch_add(1, Ordering::Relaxed) > 0 {
                return (working.open)();
            }
            // Vivant, mais muet : lit sans jamais répondre.
            let (ours, theirs) = tokio::io::duplex(64 * 1024);
            let (reader, writer) = tokio::io::split(ours);
            tokio::spawn(async move {
                let mut lines = BufReader::new(theirs).lines();
                let mut first = true;
                while let Ok(Some(line)) = lines.next_line().await {
                    if std::mem::take(&mut first) {
                        let id = serde_json::from_str::<Value>(&line).unwrap()["id"].clone();
                        let out = lines.get_mut().get_mut();
                        let reply = format!("{}\n", json!({ "id": id, "result": {} }));
                        out.write_all(reply.as_bytes()).await.unwrap();
                    }
                }
            });
            Ok((Box::new(reader), Box::new(writer), None))
        }));
        let backend = CodexBackend::new(Arc::new(server), "m".into());
        let error = ask(&backend, "a").await.unwrap_err().to_string();
        assert!(error.contains("pas de réponse"), "{error}");
        assert_eq!(ask(&backend, "b").await.unwrap(), "ok");
        assert_eq!(started.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn personal_tools_are_turned_off() {
        let config = "model = \"m\"\n[mcp_servers.node_repl]\ncommand = \"x\"\n[mcp_servers.node_repl.env]\nA = \"1\"\n";
        let off = without_personal_tools(config).unwrap();
        assert_eq!(off, ["mcp_servers.node_repl.enabled=false"]);
        assert!(without_personal_tools("").unwrap().is_empty());
        assert!(without_personal_tools("[mcp_servers.\"a.b\"]\ncommand = \"x\"").is_err());
        assert!(without_personal_tools("[cassé").is_err());

        let status = |tools: Value| json!({ "data": [{ "name": "node_repl", "tools": tools }] });
        assert!(no_tool_left(&status(json!({}))).is_ok());
        assert!(no_tool_left(&status(json!({ "js": {} }))).is_err());
        assert!(no_tool_left(&json!({})).is_err());
    }

    #[test]
    fn the_newest_desktop_install_is_used() {
        let dir = std::env::temp_dir().join(format!("visio-codex-{}", std::process::id()));
        assert_eq!(newest(&dir), None);
        for (name, age) in [("ancien", 100), ("recent", 0)] {
            std::fs::create_dir_all(dir.join(name)).unwrap();
            let file = std::fs::File::create(dir.join(name).join("codex.exe")).unwrap();
            let date = std::time::SystemTime::now() - Duration::from_secs(age);
            file.set_modified(date).unwrap();
        }
        assert_eq!(newest(&dir), Some(dir.join("recent").join("codex.exe")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

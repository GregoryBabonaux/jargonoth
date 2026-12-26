//! Transcription sur la machine : l'app lance `whisper-server` (whisper.cpp), qui répond en HTTP.
//!
//! Le serveur ne s'arrête pas seul, et l'overlay quitte par `exit`, sans libérer ses objets. Un
//! gardien (`jargonoth garder-transcription`) le lance donc à la place de l'app : quand
//! l'app disparaît, quelle qu'en soit la raison, son entrée standard se ferme et il l'arrête.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use super::API_KEY_VAR;
use crate::config::LocalSttConfig;

/// Sous-commande cachée du gardien.
pub const GUARD: &str = "garder-transcription";
/// Le premier chargement du modèle depuis un disque lent peut être long.
const START_TIMEOUT: Duration = Duration::from_secs(90);

pub struct Server {
    guard: Child,
    pub endpoint: String,
}

fn program_name() -> String {
    format!("whisper-server{}", std::env::consts::EXE_SUFFIX)
}

/// `whisper-server` du dossier configuré, sinon celui du PATH.
pub fn program(cfg: &LocalSttConfig) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH").unwrap_or_default();
    std::iter::once(PathBuf::from(&cfg.dir))
        .chain(std::env::split_paths(&paths))
        .map(|d| d.join(program_name()))
        .find(|p| p.is_file())
}

/// Programme et modèle à utiliser, ou ce qui manque et comment l'installer.
pub fn locate(cfg: &LocalSttConfig) -> Result<(PathBuf, PathBuf)> {
    let program = program(cfg).with_context(|| {
        let how = if cfg!(target_os = "macos") {
            "à installer avec « brew install whisper.cpp »"
        } else {
            "à installer depuis la page Démarrer"
        };
        format!(
            "transcription locale : {} introuvable, {how}",
            program_name()
        )
    })?;
    let model = Path::new(&cfg.dir).join(&cfg.model);
    if !model.is_file() {
        bail!(
            "transcription locale : modèle {} introuvable, à choisir dans la page Réglages",
            model.display()
        );
    }
    Ok((program, model))
}

/// Chemin impossible à deviner. Le serveur accepte les requêtes de n'importe quelle page web et sait
/// charger un fichier : sans ce chemin, un site ouvert dans le navigateur pourrait s'en servir.
fn secret_path() -> String {
    let random = || RandomState::new().build_hasher().finish();
    format!("/{:016x}{:016x}", random(), random())
}

impl Server {
    /// Lance le serveur et attend que le modèle soit chargé.
    pub async fn start(cfg: &LocalSttConfig) -> Result<Self> {
        let (program, model) = locate(cfg)?;
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .and_then(|l| l.local_addr())
            .context("recherche d'un port libre")?
            .port();
        let secret = secret_path();
        let guard = Command::new(std::env::current_exe().context("chemin de l'application")?)
            .arg(GUARD)
            .arg(&program)
            .arg(&model)
            .arg(port.to_string())
            .arg(&secret)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("lancement de la transcription locale")?;
        let mut server = Self {
            guard,
            endpoint: format!("http://127.0.0.1:{port}{secret}/inference"),
        };
        let started = Instant::now();
        // Le serveur n'ouvre son port qu'une fois le modèle chargé.
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        while TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err() {
            if let Some(status) = server.guard.try_wait()? {
                bail!("la transcription locale s'est arrêtée au démarrage ({status})");
            }
            if started.elapsed() > START_TIMEOUT {
                bail!("la transcription locale ne démarre pas");
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        tracing::info!(
            "transcription locale prête : {} en {} ms",
            cfg.model,
            started.elapsed().as_millis()
        );
        Ok(server)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Fermer l'entrée du gardien suffit à arrêter le serveur.
        drop(self.guard.stdin.take());
        let _ = self.guard.wait();
    }
}

/// Lance le serveur et l'arrête dès que l'entrée standard se ferme.
pub fn guard(program: &Path, model: &Path, port: u16, secret: &str) -> Result<()> {
    let mut server = Command::new(program)
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .arg("--model")
        .arg(model)
        // Recherche en faisceau : moins d'erreurs, pour 0,1 s de plus par phrase.
        .args(["--beam-size", "5"])
        .args(["--request-path", secret])
        .env_remove(API_KEY_VAR)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("lancement de {}", program.display()))?;
    let (tx, orphan) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = std::io::stdin().read(&mut [0]);
        let _ = tx.send(());
    });
    loop {
        if let Some(status) = server.try_wait()? {
            bail!("whisper-server s'est arrêté : {status}");
        }
        if orphan.recv_timeout(Duration::from_millis(200)).is_ok() {
            let _ = server.kill();
            let _ = server.wait();
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_path_changes_every_time() {
        let path = secret_path();
        assert_eq!(path.len(), 33);
        assert_ne!(path, secret_path());
    }

    #[test]
    fn says_what_is_missing() {
        let dir = std::env::temp_dir().join(format!("va-whisper-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = LocalSttConfig {
            dir: dir.display().to_string(),
            model: "modele.bin".to_string(),
        };
        let program = dir.join(format!("whisper-server{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&program, "").unwrap();
        let missing = locate(&cfg).unwrap_err().to_string();
        assert!(missing.contains("modele.bin"), "{missing}");
        std::fs::write(dir.join("modele.bin"), "").unwrap();
        // Le dossier configuré passe avant le PATH.
        assert_eq!(locate(&cfg).unwrap(), (program, dir.join("modele.bin")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

//! Backends de génération. L'app construit le prompt complet à chaque appel :
//! aucun backend ne doit compter sur son propre historique.

pub mod ai;
pub mod claude_cli;
pub mod codex;
pub mod fallback;
pub mod openrouter;
pub mod stream_json;
pub mod switch;

use std::future::Future;
use std::path::{Path, PathBuf};

use std::sync::Arc;

use anyhow::Result;
use futures::stream::BoxStream;
use tokio::sync::mpsc;

use crate::screen::Shot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    pub system: String,
    pub user: String,
    /// Capture d'écran jointe au message, si la vision est activée.
    pub image: Option<Arc<Shot>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmEvent {
    /// Morceau de texte de la réponse.
    Text(String),
    /// Le texte déjà reçu est à jeter : un autre backend reprend la réponse depuis le début.
    Restart {
        backend: &'static str,
        cause: String,
    },
}

pub type EventStream = BoxStream<'static, Result<LlmEvent>>;

pub trait LlmBackend: Send + Sync + 'static {
    fn name(&self) -> &'static str;

    /// Lance la génération. Lâcher le flux renvoyé annule la génération.
    fn stream(&self, prompt: Prompt) -> impl Future<Output = Result<EventStream>> + Send;
}

/// Programme de ce nom dans le PATH, ou `command` si c'est déjà un chemin complet.
pub fn in_path(command: &str) -> Option<PathBuf> {
    let given = Path::new(command);
    if given.is_absolute() {
        return given.is_file().then(|| given.to_path_buf());
    }
    find_in(&std::env::var_os("PATH")?, command)
}

/// Sous Windows, un vrai `.exe` passe avant un `.cmd` : c'est lui que le système lance.
fn find_in(path: &std::ffi::OsStr, command: &str) -> Option<PathBuf> {
    let names: Vec<String> = if cfg!(windows) && Path::new(command).extension().is_none() {
        ["exe", "cmd"].map(|ext| format!("{command}.{ext}")).into()
    } else {
        vec![command.to_string()]
    };
    names.iter().find_map(|name| {
        std::env::split_paths(path)
            .map(|dir| dir.join(name))
            .find(|p| p.is_file())
    })
}

/// Empêche Windows d'ouvrir un terminal pour un programme lancé par la fenêtre.
pub(crate) fn no_window(command: &mut tokio::process::Command) {
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Transforme le côté réception d'un canal en flux.
pub(crate) fn receiver_stream(rx: mpsc::Receiver<Result<LlmEvent>>) -> EventStream {
    Box::pin(futures::stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|item| (item, rx))
    }))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_real_program_wins_over_a_script() {
        let root = std::env::temp_dir().join(format!("visio-path-{}", std::process::id()));
        let (npm, native) = (root.join("npm"), root.join("natif"));
        for (dir, file) in [(&npm, "outil.cmd"), (&native, "outil.exe")] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join(file), "").unwrap();
        }
        let both = std::env::join_paths([&npm, &native]).unwrap();
        let exe = native.join("outil.exe");
        assert_eq!(find_in(&both, "outil"), Some(exe.clone()));
        assert_eq!(find_in(&both, "outil.exe"), Some(exe));
        let script = npm.join("outil.cmd");
        assert_eq!(find_in(npm.as_os_str(), "outil"), Some(script));
        std::fs::remove_dir_all(&root).unwrap();
    }
}

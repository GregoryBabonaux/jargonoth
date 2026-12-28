//! Explications en direct : un modèle rapide lit chaque phrase et signale les sujets que la
//! personne ne connaît sans doute pas. Les cartes elles-mêmes sont écrites par `meeting`.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures::StreamExt;
use tokio::sync::Notify;

use crate::categories::Category;
use crate::config::{Config, Written};
use crate::groups::Audience;
use crate::llm::ai::Ai;
use crate::llm::{LlmBackend, LlmEvent, Prompt};
use crate::stage::Gone;

/// Partagé avec tools/eval_direct.py, qui le mesure.
const SYSTEM: &str = include_str!("reperage.md");
/// Ajouté quand l'enseignant se réserve une notion. Mesuré par le même outil.
const LESSON: &str = include_str!("groupe.md");
/// Ajout si l'enseignant garde une notion pour lui.
const TOPIC: &str = include_str!("notion.md");
/// En dessous, la phrase attend la suivante : « oui, c'est bon » ne mérite pas un appel.
const MIN_WORDS: usize = 4;
/// Phrases de contexte relues avec la nouvelle, comme dans tools/eval_direct.py.
const CONTEXT: usize = 8;
/// Au-delà, le sujet est passé.
const TIMEOUT: Duration = Duration::from_secs(12);
/// Échecs de suite avant de prévenir.
const FAILURES: u32 = 3;
/// Profil du public en mode partagé, sans groupe choisi. Le même que dans tests/fixtures/salle_*.json.
const AUDIENCE: &str = "Une salle de personnes curieuses, étrangères au métier. Aucune ne connaît le vocabulaire de celui qui parle.";
/// Après les consignes de la personne, qui parlent souvent de ce qu'elle maîtrise.
const FOR_ALL: &str = "\
Les explications s'affichent devant toute la salle. Les consignes ci-dessus orientent les sujets, \
mais un terme que la personne maîtrise reste à signaler : seul le PROFIL dit ce que le public connaît.";

pub enum Event {
    /// Fin d'une lecture, avec le sujet repéré s'il y en a un.
    Read {
        subject: Option<String>,
        lines: Vec<String>,
        heard_at: Instant,
    },
    /// Le repérage échoue de façon répétée.
    Failing(String),
    /// Il remarche.
    Answering,
    /// Mode partagé : une explication n'a pas été montrée, ou a été retirée.
    Gone(Gone),
}

/// État partagé entre la fenêtre et l'écoute.
#[derive(Debug, Default)]
pub struct Live {
    enabled: AtomicBool,
    /// Ce que la personne dit connaître ou non.
    known: Mutex<String>,
    /// Où noter un « Je connais ». Absent en écoute confidentielle.
    file: Option<PathBuf>,
    /// Les explications sont montrées à tous.
    audience: bool,
    /// Ceux qui les lisent, si la personne les connaît.
    group: Option<Audience>,
    events: Mutex<VecDeque<Event>>,
    wake: Notify,
}

impl std::fmt::Debug for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Event")
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn knowledge_path(cfg: &Config) -> PathBuf {
    Path::new(&cfg.admin.data_dir).join("connaissances.txt")
}

pub fn read_knowledge(path: &Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        other => other.with_context(|| format!("lecture de {}", path.display())),
    }
}

pub fn save_knowledge(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("écriture de {}", path.display()))
}

impl Live {
    pub fn new(cfg: &Config, enabled: bool, confidential: bool) -> Result<Arc<Self>> {
        let path = knowledge_path(cfg);
        Ok(Arc::new(Self {
            enabled: AtomicBool::new(enabled),
            known: Mutex::new(read_knowledge(&path)?),
            file: (!confidential).then_some(path),
            ..Self::default()
        }))
    }

    /// Pour toute une salle : toujours actif, sans rien de ce que la personne connaît.
    pub fn for_audience(group: Option<Audience>) -> Arc<Self> {
        let profile = group.as_ref().map(Audience::profile);
        Arc::new(Self {
            enabled: AtomicBool::new(true),
            known: Mutex::new(profile.unwrap_or_else(|| AUDIENCE.to_string())),
            audience: true,
            group,
            ..Self::default()
        })
    }

    pub fn group(&self) -> Option<&Audience> {
        self.group.as_ref()
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
    }

    pub fn push(&self, event: Event) {
        lock(&self.events).push_back(event);
        self.wake.notify_one();
    }

    pub async fn next(&self) -> Event {
        loop {
            if let Some(event) = lock(&self.events).pop_front() {
                return event;
            }
            self.wake.notified().await;
        }
    }

    /// Retient que ce sujet est connu, pour cette écoute et les suivantes.
    pub fn know(&self, subject: &str) -> Result<()> {
        let mut known = lock(&self.known);
        if !known.is_empty() && !known.ends_with('\n') {
            known.push('\n');
        }
        known.push_str(&format!("Je connais : {}\n", subject.trim()));
        match &self.file {
            Some(path) => save_knowledge(path, &known),
            None => Ok(()),
        }
    }
}

fn parse_subject(raw: &str) -> Option<String> {
    raw.lines()
        .find_map(|line| line.trim().strip_prefix("SUJET"))
        .map(|rest| rest.trim_start_matches([' ', ':']).trim().to_string())
        // Le modèle écrit parfois « SUJET : RIEN », ou « SUJET : <mot>, donc : RIEN ».
        .filter(|s| !s.is_empty() && !s.ends_with("RIEN"))
}

/// Lit les phrases une par une ; celles qui arrivent pendant une lecture sont lues ensemble après.
pub struct Detector {
    backend: Ai,
    system: String,
    live: Arc<Live>,
    pending: Vec<String>,
    signalled: Vec<String>,
    reading: bool,
    failures: Arc<std::sync::atomic::AtomicU32>,
}

impl Detector {
    pub fn new(cfg: &Config, category: &Category, live: Arc<Live>) -> Result<Self> {
        let provider = cfg.meeting.provider_for(category.confidential);
        let mut system = system_prompt(category, cfg.meeting.language);
        if live.audience && !category.instructions.is_empty() {
            system += &format!("\n\n{FOR_ALL}");
        }
        if let Some(group) = live.group() {
            system += &format!("\n\n{}", LESSON.trim());
            if !group.today.is_empty() {
                system += &format!("\n\n{}", TOPIC.trim().replace("{today}", &group.today));
            }
        }
        Ok(Self {
            backend: Ai::alone(cfg, provider, &cfg.meeting.models(provider).detection)?,
            system,
            live,
            pending: Vec::new(),
            signalled: Vec::new(),
            reading: false,
            failures: Arc::default(),
        })
    }

    pub fn hear(&mut self, text: &str) {
        if self.live.enabled() {
            self.pending.push(text.to_string());
        } else {
            self.pending.clear();
        }
    }

    /// À appeler à la fin d'une lecture.
    pub fn done(&mut self, subject: Option<&str>) {
        self.reading = false;
        self.signalled.extend(subject.map(str::to_string));
    }

    /// Ces sujets pourront être signalés de nouveau.
    pub fn forget(&mut self, names: &[String]) {
        self.signalled.retain(|s| !names.contains(s));
    }

    /// Phrases à lire maintenant, s'il y en a assez et qu'aucune lecture n'est en cours.
    fn take(&mut self) -> Option<Vec<String>> {
        let words: usize = self
            .pending
            .iter()
            .map(|t| t.split_whitespace().count())
            .sum();
        if self.reading || !self.live.enabled() || words < MIN_WORDS {
            return None;
        }
        self.reading = true;
        Some(std::mem::take(&mut self.pending))
    }

    /// `lines` : la dernière minute, phrases en attente comprises. `explained` : sujets des cartes.
    pub fn read(
        &mut self,
        lines: Vec<String>,
        explained: Vec<String>,
    ) -> Option<impl Future<Output = ()> + Send + 'static> {
        let last = self.take()?;
        let heard_at = Instant::now();
        let end = lines.len().saturating_sub(last.len());
        let earlier = &lines[end.saturating_sub(CONTEXT)..end];
        let or = |text: String, empty: &str| match text.trim() {
            "" => empty.to_string(),
            text => text.to_string(),
        };
        let signalled = [self.signalled.clone(), explained].concat().join(", ");
        let prompt = prompt(
            &self.system,
            &or(lock(&self.live.known).clone(), "non renseigné"),
            &or(signalled, "rien"),
            &earlier.join("\n"),
            &last.join("\n"),
        );
        let (backend, live) = (self.backend.clone(), Arc::clone(&self.live));
        let failures = Arc::clone(&self.failures);
        Some(async move {
            let answer = tokio::time::timeout(TIMEOUT, ask(&backend, prompt))
                .await
                .context("pas de réponse à temps")
                .and_then(|r| r);
            let subject = match answer {
                Ok(raw) => {
                    if failures.swap(0, Ordering::Relaxed) >= FAILURES {
                        live.push(Event::Answering);
                    }
                    parse_subject(&raw)
                }
                Err(err) => {
                    tracing::warn!("repérage en échec : {err:#}");
                    if failures.fetch_add(1, Ordering::Relaxed) + 1 == FAILURES {
                        live.push(Event::Failing(format!("{err:#}")));
                    }
                    None
                }
            };
            live.push(Event::Read {
                subject,
                lines,
                heard_at,
            });
        })
    }
}

fn system_prompt(category: &Category, language: Written) -> String {
    let base = match language {
        Written::Fr => SYSTEM.to_string(),
        Written::En => format!("{SYSTEM}\nÉcris le sujet en anglais, après « SUJET : »."),
    };
    if category.instructions.is_empty() {
        return base;
    }
    format!(
        "{base}\n\nCONSIGNES DE LA PERSONNE pour ce type d'écoute ({}). Elles précisent quoi \
         signaler ; la réponse garde la forme ci-dessus :\n{}",
        category.name, category.instructions
    )
}

fn prompt(system: &str, profile: &str, signalled: &str, earlier: &str, last: &str) -> Prompt {
    Prompt {
        system: system.to_string(),
        user: format!(
            "PROFIL : {profile}\n\nDÉJÀ SIGNALÉ : {signalled}\n\nPLUS TÔT :\n{earlier}\n\nCE QUI VIENT D'ÊTRE DIT :\n{last}"
        ),
        image: None,
    }
}

/// Un repérage isolé, pour essayer un modèle.
pub async fn detect_once(
    ai: &Ai,
    category: &Category,
    language: Written,
    line: &str,
) -> Result<Option<String>> {
    let raw = ask(
        ai,
        prompt(
            &system_prompt(category, language),
            "non renseigné",
            "rien",
            "",
            line,
        ),
    )
    .await?;
    Ok(parse_subject(&raw))
}

async fn ask(backend: &Ai, prompt: Prompt) -> Result<String> {
    let mut stream = backend.stream(prompt).await?;
    let mut raw = String::new();
    while let Some(event) = stream.next().await {
        if let LlmEvent::Text(text) = event? {
            raw.push_str(&text);
        }
    }
    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories;

    #[test]
    fn instructions_reach_the_detection() {
        let mut category = categories::originals().remove(0);
        assert_eq!(system_prompt(&category, Written::Fr), SYSTEM);
        assert!(system_prompt(&category, Written::En).contains("en anglais"));
        category.instructions = "Signale les délais.".into();
        assert!(system_prompt(&category, Written::Fr).ends_with("Signale les délais."));
    }

    #[test]
    fn only_a_subject_line_counts() {
        assert_eq!(parse_subject("RIEN"), None);
        assert_eq!(parse_subject("SUJET : "), None);
        assert_eq!(parse_subject("SUJET : RIEN"), None);
        assert_eq!(
            parse_subject("SUJET : TVA est la notion du jour, donc : RIEN"),
            None
        );
        assert_eq!(
            parse_subject("Voici.\nSUJET : index partiel\n").as_deref(),
            Some("index partiel")
        );
    }

    #[test]
    fn sentences_wait_for_the_current_reading() {
        let live = Arc::new(Live::default());
        let mut detector = Detector::new(
            &Config::default(),
            &categories::originals()[2],
            Arc::clone(&live),
        )
        .unwrap();
        detector.hear("une phrase entendue avant l'activation");
        assert!(detector.take().is_none());
        live.set(true);
        detector.hear("oui, d'accord");
        assert!(detector.take().is_none(), "trop court pour un appel");
        detector.hear("on ajoute un index partiel");
        assert_eq!(detector.take().unwrap().len(), 2);
        detector.hear("et ensuite on relance le vacuum");
        detector.hear("sur toute la base");
        assert!(detector.take().is_none(), "une lecture est en cours");
        detector.done(Some("index partiel"));
        detector.forget(&["vacuum".into()]);
        assert_eq!(detector.signalled, ["index partiel"]);
        detector.forget(&["index partiel".into()]);
        assert!(detector.signalled.is_empty());
        assert_eq!(detector.take().unwrap().len(), 2);
    }

    #[test]
    fn a_room_ignores_what_the_person_knows() {
        let live = Live::for_audience(None);
        assert!(live.enabled() && live.file.is_none());
        assert_eq!(*lock(&live.known), AUDIENCE);
        let mut category = categories::originals().remove(0);
        let detector = |c: &Category| Detector::new(&Config::default(), c, Arc::clone(&live));
        assert_eq!(detector(&category).unwrap().system, SYSTEM);
        category.instructions = "Je suis développeur.".into();
        assert!(detector(&category).unwrap().system.ends_with(FOR_ALL));
    }

    #[test]
    fn a_group_is_described_and_the_lesson_is_left_to_the_teacher() {
        let group = crate::groups::Group {
            id: "6e".into(),
            name: "Classe de 6e".into(),
            known: "sève".into(),
        };
        let audience = |today| Some(Audience::new(group.clone(), today).unwrap());
        let category = &categories::originals()[0];
        let live = Live::for_audience(audience("la photosynthèse"));
        assert_eq!(
            *lock(&live.known),
            "Classe de 6e. Ils connaissent déjà : sève."
        );
        let system = Detector::new(&Config::default(), category, live)
            .unwrap()
            .system;
        assert!(system.starts_with(SYSTEM) && system.contains("DU JOUR : la photosynthèse."));
        assert!(system.contains(LESSON.trim()));
        let live = Live::for_audience(audience(""));
        let detector = Detector::new(&Config::default(), category, live).unwrap();
        // Sans notion du jour, la carte ne répond pas non plus à la place des élèves.
        assert_eq!(detector.system, format!("{SYSTEM}\n\n{}", LESSON.trim()));
    }

    #[test]
    fn what_is_known_is_saved_unless_confidential() {
        let dir = std::env::temp_dir().join(format!("visio-direct-{}", std::process::id()));
        let mut cfg = Config::default();
        cfg.admin.data_dir = dir.display().to_string();
        let path = knowledge_path(&cfg);
        save_knowledge(&path, "Je maîtrise Laravel").unwrap();

        Live::new(&cfg, true, true)
            .unwrap()
            .know("covenant")
            .unwrap();
        assert_eq!(read_knowledge(&path).unwrap(), "Je maîtrise Laravel");
        Live::new(&cfg, true, false).unwrap().know("MTU").unwrap();
        assert_eq!(
            read_knowledge(&path).unwrap(),
            "Je maîtrise Laravel\nJe connais : MTU\n"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

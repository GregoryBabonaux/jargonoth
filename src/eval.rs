//! Évaluation de la détection sur des dialogues étiquetés, sans audio : pour chaque segment,
//! le prompt réel est envoyé au LLM et on regarde si une suggestion sortirait à l'écran.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use futures::StreamExt;
use serde::Deserialize;

use crate::config::Config;
use crate::detect;
use crate::llm::claude_cli::ClaudeCliBackend;
use crate::llm::openrouter::OpenRouterBackend;
use crate::llm::switch::{Mode, ModeCell, SwitchBackend};
use crate::llm::{EventStream, LlmBackend, LlmEvent, Prompt};
use crate::prompt::{self, SkipGate};
use crate::style::Detection;
use crate::transcript::Transcript;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expect {
    /// Une suggestion doit s'afficher.
    Answer,
    /// Rien ne doit s'afficher.
    Skip,
    /// Cas discutable : hors calcul.
    Either,
}

#[derive(Debug, Deserialize)]
struct EvalFile {
    name: String,
    #[serde(default)]
    context: String,
    segments: Vec<EvalSegment>,
}

#[derive(Debug, Deserialize)]
struct EvalSegment {
    text: String,
    expect: Expect,
}

enum Backend {
    Claude(ClaudeCliBackend),
    OpenRouter(OpenRouterBackend),
    Race(SwitchBackend),
}

impl Backend {
    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        match self {
            Self::Claude(b) => b.stream(prompt).await,
            Self::OpenRouter(b) => b.stream(prompt).await,
            Self::Race(b) => b.stream(prompt).await,
        }
    }

    /// Nombre d'appels simultanés que le backend supporte sans fausser le résultat.
    fn concurrency(&self) -> usize {
        match self {
            Self::OpenRouter(_) => 6,
            // Un seul process claude prêt à la fois.
            Self::Claude(_) | Self::Race(_) => 1,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Suggestion attendue et affichée.
    pub hit: usize,
    /// Suggestion attendue, rien d'affiché.
    pub missed: usize,
    /// Rien d'attendu, suggestion affichée.
    pub noise: usize,
    /// Rien d'attendu, rien d'affiché.
    pub quiet: usize,
    /// Cas discutables, hors calcul.
    pub ignored: usize,
}

impl Counts {
    pub fn add(&mut self, expect: Expect, shown: bool) {
        match (expect, shown) {
            (Expect::Answer, true) => self.hit += 1,
            (Expect::Answer, false) => self.missed += 1,
            (Expect::Skip, true) => self.noise += 1,
            (Expect::Skip, false) => self.quiet += 1,
            (Expect::Either, _) => self.ignored += 1,
        }
    }

    pub fn merge(&mut self, other: Counts) {
        self.hit += other.hit;
        self.missed += other.missed;
        self.noise += other.noise;
        self.quiet += other.quiet;
        self.ignored += other.ignored;
    }

    /// Part des questions attendues qui ont reçu une suggestion.
    pub fn recall(&self) -> Option<f64> {
        let total = self.hit + self.missed;
        (total > 0).then(|| self.hit as f64 / total as f64)
    }

    /// Part des suggestions affichées qui étaient attendues.
    pub fn precision(&self) -> Option<f64> {
        let total = self.hit + self.noise;
        (total > 0).then(|| self.hit as f64 / total as f64)
    }
}

fn percent(value: Option<f64>) -> String {
    match value {
        Some(v) => format!("{:.0} %", v * 100.0),
        None => "-".to_string(),
    }
}

/// Texte qui serait affiché pour ce prompt : vide si le modèle répond `SKIP`.
async fn shown_text(
    backend: &Backend,
    prompt: Prompt,
    segment: &str,
    prefilter: Option<Detection>,
) -> Result<String> {
    if prefilter.is_some_and(|detection| !detect::worth_asking(segment, detection)) {
        return Ok(String::new());
    }
    let mut stream = backend.stream(prompt).await?;
    let mut gate = SkipGate::for_segment(segment);
    let mut shown = String::new();
    while let Some(item) = stream.next().await {
        match item? {
            LlmEvent::Text(text) => {
                if let Some(out) = gate.push(&text) {
                    shown.push_str(&out);
                }
            }
            LlmEvent::Restart { .. } => {
                gate = SkipGate::for_segment(segment);
                shown.clear();
            }
        }
    }
    if let Some(out) = gate.finish() {
        shown.push_str(&out);
    }
    Ok(shown.trim().to_string())
}

fn load(path: &Path) -> Result<EvalFile> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("lecture de {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("analyse de {}", path.display()))
}

pub async fn run(cfg: &Config, files: &[PathBuf], passes: u32, backend_name: &str) -> Result<()> {
    if files.is_empty() {
        bail!("aucun fichier d'évaluation");
    }
    let sets: Vec<EvalFile> = files.iter().map(|p| load(p)).collect::<Result<_>>()?;
    let limit = Duration::from_millis(cfg.llm.first_token_timeout_ms);
    let prefilter = cfg.assistant.prefilter.then_some(cfg.assistant.detection);
    println!("Écoute : {}\n", cfg.assistant.detection.label());
    let mut total = Counts::default();
    let mut failures = 0usize;
    let started = Instant::now();

    for set in &sets {
        let context = (!set.context.trim().is_empty()).then_some(set.context.as_str());
        let system = prompt::for_language(
            prompt::system_prompt(cfg.assistant.style, cfg.assistant.detection, context, false),
            &cfg.stt.language,
        );

        // Un backend par jeu : le process claude est lié à son system prompt.
        let backend = match backend_name {
            "openrouter" => {
                Backend::OpenRouter(OpenRouterBackend::from_env(cfg.llm.openrouter.clone())?)
            }
            "claude" => {
                let claude = ClaudeCliBackend::new(cfg.llm.claude.clone());
                claude.prewarm(&system)?;
                Backend::Claude(claude)
            }
            "course" => {
                let claude = Arc::new(ClaudeCliBackend::new(cfg.llm.claude.clone()));
                claude.prewarm(&system)?;
                let openrouter = Arc::new(OpenRouterBackend::from_env(cfg.llm.openrouter.clone())?);
                Backend::Race(SwitchBackend::new(
                    ModeCell::new(Mode::Race),
                    claude,
                    openrouter,
                    limit,
                ))
            }
            other => bail!("backend inconnu : {other} (openrouter, claude ou course)"),
        };
        if !matches!(backend, Backend::OpenRouter(_)) {
            tokio::time::sleep(Duration::from_millis(1500)).await;
        }

        // Prompts identiques à ceux de l'écoute : transcript glissant + dernier segment.
        let now = Instant::now();
        let mut transcript =
            Transcript::new(Duration::from_secs(cfg.assistant.transcript_window_s));
        let prompts: Vec<Prompt> = set
            .segments
            .iter()
            .map(|segment| {
                let history = transcript.recent(now);
                let prompt = prompt::build(&system, &history, &segment.text, &[]);
                transcript.push(now, &segment.text);
                prompt
            })
            .collect();

        let filtered = set
            .segments
            .iter()
            .filter(|s| prefilter.is_some_and(|d| !detect::worth_asking(&s.text, d)))
            .count();
        println!(
            "\n## {} ({} segments dont {filtered} écartés par le pré-filtre, backend {backend_name})\n",
            set.name,
            set.segments.len()
        );
        let mut set_counts = Counts::default();
        for pass in 1..=passes {
            let backend = &backend;
            let slow = !matches!(backend, Backend::OpenRouter(_));
            let mut results: Vec<(usize, Result<String>)> =
                futures::stream::iter(prompts.iter().cloned().enumerate())
                    .map(|(i, prompt)| async move {
                        let out =
                            shown_text(backend, prompt, &set.segments[i].text, prefilter).await;
                        if slow {
                            // Laisse le process claude suivant démarrer.
                            tokio::time::sleep(Duration::from_millis(900)).await;
                        }
                        (i, out)
                    })
                    .buffer_unordered(backend.concurrency())
                    .collect()
                    .await;
            results.sort_by_key(|(i, _)| *i);

            let mut counts = Counts::default();
            for (i, result) in results {
                let segment = &set.segments[i];
                let shown = match result {
                    Ok(shown) => shown,
                    Err(err) => {
                        failures += 1;
                        println!("- passe {pass}, #{} : appel en échec ({err:#})", i + 1);
                        continue;
                    }
                };
                let is_shown = !shown.is_empty();
                counts.add(segment.expect, is_shown);
                let first_line = shown.lines().next().unwrap_or_default();
                match (segment.expect, is_shown) {
                    (Expect::Answer, false) => {
                        println!("- passe {pass}, #{} MANQUÉ : « {} »", i + 1, segment.text)
                    }
                    (Expect::Skip, true) => println!(
                        "- passe {pass}, #{} EN TROP : « {} » -> {first_line}",
                        i + 1,
                        segment.text
                    ),
                    _ => {}
                }
            }
            set_counts.merge(counts);
        }
        println!(
            "\nSur {passes} passe(s) : {} questions sur {} avec suggestion (rappel {}), {} suggestion(s) en trop sur {} segments sans question, précision {}.",
            set_counts.hit,
            set_counts.hit + set_counts.missed,
            percent(set_counts.recall()),
            set_counts.noise,
            set_counts.noise + set_counts.quiet,
            percent(set_counts.precision()),
        );
        total.merge(set_counts);
    }

    println!(
        "\n## Total\n\n| Questions avec suggestion | Rappel | Suggestions en trop | Précision | Cas discutables ignorés | Appels en échec | Durée |\n|---|---|---|---|---|---|---|\n| {} / {} | {} | {} / {} | {} | {} | {failures} | {:.0} s |",
        total.hit,
        total.hit + total.missed,
        percent(total.recall()),
        total.noise,
        total.noise + total.quiet,
        percent(total.precision()),
        total.ignored,
        started.elapsed().as_secs_f64(),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_rates() {
        let mut c = Counts::default();
        for (expect, shown) in [
            (Expect::Answer, true),
            (Expect::Answer, true),
            (Expect::Answer, true),
            (Expect::Answer, false),
            (Expect::Skip, true),
            (Expect::Skip, false),
            (Expect::Skip, false),
            (Expect::Either, true),
            (Expect::Either, false),
        ] {
            c.add(expect, shown);
        }
        assert_eq!(
            c,
            Counts {
                hit: 3,
                missed: 1,
                noise: 1,
                quiet: 2,
                ignored: 2
            }
        );
        assert_eq!(c.recall(), Some(0.75));
        assert_eq!(c.precision(), Some(0.75));
    }

    #[test]
    fn rates_are_undefined_without_data() {
        let c = Counts::default();
        assert_eq!(c.recall(), None);
        assert_eq!(c.precision(), None);
        assert_eq!(percent(None), "-");
        assert_eq!(percent(Some(0.966)), "97 %");
    }

    #[test]
    fn merge_adds_up() {
        let mut a = Counts {
            hit: 1,
            missed: 2,
            noise: 3,
            quiet: 4,
            ignored: 5,
        };
        a.merge(Counts {
            hit: 10,
            missed: 20,
            noise: 30,
            quiet: 40,
            ignored: 50,
        });
        assert_eq!(
            a,
            Counts {
                hit: 11,
                missed: 22,
                noise: 33,
                quiet: 44,
                ignored: 55
            }
        );
    }

    #[test]
    fn repo_eval_files_parse_and_are_labelled() {
        for name in [
            "eval_entretien.json",
            "eval_client.json",
            "eval_difficile.json",
            "eval_validation.json",
            "eval_validation2.json",
        ] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name);
            let set = load(&path).unwrap();
            assert!(set.segments.len() >= 30, "{name}");
            let answers = set
                .segments
                .iter()
                .filter(|s| s.expect == Expect::Answer)
                .count();
            let skips = set
                .segments
                .iter()
                .filter(|s| s.expect == Expect::Skip)
                .count();
            assert!(
                answers >= 7 && skips >= 15,
                "{name} : {answers} questions, {skips} silences"
            );
            assert!(
                set.segments.iter().all(|s| !s.text.trim().is_empty()),
                "{name}"
            );
        }
    }
}

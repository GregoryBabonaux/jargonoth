//! Mode `--bench` : rejoue un WAV en temps réel et mesure la latence de chaque étape,
//! pour plusieurs backends LLM alimentés par les mêmes segments.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use futures::StreamExt;
use tokio::sync::mpsc::unbounded_channel;

use crate::config::Config;
use crate::listen::{Heard, run_wav};
use crate::llm::claude_cli::ClaudeCliBackend;
use crate::llm::fallback::FallbackBackend;
use crate::llm::openrouter::OpenRouterBackend;
use crate::llm::{EventStream, LlmBackend, LlmEvent, Prompt};
use crate::prompt;
use crate::stt::SttClient;
use crate::transcript::Transcript;

/// Backend à mesurer.
enum Variant {
    Claude(ClaudeCliBackend),
    OpenRouter(OpenRouterBackend),
    Race(FallbackBackend<ClaudeCliBackend, OpenRouterBackend>),
}

impl Variant {
    async fn stream(&self, prompt: Prompt) -> Result<EventStream> {
        match self {
            Self::Claude(b) => b.stream(prompt).await,
            Self::OpenRouter(b) => b.stream(prompt).await,
            Self::Race(b) => b.stream(prompt).await,
        }
    }
}

/// Mesures d'un segment, communes à tous les backends.
#[derive(Debug, Clone, Copy)]
struct SegmentSample {
    /// Fin de parole -> segment fermé par le VAD.
    vad_ms: f64,
    /// Segment fermé -> texte reçu du STT.
    stt_ms: f64,
}

/// Mesures d'un appel LLM pour un segment.
#[derive(Debug, Clone)]
struct LlmSample {
    variant: usize,
    /// Texte disponible -> premier token.
    first_token_ms: Option<f64>,
    /// Texte disponible -> réponse complète.
    complete_ms: Option<f64>,
    /// Fin de parole -> premier token.
    speech_to_first_ms: Option<f64>,
    skipped: bool,
    failed: bool,
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Centile par rang le plus proche, sur des valeurs triées.
fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (p / 100.0 * sorted.len() as f64).ceil() as usize;
    Some(sorted[rank.clamp(1, sorted.len()) - 1])
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Stats {
    n: usize,
    median: f64,
    p90: f64,
    min: f64,
    max: f64,
}

fn stats(values: impl IntoIterator<Item = f64>) -> Option<Stats> {
    let mut sorted: Vec<f64> = values.into_iter().collect();
    sorted.sort_by(|a, b| a.total_cmp(b));
    Some(Stats {
        n: sorted.len(),
        median: percentile(&sorted, 50.0)?,
        p90: percentile(&sorted, 90.0)?,
        min: *sorted.first()?,
        max: *sorted.last()?,
    })
}

fn row(out: &mut String, label: &str, s: Option<Stats>) {
    match s {
        Some(s) => {
            let _ = writeln!(
                out,
                "| {label} | {} | {:.0} | {:.0} | {:.0} | {:.0} |",
                s.n, s.median, s.p90, s.min, s.max
            );
        }
        None => {
            let _ = writeln!(out, "| {label} | 0 | - | - | - | - |");
        }
    }
}

const HEADER: &str =
    "| Étape | n | Médiane (ms) | p90 (ms) | Min | Max |\n|---|---|---|---|---|---|\n";

fn report(names: &[String], segments: &[SegmentSample], llm: &[LlmSample], runs: u32) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "## Étapes communes ({} segments sur {runs} rejeux)\n",
        segments.len()
    );
    out.push_str(HEADER);
    row(
        &mut out,
        "Fin de parole → segment fermé (VAD)",
        stats(segments.iter().map(|s| s.vad_ms)),
    );
    row(
        &mut out,
        "Segment fermé → texte (STT)",
        stats(segments.iter().map(|s| s.stt_ms)),
    );

    for (i, name) in names.iter().enumerate() {
        let samples: Vec<&LlmSample> = llm.iter().filter(|s| s.variant == i).collect();
        let questions: Vec<&&LlmSample> =
            samples.iter().filter(|s| !s.skipped && !s.failed).collect();
        let failed = samples.iter().filter(|s| s.failed).count();
        let _ = writeln!(
            out,
            "\n## {name}\n\n{} appels, {} suggestions affichées, {} sans suggestion (SKIP), {failed} en échec.\n",
            samples.len(),
            questions.len(),
            samples.iter().filter(|s| s.skipped).count(),
        );
        out.push_str(HEADER);
        row(
            &mut out,
            "Texte → premier token (tous les appels)",
            stats(samples.iter().filter_map(|s| s.first_token_ms)),
        );
        row(
            &mut out,
            "Texte → réponse complète (suggestions)",
            stats(questions.iter().filter_map(|s| s.complete_ms)),
        );
        row(
            &mut out,
            "**Fin de question → premier token** (suggestions)",
            stats(questions.iter().filter_map(|s| s.speech_to_first_ms)),
        );
        row(
            &mut out,
            "Fin de parole → premier token (tous les appels)",
            stats(samples.iter().filter_map(|s| s.speech_to_first_ms)),
        );
    }
    out
}

async fn measure(
    variant: usize,
    backend: Arc<Variant>,
    prompt: Prompt,
    speech_end: Instant,
) -> LlmSample {
    let started = Instant::now();
    let mut sample = LlmSample {
        variant,
        first_token_ms: None,
        complete_ms: None,
        speech_to_first_ms: None,
        skipped: false,
        failed: false,
    };
    let mut stream = match backend.stream(prompt).await {
        Ok(stream) => stream,
        Err(err) => {
            tracing::warn!("banc : appel en échec : {err:#}");
            sample.failed = true;
            return sample;
        }
    };
    let mut text = String::new();
    while let Some(item) = stream.next().await {
        match item {
            Ok(LlmEvent::Text(chunk)) => {
                if sample.first_token_ms.is_none() {
                    sample.first_token_ms = Some(ms(started.elapsed()));
                    sample.speech_to_first_ms = Some(ms(speech_end.elapsed()));
                }
                text.push_str(&chunk);
            }
            Ok(LlmEvent::Restart { .. }) => text.clear(),
            Err(err) => {
                tracing::warn!("banc : réponse interrompue : {err:#}");
                sample.failed = true;
                return sample;
            }
        }
    }
    sample.complete_ms = Some(ms(started.elapsed()));
    sample.failed = sample.first_token_ms.is_none();
    sample.skipped = text.trim_start().to_uppercase().starts_with(prompt::SKIP);
    sample
}

pub async fn run(cfg: &Config, wav: &Path, runs: u32) -> Result<()> {
    let stt = SttClient::start(cfg.stt.clone()).await?;
    if cfg.stt.warmup {
        let _ = stt.transcribe(&vec![0.0; 8000]).await;
    }

    let context_path = Path::new(&cfg.assistant.context_file);
    let context = if context_path.exists() {
        Some(
            std::fs::read_to_string(context_path)
                .with_context(|| format!("lecture de {}", context_path.display()))?,
        )
    } else {
        None
    };
    let system = prompt::for_language(
        prompt::system_prompt(
            cfg.assistant.style,
            cfg.assistant.detection,
            context.as_deref(),
            false,
        ),
        &cfg.stt.language,
    );

    // Chaque variante a ses propres process et connexions.
    let fresh = ClaudeCliBackend::new(crate::config::ClaudeConfig {
        respawn_every: 1,
        debug_delay_ms: 0,
        ..cfg.llm.claude.clone()
    });
    let reused = ClaudeCliBackend::new(crate::config::ClaudeConfig {
        respawn_every: u32::MAX,
        debug_delay_ms: 0,
        ..cfg.llm.claude.clone()
    });
    let race_claude = ClaudeCliBackend::new(crate::config::ClaudeConfig {
        respawn_every: 1,
        debug_delay_ms: 0,
        ..cfg.llm.claude.clone()
    });
    fresh.prewarm(&system)?;
    reused.prewarm(&system)?;
    race_claude.prewarm(&system)?;
    let limit = Duration::from_millis(cfg.llm.first_token_timeout_ms);
    let variants: Vec<(String, Arc<Variant>)> = vec![
        (
            "claude, process neuf à chaque appel".to_string(),
            Arc::new(Variant::Claude(fresh)),
        ),
        (
            "claude, process réutilisé (historique conservé)".to_string(),
            Arc::new(Variant::Claude(reused)),
        ),
        (
            format!("openrouter ({})", cfg.llm.openrouter.model),
            Arc::new(Variant::OpenRouter(OpenRouterBackend::from_env(
                cfg.llm.openrouter.clone(),
            )?)),
        ),
        (
            "course claude + openrouter".to_string(),
            Arc::new(Variant::Race(FallbackBackend::new(
                Arc::new(race_claude),
                Arc::new(OpenRouterBackend::from_env(cfg.llm.openrouter.clone())?),
                limit,
                true,
            ))),
        ),
    ];
    tokio::time::sleep(Duration::from_secs(2)).await;

    let mut segments = Vec::new();
    let mut llm = Vec::new();
    for round in 1..=runs {
        eprintln!("banc : rejeu {round}/{runs} de {}", wav.display());
        let (tx, mut rx) = unbounded_channel::<Heard>();
        let vad_cfg = cfg.vad.clone();
        let path = wav.to_path_buf();
        let pipeline = std::thread::Builder::new()
            .name("pipeline".to_string())
            .spawn(move || run_wav(&path, &vad_cfg, None, tx, true, &Default::default()))
            .context("lancement du thread audio")?;

        let mut transcript =
            Transcript::new(Duration::from_secs(cfg.assistant.transcript_window_s));
        let mut tasks = tokio::task::JoinSet::new();
        // Aucune carte n'est demandée pendant un banc.
        while let Some(Heard::Segment(closed)) = rx.recv().await {
            let silence = Duration::from_millis(closed.segment.trailing_silence_ms as u64);
            let speech_end = closed
                .closed_at
                .checked_sub(silence)
                .unwrap_or(closed.closed_at);
            let text = match stt.transcribe(&closed.segment.samples).await {
                Ok(t) if !t.text.is_empty() => t.text,
                Ok(_) => continue,
                Err(err) => {
                    tracing::warn!("banc : STT en échec : {err:#}");
                    continue;
                }
            };
            let text_at = Instant::now();
            segments.push(SegmentSample {
                vad_ms: ms(closed.closed_at.duration_since(speech_end)),
                stt_ms: ms(text_at.duration_since(closed.closed_at)),
            });
            let history = transcript.recent(text_at);
            let prompt = prompt::build(&system, &history, &text, &[]);
            transcript.push(text_at, &text);
            for (i, (_, backend)) in variants.iter().enumerate() {
                tasks.spawn(measure(i, Arc::clone(backend), prompt.clone(), speech_end));
            }
        }
        while let Some(sample) = tasks.join_next().await {
            llm.push(sample.context("tâche de mesure")?);
        }
        pipeline
            .join()
            .map_err(|_| anyhow!("le thread audio a paniqué"))??;
        // Laisse les process claude suivants démarrer avant le rejeu suivant.
        tokio::time::sleep(Duration::from_secs(3)).await;
    }

    let names: Vec<String> = variants.iter().map(|(name, _)| name.clone()).collect();
    println!("{}", report(&names, &segments, &llm, runs));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_nearest_rank() {
        let v: Vec<f64> = (1..=10).map(f64::from).collect();
        assert_eq!(percentile(&v, 50.0), Some(5.0));
        assert_eq!(percentile(&v, 90.0), Some(9.0));
        assert_eq!(percentile(&v, 100.0), Some(10.0));
        assert_eq!(percentile(&v, 0.0), Some(1.0));
        assert_eq!(percentile(&[], 50.0), None);
        assert_eq!(percentile(&[7.0], 90.0), Some(7.0));
    }

    #[test]
    fn stats_sort_their_input() {
        let s = stats([30.0, 10.0, 20.0]).unwrap();
        assert_eq!(
            s,
            Stats {
                n: 3,
                median: 20.0,
                p90: 30.0,
                min: 10.0,
                max: 30.0
            }
        );
        assert!(stats([]).is_none());
    }

    #[test]
    fn report_separates_suggestions_from_skips() {
        let segments = [SegmentSample {
            vad_ms: 608.0,
            stt_ms: 400.0,
        }; 2];
        let llm = vec![
            LlmSample {
                variant: 0,
                first_token_ms: Some(700.0),
                complete_ms: Some(900.0),
                speech_to_first_ms: Some(1700.0),
                skipped: false,
                failed: false,
            },
            LlmSample {
                variant: 0,
                first_token_ms: Some(500.0),
                complete_ms: Some(510.0),
                speech_to_first_ms: Some(1500.0),
                skipped: true,
                failed: false,
            },
        ];
        let out = report(&["x".to_string()], &segments, &llm, 1);
        assert!(
            out.contains(
                "2 appels, 1 suggestions affichées, 1 sans suggestion (SKIP), 0 en échec."
            )
        );
        assert!(out.contains(
            "| **Fin de question → premier token** (suggestions) | 1 | 1700 | 1700 | 1700 | 1700 |"
        ));
        assert!(
            out.contains("| Texte → premier token (tous les appels) | 2 | 500 | 700 | 500 | 700 |")
        );
        assert!(out.contains("| Segment fermé → texte (STT) | 2 | 400 | 400 | 400 | 400 |"));
    }
}

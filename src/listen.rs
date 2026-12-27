//! Écoute : audio -> segments -> transcription -> suggestion. Tout ce qui est à montrer
//! part dans un `Sink`, terminal ou overlay.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use futures::StreamExt;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::audio::capture;
use crate::audio::resample::{MonoResampler, downmix_to_mono};
use crate::audio::vad::{CloseReason, SAMPLE_RATE, Segment, Segmenter, SileroDetector};
use crate::categories::Category;
use crate::config::{Config, SttBackend, VadConfig};
use crate::detect;
use crate::live::{self, Detector, Live};
use crate::llm::claude_cli::ClaudeCliBackend;
use crate::llm::openrouter::OpenRouterBackend;
use crate::llm::switch::{ModeCell, SwitchBackend};
use crate::llm::{LlmBackend, LlmEvent, Prompt};
use crate::meeting::Cards;
use crate::prompt::{self, SkipGate};
use crate::screen;
use crate::stt::{self, SttClient};
use crate::style::{Style, StyleCell};
use crate::transcript::Transcript;
use crate::ui::{Sink, UiEvent};
use crate::usage;

#[derive(Debug, Clone, Default)]
pub struct ListenOptions {
    /// Rejoue ce WAV au lieu de capturer le son système.
    pub wav: Option<PathBuf>,
    /// Avec `wav` : sans attendre le temps réel.
    pub fast: bool,
    /// Dossier où enregistrer segments et captures (diagnostic).
    pub dump_segments: Option<PathBuf>,
    /// Transcrire sans demander de suggestion.
    pub no_suggest: bool,
    /// Contexte issu d'un profil ou d'une session (libellé, texte). Remplace `context_file`.
    pub context: Option<(String, String)>,
    /// Forme des suggestions, modifiable pendant l'écoute.
    pub style: Arc<StyleCell>,
    /// Écoute de réunion : des cartes à la demande, pas de suggestion de réponse.
    pub meeting: Option<Category>,
    /// Levé pour demander une carte (raccourci de l'overlay).
    pub card_request: Arc<AtomicBool>,
    /// Demandes de carte programmées, en secondes depuis le début de l'écoute (test).
    pub cards_at: Vec<f32>,
    /// Explications en direct, activables pendant une réunion.
    pub live: Arc<Live>,
}

/// Ce que le thread audio transmet, dans l'ordre.
pub(crate) enum Heard {
    Segment(Closed),
    /// Une carte est demandée sur tout ce qui précède.
    CardRequest(Instant),
}

/// Segment fermé, avec l'instant de sa fermeture.
pub(crate) struct Closed {
    pub(crate) index: usize,
    pub(crate) segment: Segment,
    pub(crate) closed_at: Instant,
}

/// Au-delà, les phrases s'accumulent et l'aide arrive trop tard.
const LOCAL_TOO_SLOW: Duration = Duration::from_secs(3);

/// En réunion : durée au-delà de laquelle une courte pause suffit à couper, et durée maximale.
const MEETING_SOFT_MAX_MS: u32 = 2_500;
const MEETING_MAX_MS: u32 = 6_000;

type Display = Arc<tokio::sync::Mutex<()>>;

pub async fn run(cfg: Config, opts: ListenOptions, sink: Sink, mode: Arc<ModeCell>) -> Result<()> {
    if cfg.stt.backend == SttBackend::Local {
        sink.send(UiEvent::Status {
            text: "Chargement de la transcription locale…".to_string(),
        });
    }
    let stt = Arc::new(SttClient::start(cfg.stt.clone()).await?);
    tracing::info!("STT : {} (langue {})", stt.model(), cfg.stt.language);

    if cfg.stt.warmup {
        let started = Instant::now();
        // Une demi-seconde de silence suffit à ouvrir la connexion.
        match stt.transcribe(&vec![0.0; SAMPLE_RATE as usize / 2]).await {
            Ok(_) => {
                let elapsed = started.elapsed();
                tracing::info!("appel STT à blanc : {} ms", elapsed.as_millis());
                // Whisper met le même temps sur une demi-seconde que sur une phrase entière.
                if cfg.stt.backend == SttBackend::Local && elapsed > LOCAL_TOO_SLOW {
                    sink.send(UiEvent::SttError {
                        index: 0,
                        error: format!(
                            "{:.0} s par phrase, machine trop lente pour transcrire en local",
                            elapsed.as_secs_f32()
                        ),
                    });
                }
            }
            Err(err) => {
                tracing::warn!("appel STT à blanc en échec : {err:#}");
                // À dire tout de suite : sans transcription, l'outil reste muet sans raison
                // apparente pendant toute l'écoute.
                sink.send(UiEvent::SttError {
                    index: 0,
                    error: format!("{err:#}"),
                });
            }
        }
    }

    if let Some(dir) = &opts.dump_segments {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }

    // Une seule chose s'affiche à la fois : un segment ou une suggestion entière.
    let display: Display = Arc::new(tokio::sync::Mutex::new(()));
    let mut cards = Cards::start(&cfg, opts.meeting.as_ref(), Arc::clone(&mode))?;
    if let Some(category) = &opts.meeting {
        sink.send(UiEvent::Mode {
            mode: mode.get().label().to_string(),
        });
        sink.send(UiEvent::Status {
            text: format!("Écoute : {}", category.name),
        });
    }
    let mut detector = opts
        .meeting
        .as_ref()
        .map(|category| Detector::new(&cfg, category, Arc::clone(&opts.live)))
        .transpose()?;
    let mut assistant = if opts.no_suggest || opts.meeting.is_some() {
        None
    } else {
        sink.send(UiEvent::Mode {
            mode: mode.get().label().to_string(),
        });
        Some(Assistant::start(
            &cfg,
            opts.context.clone(),
            Arc::clone(&display),
            sink.clone(),
            mode,
            Arc::clone(&opts.style),
        )?)
    };

    if let Some(path) = &opts.wav {
        sink.send(UiEvent::Status {
            text: format!("Lecture de {}", path.display()),
        });
    }

    let (tx, mut rx) = unbounded_channel::<Heard>();
    let mut vad_cfg = cfg.vad.clone();
    if opts.meeting.is_some() {
        // Aucune question à garder entière : couper plus tôt fait gagner jusqu'à 6 s à l'aide.
        vad_cfg.soft_max_ms = vad_cfg.soft_max_ms.min(MEETING_SOFT_MAX_MS);
        vad_cfg.max_segment_ms = vad_cfg.max_segment_ms.min(MEETING_MAX_MS);
    }
    let wav = opts.wav.clone();
    let fast = opts.fast;
    let status = sink.clone();
    let card = Arc::clone(&opts.card_request);
    let pipeline = std::thread::Builder::new()
        .name("pipeline".to_string())
        .spawn(move || match wav {
            Some(path) => run_wav(&path, &vad_cfg, tx, !fast, &card),
            None => run_live(&vad_cfg, tx, &status, &card),
        })
        .context("lancement du thread audio")?;

    for &at in &opts.cards_at {
        let card = Arc::clone(&opts.card_request);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs_f32(at.max(0.0))).await;
            card.store(true, Ordering::Relaxed);
        });
    }

    let mut tasks = tokio::task::JoinSet::new();
    loop {
        tokio::select! {
            heard = rx.recv() => {
                let closed = match heard {
                    Some(Heard::Segment(closed)) => closed,
                    Some(Heard::CardRequest(at)) => {
                        // Tout ce qui précède la demande est déjà transcrit.
                        if let Some(job) = cards.request(at, Arc::clone(&display), sink.clone()) {
                            tasks.spawn(job);
                        }
                        continue;
                    }
                    None => break,
                };
                if let Some(dir) = &opts.dump_segments {
                    let path = dir.join(format!("segment_{:03}.wav", closed.index));
                    let written = stt::encode_wav(&closed.segment.samples)
                        .and_then(|wav| std::fs::write(&path, wav).map_err(Into::into));
                    if let Err(err) = written {
                        tracing::warn!("écriture de {} : {err:#}", path.display());
                    }
                }
                // Transcription dans l'ordre des segments, pour un transcript cohérent.
                let speech_end = closed
                    .closed_at
                    .checked_sub(Duration::from_millis(closed.segment.trailing_silence_ms as u64))
                    .unwrap_or(closed.closed_at);
                let index = closed.index;
                let audio = Duration::from_millis(closed.segment.audio_ms() as u64);
                // La capture d'écran se fait pendant la transcription.
                let shooting = (cfg.screen.enabled && assistant.is_some()).then(|| {
                    let screen_cfg = cfg.screen.clone();
                    tokio::task::spawn_blocking(move || {
                        let started = Instant::now();
                        screen::capture(&screen_cfg).map(|shot| (shot, started.elapsed()))
                    })
                });
                let text = transcribe(&stt, closed, &display, &sink).await;
                let shot = match shooting {
                    Some(task) => finish_shot(task.await, index, opts.dump_segments.as_deref()),
                    None => None,
                };
                let Some(text) = text else { continue };
                cards.hear(&text);
                if let Some(detector) = detector.as_mut() {
                    detector.hear(&text);
                    if let Some(job) = detector.read(cards.recent(), cards.explained()) {
                        tasks.spawn(job);
                    }
                }
                if let Some(assistant) = assistant.as_mut() {
                    let job = assistant.prepare(index, &text, speech_end, audio, shot);
                    if cfg.assistant.prefilter
                        && !detect::worth_asking(&text, cfg.assistant.detection)
                    {
                        // Le segment est déjà dans le transcript : seul l'appel est évité.
                        tracing::debug!("#{index} pré-filtre : rien à quoi réagir, LLM non appelé");
                        usage::prefiltered();
                        continue;
                    }
                    tasks.spawn(job.run());
                }
            }
            event = opts.live.next(), if detector.is_some() => match event {
                live::Event::Read { subject, lines, heard_at } => {
                    let Some(detector) = detector.as_mut() else { continue };
                    detector.done(subject.as_deref());
                    if let Some(job) = detector.read(cards.recent(), cards.explained()) {
                        tasks.spawn(job);
                    }
                    if let Some(subject) = subject.filter(|_| opts.live.enabled()) {
                        tasks.spawn(cards.detected(subject, lines, heard_at, sink.clone()));
                    }
                }
                live::Event::Failing(error) => sink.send(UiEvent::Card {
                    id: 0,
                    fields: Vec::new(),
                    note: format!("Les explications automatiques ne répondent plus : {error}"),
                    first_ms: 0,
                    total_ms: 0,
                }),
            },
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("arrêt demandé");
                return Ok(());
            }
        }
    }
    while tasks.join_next().await.is_some() {}

    pipeline
        .join()
        .map_err(|_| anyhow!("le thread audio a paniqué"))?
}

type ShotTask = Result<Result<(screen::Shot, Duration)>, tokio::task::JoinError>;

fn finish_shot(result: ShotTask, index: usize, dump: Option<&Path>) -> Option<Arc<screen::Shot>> {
    match result {
        Ok(Ok((shot, took))) => {
            tracing::debug!(
                "#{index} capture : {} ({}x{}, {} Ko, {} ms)",
                shot.source,
                shot.width,
                shot.height,
                shot.jpeg.len() / 1024,
                took.as_millis()
            );
            if let Some(dir) = dump {
                let path = dir.join(format!("segment_{index:03}.jpg"));
                if let Err(err) = std::fs::write(&path, &shot.jpeg) {
                    tracing::warn!("écriture de {} : {err}", path.display());
                }
            }
            Some(Arc::new(shot))
        }
        Ok(Err(err)) => {
            tracing::warn!("#{index} capture d'écran impossible : {err:#}");
            None
        }
        Err(err) => {
            tracing::warn!("#{index} capture d'écran interrompue : {err}");
            None
        }
    }
}

/// Transcrit le segment, le signale à l'interface et renvoie son texte s'il n'est pas vide.
async fn transcribe(
    stt: &SttClient,
    closed: Closed,
    display: &tokio::sync::Mutex<()>,
    sink: &Sink,
) -> Option<String> {
    let Closed {
        index,
        segment,
        closed_at,
    } = closed;
    let started = Instant::now();
    let result = stt.transcribe(&segment.samples).await;
    let stt_ms = started.elapsed().as_millis() as u64;
    // Délai perçu : fin de la parole -> texte disponible.
    let total_ms = closed_at.elapsed().as_millis() as u64 + segment.trailing_silence_ms as u64;
    let note = match segment.reason {
        CloseReason::Silence => "",
        CloseReason::MaxDuration => "coupé : durée max",
        CloseReason::EndOfStream => "fin du flux",
        CloseReason::Requested => "coupé : carte demandée",
    };
    let _shown = display.lock().await;
    match result {
        Ok(transcript) => {
            usage::stt(transcript.usage.seconds, transcript.usage.cost);
            sink.send(UiEvent::Segment {
                index,
                text: transcript.text.clone(),
                audio_ms: segment.audio_ms(),
                vad_ms: segment.trailing_silence_ms,
                stt_ms,
                total_ms,
                note: note.to_string(),
            });
            (!transcript.text.is_empty()).then_some(transcript.text)
        }
        Err(err) => {
            sink.send(UiEvent::SttError {
                index,
                error: format!("{err:#}"),
            });
            None
        }
    }
}

const NOTE_CONTINUATION: &str = "Ce dernier segment est une question posée à la personne, dans la \
suite de sa prise de parole : réponds en forme B, pas SKIP.";

const NOTE_PERSONAL: &str = "Vérifie : si ce dernier segment pose une question à la personne, \
réponds en forme B. Si le contexte ne donne pas l'information, mets ce qui manque entre crochets. \
Réponds SKIP seulement si l'interlocuteur n'attend aucune réponse.";

/// Détection de question et suggestion de réponse, segment par segment.
struct Assistant {
    backend: Arc<SwitchBackend>,
    /// Un system prompt par style, dans l'ordre de `Style::ALL`.
    systems: Arc<[String; 2]>,
    style: Arc<StyleCell>,
    transcript: Transcript,
    display: Display,
    sink: Sink,
    /// Vrai si un contexte personnel (profil, session ou fichier) est chargé.
    has_context: bool,
    /// Silence maximal entre deux segments d'une même prise de parole.
    turn_gap: Duration,
    /// Numéro de la prise de parole en cours et fin de son dernier segment.
    turn: usize,
    last_speech_end: Option<Instant>,
    /// Suggestions déjà affichées pour la prise de parole en cours.
    shown: TurnShown,
}

/// (numéro de prise de parole, suggestions affichées pour elle)
type TurnShown = Arc<std::sync::Mutex<(usize, Vec<String>)>>;

impl Assistant {
    fn start(
        cfg: &Config,
        prepared: Option<(String, String)>,
        display: Display,
        sink: Sink,
        mode: Arc<ModeCell>,
        style: Arc<StyleCell>,
    ) -> Result<Self> {
        let context_path = Path::new(&cfg.assistant.context_file);
        let context = if let Some((label, text)) = prepared {
            tracing::info!("contexte : {label} ({} caractères)", text.chars().count());
            sink.send(UiEvent::Status {
                text: format!("Contexte : {label}"),
            });
            Some(text)
        } else if context_path.exists() {
            let text = std::fs::read_to_string(context_path)
                .with_context(|| format!("lecture de {}", context_path.display()))?;
            tracing::info!(
                "contexte : {} ({} caractères)",
                context_path.display(),
                text.chars().count()
            );
            Some(text)
        } else {
            tracing::info!(
                "contexte : {} absent, suggestions sans contexte",
                context_path.display()
            );
            None
        };
        let has_context = context.as_deref().is_some_and(|c| !c.trim().is_empty());
        let systems = Arc::new(Style::ALL.map(|s| {
            prompt::for_language(
                prompt::system_prompt(
                    s,
                    cfg.assistant.detection,
                    context.as_deref(),
                    cfg.screen.enabled,
                ),
                &cfg.stt.language,
            )
        }));
        tracing::info!(
            "suggestions : {}, écoute : {}",
            style.get().label(),
            cfg.assistant.detection.label()
        );
        sink.send(UiEvent::Style {
            style: style.get().id().to_string(),
        });
        if cfg.screen.enabled {
            let target = if cfg.screen.window_title.trim().is_empty() {
                "écran".to_string()
            } else {
                format!("fenêtre contenant « {} »", cfg.screen.window_title)
            };
            tracing::warn!(
                "vision activée : une capture ({target}) est envoyée au LLM à chaque segment"
            );
        }

        let claude = Arc::new(ClaudeCliBackend::new(cfg.llm.claude.clone()));
        claude.prewarm(&systems[style.get().index()])?;
        // Le process `claude` est lié à son system prompt : à chaque changement de style, on
        // en prépare un nouveau pour que la question suivante ne parte pas à froid.
        {
            let (claude, systems, style) = (
                Arc::clone(&claude),
                Arc::clone(&systems),
                Arc::clone(&style),
            );
            tokio::spawn(async move {
                loop {
                    style.changed().await;
                    if let Err(err) = claude.prewarm(&systems[style.get().index()]) {
                        tracing::warn!("claude : préparation après changement de style : {err:#}");
                    }
                }
            });
        }
        let openrouter = Arc::new(OpenRouterBackend::optional(cfg.llm.openrouter.clone())?);
        let backend = Arc::new(SwitchBackend::new(
            mode,
            claude,
            openrouter,
            Duration::from_millis(cfg.llm.first_token_timeout_ms),
        ));
        Ok(Self {
            backend,
            systems,
            style,
            transcript: Transcript::new(Duration::from_secs(cfg.assistant.transcript_window_s)),
            display,
            sink,
            has_context,
            turn_gap: Duration::from_millis(cfg.assistant.turn_gap_ms),
            turn: 0,
            last_speech_end: None,
            shown: Arc::new(std::sync::Mutex::new((0, Vec::new()))),
        })
    }

    /// Faut-il redemander si le modèle répond SKIP à ce segment, et avec quelle consigne ?
    fn retry_note(&self, text: &str, continues_a_question: bool) -> Option<&'static str> {
        if !text.contains('?') {
            return None;
        }
        if continues_a_question {
            return Some(NOTE_CONTINUATION);
        }
        // Avec un profil chargé, le modèle se tait parfois sur une question personnelle dont
        // il n'a pas la réponse, alors qu'une trame à compléter est attendue.
        (self.has_context && detect::addresses_person(text)).then_some(NOTE_PERSONAL)
    }

    /// Construit le prompt complet pour ce segment, puis l'ajoute au transcript.
    fn prepare(
        &mut self,
        index: usize,
        text: &str,
        speech_end: Instant,
        audio: Duration,
        shot: Option<Arc<screen::Shot>>,
    ) -> Suggestion {
        // Même prise de parole si l'interlocuteur a repris peu après son segment précédent.
        let started = speech_end.checked_sub(audio).unwrap_or(speech_end);
        let continues = self
            .last_speech_end
            .is_some_and(|previous| started.saturating_duration_since(previous) <= self.turn_gap);
        self.last_speech_end = Some(speech_end);
        let already_shown = {
            let mut shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
            if !continues {
                self.turn += 1;
                *shown = (self.turn, Vec::new());
            }
            shown.1.clone()
        };

        let now = Instant::now();
        let history = self.transcript.recent(now);
        let style = self.style.get();
        let system = &self.systems[style.index()];
        let mut prompt = prompt::build(system, &history, text, &already_shown);
        prompt.image = shot;
        self.transcript.push(now, text);
        Suggestion {
            backend: Arc::clone(&self.backend),
            display: Arc::clone(&self.display),
            sink: self.sink.clone(),
            prompt,
            segment: text.to_string(),
            index,
            turn: self.turn,
            style,
            shown: Arc::clone(&self.shown),
            retry_note: self.retry_note(text, !already_shown.is_empty()),
            speech_end,
        }
    }
}

struct Suggestion {
    backend: Arc<SwitchBackend>,
    display: Display,
    sink: Sink,
    prompt: Prompt,
    /// Texte du segment, pour vérifier que la question annoncée en vient.
    segment: String,
    index: usize,
    turn: usize,
    style: Style,
    shown: TurnShown,
    /// Consigne du second essai quand le modèle répond SKIP à une phrase qui a tout d'une
    /// question. `None` : pas de second essai.
    retry_note: Option<&'static str>,
    speech_end: Instant,
}

impl Suggestion {
    /// Interroge le LLM et transmet sa réponse au fil de l'eau, sauf si c'est `SKIP`.
    async fn run(self) {
        let index = self.index;
        // Verrou d'affichage pris à la première ligne montrée, avec le délai mesuré à ce moment.
        let mut shown: Option<(tokio::sync::OwnedMutexGuard<()>, Duration)> = None;
        let mut displayed = String::new();
        // Sortie brute du modèle, gardée pour comprendre pourquoi rien ne s'affiche.
        let mut raw = String::new();
        for attempt in 1..=2 {
            let mut prompt = self.prompt.clone();
            if attempt == 2
                && let Some(note) = self.retry_note
            {
                prompt.user.push_str("\n\n");
                prompt.user.push_str(note);
            }
            let mut stream = match self.backend.stream(prompt).await {
                Ok(stream) => stream,
                Err(err) => {
                    tracing::warn!("#{index} suggestion impossible : {err:#}");
                    return;
                }
            };
            let mut gate = SkipGate::for_segment(&self.segment);
            raw.clear();
            loop {
                let (out, last) = match stream.next().await {
                    Some(Ok(LlmEvent::Text(text))) => {
                        raw.push_str(&text);
                        (gate.push(&text), false)
                    }
                    Some(Ok(LlmEvent::Restart { backend, cause })) => {
                        tracing::debug!("#{index} reprise par {backend} : {cause}");
                        displayed.clear();
                        raw.clear();
                        if shown.is_some() {
                            self.sink.send(UiEvent::SuggestionRestart {
                                index,
                                backend: backend.to_string(),
                            });
                        }
                        gate = SkipGate::for_segment(&self.segment);
                        continue;
                    }
                    Some(Err(err)) => {
                        tracing::warn!("#{index} suggestion interrompue : {err:#}");
                        (gate.finish(), true)
                    }
                    None => (gate.finish(), true),
                };
                if let Some(text) = out {
                    if shown.is_none() {
                        let guard = Arc::clone(&self.display).lock_owned().await;
                        shown = Some((guard, self.speech_end.elapsed()));
                        self.sink.send(UiEvent::SuggestionStart {
                            index,
                            turn: self.turn,
                            style: self.style.id().to_string(),
                        });
                    }
                    displayed.push_str(&text);
                    self.sink.send(UiEvent::SuggestionText { index, text });
                }
                if last {
                    break;
                }
            }
            // Au milieu d'une question en plusieurs phrases, le modèle répond parfois SKIP à une
            // phrase qui est clairement une question : on redemande une fois.
            let model_skipped = raw.trim_start().to_uppercase().starts_with(prompt::SKIP);
            if shown.is_none() && attempt == 1 && self.retry_note.is_some() && model_skipped {
                tracing::debug!("#{index} SKIP sur une phrase interrogative : second essai");
                continue;
            }
            break;
        }
        match shown {
            Some((_guard, first)) => {
                // Retenu pour que la suite de la même prise de parole ne le répète pas.
                let mut turn_shown = self.shown.lock().unwrap_or_else(|e| e.into_inner());
                if turn_shown.0 == self.turn {
                    turn_shown.1.push(displayed.trim().to_string());
                }
                drop(turn_shown);
                self.sink.send(UiEvent::SuggestionEnd {
                    index,
                    first_ms: first.as_millis() as u64,
                    total_ms: self.speech_end.elapsed().as_millis() as u64,
                })
            }
            None => {
                let excerpt: String = raw.trim().chars().take(160).collect();
                tracing::debug!("#{index} rien d'affiché, sortie du modèle : « {excerpt} »");
            }
        }
    }
}

/// Capture le son système jusqu'à la fermeture du canal de sortie.
fn run_live(
    vad_cfg: &VadConfig,
    tx: UnboundedSender<Heard>,
    sink: &Sink,
    card: &AtomicBool,
) -> Result<()> {
    let capture = capture::start_loopback()?;
    tracing::info!(
        "capture loopback : {} ({} Hz, {} canaux)",
        capture.device_name,
        capture.sample_rate,
        capture.channels
    );
    let mut resampler = MonoResampler::new(capture.sample_rate)?;
    let mut segmenter = Segmenter::new(SileroDetector::new()?, vad_cfg);
    let mut index = 0;
    sink.send(UiEvent::Status {
        text: format!("À l'écoute : {}", capture.device_name),
    });

    // En loopback WASAPI, aucun bloc n'arrive quand rien n'est joué : on injecte du
    // silence pour que le VAD puisse quand même fermer le segment en cours.
    let gap = Duration::from_millis(100);
    let silence = vec![0.0f32; capture.sample_rate as usize / 10];
    loop {
        let mono = match capture.audio.recv_timeout(gap) {
            Ok(mono) => mono,
            Err(RecvTimeoutError::Timeout) => silence.clone(),
            Err(RecvTimeoutError::Disconnected) => bail!("la capture audio s'est arrêtée"),
        };
        let resampled = resampler.push(&mono)?;
        let mut segments = segmenter.push(&resampled);
        let card_wanted = card.swap(false, Ordering::Relaxed);
        if card_wanted {
            segments.extend(segmenter.cut());
        }
        for segment in segments {
            index += 1;
            let closed = Closed {
                index,
                segment,
                closed_at: Instant::now(),
            };
            if tx.send(Heard::Segment(closed)).is_err() {
                return Ok(());
            }
        }
        if card_wanted {
            let _ = tx.send(Heard::CardRequest(Instant::now()));
        }
    }
}

/// Rejoue un WAV dans le même pipeline, au rythme du temps réel si `realtime`.
pub(crate) fn run_wav(
    path: &Path,
    vad_cfg: &VadConfig,
    tx: UnboundedSender<Heard>,
    realtime: bool,
    card: &AtomicBool,
) -> Result<()> {
    let (mono, rate) = read_wav_mono(path)?;
    tracing::info!(
        "lecture de {} ({} Hz, {:.1} s)",
        path.display(),
        rate,
        mono.len() as f32 / rate as f32
    );
    let mut resampler = MonoResampler::new(rate)?;
    let mut segmenter = Segmenter::new(SileroDetector::new()?, vad_cfg);
    let mut index = 0;
    let mut emit = |segment: Segment| {
        index += 1;
        let _ = tx.send(Heard::Segment(Closed {
            index,
            segment,
            closed_at: Instant::now(),
        }));
    };

    // Une seconde de silence en fin de fichier pour fermer le dernier segment.
    let tail = vec![0.0f32; rate as usize];
    let started = Instant::now();
    let chunk_duration = Duration::from_millis(10);
    for (n, chunk) in mono
        .chunks(rate as usize / 100)
        .chain(tail.chunks(rate as usize / 100))
        .enumerate()
    {
        if realtime {
            // Le bloc n'est disponible qu'une fois « joué », comme en capture réelle.
            let due = started + chunk_duration * (n as u32 + 1);
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
        }
        let resampled = resampler.push(chunk)?;
        segmenter.push(&resampled).into_iter().for_each(&mut emit);
        if card.swap(false, Ordering::Relaxed) {
            segmenter.cut().into_iter().for_each(&mut emit);
            let _ = tx.send(Heard::CardRequest(Instant::now()));
        }
    }
    if let Some(segment) = segmenter.flush() {
        emit(segment);
    }
    Ok(())
}

fn read_wav_mono(path: &Path) -> Result<(Vec<f32>, u32)> {
    let mut reader =
        hound::WavReader::open(path).with_context(|| format!("ouverture de {}", path.display()))?;
    let spec = reader.spec();
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<_, _>>()
            .context("lecture des échantillons")?,
        hound::SampleFormat::Int => {
            let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 / scale))
                .collect::<Result<_, _>>()
                .context("lecture des échantillons")?
        }
    };
    Ok((
        downmix_to_mono(&interleaved, spec.channels as usize),
        spec.sample_rate,
    ))
}

//! Ce que le pipeline donne à voir. Le même flux d'événements alimente le terminal
//! et l'overlay.

use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use tokio::sync::mpsc::UnboundedSender;

use crate::meeting::Field;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiEvent {
    /// Information d'état (démarrage, périphérique capté...).
    Status {
        text: String,
    },
    /// Segment transcrit.
    Segment {
        index: usize,
        text: String,
        audio_ms: u32,
        vad_ms: u32,
        stt_ms: u64,
        /// Fin de parole -> texte disponible.
        total_ms: u64,
        /// Précision sur la fermeture du segment, vide en cas normal.
        note: String,
    },
    SttError {
        index: usize,
        error: String,
    },
    /// Une suggestion commence à s'afficher. `turn` numérote les prises de parole de
    /// l'interlocuteur : deux suggestions du même `turn` répondent à une même question en
    /// plusieurs phrases et s'affichent ensemble.
    SuggestionStart {
        index: usize,
        turn: usize,
        /// Forme de cette suggestion : `reponse` ou `antiseche`.
        style: String,
    },
    SuggestionText {
        index: usize,
        text: String,
    },
    /// Le texte déjà affiché est à jeter : un autre backend reprend.
    SuggestionRestart {
        index: usize,
        backend: String,
    },
    SuggestionEnd {
        index: usize,
        /// Fin de parole -> première ligne affichée.
        first_ms: u64,
        /// Fin de parole -> réponse complète.
        total_ms: u64,
    },
    /// Une carte est en préparation.
    CardStart,
    /// Texte déjà écrit d'une carte en cours d'écriture.
    CardPart {
        /// 0 : carte demandée. Sinon, numéro du sujet repéré.
        id: u32,
        fields: Vec<Field>,
    },
    /// Carte demandée, entière. Sans lignes, `note` dit pourquoi.
    Card {
        id: u32,
        fields: Vec<Field>,
        note: String,
        /// Demande -> première ligne affichée.
        first_ms: u64,
        /// Demande -> carte entière.
        total_ms: u64,
    },
    /// En direct, un sujet est repéré : la carte `id` suit.
    Topic {
        id: u32,
        subject: String,
    },
    /// Backend LLM actif.
    Mode {
        mode: String,
    },
    /// Forme des prochaines suggestions : `reponse` ou `antiseche`.
    Style {
        style: String,
    },
    /// Réglages de l'overlay, envoyés une fois à l'ouverture.
    Settings {
        opacity: f64,
        toggle: String,
        mode: String,
        style: String,
        clear: String,
        card: String,
        quit: String,
        /// Écoute de réunion : pas de suggestion de réponse, seulement des cartes.
        meeting: bool,
        /// Écoute confidentielle : « En direct » demande une confirmation.
        confidential: bool,
        /// « En direct » actif dès l'ouverture.
        live: bool,
        /// Langue des boutons et des messages.
        language: String,
    },
    /// Efface les suggestions affichées.
    Clear,
    /// Journal seulement : la personne a retiré cette explication en mode partagé.
    Withdrawn {
        id: u32,
        /// Départage les cartes demandées à la main, qui ont toutes le même `id`.
        term: String,
    },
    /// Journal seulement : titre donné à l'écoute par la personne. Le dernier compte.
    Title {
        text: String,
    },
    /// Journal seulement : la vidéo YouTube du navigateur, à chaque changement.
    #[cfg_attr(not(windows), allow(dead_code))]
    Video {
        title: String,
        channel: String,
        /// Identifiant de la vidéo.
        youtube: String,
        /// Inconnue pour un direct.
        position_ms: Option<u64>,
        /// Vitesse de lecture, 0 en pause.
        rate: f64,
        /// Depuis combien de temps elle jouait ainsi, avant d'être reconnue.
        since_ms: u64,
    },
    /// Journal seulement : adresse collée par la personne. La dernière compte.
    VideoAddress {
        /// Titre de la vidéo repérée, vide si aucune ne l'a été.
        title: String,
        youtube: String,
        /// Où en était la vidéo au début de l'écoute.
        start_s: u64,
    },
}

#[derive(Clone)]
pub enum Sink {
    Terminal,
    Channel(UnboundedSender<UiEvent>),
}

/// Journal des événements (une ligne JSON par événement), activé par `--log-events`.
static EVENT_LOG: Mutex<Option<(std::fs::File, Instant)>> = Mutex::new(None);

/// Ouvre le journal des événements. Chaque ligne porte `t_ms`, le temps écoulé depuis l'ouverture.
pub fn open_event_log(path: &Path) -> std::io::Result<()> {
    let file = std::fs::File::create(path)?;
    *EVENT_LOG.lock().unwrap_or_else(|e| e.into_inner()) = Some((file, Instant::now()));
    Ok(())
}

/// Inscrit au journal un événement émis hors du pipeline (raccourci de l'overlay).
pub fn log(event: &UiEvent) {
    log_event(event);
}

fn log_event(event: &UiEvent) {
    let mut guard = EVENT_LOG.lock().unwrap_or_else(|e| e.into_inner());
    let Some((file, started)) = guard.as_mut() else {
        return;
    };
    let Ok(mut value) = serde_json::to_value(event) else {
        return;
    };
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "t_ms".to_string(),
            serde_json::json!(started.elapsed().as_millis() as u64),
        );
    }
    let _ = writeln!(file, "{value}");
}

impl Sink {
    pub fn send(&self, event: UiEvent) {
        log_event(&event);
        match self {
            Self::Terminal => print_event(&event),
            Self::Channel(tx) => {
                // Récepteur parti : l'interface se ferme, rien à faire.
                let _ = tx.send(event);
            }
        }
    }
}

fn print_event(event: &UiEvent) {
    match event {
        UiEvent::Status { text } => tracing::info!("{text}"),
        UiEvent::Segment {
            index,
            text,
            audio_ms,
            vad_ms,
            stt_ms,
            total_ms,
            note,
        } => println!(
            "{}\n     {text}",
            segment_header(*index, *audio_ms, *vad_ms, *stt_ms, *total_ms, note)
        ),
        UiEvent::SttError { index, error } => println!("#{index:<3} [échec STT] {error}"),
        UiEvent::SuggestionStart { .. } => print!("  >> "),
        UiEvent::SuggestionText { text, .. } => {
            print!("{}", text.replace('\n', "\n     "));
            let _ = std::io::stdout().flush();
        }
        UiEvent::SuggestionRestart { backend, .. } => {
            print!("\n     [réponse interrompue, reprise par {backend}]\n     ");
        }
        UiEvent::SuggestionEnd {
            index,
            first_ms,
            total_ms,
        } => println!(
            "\n     [#{index} fin de parole -> premiers mots : {first_ms} ms, réponse complète : {total_ms} ms]"
        ),
        UiEvent::Card {
            id: _,
            fields,
            note,
            first_ms,
            total_ms,
        } => {
            println!("  == carte ({first_ms} ms, entière : {total_ms} ms) {note}");
            for field in fields {
                println!("     {} : {}", field.label, field.text);
            }
        }
        UiEvent::Topic { subject, .. } => println!("  .. sujet : {subject}"),
        UiEvent::Mode { mode } => tracing::info!("backend LLM : {mode}"),
        UiEvent::Style { style } => tracing::info!("suggestions : {style}"),
        // Propres à l'overlay.
        UiEvent::Settings { .. }
        | UiEvent::Clear
        | UiEvent::Withdrawn { .. }
        | UiEvent::Title { .. }
        | UiEvent::Video { .. }
        | UiEvent::VideoAddress { .. }
        | UiEvent::CardStart
        | UiEvent::CardPart { .. } => {}
    }
}

fn segment_header(
    index: usize,
    audio_ms: u32,
    vad_ms: u32,
    stt_ms: u64,
    total_ms: u64,
    note: &str,
) -> String {
    let note = if note.is_empty() {
        String::new()
    } else {
        format!(" ({note})")
    };
    format!(
        "#{index:<3} audio {:>5.1} s | VAD {vad_ms:>4} ms | STT {stt_ms:>5} ms | fin de parole -> texte {total_ms:>5} ms{note}",
        audio_ms as f32 / 1000.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_matches_the_terminal_format() {
        assert_eq!(
            segment_header(3, 4000, 608, 278, 886, ""),
            "#3   audio   4.0 s | VAD  608 ms | STT   278 ms | fin de parole -> texte   886 ms"
        );
        assert!(
            segment_header(1, 12_000, 0, 700, 700, "coupé : durée max")
                .ends_with(" (coupé : durée max)")
        );
    }

    #[test]
    fn events_serialize_with_a_kind_tag() {
        let json = serde_json::to_value(UiEvent::SuggestionText {
            index: 2,
            text: "Q: Où en est le budget ?\n".into(),
        })
        .unwrap();
        assert_eq!(json["kind"], "suggestion_text");
        assert_eq!(json["index"], 2);
        assert_eq!(json["text"], "Q: Où en est le budget ?\n");

        let json = serde_json::to_value(UiEvent::Mode {
            mode: "course".into(),
        })
        .unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "kind": "mode", "mode": "course" })
        );
    }

    #[test]
    fn channel_sink_forwards_events() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let sink = Sink::Channel(tx);
        sink.send(UiEvent::Status {
            text: "prêt".into(),
        });
        assert_eq!(
            rx.try_recv().unwrap(),
            UiEvent::Status {
                text: "prêt".into()
            }
        );
    }
}

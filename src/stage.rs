//! Ce que la salle voit en mode partagé : une explication à la fois, assez longtemps pour être lue.
//! La transcription et le détail des pannes n'en sortent jamais.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::detect::normalize;
use crate::listen::{ANSWERING, MUTED, NOT_ANSWERING};
use crate::meeting::{BRIEF, FAILED, Field, UNDERSTAND};
use crate::ui::UiEvent;

/// Durée minimale d'une explication à l'écran.
const HOLD: Duration = Duration::from_secs(8);
/// Au-delà, elle s'efface et rend tout l'écran.
const LIFE: Duration = Duration::from_secs(20);
/// Mots déjà lus gardés à l'écran d'un cours, et pour combien de temps.
const RECAP: usize = 3;
const RECAP_LIFE: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Starting,
    Listening,
    /// Le micro n'envoie que du silence.
    Muted,
    Interrupted,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct View {
    /// Vide : aucune explication.
    pub term: String,
    pub text: String,
    pub state: State,
    /// Le plus récent d'abord. Toujours vide sans groupe.
    pub recap: Vec<Recap>,
}

/// Un mot expliqué plus tôt, pour qui a manqué sa carte.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recap {
    pub term: String,
    pub brief: String,
}

/// Une explication qui ne sera pas montrée, ou qui vient d'être retirée.
#[derive(Debug, Clone, PartialEq)]
pub struct Gone {
    pub id: u32,
    /// Le sujet repéré et le terme écrit sur la carte, parfois différents.
    pub names: Vec<String>,
    /// Retirée par la personne. Sinon, abandonnée faute de place : elle pourra revenir.
    pub withdrawn: bool,
}

#[derive(Debug, Clone)]
struct Card {
    id: u32,
    term: String,
    text: String,
    /// Le sens en quelques mots ; à défaut, l'explication entière.
    brief: String,
    subject: Option<String>,
}

impl Card {
    fn names(&self) -> Vec<String> {
        let subject = self.subject.iter().filter(|s| **s != self.term);
        std::iter::once(&self.term)
            .chain(subject)
            .cloned()
            .collect()
    }

    fn gone(self, withdrawn: bool) -> Gone {
        Gone {
            id: self.id,
            names: self.names(),
            withdrawn,
        }
    }
}

#[derive(Default)]
pub struct Stage {
    current: Option<(Card, Instant)>,
    waiting: Option<Card>,
    /// Un cours : les cartes lues restent un moment, avec l'heure où elles ont quitté l'écran.
    lesson: bool,
    left: VecDeque<(Card, Instant)>,
    /// Déjà montrés, sans accents ni majuscules.
    seen: HashSet<String>,
    subjects: HashMap<u32, String>,
    started: bool,
    muted: bool,
    stopped: bool,
    /// La transcription, le repérage des mots ou l'IA qui explique ne répond plus.
    deaf: bool,
    blind: bool,
    speechless: bool,
}

impl Stage {
    /// `lesson` : garder les derniers mots à l'écran.
    pub fn new(lesson: bool) -> Self {
        Self {
            lesson,
            ..Self::default()
        }
    }

    pub fn receive(&mut self, event: &UiEvent, now: Instant) -> Option<Gone> {
        match event {
            UiEvent::Status { text } if text == MUTED => self.muted = true,
            UiEvent::Status { text } if text.starts_with("Arrêt") => self.stopped = true,
            UiEvent::Status { text }
                if text.starts_with("À l'écoute") || text.starts_with("Lecture") =>
            {
                self.started = true;
                self.muted = false;
            }
            UiEvent::Segment { .. } => self.deaf = false,
            UiEvent::SttError { .. } => self.deaf = true,
            UiEvent::Topic { id, subject } => {
                self.subjects.insert(*id, subject.clone());
            }
            UiEvent::Card { note, .. } if note.starts_with(NOT_ANSWERING) => self.blind = true,
            UiEvent::Status { text } if text == ANSWERING => self.blind = false,
            UiEvent::Card { id, note, .. } if note.starts_with(FAILED) => {
                self.speechless = true;
                // Jamais montré : le mot pourra être repéré de nouveau.
                return self.subjects.remove(id).map(|subject| Gone {
                    id: *id,
                    names: vec![subject],
                    withdrawn: false,
                });
            }
            UiEvent::Card { id, fields, .. } => {
                self.speechless = false;
                let card = self.card(*id, fields)?;
                return self.enter(card, now);
            }
            _ => {}
        }
        None
    }

    fn card(&mut self, id: u32, fields: &[Field]) -> Option<Card> {
        let subject = self.subjects.remove(&id);
        let line = fields.iter().find(|f| f.label == UNDERSTAND)?;
        let (term, text) = match (line.text.split_once('='), &subject) {
            (Some((term, text)), _) => (term, text),
            (None, Some(subject)) => (subject.as_str(), line.text.as_str()),
            (None, None) => return None,
        };
        let brief = fields.iter().find(|f| f.label == BRIEF);
        Some(Card {
            id,
            term: term.trim().to_string(),
            text: text.trim().to_string(),
            brief: brief.map_or(text, |f| &f.text).trim().to_string(),
            subject,
        })
    }

    fn enter(&mut self, card: Card, now: Instant) -> Option<Gone> {
        // Demandée par la personne : tout de suite, même si le mot est déjà passé.
        if card.id == 0 {
            self.show(card, now);
            return None;
        }
        if card
            .names()
            .iter()
            .any(|n| self.seen.contains(&normalize(n)))
        {
            return None;
        }
        let dropped = self.waiting.replace(card);
        self.tick(now);
        dropped.map(|card| card.gone(false))
    }

    /// Passe à l'explication en attente si celle à l'écran a été lue, sinon l'efface à son heure.
    pub fn tick(&mut self, now: Instant) {
        let over = |(_, since): &mut (Card, Instant)| now.duration_since(*since) >= LIFE;
        if let Some((card, _)) = self.current.take_if(over) {
            self.leave(card, now);
        }
        self.left
            .retain(|(_, since)| now.duration_since(*since) < RECAP_LIFE);
        let read = |(_, since): &(Card, Instant)| now.duration_since(*since) >= HOLD;
        if self.current.as_ref().is_none_or(read)
            && let Some(card) = self.waiting.take()
        {
            self.show(card, now);
        }
    }

    /// La carte a été lue : en cours, elle rejoint les derniers mots.
    fn leave(&mut self, card: Card, now: Instant) {
        if self.lesson {
            self.left.push_front((card, now));
            self.left.truncate(RECAP);
        }
    }

    fn show(&mut self, card: Card, now: Instant) {
        if let Some((old, _)) = self.current.take() {
            self.leave(old, now);
        }
        // Redemandé, un mot n'est pas affiché deux fois.
        let names = card.names();
        self.left.retain(|(old, _)| {
            !old.names()
                .iter()
                .any(|n| names.iter().any(|m| normalize(m) == normalize(n)))
        });
        self.seen.extend(card.names().iter().map(|n| normalize(n)));
        // Le même mot attendait aussi : il reviendrait après avoir été lu, ou retiré.
        let seen = &self.seen;
        self.waiting
            .take_if(|w| w.names().iter().any(|n| seen.contains(&normalize(n))));
        self.current = Some((card, now));
    }

    /// Retire ce mot de l'écran. Sans précision : la carte, ou à défaut le mot le plus récent.
    pub fn withdraw(&mut self, term: Option<&str>, now: Instant) -> Option<Gone> {
        let wanted = |card: &Card| term.is_none_or(|t| t == card.term);
        let card = match self.current.take_if(|(card, _)| wanted(card)) {
            Some((card, _)) => card,
            None => {
                let place = self.left.iter().position(|(card, _)| wanted(card))?;
                self.left.remove(place)?.0
            }
        };
        self.tick(now);
        Some(card.gone(true))
    }

    pub fn view(&self) -> View {
        let (term, text) = match &self.current {
            Some((card, _)) => (card.term.clone(), card.text.clone()),
            None => Default::default(),
        };
        let state = if self.stopped || self.deaf || self.blind || self.speechless {
            State::Interrupted
        } else if self.muted {
            State::Muted
        } else if self.started {
            State::Listening
        } else {
            State::Starting
        };
        let recap = self.left.iter().map(|(card, _)| Recap {
            term: card.term.clone(),
            brief: card.brief.clone(),
        });
        View {
            term,
            text,
            state,
            recap: recap.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: u32, line: &str) -> UiEvent {
        UiEvent::Card {
            id,
            fields: crate::meeting::parse_card(&format!("À comprendre : {line}")),
            note: String::new(),
            first_ms: 0,
            total_ms: 0,
        }
    }

    fn status(text: &str) -> UiEvent {
        UiEvent::Status { text: text.into() }
    }

    /// Une scène et un instant, avancé à la main.
    struct Scene(Stage, Instant);

    impl Scene {
        fn new() -> Self {
            Self(Stage::default(), Instant::now())
        }
        fn wait(&mut self, seconds: u64) {
            self.1 += Duration::from_secs(seconds);
            self.0.tick(self.1);
        }
        fn send(&mut self, event: UiEvent) -> Option<Gone> {
            self.0.receive(&event, self.1)
        }
        fn term(&self) -> String {
            self.0.view().term
        }
    }

    #[test]
    fn an_explanation_stays_long_enough_to_be_read() {
        let mut s = Scene::new();
        s.send(card(1, "Cache = copie sous la main"));
        assert_eq!(s.0.view().text, "copie sous la main");
        s.wait(3);
        assert_eq!(s.send(card(2, "SLA = engagement")), None);
        s.wait(4);
        assert_eq!(s.term(), "Cache");
        s.wait(1);
        assert_eq!(s.term(), "SLA");
        s.wait(19);
        assert_eq!(s.term(), "SLA");
        s.wait(1);
        assert_eq!(s.term(), "", "lue, elle rend l'écran");
        s.send(card(3, "SLA = engagement"));
        assert_eq!(s.term(), "", "et ne revient pas d'elle-même");
    }

    /// Un cours, et les mots gardés à l'écran.
    fn lesson() -> Scene {
        Scene(Stage::new(true), Instant::now())
    }

    fn recap(s: &Scene) -> Vec<String> {
        s.0.view().recap.into_iter().map(|r| r.term).collect()
    }

    #[test]
    fn a_word_joins_the_recap_when_its_card_leaves() {
        let mut s = lesson();
        s.send(card(
            1,
            "Assiette = le montant de départ\nEn bref : base du calcul",
        ));
        assert!(recap(&s).is_empty(), "sa carte est encore là");
        s.wait(8);
        s.send(card(2, "Prorata = une part"));
        let shown = &s.0.view().recap;
        assert_eq!(
            (&*shown[0].term, &*shown[0].brief),
            ("Assiette", "base du calcul")
        );
        s.wait(20);
        assert_eq!(s.term(), "");
        assert_eq!(recap(&s), ["Prorata", "Assiette"]);
        // L'IA a oublié la version courte.
        assert_eq!(s.0.view().recap[0].brief, "une part");
    }

    #[test]
    fn the_recap_keeps_three_words_for_ten_minutes() {
        let mut s = lesson();
        for (id, line) in [(1, "A = a"), (2, "B = b"), (3, "C = c"), (4, "D = d")] {
            s.send(card(id, line));
            s.wait(20);
        }
        assert_eq!(recap(&s), ["D", "C", "B"]);
        s.wait(565);
        assert_eq!(recap(&s), ["D", "C"]);
        s.wait(40);
        assert!(recap(&s).is_empty());
    }

    #[test]
    fn a_withdrawn_word_never_joins_the_recap() {
        let mut s = lesson();
        s.send(card(1, "A = faux"));
        s.0.withdraw(None, s.1).unwrap();
        s.wait(30);
        assert!(recap(&s).is_empty());
        for (id, line) in [(2, "B = b"), (3, "C = faux"), (4, "D = d")] {
            s.send(card(id, line));
            s.wait(20);
        }
        let gone = s.0.withdraw(Some("C"), s.1).unwrap();
        assert!(gone.withdrawn && gone.id == 3 && gone.names == ["C"]);
        assert_eq!(recap(&s), ["D", "B"]);
        assert_eq!(s.0.withdraw(None, s.1).unwrap().names, ["D"]);
        assert_eq!(s.0.withdraw(Some("Z"), s.1), None);
        assert_eq!(recap(&s), ["B"]);
    }

    #[test]
    fn a_word_asked_again_leaves_the_recap_while_shown() {
        let mut s = lesson();
        s.send(card(1, "Assiette = a"));
        s.wait(20);
        s.send(card(0, "assiette = a"));
        assert_eq!((s.term().as_str(), recap(&s).len()), ("assiette", 0));
        // Demandée deux fois de suite : une seule place ensuite.
        s.send(card(0, "Assiette = a"));
        assert!(recap(&s).is_empty());
        s.wait(20);
        assert_eq!(recap(&s), ["Assiette"]);
    }

    #[test]
    fn without_a_group_there_is_no_recap() {
        let mut s = Scene::new();
        s.send(card(1, "Cache = a\nEn bref : b"));
        s.wait(20);
        assert!(s.term().is_empty() && recap(&s).is_empty());
    }

    #[test]
    fn a_burst_skips_words_that_may_come_back() {
        let mut s = Scene::new();
        s.send(card(1, "Cache = a"));
        s.send(UiEvent::Topic {
            id: 2,
            subject: "engagement SLA".into(),
        });
        s.send(card(2, "SLA = b"));
        let gone = s.send(card(3, "RGPD = c")).unwrap();
        assert_eq!(gone.names, ["SLA", "engagement SLA"]);
        assert!(!gone.withdrawn);
        s.wait(8);
        assert_eq!(s.term(), "RGPD");
        s.wait(8);
        s.send(card(4, "SLA = b"));
        assert_eq!(s.term(), "SLA");
    }

    #[test]
    fn a_word_is_shown_once_unless_asked_for() {
        let mut s = Scene::new();
        s.send(card(1, "Rétroaction = a"));
        s.wait(9);
        s.send(card(2, "SLA = b"));
        s.wait(9);
        s.send(card(3, "RETROACTION = a"));
        assert_eq!(s.term(), "SLA");
        s.send(card(0, "Rétroaction = a"));
        assert_eq!(s.term(), "Rétroaction");
    }

    #[test]
    fn a_requested_card_does_not_wait() {
        let mut s = Scene::new();
        s.send(card(1, "Cache = a"));
        s.send(card(2, "SLA = b"));
        s.send(card(0, "DPO = c"));
        assert_eq!(s.term(), "DPO");
        // Rien à expliquer : rien ne change.
        s.send(card(0, ""));
        assert_eq!(s.term(), "DPO");
        s.wait(8);
        assert_eq!(s.term(), "SLA");
    }

    #[test]
    fn a_withdrawn_explanation_never_comes_back_by_itself() {
        let mut s = Scene::new();
        s.send(card(1, "Cache = faux"));
        s.send(card(2, "SLA = b"));
        let gone = s.0.withdraw(None, s.1).unwrap();
        assert!(gone.withdrawn && gone.id == 1 && gone.names == ["Cache"]);
        assert_eq!(s.term(), "SLA", "la suivante apparaît tout de suite");
        s.wait(9);
        s.send(card(3, "cache = faux"));
        assert_eq!(s.term(), "SLA");
        s.0.withdraw(None, s.1);
        assert_eq!(s.term(), "");
        assert_eq!(s.0.withdraw(None, s.1), None);
    }

    #[test]
    fn a_waiting_word_already_asked_for_is_not_shown_again() {
        let mut s = Scene::new();
        s.send(card(1, "Cache = a"));
        s.send(card(2, "SLA = faux"));
        s.send(card(0, "sla = faux"));
        assert_eq!(s.term(), "sla");
        s.0.withdraw(None, s.1);
        assert_eq!(s.term(), "", "retirée, elle ne revient pas");
    }

    fn failed(id: u32, note: &str) -> UiEvent {
        UiEvent::Card {
            id,
            fields: Vec::new(),
            note: format!("{note} : secret"),
            first_ms: 0,
            total_ms: 0,
        }
    }

    #[test]
    fn a_card_that_fails_is_seen_and_its_word_may_come_back() {
        let mut s = Scene::new();
        s.send(status("À l'écoute : Micro"));
        s.send(UiEvent::Topic {
            id: 1,
            subject: "cache".into(),
        });
        let gone = s.send(failed(1, FAILED)).unwrap();
        assert!(gone.names == ["cache"] && !gone.withdrawn);
        assert_eq!(s.0.view().state, State::Interrupted);
        // Un autre mot repéré ne prouve pas que les explications s'écrivent.
        s.send(UiEvent::Topic {
            id: 2,
            subject: "cache".into(),
        });
        assert_eq!(s.0.view().state, State::Interrupted);
        s.send(card(2, "Cache = a"));
        assert_eq!(s.0.view().state, State::Listening);
        assert_eq!(s.term(), "Cache");
        assert_eq!(s.send(failed(0, FAILED)), None);
        assert_eq!(s.0.view().state, State::Interrupted);
        s.send(card(0, ""));
        assert_eq!(
            s.0.view().state,
            State::Listening,
            "rien à dire n'est pas une panne"
        );
    }

    #[test]
    fn spotting_that_works_again_is_seen_without_waiting_for_a_card() {
        let mut s = Scene::new();
        s.send(status("À l'écoute : Micro"));
        s.send(failed(0, NOT_ANSWERING));
        assert_eq!(s.0.view().state, State::Interrupted);
        s.send(status(ANSWERING));
        assert_eq!(s.0.view().state, State::Listening);
    }

    #[test]
    fn failures_are_shown_without_detail() {
        let mut s = Scene::new();
        assert_eq!(s.0.view().state, State::Starting);
        s.send(status("À l'écoute : Micro"));
        assert_eq!(s.0.view().state, State::Listening);
        s.send(status(MUTED));
        assert_eq!(s.0.view().state, State::Muted);
        s.send(status("À l'écoute : Micro"));

        s.send(UiEvent::SttError {
            index: 1,
            error: "secret".into(),
        });
        assert_eq!(s.0.view().state, State::Interrupted);
        s.send(UiEvent::Segment {
            index: 2,
            text: "paroles".into(),
            audio_ms: 0,
            vad_ms: 0,
            stt_ms: 0,
            total_ms: 0,
            note: String::new(),
        });
        assert_eq!(s.0.view().state, State::Listening);

        s.send(UiEvent::Card {
            id: 0,
            fields: Vec::new(),
            note: format!("{NOT_ANSWERING} : secret"),
            first_ms: 0,
            total_ms: 0,
        });
        assert_eq!(s.0.view().state, State::Interrupted);
        s.send(status(ANSWERING));
        s.send(card(1, "Cache = a"));
        assert_eq!(s.0.view().state, State::Listening);

        s.send(status("Arrêt : secret"));
        let shown = serde_json::to_string(&s.0.view()).unwrap();
        assert!(shown.contains("interrupted"));
        assert!(!shown.contains("secret") && !shown.contains("paroles"));
    }
}

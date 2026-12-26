//! Transcript glissant : les segments récents de l'interlocuteur, tenus par l'app.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub struct Transcript {
    window: Duration,
    entries: VecDeque<(Instant, String)>,
}

impl Transcript {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            entries: VecDeque::new(),
        }
    }

    /// Ajoute un segment daté et retire ceux sortis de la fenêtre.
    pub fn push(&mut self, at: Instant, text: &str) {
        let text = text.trim();
        if !text.is_empty() {
            self.entries.push_back((at, text.to_string()));
        }
        self.prune(at);
    }

    /// Segments encore dans la fenêtre à l'instant donné, du plus ancien au plus récent.
    pub fn recent(&mut self, now: Instant) -> Vec<String> {
        self.prune(now);
        self.entries.iter().map(|(_, text)| text.clone()).collect()
    }

    fn prune(&mut self, now: Instant) {
        while let Some((at, _)) = self.entries.front() {
            if now.duration_since(*at) > self.window {
                self.entries.pop_front();
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn keeps_order() {
        let t0 = Instant::now();
        let mut t = Transcript::new(secs(180));
        t.push(t0, "un");
        t.push(t0 + secs(10), "deux");
        assert_eq!(t.recent(t0 + secs(20)), vec!["un", "deux"]);
    }

    #[test]
    fn drops_entries_older_than_window() {
        let t0 = Instant::now();
        let mut t = Transcript::new(secs(180));
        t.push(t0, "vieux");
        t.push(t0 + secs(100), "milieu");
        t.push(t0 + secs(181), "récent");
        assert_eq!(t.recent(t0 + secs(181)), vec!["milieu", "récent"]);
    }

    #[test]
    fn entry_exactly_at_window_edge_is_kept() {
        let t0 = Instant::now();
        let mut t = Transcript::new(secs(180));
        t.push(t0, "limite");
        assert_eq!(t.recent(t0 + secs(180)), vec!["limite"]);
        assert!(t.recent(t0 + secs(181)).is_empty());
    }

    #[test]
    fn ignores_blank_segments() {
        let t0 = Instant::now();
        let mut t = Transcript::new(secs(180));
        t.push(t0, "   ");
        t.push(t0, "  ok ");
        assert_eq!(t.recent(t0), vec!["ok"]);
    }
}

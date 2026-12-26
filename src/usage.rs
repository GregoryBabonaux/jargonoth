//! Compteurs de consommation de la session : transcription, appels LLM, appels évités.

use std::sync::Mutex;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Usage {
    pub stt_calls: u64,
    pub stt_audio_s: f64,
    pub stt_cost: f64,
    pub openrouter_calls: u64,
    /// Appels dont OpenRouter a renvoyé le décompte (les appels annulés en cours n'en ont pas).
    pub openrouter_reported: u64,
    pub openrouter_cost: f64,
    pub openrouter_input_tokens: u64,
    pub openrouter_output_tokens: u64,
    pub claude_calls: u64,
    pub claude_input_tokens: u64,
    pub codex_calls: u64,
    /// Segments que le pré-filtre a gardés hors du LLM.
    pub prefiltered: u64,
}

static USAGE: Mutex<Usage> = Mutex::new(Usage {
    stt_calls: 0,
    stt_audio_s: 0.0,
    stt_cost: 0.0,
    openrouter_calls: 0,
    openrouter_reported: 0,
    openrouter_cost: 0.0,
    openrouter_input_tokens: 0,
    openrouter_output_tokens: 0,
    claude_calls: 0,
    claude_input_tokens: 0,
    codex_calls: 0,
    prefiltered: 0,
});

fn with(update: impl FnOnce(&mut Usage)) {
    update(&mut USAGE.lock().unwrap_or_else(|e| e.into_inner()));
}

pub fn stt(audio_s: Option<f64>, cost: Option<f64>) {
    with(|u| {
        u.stt_calls += 1;
        u.stt_audio_s += audio_s.unwrap_or(0.0);
        u.stt_cost += cost.unwrap_or(0.0);
    });
}

pub fn openrouter_call() {
    with(|u| u.openrouter_calls += 1);
}

pub fn openrouter_reported(cost: f64, input_tokens: u64, output_tokens: u64) {
    with(|u| {
        u.openrouter_reported += 1;
        u.openrouter_cost += cost;
        u.openrouter_input_tokens += input_tokens;
        u.openrouter_output_tokens += output_tokens;
    });
}

pub fn claude_call() {
    with(|u| u.claude_calls += 1);
}

pub fn claude_input(tokens: u64) {
    with(|u| u.claude_input_tokens += tokens);
}

pub fn codex_call() {
    with(|u| u.codex_calls += 1);
}

pub fn prefiltered() {
    with(|u| u.prefiltered += 1);
}

pub fn snapshot() -> Usage {
    USAGE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

impl Usage {
    /// Résumé d'une ligne par poste, pour les logs de fin de session.
    pub fn summary(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "transcription : {} appels, {:.0} s d'audio, {:.4} $",
            self.stt_calls, self.stt_audio_s, self.stt_cost
        )];
        lines.push(format!(
            "openrouter : {} appels, dont {} avec décompte : {:.4} $, {} tokens en entrée, {} en sortie",
            self.openrouter_calls,
            self.openrouter_reported,
            self.openrouter_cost,
            self.openrouter_input_tokens,
            self.openrouter_output_tokens
        ));
        lines.push(format!(
            "claude (subscription) : {} appels, {} tokens en entrée",
            self.claude_calls, self.claude_input_tokens
        ));
        if self.codex_calls > 0 {
            lines.push(format!("codex (abonnement) : {} appels", self.codex_calls));
        }
        lines.push(format!(
            "pré-filtre : {} segments non envoyés au LLM",
            self.prefiltered
        ));
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_lists_each_item() {
        let usage = Usage {
            stt_calls: 58,
            stt_audio_s: 243.4,
            stt_cost: 0.01419,
            openrouter_calls: 31,
            openrouter_reported: 27,
            openrouter_cost: 0.00412,
            openrouter_input_tokens: 41_000,
            openrouter_output_tokens: 620,
            claude_calls: 31,
            claude_input_tokens: 52_300,
            codex_calls: 0,
            prefiltered: 27,
        };
        assert_eq!(
            usage.summary(),
            vec![
                "transcription : 58 appels, 243 s d'audio, 0.0142 $",
                "openrouter : 31 appels, dont 27 avec décompte : 0.0041 $, 41000 tokens en entrée, 620 en sortie",
                "claude (subscription) : 31 appels, 52300 tokens en entrée",
                "pré-filtre : 27 segments non envoyés au LLM",
            ]
        );
    }
}

//! Addition de plusieurs sources à 16 kHz, chacune avec sa propre horloge.

use std::collections::VecDeque;

use super::vad::SAMPLE_RATE;

/// Réserve constituée avant de lire une source : ses blocs arrivent irrégulièrement.
const RESERVE: usize = SAMPLE_RATE as usize / 10;
/// Au-delà, la source prend du retard sur les autres : le plus ancien est jeté.
const MAX_WAITING: usize = 3 * RESERVE;

#[derive(Default)]
struct Queue {
    samples: VecDeque<f32>,
    ready: bool,
}

pub struct Mixer(Vec<Queue>);

impl Mixer {
    pub fn new(sources: usize) -> Self {
        Self((0..sources).map(|_| Queue::default()).collect())
    }

    pub fn push(&mut self, source: usize, samples: &[f32]) {
        self.0[source].samples.extend(samples);
    }

    /// Les `n` échantillons suivants. Une source qui n'a rien à donner compte comme du silence.
    pub fn pull(&mut self, n: usize) -> Vec<f32> {
        let mut out = vec![0.0; n];
        for Queue { samples, ready } in &mut self.0 {
            *ready |= samples.len() >= RESERVE;
            if !*ready {
                continue;
            }
            *ready = samples.len() >= n;
            let given = n.min(samples.len());
            for (sum, sample) in out.iter_mut().zip(samples.drain(..given)) {
                *sum += sample;
            }
            if samples.len() > MAX_WAITING {
                samples.drain(..samples.len() - RESERVE);
            }
        }
        for sum in &mut out {
            *sum = sum.clamp(-1.0, 1.0);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silent_source_does_not_block_the_other() {
        let mut mixer = Mixer::new(2);
        mixer.push(1, &[0.25; 3200]);
        assert_eq!(mixer.pull(1600), vec![0.25; 1600]);
    }

    #[test]
    fn both_sources_are_added_within_bounds() {
        let mut mixer = Mixer::new(2);
        mixer.push(0, &[0.75; 1600]);
        mixer.push(1, &[0.75; 1600]);
        assert_eq!(mixer.pull(1600), vec![1.0; 1600]);
    }

    #[test]
    fn a_fast_clock_never_builds_up_a_delay() {
        let mut mixer = Mixer::new(1);
        // Une heure, avec une source 1 % trop rapide.
        for _ in 0..36_000 {
            mixer.push(0, &[0.1; 1616]);
            mixer.pull(1600);
            assert!(mixer.0[0].samples.len() <= MAX_WAITING);
        }
    }

    #[test]
    fn a_drained_source_waits_for_its_reserve() {
        let mut mixer = Mixer::new(1);
        mixer.push(0, &[0.5; 800]);
        assert_eq!(mixer.pull(160), vec![0.0; 160]);
        mixer.push(0, &[0.5; 800]);
        assert_eq!(mixer.pull(160), vec![0.5; 160]);
        // Vidée en cours de route : ce qui reste sort, puis elle attend de nouveau.
        assert_eq!(mixer.pull(1600)[1439..1441], [0.5, 0.0]);
        mixer.push(0, &[0.5; 800]);
        assert_eq!(mixer.pull(160), vec![0.0; 160]);
    }
}

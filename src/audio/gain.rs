//! Volume automatique du micro : une voix lointaine reste sous le seuil du détecteur de parole.

use super::vad::SAMPLE_RATE;

/// Crête visée pour la voix.
const TARGET: f32 = 0.5;
const MAX_GAIN: f32 = 15.0;
/// Après une voix forte, le niveau retenu baisse de moitié toutes les trois secondes.
const HALF_LIFE: f32 = 3.0 * SAMPLE_RATE as f32;

pub struct Gain {
    /// Crête récente.
    level: f32,
    gain: f32,
}

impl Gain {
    pub fn new() -> Self {
        Self {
            level: TARGET / MAX_GAIN,
            gain: 1.0,
        }
    }

    /// Amplifie sans jamais baisser le son. Le gain glisse le long du bloc, sans marche audible.
    pub fn apply(&mut self, samples: &mut [f32]) {
        let count = samples.len() as f32;
        let peak = samples.iter().fold(0.0_f32, |max, s| max.max(s.abs()));
        self.level = peak.max(self.level * 0.5_f32.powf(count / HALF_LIFE));
        let from = self.gain;
        self.gain = (TARGET / self.level).clamp(1.0, MAX_GAIN);
        for (n, sample) in samples.iter_mut().enumerate() {
            let gain = from + (self.gain - from) * n as f32 / count;
            *sample = (*sample * gain).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |max, s| max.max(s.abs()))
    }

    /// Une seconde d'un son de cette force, par blocs de 20 ms ; rend la crête du dernier.
    fn second(gain: &mut Gain, force: f32) -> f32 {
        let mut last = 0.0;
        for _ in 0..50 {
            let mut block: Vec<f32> = (0..320)
                .map(|n| if n % 2 == 0 { force } else { -force })
                .collect();
            gain.apply(&mut block);
            last = peak(&block);
        }
        last
    }

    #[test]
    fn a_distant_voice_is_raised() {
        assert!((second(&mut Gain::new(), 0.05) - TARGET).abs() < 0.01);
    }

    #[test]
    fn a_close_voice_is_left_alone() {
        assert_eq!(second(&mut Gain::new(), 0.8), 0.8);
    }

    #[test]
    fn a_very_quiet_room_is_raised_only_so_far() {
        assert!((second(&mut Gain::new(), 0.001) - 0.015).abs() < 0.0001);
    }

    #[test]
    fn a_distant_voice_comes_back_after_a_close_one() {
        let mut gain = Gain::new();
        second(&mut gain, 0.8);
        assert!(second(&mut gain, 0.05) < 0.1);
        for _ in 0..12 {
            second(&mut gain, 0.05);
        }
        assert!(second(&mut gain, 0.05) > 0.45);
    }

    #[test]
    fn a_sudden_loud_sound_stays_within_bounds_and_empty_blocks_are_fine() {
        let mut gain = Gain::new();
        second(&mut gain, 0.01);
        gain.apply(&mut []);
        let mut block = vec![1.0; 320];
        gain.apply(&mut block);
        assert!(peak(&block) <= 1.0);
    }
}

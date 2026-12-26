//! Conversion d'un flux mono à fréquence quelconque vers 16 kHz.

use anyhow::{Context, Result};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler};

use super::vad::SAMPLE_RATE;

const CHUNK_FRAMES: usize = 1024;

pub struct MonoResampler {
    /// `None` quand l'entrée est déjà à 16 kHz.
    inner: Option<Fft<f32>>,
    pending: Vec<f32>,
}

impl MonoResampler {
    pub fn new(input_rate: u32) -> Result<Self> {
        let inner = if input_rate == SAMPLE_RATE {
            None
        } else {
            Some(
                Fft::<f32>::new(
                    input_rate as usize,
                    SAMPLE_RATE as usize,
                    CHUNK_FRAMES,
                    1,
                    FixedSync::Input,
                )
                .with_context(|| {
                    format!("création du resampler {input_rate} -> {SAMPLE_RATE} Hz")
                })?,
            )
        };
        Ok(Self {
            inner,
            pending: Vec::new(),
        })
    }

    /// Ajoute de l'audio mono et renvoie ce qui est disponible en 16 kHz.
    pub fn push(&mut self, mono: &[f32]) -> Result<Vec<f32>> {
        let Some(resampler) = self.inner.as_mut() else {
            return Ok(mono.to_vec());
        };
        self.pending.extend_from_slice(mono);
        let mut out = Vec::new();
        let mut offset = 0;
        loop {
            let needed = resampler.input_frames_next();
            if self.pending.len() - offset < needed {
                break;
            }
            let input = InterleavedSlice::new(&self.pending[offset..offset + needed], 1, needed)
                .context("tampon d'entrée du resampler")?;
            let chunk = resampler.process(&input, None).context("resampling")?;
            out.extend(chunk.take_data());
            offset += needed;
        }
        self.pending.drain(..offset);
        Ok(out)
    }
}

/// Moyenne des canaux d'un tampon entrelacé.
pub fn downmix_to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downmix_averages_channels() {
        assert_eq!(downmix_to_mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
        assert_eq!(downmix_to_mono(&[0.2, 0.4], 1), vec![0.2, 0.4]);
    }

    #[test]
    fn passthrough_at_16k() {
        let mut r = MonoResampler::new(16_000).unwrap();
        assert_eq!(r.push(&[0.1, 0.2, 0.3]).unwrap(), vec![0.1, 0.2, 0.3]);
    }

    #[test]
    fn output_length_matches_ratio_48k() {
        let mut r = MonoResampler::new(48_000).unwrap();
        let input = vec![0.0f32; 48_000 * 2];
        let mut total = 0;
        for chunk in input.chunks(480) {
            total += r.push(chunk).unwrap().len();
        }
        // 2 s d'entrée : 32 000 échantillons attendus, à un bloc près resté en tampon.
        assert!((31_000..=32_000).contains(&total), "total = {total}");
    }

    #[test]
    fn tone_keeps_its_level_44k() {
        let mut r = MonoResampler::new(44_100).unwrap();
        let input: Vec<f32> = (0..44_100)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 44_100.0).sin() * 0.5)
            .collect();
        let out = r.push(&input).unwrap();
        let tail = &out[out.len() / 2..];
        let peak = tail.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!((0.45..=0.55).contains(&peak), "peak = {peak}");
    }
}

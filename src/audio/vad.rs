//! Découpage du flux 16 kHz mono en segments de parole.
//!
//! La logique de découpage (`Segmenter`) est séparée du détecteur (`SpeechDetector`)
//! pour être testable sans modèle.

use std::collections::VecDeque;

use anyhow::{Context, Result};
use voice_activity_detector::VoiceActivityDetector;

use crate::config::VadConfig;

pub const SAMPLE_RATE: u32 = 16_000;
/// Taille de trame imposée par Silero v5 à 16 kHz (32 ms).
pub const FRAME_SAMPLES: usize = 512;

/// Renvoie la probabilité de parole d'une trame de `FRAME_SAMPLES` échantillons.
pub trait SpeechDetector {
    fn speech_probability(&mut self, frame: &[f32]) -> f32;
}

pub struct SileroDetector {
    vad: VoiceActivityDetector,
}

impl SileroDetector {
    pub fn new() -> Result<Self> {
        let vad = VoiceActivityDetector::builder()
            .sample_rate(SAMPLE_RATE as i64)
            .chunk_size(FRAME_SAMPLES)
            .build()
            .context("initialisation du VAD Silero")?;
        Ok(Self { vad })
    }
}

impl SpeechDetector for SileroDetector {
    fn speech_probability(&mut self, frame: &[f32]) -> f32 {
        self.vad.predict(frame.iter().copied())
    }
}

/// Pourquoi un segment a été fermé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    /// Silence de fin de segment atteint.
    Silence,
    /// Durée maximale atteinte, la parole continuait.
    MaxDuration,
    /// Fin du flux audio.
    EndOfStream,
    /// Coupé à la demande, pour qu'une carte porte aussi sur la phrase en cours.
    Requested,
}

#[derive(Debug, Clone)]
pub struct Segment {
    /// Audio 16 kHz mono, pré-roll compris, silence de fin retiré.
    pub samples: Vec<f32>,
    /// Silence écoulé entre la dernière trame de parole et la fermeture.
    pub trailing_silence_ms: u32,
    pub reason: CloseReason,
}

impl Segment {
    pub fn audio_ms(&self) -> u32 {
        samples_to_ms(self.samples.len())
    }
}

fn samples_to_ms(samples: usize) -> u32 {
    (samples as u64 * 1000 / SAMPLE_RATE as u64) as u32
}

fn ms_to_frames(ms: u32) -> usize {
    let samples = ms as usize * SAMPLE_RATE as usize / 1000;
    samples.div_ceil(FRAME_SAMPLES)
}

struct Active {
    samples: Vec<f32>,
    speech_frames: usize,
    silence_frames: usize,
    /// Nombre de trames depuis le début du segment, pré-roll exclu.
    total_frames: usize,
}

pub struct Segmenter<D> {
    detector: D,
    threshold: f32,
    end_silence_frames: usize,
    min_speech_frames: usize,
    max_frames: usize,
    soft_max_frames: usize,
    soft_silence_frames: usize,
    pre_roll_frames: usize,
    pre_roll: VecDeque<Vec<f32>>,
    pending: Vec<f32>,
    active: Option<Active>,
}

impl<D: SpeechDetector> Segmenter<D> {
    pub fn new(detector: D, cfg: &VadConfig) -> Self {
        Self {
            detector,
            threshold: cfg.threshold,
            end_silence_frames: ms_to_frames(cfg.end_silence_ms).max(1),
            min_speech_frames: ms_to_frames(cfg.min_speech_ms).max(1),
            max_frames: ms_to_frames(cfg.max_segment_ms).max(1),
            soft_max_frames: ms_to_frames(cfg.soft_max_ms),
            soft_silence_frames: ms_to_frames(cfg.soft_silence_ms).max(1),
            pre_roll_frames: ms_to_frames(cfg.pre_roll_ms),
            pre_roll: VecDeque::new(),
            pending: Vec::with_capacity(FRAME_SAMPLES * 2),
            active: None,
        }
    }

    /// Ajoute de l'audio 16 kHz mono et renvoie les segments fermés par cet ajout.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Segment> {
        let mut out = Vec::new();
        self.pending.extend_from_slice(samples);
        let mut offset = 0;
        while self.pending.len() - offset >= FRAME_SAMPLES {
            let frame = self.pending[offset..offset + FRAME_SAMPLES].to_vec();
            offset += FRAME_SAMPLES;
            if let Some(segment) = self.push_frame(frame) {
                out.push(segment);
            }
        }
        self.pending.drain(..offset);
        out
    }

    /// Ferme tout de suite le segment en cours, sans attendre un silence. Un début de phrase trop
    /// court pour être transcrit est laissé en place : la suite le complétera.
    pub fn cut(&mut self) -> Option<Segment> {
        let active = self
            .active
            .take_if(|a| a.speech_frames >= self.min_speech_frames)?;
        self.close(active, CloseReason::Requested)
    }

    /// Ferme le segment en cours à la fin du flux.
    pub fn flush(&mut self) -> Option<Segment> {
        self.pending.clear();
        let active = self.active.take()?;
        self.close(active, CloseReason::EndOfStream)
    }

    fn push_frame(&mut self, frame: Vec<f32>) -> Option<Segment> {
        let is_speech = self.detector.speech_probability(&frame) >= self.threshold;

        let Some(active) = self.active.as_mut() else {
            if is_speech {
                let mut samples: Vec<f32> = self.pre_roll.drain(..).flatten().collect();
                samples.extend_from_slice(&frame);
                self.active = Some(Active {
                    samples,
                    speech_frames: 1,
                    silence_frames: 0,
                    total_frames: 1,
                });
            } else if self.pre_roll_frames > 0 {
                if self.pre_roll.len() == self.pre_roll_frames {
                    self.pre_roll.pop_front();
                }
                self.pre_roll.push_back(frame);
            }
            return None;
        };

        active.samples.extend_from_slice(&frame);
        active.total_frames += 1;
        if is_speech {
            active.speech_frames += 1;
            active.silence_frames = 0;
        } else {
            active.silence_frames += 1;
        }

        // Segment déjà long : une courte pause entre deux phrases suffit à le fermer.
        let needed_silence = if active.total_frames >= self.soft_max_frames {
            self.soft_silence_frames.min(self.end_silence_frames)
        } else {
            self.end_silence_frames
        };
        let reason = if active.silence_frames >= needed_silence {
            CloseReason::Silence
        } else if active.total_frames >= self.max_frames {
            CloseReason::MaxDuration
        } else {
            return None;
        };
        let active = self.active.take()?;
        self.close(active, reason)
    }

    fn close(&mut self, mut active: Active, reason: CloseReason) -> Option<Segment> {
        if active.speech_frames < self.min_speech_frames {
            return None;
        }
        let trailing = active.silence_frames * FRAME_SAMPLES;
        active.samples.truncate(active.samples.len() - trailing);
        Some(Segment {
            samples: active.samples,
            trailing_silence_ms: samples_to_ms(trailing),
            reason,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Détecteur de test : une trame est de la parole si son premier échantillon vaut 1.0.
    struct Marker;

    impl SpeechDetector for Marker {
        fn speech_probability(&mut self, frame: &[f32]) -> f32 {
            frame[0]
        }
    }

    fn cfg() -> VadConfig {
        VadConfig {
            threshold: 0.5,
            end_silence_ms: 600,
            min_speech_ms: 500,
            max_segment_ms: 20_000,
            // Coupure souple désactivée par défaut dans ces tests.
            soft_max_ms: 20_000,
            soft_silence_ms: 250,
            pre_roll_ms: 0,
        }
    }

    fn frames(speech: bool, n: usize) -> Vec<f32> {
        vec![if speech { 1.0 } else { 0.0 }; n * FRAME_SAMPLES]
    }

    fn feed(seg: &mut Segmenter<Marker>, parts: &[(bool, usize)]) -> Vec<Segment> {
        let mut out = Vec::new();
        for &(speech, n) in parts {
            out.extend(seg.push(&frames(speech, n)));
        }
        out
    }

    // 600 ms = 9600 échantillons = 18,75 trames -> 19 trames. 500 ms -> 16 trames.

    #[test]
    fn speech_then_silence_gives_one_segment() {
        let mut seg = Segmenter::new(Marker, &cfg());
        let out = feed(&mut seg, &[(false, 10), (true, 50), (false, 19)]);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].reason, CloseReason::Silence);
        assert_eq!(out[0].samples.len(), 50 * FRAME_SAMPLES);
        assert_eq!(out[0].trailing_silence_ms, 608);
    }

    #[test]
    fn segment_stays_open_before_end_silence() {
        let mut seg = Segmenter::new(Marker, &cfg());
        let out = feed(&mut seg, &[(true, 50), (false, 18)]);
        assert!(out.is_empty());
    }

    #[test]
    fn short_pause_does_not_split() {
        let mut seg = Segmenter::new(Marker, &cfg());
        let out = feed(
            &mut seg,
            &[(true, 30), (false, 10), (true, 30), (false, 19)],
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].samples.len(), 70 * FRAME_SAMPLES);
    }

    #[test]
    fn too_short_speech_is_dropped() {
        let mut seg = Segmenter::new(Marker, &cfg());
        let out = feed(
            &mut seg,
            &[(true, 15), (false, 19), (true, 16), (false, 19)],
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].samples.len(), 16 * FRAME_SAMPLES);
    }

    #[test]
    fn long_speech_is_cut_at_max_duration() {
        let mut c = cfg();
        c.max_segment_ms = 3200; // 100 trames
        let mut seg = Segmenter::new(Marker, &c);
        let out = feed(&mut seg, &[(true, 250)]);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|s| s.reason == CloseReason::MaxDuration));
        assert!(out.iter().all(|s| s.samples.len() == 100 * FRAME_SAMPLES));
        let last = seg.flush().expect("reste de 50 trames");
        assert_eq!(last.reason, CloseReason::EndOfStream);
        assert_eq!(last.samples.len(), 50 * FRAME_SAMPLES);
    }

    // soft_max 3200 ms = 100 trames ; soft_silence 250 ms = 4000 échantillons -> 8 trames.

    #[test]
    fn long_segment_closes_on_a_short_pause() {
        let mut c = cfg();
        c.soft_max_ms = 3200;
        let mut seg = Segmenter::new(Marker, &c);
        // 120 trames de parole, pause de 8 trames, puis la parole reprend.
        let out = feed(&mut seg, &[(true, 120), (false, 8), (true, 30)]);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].reason, CloseReason::Silence);
        assert_eq!(out[0].samples.len(), 120 * FRAME_SAMPLES);
        assert_eq!(out[0].trailing_silence_ms, 256);
        // La suite forme un nouveau segment.
        let rest = feed(&mut seg, &[(false, 19)]);
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].samples.len(), 30 * FRAME_SAMPLES);
    }

    #[test]
    fn short_pause_does_not_close_a_short_segment() {
        let mut c = cfg();
        c.soft_max_ms = 3200;
        let mut seg = Segmenter::new(Marker, &c);
        let out = feed(&mut seg, &[(true, 50), (false, 8), (true, 20)]);
        assert!(out.is_empty());
    }

    #[test]
    fn pause_straddling_the_soft_limit_closes_once_past_it() {
        let mut c = cfg();
        c.soft_max_ms = 3200;
        let mut seg = Segmenter::new(Marker, &c);
        // La pause commence avant la limite souple (trame 96) et la dépasse.
        let out = feed(&mut seg, &[(true, 95), (false, 8)]);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].samples.len(), 95 * FRAME_SAMPLES);
    }

    #[test]
    fn pre_roll_is_prepended() {
        let mut c = cfg();
        c.pre_roll_ms = 200; // 6,25 trames -> 7 trames
        let mut seg = Segmenter::new(Marker, &c);
        let out = feed(&mut seg, &[(false, 30), (true, 20), (false, 19)]);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].samples.len(), 27 * FRAME_SAMPLES);
    }

    #[test]
    fn pushes_smaller_than_a_frame_are_buffered() {
        let mut seg = Segmenter::new(Marker, &cfg());
        let all: Vec<f32> = [frames(true, 20), frames(false, 19)].concat();
        let mut out = Vec::new();
        for chunk in all.chunks(160) {
            out.extend(seg.push(chunk));
        }
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].samples.len(), 20 * FRAME_SAMPLES);
    }

    fn read_fixture() -> Vec<f32> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/question_fr.wav"
        );
        let mut reader = hound::WavReader::open(path).unwrap();
        assert_eq!(reader.spec().sample_rate, SAMPLE_RATE);
        reader
            .samples::<i16>()
            .map(|s| s.unwrap() as f32 / 32768.0)
            .collect()
    }

    /// Silero sur une vraie phrase (voix de synthèse, 4,8 s) entourée de silence.
    #[test]
    fn silero_finds_one_segment_in_spoken_question() {
        let speech = read_fixture();
        let silence = vec![0.0f32; SAMPLE_RATE as usize];
        let mut c = cfg();
        c.pre_roll_ms = 200;
        let mut seg = Segmenter::new(SileroDetector::new().unwrap(), &c);
        let mut out = seg.push(&silence);
        out.extend(seg.push(&speech));
        out.extend(seg.push(&silence));
        assert_eq!(
            out.len(),
            1,
            "segments : {:?}",
            out.iter().map(Segment::audio_ms).collect::<Vec<_>>()
        );
        assert_eq!(out[0].reason, CloseReason::Silence);
        let ms = out[0].audio_ms();
        assert!((3500..=5300).contains(&ms), "durée = {ms} ms");
    }

    #[test]
    fn silero_ignores_pure_silence() {
        let mut seg = Segmenter::new(SileroDetector::new().unwrap(), &cfg());
        let out = seg.push(&vec![0.0f32; SAMPLE_RATE as usize * 3]);
        assert!(out.is_empty());
        assert!(seg.flush().is_none());
    }

    #[test]
    fn cut_closes_the_current_speech_and_the_rest_follows() {
        let mut seg = Segmenter::new(Marker, &cfg());
        assert!(seg.cut().is_none());
        // Trop court pour être transcrit : rien n'est perdu, la suite complète le segment.
        feed(&mut seg, &[(true, 10)]);
        assert!(seg.cut().is_none());
        feed(&mut seg, &[(true, 20)]);
        let first = seg.cut().unwrap();
        assert_eq!(first.reason, CloseReason::Requested);
        assert_eq!(first.samples.len(), 30 * FRAME_SAMPLES);
        let rest = feed(&mut seg, &[(true, 30), (false, 19)]);
        assert_eq!(rest[0].samples.len(), 30 * FRAME_SAMPLES);
    }

    #[test]
    fn flush_without_speech_gives_nothing() {
        let mut seg = Segmenter::new(Marker, &cfg());
        feed(&mut seg, &[(false, 40)]);
        assert!(seg.flush().is_none());
    }
}

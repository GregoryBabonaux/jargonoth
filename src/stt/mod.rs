//! Client de transcription : OpenRouter (`POST /api/v1/audio/transcriptions`, multipart) ou, sur
//! la machine, `whisper-server`, qui accepte le même envoi.

pub mod local;

use std::io::Cursor;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::multipart::{Form, Part};
use serde::Deserialize;

use crate::audio::vad::SAMPLE_RATE;
use crate::config::{AUTO, SttBackend, SttConfig};

pub const API_KEY_VAR: &str = "OPENROUTER_API_KEY";

#[derive(Debug, Clone, Deserialize)]
pub struct Transcript {
    pub text: String,
    #[serde(default)]
    pub usage: Usage,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Usage {
    pub seconds: Option<f64>,
    pub cost: Option<f64>,
}

/// Au tout premier lancement, le pilote de la carte graphique prépare ses calculs : 52 s mesurées.
const FIRST_LOCAL_CALL: Duration = Duration::from_secs(180);

/// Attentes avant de renvoyer un segment refusé pour un motif passager.
const RETRY_DELAYS_MS: [u64; 4] = [300, 600, 1200, 2400];

/// OpenRouter refuse une requête quand celles en cours réservent déjà le crédit restant. Cela se
/// résout seul en une seconde ou deux, contrairement à un crédit épuisé.
fn is_transient(status: u16, body: &str) -> bool {
    status == 402 && body.contains("in_flight_budget_exhausted")
}

pub struct SttClient {
    http: reqwest::Client,
    cfg: SttConfig,
    api_key: String,
    /// Présent si la transcription se fait sur la machine.
    local: Option<local::Server>,
}

impl SttClient {
    /// Prépare la transcription choisie dans la configuration.
    pub async fn start(cfg: SttConfig) -> Result<Self> {
        if cfg.backend == SttBackend::OpenRouter {
            return Self::from_env(cfg);
        }
        let server = local::Server::start(&cfg.local).await?;
        // Sans proxy : l'audio ne doit pas sortir de la machine.
        let http = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .context("création du client HTTP")?;
        let client = Self {
            http,
            cfg,
            api_key: String::new(),
            local: Some(server),
        };
        let silence = encode_wav(&vec![0.0; SAMPLE_RATE as usize / 2])?;
        // Seul notre serveur connaît ce chemin : un autre programme sur ce port échouerait ici.
        let (status, _) = client.send(silence, FIRST_LOCAL_CALL).await?;
        if !status.is_success() {
            bail!("la transcription locale ne répond pas correctement (HTTP {status})");
        }
        Ok(client)
    }

    /// Lit la clé dans l'environnement. Elle n'est jamais loguée.
    fn from_env(cfg: SttConfig) -> Result<Self> {
        let api_key = crate::llm::openrouter::api_key()
            .with_context(|| format!("{API_KEY_VAR} absente : la renseigner dans .env"))?;
        let http = reqwest::Client::builder()
            .build()
            .context("création du client HTTP")?;
        Ok(Self {
            http,
            cfg,
            api_key,
            local: None,
        })
    }

    pub fn model(&self) -> &str {
        match self.local {
            Some(_) => &self.cfg.local.model,
            None => &self.cfg.model,
        }
    }

    /// Transcrit de l'audio 16 kHz mono.
    pub async fn transcribe(&self, samples: &[f32]) -> Result<Transcript> {
        let wav = encode_wav(samples)?;
        let limit = Duration::from_millis(self.cfg.timeout_ms);
        let mut delays = RETRY_DELAYS_MS.iter();
        loop {
            let (status, body) = self.send(wav.clone(), limit).await?;
            if status.is_success() {
                let mut transcript = parse_transcript(&body)?;
                if self.local.is_some() {
                    // Whisper va à la ligne entre deux phrases et ne compte pas la durée.
                    transcript.text = transcript.text.replace('\n', " ").replace("  ", " ");
                    transcript.usage.seconds = Some(samples.len() as f64 / f64::from(SAMPLE_RATE));
                }
                return Ok(transcript);
            }
            if is_transient(status.as_u16(), &body)
                && let Some(&ms) = delays.next()
            {
                tracing::debug!(
                    "STT : crédit réservé par les appels en cours, reprise dans {ms} ms"
                );
                tokio::time::sleep(Duration::from_millis(ms)).await;
                continue;
            }
            let excerpt: String = body.chars().take(300).collect();
            bail!("STT : HTTP {status} : {excerpt}");
        }
    }

    async fn send(&self, wav: Vec<u8>, limit: Duration) -> Result<(reqwest::StatusCode, String)> {
        let file = Part::bytes(wav)
            .file_name("segment.wav")
            .mime_str("audio/wav")
            .context("type MIME du segment")?;
        let mut form = Form::new()
            .part("file", file)
            .text("model", self.cfg.model.clone());
        // OpenRouter reconnaît la langue quand elle n'est pas donnée ; whisper-server veut « auto ».
        if self.cfg.language != AUTO || self.local.is_some() {
            form = form.text("language", self.cfg.language.clone());
        }
        if self.cfg.zero_retention && self.local.is_none() {
            // Sans fournisseur conforme, l'appel échoue au lieu de partir ailleurs.
            form = form.text("provider", r#"{"zdr":true,"data_collection":"deny"}"#);
        }

        let request = match &self.local {
            Some(server) => self.http.post(&server.endpoint),
            None => self
                .http
                .post(&self.cfg.endpoint)
                .bearer_auth(&self.api_key),
        };
        let response = request
            .multipart(form)
            .timeout(limit)
            .send()
            .await
            .context("envoi de la requête STT")?;
        let status = response.status();
        let body = response.text().await.context("lecture de la réponse STT")?;
        Ok((status, body))
    }
}

pub fn parse_transcript(body: &str) -> Result<Transcript> {
    let mut transcript: Transcript =
        serde_json::from_str(body).context("réponse STT : JSON inattendu")?;
    transcript.text = transcript.text.trim().to_string();
    Ok(transcript)
}

/// Encode en WAV 16 bits mono 16 kHz, en mémoire.
pub fn encode_wav(samples: &[f32]) -> Result<Vec<u8>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cursor = Cursor::new(Vec::with_capacity(44 + samples.len() * 2));
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).context("en-tête WAV")?;
        for &sample in samples {
            let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            writer.write_sample(value).context("écriture WAV")?;
        }
        writer.finalize().context("finalisation WAV")?;
    }
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_roundtrip() {
        let samples = vec![0.0, 0.5, -0.5, 1.0, -1.0, 2.0];
        let bytes = encode_wav(&samples).unwrap();
        assert_eq!(bytes.len(), 44 + samples.len() * 2);
        let mut reader = hound::WavReader::new(Cursor::new(bytes)).unwrap();
        let spec = reader.spec();
        assert_eq!(
            (spec.channels, spec.sample_rate, spec.bits_per_sample),
            (1, 16_000, 16)
        );
        let read: Vec<i16> = reader.samples::<i16>().map(|s| s.unwrap()).collect();
        assert_eq!(read, vec![0, 16383, -16383, 32767, -32767, 32767]);
    }

    #[test]
    fn parses_response_seen_in_phase0() {
        let body = r#"{"text":" Pouvez-vous me présenter votre dernier projet ?","usage":{"seconds":4.795,"cost":0.0000799168265}}"#;
        let t = parse_transcript(body).unwrap();
        assert_eq!(t.text, "Pouvez-vous me présenter votre dernier projet ?");
        assert_eq!(t.usage.seconds, Some(4.795));
        assert!(t.usage.cost.is_some());
    }

    #[test]
    fn parses_response_with_token_usage_only() {
        let body = r#"{"text":"Bonjour","usage":{"total_tokens":64,"input_tokens":47,"output_tokens":17,"cost":0.00014375}}"#;
        let t = parse_transcript(body).unwrap();
        assert_eq!(t.text, "Bonjour");
        assert_eq!(t.usage.seconds, None);
    }

    #[test]
    fn parses_response_without_usage() {
        assert_eq!(parse_transcript(r#"{"text":"ok"}"#).unwrap().text, "ok");
    }

    #[test]
    fn only_a_reserved_budget_is_worth_a_retry() {
        let body = r#"{"error":{"code":402,"metadata":{"reason":"in_flight_budget_exhausted"}}}"#;
        assert!(is_transient(402, body));
        assert!(!is_transient(500, body));
        assert!(!is_transient(
            402,
            r#"{"error":{"message":"Insufficient credits"}}"#
        ));
    }

    #[test]
    fn rejects_error_payload() {
        assert!(parse_transcript(r#"{"error":{"message":"nope"}}"#).is_err());
    }
}

//! Capture du son système (loopback WASAPI) ou du micro, via cpal.
//!
//! Sous Windows, ouvrir un flux d'entrée sur un périphérique de sortie active le mode loopback.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};

use super::resample::downmix_to_mono;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Ce que joue la sortie par défaut.
    Computer,
    /// Le micro choisi, sinon l'entrée par défaut.
    Microphone,
}

pub struct Capture {
    pub sample_rate: u32,
    pub channels: u16,
    pub device_name: String,
    /// Blocs mono à la fréquence du périphérique.
    pub audio: Receiver<Vec<f32>>,
    /// Le périphérique a disparu ou son accès a été retiré.
    lost: Arc<AtomicBool>,
    stop: Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl Capture {
    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Started {
    sample_rate: u32,
    channels: u16,
    device_name: String,
}

fn name(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|d| d.to_string())
}

pub fn microphones() -> Result<Vec<String>> {
    let devices = cpal::default_host()
        .input_devices()
        .context("lecture de la liste des micros")?;
    let mut names: Vec<String> = devices.filter_map(|d| name(&d)).collect();
    names.sort();
    names.dedup();
    Ok(names)
}

/// Démarre la capture. `microphone` : le nom de celui à prendre ; vide ou débranché, celui du
/// système.
pub fn start(source: Source, microphone: &str) -> Result<Capture> {
    let microphone = microphone.to_string();
    let lost = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&lost);
    let (audio_tx, audio_rx) = mpsc::channel::<Vec<f32>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<Started>>();

    // Le flux cpal n'est pas `Send` : il vit dans son propre thread jusqu'à l'arrêt.
    let thread = std::thread::Builder::new()
        .name("capture".to_string())
        .spawn(
            move || match open_stream(source, &microphone, audio_tx, flag) {
                Ok((stream, started)) => {
                    let _ = ready_tx.send(Ok(started));
                    let _ = stop_rx.recv();
                    drop(stream);
                }
                Err(err) => {
                    let _ = ready_tx.send(Err(err));
                }
            },
        )
        .context("lancement du thread de capture")?;

    let started = ready_rx
        .recv()
        .map_err(|_| anyhow!("le thread de capture s'est arrêté avant d'être prêt"))??;

    Ok(Capture {
        sample_rate: started.sample_rate,
        channels: started.channels,
        device_name: started.device_name,
        audio: audio_rx,
        lost,
        stop: stop_tx,
        thread: Some(thread),
    })
}

fn open_stream(
    source: Source,
    microphone: &str,
    tx: Sender<Vec<f32>>,
    lost: Arc<AtomicBool>,
) -> Result<(cpal::Stream, Started)> {
    let host = cpal::default_host();
    let device = match source {
        Source::Computer => host
            .default_output_device()
            .context("aucun périphérique de sortie par défaut")?,
        Source::Microphone => host
            .input_devices()
            .ok()
            .filter(|_| !microphone.is_empty())
            .and_then(|mut all| all.find(|d| name(d).as_deref() == Some(microphone)))
            .or_else(|| host.default_input_device())
            .context("aucun micro trouvé")?,
    };
    let device_name = name(&device).unwrap_or_else(|| "périphérique inconnu".to_string());
    let supported = match source {
        Source::Computer => device
            .default_output_config()
            .context("lecture du format du périphérique de sortie")?,
        Source::Microphone => device
            .default_input_config()
            .context("lecture du format du micro")?,
    };
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels;
    let sample_rate = config.sample_rate;

    let stream = match sample_format {
        SampleFormat::F32 => build::<f32>(&device, config, tx, lost),
        SampleFormat::I16 => build::<i16>(&device, config, tx, lost),
        SampleFormat::I32 => build::<i32>(&device, config, tx, lost),
        SampleFormat::U16 => build::<u16>(&device, config, tx, lost),
        other => bail!("format d'échantillon non géré : {other}"),
    }
    .context("ouverture du flux audio")?;
    stream.play().context("démarrage du flux audio")?;

    Ok((
        stream,
        Started {
            sample_rate,
            channels,
            device_name,
        },
    ))
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    tx: Sender<Vec<f32>>,
    lost: Arc<AtomicBool>,
) -> Result<cpal::Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let samples: Vec<f32> = data.iter().map(|&s| f32::from_sample_(s)).collect();
            // Si le récepteur a disparu, l'app s'arrête : rien à faire ici.
            let _ = tx.send(downmix_to_mono(&samples, channels));
        },
        move |err| match err.kind() {
            // Discontinuité normale en loopback quand une lecture démarre ou s'arrête.
            ErrorKind::Xrun => tracing::debug!("discontinuité du flux audio : {err}"),
            kind => {
                tracing::warn!("erreur du flux audio : {err}");
                let gone = matches!(
                    kind,
                    ErrorKind::DeviceNotAvailable
                        | ErrorKind::StreamInvalidated
                        | ErrorKind::PermissionDenied
                        | ErrorKind::HostUnavailable
                );
                lost.fetch_or(gone, Ordering::Relaxed);
            }
        },
        None,
    )?;
    Ok(stream)
}

//! Capture du son système (loopback WASAPI) via cpal.
//!
//! Sous Windows, ouvrir un flux d'entrée sur un périphérique de sortie active le mode loopback.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

use super::resample::downmix_to_mono;

pub struct Capture {
    pub sample_rate: u32,
    pub channels: u16,
    pub device_name: String,
    /// Blocs mono à la fréquence du périphérique.
    pub audio: Receiver<Vec<f32>>,
    stop: Sender<()>,
    thread: Option<JoinHandle<()>>,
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

/// Démarre la capture du périphérique de sortie par défaut.
pub fn start_loopback() -> Result<Capture> {
    let (audio_tx, audio_rx) = mpsc::channel::<Vec<f32>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<Started>>();

    // Le flux cpal n'est pas `Send` : il vit dans son propre thread jusqu'à l'arrêt.
    let thread = std::thread::Builder::new()
        .name("capture".to_string())
        .spawn(move || match open_stream(audio_tx) {
            Ok((stream, started)) => {
                let _ = ready_tx.send(Ok(started));
                let _ = stop_rx.recv();
                drop(stream);
            }
            Err(err) => {
                let _ = ready_tx.send(Err(err));
            }
        })
        .context("lancement du thread de capture")?;

    let started = ready_rx
        .recv()
        .map_err(|_| anyhow!("le thread de capture s'est arrêté avant d'être prêt"))??;

    Ok(Capture {
        sample_rate: started.sample_rate,
        channels: started.channels,
        device_name: started.device_name,
        audio: audio_rx,
        stop: stop_tx,
        thread: Some(thread),
    })
}

fn open_stream(tx: Sender<Vec<f32>>) -> Result<(cpal::Stream, Started)> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .context("aucun périphérique de sortie par défaut")?;
    let device_name = device
        .description()
        .map(|d| d.to_string())
        .unwrap_or_else(|_| "périphérique inconnu".to_string());
    let supported = device
        .default_output_config()
        .context("lecture du format du périphérique de sortie")?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels;
    let sample_rate = config.sample_rate;

    let stream = match sample_format {
        SampleFormat::F32 => build::<f32>(&device, config, tx),
        SampleFormat::I16 => build::<i16>(&device, config, tx),
        SampleFormat::I32 => build::<i32>(&device, config, tx),
        SampleFormat::U16 => build::<u16>(&device, config, tx),
        other => bail!("format d'échantillon non géré : {other}"),
    }
    .context("ouverture du flux loopback")?;
    stream.play().context("démarrage du flux loopback")?;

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
        |err| match err.kind() {
            // Discontinuité normale en loopback quand une lecture démarre ou s'arrête.
            cpal::ErrorKind::Xrun => tracing::debug!("discontinuité du flux audio : {err}"),
            _ => tracing::warn!("erreur du flux audio : {err}"),
        },
        None,
    )?;
    Ok(stream)
}

//! Capture d'écran jointe au prompt, pour que le modèle voie ce qui est affiché
//! (code partagé, document, slide) au moment où la question est posée.

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, RgbaImage};
use xcap::{Monitor, Window};

use crate::config::ScreenConfig;

/// Image prête à être envoyée à un backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    pub media_type: &'static str,
    pub base64: String,
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// Ce qui a été capturé, pour les logs.
    pub source: String,
}

/// Capture la fenêtre ou l'écran désigné par la config. Appel bloquant.
pub fn capture(cfg: &ScreenConfig) -> Result<Shot> {
    let (image, source) = if cfg.window_title.trim().is_empty() {
        capture_monitor(cfg.monitor)?
    } else {
        capture_window(&cfg.window_title)?
    };
    let image = crop(image, &cfg.region)?;
    encode(image, cfg.max_width, cfg.jpeg_quality, source)
}

/// Garde la zone `[gauche, haut, largeur, hauteur]` (fractions de 0 à 1). Vide : image entière.
pub fn crop(image: RgbaImage, region: &[f64]) -> Result<RgbaImage> {
    if region.is_empty() {
        return Ok(image);
    }
    let &[left, top, width, height] = region else {
        bail!(
            "region attend 4 valeurs [gauche, haut, largeur, hauteur], reçu {}",
            region.len()
        );
    };
    let valid = [left, top, width, height]
        .iter()
        .all(|v| (0.0..=1.0).contains(v))
        && width > 0.0
        && height > 0.0
        && left + width <= 1.0 + 1e-9
        && top + height <= 1.0 + 1e-9;
    if !valid {
        bail!("region invalide {region:?} : fractions entre 0 et 1, zone contenue dans l'image");
    }
    let (w, h) = (image.width() as f64, image.height() as f64);
    let x = (left * w).round() as u32;
    let y = (top * h).round() as u32;
    let cw = ((width * w).round() as u32).min(image.width() - x).max(1);
    let ch = ((height * h).round() as u32).min(image.height() - y).max(1);
    Ok(image::imageops::crop_imm(&image, x, y, cw, ch).to_image())
}

fn capture_monitor(index: i32) -> Result<(RgbaImage, String)> {
    let monitors = Monitor::all().context("liste des écrans")?;
    let monitor = if index < 0 {
        monitors
            .iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or(monitors.first())
    } else {
        monitors.get(index as usize)
    }
    .ok_or_else(|| anyhow!("écran {index} introuvable ({} écrans)", monitors.len()))?;
    let name = monitor.name().unwrap_or_else(|_| "écran".to_string());
    let image = monitor.capture_image().context("capture de l'écran")?;
    Ok((image, format!("écran {name}")))
}

fn capture_window(needle: &str) -> Result<(RgbaImage, String)> {
    let needle = needle.trim().to_lowercase();
    let windows = Window::all().context("liste des fenêtres")?;
    for window in windows {
        if window.is_minimized().unwrap_or(true) {
            continue;
        }
        let title = window.title().unwrap_or_default();
        if title.to_lowercase().contains(&needle) {
            let image = window.capture_image().context("capture de la fenêtre")?;
            return Ok((image, format!("fenêtre « {title} »")));
        }
    }
    bail!("aucune fenêtre visible dont le titre contient « {needle} »")
}

/// Réduit l'image à `max_width` au plus et l'encode en JPEG.
pub fn encode(image: RgbaImage, max_width: u32, quality: u8, source: String) -> Result<Shot> {
    if image.width() == 0 || image.height() == 0 {
        bail!("capture vide");
    }
    let image = if max_width > 0 && image.width() > max_width {
        let height =
            (image.height() as u64 * max_width as u64 / image.width() as u64).max(1) as u32;
        image::imageops::resize(&image, max_width, height, FilterType::Triangle)
    } else {
        image
    };
    let (width, height) = image.dimensions();
    let rgb = DynamicImage::ImageRgba8(image).to_rgb8();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, quality.clamp(1, 100))
        .encode_image(&rgb)
        .context("encodage JPEG de la capture")?;
    Ok(Shot {
        media_type: "image/jpeg",
        base64: base64::engine::general_purpose::STANDARD.encode(&jpeg),
        jpeg,
        width,
        height,
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_pixel(width, height, image::Rgba([30, 30, 30, 255]))
    }

    #[test]
    fn wide_image_is_scaled_down_keeping_ratio() {
        let shot = encode(solid(1920, 1080), 1280, 80, "test".into()).unwrap();
        assert_eq!((shot.width, shot.height), (1280, 720));
    }

    #[test]
    fn small_image_is_not_upscaled() {
        let shot = encode(solid(800, 600), 1280, 80, "test".into()).unwrap();
        assert_eq!((shot.width, shot.height), (800, 600));
    }

    #[test]
    fn zero_max_width_keeps_the_original_size() {
        let shot = encode(solid(1920, 1080), 0, 80, "test".into()).unwrap();
        assert_eq!((shot.width, shot.height), (1920, 1080));
    }

    #[test]
    fn output_is_a_jpeg_and_base64_matches() {
        let shot = encode(solid(64, 48), 1280, 80, "test".into()).unwrap();
        assert_eq!(&shot.jpeg[..3], &[0xFF, 0xD8, 0xFF]);
        assert_eq!(shot.media_type, "image/jpeg");
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(&shot.base64)
            .unwrap();
        assert_eq!(decoded, shot.jpeg);
        let back = image::load_from_memory(&shot.jpeg).unwrap();
        assert_eq!((back.width(), back.height()), (64, 48));
    }

    #[test]
    fn crop_keeps_the_requested_zone() {
        let mut image = solid(200, 100);
        image.put_pixel(150, 80, image::Rgba([255, 0, 0, 255]));
        let out = crop(image, &[0.5, 0.5, 0.5, 0.5]).unwrap();
        assert_eq!(out.dimensions(), (100, 50));
        assert_eq!(out.get_pixel(50, 30), &image::Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn crop_can_remove_the_top_strip() {
        let out = crop(solid(1920, 1080), &[0.0, 0.12, 1.0, 0.88]).unwrap();
        assert_eq!(out.dimensions(), (1920, 950));
    }

    #[test]
    fn empty_region_keeps_everything() {
        assert_eq!(crop(solid(64, 48), &[]).unwrap().dimensions(), (64, 48));
    }

    #[test]
    fn invalid_regions_are_rejected() {
        for region in [
            vec![0.0, 0.0, 1.0],
            vec![0.5, 0.0, 0.6, 1.0],
            vec![0.0, 0.0, 0.0, 1.0],
            vec![-0.1, 0.0, 0.5, 0.5],
            vec![0.0, 0.0, 1.2, 1.0],
        ] {
            assert!(crop(solid(64, 48), &region).is_err(), "{region:?}");
        }
    }

    #[test]
    fn empty_image_is_rejected() {
        assert!(encode(RgbaImage::new(0, 0), 1280, 80, "test".into()).is_err());
    }
}

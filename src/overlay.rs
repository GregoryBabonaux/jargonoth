//! Fenêtre flottante : mêmes événements que le terminal, affichés par-dessus la visio.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use tauri::{
    Emitter, Listener, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tokio::sync::Notify;
use tokio::sync::mpsc::unbounded_channel;

use crate::config::{Config, OverlayConfig};
use crate::listen::{self, ListenOptions};
use crate::live::Live;
use crate::llm::switch::ModeCell;
use crate::ui::{Sink, UiEvent};

const WINDOW: &str = "overlay";
const EVENT: &str = "ui";

/// Bornes de la hauteur de la fenêtre, en pixels logiques.
struct HeightLimits {
    min: f64,
    max: f64,
}

/// Hauteur retenue pour un contenu de `wanted` pixels.
fn clamp_height(wanted: f64, limits: &HeightLimits) -> f64 {
    if !wanted.is_finite() {
        return limits.min;
    }
    wanted.clamp(limits.min, limits.max.max(limits.min))
}

/// Dernières hauteurs dues à l'app : celle qu'elle a demandée, et celle constatée juste après. Le
/// système peut borner la demande, ou l'appliquer un peu plus tard.
struct OwnHeights(Mutex<[f64; 2]>);

/// Une autre hauteur que les nôtres : la personne a redimensionné la fenêtre.
fn resized_by_hand(current: f64, own: &[f64; 2]) -> bool {
    own.iter().all(|height| (current - height).abs() > 2.0)
}

/// Appelée par la page quand son contenu change de hauteur. La largeur reste celle de la fenêtre,
/// et une hauteur choisie à la main n'est plus touchée : le contenu défile.
#[tauri::command]
fn set_height(
    window: tauri::WebviewWindow,
    limits: tauri::State<HeightLimits>,
    own: tauri::State<OwnHeights>,
    height: f64,
) {
    let size = || -> tauri::Result<LogicalSize<f64>> {
        Ok(window.inner_size()?.to_logical(window.scale_factor()?))
    };
    let Ok(current) = size() else { return };
    let mut own = own.0.lock().unwrap_or_else(|e| e.into_inner());
    if resized_by_hand(current.height, &own) {
        return;
    }
    let height = clamp_height(height, &limits);
    let _ = window.set_size(LogicalSize::new(current.width, height));
    *own = [height, size().map_or(height, |s| s.height)];
}

/// Levé pour demander une carte, par le raccourci ou par le bouton.
struct CardRequest(Arc<AtomicBool>);

#[tauri::command]
fn request_card(app: tauri::AppHandle, card: tauri::State<CardRequest>) {
    card.0.store(true, Ordering::Relaxed);
    // Accusé de réception immédiat : la carte arrive quelques secondes après.
    let _ = app.emit(EVENT, UiEvent::CardStart);
}

#[tauri::command]
fn set_live(live: tauri::State<Arc<Live>>, on: bool) {
    live.set(on);
}

#[tauri::command]
fn know_topic(live: tauri::State<Arc<Live>>, subject: String) -> Result<(), String> {
    live.know(&subject).map_err(|err| format!("{err:#}"))
}

#[tauri::command]
fn quit(app: tauri::AppHandle) {
    log_usage();
    app.exit(0);
}

/// `exit` termine le process sans revenir dans `main` : le bilan part d'ici.
pub fn log_usage() {
    for line in crate::usage::snapshot().summary() {
        tracing::info!("consommation - {line}");
    }
}

/// Masque ou montre la fenêtre.
pub fn toggle(app: &tauri::AppHandle, window: &str) {
    if let Some(window) = app.get_webview_window(window) {
        let visible = window.is_visible().unwrap_or(true);
        let _ = if visible {
            window.hide()
        } else {
            window.show()
        };
    }
}

pub struct Shortcuts {
    pub toggle: Shortcut,
    pub mode: Shortcut,
    pub style: Shortcut,
    pub clear: Shortcut,
    pub card: Shortcut,
    pub quit: Shortcut,
}

impl Shortcuts {
    pub fn parse(cfg: &OverlayConfig) -> Result<Self> {
        let parse = |name: &str, value: &str| {
            value
                .parse::<Shortcut>()
                .map_err(|err| anyhow::anyhow!("raccourci {name} invalide (« {value} ») : {err}"))
        };
        Ok(Self {
            toggle: parse("toggle_shortcut", &cfg.toggle_shortcut)?,
            mode: parse("mode_shortcut", &cfg.mode_shortcut)?,
            style: parse("style_shortcut", &cfg.style_shortcut)?,
            clear: parse("clear_shortcut", &cfg.clear_shortcut)?,
            card: parse("card_shortcut", &cfg.card_shortcut)?,
            quit: parse("quit_shortcut", &cfg.quit_shortcut)?,
        })
    }
}

/// Ressources embarquées de l'application (pages de l'overlay et de l'administration).
pub fn context() -> tauri::Context {
    tauri::generate_context!()
}

/// Lance l'overlay. Bloque jusqu'à la fermeture de la fenêtre.
pub fn run(
    cfg: Config,
    options: ListenOptions,
    mode: Arc<ModeCell>,
    runtime: tokio::runtime::Runtime,
) -> Result<()> {
    // Tauri utilise le même runtime que le pipeline.
    tauri::async_runtime::set(runtime.handle().clone());

    let overlay = cfg.overlay.clone();
    let shortcuts = Shortcuts::parse(&overlay)?;
    let (toggle, cycle, restyle, clear, card, leave) = (
        shortcuts.toggle,
        shortcuts.mode,
        shortcuts.style,
        shortcuts.clear,
        shortcuts.card,
        shortcuts.quit,
    );
    let shortcut_mode = Arc::clone(&mode);
    let shortcut_style = Arc::clone(&options.style);
    let card_request = Arc::clone(&options.card_request);
    let meeting = options.meeting.is_some();
    let confidential = options.meeting.as_ref().is_some_and(|c| c.confidential);
    let live_at_start = options.live.enabled();
    let interface = cfg.admin.interface.clone();
    let (tx, mut rx) = unbounded_channel::<UiEvent>();

    tauri::Builder::default()
        .manage(CardRequest(card_request))
        .manage(Arc::clone(&options.live))
        .manage(HeightLimits {
            min: overlay.height,
            max: overlay.max_height,
        })
        .manage(OwnHeights(Mutex::new([overlay.height; 2])))
        .invoke_handler(tauri::generate_handler![
            set_height,
            request_card,
            set_live,
            know_topic,
            quit
        ])
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut == &toggle {
                        self::toggle(app, WINDOW);
                    } else if shortcut == &cycle {
                        let next = shortcut_mode.cycle();
                        tracing::info!("backend LLM : {}", next.label());
                        let _ = app.emit(
                            EVENT,
                            UiEvent::Mode {
                                mode: next.label().to_string(),
                            },
                        );
                    } else if shortcut == &restyle {
                        let next = shortcut_style.toggle();
                        tracing::info!("suggestions : {}", next.label());
                        let event = UiEvent::Style {
                            style: next.id().to_string(),
                        };
                        crate::ui::log(&event);
                        let _ = app.emit(EVENT, event);
                    } else if shortcut == &clear {
                        let _ = app.emit(EVENT, UiEvent::Clear);
                    } else if shortcut == &card {
                        request_card(app.clone(), app.state());
                    } else if shortcut == &leave {
                        quit(app.clone());
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let window =
                WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::App("index.html".into()))
                    .title("Jargonoth")
                    .inner_size(overlay.width, overlay.height)
                    .decorations(false)
                    .transparent(true)
                    .shadow(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .resizable(true)
                    .focused(false)
                    // Exclut la fenêtre des captures et des partages d'écran, donc aussi des
                    // captures que l'app envoie elle-même au LLM.
                    .content_protected(overlay.content_protected)
                    .build()?;

            // Coin supérieur droit de l'écran principal.
            if let Some(monitor) = window.primary_monitor()? {
                let scale = monitor.scale_factor();
                let screen = monitor.size();
                let origin = monitor.position();
                let width = (overlay.width * scale) as i32;
                let margin = (overlay.margin * scale) as i32;
                window.set_position(PhysicalPosition::new(
                    origin.x + screen.width as i32 - width - margin,
                    origin.y + margin,
                ))?;
            }

            let shortcuts_api = app.global_shortcut();
            for (name, shortcut) in [
                ("masquer", toggle),
                ("backend", cycle),
                ("style", restyle),
                ("effacer", clear),
                ("carte", card),
                ("quitter", leave),
            ] {
                if let Err(err) = shortcuts_api.register(shortcut) {
                    tracing::warn!("raccourci « {name} » non enregistré : {err}");
                }
            }

            // Les événements émis avant que la page écoute seraient perdus : on attend son signal.
            let ready = Arc::new(Notify::new());
            let signal = Arc::clone(&ready);
            app.listen("ui-ready", move |_| signal.notify_one());

            let handle = app.handle().clone();
            let settings = UiEvent::Settings {
                opacity: overlay.opacity,
                toggle: overlay.toggle_shortcut.clone(),
                mode: overlay.mode_shortcut.clone(),
                style: overlay.style_shortcut.clone(),
                clear: overlay.clear_shortcut.clone(),
                card: overlay.card_shortcut.clone(),
                meeting,
                confidential,
                live: live_at_start,
                language: interface,
                quit: overlay.quit_shortcut.clone(),
            };
            tauri::async_runtime::spawn(async move {
                ready.notified().await;
                let _ = handle.emit(EVENT, settings);
                while let Some(event) = rx.recv().await {
                    let _ = handle.emit(EVENT, event);
                }
            });

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let sink = Sink::Channel(tx);
                let status = sink.clone();
                match listen::run(cfg, options, sink, mode).await {
                    Ok(()) => status.send(UiEvent::Status {
                        text: "Écoute terminée".to_string(),
                    }),
                    Err(err) => {
                        tracing::error!("écoute arrêtée : {err:#}");
                        status.send(UiEvent::Status {
                            text: format!("Arrêt : {err:#}"),
                        });
                    }
                }
                // Garde la fenêtre ouverte pour laisser lire le dernier état.
                let _ = handle;
            });
            Ok(())
        })
        .run(context())
        .context("exécution de l'overlay")?;

    drop(runtime);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_follows_content_within_limits() {
        let limits = HeightLimits {
            min: 360.0,
            max: 900.0,
        };
        assert_eq!(clamp_height(200.0, &limits), 360.0);
        assert_eq!(clamp_height(612.5, &limits), 612.5);
        assert_eq!(clamp_height(2400.0, &limits), 900.0);
        assert_eq!(clamp_height(f64::NAN, &limits), 360.0);
    }

    #[test]
    fn a_height_chosen_by_hand_is_recognised() {
        // Demandée 900, bornée à 800 par le système : aucune des deux ne vient de la personne.
        let own = [900.0, 800.0];
        assert!(!resized_by_hand(900.0, &own));
        assert!(!resized_by_hand(799.2, &own));
        assert!(resized_by_hand(500.0, &own));
    }

    #[test]
    fn max_below_min_falls_back_to_min() {
        let limits = HeightLimits {
            min: 360.0,
            max: 100.0,
        };
        assert_eq!(clamp_height(500.0, &limits), 360.0);
    }
}

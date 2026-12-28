//! Mode partagé : un calque transparent en bas de l'écran, que tous les participants voient. Il ne
//! montre qu'une carte, le temps de la lire ; partout ailleurs, la souris passe au travers.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use tauri::{Emitter, Listener, Manager, PhysicalPosition, PhysicalSize, WebviewUrl};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tokio::sync::Notify;
use tokio::sync::mpsc::unbounded_channel;

use crate::config::Config;
use crate::listen::{self, ListenOptions};
use crate::live::{self, Live};
use crate::llm::switch::ModeCell;
use crate::overlay::{self, Shortcuts};
use crate::stage::{Gone, Stage, State};
use crate::ui::{self, Sink, UiEvent};

/// Le nom de la petite fenêtre : les droits de `capabilities/` s'y appliquent.
const WINDOW: &str = "overlay";
/// Hauteur du bandeau, en part de sa largeur. En cours, une ligne de plus.
const HEIGHT: f64 = 0.135;
const LESSON_HEIGHT: f64 = 0.165;

/// Zone utilisable d'un écran, en pixels physiques.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Area {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// La fenêtre agrandie ou réduite, sans bouger le milieu de son bord bas.
fn scaled(area: Area, factor: f64, widest: u32, ratio: f64) -> Area {
    let width = ((area.width as f64 * factor) as u32).clamp((widest / 3).max(1), widest.max(1));
    let height = (width as f64 * ratio) as u32;
    Area {
        x: area.x + (area.width as i32 - width as i32) / 2,
        y: area.y + area.height as i32 - height as i32,
        width,
        height,
    }
}

/// Partie visible du calque, en pixels de la page : gauche, haut, largeur, hauteur.
type Zone = [f64; 4];

/// La souris est-elle sur une partie visible ? Chaque position vient avec l'échelle où elle est comptée.
fn touches(
    zones: &[Zone],
    (mouse, mouse_scale): (PhysicalPosition<f64>, f64),
    (window, scale): (PhysicalPosition<i32>, f64),
) -> bool {
    let x = mouse.x / mouse_scale - window.x as f64 / scale;
    let y = mouse.y / mouse_scale - window.y as f64 / scale;
    zones
        .iter()
        .any(|[left, top, w, h]| (*left..left + w).contains(&x) && (*top..top + h).contains(&y))
}

/// En bas du premier écran secondaire, en général le projecteur, sinon de l'écran principal.
fn place(screens: &[(Area, bool)], ratio: f64) -> Option<Area> {
    let (screen, _) = screens
        .iter()
        .find(|(_, primary)| !primary)
        .or(screens.first())?;
    let height = ((screen.width as f64 * ratio) as u32).min(screen.height);
    Some(Area {
        y: screen.y + (screen.height - height) as i32,
        height,
        ..*screen
    })
}

/// Un diaporama en plein écran ouvert après le bandeau se place aussi « toujours au premier plan »,
/// et le recouvre : repasser devant, sans prendre le clavier ni réapparaître si on l'a masqué.
#[cfg(windows)]
fn raise(window: &tauri::WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };
    let Ok(handle) = window.hwnd() else { return };
    let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
    // SAFETY: la fenêtre appartient à ce process, et l'appel ne garde aucun pointeur.
    let _ = unsafe { SetWindowPos(HWND(handle.0), Some(HWND_TOPMOST), 0, 0, 0, 0, flags) };
}

/// Sous macOS, la fenêtre suit déjà les espaces en plein écran.
#[cfg(not(windows))]
fn raise(_: &tauri::WebviewWindow) {}

/// Ce que la page doit savoir avant de s'afficher.
#[derive(Clone, serde::Serialize)]
struct Look {
    language: String,
    opacity: f64,
    /// Un cours : les derniers mots restent à l'écran.
    lesson: bool,
}

struct Banner {
    ratio: f64,
    stage: Mutex<Stage>,
    live: Arc<Live>,
    card: Arc<AtomicBool>,
    zones: Mutex<Vec<Zone>>,
    /// Ce qui a arrêté l'écoute.
    failure: Mutex<Option<String>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Banner {
    fn receive(&self, event: &UiEvent) {
        let gone = lock(&self.stage).receive(event, Instant::now());
        self.forget(gone);
    }

    fn forget(&self, gone: Option<Gone>) {
        if let Some(gone) = gone {
            if gone.withdrawn {
                ui::log(&UiEvent::Withdrawn {
                    id: gone.id,
                    term: gone.names.first().cloned().unwrap_or_default(),
                });
            }
            self.live.push(live::Event::Gone(gone));
        }
    }
}

#[tauri::command]
fn withdraw(banner: tauri::State<Arc<Banner>>, term: Option<String>) {
    let gone = lock(&banner.stage).withdraw(term.as_deref(), Instant::now());
    banner.forget(gone);
}

#[tauri::command]
fn show_zones(banner: tauri::State<Arc<Banner>>, zones: Vec<Zone>) {
    *lock(&banner.zones) = zones;
}

#[tauri::command]
fn resize(
    window: tauri::WebviewWindow,
    banner: tauri::State<Arc<Banner>>,
    factor: f64,
) -> tauri::Result<()> {
    let (at, size) = (window.outer_position()?, window.inner_size()?);
    let widest = window
        .current_monitor()?
        .map_or(size.width, |m| m.work_area().size.width);
    let area = Area {
        x: at.x,
        y: at.y,
        width: size.width,
        height: size.height,
    };
    let area = scaled(area, factor, widest, banner.ratio);
    window.set_size(PhysicalSize::new(area.width, area.height))?;
    window.set_position(PhysicalPosition::new(area.x, area.y))
}

/// Après une panne, la fenêtre principale en montre la raison : le bandeau ne la donne pas.
#[tauri::command]
fn stop(app: tauri::AppHandle, banner: tauri::State<Arc<Banner>>) {
    overlay::log_usage();
    let failure = lock(&banner.failure).take();
    if let Some(error) = &failure {
        eprintln!("{error}");
    }
    app.exit(failure.is_some().into());
}

/// Lance le bandeau. Bloque jusqu'à sa fermeture.
pub fn run(
    cfg: Config,
    options: ListenOptions,
    mode: Arc<ModeCell>,
    runtime: tokio::runtime::Runtime,
) -> Result<()> {
    // Tauri utilise le même runtime que le pipeline.
    tauri::async_runtime::set(runtime.handle().clone());
    let shortcuts = Shortcuts::parse(&cfg.overlay)?;
    let lesson = options.live.group().is_some();
    let ratio = if lesson { LESSON_HEIGHT } else { HEIGHT };
    let banner = Arc::new(Banner {
        ratio,
        stage: Mutex::new(Stage::new(lesson)),
        live: Arc::clone(&options.live),
        card: Arc::clone(&options.card_request),
        zones: Mutex::default(),
        failure: Mutex::default(),
    });
    let look = Look {
        language: cfg.admin.interface.clone(),
        opacity: cfg.audience.readable_opacity(),
        lesson,
    };
    let (tx, mut rx) = unbounded_channel::<UiEvent>();

    let builder = tauri::Builder::default();
    // Sinon l'app passe devant au lancement et prend le clavier au diaporama.
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(false);
    builder
        .manage(Arc::clone(&banner))
        .invoke_handler(tauri::generate_handler![withdraw, stop, show_zones, resize])
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    let banner = app.state::<Arc<Banner>>();
                    if event.state() != ShortcutState::Pressed {
                    } else if shortcut == &shortcuts.toggle {
                        overlay::toggle(app, WINDOW);
                    } else if shortcut == &shortcuts.clear {
                        withdraw(banner, None);
                    } else if shortcut == &shortcuts.card {
                        banner.card.store(true, Ordering::Relaxed);
                    } else if shortcut == &shortcuts.quit {
                        stop(app.clone(), banner);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            // Ni icône dans le Dock, ni barre de menus.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let window = tauri::WebviewWindowBuilder::new(
                app,
                WINDOW,
                WebviewUrl::App("bandeau.html".into()),
            )
            .title("Jargonoth")
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .visible_on_all_workspaces(true)
            .skip_taskbar(true)
            .resizable(false)
            // Sinon un double-clic couvre tout l'écran, devant la salle.
            .maximizable(false)
            .visible(false)
            .focused(false)
            // L'orateur garde le clavier pour changer de slide, même après un clic ici.
            .focusable(false)
            // Fait pour être vu : jamais exclu des captures et des partages d'écran.
            .content_protected(false)
            .build()?;

            let primary = window.primary_monitor()?;
            let primary = primary.as_ref().map(|m| *m.position());
            let screens: Vec<_> = window
                .available_monitors()?
                .iter()
                .map(|m| {
                    let (at, size) = (m.work_area().position, m.work_area().size);
                    let area = Area {
                        x: at.x,
                        y: at.y,
                        width: size.width,
                        height: size.height,
                    };
                    (area, Some(*m.position()) == primary)
                })
                .collect();
            if let Some(area) = place(&screens, ratio) {
                // D'abord l'écran, pour que la taille soit comptée à son échelle.
                window.set_position(PhysicalPosition::new(area.x, area.y))?;
                window.set_size(PhysicalSize::new(area.width, area.height))?;
            }
            window.show()?;

            let keys = app.global_shortcut();
            for (name, shortcut) in [
                ("masquer", shortcuts.toggle),
                ("retirer", shortcuts.clear),
                ("carte", shortcuts.card),
                ("quitter", shortcuts.quit),
            ] {
                if let Err(err) = keys.register(shortcut) {
                    tracing::warn!("raccourci « {name} » non enregistré : {err}");
                }
            }

            // Les événements émis avant que la page écoute seraient perdus : on attend son signal.
            let ready = Arc::new(Notify::new());
            let signal = Arc::clone(&ready);
            app.listen("ui-ready", move |_| signal.notify_one());
            let handle = app.handle().clone();
            let scene = Arc::clone(&banner);
            tauri::async_runtime::spawn(async move {
                ready.notified().await;
                let _ = handle.emit("apparence", look);
                let mut beat = tokio::time::interval(Duration::from_millis(250));
                let mut front = tokio::time::interval(Duration::from_secs(1));
                let mut pointer = tokio::time::interval(Duration::from_millis(80));
                let mut shown = None;
                let mut over = None;
                loop {
                    tokio::select! {
                        event = rx.recv() => match event {
                            Some(event) => scene.receive(&event),
                            None => break,
                        },
                        _ = front.tick() => raise(&window),
                        _ = pointer.tick() => {
                            let now = || -> tauri::Result<bool> {
                                let scale = window.scale_factor()?;
                                // macOS compte la souris à l'échelle de l'écran principal.
                                #[cfg(target_os = "macos")]
                                let mouse_scale = window.primary_monitor()?.map_or(scale, |m| m.scale_factor());
                                #[cfg(not(target_os = "macos"))]
                                let mouse_scale = scale;
                                let mouse = (window.cursor_position()?, mouse_scale);
                                let at = (window.outer_position()?, scale);
                                Ok(touches(&lock(&scene.zones), mouse, at))
                            };
                            let now = now().unwrap_or(false);
                            if over != Some(now) {
                                // Le diaporama reçoit les clics partout où rien n'est affiché.
                                let _ = window.set_ignore_cursor_events(!now);
                                let _ = handle.emit("souris", now);
                                over = Some(now);
                            }
                            continue;
                        }
                        _ = beat.tick() => lock(&scene.stage).tick(Instant::now()),
                    }
                    let view = lock(&scene.stage).view();
                    if shown.as_ref() != Some(&view) {
                        let _ = handle.emit("bandeau", &view);
                        shown = Some(view);
                    }
                }
            });

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let sink = Sink::Channel(tx);
                let status = sink.clone();
                let Err(err) = listen::run(cfg, options, sink, mode).await else {
                    return std::future::pending().await;
                };
                tracing::error!("écoute arrêtée : {err:#}");
                *lock(&banner.failure) = Some(format!("{err:#}"));
                // Rien n'a encore été montré : autant le dire tout de suite à qui l'a lancée.
                if lock(&banner.stage).view().state == State::Starting {
                    return stop(handle.clone(), handle.state());
                }
                status.send(UiEvent::Status {
                    text: format!("Arrêt : {err:#}"),
                });
            });
            Ok(())
        })
        .run(overlay::context())
        .context("exécution du bandeau")?;

    drop(runtime);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: i32, y: i32, width: u32, height: u32) -> Area {
        Area {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn the_mouse_only_meets_what_is_visible() {
        let card = [[100.0, 10.0, 200.0, 50.0]];
        let on = |x, y| {
            let mouse = PhysicalPosition::new(x, y);
            touches(
                &card,
                (mouse, 1.5),
                (PhysicalPosition::new(-1920, 800), 1.5),
            )
        };
        // Écran à 150 % : la carte couvre 150 à 450 sur 15 à 90, comptés depuis la fenêtre.
        assert!(on(-1920.0 + 151.0, 816.0));
        assert!(!on(-1920.0 + 149.0, 816.0));
        assert!(!on(-1920.0 + 151.0, 891.0));
        // Mac Retina relié à un projecteur : la souris est comptée en double, pas la fenêtre.
        let mouse = PhysicalPosition::new(2.0 * (1440.0 + 101.0), 2.0 * 11.0);
        let window = PhysicalPosition::new(1440, 0);
        assert!(touches(&card, (mouse, 2.0), (window, 1.0)));
        assert!(!touches(&[], (mouse, 2.0), (window, 1.0)));
    }

    #[test]
    fn resizing_keeps_the_banner_at_the_bottom() {
        let full = area(0, 821, 1920, 259);
        assert_eq!(scaled(full, 1.2, 1920, HEIGHT), full);
        let small = scaled(full, 0.5, 1920, HEIGHT);
        assert_eq!(small, area(480, 951, 960, 129));
        assert_eq!(scaled(small, 0.1, 1920, HEIGHT).width, 640);
        let lesson = area(0, 764, 1920, 316);
        assert_eq!(scaled(lesson, 1.0, 1920, LESSON_HEIGHT), lesson);
    }

    #[test]
    fn the_banner_goes_to_the_projector() {
        let main = (area(0, 0, 2560, 1400), true);
        let left = (area(-1920, -20, 1920, 1080), false);
        let place = |screens: &[_]| place(screens, HEIGHT);
        assert_eq!(place(&[main]), Some(area(0, 1055, 2560, 345)));
        assert_eq!(
            super::place(&[left], LESSON_HEIGHT),
            Some(area(-1920, 744, 1920, 316))
        );
        assert_eq!(place(&[main, left]), Some(area(-1920, 801, 1920, 259)));
        assert_eq!(place(&[left, main]), place(&[main, left]));
        assert_eq!(place(&[]), None);
    }
}

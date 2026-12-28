//! La vidéo YouTube écoutée : son adresse, et où elle en est, pour y revenir depuis l'historique.
//! Sous Windows elle est reconnue pendant l'écoute ; ailleurs, la personne colle l'adresse.

use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

const SITES: [&str; 4] = [
    "youtube.com",
    "www.youtube.com",
    "m.youtube.com",
    "music.youtube.com",
];

/// Identifiant de la vidéo, et seconde de départ si l'adresse en donne une. Une barre d'adresse
/// montre souvent l'adresse sans son `https://`.
pub fn parse_address(address: &str) -> Option<(String, u64)> {
    let address = address.trim();
    let full = if address.contains("://") {
        address.to_string()
    } else {
        format!("https://{address}")
    };
    let url = reqwest::Url::parse(&full).ok()?;
    let query = |key: &str| {
        url.query_pairs()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.into_owned())
    };
    let mut path = url.path_segments()?;
    let id = match (url.scheme(), url.host_str()?) {
        ("http" | "https", "youtu.be") => path.next()?.to_string(),
        ("http" | "https", host) if SITES.contains(&host) => match path.next()? {
            "watch" => query("v")?,
            "shorts" | "live" | "embed" => path.next()?.to_string(),
            _ => return None,
        },
        _ => return None,
    };
    let start = query("t").or_else(|| query("start"));
    is_id(&id).then(|| (id, start.as_deref().and_then(seconds).unwrap_or(0)))
}

fn is_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}

/// `90`, `90s` ou `1h2m3s`.
fn seconds(text: &str) -> Option<u64> {
    let (mut total, mut digits) = (0u64, String::new());
    for c in text.chars() {
        let unit = match c {
            '0'..='9' => {
                digits.push(c);
                continue;
            }
            'h' => 3600,
            'm' => 60,
            's' => 1,
            _ => return None,
        };
        let n: u64 = std::mem::take(&mut digits).parse().ok()?;
        total = total.checked_add(n.checked_mul(unit)?)?;
    }
    if digits.is_empty() {
        return Some(total);
    }
    total.checked_add(digits.parse().ok()?)
}

pub fn address(id: &str) -> String {
    format!("https://www.youtube.com/watch?v={id}")
}

/// Ouvre la vidéo dans le navigateur, à cette seconde. L'identifiant vient de la page : l'adresse
/// est reconstruite ici.
pub fn open(id: &str, at_s: Option<u64>) -> Result<()> {
    if !is_id(id) {
        bail!("vidéo inconnue : « {id} »");
    }
    let mut url = address(id);
    if let Some(s) = at_s {
        url += &format!("&t={s}s");
    }
    browse(&url)
}

/// Ouvre une adresse de l'app dans le navigateur.
pub fn browse(url: &str) -> Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else {
        Command::new("open")
    };
    command
        .arg(url)
        // La console de l'app est fermée : ses accès, transmis, feraient échouer le lancement.
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("ouverture du navigateur")?;
    Ok(())
}

#[cfg(windows)]
pub use watch::follow;

#[cfg(any(windows, test))]
mod track {
    use crate::ui::UiEvent;

    /// Écart de position au-delà duquel la personne a sauté ailleurs dans la vidéo.
    const JUMP_MS: i64 = 3000;

    /// Ce que le navigateur dit jouer.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Seen {
        pub title: String,
        pub channel: String,
        /// Inconnue pour un direct.
        pub position_ms: Option<u64>,
        /// Vitesse de lecture, 0 en pause.
        pub rate: f64,
    }

    /// Ne note que les vidéos dont l'adresse YouTube a été lue, et seulement ce qui change :
    /// l'adresse, une pause, un saut.
    #[derive(Default)]
    pub struct Track {
        last: Option<(Seen, u64)>,
        id: Option<String>,
        /// Adresse lue une fois. La page change d'adresse et de titre l'une après l'autre : il en
        /// faut deux lectures de suite.
        maybe: Option<String>,
    }

    impl Track {
        /// Titre de la vidéo reconnue.
        pub fn title(&self) -> Option<&str> {
            let (seen, _) = self.last.as_ref()?;
            self.id.as_ref().map(|_| seen.title.as_str())
        }

        pub fn step(
            &mut self,
            seen: Option<Seen>,
            now_ms: u64,
            read_id: impl FnOnce(&str) -> Option<String>,
        ) -> Option<UiEvent> {
            let last = self.last.as_ref();
            let Some(seen) = seen.filter(|s| last.is_none_or(|(l, _)| l.title == s.title)) else {
                // Onglet fermé, ou autre vidéo : celle-ci s'arrête là.
                let id = self.id.take();
                self.maybe = None;
                let stopped = self.last.take().filter(|(l, _)| l.rate > 0.0);
                self.last = None;
                return stopped
                    .zip(id)
                    .map(|((l, _), id)| event(Seen { rate: 0.0, ..l }, id, 0));
            };
            let moved = last.is_none_or(|(l, at)| {
                let played = now_ms.saturating_sub(*at) as f64 * l.rate;
                let jumped = match (l.position_ms, seen.position_ms) {
                    (Some(from), Some(to)) => {
                        (to as i64 - from as i64 - played as i64).abs() > JUMP_MS
                    }
                    (from, to) => from != to,
                };
                l.rate != seen.rate || jumped
            });
            let since_ms = match last {
                Some((_, at)) if !moved => now_ms.saturating_sub(*at),
                _ => 0,
            };
            if moved {
                self.last = Some((seen.clone(), now_ms));
            }
            let mut found = false;
            if self.id.is_none() && seen.rate > 0.0 {
                let id = read_id(&seen.title);
                found = id.is_some() && id == self.maybe;
                if found {
                    self.id = id;
                } else {
                    self.maybe = id;
                }
            }
            let id = self.id.clone().filter(|_| found || moved)?;
            Some(event(seen, id, since_ms))
        }
    }

    fn event(seen: Seen, youtube: String, since_ms: u64) -> UiEvent {
        UiEvent::Video {
            title: seen.title,
            channel: seen.channel,
            youtube,
            position_ms: seen.position_ms,
            rate: seen.rate,
            since_ms,
        }
    }
}

#[cfg(windows)]
mod watch {
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationValuePattern, TreeScope_Descendants,
        UIA_ControlTypePropertyId, UIA_EditControlTypeId, UIA_ValuePatternId,
    };
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, IsWindowVisible};
    use windows::core::{BOOL, Result};

    use super::track::{Seen, Track};
    use crate::ui;

    const EVERY: Duration = Duration::from_secs(2);
    /// Firefox s'annonce sous un numéro, ou sous son nom selon son installation.
    const BROWSERS: [&str; 7] = [
        "chrome",
        "brave",
        "msedge",
        "opera",
        "vivaldi",
        "firefox",
        "308046b0af4a39cb",
    ];
    /// Écart entre 1601, origine des dates de Windows, et 1970, en millisecondes.
    const WINDOWS_EPOCH_MS: i64 = 11_644_473_600_000;
    /// Au-delà, la durée annoncée est celle d'un direct.
    const LIVE_MS: i64 = 24 * 3_600_000;

    /// Suit la vidéo du navigateur jusqu'à la fin du programme et l'inscrit au journal.
    pub fn follow() {
        std::thread::spawn(|| {
            if let Err(err) = run() {
                tracing::warn!("vidéo non suivie : {err}");
            }
        });
    }

    fn run() -> Result<()> {
        // Sans effet si le fil est déjà prêt.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let manager = Manager::RequestAsync()?.join()?;
        let automation: IUIAutomation =
            unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)? };
        let (mut track, started) = (Track::default(), Instant::now());
        loop {
            // Un onglet peut se fermer pendant la lecture : on réessaie au tour suivant.
            if let Ok(seen) = playing(&manager, track.title()) {
                let now = started.elapsed().as_millis() as u64;
                let event = track.step(seen, now, |title| shown_video(&automation, title));
                if let Some(event) = event {
                    ui::log(&event);
                }
            }
            std::thread::sleep(EVERY);
        }
    }

    /// La vidéo déjà reconnue, sinon une vidéo en lecture dont l'onglet YouTube est affiché. Le
    /// reste (musique, direct dans un autre onglet) n'est pas regardé.
    fn playing(manager: &Manager, known: Option<&str>) -> Result<Option<Seen>> {
        let (mut paused, mut other) = (None, None);
        for session in manager.GetSessions()? {
            let app = session.SourceAppUserModelId()?.to_string().to_lowercase();
            if !BROWSERS.iter().any(|b| app.contains(b)) {
                continue;
            }
            let Ok(seen) = look(&session) else { continue };
            let playing = seen.rate > 0.0;
            if known == Some(seen.title.as_str()) {
                if playing {
                    return Ok(Some(seen));
                }
                paused = Some(seen);
            } else if playing && other.is_none() && shown(&seen.title).is_some() {
                other = Some(seen);
            }
        }
        Ok(other.or(paused))
    }

    fn look(session: &Session) -> Result<Seen> {
        let media = session.TryGetMediaPropertiesAsync()?.join()?;
        let playback = session.GetPlaybackInfo()?;
        let rate = if playback.PlaybackStatus()? == Status::Playing {
            // Non annoncée : vitesse normale.
            let rate = playback.PlaybackRate().and_then(|r| r.Value());
            rate.ok().filter(|r| *r > 0.0).unwrap_or(1.0)
        } else {
            0.0
        };
        let line = session.GetTimelineProperties()?;
        let end = line.EndTime()?.Duration / 10_000;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        let updated = line.LastUpdatedTime()?.UniversalTime / 10_000 - WINDOWS_EPOCH_MS;
        let since = (now - updated).max(0) as f64 * rate;
        let position = (line.Position()?.Duration / 10_000 + since as i64).clamp(0, end.max(0));
        Ok(Seen {
            title: media.Title()?.to_string().trim().to_string(),
            channel: media.Artist()?.to_string().trim().to_string(),
            position_ms: (1..LIVE_MS).contains(&end).then_some(position as u64),
            rate,
        })
    }

    /// Identifiant de cette vidéo, si son onglet est affiché. Aucune autre adresse n'est lue.
    fn shown_video(automation: &IUIAutomation, title: &str) -> Option<String> {
        let window = shown(title)?;
        let address = unsafe {
            let edit = VARIANT::from(UIA_EditControlTypeId.0);
            let edit = automation.CreatePropertyCondition(UIA_ControlTypePropertyId, &edit);
            let window = automation.ElementFromHandle(window).ok()?;
            // Le premier champ d'une fenêtre de navigateur est sa barre d'adresse.
            let bar = window.FindFirst(TreeScope_Descendants, &edit.ok()?).ok()?;
            let value: IUIAutomationValuePattern =
                bar.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
            value.CurrentValue().ok()?.to_string()
        };
        super::parse_address(&address).map(|(id, _)| id)
    }

    /// Fenêtre dont l'onglet affiché est cette vidéo sur YouTube.
    fn shown(title: &str) -> Option<HWND> {
        unsafe extern "system" fn add(window: HWND, all: LPARAM) -> BOOL {
            let all = unsafe { &mut *(all.0 as *mut Vec<HWND>) };
            if unsafe { IsWindowVisible(window) }.as_bool() {
                all.push(window);
            }
            true.into()
        }
        let mut all: Vec<HWND> = Vec::new();
        let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut all as isize)) };
        let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let page = format!("{} - YouTube", words(title));
        all.into_iter().find(|window| {
            let mut text = [0u16; 512];
            let len = unsafe { GetWindowTextW(*window, &mut text) }.max(0) as usize;
            let text = words(&String::from_utf16_lossy(&text[..len]));
            !title.is_empty() && text.contains(&page)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::track::{Seen, Track};
    use super::*;
    use crate::ui::UiEvent;

    const ID: &str = "aB3_-xYz012";

    #[test]
    fn a_youtube_address_gives_the_video_and_its_start() {
        for (address, start) in [
            (format!("https://www.youtube.com/watch?v={ID}"), 0),
            (format!("youtube.com/watch?list=PL1&v={ID}&t=1h2m3s"), 3723),
            (format!(" https://youtu.be/{ID}?si=abc&t=90 "), 90),
            (format!("https://m.youtube.com/shorts/{ID}"), 0),
            (format!("https://www.youtube.com/live/{ID}?t=45s"), 45),
            (format!("https://www.youtube.com/embed/{ID}?start=7"), 7),
            (format!("music.youtube.com/watch?v={ID}&t=bientôt"), 0),
        ] {
            assert_eq!(
                parse_address(&address),
                Some((ID.to_string(), start)),
                "{address}"
            );
        }
        for wrong in [
            "",
            "comment faire un index",
            "https://www.youtube.com/",
            "https://www.youtube.com/@chaine",
            "https://www.youtube.com/watch?v=court",
            "https://youtube.com.exemple.fr/watch?v=aB3_-xYz012",
            "https://exemple.fr/watch?v=aB3_-xYz012",
            "file://youtu.be/aB3_-xYz012",
        ] {
            assert_eq!(parse_address(wrong), None, "{wrong}");
        }
        assert!(open("x&calc.exe", None).is_err());
    }

    fn seen(title: &str, position_ms: u64, rate: f64) -> Option<Seen> {
        Some(Seen {
            title: title.to_string(),
            channel: "Chaîne".to_string(),
            position_ms: Some(position_ms),
            rate,
        })
    }

    #[test]
    fn only_a_recognised_video_and_its_changes_are_noted() {
        let mut track = Track::default();
        let mut step = |now, seen, id: Option<&str>| {
            let event = track.step(seen, now, |_| id.map(str::to_string));
            event.map(|e| match e {
                UiEvent::Video {
                    title,
                    youtube,
                    position_ms,
                    rate,
                    since_ms,
                    ..
                } => {
                    assert_eq!(youtube, ID);
                    (title, position_ms.unwrap(), rate, since_ms)
                }
                other => panic!("{other:?}"),
            })
        };
        let noted = |title: &str, at, rate, since| Some((title.to_string(), at, rate, since));
        assert_eq!(step(0, None, None), None);
        // L'adresse de la vidéo précédente, encore affichée, n'est pas retenue.
        assert_eq!(step(0, seen("A", 5000, 1.0), Some("vieux")), None);
        assert_eq!(step(2000, seen("A", 7000, 1.0), Some(ID)), None);
        assert_eq!(
            step(4000, seen("A", 9000, 1.0), Some(ID)),
            noted("A", 9000, 1.0, 4000)
        );
        assert_eq!(step(6000, seen("A", 11_200, 1.0), None), None);
        assert_eq!(
            step(8000, seen("A", 60_000, 1.0), None),
            noted("A", 60_000, 1.0, 0)
        );
        assert_eq!(
            step(9000, seen("A", 61_000, 0.0), None),
            noted("A", 61_000, 0.0, 0)
        );
        assert_eq!(
            step(20_000, seen("A", 61_000, 1.0), None),
            noted("A", 61_000, 1.0, 0)
        );
        // Une autre vidéo : la première s'arrête, l'autre attend d'être reconnue.
        assert_eq!(
            step(22_000, seen("B", 0, 1.5), None),
            noted("A", 61_000, 0.0, 0)
        );
        assert_eq!(step(24_000, seen("B", 3000, 1.5), None), None);
        assert_eq!(step(26_000, None, None), None);
        assert_eq!(step(28_000, None, None), None);
    }

    /// À lancer à la main, une vidéo YouTube affichée dans un navigateur : `cargo test real_video
    /// -- --ignored`, puis lire `target/video.jsonl`.
    #[cfg(windows)]
    #[test]
    #[ignore = "demande une vraie vidéo"]
    fn real_video() {
        crate::ui::open_event_log(std::path::Path::new("target/video.jsonl")).unwrap();
        follow();
        std::thread::sleep(std::time::Duration::from_secs(75));
    }
}

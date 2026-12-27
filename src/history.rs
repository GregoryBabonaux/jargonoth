//! Écoutes passées, relues depuis leurs journaux (`data/journaux`) : ce qui a été expliqué ou
//! soufflé, et ce qui a été entendu.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;

use crate::store::timestamp;
use crate::ui::UiEvent;

/// Phrases rappelées avec une explication : celles qui la précèdent.
const SAID_BEFORE: usize = 3;
const MAX_TITLE: usize = 120;
/// Début de la ligne de journal qui donne l'intitulé d'un entretien.
pub const INTERVIEW: &str = "Entretien : ";

#[derive(Debug, Serialize)]
pub struct Listening {
    /// Nom du fichier, qui commence par la date et l'heure UTC : `2026-11-22_1004`.
    pub id: String,
    /// Type de contenu, ou intitulé de l'entretien.
    pub name: String,
    /// Titre donné par la personne, vide sinon.
    pub title: String,
    /// Entretien d'embauche : lu par une IA extérieure seulement si la personne l'a choisi.
    pub interview: bool,
    pub duration_ms: u64,
    pub moments: Vec<Moment>,
    pub heard: Vec<Heard>,
}

/// Une explication, ou une réponse soufflée en entretien.
#[derive(Debug, Default, Serialize)]
pub struct Moment {
    pub t_ms: u64,
    pub title: String,
    /// Ce qui venait d'être dit.
    pub said: String,
    /// Lignes de l'explication, telles qu'affichées pendant l'écoute.
    pub fields: Value,
    pub reply: String,
    #[serde(skip)]
    key: (bool, u64),
    #[serde(skip)]
    done: bool,
}

#[derive(Debug, Serialize)]
pub struct Heard {
    pub t_ms: u64,
    pub text: String,
}

fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join("journaux")
}

/// Fichier d'une nouvelle écoute. Deux écoutes dans la même minute ne s'écrasent pas.
pub fn new_path(data_dir: &Path) -> Result<PathBuf> {
    let dir = folder(data_dir);
    std::fs::create_dir_all(&dir).with_context(|| format!("création de {}", dir.display()))?;
    let stamp = timestamp();
    let mut path = dir.join(format!("{stamp}.jsonl"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stamp}-{n}.jsonl"));
        n += 1;
    }
    Ok(path)
}

fn existing(data_dir: &Path, id: &str) -> Result<PathBuf> {
    // L'identifiant vient de la page : il ne doit pas sortir du dossier.
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    {
        bail!("écoute inconnue : « {id} »");
    }
    Ok(folder(data_dir).join(format!("{id}.jsonl")))
}

/// Écoutes où quelque chose a été entendu, la plus récente d'abord, sans leur texte entendu.
pub fn list(data_dir: &Path) -> Result<Vec<Listening>> {
    let mut all = load(data_dir)?;
    for listening in &mut all {
        listening.heard.clear();
    }
    Ok(all)
}

/// Comme [`list`], avec le texte entendu. Sans les entretiens, sauf si `interviews`.
pub fn load_all(data_dir: &Path, interviews: bool) -> Result<Vec<Listening>> {
    let mut all = load(data_dir)?;
    all.retain(|l| interviews || !l.interview);
    Ok(all)
}

fn load(data_dir: &Path) -> Result<Vec<Listening>> {
    let dir = folder(data_dir);
    let files = match std::fs::read_dir(&dir) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other.with_context(|| format!("lecture de {}", dir.display()))?,
    };
    let mut all: Vec<Listening> = files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            read(data_dir, name.strip_suffix(".jsonl")?).ok()
        })
        .filter(|l| !l.heard.is_empty())
        .collect();
    all.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(all)
}

pub fn read(data_dir: &Path, id: &str) -> Result<Listening> {
    let path = existing(data_dir, id)?;
    let bytes = std::fs::read(&path).with_context(|| format!("lecture de {}", path.display()))?;
    Ok(parse(id, &String::from_utf8_lossy(&bytes)))
}

/// Ligne de journal qui donne son titre à une écoute.
pub fn title(text: &str) -> UiEvent {
    let words: Vec<&str> = text.split_whitespace().collect();
    UiEvent::Title {
        text: words.join(" ").chars().take(MAX_TITLE).collect(),
    }
}

/// Ajoute le nouveau titre à la fin du journal, sans réécrire le reste. Vide : retire le titre.
pub fn rename(data_dir: &Path, id: &str, new: &str) -> Result<()> {
    let path = existing(data_dir, id)?;
    let line = serde_json::to_string(&title(new))?;
    std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        // Un arrêt brutal a pu laisser la dernière ligne inachevée.
        .and_then(|mut file| file.write_all(format!("\n{line}\n").as_bytes()))
        .with_context(|| format!("modification de {}", path.display()))
}

pub fn delete(data_dir: &Path, id: &str) -> Result<()> {
    let path = existing(data_dir, id)?;
    std::fs::remove_file(&path).with_context(|| format!("suppression de {}", path.display()))
}

pub(crate) fn parse(id: &str, journal: &str) -> Listening {
    let mut out = Listening {
        id: id.to_string(),
        name: "Entretien".to_string(),
        title: String::new(),
        interview: false,
        duration_ms: 0,
        moments: Vec::new(),
        heard: Vec::new(),
    };
    // Dans le doute, c'est un entretien : seule une réunion ou une vidéo se nomme « Écoute : ». Les
    // versions 0.1.0 à 0.1.2 nommaient aussi un entretien ainsi, mais il laisse d'autres traces.
    let mut named = false;
    for line in journal.lines() {
        // Une carte y est aussi écrite mot à mot : seule sa version entière compte. Une ligne
        // coupée par un arrêt brutal est ignorée.
        if line.contains(r#""kind":"card_part""#) {
            continue;
        }
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let text = |key: &str| event[key].as_str().unwrap_or_default();
        let number = |key: &str| event[key].as_u64().unwrap_or_default();
        out.duration_ms = out.duration_ms.max(number("t_ms"));
        match text("kind") {
            "status" => {
                if let Some(name) = text("text").strip_prefix("Écoute : ") {
                    out.name = name.to_string();
                    named = true;
                } else if let Some(name) = text("text").strip_prefix(INTERVIEW) {
                    out.name = name.to_string();
                    out.interview = true;
                } else if text("text").starts_with("Contexte : ") {
                    out.interview = true;
                }
            }
            "style" => out.interview = true,
            "title" => out.title = text("text").to_string(),
            "segment" => out.heard.push(Heard {
                t_ms: number("t_ms"),
                text: text("text").to_string(),
            }),
            "topic" => {
                out.moment((false, number("id")), number("t_ms")).title =
                    text("subject").to_string()
            }
            "card_start" => {
                out.moment((false, 0), number("t_ms"));
            }
            "card" => {
                let moment = out.moment((false, number("id")), number("t_ms"));
                moment.done = true;
                moment.fields = event["fields"].clone();
                let subject = event["fields"][0]["text"]
                    .as_str()
                    .and_then(|t| t.split_once(" = "));
                if let Some((subject, _)) = subject {
                    moment.title = subject.to_string();
                }
            }
            "suggestion_start" => {
                out.interview = true;
                out.moment((true, number("index")), number("t_ms"));
            }
            "suggestion_text" => out
                .moment((true, number("index")), number("t_ms"))
                .reply
                .push_str(text("text")),
            "suggestion_restart" => out
                .moment((true, number("index")), number("t_ms"))
                .reply
                .clear(),
            "suggestion_end" => {
                out.moment((true, number("index")), number("t_ms")).done = true;
            }
            _ => {}
        }
    }
    out.interview |= !named;
    out.moments.retain(|m| {
        !m.reply.trim().is_empty() || m.fields.as_array().is_some_and(|f| !f.is_empty())
    });
    for moment in &mut out.moments {
        // « Q: la question comprise », puis la réponse.
        if let Some(rest) = moment.reply.trim_start().strip_prefix("Q:") {
            let (question, reply) = rest.split_once('\n').unwrap_or((rest, ""));
            moment.title = question.trim().to_string();
            moment.reply = reply.trim().to_string();
        }
    }
    out
}

impl Listening {
    /// Moment en cours d'écriture sous cette clé, ou un nouveau. La clé 0 des explications
    /// demandées resert à chaque demande.
    fn moment(&mut self, key: (bool, u64), t_ms: u64) -> &mut Moment {
        let open = self.moments.iter().position(|m| m.key == key && !m.done);
        let at = open.unwrap_or_else(|| {
            let from = self.heard.len().saturating_sub(SAID_BEFORE);
            let said: Vec<&str> = self.heard[from..].iter().map(|h| h.text.as_str()).collect();
            self.moments.push(Moment {
                t_ms,
                said: said.join(" "),
                key,
                ..Moment::default()
            });
            self.moments.len() - 1
        });
        &mut self.moments[at]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEETING: &str = r#"{"kind":"status","t_ms":1,"text":"Écoute : Point client"}
{"kind":"status","t_ms":2,"text":"À l'écoute : Haut-parleurs"}
{"kind":"segment","t_ms":1000,"text":"Il faudra un avenant."}
{"kind":"topic","id":1,"subject":"avenant","t_ms":1500}
{"kind":"card_start","t_ms":1600}
{"kind":"segment","t_ms":2000,"text":"La recette glisse."}
{"kind":"card_part","id":1,"fields":[{"label":"À comprendre","text":"Ave"}],"t_ms":2100}
{"kind":"card","id":1,"fields":[{"label":"À comprendre","text":"Avenant = document signé"}],"note":"","t_ms":2500}
{"kind":"card","id":0,"fields":[],"note":"Rien à expliquer","t_ms":2600}
{"kind":"card_start","t_ms":3000}
{"kind":"card","id":0,"fields":[{"label":"À comprendre","text":"Recette = contrôle par le client"}],"note":"","t_ms":4000}
{"kind":"topic","id":2,"subject":"coupé en pl"#;

    #[test]
    fn a_meeting_is_read_back_from_its_journal() {
        let l = parse("2026-12-26_1557", MEETING);
        assert_eq!((l.name.as_str(), l.duration_ms), ("Point client", 4000));
        let seen: Vec<_> = l
            .moments
            .iter()
            .map(|m| (m.title.as_str(), m.t_ms, m.said.as_str()))
            .collect();
        assert_eq!(
            seen,
            [
                ("Avenant", 1500, "Il faudra un avenant."),
                ("Recette", 3000, "Il faudra un avenant. La recette glisse."),
            ]
        );
        assert_eq!(l.heard.len(), 2);
    }

    #[test]
    fn an_interview_keeps_the_answers() {
        let l = parse(
            "x",
            r#"{"kind":"suggestion_start","index":3,"turn":1,"style":"reponse","t_ms":10}
{"kind":"suggestion_text","index":3,"text":"Q: Faux dép","t_ms":11}
{"kind":"suggestion_restart","index":3,"backend":"openrouter","t_ms":12}
{"kind":"suggestion_text","index":3,"text":"Q: Pourquoi vous ?\nParce que","t_ms":13}
{"kind":"suggestion_text","index":3,"text":" je sais faire.","t_ms":14}
{"kind":"suggestion_end","index":3,"first_ms":1,"total_ms":2,"t_ms":15}"#,
        );
        assert_eq!(l.name, "Entretien");
        assert_eq!(l.moments.len(), 1);
        assert_eq!(l.moments[0].title, "Pourquoi vous ?");
        assert_eq!(l.moments[0].reply, "Parce que je sais faire.");
    }

    #[test]
    fn an_interview_is_never_taken_for_a_meeting() {
        let interview = |lines: &[&str]| {
            let line = |l: &&str| format!("{{{l},\"t_ms\":1}}\n");
            parse("x", &lines.iter().map(line).collect::<String>()).interview
        };
        let named = r#""kind":"status","text":"Écoute : Lead dev""#;
        let heard = r#""kind":"segment","text":"Bonjour""#;
        assert!(!interview(&[named, heard]));
        assert!(interview(&[heard]), "sans nom, dans le doute");
        // Un entretien d'avant la 0.1.3 où rien n'a été soufflé, quel que soit l'ordre des lignes.
        for trace in [
            r#""kind":"status","text":"Contexte : session « Lead dev »""#,
            r#""kind":"style","style":"reponse""#,
            r#""kind":"status","text":"Entretien : Lead dev""#,
            r#""kind":"suggestion_start","index":1"#,
        ] {
            assert!(interview(&[named, trace, heard]), "{trace}");
            assert!(interview(&[trace, named, heard]), "{trace}");
        }
    }

    #[test]
    fn listenings_are_listed_deleted_and_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("visio-historique-{}", std::process::id()));
        assert!(list(&dir).unwrap().is_empty());
        let first = new_path(&dir).unwrap();
        std::fs::write(&first, MEETING).unwrap();
        let second = new_path(&dir).unwrap();
        assert_ne!(first, second);
        std::fs::write(&second, "").unwrap();
        std::fs::write(folder(&dir).join("2020-01-01_0000.jsonl"), MEETING).unwrap();

        let all = list(&dir).unwrap();
        assert_eq!(all.len(), 2, "une écoute vide n'est pas montrée");
        assert_eq!(all[1].id, "2020-01-01_0000");
        // Le journal d'essai finit par une ligne coupée.
        rename(&dir, &all[1].id, " Formation\n« Docker » ").unwrap();
        let renamed = read(&dir, &all[1].id).unwrap();
        assert_eq!(renamed.title, "Formation « Docker »");
        assert_eq!(
            (renamed.name.as_str(), renamed.moments.len()),
            ("Point client", 2)
        );
        rename(&dir, &all[1].id, "").unwrap();
        assert_eq!(read(&dir, &all[1].id).unwrap().title, "");
        assert!(
            rename(&dir, "2019-01-01_0000", "x").is_err(),
            "rien n'est créé"
        );
        delete(&dir, &all[1].id).unwrap();
        assert_eq!(list(&dir).unwrap().len(), 1);
        assert!(delete(&dir, "../categories").is_err());
        assert!(read(&dir, "..\\x").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

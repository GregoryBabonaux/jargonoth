//! Évaluation des cartes sur des dialogues étiquetés, sans audio : une carte est demandée juste
//! après chaque passage marqué `card`, sur la dernière minute estimée de parole.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use futures::StreamExt;
use serde::Deserialize;

use crate::categories::{self, Category};
use crate::config::{Config, Provider, Written};
use crate::detect::normalize;
use crate::llm::ai::Ai;
use crate::llm::openrouter::OpenRouterBackend;
use crate::meeting::{self, Field, REMEMBER, Shown, UNDERSTAND};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Expect {
    Card,
    None,
    Either,
}

#[derive(Debug, Deserialize)]
struct Passage {
    text: String,
    expect: Expect,
    /// La carte doit contenir l'une de ces formes.
    #[serde(default)]
    term: Vec<String>,
    /// La ligne « À retenir » doit contenir chacun de ces éléments.
    #[serde(default)]
    keep: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Dialogue {
    name: String,
    #[serde(deserialize_with = "original")]
    kind: Category,
    segments: Vec<Passage>,
}

/// Mesuré sur les catégories d'origine, pas sur celles de la personne.
fn original<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Category, D::Error> {
    let id = String::deserialize(from)?;
    categories::find(categories::originals(), &id).map_err(serde::de::Error::custom)
}

fn load(path: &Path) -> Result<Dialogue> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("lecture de {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("analyse de {}", path.display()))
}

/// Durée estimée d'un passage : 2,5 mots par seconde et une seconde de pause.
fn seconds(text: &str) -> f64 {
    text.split_whitespace().count() as f64 / 2.5 + 1.0
}

/// Ce que l'app aurait en mémoire juste après le passage `last`.
fn window(segments: &[Passage], last: usize, limit_s: f64) -> Vec<String> {
    let mut used = 0.0;
    let mut lines: Vec<String> = segments[..=last]
        .iter()
        .rev()
        .take_while(|s| {
            used += seconds(&s.text);
            used <= limit_s
        })
        .map(|s| s.text.clone())
        .collect();
    lines.reverse();
    lines
}

fn numbers(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_digit() && c != ',')
        .map(|n| n.trim_matches(',').to_string())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Défauts vérifiables sans juge. Vide : la carte est conforme.
fn defects(passage: &Passage, heard: &str, card: &[Field]) -> Vec<String> {
    let mut out = Vec::new();
    if card.is_empty() {
        return vec!["pas de carte".into()];
    }
    let get = |label: &str| card.iter().find(|f| f.label == label).map(|f| &*f.text);
    let whole: String = card.iter().map(|f| format!("{}\n", f.text)).collect();
    let whole_normal = normalize(&whole);
    if !passage.term.is_empty() {
        if !passage
            .term
            .iter()
            .any(|t| whole_normal.contains(&normalize(t)))
        {
            out.push(format!("terme attendu absent ({})", passage.term[0]));
        } else if get(UNDERSTAND).is_none() {
            out.push("terme non expliqué".into());
        }
    }
    if !passage.keep.is_empty() {
        let kept = normalize(get(REMEMBER).unwrap_or_default());
        for item in &passage.keep {
            if !kept.contains(&normalize(item)) {
                out.push(format!("« {item} » absent de « {REMEMBER} »"));
            }
        }
    }
    let known = numbers(heard);
    for n in numbers(&whole) {
        // « 100 % » sert de repère dans une explication, ce n'est pas un chiffre inventé.
        if n != "100" && !known.contains(&n) {
            out.push(format!("chiffre non entendu : {n}"));
        }
    }
    for field in card {
        if field.text.split_whitespace().count() > 35 {
            out.push(format!("« {} » trop long", field.label));
        }
    }
    out
}

/// Lignes écrites dans l'autre langue, d'après les petits mots les plus courants.
fn wrong_language(card: &[Field], expected: Written) -> Vec<String> {
    const FR: [&str; 8] = ["le", "la", "les", "des", "une", "est", "et", "pour"];
    const EN: [&str; 8] = ["the", "of", "is", "and", "to", "for", "it", "that"];
    let count = |text: &str, list: &[&str]| {
        let text = text.to_lowercase();
        let words = text.split(|c: char| !c.is_alphanumeric());
        words.filter(|w| list.contains(w)).count()
    };
    card.iter()
        .filter(|f| match expected {
            Written::Fr => count(&f.text, &EN) > count(&f.text, &FR),
            Written::En => count(&f.text, &FR) > count(&f.text, &EN),
        })
        .map(|f| format!("« {} » dans la mauvaise langue", f.label))
        .collect()
}

pub async fn run(
    cfg: &Config,
    files: &[PathBuf],
    passes: u32,
    backend: &str,
    show: bool,
) -> Result<()> {
    if files.is_empty() {
        bail!("aucun dialogue de réunion");
    }
    let sets: Vec<Dialogue> = files.iter().map(|p| load(p)).collect::<Result<_>>()?;
    // Un tour par passage à évaluer : (dialogue, passage).
    let jobs: Vec<(usize, usize)> = (0..passes)
        .flat_map(|_| sets.iter().enumerate())
        .flat_map(|(d, set)| {
            let wanted = |s: &Passage| s.expect == Expect::Card;
            let cards = set.segments.iter().enumerate();
            cards
                .filter(move |(_, s)| wanted(s))
                .map(move |(i, _)| (d, i))
        })
        .collect();
    let shared = match backend {
        "openrouter" => Some(Ai::OpenRouter(Arc::new(OpenRouterBackend::from_env(
            cfg.llm.openrouter.clone(),
        )?))),
        "codex" => Some(Ai::alone(cfg, Provider::Codex, &cfg.meeting.codex.card)?),
        // Un process par carte : les appels restent indépendants.
        "claude" => None,
        other => bail!("backend inconnu : {other} (claude, codex ou openrouter)"),
    };
    let mut results: Vec<_> = futures::stream::iter(jobs)
        .map(|(d, i)| {
            let (set, shared) = (&sets[d], &shared);
            async move {
                let lines = window(&set.segments, i, cfg.meeting.card_window_s as f64);
                let system = meeting::system_prompt(cfg, Some(&set.kind));
                let started = Instant::now();
                let mut first = None;
                let progress = |_| {
                    first.get_or_insert_with(|| started.elapsed().as_millis());
                };
                let ai = match shared {
                    Some(ai) => Ok(ai.clone()),
                    None => Ai::alone(cfg, Provider::Claude, &cfg.meeting.claude_model),
                };
                let card = match ai {
                    Ok(ai) => {
                        meeting::generate(
                            &ai,
                            &system,
                            &lines,
                            &Shown::default(),
                            None,
                            cfg.meeting.language,
                            progress,
                        )
                        .await
                    }
                    Err(err) => Err(err),
                };
                let total = started.elapsed().as_millis();
                (
                    d,
                    i,
                    lines.join("\n"),
                    card,
                    (first.unwrap_or(total), total),
                )
            }
        })
        .buffer_unordered(4)
        .collect()
        .await;
    results.sort_by_key(|r| (r.0, r.1));

    let mut failures = 0;
    for (d, set) in sets.iter().enumerate() {
        println!("\n## {} ({})", set.name, set.kind.name);
        let (mut ok, mut total, mut extra) = (0, 0, 0);
        for (_, i, heard, card, (first, total_ms)) in results.iter().filter(|r| r.0 == d) {
            let passage = &set.segments[*i];
            let card = match card {
                Ok(card) => card,
                Err(err) => {
                    failures += 1;
                    println!("- #{} appel en échec : {err:#}", i + 1);
                    continue;
                }
            };
            total += 1;
            let mut defects = defects(passage, heard, card);
            defects.extend(wrong_language(card, cfg.meeting.language));
            ok += usize::from(defects.is_empty());
            extra +=
                usize::from(passage.keep.is_empty() && card.iter().any(|f| f.label == REMEMBER));
            if show || !defects.is_empty() {
                println!(
                    "- #{} ({first} ms, entière : {total_ms} ms) « {} »",
                    i + 1,
                    passage.text
                );
                for field in card {
                    println!("    {} : {}", field.label, field.text);
                }
                for defect in &defects {
                    println!("    !! {defect}");
                }
            }
        }
        println!(
            "Cartes conformes : {ok} sur {total}. « {REMEMBER} » sans décision marquée : {extra}."
        );
    }
    println!("\nAppels en échec : {failures}.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passage(text: &str, term: &[&str], keep: &[&str]) -> Passage {
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        Passage {
            text: text.into(),
            expect: Expect::Card,
            term: own(term),
            keep: own(keep),
        }
    }

    #[test]
    fn window_keeps_the_last_minute_in_order() {
        let segments: Vec<Passage> = ["un", "deux", "trois"]
            .iter()
            .map(|t| passage(t, &[], &[]))
            .collect();
        // Chaque passage d'un mot dure 1,4 s.
        assert_eq!(window(&segments, 2, 3.0), ["deux", "trois"]);
        assert_eq!(window(&segments, 1, 60.0), ["un", "deux"]);
    }

    #[test]
    fn defects_are_found() {
        let heard = "Le churn est à 3,5 %, Sophie s'en charge vendredi.";
        let p = passage(heard, &["churn"], &["Sophie", "vendredi"]);
        let good = meeting::parse_card(
            "À comprendre : Churn = clients perdus\nL'enjeu : 3,5 % est élevé\nÀ retenir : Sophie, vendredi",
        );
        assert!(defects(&p, heard, &good).is_empty());
        let bad = meeting::parse_card("L'enjeu : 12 clients perdus\nÀ retenir : Sophie");
        assert_eq!(defects(&p, heard, &bad).len(), 3);
        assert_eq!(defects(&p, heard, &[]), ["pas de carte"]);
    }

    #[test]
    fn repo_meeting_files_parse_and_are_labelled() {
        for name in [
            "reunion_technique",
            "reunion_codir",
            "reunion_technique_validation",
            "reunion_codir_validation",
            "reunion_video",
        ] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(format!("{name}.json"));
            let set = load(&path).unwrap();
            for s in &set.segments {
                assert_eq!(
                    s.expect == Expect::Card,
                    !(s.term.is_empty() && s.keep.is_empty()),
                    "{name} : {}",
                    s.text
                );
            }
        }
    }
}

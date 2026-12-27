//! Profils et sessions d'entretien, rangés dans des fichiers lisibles :
//!
//! ```text
//! data/profiles/<profil>/profile.json   nom et liste des documents fournis
//! data/profiles/<profil>/sources/*.txt  texte extrait de chaque document
//! data/profiles/<profil>/fiche.md       fiche de profil, relue par la personne
//! data/sessions/<session>/session.json  titre et profil utilisé
//! data/sessions/<session>/poste.md      fiche de poste
//! data/sessions/<session>/dossier.md    dossier d'entretien, relu par la personne
//! ```

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    /// Nom du fichier texte dans `sources/`, sans extension.
    pub id: String,
    /// « fichier », « web » ou « texte ».
    pub kind: String,
    pub title: String,
    /// Nom du fichier d'origine ou adresse de la page.
    pub origin: String,
    pub chars: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub slug: String,
    pub name: String,
    pub created: String,
    #[serde(default)]
    pub sources: Vec<Source>,
    /// Taille de la fiche, 0 si elle n'existe pas encore. Recalculée à la lecture.
    #[serde(default)]
    pub fiche_chars: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub slug: String,
    pub title: String,
    /// Identifiant du profil utilisé.
    pub profile: String,
    pub created: String,
    #[serde(default)]
    pub poste_chars: usize,
    #[serde(default)]
    pub dossier_chars: usize,
}

pub struct Store {
    root: PathBuf,
}

/// Identifiant de dossier : minuscules ASCII, chiffres et tirets.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        let mapped = match c {
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        };
        if mapped == '-' && (out.is_empty() || out.ends_with('-')) {
            continue;
        }
        out.push(mapped);
    }
    let out = out
        .trim_end_matches('-')
        .chars()
        .take(48)
        .collect::<String>();
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "sans-nom".to_string()
    } else {
        out
    }
}

/// Refuse tout identifiant qui pourrait sortir du dossier de données.
fn check_slug(slug: &str) -> Result<()> {
    let valid = !slug.is_empty()
        && slug.len() <= 64
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid {
        bail!("identifiant invalide : « {slug} »");
    }
    Ok(())
}

/// Date du jour, AAAA-MM-JJ (UTC).
fn today() -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0) as i64;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Date et heure UTC, utilisables dans un nom de fichier : `2026-11-22_1004`.
pub fn timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let day_seconds = seconds % 86_400;
    format!(
        "{}_{:02}{:02}",
        today(),
        day_seconds / 3600,
        day_seconds % 3600 / 60
    )
}

/// Jours depuis 1970-01-01 vers (année, mois, jour).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn read_optional(path: &Path) -> Result<String> {
    if !path.exists() {
        return Ok(String::new());
    }
    std::fs::read_to_string(path).with_context(|| format!("lecture de {}", path.display()))
}

fn write_text(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("création de {}", parent.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("écriture de {}", path.display()))
}

/// Titre de la dernière section d'une fiche, dans chaque langue.
const UNKNOWNS: [&str; 2] = [
    "## Ce que les documents ne disent pas",
    "## What the documents do not say",
];

/// Sépare la fiche de sa dernière section, « Ce que les documents ne disent pas ».
///
/// Dans cette section, une ligne est complétée quand la personne a écrit quelque chose après
/// des deux-points (« - Préavis : 3 mois ») ou coché sa case (« - [x] … »). Toutes les autres
/// restent des informations inconnues, quelle que soit la façon dont le modèle les a écrites
/// (avec ou sans case à cocher).
fn split_unknowns(fiche: &str) -> (String, String) {
    let Some(start) = UNKNOWNS.iter().find_map(|title| fiche.find(title)) else {
        return (fiche.to_string(), String::new());
    };
    let known = fiche[..start].trim_end().to_string();
    let section = &fiche[start..];
    let body = section.split_once('\n').map_or("", |(_, rest)| rest);
    let mut unknown = Vec::new();
    let mut answered = Vec::new();
    for line in body.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let bare = line
            .trim_start_matches(['-', '*', ' '])
            .trim_start_matches("[ ]")
            .trim_start_matches("[x]")
            .trim_start_matches("[X]")
            .trim();
        let checked = line.contains("[x]") || line.contains("[X]");
        let filled = bare
            .split_once(':')
            .is_some_and(|(_, value)| value.trim().chars().count() >= 2);
        if checked || filled {
            answered.push(format!("- {bare}"));
        } else if !bare.is_empty() {
            unknown.push(format!("- {}", bare.trim_end_matches(':').trim()));
        }
    }
    let known = if answered.is_empty() {
        known
    } else {
        format!(
            "{known}\n\n## Précisions apportées par la personne\n{}",
            answered.join("\n")
        )
    };
    (known, unknown.join("\n"))
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn profile_dir(&self, slug: &str) -> Result<PathBuf> {
        check_slug(slug)?;
        Ok(self.root.join("profiles").join(slug))
    }

    fn session_dir(&self, slug: &str) -> Result<PathBuf> {
        check_slug(slug)?;
        Ok(self.root.join("sessions").join(slug))
    }

    /// Premier identifiant libre dérivé de `name` dans `parent`.
    fn free_slug(&self, parent: &str, name: &str) -> String {
        let base = slugify(name);
        let dir = self.root.join(parent);
        if !dir.join(&base).exists() {
            return base;
        }
        (2..)
            .map(|n| format!("{base}-{n}"))
            .find(|s| !dir.join(s).exists())
            .unwrap_or(base)
    }

    fn subdirs(&self, parent: &str) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.root.join(parent))
            .map(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().is_dir())
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter(|name| check_slug(name).is_ok())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    // ----- profils -----

    pub fn profile(&self, slug: &str) -> Result<Profile> {
        let dir = self.profile_dir(slug)?;
        let json = std::fs::read_to_string(dir.join("profile.json"))
            .with_context(|| format!("profil « {slug} » introuvable"))?;
        let mut profile: Profile =
            serde_json::from_str(&json).with_context(|| format!("profil « {slug} » illisible"))?;
        profile.slug = slug.to_string();
        profile.fiche_chars = read_optional(&dir.join("fiche.md"))?.trim().chars().count();
        Ok(profile)
    }

    fn save_profile(&self, profile: &Profile) -> Result<()> {
        let dir = self.profile_dir(&profile.slug)?;
        let json = serde_json::to_string_pretty(profile).context("sérialisation du profil")?;
        write_text(&dir.join("profile.json"), &json)
    }

    pub fn list_profiles(&self) -> Vec<Profile> {
        self.subdirs("profiles")
            .iter()
            .filter_map(|slug| self.profile(slug).ok())
            .collect()
    }

    pub fn create_profile(&self, name: &str) -> Result<Profile> {
        let name = name.trim();
        if name.is_empty() {
            bail!("le nom du profil est vide");
        }
        let profile = Profile {
            slug: self.free_slug("profiles", name),
            name: name.to_string(),
            created: today(),
            sources: Vec::new(),
            fiche_chars: 0,
        };
        self.save_profile(&profile)?;
        Ok(profile)
    }

    /// Change le nom affiché d'un profil. L'identifiant, donc le dossier et les sessions qui
    /// s'y rattachent, ne change pas.
    pub fn rename_profile(&self, slug: &str, name: &str) -> Result<Profile> {
        let name = name.trim();
        if name.is_empty() {
            bail!("le nom du profil est vide");
        }
        let mut profile = self.profile(slug)?;
        profile.name = name.to_string();
        self.save_profile(&profile)?;
        Ok(profile)
    }

    pub fn delete_profile(&self, slug: &str) -> Result<()> {
        let dir = self.profile_dir(slug)?;
        if dir.exists() {
            std::fs::remove_dir_all(&dir)
                .with_context(|| format!("suppression de {}", dir.display()))?;
        }
        Ok(())
    }

    /// Ajoute un document au profil et enregistre son texte.
    pub fn add_source(
        &self,
        slug: &str,
        kind: &str,
        title: &str,
        origin: &str,
        text: &str,
    ) -> Result<Source> {
        let mut profile = self.profile(slug)?;
        let dir = self.profile_dir(slug)?.join("sources");
        let base = slugify(title);
        let id = if profile.sources.iter().any(|s| s.id == base) {
            (2..)
                .map(|n| format!("{base}-{n}"))
                .find(|id| !profile.sources.iter().any(|s| &s.id == id))
                .unwrap_or(base)
        } else {
            base
        };
        write_text(&dir.join(format!("{id}.txt")), text)?;
        let source = Source {
            id,
            kind: kind.to_string(),
            title: title.trim().to_string(),
            origin: origin.trim().to_string(),
            chars: text.chars().count(),
        };
        profile.sources.push(source.clone());
        self.save_profile(&profile)?;
        Ok(source)
    }

    pub fn remove_source(&self, slug: &str, id: &str) -> Result<()> {
        check_slug(id)?;
        let mut profile = self.profile(slug)?;
        profile.sources.retain(|s| s.id != id);
        self.save_profile(&profile)?;
        let path = self
            .profile_dir(slug)?
            .join("sources")
            .join(format!("{id}.txt"));
        if path.exists() {
            std::fs::remove_file(&path)
                .with_context(|| format!("suppression de {}", path.display()))?;
        }
        Ok(())
    }

    /// Documents du profil avec leur texte, dans l'ordre d'ajout.
    pub fn sources_with_text(&self, slug: &str) -> Result<Vec<(Source, String)>> {
        let profile = self.profile(slug)?;
        let dir = self.profile_dir(slug)?.join("sources");
        profile
            .sources
            .into_iter()
            .map(|source| {
                let text = read_optional(&dir.join(format!("{}.txt", source.id)))?;
                Ok((source, text))
            })
            .collect()
    }

    pub fn fiche(&self, slug: &str) -> Result<String> {
        read_optional(&self.profile_dir(slug)?.join("fiche.md"))
    }

    pub fn save_fiche(&self, slug: &str, markdown: &str) -> Result<()> {
        self.profile(slug)?;
        write_text(&self.profile_dir(slug)?.join("fiche.md"), markdown)
    }

    // ----- sessions -----

    pub fn session(&self, slug: &str) -> Result<Session> {
        let dir = self.session_dir(slug)?;
        let json = std::fs::read_to_string(dir.join("session.json"))
            .with_context(|| format!("session « {slug} » introuvable"))?;
        let mut session: Session =
            serde_json::from_str(&json).with_context(|| format!("session « {slug} » illisible"))?;
        session.slug = slug.to_string();
        session.poste_chars = read_optional(&dir.join("poste.md"))?.trim().chars().count();
        session.dossier_chars = read_optional(&dir.join("dossier.md"))?
            .trim()
            .chars()
            .count();
        Ok(session)
    }

    pub fn list_sessions(&self) -> Vec<Session> {
        self.subdirs("sessions")
            .iter()
            .filter_map(|slug| self.session(slug).ok())
            .collect()
    }

    pub fn create_session(&self, title: &str, profile: &str, poste: &str) -> Result<Session> {
        let title = title.trim();
        if title.is_empty() {
            bail!("le titre de la session est vide");
        }
        self.profile(profile)?;
        let session = Session {
            slug: self.free_slug("sessions", title),
            title: title.to_string(),
            profile: profile.to_string(),
            created: today(),
            poste_chars: 0,
            dossier_chars: 0,
        };
        let dir = self.session_dir(&session.slug)?;
        let json = serde_json::to_string_pretty(&session).context("sérialisation de la session")?;
        write_text(&dir.join("session.json"), &json)?;
        write_text(&dir.join("poste.md"), poste.trim())?;
        self.session(&session.slug)
    }

    pub fn delete_session(&self, slug: &str) -> Result<()> {
        let dir = self.session_dir(slug)?;
        if dir.exists() {
            std::fs::remove_dir_all(&dir)
                .with_context(|| format!("suppression de {}", dir.display()))?;
        }
        Ok(())
    }

    pub fn poste(&self, slug: &str) -> Result<String> {
        read_optional(&self.session_dir(slug)?.join("poste.md"))
    }

    pub fn save_poste(&self, slug: &str, text: &str) -> Result<()> {
        self.session(slug)?;
        write_text(&self.session_dir(slug)?.join("poste.md"), text)
    }

    pub fn dossier(&self, slug: &str) -> Result<String> {
        read_optional(&self.session_dir(slug)?.join("dossier.md"))
    }

    pub fn save_dossier(&self, slug: &str, markdown: &str) -> Result<()> {
        self.session(slug)?;
        write_text(&self.session_dir(slug)?.join("dossier.md"), markdown)
    }

    // ----- contexte pour l'écoute -----

    /// Contexte injecté dans le prompt pour un profil seul.
    pub fn context_for_profile(&self, slug: &str) -> Result<String> {
        let profile = self.profile(slug)?;
        let fiche = self.fiche(slug)?;
        if fiche.trim().is_empty() {
            bail!(
                "le profil « {} » n'a pas encore de fiche : la générer dans l'administration",
                profile.name
            );
        }
        let (known, unknown) = split_unknowns(fiche.trim());
        let mut context = format!("# Fiche de profil de la personne\n\n{known}");
        if !unknown.is_empty() {
            context.push_str(&format!(
                "\n\n# Ce que tu ne sais PAS sur la personne\n\nSi une question porte sur l'un de ces \
                 points, n'invente rien et ne réponds pas SKIP : donne une trame courte où \
                 l'information manquante est entre crochets, à dire par la personne.\n\n{unknown}"
            ));
        }
        Ok(context)
    }

    /// Contexte injecté dans le prompt pour une session : fiche du profil puis dossier d'entretien.
    pub fn context_for_session(&self, slug: &str) -> Result<String> {
        let session = self.session(slug)?;
        let mut context = self.context_for_profile(&session.profile)?;
        let dossier = self.dossier(slug)?;
        let poste = self.poste(slug)?;
        if !dossier.trim().is_empty() {
            context.push_str(&format!(
                "\n\n# Dossier préparé pour cet entretien : {}\n\n{}",
                session.title,
                dossier.trim()
            ));
        } else if !poste.trim().is_empty() {
            // Pas encore de dossier : la fiche de poste brute vaut mieux que rien.
            context.push_str(&format!(
                "\n\n# Fiche de poste de cet entretien : {}\n\n{}",
                session.title,
                poste.trim()
            ));
        }
        Ok(context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> (Store, PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("jargonoth-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        (Store::new(&dir), dir)
    }

    #[test]
    fn slugs() {
        assert_eq!(slugify("Élodie Gérard"), "elodie-gerard");
        assert_eq!(
            slugify("  Lead Dev — Atelier Nord (2026) "),
            "lead-dev-atelier-nord-2026"
        );
        assert_eq!(slugify("../../etc"), "etc");
        assert_eq!(slugify("???"), "sans-nom");
        assert!(slugify(&"a".repeat(200)).len() <= 48);
    }

    #[test]
    fn unsafe_slugs_are_refused() {
        let (store, dir) = temp_store("unsafe");
        for slug in ["..", "../x", "a/b", "A", "", "a b"] {
            assert!(store.profile(slug).is_err(), "{slug}");
            assert!(store.fiche(slug).is_err(), "{slug}");
            assert!(store.delete_session(slug).is_err(), "{slug}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
        assert_eq!(civil_from_days(20_768), (2026, 11, 11));
    }

    #[test]
    fn profile_lifecycle() {
        let (store, dir) = temp_store("profile");
        let profile = store.create_profile("  Camille Durand ").unwrap();
        assert_eq!(
            (profile.slug.as_str(), profile.name.as_str()),
            ("camille-durand", "Camille Durand")
        );
        // Deux profils du même nom ne s'écrasent pas.
        assert_eq!(
            store.create_profile("Camille Durand").unwrap().slug,
            "camille-durand-2"
        );

        let cv = store
            .add_source(
                "camille-durand",
                "fichier",
                "CV 2026",
                "cv.pdf",
                "Neuf ans d'expérience.",
            )
            .unwrap();
        assert_eq!((cv.id.as_str(), cv.chars), ("cv-2026", 22));
        let again = store
            .add_source("camille-durand", "fichier", "CV 2026", "cv2.pdf", "Autre.")
            .unwrap();
        assert_eq!(again.id, "cv-2026-2");
        store
            .add_source(
                "camille-durand",
                "web",
                "Article",
                "https://exemple.fr/a",
                "Texte de l'article.",
            )
            .unwrap();

        let sources = store.sources_with_text("camille-durand").unwrap();
        assert_eq!(sources.len(), 3);
        assert_eq!(sources[0].1, "Neuf ans d'expérience.");

        store.remove_source("camille-durand", "cv-2026-2").unwrap();
        assert_eq!(store.profile("camille-durand").unwrap().sources.len(), 2);

        assert_eq!(store.profile("camille-durand").unwrap().fiche_chars, 0);
        store
            .save_fiche("camille-durand", "## Parcours\n- 9 ans")
            .unwrap();
        assert_eq!(
            store.fiche("camille-durand").unwrap(),
            "## Parcours\n- 9 ans"
        );
        assert!(store.profile("camille-durand").unwrap().fiche_chars > 0);

        assert_eq!(store.list_profiles().len(), 2);
        store.delete_profile("camille-durand-2").unwrap();
        assert_eq!(store.list_profiles().len(), 1);
        assert!(store.create_profile("  ").is_err());
        let profile = store.create_profile("Ancien nom").unwrap();
        let renamed = store
            .rename_profile(&profile.slug, "  Nouveau nom ")
            .unwrap();
        assert_eq!(renamed.name, "Nouveau nom");
        assert_eq!(renamed.slug, profile.slug);
        assert_eq!(store.profile(&profile.slug).unwrap().name, "Nouveau nom");
        assert!(store.rename_profile(&profile.slug, " ").is_err());
        assert!(store.rename_profile("inconnu", "Nom").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn unknowns_become_an_explicit_list() {
        let fiche = "## En bref\nLead dev.\n\n## Ce que les documents ne disent pas\n- [ ] Prétentions salariales.\n- [x] Préavis : 3 mois, négociable à 2.\n- Raison de partir : je veux encadrer une équipe plus grande.\n- [ ] Mobilité.\n";
        let (known, unknown) = split_unknowns(fiche);
        assert_eq!(unknown, "- Prétentions salariales.\n- Mobilité.");
        assert!(known.starts_with("## En bref\nLead dev."));
        assert!(known.contains("## Précisions apportées par la personne\n- Préavis : 3 mois, négociable à 2.\n- Raison de partir : je veux encadrer une équipe plus grande."));
        assert!(!known.contains("Prétentions"));

        let (_, unknown) =
            split_unknowns("## In short\nDev.\n\n## What the documents do not say\n- Notice:\n");
        assert_eq!(unknown, "- Notice");

        let (known, unknown) = split_unknowns("## En bref\nLead dev.");
        assert_eq!(
            (known.as_str(), unknown.as_str()),
            ("## En bref\nLead dev.", "")
        );
    }

    #[test]
    fn plain_bullets_without_an_answer_stay_unknown() {
        // Vu sur un vrai profil : le modèle liste les manques sans case à cocher.
        let fiche = "## En bref\nCTO.\n\n## Ce que les documents ne disent pas\n- Prétentions salariales\n- Préavis et date de disponibilité\n- Taille des équipes :\n- Budget géré : 2 M€ par an\n";
        let (known, unknown) = split_unknowns(fiche);
        assert_eq!(
            unknown,
            "- Prétentions salariales\n- Préavis et date de disponibilité\n- Taille des équipes"
        );
        assert!(
            known.ends_with("## Précisions apportées par la personne\n- Budget géré : 2 M€ par an")
        );
        assert!(!known.contains("Prétentions"));
    }

    #[test]
    fn session_lifecycle_and_context() {
        let (store, dir) = temp_store("session");
        store.create_profile("Camille Durand").unwrap();
        assert!(
            store
                .create_session("Lead dev", "inconnu", "poste")
                .is_err()
        );
        // Sans fiche, pas de contexte : mieux vaut une erreur claire qu'un contexte vide.
        assert!(store.context_for_profile("camille-durand").is_err());

        store
            .save_fiche("camille-durand", "## Parcours\n- 9 ans de développement\n")
            .unwrap();
        let session = store
            .create_session(
                "Lead dev chez Atelier Nord",
                "camille-durand",
                " Encadrer 6 personnes. ",
            )
            .unwrap();
        assert_eq!(session.slug, "lead-dev-chez-atelier-nord");
        assert_eq!((session.poste_chars > 0, session.dossier_chars), (true, 0));
        assert_eq!(store.poste(&session.slug).unwrap(), "Encadrer 6 personnes.");

        let before = store.context_for_session(&session.slug).unwrap();
        assert!(before.starts_with("# Fiche de profil de la personne\n\n## Parcours"));
        assert!(before.contains("# Fiche de poste de cet entretien : Lead dev chez Atelier Nord\n\nEncadrer 6 personnes."));

        store
            .save_dossier(&session.slug, "## Ce qu'ils cherchent\n- management")
            .unwrap();
        let after = store.context_for_session(&session.slug).unwrap();
        assert!(after.contains("# Dossier préparé pour cet entretien : Lead dev chez Atelier Nord\n\n## Ce qu'ils cherchent"));
        assert!(!after.contains("Fiche de poste de cet entretien"));

        assert_eq!(store.list_sessions().len(), 1);
        store.delete_session(&session.slug).unwrap();
        assert!(store.list_sessions().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}

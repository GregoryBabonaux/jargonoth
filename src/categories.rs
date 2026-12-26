//! Catégories d'écoute de la page Démarrer : ce que la personne écoute, et ses consignes.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::store::slugify;

const MAX_NAME: usize = 60;
/// Relues à chaque phrase en direct : plus longues, elles ralentissent tout.
const MAX_INSTRUCTIONS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    /// Ne change pas quand la catégorie est renommée.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Ajoutées à la consigne commune.
    #[serde(default)]
    pub instructions: String,
    /// Un exemple à creuser remplace la question à poser : vidéo, cours, conférence.
    #[serde(default)]
    pub dig: bool,
    /// Aucun journal, jamais OpenRouter. Obligatoire dans le fichier : un oubli ne doit pas lever la
    /// protection.
    pub confidential: bool,
}

pub fn originals() -> Vec<Category> {
    let category = |id: &str, name: &str, description: &str, dig, confidential| Category {
        id: id.to_string(),
        name: name.to_string(),
        description: description.to_string(),
        instructions: String::new(),
        dig,
        confidential,
    };
    vec![
        category(
            "technique",
            "Réunion technique",
            "Comprendre et challenger une équipe",
            false,
            false,
        ),
        category(
            "codir",
            "Réunion stratégique",
            "Suivre les décisions et leurs enjeux",
            false,
            true,
        ),
        category(
            "video",
            "Vidéo ou conférence",
            "YouTube, podcast, cours en ligne",
            true,
            false,
        ),
    ]
}

pub fn path(cfg: &Config) -> PathBuf {
    Path::new(&cfg.admin.data_dir).join("categories.json")
}

pub fn load(path: &Path) -> Result<Vec<Category>> {
    let text = match std::fs::read_to_string(path) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(originals()),
        other => other.with_context(|| format!("lecture de {}", path.display()))?,
    };
    serde_json::from_str(&text)
        .with_context(|| format!("types de contenu illisibles : {}", path.display()))
}

pub fn find(list: Vec<Category>, id: &str) -> Result<Category> {
    let known: Vec<String> = list.iter().map(|c| c.id.clone()).collect();
    list.into_iter()
        .find(|c| c.id == id)
        .with_context(|| format!("catégorie « {id} » inconnue ({})", known.join(", ")))
}

fn write(path: &Path, list: &[Category]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }
    std::fs::write(path, serde_json::to_string_pretty(list)?)
        .with_context(|| format!("écriture de {}", path.display()))
}

/// Ajoute la catégorie (identifiant vide) ou remplace celle qui porte cet identifiant.
pub fn save(path: &Path, mut category: Category) -> Result<()> {
    let mut list = load(path)?;
    for text in [
        &mut category.name,
        &mut category.description,
        &mut category.instructions,
    ] {
        *text = text.trim().to_string();
    }
    if category.name.is_empty() {
        bail!("Donnez un nom à ce type de contenu.");
    }
    if category.name.chars().count() > MAX_NAME {
        bail!("Le nom dépasse {MAX_NAME} caractères.");
    }
    if category.instructions.chars().count() > MAX_INSTRUCTIONS {
        bail!("Les consignes dépassent {MAX_INSTRUCTIONS} caractères.");
    }
    let same_name = |c: &Category| c.name.to_lowercase() == category.name.to_lowercase();
    if list.iter().any(|c| c.id != category.id && same_name(c)) {
        bail!("Un type de contenu s'appelle déjà « {} ».", category.name);
    }
    if category.id.is_empty() {
        let base = match slugify(&category.name) {
            slug if slug.is_empty() => "categorie".to_string(),
            slug => slug,
        };
        // Les identifiants d'origine restent réservés : « Rétablir » les remplace.
        let taken = |id: &str| list.iter().chain(&originals()).any(|c| c.id == id);
        category.id = std::iter::once(base.clone())
            .chain((2..).map(|n| format!("{base}-{n}")))
            .find(|id| !taken(id))
            .expect("suite infinie");
        list.push(category);
    } else {
        let place = list.iter_mut().find(|c| c.id == category.id);
        *place.context("Ce type de contenu n'existe plus.")? = category;
    }
    write(path, &list)
}

pub fn delete(path: &Path, id: &str) -> Result<()> {
    let mut list = load(path)?;
    list.retain(|c| c.id != id);
    write(path, &list)
}

/// Remet les catégories d'origine et garde celles que la personne a créées.
pub fn restore(path: &Path) -> Result<()> {
    let mut list = originals();
    let own = |c: &Category| !originals().iter().any(|o| o.id == c.id);
    list.extend(load(path)?.into_iter().filter(own));
    write(path, &list)
}

/// Une catégorie d'origine manque ou a été modifiée.
pub fn altered(list: &[Category]) -> bool {
    originals().iter().any(|o| !list.contains(o))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct File(PathBuf);

    impl File {
        fn new(name: &str) -> Self {
            let name = format!("visio-categories-{name}-{}.json", std::process::id());
            Self(std::env::temp_dir().join(name))
        }
    }

    impl Drop for File {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn new(name: &str) -> Category {
        Category {
            id: String::new(),
            name: name.to_string(),
            description: String::new(),
            instructions: String::new(),
            dig: false,
            confidential: false,
        }
    }

    fn ids(path: &Path) -> Vec<String> {
        load(path).unwrap().into_iter().map(|c| c.id).collect()
    }

    #[test]
    fn only_the_strategic_meeting_is_confidential_at_first() {
        let list = load(Path::new("absent.json")).unwrap();
        let secret: Vec<_> = list.iter().filter(|c| c.confidential).collect();
        assert_eq!(secret.len(), 1);
        assert_eq!(
            (&*secret[0].id, &*secret[0].name),
            ("codir", "Réunion stratégique")
        );
        assert!(!altered(&list));
    }

    #[test]
    fn categories_are_added_renamed_deleted_and_restored() {
        let file = File::new("cycle");
        let path = &file.0;
        save(path, new("  Point client ")).unwrap();
        assert_eq!(ids(path), ["technique", "codir", "video", "point-client"]);

        let mut renamed = find(load(path).unwrap(), "codir").unwrap();
        renamed.name = "Conseil".into();
        save(path, renamed).unwrap();
        let codir = find(load(path).unwrap(), "codir").unwrap();
        assert!(codir.confidential && codir.name == "Conseil");
        assert!(altered(&load(path).unwrap()));

        delete(path, "video").unwrap();
        assert!(find(load(path).unwrap(), "video").is_err());
        restore(path).unwrap();
        assert_eq!(ids(path), ["technique", "codir", "video", "point-client"]);
        assert!(!altered(&load(path).unwrap()));
    }

    #[test]
    fn everything_can_be_deleted() {
        let file = File::new("vide");
        for c in originals() {
            delete(&file.0, &c.id).unwrap();
        }
        assert!(ids(&file.0).is_empty());
    }

    #[test]
    fn a_new_category_never_takes_an_existing_id() {
        let file = File::new("ids");
        let path = &file.0;
        delete(path, "video").unwrap();
        for name in ["Vidéo", "Vidéo !", "???"] {
            save(path, new(name)).unwrap();
        }
        let ids = ids(path);
        assert_eq!(ids[2..4], ["video-2", "video-3"]);
        assert!(!ids[4].is_empty());
    }

    #[test]
    fn invalid_categories_are_refused() {
        let file = File::new("invalides");
        let path = &file.0;
        assert!(save(path, new("  ")).is_err());
        assert!(save(path, new("réunion TECHNIQUE")).is_err());
        assert!(save(path, new(&"x".repeat(MAX_NAME + 1))).is_err());
        let mut long = new("Long");
        long.instructions = "x".repeat(MAX_INSTRUCTIONS + 1);
        assert!(save(path, long).is_err());
        let mut gone = new("Partie");
        gone.id = "partie".into();
        assert!(save(path, gone).is_err());
        assert!(!path.exists());
    }

    /// Sans la case, impossible de savoir s'il faut protéger : refuser, et ne rien écraser.
    #[test]
    fn a_damaged_file_is_refused_and_kept() {
        let file = File::new("abime");
        for text in ["[cassé", r#"[{"id":"codir","name":"Conseil"}]"#] {
            std::fs::write(&file.0, text).unwrap();
            assert!(load(&file.0).is_err());
            assert!(save(&file.0, new("Autre")).is_err());
            assert!(restore(&file.0).is_err());
            assert_eq!(std::fs::read_to_string(&file.0).unwrap(), text);
        }
    }
}

//! Les groupes à qui l'on donne cours : leur niveau et ce qu'ils connaissent déjà.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::detect::normalize;
use crate::store::slugify;

const MAX_NAME: usize = 60;
const MAX_KNOWN: usize = 2000;
const MAX_TODAY: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    /// Vide pour un groupe à ajouter.
    pub id: String,
    /// Dit aussi le niveau : « BTS compta, 1re année ».
    pub name: String,
    #[serde(default)]
    pub known: String,
}

/// Un groupe et la notion que l'enseignant lui explique lui-même aujourd'hui.
#[derive(Debug, Clone)]
pub struct Audience {
    pub group: Group,
    /// Vide : aucune.
    pub today: String,
}

impl Audience {
    pub fn new(group: Group, today: &str) -> Result<Self> {
        // Une notion par ligne casserait la consigne où elle est citée.
        let today = today.split_whitespace().collect::<Vec<_>>().join(" ");
        if today.chars().count() > MAX_TODAY {
            bail!("La notion du jour dépasse {MAX_TODAY} caractères.");
        }
        Ok(Self { group, today })
    }

    /// Le public, tel que l'IA le lit.
    pub fn profile(&self) -> String {
        let Group { name, known, .. } = &self.group;
        match known.as_str() {
            "" => format!("{name}."),
            known => format!("{name}. Ils connaissent déjà : {known}."),
        }
    }
}

pub fn path(cfg: &Config) -> PathBuf {
    Path::new(&cfg.admin.data_dir).join("groupes.json")
}

pub fn load(path: &Path) -> Result<Vec<Group>> {
    let text = match std::fs::read_to_string(path) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other.with_context(|| format!("lecture de {}", path.display()))?,
    };
    serde_json::from_str(&text).with_context(|| format!("groupes illisibles : {}", path.display()))
}

pub fn find(path: &Path, id: &str) -> Result<Group> {
    load(path)?
        .into_iter()
        .find(|g| g.id == id)
        .context("Ce groupe n'existe plus.")
}

fn write(path: &Path, list: &[Group]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }
    std::fs::write(path, serde_json::to_string_pretty(list)?)
        .with_context(|| format!("écriture de {}", path.display()))
}

/// Ajoute ou remplace un groupe, et le renvoie avec son identifiant.
pub fn save(path: &Path, mut group: Group) -> Result<Group> {
    let mut list = load(path)?;
    group.name = group.name.trim().to_string();
    group.known = group.known.trim().to_string();
    if group.name.is_empty() {
        bail!("Dites qui vous écoute : un niveau suffit.");
    }
    if group.name.chars().count() > MAX_NAME {
        bail!("Le nom dépasse {MAX_NAME} caractères.");
    }
    if group.known.chars().count() > MAX_KNOWN {
        bail!("Ce que ce groupe connaît dépasse {MAX_KNOWN} caractères.");
    }
    let same_name = |g: &Group| normalize(&g.name) == normalize(&group.name);
    if list.iter().any(|g| g.id != group.id && same_name(g)) {
        bail!("Un groupe s'appelle déjà « {} ».", group.name);
    }
    if group.id.is_empty() {
        let base = slugify(&group.name);
        group.id = std::iter::once(base.clone())
            .chain((2..).map(|n| format!("{base}-{n}")))
            .find(|id| list.iter().all(|g| g.id != *id))
            .expect("suite infinie");
        list.push(group.clone());
    } else {
        let place = list.iter_mut().find(|g| g.id == group.id);
        *place.context("Ce groupe n'existe plus.")? = group.clone();
    }
    write(path, &list)?;
    Ok(group)
}

pub fn delete(path: &Path, id: &str) -> Result<()> {
    let mut list = load(path)?;
    list.retain(|g| g.id != id);
    write(path, &list)
}

/// Ajoute ces mots à ce que le groupe connaît, sans répéter ceux qui y sont.
pub fn learn(path: &Path, id: &str, words: &[String]) -> Result<()> {
    let mut group = find(path, id)?;
    for word in words.iter().map(|w| w.trim()).filter(|w| !w.is_empty()) {
        let known = |w: &str| normalize(w.trim()) == normalize(word);
        if group.known.split([',', ';', '\n']).any(known) {
            continue;
        }
        if !group.known.is_empty() {
            group.known.push_str(", ");
        }
        group.known.push_str(word);
    }
    save(path, group).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct File(PathBuf);

    impl File {
        fn new(name: &str) -> Self {
            let name = format!("jargo-groupes-{name}-{}.json", std::process::id());
            Self(std::env::temp_dir().join(name))
        }
    }

    impl Drop for File {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn new(name: &str) -> Group {
        Group {
            id: String::new(),
            name: name.into(),
            known: String::new(),
        }
    }

    #[test]
    fn a_group_is_added_changed_and_deleted() {
        let file = File::new("cycle");
        let path = &file.0;
        assert!(load(path).unwrap().is_empty());
        let mut group = save(path, new(" BTS compta ")).unwrap();
        assert_eq!((&*group.id, &*group.name), ("bts-compta", "BTS compta"));
        group.known = "bilan".into();
        save(path, group.clone()).unwrap();
        assert_eq!(find(path, "bts-compta").unwrap(), group);
        // Sans lettre latine, l'identifiant reste unique.
        let ids = ["学生", "老师"].map(|name| save(path, new(name)).unwrap().id);
        assert_ne!(ids[0], ids[1]);
        delete(path, "bts-compta").unwrap();
        assert!(find(path, "bts-compta").is_err());
        assert!(save(path, group).is_err(), "supprimé entre-temps");
    }

    #[test]
    fn what_is_learned_is_added_once() {
        let file = File::new("acquis");
        let path = &file.0;
        let mut group = new("6e");
        group.known = "Cellule, sève".into();
        let id = save(path, group).unwrap().id;
        let words = ["TVA", " tva ", "SEVE", "", "stomate"].map(String::from);
        learn(path, &id, &words).unwrap();
        assert_eq!(
            find(path, &id).unwrap().known,
            "Cellule, sève, TVA, stomate"
        );
    }

    #[test]
    fn a_group_needs_a_name() {
        let file = File::new("invalides");
        let path = &file.0;
        assert!(save(path, new("  ")).is_err());
        assert!(save(path, new(&"x".repeat(MAX_NAME + 1))).is_err());
        let mut long = new("Long");
        long.known = "x".repeat(MAX_KNOWN + 1);
        assert!(save(path, long).is_err());
        assert!(!path.exists());
        save(path, new("Élèves")).unwrap();
        assert!(save(path, new("eleves")).is_err());
        assert!(Audience::new(new("6e"), &"x".repeat(MAX_TODAY + 1)).is_err());
    }

    #[test]
    fn a_damaged_file_is_refused_and_kept() {
        let file = File::new("abime");
        std::fs::write(&file.0, "[cassé").unwrap();
        assert!(load(&file.0).is_err() && delete(&file.0, "x").is_err());
        assert!(save(&file.0, new("Autre")).is_err());
        assert_eq!(std::fs::read_to_string(&file.0).unwrap(), "[cassé");
    }

    #[test]
    fn the_profile_says_who_and_what_they_know() {
        let mut group = new("6e");
        let profile = |g: &Group| Audience::new(g.clone(), " la\nTVA ").unwrap();
        assert_eq!(profile(&group).profile(), "6e.");
        assert_eq!(profile(&group).today, "la TVA");
        group.known = "sève".into();
        assert_eq!(
            profile(&group).profile(),
            "6e. Ils connaissent déjà : sève."
        );
    }
}

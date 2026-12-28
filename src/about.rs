//! Page « À propos » : version de l'app et adresses de son auteur.

use serde::Deserialize;

use crate::admin::{CommandResult, text};
use crate::video;

/// La page donne un nom, jamais une adresse : elle ne peut rien ouvrir d'autre.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Site,
    Source,
    Issues,
    Author,
    Contact,
    Linkedin,
}

fn address(link: Link) -> &'static str {
    match link {
        Link::Site => "https://www.jargonoth.com/",
        Link::Source => "https://github.com/GregoryBabonaux/jargonoth",
        Link::Issues => "https://github.com/GregoryBabonaux/jargonoth/issues",
        Link::Author => "https://www.babonaux.com",
        Link::Contact => "https://www.babonaux.com/contact",
        Link::Linkedin => "https://www.linkedin.com/in/gr%C3%A9gory-babonaux-a92bbb11/",
    }
}

#[tauri::command]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command(async)]
pub fn open_link(link: Link) -> CommandResult<()> {
    text(video::browse(address(link)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_link_of_the_page_is_known() {
        let page = include_str!("../ui/apropos.js");
        let names: Vec<&str> = page
            .split("link(\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        assert_eq!(names.len(), 6);
        for name in names {
            let link: Link = serde_json::from_value(name.into()).unwrap();
            assert!(address(link).starts_with("https://"));
        }
        assert!(serde_json::from_value::<Link>("https://exemple.fr".into()).is_err());
    }
}

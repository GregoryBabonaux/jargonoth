//! Rédaction de la fiche de profil et du dossier d'entretien par un LLM, hors temps réel.
//!
//! Le délai ne compte pas ici, la fidélité oui : on utilise un modèle plus capable que pour
//! les suggestions en direct, via le CLI `claude` (subscription), avec OpenRouter en secours.

use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::config::{AdminConfig, Config};
use crate::store::Source;
use crate::stt::API_KEY_VAR;

/// Taille maximale des documents envoyés pour une fiche.
const MAX_SOURCES_CHARS: usize = 150_000;

const FICHE_SYSTEM: &str = "\
Tu rédiges la fiche de profil d'une personne à partir des documents qu'elle fournit (CV, articles \
qu'elle a écrits, notes). Cette fiche servira à lui souffler des réponses pendant des entretiens : \
tout ce que tu écris pourra être dit à voix haute comme un fait. La règle absolue est donc de \
n'écrire que ce que les documents disent. N'invente aucun chiffre, aucune date, aucun nom, aucune \
technologie. En cas de doute, n'écris pas.

Rédige en Markdown, en français, à la première personne (« j'ai dirigé… »), dans cet ordre :

## En bref
Trois ou quatre lignes : métier, années d'expérience, spécialités, ce que la personne cherche si \
c'est dit.

## Parcours
Une ligne par poste, du plus récent au plus ancien : période, intitulé, employeur, une phrase sur \
la mission.

## Réalisations marquantes
Les 4 à 6 projets les plus parlants. Pour chacun : le contexte, mon rôle, la pile technique, le \
résultat avec ses chiffres quand ils sont donnés.

## Compétences
Regroupées par famille, avec ce qui montre la maîtrise quand le document le permet.

## Convictions et points de vue
Tirés des articles : une ligne par idée défendue, suivie du titre de l'article entre parenthèses. \
Omets cette section s'il n'y a pas d'article.

## Formation et langues
Si les documents en parlent.

## Ce que les documents ne disent pas
Les informations qu'un recruteur demande souvent et qui manquent ici (prétentions, préavis, \
mobilité, raisons de changer, taille des équipes…). Une ligne par information, au format exact \
« - Sujet : » avec rien après les deux-points : la personne écrira sa réponse à cet endroit.

Vise 500 à 900 mots. Pas d'introduction, pas de conclusion, pas de commentaire sur ta méthode.";

const DOSSIER_SYSTEM: &str = "\
Tu prépares le dossier d'un entretien d'embauche. Tu reçois la fiche de profil de la personne et \
la fiche de poste. Ce dossier servira à lui souffler des réponses pendant l'entretien : tout ce que \
tu écris sur elle doit venir de sa fiche de profil. N'invente aucune expérience, aucun chiffre. \
Quand le poste demande quelque chose que la fiche ne montre pas, dis-le dans la section des écarts.

Rédige en Markdown, en français, à la première personne pour ce qui concerne la personne, dans cet ordre :

## Le poste en bref
Entreprise, intitulé, mission, contexte, en quatre lignes au plus. Uniquement ce que dit la fiche de poste.

## Ce qu'ils cherchent
Les 5 à 8 critères qui comptent vraiment, par ordre d'importance.

## Mes atouts, critère par critère
Pour chaque critère ci-dessus, le fait de ma fiche qui y répond le mieux, formulé comme je le dirais.

## Écarts à anticiper
Ce que le poste demande et que ma fiche ne montre pas, avec une façon honnête d'y répondre.

## Questions probables
8 à 12 questions que ce recruteur a des chances de poser, chacune suivie d'une ligne « → » donnant \
l'angle de réponse et le fait de ma fiche à citer.

## Mes questions à poser
4 ou 5 questions pertinentes pour ce poste.

Vise 500 à 800 mots. Pas d'introduction, pas de conclusion, pas de commentaire sur ta méthode.";

/// Message utilisateur pour la fiche : les documents, bornés en taille.
pub fn fiche_request(name: &str, sources: &[(Source, String)]) -> Result<String> {
    if sources.is_empty() {
        bail!("ajoutez au moins un document (CV, article…) avant de générer la fiche");
    }
    let mut out = format!(
        "Personne : {name}\n\nDocuments fournis ({}) :\n",
        sources.len()
    );
    let mut used = 0;
    for (i, (source, text)) in sources.iter().enumerate() {
        let room = MAX_SOURCES_CHARS.saturating_sub(used);
        if room < 500 {
            out.push_str(&format!(
                "\n[Les {} documents suivants n'ont pas été transmis : limite de taille atteinte.]\n",
                sources.len() - i
            ));
            break;
        }
        let excerpt: String = text.chars().take(room).collect();
        used += excerpt.chars().count();
        out.push_str(&format!(
            "\n===== Document {} : {} ({}, {}) =====\n{}\n",
            i + 1,
            source.title,
            source.kind,
            source.origin,
            excerpt.trim()
        ));
    }
    Ok(out)
}

/// Message utilisateur pour le dossier d'entretien.
pub fn dossier_request(title: &str, fiche: &str, poste: &str) -> Result<String> {
    if fiche.trim().is_empty() {
        bail!("le profil n'a pas encore de fiche : la générer d'abord");
    }
    if poste.trim().is_empty() {
        bail!("la fiche de poste est vide");
    }
    Ok(format!(
        "Entretien : {title}\n\n===== Ma fiche de profil =====\n{}\n\n===== Fiche de poste =====\n{}\n",
        fiche.trim(),
        poste.trim()
    ))
}

pub struct Generator {
    admin: AdminConfig,
    claude_command: String,
    openrouter_endpoint: String,
    english: bool,
}

/// Même consigne, pour un document en anglais. `store` reconnaît le titre de la dernière section.
fn in_language(system: &str, english: bool) -> String {
    if !english {
        return system.to_string();
    }
    system.replace(
        "en Markdown, en français",
        "en Markdown, en anglais, titres de section compris",
    ) + "\n\nTout le document est en anglais, même si ce que tu reçois est en français. S'il y a une \
         section « Ce que les documents ne disent pas », son titre est exactement : \
         ## What the documents do not say"
}

impl Generator {
    pub fn new(cfg: &Config) -> Self {
        Self {
            admin: cfg.admin.clone(),
            claude_command: cfg.llm.claude.command.clone(),
            openrouter_endpoint: cfg.llm.openrouter.endpoint.clone(),
            english: cfg.admin.interface == "en",
        }
    }

    pub async fn fiche(&self, name: &str, sources: &[(Source, String)]) -> Result<String> {
        let request = fiche_request(name, sources)?;
        self.generate(&in_language(FICHE_SYSTEM, self.english), &request)
            .await
    }

    pub async fn dossier(&self, title: &str, fiche: &str, poste: &str) -> Result<String> {
        let request = dossier_request(title, fiche, poste)?;
        self.generate(&in_language(DOSSIER_SYSTEM, self.english), &request)
            .await
    }

    async fn generate(&self, system: &str, user: &str) -> Result<String> {
        let limit = Duration::from_secs(self.admin.timeout_s);
        match tokio::time::timeout(limit, self.claude(system, user)).await {
            Ok(Ok(text)) => return Ok(text),
            Ok(Err(err)) => {
                tracing::warn!("génération par claude en échec, essai par OpenRouter : {err:#}")
            }
            Err(_) => tracing::warn!("génération par claude trop longue, essai par OpenRouter"),
        }
        tokio::time::timeout(limit, self.openrouter(system, user))
            .await
            .map_err(|_| anyhow!("la génération a dépassé {} s", self.admin.timeout_s))?
    }

    /// Appel unique au CLI `claude`, isolé de la config utilisateur comme pour l'écoute.
    async fn claude(&self, system: &str, user: &str) -> Result<String> {
        let mut command = Command::new(&self.claude_command);
        crate::llm::no_window(&mut command);
        let mut child = command
            .args([
                "-p",
                "--model",
                &self.admin.claude_model,
                "--system-prompt",
                system,
                "--tools",
                "",
                "--strict-mcp-config",
                "--setting-sources",
                "",
                "--disable-slash-commands",
                "--no-session-persistence",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("lancement de `{}`", self.claude_command))?;
        let mut stdin = child.stdin.take().context("stdin du process claude")?;
        stdin
            .write_all(user.as_bytes())
            .await
            .context("envoi des documents à claude")?;
        drop(stdin);
        let output = child
            .wait_with_output()
            .await
            .context("attente du process claude")?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !output.status.success() {
            let stderr: String = String::from_utf8_lossy(&output.stderr)
                .chars()
                .take(300)
                .collect();
            bail!(
                "claude a échoué ({}) : {} {}",
                output.status,
                text.chars().take(200).collect::<String>(),
                stderr
            );
        }
        check_output(&text)?;
        Ok(text)
    }

    async fn openrouter(&self, system: &str, user: &str) -> Result<String> {
        let key = crate::llm::openrouter::api_key()
            .with_context(|| format!("{API_KEY_VAR} absente : la renseigner dans .env"))?;
        let body = serde_json::json!({
            "model": self.admin.openrouter_model,
            "max_tokens": 3000,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user },
            ],
        });
        let response = reqwest::Client::new()
            .post(&self.openrouter_endpoint)
            .bearer_auth(key)
            .json(&body)
            .send()
            .await
            .context("openrouter : envoi de la requête")?;
        let status = response.status();
        let value: serde_json::Value = response
            .json()
            .await
            .context("openrouter : réponse illisible")?;
        if !status.is_success() {
            bail!(
                "openrouter : HTTP {status} : {}",
                value["error"]["message"].as_str().unwrap_or("erreur")
            );
        }
        let text = value["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        check_output(&text)?;
        Ok(text)
    }
}

/// Refuse une sortie vide ou qui n'est visiblement pas le document demandé.
fn check_output(text: &str) -> Result<()> {
    if text.chars().count() < 200 {
        bail!(
            "réponse trop courte pour être le document demandé : « {} »",
            text.chars().take(120).collect::<String>()
        );
    }
    if !text.contains("## ") {
        bail!("réponse sans les sections attendues");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_can_be_written_in_english() {
        for system in [FICHE_SYSTEM, DOSSIER_SYSTEM] {
            assert_eq!(in_language(system, false), system);
            assert!(!in_language(system, true).contains("Markdown, en français"));
        }
    }

    fn source(title: &str, kind: &str) -> Source {
        Source {
            id: crate::store::slugify(title),
            kind: kind.to_string(),
            title: title.to_string(),
            origin: "origine".to_string(),
            chars: 0,
        }
    }

    #[test]
    fn fiche_request_lists_every_document() {
        let sources = vec![
            (
                source("CV", "fichier"),
                "Lead développeur depuis 2019.".to_string(),
            ),
            (
                source("Pourquoi j'ai quitté les microservices", "web"),
                "Quarante services pour six.".to_string(),
            ),
        ];
        let request = fiche_request("Camille Durand", &sources).unwrap();
        assert!(request.starts_with("Personne : Camille Durand\n\nDocuments fournis (2) :"));
        assert!(request.contains(
            "===== Document 1 : CV (fichier, origine) =====\nLead développeur depuis 2019."
        ));
        assert!(request.contains(
            "===== Document 2 : Pourquoi j'ai quitté les microservices (web, origine) ====="
        ));
    }

    #[test]
    fn fiche_request_needs_a_document() {
        assert!(fiche_request("Camille", &[]).is_err());
    }

    #[test]
    fn fiche_request_stops_at_the_size_limit() {
        let big = "x".repeat(MAX_SOURCES_CHARS);
        let sources = vec![
            (source("Gros document", "fichier"), big),
            (source("Suivant", "fichier"), "jamais transmis".to_string()),
        ];
        let request = fiche_request("Camille", &sources).unwrap();
        assert!(request.contains("[Les 1 documents suivants n'ont pas été transmis"));
        assert!(!request.contains("jamais transmis"));
    }

    #[test]
    fn dossier_request_needs_both_inputs() {
        assert!(dossier_request("Lead dev", "", "poste").is_err());
        assert!(dossier_request("Lead dev", "fiche", "  ").is_err());
        let request =
            dossier_request("Lead dev", " ## Parcours ", " Encadrer 6 personnes. ").unwrap();
        assert!(request.contains("===== Ma fiche de profil =====\n## Parcours\n"));
        assert!(request.contains("===== Fiche de poste =====\nEncadrer 6 personnes.\n"));
    }

    #[test]
    fn suspicious_outputs_are_refused() {
        assert!(check_output("Failed to authenticate").is_err());
        assert!(check_output(&"sans section ".repeat(40)).is_err());
        assert!(
            check_output(&format!(
                "## En bref\n{}",
                "Développeur senior. ".repeat(20)
            ))
            .is_ok()
        );
    }
}

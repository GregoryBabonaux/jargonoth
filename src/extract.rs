//! Extraction du texte des documents fournis pour bâtir un profil : PDF, Word, page web, texte.

use std::io::{Cursor, Read};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use scraper::{Html, Selector};

/// Taille maximale gardée par document, pour que la génération reste rapide.
pub const MAX_CHARS: usize = 40_000;

/// Texte d'un fichier, d'après son extension.
pub fn from_file(name: &str, bytes: &[u8]) -> Result<String> {
    let extension = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    let text = match extension.as_str() {
        "pdf" => pdf_text(bytes)?,
        "docx" => docx_text(bytes)?,
        "html" | "htm" => html_to_text(&String::from_utf8_lossy(bytes)).1,
        "txt" | "md" | "markdown" | "text" => String::from_utf8_lossy(bytes).into_owned(),
        "doc" => bail!("format .doc non géré : enregistrer le document en .docx ou en PDF"),
        other => bail!("format .{other} non géré (PDF, Word .docx, texte, Markdown, HTML)"),
    };
    let text = clean(&text);
    if text.chars().count() < 20 {
        bail!("aucun texte lisible dans {name} (PDF scanné ?)");
    }
    Ok(text)
}

fn pdf_text(bytes: &[u8]) -> Result<String> {
    // La bibliothèque panique sur certains PDF mal formés : on le transforme en erreur.
    let owned = bytes.to_vec();
    std::panic::catch_unwind(move || pdf_extract::extract_text_from_mem(&owned))
        .map_err(|_| anyhow!("PDF illisible"))?
        .map_err(|err| anyhow!("PDF illisible : {err}"))
}

fn docx_text(bytes: &[u8]) -> Result<String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).context("fichier Word illisible")?;
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .context("fichier Word sans contenu")?
        .read_to_string(&mut xml)
        .context("lecture du contenu Word")?;
    Ok(wordml_to_text(&xml))
}

/// Texte d'un `document.xml` Word : un paragraphe par ligne, balises retirées.
fn wordml_to_text(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        out.push_str(&unescape(&rest[..open]));
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        let tag = &rest[open + 1..open + close];
        if tag.starts_with("/w:p") || tag.starts_with("w:br") || tag.starts_with("w:cr") {
            out.push('\n');
        } else if tag.starts_with("w:tab") {
            out.push(' ');
        }
        rest = &rest[open + close + 1..];
    }
    out
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Titre et texte principal d'une page web : l'article s'il est balisé, sinon le corps,
/// sans menus, en-têtes ni pieds de page.
pub fn html_to_text(html: &str) -> (String, String) {
    let document = Html::parse_document(html);
    let select = |css: &str| Selector::parse(css).expect("sélecteur valide");

    let title = document
        .select(&select("title"))
        .next()
        .map(|t| t.text().collect::<String>().trim().to_string())
        .unwrap_or_default();

    let root = ["article", "main", "[role=main]", "body"]
        .iter()
        .find_map(|css| document.select(&select(css)).next());
    let Some(root) = root else {
        return (title, String::new());
    };

    let skipped = [
        "nav", "header", "footer", "aside", "script", "style", "form", "noscript",
    ];
    let blocks = select("h1, h2, h3, h4, p, li, pre, blockquote, td");
    let mut lines: Vec<String> = Vec::new();
    for block in root.select(&blocks) {
        let inside_skipped = block
            .ancestors()
            .filter_map(scraper::ElementRef::wrap)
            .any(|a| skipped.contains(&a.value().name()));
        // Un bloc contenu dans un autre bloc retenu serait compté deux fois.
        let nested = block
            .ancestors()
            .filter_map(scraper::ElementRef::wrap)
            .take_while(|a| a.id() != root.id())
            .any(|a| matches!(a.value().name(), "p" | "li" | "blockquote" | "td" | "pre"));
        if inside_skipped || nested {
            continue;
        }
        let text = block.text().collect::<Vec<_>>().join(" ");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            continue;
        }
        let name = block.value().name();
        lines.push(if name.starts_with('h') {
            format!("\n## {text}")
        } else if name == "li" {
            format!("- {text}")
        } else {
            text
        });
    }
    (title, lines.join("\n"))
}

/// Télécharge une page web et en extrait le titre et le texte principal.
pub async fn from_url(url: &str) -> Result<(String, String)> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        bail!("adresse invalide : elle doit commencer par https:// ou http://");
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("jargonoth (import de profil)")
        .build()
        .context("création du client HTTP")?;
    let response = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("téléchargement de {url}"))?;
    let status = response.status();
    if !status.is_success() {
        bail!("{url} a répondu HTTP {status}");
    }
    let html = response.text().await.context("lecture de la page")?;
    let (title, text) = html_to_text(&html);
    let text = clean(&text);
    if text.chars().count() < 200 {
        bail!("presque aucun texte trouvé sur {url} (page générée par JavaScript ?)");
    }
    let title = if title.is_empty() {
        url.to_string()
    } else {
        title
    };
    Ok((title, text))
}

/// Espaces et lignes vides resserrés, longueur bornée.
pub fn clean(text: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in text.lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(&line);
        out.push('\n');
    }
    let out = out.trim().to_string();
    if out.chars().count() > MAX_CHARS {
        let mut cut: String = out.chars().take(MAX_CHARS).collect();
        cut.push_str("\n[…document tronqué]");
        return cut;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn plain_text_and_markdown_pass_through() {
        let text = from_file(
            "cv.md",
            "# CV\n\n\n\nDéveloppeur   senior depuis 2016.\n".as_bytes(),
        )
        .unwrap();
        assert_eq!(text, "# CV\n\nDéveloppeur senior depuis 2016.");
    }

    #[test]
    fn unknown_or_empty_files_are_rejected() {
        assert!(from_file("photo.png", b"....").is_err());
        assert!(from_file("ancien.doc", b"....").is_err());
        assert!(from_file("vide.txt", b"   \n").is_err());
        assert!(from_file("casse.pdf", b"pas un pdf").is_err());
        assert!(from_file("casse.docx", b"pas un zip").is_err());
    }

    #[test]
    fn word_paragraphs_become_lines() {
        let xml = r#"<w:document><w:body><w:p><w:r><w:t>Lead développeur</w:t></w:r><w:r><w:tab/><w:t>2019 &amp; 2024</w:t></w:r></w:p><w:p><w:r><w:t xml:space="preserve">Équipe de 6</w:t></w:r></w:p></w:body></w:document>"#;
        assert_eq!(
            clean(&wordml_to_text(xml)),
            "Lead développeur 2019 & 2024\nÉquipe de 6"
        );
    }

    #[test]
    fn docx_file_is_read_through_the_zip() {
        let mut buffer = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut buffer);
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file("word/document.xml", options).unwrap();
            writer
                .write_all(b"<w:document><w:body><w:p><w:r><w:t>Neuf ans d'experience en developpement web.</w:t></w:r></w:p></w:body></w:document>")
                .unwrap();
            writer.finish().unwrap();
        }
        let text = from_file("CV.DOCX", buffer.get_ref()).unwrap();
        assert_eq!(text, "Neuf ans d'experience en developpement web.");
    }

    #[test]
    fn html_keeps_the_article_and_drops_the_chrome() {
        let html = r#"<html><head><title>Mon article | Blog</title><style>p{}</style></head><body>
            <nav><ul><li>Accueil</li><li>Contact</li></ul></nav>
            <article><h1>Pourquoi j'ai quitté les microservices</h1>
              <p>Nous avions <strong>quarante</strong> services pour six développeurs.</p>
              <ul><li><p>Déploiements lents</p></li><li>Débogage pénible</li></ul>
              <script>track()</script>
            </article>
            <footer><p>Mentions légales</p></footer></body></html>"#;
        let (title, text) = html_to_text(html);
        assert_eq!(title, "Mon article | Blog");
        assert_eq!(
            clean(&text),
            "## Pourquoi j'ai quitté les microservices\nNous avions quarante services pour six développeurs.\n- Déploiements lents\n- Débogage pénible"
        );
    }

    #[test]
    fn html_without_article_falls_back_to_the_body() {
        let (_, text) = html_to_text(
            "<html><body><header><p>Logo</p></header><p>Contenu utile.</p></body></html>",
        );
        assert_eq!(clean(&text), "Contenu utile.");
    }

    #[test]
    fn long_documents_are_truncated() {
        let long = "mot ".repeat(MAX_CHARS);
        let cleaned = clean(&long);
        assert!(cleaned.ends_with("[…document tronqué]"));
        assert!(cleaned.chars().count() <= MAX_CHARS + 30);
    }
}

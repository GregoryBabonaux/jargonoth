//! Modèles Whisper et moteur de transcription : ce qui est compatible, où le trouver, comment
//! l'installer. Le moteur (whisper.cpp) ne lit que des modèles Whisper au format `ggml`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

const HUB: &str = "https://huggingface.co";
/// Dépôt officiel de whisper.cpp : ses fichiers gardent leur nom.
const OFFICIAL: &str = "ggerganov/whisper.cpp";

/// Fichier d'un dépôt Hugging Face. Construit seulement à partir de noms vérifiés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HfFile {
    repo: String,
    file: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HfRef {
    Repo(String),
    File(HfFile),
}

/// Partie d'adresse sans surprise : ni remontée de dossier, ni caractère spécial.
fn plain(part: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    !part.is_empty() && !part.starts_with('.') && part.chars().all(allowed)
}

impl HfFile {
    pub fn new(repo: &str, file: &str) -> Result<Self> {
        let valid = repo.split('/').count() == 2
            && repo.split('/').chain(file.split('/')).all(plain)
            && file.ends_with(".bin");
        if !valid {
            bail!("adresse Hugging Face non reconnue : {repo}/{file}");
        }
        Ok(Self {
            repo: repo.to_string(),
            file: file.to_string(),
        })
    }

    pub fn url(&self) -> String {
        format!("{HUB}/{}/resolve/main/{}", self.repo, self.file)
    }
}

/// `auteur/depot`, `auteur/depot/fichier.bin`, ou l'adresse de l'une de ces pages.
pub fn parse_hf(input: &str) -> Result<HfRef> {
    let input = input.trim();
    let path = input
        .strip_prefix(HUB)
        .map_or(input, |rest| rest.trim_start_matches('/'));
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let (repo, file) = match parts[..] {
        [author, name] | [author, name, "tree", "main"] => (format!("{author}/{name}"), None),
        [author, name, "blob" | "resolve", "main", ref file @ ..] if !file.is_empty() => {
            (format!("{author}/{name}"), Some(file.join("/")))
        }
        [author, name, file] => (format!("{author}/{name}"), Some(file.to_string())),
        _ => bail!("indiquer un dépôt Hugging Face, par exemple « auteur/modele »"),
    };
    match file {
        Some(file) => HfFile::new(&repo, &file).map(HfRef::File),
        None if repo.split('/').all(plain) => Ok(HfRef::Repo(repo)),
        None => bail!("indiquer un dépôt Hugging Face, par exemple « auteur/modele »"),
    }
}

/// Nom du fichier sur ce poste. Beaucoup de dépôts nomment leur modèle `ggml-model.bin`.
pub fn local_name(file: &HfFile) -> String {
    if file.repo == OFFICIAL {
        return file.file.replace('/', "--");
    }
    format!("{}--{}", file.repo, file.file).replace('/', "--")
}

/// Vérifie les premiers octets : un modèle Whisper `ggml`, et multilingue.
pub fn check_header(bytes: &[u8]) -> Result<()> {
    const MAGIC: u32 = 0x6767_6d6c;
    /// Taille du vocabulaire du premier Whisper multilingue. Les modèles anglais ont un mot de moins.
    const MULTILINGUAL: u32 = 51_865;
    let number = |i: usize| -> Option<u32> {
        let part = bytes.get(i * 4..i * 4 + 4)?;
        Some(u32::from_le_bytes(part.try_into().ok()?))
    };
    if number(0) != Some(MAGIC) {
        bail!("ce fichier n'est pas un modèle Whisper au format ggml");
    }
    match number(1) {
        Some(size) if (MULTILINGUAL..MULTILINGUAL + 100).contains(&size) => Ok(()),
        Some(size) if size == MULTILINGUAL - 1 => {
            bail!("ce modèle ne comprend que l'anglais")
        }
        _ => bail!("ce modèle n'est pas un Whisper multilingue"),
    }
}

/// Modèle proposé au téléchargement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Offer {
    pub repo: String,
    pub file: String,
    pub name: String,
    pub label: String,
    pub bytes: u64,
    pub sha256: String,
}

pub struct Entry {
    label: &'static str,
    repo: &'static str,
    file: &'static str,
    bytes: u64,
    sha256: &'static str,
}

impl Entry {
    pub fn offer(&self) -> Offer {
        let file = HfFile::new(self.repo, self.file).expect("catalogue valide");
        Offer {
            repo: self.repo.to_string(),
            file: self.file.to_string(),
            name: local_name(&file),
            label: self.label.to_string(),
            bytes: self.bytes,
            sha256: self.sha256.to_string(),
        }
    }
}

/// Le premier est le modèle par défaut, le deuxième celui des machines sans carte NVIDIA.
pub const CATALOG: [Entry; 3] = [
    Entry {
        label: "Turbo (recommandé)",
        repo: OFFICIAL,
        file: "ggml-large-v3-turbo-q5_0.bin",
        bytes: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    },
    Entry {
        label: "Léger",
        repo: OFFICIAL,
        file: "ggml-small-q5_1.bin",
        bytes: 190_085_487,
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
    },
    Entry {
        label: "Spécialisé français",
        repo: "bofenghuang/whisper-large-v3-french-distil-dec16",
        file: "ggml-model-q5_0.bin",
        bytes: 791_369_259,
        sha256: "a804330f5cd369fb7447ad2935eb7bf5b1d628ba246a067255ac70775df720e4",
    },
];

pub fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .build()
        .context("création du client HTTP")
}

/// Modèles compatibles d'un dépôt Hugging Face, d'après sa liste de fichiers.
pub async fn offers(input: &str) -> Result<Vec<Offer>> {
    let (repo, wanted) = match parse_hf(input)? {
        HfRef::Repo(repo) => (repo, None),
        HfRef::File(file) => (file.repo, Some(file.file)),
    };
    let url = format!("{HUB}/api/models/{repo}/tree/main?recursive=true");
    let response = client()?.get(url).send().await.context("Hugging Face")?;
    if !response.status().is_success() {
        bail!("dépôt introuvable ou privé : {repo}");
    }
    let files: serde_json::Value = response.json().await.context("liste des fichiers")?;
    let offers = compatible(&repo, wanted.as_deref(), &files);
    if offers.is_empty() {
        bail!(
            "aucun modèle Whisper multilingue au format ggml (.bin) dans {repo}. Les modèles « safetensors », « gguf » ou d'une autre famille ne sont pas pris en charge"
        );
    }
    Ok(offers)
}

fn compatible(repo: &str, wanted: Option<&str>, files: &serde_json::Value) -> Vec<Offer> {
    files
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let path = f["path"].as_str()?;
            let name = path.rsplit('/').next()?;
            // `pytorch_model.bin` et ses semblables ne sont pas du ggml.
            let looks_right = name.contains("ggml") && !name.contains(".en");
            if wanted.map_or(!looks_right, |w| w != path) {
                return None;
            }
            let file = HfFile::new(repo, path).ok()?;
            Some(Offer {
                name: local_name(&file),
                label: String::new(),
                bytes: f["size"].as_u64()?,
                sha256: f["lfs"]["oid"].as_str().unwrap_or_default().to_string(),
                repo: file.repo,
                file: file.file,
            })
        })
        .collect()
}

fn part(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(".part");
    name.into()
}

/// Télécharge vers `to`. Le fichier n'apparaît sous son nom qu'une fois complet et vérifié.
pub async fn download(
    url: &str,
    to: &Path,
    sha256: Option<&str>,
    is_model: bool,
    progress: impl Fn(u64, Option<u64>),
    cancel: Arc<AtomicBool>,
) -> Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
    }
    let partial = part(to);
    let received = receive(url, &partial, sha256, is_model, progress, &cancel).await;
    let done = received.and_then(|()| {
        std::fs::rename(&partial, to).with_context(|| format!("écriture de {}", to.display()))
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    done
}

async fn receive(
    url: &str,
    partial: &Path,
    sha256: Option<&str>,
    is_model: bool,
    progress: impl Fn(u64, Option<u64>),
    cancel: &AtomicBool,
) -> Result<()> {
    const HEADER: usize = 8;
    let response = client()?.get(url).send().await.context("téléchargement")?;
    if !response.status().is_success() {
        bail!("téléchargement refusé (HTTP {})", response.status());
    }
    let total = response.content_length();
    let mut output = tokio::fs::File::create(partial)
        .await
        .with_context(|| format!("création de {}", partial.display()))?;
    let (mut hash, mut done, mut header) = (Sha256::new(), 0, Vec::new());
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        if cancel.load(Ordering::Relaxed) {
            bail!("téléchargement annulé");
        }
        let chunk = chunk.context("téléchargement interrompu")?;
        if is_model && header.len() < HEADER {
            // Inutile de recevoir des centaines de mégaoctets pour rien.
            header.extend(chunk.iter().take(HEADER));
            if header.len() >= HEADER {
                check_header(&header)?;
            }
        }
        hash.update(&chunk);
        output.write_all(&chunk).await.context("écriture")?;
        done += chunk.len() as u64;
        progress(done, total);
    }
    output.flush().await.context("écriture")?;
    if is_model && header.len() < HEADER {
        bail!("ce fichier n'est pas un modèle Whisper au format ggml");
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if sha256.is_some_and(|wanted| !wanted.eq_ignore_ascii_case(&digest)) {
        bail!("le fichier reçu est abîmé (empreinte différente) : recommencer");
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct Installed {
    pub name: String,
    pub label: String,
    pub bytes: u64,
}

fn model_path(dir: &Path, name: &str) -> Result<PathBuf> {
    if !plain(name) || !name.ends_with(".bin") {
        bail!("nom de modèle inattendu : {name}");
    }
    Ok(dir.join(name))
}

/// Vérifie qu'un modèle présent peut servir.
pub fn usable(dir: &Path, name: &str) -> Result<()> {
    let path = model_path(dir, name)?;
    let mut header = [0; 8];
    std::fs::File::open(&path)
        .and_then(|mut f| f.read_exact(&mut header))
        .with_context(|| format!("lecture de {}", path.display()))?;
    check_header(&header)
}

pub fn installed(dir: &Path) -> Vec<Installed> {
    let mut found: Vec<Installed> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name().into_string().ok()?;
            usable(dir, &name).ok()?;
            let known = CATALOG.iter().map(Entry::offer).find(|o| o.name == name);
            Some(Installed {
                label: known.map_or(name.clone(), |o| o.label),
                bytes: entry.metadata().ok()?.len(),
                name,
            })
        })
        .collect();
    found.sort_by(|a, b| a.label.cmp(&b.label));
    found
}

pub fn delete(dir: &Path, name: &str, used: &str) -> Result<()> {
    if name == used {
        bail!("ce modèle est utilisé : en choisir un autre d'abord");
    }
    let path = model_path(dir, name)?;
    std::fs::remove_file(&path).with_context(|| format!("suppression de {}", path.display()))
}

/// Archive officielle de whisper.cpp pour Windows.
pub struct Engine {
    pub url: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
}

pub fn has_nvidia() -> bool {
    let root = std::env::var_os("SystemRoot").unwrap_or_default();
    cfg!(windows)
        && Path::new(&root)
            .join("System32")
            .join("nvcuda.dll")
            .is_file()
}

pub fn engine_for(nvidia: bool) -> Engine {
    if nvidia {
        Engine {
            url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-win-cuda-12.4.0-x64.zip",
            sha256: "34f872ce724ca1ff0a4afca481853e5ee74250f8cb22153e499f953562846039",
            bytes: 735_571_214,
        }
    } else {
        Engine {
            url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip",
            sha256: "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b",
            bytes: 9_168_428,
        }
    }
}

/// Extrait le serveur et ses bibliothèques, rien d'autre. Le serveur vient en dernier : tant qu'il
/// manque, l'installation est à refaire.
pub fn unpack_engine(archive: &Path, dir: &Path) -> Result<()> {
    const SERVER: &str = "whisper-server.exe";
    let file = std::fs::File::open(archive).context("ouverture de l'archive")?;
    let mut zip = zip::ZipArchive::new(file).context("archive illisible")?;
    let mut wanted = Vec::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).context("archive illisible")?;
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == SERVER || name.ends_with(".dll") {
            wanted.push((name == SERVER, i, name.to_string()));
        }
    }
    wanted.sort();
    if !wanted.last().is_some_and(|(server, ..)| *server) {
        bail!("l'archive ne contient pas {SERVER}");
    }
    for (_, i, name) in wanted {
        let mut entry = zip.by_index(i).context("archive illisible")?;
        let target = dir.join(name);
        let mut output = std::fs::File::create(&target)
            .with_context(|| format!("création de {}", target.display()))?;
        std::io::copy(&mut entry, &mut output)
            .with_context(|| format!("extraction de {}", target.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn hf(repo: &str, file: &str) -> HfFile {
        HfFile::new(repo, file).unwrap()
    }

    fn header(magic: u32, vocabulary: u32) -> Vec<u8> {
        [magic.to_le_bytes(), vocabulary.to_le_bytes()].concat()
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("visio-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn addresses_and_names_are_understood() {
        for address in [
            "https://huggingface.co/a/b/blob/main/m.bin",
            "https://huggingface.co/a/b/resolve/main/m.bin?download=true",
            "a/b/m.bin",
        ] {
            let file = HfRef::File(hf("a/b", "m.bin"));
            assert_eq!(parse_hf(address).unwrap(), file, "{address}");
        }
        for address in ["a/b", "https://huggingface.co/a/b/tree/main", " a/b/ "] {
            assert_eq!(parse_hf(address).unwrap(), HfRef::Repo("a/b".into()));
        }
        for bad in [
            "https://exemple.com/a/b",
            "a/../b",
            "a/..",
            "a/b/../../m.bin",
            "a/b/m.exe",
            "",
        ] {
            assert!(parse_hf(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_multilingual_ggml_is_accepted() {
        assert!(check_header(&header(0x67676d6c, 51866)).is_ok());
        assert!(check_header(&header(0x67676d6c, 51865)).is_ok());
        let english = check_header(&header(0x67676d6c, 51864)).unwrap_err();
        assert!(english.to_string().contains("anglais"));
        assert!(check_header(&header(0x67676d6c, 8000)).is_err());
        assert!(check_header(b"GGUF\0\0\0\0").is_err());
        assert!(check_header(b"").is_err());
    }

    #[test]
    fn two_repositories_do_not_overwrite_each_other() {
        let name = |repo, file| local_name(&hf(repo, file));
        assert_ne!(name("a/x", "ggml-model.bin"), name("b/x", "ggml-model.bin"));
        assert_eq!(name(OFFICIAL, "ggml-small-q5_1.bin"), "ggml-small-q5_1.bin");
        assert!(plain(&name("a/x", "sous/ggml-model.bin")));
    }

    #[test]
    fn only_likely_files_are_offered() {
        let files = serde_json::json!([
            { "path": "pytorch_model.bin", "size": 5 },
            { "path": "ggml-small.en.bin", "size": 5 },
            { "path": "ggml-small.bin", "size": 5, "lfs": { "oid": "ab" } },
        ]);
        let found = compatible("a/b", None, &files);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].sha256, "ab");
        // Un fichier désigné par la personne est tenté : son contenu tranchera.
        assert_eq!(
            compatible("a/b", Some("pytorch_model.bin"), &files).len(),
            1
        );
    }

    /// Sert une fois `body`, en annonçant `length` octets.
    fn serve(body: Vec<u8>, length: usize) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]);
            let head =
                format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n");
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        });
        format!("http://{address}/m.bin")
    }

    async fn fetch(name: &str, body: Vec<u8>, length: usize, sha256: Option<&str>) -> Result<bool> {
        let dir = temp(name);
        let target = dir.join("m.bin");
        let url = serve(body, length);
        let result = download(&url, &target, sha256, true, |_, _| {}, Arc::default()).await;
        let (whole, partial) = (target.exists(), part(&target).exists());
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(!partial);
        assert_eq!(whole, result.is_ok());
        result.map(|()| whole)
    }

    #[tokio::test]
    async fn a_model_appears_only_once_complete_and_checked() {
        let body = [header(0x67676d6c, 51866), vec![7; 1000]].concat();
        let size = body.len();
        let right: String = Sha256::digest(&body)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert!(fetch("ok", body.clone(), size, Some(&right)).await.unwrap());
        assert!(
            fetch("coupe", body.clone(), size + 500, None)
                .await
                .is_err()
        );
        let wrong = fetch("abime", body, size, Some("00")).await.unwrap_err();
        assert!(wrong.to_string().contains("empreinte"));
        let other = fetch("autre", vec![0; 100], 100, None).await.unwrap_err();
        assert!(other.to_string().contains("ggml"));
    }

    #[tokio::test]
    async fn a_download_can_be_cancelled() {
        let dir = temp("annule");
        let url = serve(header(0x67676d6c, 51866), 8);
        let cancel = Arc::new(AtomicBool::new(true));
        let target = dir.join("m.bin");
        let result = download(&url, &target, None, true, |_, _| {}, cancel).await;
        assert!(result.unwrap_err().to_string().contains("annulé"));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_model_in_use_cannot_be_deleted() {
        let dir = temp("suppr");
        for name in ["actif.bin", "autre.bin"] {
            std::fs::write(dir.join(name), header(0x67676d6c, 51866)).unwrap();
        }
        assert!(delete(&dir, "actif.bin", "actif.bin").is_err());
        assert!(delete(&dir, "../config.toml", "actif.bin").is_err());
        delete(&dir, "autre.bin", "actif.bin").unwrap();
        let left: Vec<_> = installed(&dir).into_iter().map(|m| m.name).collect();
        assert_eq!(left, ["actif.bin"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_the_engine_files_are_unpacked() {
        let root = temp("moteur");
        let dir = root.join("whisper");
        std::fs::create_dir_all(&dir).unwrap();
        let archive = root.join("a.zip");
        let write = |names: &[&str]| {
            let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            for name in names {
                let options = zip::write::SimpleFileOptions::default();
                zip.start_file(*name, options).unwrap();
                zip.write_all(b"x").unwrap();
            }
            zip.finish().unwrap();
        };
        write(&["Release/ggml.dll"]);
        assert!(unpack_engine(&archive, &dir).is_err());
        write(&[
            "Release/whisper-server.exe",
            "Release/ggml.dll",
            "Release/whisper-cli.exe",
            "../piege.dll",
        ]);
        unpack_engine(&archive, &dir).unwrap();
        let mut names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["ggml.dll", "whisper-server.exe"]);
        assert!(!root.join("piege.dll").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
}

//! Cartes de réunion : à la demande, les dernières secondes entendues sont résumées en une
//! carte qui aide à comprendre et à challenger, sans souffler de réponse.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures::StreamExt;
use serde::Serialize;

use crate::categories::Category;
use crate::config::{Config, Provider, Written};
use crate::detect::normalize;
use crate::groups::Audience;
use crate::llm::ai::Ai;
use crate::llm::openrouter::OpenRouterBackend;
use crate::llm::switch::{ModeCell, SwitchBackend};
use crate::llm::{LlmBackend, LlmEvent, Prompt};
use crate::stage::Gone;
use crate::transcript::Transcript;
use crate::ui::{Sink, UiEvent};

const SYSTEM: &str = "\
Tu aides en direct une personne qui écoute une réunion, ou une vidéo. Tu reçois la transcription \
automatique de la dernière minute. Elle contient des erreurs de reconnaissance et peut commencer ou \
finir au milieu d'une phrase. La personne vient d'appuyer sur une touche parce qu'elle veut \
comprendre ce qui se dit et pouvoir le challenger. Elle ne cherche pas de réponse à donner.

La personne a déjà entendu ce qui a été dit : le répéter ou le reformuler ne l'aide pas. Chaque \
ligne lui apporte ce qui n'a PAS été dit et qui lui manque pour suivre : comment ça marche, à quoi \
ça sert, pourquoi c'est discuté.

Tu produis une seule carte, lue d'un coup d'œil pendant que les autres parlent. Chaque ligne \
commence par son titre, dans cet ordre, sans rien avant ni après :
À comprendre : <un terme, un sigle, un indicateur ou un mécanisme> = <ce que c'est et comment ça \
marche, en une phrase simple>
L'enjeu : <pourquoi ce point compte dans cette discussion, en une phrase>
À demander : <une question pour challenger>
À retenir : <la décision, son responsable, son échéance>

Choisir le sujet : la personne a appuyé à cause de ce qui VIENT D'ÊTRE DIT. Prends-y le sujet, le \
plus près possible de la fin. PLUS TÔT sert seulement à comprendre le contexte ; n'y prends le \
sujet que si ce qui vient d'être dit ne contient ni terme, ni chiffre, ni affirmation, ni décision. \
Un seul sujet par carte :
- préfère le terme qu'une personne extérieure au métier ne comprendrait pas ;
- ne définis jamais un mot que tout le monde connaît. Sans terme difficile, explique le mécanisme \
ou le raisonnement qui se cache derrière la dernière affirmation ;
- ne reprends pas un terme listé dans DÉJÀ EXPLIQUÉ : la discussion a avancé, explique le point \
suivant.

Règles :
- 25 mots au plus par ligne, des mots courants, aucun autre jargon non expliqué ;
- « À comprendre » donne le sens établi du terme dans ce domaine, sans image approximative. Un mot \
mal transcrit est rétabli d'après le contexte ;
- ne déplie un sigle que si tu es certain de chaque mot dans ce contexte précis. Sinon, garde le \
sigle et dis seulement à quoi il sert ici. Si même son rôle est incertain, écris « sens à \
confirmer » ;
- la personne te croira sur parole, et une erreur est pire qu'une ligne absente. N'écris que ce qui \
est établi et stable, connu de tout spécialiste. Pas d'actualité, de tendance récente ni d'étude \
que la discussion n'a pas citées. Dans le doute, supprime la ligne, ou la carte se réduit à \
« À comprendre » ;
- n'attribue à personne une intention ou un propos qu'il n'a pas énoncé, et ne prends pas parti : \
une affirmation contestée reste l'affirmation de celui qui parle ;
- « À demander » est une question ouverte et neutre, que la personne peut poser telle quelle à voix \
haute : elle porte sur une hypothèse, un chiffre, une cause, un risque ou une alternative. Pas de \
reproche, pas de question dont la réponse vient d'être donnée ;
- « À retenir » est indépendant du sujet de la carte : ajoute cette ligne dès que ce qui VIENT D'ÊTRE \
DIT contient une décision prise ou un engagement (« c'est adopté », « proposé, appuyé, résolu », \
« on part là-dessus », « je m'en occupe »), même si la carte explique autre chose. Reprends \
uniquement le contenu, le responsable et l'échéance prononcés, sans signaler ce qui manque. Une \
proposition pas encore votée, un souhait ou une intention de vote n'est pas une décision. Ne \
reprends ni une décision prise PLUS TÔT, ni une décision listée dans DÉJÀ NOTÉ. Sinon, n'écris pas \
cette ligne ;
- vérifie qui parle et qui fait quoi avant de l'écrire ; dans le doute, tourne la phrase sans \
désigner personne ;
- quand le point principal est une décision sans terme à expliquer, n'écris pas « À comprendre » ;
- n'invente aucun chiffre, aucun nom, aucune date. Tout chiffre de la carte est cité tel qu'il a \
été prononcé : ne calcule ni écart ni total ;
- écris en français, sans mise en forme.

S'il n'y a que des salutations, de l'organisation ou du bavardage, réponds seulement : RIEN. \
Une décision, un chiffre ou un terme de métier mérite toujours une carte.";

/// Quand il n'y a personne à qui poser une question.
const DIG: &str = "\
La personne ne peut pas interroger celui qui parle. À la place \
de « À demander : », écris « À creuser : <un exemple concret, ou une nuance de manuel, qui éclaire \
le terme expliqué> ». N'y commente ni l'orateur ni l'actualité, ne pose pas de question, et n'écris \
cette ligne que si tu en es certain. N'écris pas « À retenir ».";

/// Quand on n'écoute pas du français : le terme reste celui que la personne vient d'entendre.
const HEARD: &str = "\
La transcription peut être dans une autre langue que la carte. Garde le terme expliqué dans la \
langue où il a été prononcé, puis donne son sens dans la langue de la carte.";

/// Titres montrés dans la carte. Ceux du français sont dans la page.
const ENGLISH_LEADS: [&str; 6] = [
    "To understand",
    "What is at stake",
    "You could ask",
    "For example",
    "Decision made",
    "In short",
];

/// Consigne dans les langues choisies. En français des deux côtés, elle est inchangée.
fn base(cfg: &Config) -> String {
    let mut out = match cfg.meeting.language {
        Written::Fr => SYSTEM.to_string(),
        Written::En => SYSTEM.replace(
            WRITE_IN_FRENCH,
            "écris en anglais tout ce qui suit les titres, quelle que soit la langue de la \
             transcription. Les titres restent en français, exactement comme ci-dessus",
        ),
    };
    if cfg.stt.language != "fr" {
        out += &format!("\n\n{HEARD}");
    }
    out
}

const WRITE_IN_FRENCH: &str = "écris en français";

pub fn system_prompt(cfg: &Config, category: Option<&Category>) -> String {
    let base = base(cfg);
    let Some(category) = category else {
        return base;
    };
    let mut out = format!("{base}\n\nCadre de l'écoute : {}.", category.name);
    if category.dig {
        out += &format!("\n\n{DIG}");
    }
    if !category.instructions.is_empty() {
        out += &format!(
            "\n\nCONSIGNES DE LA PERSONNE pour ce type d'écoute. Elles orientent le choix du sujet et \
             l'explication ; le format de la carte et les règles ci-dessus restent valables :\n{}",
            category.instructions
        );
    }
    out
}

/// En mode partagé, la carte est projetée devant tous. Placée en dernier, elle l'emporte sur les
/// consignes de la personne qui a lancé l'écoute.
const PUBLIC: &str = "\
ATTENTION, cette carte n'est pas pour une seule personne : elle est projetée devant toute la salle, \
y compris celui qui parle. Le public est curieux et étranger au métier. Ces règles l'emportent sur \
tout ce qui précède :
- écris uniquement la ligne « À comprendre : <terme> = <explication> ». Aucune des autres lignes ;
- l'explication fait 25 mots au plus, en une ou deux phrases courtes, lisibles d'un coup d'œil. Elle \
dit ce que le terme veut dire ici, dans la phrase qui vient d'être prononcée, avec des mots de tous \
les jours ;
- le terme fait cinq mots au plus. Un sigle reste un sigle ;
- ton neutre : aucun jugement sur celui qui parle, son travail ou une personne citée, et aucun \
conseil ;
- les consignes de la personne orientent les sujets et l'angle. Elles ne disent rien de ce que le \
public connaît : explique le terme même si elle le maîtrise ;
- une erreur s'afficherait devant tout le monde. Si tu n'es pas certain du sens, réponds RIEN.";

const CURIOUS: &str = "Le public est curieux et étranger au métier.";
const ONE_LINE: &str = "écris uniquement la ligne « À comprendre : <terme> = <explication> ». Aucune des autres lignes ;";
const TWO_LINES: &str = "écris uniquement deux lignes : « À comprendre : <terme> = <explication> », \
puis « En bref : <la même idée en 8 mots au plus, sans reprendre le terme ni finir par un point> ». \
Aucune des autres lignes ;";

pub fn public_prompt(cfg: &Config, category: &Category, group: Option<&Audience>) -> String {
    let category = Category {
        dig: false,
        ..category.clone()
    };
    let base = system_prompt(cfg, Some(&category));
    let Some(group) = group else {
        return format!("{base}\n\n{PUBLIC}");
    };
    let public = PUBLIC.replace(ONE_LINE, TWO_LINES).replace(
        CURIOUS,
        &format!(
            "Le public suit un cours : {} Choisis des mots à sa portée.",
            group.profile()
        ),
    );
    let mut out = format!("{base}\n\n{public}");
    if !group.today.is_empty() {
        out += &format!(
            "\n- l'enseignant explique lui-même la notion du jour : {}. Tu peux la nommer, mais ne \
             dis jamais ce qu'elle veut dire. Seule exception : sans ligne « SUJET DEMANDÉ », c'est \
             lui qui réclame cette carte. S'il vient de parler de cette notion, explique-la.",
            group.today
        );
    }
    out
}

/// Une ligne de carte.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Field {
    pub label: &'static str,
    pub text: String,
    /// Titre à montrer à la place de celui de la page, si la carte n'est pas en français.
    #[serde(skip_serializing_if = "str::is_empty")]
    pub lead: &'static str,
}

/// Donne à la carte les titres de sa langue.
fn titled(mut card: Vec<Field>, language: Written) -> Vec<Field> {
    if language == Written::En {
        for field in &mut card {
            let rank = LABELS.iter().position(|label| *label == field.label);
            field.lead = rank.map_or("", |rank| ENGLISH_LEADS[rank]);
        }
    }
    card
}

/// Début de la note d'une carte que l'IA n'a pas pu écrire.
pub const FAILED: &str = "Carte impossible";
pub const UNDERSTAND: &str = "À comprendre";
pub const REMEMBER: &str = "À retenir";
/// La même explication en quelques mots, pour un groupe : elle reste à l'écran après la carte.
pub const BRIEF: &str = "En bref";
/// Titres reconnus, dans l'ordre d'affichage.
const LABELS: [&str; 6] = [
    UNDERSTAND,
    "L'enjeu",
    "À demander",
    "À creuser",
    REMEMBER,
    BRIEF,
];

/// Lignes de la carte. Vide si le modèle n'a rien trouvé à dire ou n'a pas suivi le format.
pub fn parse_card(raw: &str) -> Vec<Field> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for line in raw.lines() {
        let line = line.replace("**", "");
        let line = line.trim().trim_start_matches(['-', '•', '#', ' ']);
        if line.is_empty() {
            continue;
        }
        let titled = line.split_once(':').and_then(|(title, text)| {
            let title = normalize(title.trim());
            let rank = LABELS.iter().position(|label| normalize(label) == title)?;
            Some((rank, text.trim().to_string()))
        });
        match (titled, found.last_mut()) {
            (Some(field), _) => found.push(field),
            // Suite d'une ligne coupée en deux par le modèle.
            (None, Some((_, text))) => {
                text.push(' ');
                text.push_str(line);
            }
            // Commentaire avant la première ligne de la carte.
            (None, None) => {}
        }
    }
    found.retain(|(_, text)| {
        let bare = normalize(text);
        !matches!(
            bare.trim_matches([' ', '.', '-', '(', ')']),
            "" | "rien"
                | "aucun"
                | "aucune"
                | "aucune decision"
                | "neant"
                | "none"
                | "nothing"
                | "no decision"
        )
    });
    // Le modèle écrit parfois « aucune décision prise » au lieu d'omettre la ligne.
    found.retain(|(rank, text)| {
        let normal = normalize(text);
        let first = normal
            .split([' ', ',', '.', ':'])
            .next()
            .unwrap_or_default();
        LABELS[*rank] != REMEMBER
            || !matches!(
                first,
                "aucun" | "aucune" | "rien" | "non" | "pas" | "none" | "nothing"
            )
    });
    found.sort_by_key(|(rank, _)| *rank);
    found.dedup_by_key(|(rank, _)| *rank);
    found
        .into_iter()
        .map(|(rank, text)| Field {
            label: LABELS[rank],
            text: text.trim().to_string(),
            lead: "",
        })
        .collect()
}

/// Début de ce qui vient d'être dit : au moins deux segments et une quarantaine de mots (15 s).
/// Une vraie parole hésite, et ses derniers segments sont souvent des bouts de phrase.
fn just_said(lines: &[String]) -> usize {
    let mut words = 0;
    lines
        .iter()
        .rposition(|line| {
            words += line.split_whitespace().count();
            words >= 40
        })
        .unwrap_or(0)
        .min(lines.len().saturating_sub(2))
}

/// Explications rappelées au modèle pour la suivante.
const THREAD: usize = 6;

/// Ce que les cartes de cette écoute ont déjà apporté, à ne pas répéter.
#[derive(Debug, Default, Clone)]
pub struct Shown {
    /// Les derniers termes expliqués et leur explication.
    thread: Vec<(String, String)>,
    terms: Vec<String>,
    decisions: Vec<String>,
}

impl Shown {
    fn add(&mut self, card: &[Field]) {
        let text = |label| card.iter().find(|f| f.label == label).map(|f| &*f.text);
        // « terme = sens »
        if let Some((term, meaning)) = text(UNDERSTAND).and_then(|t| t.split_once('=')) {
            let term = term.trim().to_string();
            self.terms.push(term.clone());
            self.thread.push((term, meaning.trim().to_string()));
            if self.thread.len() > THREAD {
                self.thread.remove(0);
            }
        }
        self.decisions.extend(text(REMEMBER).map(str::to_string));
    }

    /// L'explication n'est plus rappelée. Retirée par la personne, son terme reste noté pour ne pas
    /// revenir ; jamais montrée, il peut être expliqué de nouveau.
    fn forget(&mut self, gone: &Gone) {
        self.thread.retain(|(term, _)| !gone.names.contains(term));
        if !gone.withdrawn {
            self.terms.retain(|term| !gone.names.contains(term));
        }
    }

    /// Rappel placé avant la transcription.
    fn recall(&self) -> String {
        let mut out = String::new();
        if !self.terms.is_empty() {
            out += &format!("DÉJÀ EXPLIQUÉ : {}\n\n", self.terms.join(", "));
        }
        if !self.thread.is_empty() {
            out += "FIL DES EXPLICATIONS (la personne les a lues ; appuie-toi dessus sans les \
                    répéter, et relie-leur le nouveau sujet si le lien est réel) :\n";
            for (term, meaning) in &self.thread {
                out += &format!("- {term} : {meaning}\n");
            }
            out.push('\n');
        }
        if !self.decisions.is_empty() {
            out += &format!("DÉJÀ NOTÉ :\n{}\n\n", self.decisions.join("\n"));
        }
        out
    }
}

/// Carte en cours d'écriture. La ligne inachevée n'est gardée que si son titre est complet, et jamais
/// pour une décision : « aucune » n'y est reconnu qu'à la fin.
fn parse_partial(raw: &str) -> Vec<Field> {
    let (done, tail) = raw.rsplit_once('\n').unwrap_or(("", raw));
    let titled = tail.split_once(':').is_some_and(|(title, text)| {
        let title = normalize(title.replace("**", "").trim_matches(['-', '•', '#', ' ']));
        text.trim().len() > 3
            && LABELS
                .iter()
                .any(|l| *l != REMEMBER && normalize(l) == title)
    });
    parse_card(if titled { raw } else { done })
}

/// Texte nouveau, en octets, qui justifie de rafraîchir l'affichage.
const REFRESH: usize = 12;

/// Demande une carte sur ces lignes de transcription. `progress` reçoit la carte en cours
/// d'écriture, au fur et à mesure.
pub async fn generate<B: LlmBackend>(
    backend: &B,
    system: &str,
    lines: &[String],
    shown: &Shown,
    topic: Option<&str>,
    language: Written,
    mut progress: impl FnMut(Vec<Field>),
) -> Result<Vec<Field>> {
    let (earlier, last) = lines.split_at(just_said(lines));
    let known = shown.recall();
    let topic = topic.map_or(String::new(), |t| {
        format!(
            "\n\nSUJET DEMANDÉ : {t}\nLa carte explique ce sujet et aucun autre, même s'il a été dit plus tôt."
        )
    });
    let mut stream = backend
        .stream(Prompt {
            system: system.to_string(),
            user: format!(
                "{known}PLUS TÔT :\n{}\n\nVIENT D'ÊTRE DIT :\n{}{topic}",
                earlier.join("\n"),
                last.join("\n")
            ),
            image: None,
        })
        .await?;
    let mut raw = String::new();
    let mut shown = 0;
    while let Some(event) = stream.next().await {
        match event? {
            LlmEvent::Text(text) => {
                raw.push_str(&text);
                let part = parse_partial(&raw);
                let size = part.iter().map(|f| f.text.len()).sum();
                if size >= shown + REFRESH {
                    shown = size;
                    progress(titled(part, language));
                }
            }
            LlmEvent::Restart { .. } => {
                raw.clear();
                shown = 0;
            }
        }
    }
    let card = parse_card(&raw);
    if card.is_empty() {
        let excerpt: String = raw.trim().chars().take(200).collect();
        tracing::debug!("carte vide, sortie du modèle : « {excerpt} »");
    }
    Ok(titled(card, language))
}

/// Attente du premier mot avant de passer au secours. Plus longue que pour une suggestion :
/// `claude` suit bien mieux la consigne qu'OpenRouter.
const FIRST_TOKEN_TIMEOUT: Duration = Duration::from_secs(8);

/// Au-delà, la carte arriverait trop tard pour servir.
const CARD_TIMEOUT: Duration = Duration::from_secs(20);

/// Sujet repéré en direct : c'est lui que la carte explique.
struct Topic {
    id: u32,
    subject: String,
    lines: Vec<String>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cartes à la demande ou en direct pendant l'écoute.
pub struct Cards {
    backend: Ai,
    /// Le même fournisseur, sans secours, pour les cartes que personne n'a demandées.
    unasked: Ai,
    system: String,
    language: Written,
    transcript: Transcript,
    /// Une carte demandée par la personne est en préparation.
    busy: Arc<AtomicBool>,
    /// Nombre de sujets repérés en direct.
    topics: u32,
    /// En réunion, chaque carte a sa place dans le fil et n'attend pas les autres.
    meeting: bool,
    shown: Arc<Mutex<Shown>>,
}

impl Cards {
    /// `public` : les cartes sont montrées à tous. `group` : à qui, si la personne le sait.
    pub fn start(
        cfg: &Config,
        category: Option<&Category>,
        public: bool,
        group: Option<&Audience>,
        mode: Arc<ModeCell>,
    ) -> Result<Self> {
        let system = match category {
            Some(category) if public => public_prompt(cfg, category, group),
            _ => system_prompt(cfg, category),
        };
        let provider = category.map_or(Provider::Claude, |c| {
            cfg.meeting.provider_for(c.confidential)
        });
        let unasked = Ai::alone(cfg, provider, &cfg.meeting.models(provider).card)?;
        // En entretien, la carte est un à-côté : pas de process gardé en réserve pour elle.
        if category.is_some() {
            unasked.prewarm(&system)?;
        }
        let backend = match &unasked {
            Ai::Claude(claude) => {
                let openrouter = OpenRouterBackend::optional(cfg.llm.openrouter.clone())?;
                Ai::WithFallback(Arc::new(SwitchBackend::new(
                    mode,
                    Arc::clone(claude),
                    Arc::new(openrouter),
                    FIRST_TOKEN_TIMEOUT,
                )))
            }
            // Un autre fournisseur a été choisi : pas de secours.
            other => other.clone(),
        };
        Ok(Self {
            backend,
            unasked,
            system,
            language: cfg.meeting.language,
            transcript: Transcript::new(Duration::from_secs(cfg.meeting.card_window_s)),
            busy: Arc::default(),
            topics: 0,
            meeting: category.is_some(),
            shown: Arc::default(),
        })
    }

    pub fn hear(&mut self, text: &str) {
        self.transcript.push(Instant::now(), text);
    }

    /// La dernière minute entendue.
    pub fn recent(&mut self) -> Vec<String> {
        self.transcript.recent(Instant::now())
    }

    /// Termes déjà expliqués par une carte.
    pub fn explained(&self) -> Vec<String> {
        lock(&self.shown).terms.clone()
    }

    pub fn forget(&self, gone: &Gone) {
        lock(&self.shown).forget(gone);
    }

    /// Sujet repéré en direct : son titre s'affiche tout de suite, sa carte suit.
    pub fn detected(
        &mut self,
        subject: String,
        lines: Vec<String>,
        heard_at: Instant,
        sink: Sink,
    ) -> impl Future<Output = ()> + Send + 'static {
        self.topics += 1;
        let id = self.topics;
        sink.send(UiEvent::Topic {
            id,
            subject: subject.clone(),
        });
        let shown = Arc::clone(&self.shown);
        let topic = Topic {
            id,
            subject: subject.clone(),
            lines,
        };
        let card = self.prepare(heard_at, Arc::default(), sink, Some(topic));
        // Une demande faite pendant que cette carte s'écrit ne doit pas expliquer la même chose.
        lock(&shown).terms.push(subject);
        card
    }

    /// Prépare une carte sur ce qui vient d'être entendu, sauf si une autre est déjà en route.
    pub fn request(
        &mut self,
        requested_at: Instant,
        display: Arc<tokio::sync::Mutex<()>>,
        sink: Sink,
    ) -> Option<impl Future<Output = ()> + Send + 'static> {
        if self.busy.swap(true, Ordering::Relaxed) {
            return None;
        }
        let display = if self.meeting {
            Arc::default()
        } else {
            display
        };
        let card = self.prepare(requested_at, display, sink, None);
        let busy = Arc::clone(&self.busy);
        Some(async move {
            card.await;
            busy.store(false, Ordering::Relaxed);
        })
    }

    fn prepare(
        &mut self,
        requested_at: Instant,
        display: Arc<tokio::sync::Mutex<()>>,
        sink: Sink,
        topic: Option<Topic>,
    ) -> impl Future<Output = ()> + Send + 'static + use<> {
        // 0 : carte demandée par la personne.
        let (id, subject, lines) = match topic {
            Some(topic) => (topic.id, Some(topic.subject), topic.lines),
            None => (0, None, self.recent()),
        };
        let backend = match subject {
            Some(_) => self.unasked.clone(),
            None => self.backend.clone(),
        };
        let (system, language) = (self.system.clone(), self.language);
        let history = Arc::clone(&self.shown);
        let known = lock(&history).clone();
        async move {
            // Gardé de la première ligne à la dernière : rien ne s'intercale dans la carte.
            let mut shown = None;
            let mut first_ms = None;
            let elapsed = || requested_at.elapsed().as_millis() as u64;
            let progress = |fields: Vec<Field>| {
                if shown.is_none() {
                    // Une suggestion est en cours d'affichage : la carte attendra d'être entière.
                    shown = Arc::clone(&display).try_lock_owned().ok();
                }
                if shown.is_some() {
                    first_ms.get_or_insert_with(elapsed);
                    sink.send(UiEvent::CardPart { id, fields });
                }
            };
            let result = if lines.is_empty() {
                Ok(Vec::new())
            } else {
                let topic = subject.as_deref();
                tokio::time::timeout(
                    CARD_TIMEOUT,
                    generate(&backend, &system, &lines, &known, topic, language, progress),
                )
                .await
                .context("pas de réponse du modèle à temps")
                .and_then(|r| r)
            };
            if let Ok(card) = &result {
                lock(&history).add(card);
            }
            let (fields, note) = match result {
                Ok(fields) if fields.is_empty() => (
                    fields,
                    "Rien à clarifier dans ce qui vient d'être dit.".into(),
                ),
                Ok(fields) => (fields, String::new()),
                Err(err) => {
                    tracing::warn!("carte impossible : {err:#}");
                    (Vec::new(), format!("{FAILED} : {err:#}"))
                }
            };
            let _shown = match shown {
                Some(guard) => guard,
                None => display.lock_owned().await,
            };
            let total_ms = elapsed();
            sink.send(UiEvent::Card {
                id,
                fields,
                note,
                first_ms: first_ms.unwrap_or(total_ms),
                total_ms,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::originals;

    fn pairs(raw: &str) -> Vec<(&'static str, String)> {
        parse_card(raw)
            .into_iter()
            .map(|f| (f.label, f.text))
            .collect()
    }

    #[test]
    fn full_card() {
        assert_eq!(
            pairs(
                "À comprendre : Churn = part des clients qui partent : 3 % ici\nL'enjeu : a\nÀ demander : b ?\nÀ retenir : c"
            ),
            [
                (
                    "À comprendre",
                    "Churn = part des clients qui partent : 3 % ici".to_string()
                ),
                ("L'enjeu", "a".to_string()),
                ("À demander", "b ?".to_string()),
                ("À retenir", "c".to_string()),
            ]
        );
    }

    #[test]
    fn tolerates_markdown_order_accents_and_noise() {
        assert_eq!(
            pairs(
                "Voici la carte\n\n**À demander :** b ?\n- A comprendre : a\nsuite de a\n**L’enjeu** : c"
            ),
            [
                ("À comprendre", "a suite de a".to_string()),
                ("L'enjeu", "c".to_string()),
                ("À demander", "b ?".to_string()),
            ]
        );
    }

    #[test]
    fn empty_lines_of_the_card_are_dropped() {
        assert_eq!(
            pairs("À comprendre : a\nÀ retenir : aucune.\nÀ demander :"),
            [("À comprendre", "a".to_string())]
        );
        for text in ["Aucune décision prise.", "non énoncé", "rien de décidé"] {
            assert!(
                parse_card(&format!("À retenir : {text}")).is_empty(),
                "{text}"
            );
        }
        assert_eq!(parse_card("À retenir : Nadia gèle les postes").len(), 1);
    }

    #[test]
    fn nothing_to_say_or_wrong_format() {
        assert!(parse_card("RIEN").is_empty());
        assert!(parse_card("").is_empty());
        assert!(parse_card("Je ne peux pas aider : transcription vide").is_empty());
    }

    struct Scripted(&'static [&'static str]);

    impl LlmBackend for Scripted {
        fn name(&self) -> &'static str {
            "scripted"
        }

        async fn stream(&self, _: Prompt) -> Result<crate::llm::EventStream> {
            let events = self.0.iter().map(|text| match *text {
                "RESTART" => Ok(LlmEvent::Restart {
                    backend: "autre",
                    cause: "test".into(),
                }),
                text => Ok(LlmEvent::Text(text.to_string())),
            });
            Ok(Box::pin(futures::stream::iter(events.collect::<Vec<_>>())))
        }
    }

    #[tokio::test]
    async fn the_card_is_shown_while_it_is_written() {
        let script = &[
            "À comprendre : un index",
            " partiel\nL'enj",
            "eu : la vitesse des lectures\nÀ retenir : aucune",
            "\n",
            "RESTART",
            "L'enjeu : autre réponse\n",
            "À demander : e ?",
        ];
        let mut parts = Vec::new();
        let card = generate(
            &Scripted(script),
            "",
            &["x".to_string()],
            &Shown::default(),
            None,
            Written::Fr,
            |part| {
                parts.push(part.into_iter().map(|f| f.text).collect::<Vec<_>>());
            },
        )
        .await
        .unwrap();
        // Trop peu de texte nouveau (« un index », « partiel ») : pas de rafraîchissement.
        assert_eq!(
            parts,
            [
                vec!["un index partiel"],
                vec!["un index partiel", "la vitesse des lectures"],
                vec!["autre réponse"]
            ]
        );
        assert_eq!(card.len(), 2);
    }

    #[test]
    fn what_was_just_said_covers_enough_words() {
        let lines = |sizes: &[usize]| -> Vec<String> {
            sizes.iter().map(|n| vec!["mot"; *n].join(" ")).collect()
        };
        // Des bouts de phrase : on remonte jusqu'à une quarantaine de mots.
        assert_eq!(just_said(&lines(&[30, 30, 5, 3, 4])), 1);
        // Toujours deux segments au moins.
        assert_eq!(just_said(&lines(&[10, 50, 60])), 1);
        assert_eq!(just_said(&lines(&[3, 2])), 0);
        assert_eq!(just_said(&[]), 0);
    }

    #[test]
    fn what_was_shown_is_recalled() {
        let mut shown = Shown::default();
        assert_eq!(shown.recall(), "");
        shown.add(&parse_card("L'enjeu : a = b"));
        assert_eq!(shown.recall(), "");
        shown.add(&parse_card(
            "À comprendre : RTE = réseau\nÀ retenir : Nadia gèle les postes",
        ));
        shown.add(&parse_card("À comprendre : TWh = énergie"));
        assert_eq!(
            shown.recall(),
            "DÉJÀ EXPLIQUÉ : RTE, TWh\n\nFIL DES EXPLICATIONS (la personne les a lues ; appuie-toi \
             dessus sans les répéter, et relie-leur le nouveau sujet si le lien est réel) :\n\
             - RTE : réseau\n- TWh : énergie\n\nDÉJÀ NOTÉ :\nNadia gèle les postes\n\n"
        );
        for i in 0..THREAD {
            shown.add(&parse_card(&format!("À comprendre : t{i} = sens")));
        }
        assert!(!shown.recall().contains("- RTE"));
        assert!(shown.recall().contains("DÉJÀ EXPLIQUÉ : RTE, TWh, t0"));
    }

    #[test]
    fn a_withdrawn_explanation_is_no_longer_relied_on() {
        let mut shown = Shown::default();
        for term in ["RTE", "TWh"] {
            shown.add(&parse_card(&format!("À comprendre : {term} = sens")));
        }
        let gone = |name: &str, withdrawn| Gone {
            id: 1,
            names: vec![name.into()],
            withdrawn,
        };
        shown.forget(&gone("RTE", true));
        shown.forget(&gone("TWh", false));
        assert_eq!(shown.recall(), "DÉJÀ EXPLIQUÉ : RTE\n\n");
    }

    #[test]
    fn prompt_depends_on_the_category() {
        let cfg = Config::default();
        let [technique, _, video] = &mut originals()[..] else {
            panic!("trois catégories d'origine");
        };
        assert!(system_prompt(&cfg, Some(video)).contains("À creuser"));
        assert!(!system_prompt(&cfg, Some(technique)).contains("À creuser"));
        assert!(system_prompt(&cfg, Some(technique)).contains("Réunion technique"));
        assert!(!system_prompt(&cfg, Some(technique)).contains("CONSIGNES DE LA PERSONNE"));
        technique.instructions = "Explique surtout le budget.".into();
        assert!(system_prompt(&cfg, Some(technique)).ends_with("Explique surtout le budget."));
        assert_eq!(system_prompt(&cfg, None), SYSTEM);
    }

    #[test]
    fn a_shared_card_speaks_to_the_whole_room() {
        let cfg = Config::default();
        let mut video = originals().remove(2);
        video.instructions = "Je suis développeur.".into();
        let prompt = public_prompt(&cfg, &video, None);
        assert!(!prompt.contains("À creuser"));
        // Après les consignes, pour l'emporter.
        assert!(prompt.contains("Je suis développeur.") && prompt.ends_with(PUBLIC));
    }

    #[test]
    fn a_group_changes_who_the_card_speaks_to() {
        let (cfg, category) = (Config::default(), &originals()[0]);
        assert!(PUBLIC.contains(CURIOUS) && PUBLIC.contains(ONE_LINE));
        let group = crate::groups::Group {
            id: "6e".into(),
            name: "Classe de 6e".into(),
            known: "sève".into(),
        };
        let audience = |today| Audience::new(group.clone(), today).unwrap();
        let prompt = public_prompt(&cfg, category, Some(&audience("la photosynthèse")));
        assert!(prompt.contains("Classe de 6e. Ils connaissent déjà : sève."));
        assert!(prompt.contains("notion du jour : la photosynthèse."));
        // Le repère dont dépend l'exception est bien celui des demandes automatiques.
        assert!(prompt.contains("SUJET DEMANDÉ"));
        assert!(prompt.contains(TWO_LINES) && !prompt.contains(CURIOUS));
        assert!(!public_prompt(&cfg, category, Some(&audience(""))).contains("notion du jour"));
    }

    #[test]
    fn a_brief_line_is_read_and_optional() {
        let card =
            parse_card("À comprendre : Stomate = un trou.\nEn bref : porte d'entrée de l'air");
        assert_eq!((card.len(), card[1].label), (2, BRIEF));
        assert_eq!(card[1].text, "porte d'entrée de l'air");
        assert_eq!(parse_card("À comprendre : Stomate = un trou.").len(), 1);
    }

    #[test]
    fn languages_change_the_prompt_and_the_titles() {
        let mut cfg = Config::default();
        cfg.stt.language = "en".into();
        let heard = system_prompt(&cfg, None);
        assert!(heard.starts_with(SYSTEM) && heard.ends_with(HEARD));
        cfg.meeting.language = Written::En;
        let english = system_prompt(&cfg, None);
        assert!(english.contains("écris en anglais") && !english.contains(WRITE_IN_FRENCH));

        let card = parse_card("À comprendre : a = b\nÀ demander : c?\nÀ retenir : None");
        assert_eq!(card.len(), 2);
        let json = |language| serde_json::to_string(&titled(card.clone(), language)).unwrap();
        assert!(!json(Written::Fr).contains("lead"));
        assert!(json(Written::En).contains("You could ask"));
    }
}

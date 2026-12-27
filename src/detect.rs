//! Garde-fous locaux autour du LLM, sans appel réseau :
//! - un pré-filtre qui écarte les segments ne pouvant pas contenir de question ;
//! - une vérification que la question annoncée par le modèle vient bien du dernier segment.

/// Mots ou tournures qui signalent une question ou une demande, sur un texte normalisé.
const MARKERS: &[&str] = &[
    // interrogatifs
    "est-ce",
    "qu'est-ce",
    "comment",
    "pourquoi",
    "combien",
    "quel",
    "quelle",
    "quels",
    "quelles",
    "quand",
    "lequel",
    "laquelle",
    "lesquels",
    "lesquelles",
    // demandes
    "pouvez-vous",
    "pourriez-vous",
    "peux-tu",
    "pourrais-tu",
    "tu peux",
    "vous pouvez",
    "tu pourrais",
    "vous pourriez",
    "explique",
    "expliquez",
    "explique-moi",
    "expliquez-moi",
    "dis-moi",
    "dites-moi",
    "donne-moi",
    "donnez-moi",
    "montre-moi",
    "montrez-moi",
    "parle-moi",
    "parlez-moi",
    "raconte",
    "racontez",
    "decris",
    "decrivez",
    "presente-toi",
    "presentez-vous",
    "j'aimerais que",
    "je voudrais que",
    "je vais vous demander",
    "je vais te demander",
    "je vous demande",
    "je te demande",
    "je vous laisse",
    "je te laisse",
    // anglais
    "what",
    "how",
    "why",
    "when",
    "where",
    "which",
    "who",
    "can you",
    "could you",
    "would you",
    "do you",
    "did you",
    "are you",
    "have you",
    "is it",
    "tell me",
    "explain",
    "describe",
    "walk me",
    "talk me",
    "give me",
    "show me",
    "i'd like you",
    "any questions",
];

/// Suffixes d'inversion sujet-verbe (« avez-vous », « peut-on », « a-t-il »).
/// et d'impératif adressé (« racontez-moi », « dites-nous »).
const INVERSIONS: &[&str] = &[
    "-vous", "-tu", "-il", "-elle", "-on", "-ils", "-elles", "-je", "-nous", "-moi",
];

/// Mots par lesquels l'interlocuteur s'adresse à la personne. La transcription oublie parfois
/// le « ? » d'une question posée seulement par l'intonation (« vous seriez disponible la semaine
/// prochaine ») : une phrase adressée à la personne est donc laissée au LLM.
const ADDRESS: &[&str] = &[
    "vous", "tu", "toi", "te", "votre", "vos", "ton", "ta", "tes", "you", "your",
];

/// Minuscules, sans accents, apostrophes droites.
pub(crate) fn normalize(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            '’' | '‘' | 'ʼ' => '\'',
            other => other,
        })
        .collect()
}

fn words(normalized: &str) -> Vec<&str> {
    normalized
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .filter(|w| !w.is_empty())
        .collect()
}

/// Le segment s'adresse-t-il à la personne (« vous », « tu », « votre »…) ?
pub fn addresses_person(text: &str) -> bool {
    let normalized = normalize(text);
    words(&normalized).iter().any(|w| {
        ADDRESS.contains(w) || w.starts_with("t'") || w.ends_with("-vous") || w.ends_with("-tu")
    })
}

/// Faux seulement si le segment ne peut pas contenir de question ni de demande.
/// En cas de doute, renvoie vrai : c'est le LLM qui tranche.
pub fn may_contain_question(text: &str) -> bool {
    if text.contains('?') || text.contains('？') {
        return true;
    }
    let normalized = normalize(text);
    let tokens = words(&normalized);
    if tokens.iter().any(|w| {
        INVERSIONS
            .iter()
            .any(|suffix| w.len() > suffix.len() && w.ends_with(suffix))
    }) {
        return true;
    }
    if tokens
        .iter()
        .any(|w| ADDRESS.contains(w) || w.starts_with("t'") || w.starts_with("vous-"))
    {
        return true;
    }
    // « Qui », « que », « quoi », « où » sont trop courants au milieu d'une phrase pour servir
    // de marqueurs, mais en tête de segment ils ouvrent presque toujours une question.
    if tokens
        .first()
        .is_some_and(|w| matches!(*w, "qui" | "que" | "quoi" | "ou"))
    {
        return true;
    }
    let padded = format!(" {} ", tokens.join(" "));
    MARKERS
        .iter()
        .any(|marker| padded.contains(&format!(" {marker} ")))
}

/// Mots dont sont faits les accusés de réception (« d'accord », « oui, je vois », « très bien »).
const BACKCHANNEL: &[&str] = &[
    "oui",
    "ouais",
    "non",
    "ok",
    "okay",
    "d'accord",
    "accord",
    "je",
    "vois",
    "tres",
    "bien",
    "hmm",
    "hm",
    "mmh",
    "ah",
    "oh",
    "bon",
    "voila",
    "super",
    "parfait",
    "clair",
    "c'est",
    "entendu",
    "merci",
    "top",
    "exactement",
    "effectivement",
    "tout",
    "a",
    "fait",
    "compris",
    "noté",
    "note",
    "ca",
    "marche",
    "alors",
    "donc",
    "euh",
    "et",
    "absolument",
    "certes",
    // anglais
    "yes",
    "yeah",
    "no",
    "right",
    "sure",
    "great",
    "good",
    "perfect",
    "thanks",
    "thank",
    "you",
    "i",
    "see",
    "got",
    "it",
    "fine",
    "alright",
    "cool",
    "exactly",
    "interesting",
];

/// Vrai si le segment n'est qu'un accusé de réception : rien à quoi réagir.
pub fn is_backchannel(text: &str) -> bool {
    if text.contains('?') || text.contains('？') {
        return false;
    }
    let normalized = normalize(text);
    let tokens = words(&normalized);
    tokens.len() <= 6 && tokens.iter().all(|w| BACKCHANNEL.contains(w))
}

/// Le segment mérite-t-il un appel au LLM ? En mode questions, seulement s'il peut contenir
/// une question ; en mode discussion, tout sauf un accusé de réception.
pub fn worth_asking(text: &str, detection: crate::style::Detection) -> bool {
    match detection {
        crate::style::Detection::Questions => may_contain_question(text),
        crate::style::Detection::Discussion => !is_backchannel(text),
    }
}

/// Mots trop courants pour prouver qu'une question vient du segment.
const STOPWORDS: &[&str] = &[
    "avant", "apres", "avec", "avez", "avoir", "avons", "cela", "cette", "chez", "comme",
    "comment", "combien", "dans", "depuis", "dont", "elle", "elles", "encore", "entre", "est-ce",
    "etes", "etre", "faire", "fait", "faut", "leur", "leurs", "mais", "meme", "moins", "notre",
    "nous", "peut", "peut-on", "plus", "pour", "pourquoi", "quand", "quel", "quelle", "quelles",
    "quels", "quoi", "sans", "sera", "serait", "soit", "sont", "sous", "tout", "tous", "toute",
    "tres", "votre", "vous", "what", "when", "where", "which", "with", "your", "have", "does",
    "that", "this", "from",
];

fn content_words(text: &str) -> Vec<String> {
    let normalized = normalize(text);
    words(&normalized)
        .into_iter()
        .flat_map(|w| w.split(['\'', '-']))
        .filter(|w| w.chars().count() >= 4 && !STOPWORDS.contains(w))
        .map(str::to_string)
        .collect()
}

/// Deux mots de la même famille : même début sur 5 lettres (ou mot entier s'il est plus court).
fn same_family(a: &str, b: &str) -> bool {
    let key = |w: &str| w.chars().take(5).collect::<String>();
    key(a) == key(b)
}

/// La question annoncée par le modèle peut-elle venir du dernier segment ?
///
/// Sert à rejeter une question tirée du contexte quand le segment n'en pose pas. Le contrôle
/// est volontairement lâche : un segment qui contient « ? » est toujours accepté, parce que le
/// modèle reformule souvent une question courte (« c'est jouable ? ») avec les mots du contexte,
/// et que c'est utile. Sans « ? », il faut au moins un mot en commun.
pub fn question_is_grounded(question: &str, segment: &str) -> bool {
    if segment.contains('?') || segment.contains('？') {
        return true;
    }
    let asked = content_words(question);
    if asked.is_empty() {
        // Rien à comparer : on fait confiance au modèle.
        return true;
    }
    let heard = content_words(segment);
    asked
        .iter()
        .any(|w| heard.iter().any(|h| same_family(w, h)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_filtered_like_french() {
        for text in ["Okay, great.", "Yeah, I see.", "Got it, thank you."] {
            assert!(is_backchannel(text), "{text}");
        }
        assert!(!is_backchannel("You sure?"));
        assert!(!is_backchannel("I'm not convinced"));
        for text in ["Walk me through your last project", "Describe a hard bug"] {
            assert!(may_contain_question(text), "{text}");
        }
    }

    #[test]
    fn question_mark_is_enough() {
        assert!(may_contain_question(
            "Et la date du douze mars, elle tient toujours ?"
        ));
        assert!(may_contain_question("Ok ?"));
    }

    #[test]
    fn interrogatives_without_question_mark() {
        for text in [
            "Comment vous feriez pour éviter ça",
            "Combien ça représente par mois",
            "Qu'est-ce qui s'est passé exactement",
            "Quelle est la date de livraison",
            "Est-ce que vous m'entendez bien",
            "Pourquoi personne n'a été alerté",
            // Vu en test audio : transcrit sans majuscule ni « ? ».
            "qui valide avant la mise en production.",
            "Où en est le lot deux",
        ] {
            assert!(may_contain_question(text), "{text}");
        }
    }

    #[test]
    fn requests_without_question_mark() {
        for text in [
            "Explique-moi comment ça marche aujourd'hui.",
            "J'aimerais que tu me donnes une estimation du temps nécessaire.",
            "Maintenant je vais vous demander de lire cette fonction.",
            "Dites-moi ce que fait ce code.",
            "Racontez-moi une situation où vous avez dû gérer un conflit dans l'équipe.",
            "Parlez-nous de votre dernier projet.",
            "Vous pouvez vous présenter en deux minutes.",
        ] {
            assert!(may_contain_question(text), "{text}");
        }
    }

    #[test]
    fn inversions_without_question_mark() {
        for text in [
            "Avez-vous déjà utilisé Kafka",
            "Peut-on livrer avant mars",
            "A-t-il été prévenu",
        ] {
            assert!(may_contain_question(text), "{text}");
        }
    }

    #[test]
    fn sentences_addressed_to_the_person_go_to_the_llm() {
        // Questions posées par l'intonation, transcrites sans « ? » (vu en test de bout en bout).
        for text in [
            "Et avec le recul, vous referiez pareil.",
            "Vous seriez disponible la semaine prochaine.",
            "Tu serais dispo pour venir répondre aux questions techniques.",
            "T'as déjà utilisé Kafka en production.",
        ] {
            assert!(may_contain_question(text), "{text}");
        }
    }

    #[test]
    fn address_to_the_person() {
        assert!(addresses_person(
            "Pourquoi souhaitez-vous quitter votre poste actuel ?"
        ));
        assert!(addresses_person("T'as déjà utilisé Kafka ?"));
        assert!(!addresses_person(
            "Comment est-ce qu'on déclenche un retry aujourd'hui ?"
        ));
    }

    #[test]
    fn english_questions() {
        assert!(may_contain_question("How would you scale this service"));
        assert!(may_contain_question("Can you walk me through it"));
    }

    #[test]
    fn plain_statements_are_filtered_out() {
        for text in [
            "Je préférerais avant, honnêtement.",
            "Ils vont forcément me parler de la date.",
            "Parce que si quelqu'un voit un document qu'il ne devrait pas voir, on a un vrai problème.",
            "Très bien, c'est noté.",
            "Six personnes, d'accord.",
            "C'est dans le haut de notre fourchette, mais ça reste discutable.",
            "Les trois tests passent.",
            "Et on relance les tests.",
            "Euh,",
            "Peut-être, on verra.",
            "C'est-à-dire que le service tourne déjà.",
            "Pour moi, là, le plus important, c'est qu'on corrige d'abord le double débit.",
        ] {
            assert!(!may_contain_question(text), "{text}");
        }
    }

    #[test]
    fn reformulated_question_is_grounded() {
        for (question, segment) in [
            (
                "Où en est le développement de l'application mobile ?",
                "Pouvez vous me dire où en est le développement de l'application mobile ?",
            ),
            (
                "Besoin de ressources supplémentaires ?",
                "Est-ce que vous avez besoin de ressources supplémentaires ?",
            ),
            (
                "Où en est le budget ?",
                "Très bien. Et côté budget, vous en êtes où ? Parce que de mon côté",
            ),
            // Mot abîmé par la transcription, corrigé par le modèle.
            (
                "Qu'est-ce qu'une promise en JavaScript ?",
                "avec qu'est-ce qu'une promise en géraserie.",
            ),
            // Question à cheval sur deux segments : la fin suffit.
            (
                "Combien ça coûte par mois ?",
                "ça représente combien par mois ?",
            ),
            (
                "Quels types de typos peut-on avoir ?",
                "c'est quoi les différents types de typos qu'on peut avoir.",
            ),
            // Question courte reformulée avec les mots du contexte : acceptée grâce au « ? ».
            (
                "Quel gain de temps de réponse ?",
                "Plus rapide de combien ?",
            ),
            (
                "Comment éviter de bloquer l'event loop ?",
                "Comment vous feriez pour éviter ça ?",
            ),
            // Demande sans « ? » : un mot en commun suffit.
            (
                "Que fait cette fonction ?",
                "Maintenant je vais vous demander de lire cette fonction et de me dire ce qu'elle fait.",
            ),
        ] {
            assert!(
                question_is_grounded(question, segment),
                "{question} / {segment}"
            );
        }
    }

    #[test]
    fn question_taken_from_context_is_rejected() {
        for (question, segment) in [
            (
                "Vaut-il mieux automatiser les droits avant la mise en production ?",
                "Je préférerais avant, honnêtement.",
            ),
            (
                "Le 3 juin est-il décalé par l'automatisation ?",
                "Ils vont forcément me parler de la date.",
            ),
            (
                "Quel est le budget consommé ?",
                "Quand je lance le service en local, j'ai toujours l'erreur.",
            ),
        ] {
            assert!(
                !question_is_grounded(question, segment),
                "{question} / {segment}"
            );
        }
    }

    #[test]
    fn question_without_content_words_is_accepted() {
        assert!(question_is_grounded(
            "Ça vous convient ?",
            "Est-ce que ça vous convient"
        ));
        assert!(question_is_grounded("", "peu importe"));
    }

    #[test]
    fn normalize_strips_accents_and_case() {
        assert_eq!(normalize("Où ÊTES-vous, déjà ?"), "ou etes-vous, deja ?");
        assert_eq!(normalize("qu’est-ce"), "qu'est-ce");
    }

    #[test]
    fn backchannels_are_not_worth_a_call_in_discussion_mode() {
        use crate::style::Detection;
        for text in [
            "D'accord, d'accord.",
            "Oui, je vois.",
            "Très bien.",
            "Hmm.",
            "Ok, super.",
        ] {
            assert!(is_backchannel(text), "{text}");
            assert!(!worth_asking(text, Detection::Discussion), "{text}");
        }
        for text in [
            "Pourquoi ?",
            "Six mois, c'est long quand même.",
            "Nous on a essayé, ça n'a pas vraiment marché.",
            "D'accord ?",
        ] {
            assert!(!is_backchannel(text), "{text}");
            assert!(worth_asking(text, Detection::Discussion), "{text}");
        }
        // En mode questions, une remarque sans tournure de question n'est pas envoyée.
        assert!(!worth_asking(
            "Le projet a démarré en janvier dernier.",
            Detection::Questions
        ));
    }
}

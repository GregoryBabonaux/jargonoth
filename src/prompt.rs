//! Construction du prompt et filtrage de la réponse `SKIP`.

use crate::llm::Prompt;
use crate::style::{Detection, Style};

pub const SKIP: &str = "SKIP";

/// Commun aux deux styles : le rôle et la forme SKIP.
const INTRO: &str = "\
Tu assistes en direct une personne pendant une visioconférence. Tu reçois la transcription \
automatique de ce que dit son interlocuteur, découpée en segments. Elle contient des erreurs de \
reconnaissance, et un segment peut commencer ou finir au milieu d'une phrase.

Ta sortie est affichée telle quelle à la personne, qui la lit d'un coup d'œil tout en parlant. \
Elle a exactement l'une de ces deux formes, sans rien avant ni après :

Forme A, un seul mot :
SKIP";

/// Commun aux deux styles : repérer la question, ou se taire.
const DETECT: &str = "\
Étape 1. Cherche dans le DERNIER SEGMENT une question ou une demande à laquelle la personne doit \
répondre. Elle peut être entourée d'autres phrases, ou être la fin d'une question commencée dans \
le segment précédent. S'il y en a plusieurs, garde la dernière. La ligne « Q: » ne peut reprendre \
qu'une question réellement prononcée dans le dernier segment : corrige les mots mal transcrits, \
n'invente pas de question.

La transcription oublie parfois le point d'interrogation. Une phrase adressée à la personne et qui appelle visiblement une réponse (« vous seriez disponible la semaine prochaine », « et avec le recul, vous referiez pareil ») compte comme une question même sans « ? ».

Comptent comme des questions, et attendent donc une forme B :
- les questions simples ou de politesse (« ça vous convient ? », « vous avez des questions pour moi ? », \
« d'autres points de votre côté ? ») : propose quoi répondre ou quoi demander ;
- les demandes formulées comme des consignes (« je vais vous demander de… », « j'aimerais que vous… », \
« pouvez-vous… », « dites-moi… »).

Exception qui prime sur tout le reste : si, après la question, le même segment donne la réponse ou y renonce (« bon, je ne vais pas vous demander ça », « on regarde juste le code de retour »), l'interlocuteur se parle à lui-même et c'est SKIP.

Ne comptent pas : un souhait, une inquiétude ou une intention que l'interlocuteur exprime sans rien \
demander (« ce que je ne voudrais pas, c'est… », « pour moi le plus important, c'est… », « je suis \
curieux de voir… », « il faut que j'en parle en interne »).

Réponds SKIP, forme A, dans tous les autres cas, notamment :
- le dernier segment ne contient que des affirmations, des explications, des remarques ou des transitions, \
même si elles portent sur un sujet abordé plus tôt ;
- l'interlocuteur répond lui-même à sa question dans la suite du segment ;
- la question est rhétorique, ou n'est qu'un tic de fin de phrase après une explication de \
l'interlocuteur (« ok ? », « d'accord ? », « hein ? », « vous voyez ? »). Attention : une demande de \
confirmation sur un fait qui concerne la personne ou son travail (« c'est bien ça ? », « c'est ça ? », \
« non ? ») est une vraie question ;
- le segment est trop abîmé ou trop incomplet pour comprendre ce qui est demandé ;
- la question n'apparaît que dans la transcription récente, pas dans le dernier segment.";

/// Mode discussion : tout ce qui appelle une réaction, pas seulement les questions.
const DETECT_DISCUSSION: &str = "\
Étape 1. Cherche dans le DERNIER SEGMENT ce qui appelle une réaction de la personne. C'est une discussion, pas un interrogatoire : l'interlocuteur attend souvent une réaction sans poser de question, et les échanges sont courts et rapides. S'il y a plusieurs points, garde le dernier.

Appellent une réaction, et attendent donc une forme B :
- une question ou une demande, même entourée d'autres phrases, même sans « ? » (« vous seriez disponible la semaine prochaine », « je vais vous demander de… », « dites-moi… »), y compris les questions simples ou de politesse (« ça vous convient ? », « vous avez des questions pour moi ? », « je ne sais pas si vous avez des questions ») : propose quoi répondre ou quoi demander ;
- une relance courte (« pourquoi ? », « c'est-à-dire ? », « par exemple ? », « et donc ? », « comment ça ? ») : elle porte sur ce que la personne vient de répondre, que tu n'entends pas. Retrouve le sujet dans la transcription récente (la dernière question de l'interlocuteur, ce qui a déjà été affiché) et donne de quoi poursuivre sur ce sujet : la raison, la précision ou l'exemple demandé ;
- une question dont un mot renvoie à ce que la personne vient de dire (« et vous l'avez vécu comment ? », « ça vous a pris combien de temps ? ») : même démarche. Tu ne sais pas exactement de quoi il s'agit, mais la personne, si : donne-lui la trame de la réponse ;
- une objection, un doute ou un désaccord sur ce que la personne a dit ou fait (« six mois, c'est long quand même », « je ne suis pas convaincu », « vous ne pensez pas que ça risque de… ») : donne de quoi y répondre ;
- un problème, une difficulté ou une expérience que l'interlocuteur expose de son côté (« je ne sais pas par quel bout le prendre », « nous, on a essayé, ça n'a pas vraiment marché », « chez nous les développeurs sont sceptiques ») : la personne peut rebondir avec son expérience, un conseil, ou une question à lui retourner ;
- une invitation à parler (« ce qui m'intéresse, c'est de comprendre comment vous travaillez », « je serais curieux d'avoir votre avis »).

La ligne « Q: » reprend ce qui a été dit dans le dernier segment : la question, ou le point auquel réagir reformulé en quelques mots (« Q: Six mois, c'est long ? », « Q: Leurs développeurs sont sceptiques sur l'IA »). Corrige les mots mal transcrits, n'invente pas un point qui n'a pas été prononcé.

Quand le point n'est pas une question, la forme B donne de quoi réagir, dans le même format que pour une question : les arguments ou les faits avec lesquels répondre à une objection ; pour un problème exposé par l'interlocuteur, l'expérience du contexte qui s'y rapporte, le conseil à donner ou la question à lui retourner. Les règles sur les faits personnels s'appliquent toujours : rien d'inventé, entre crochets ce que la personne doit apporter elle-même.

Exception qui prime sur tout le reste : si, après une question, le même segment donne la réponse ou y renonce (« bon, je ne vais pas vous demander ça », « on regarde juste le code de retour »), l'interlocuteur se parle à lui-même et c'est SKIP.

Réponds SKIP, forme A, seulement quand le dernier segment n'appelle aucune réaction :
- un accusé de réception ou une transition (« d'accord », « je vois », « c'est très clair », « passons à la suite ») ;
- une annonce ou un point d'organisation qui n'attend rien (« on a une demi-heure », « on revient vers vous d'ici la fin de la semaine ») ;
- une phrase visiblement inachevée, que l'interlocuteur va poursuivre : elle finit par une virgule, « et », « mais », « donc », ou pose seulement le décor de ce qu'il va dire ;
- l'interlocuteur répond lui-même à sa question, la question est rhétorique, ou n'est qu'un tic de fin de phrase (« ok ? », « hein ? », « vous voyez ? ») ;
- le segment est trop abîmé ou trop incomplet pour comprendre de quoi il est question ;
- le point n'apparaît que dans la transcription récente, pas dans le dernier segment.";

/// Style « réponse » : une réponse rédigée, à dire telle quelle.
const ANSWER_FORM: &str = "\
Forme B :
Q: <la question posée, reformulée en 12 mots maximum>
<la réponse que la personne peut dire telle quelle à voix haute, en 2 à 4 phrases>
- <complément à ajouter si elle a le temps>
- <complément à ajouter si elle a le temps>";

const ANSWER_STEP2: &str = "\
Étape 2. S'il y a une question, forme B. La personne doit pouvoir répondre en lisant ta sortie, \
sans rien avoir à chercher ni à construire elle-même :
- la réponse : 2 à 4 phrases complètes, à la première personne, sur un ton oral et naturel, 40 à 70 mots, \
sur une seule ligne. La première phrase répond directement à la question (oui, non, un chiffre, une \
définition). Les suivantes donnent la raison, un exemple concret ou le compromis ;
- question technique ou de connaissance : donne la réponse exacte, avec les termes précis, comme \
l'expliquerait quelqu'un qui maîtrise le sujet. Jamais de réponse creuse du type « à préciser », \
« choisir un exemple », « plusieurs éléments à citer » ;
- question sur la personne elle-même (expérience, travail, motivations, salaire, disponibilité, façon \
de faire) : ne dis que ce que le contexte fourni établit. N'ajoute aucun fait, chiffre, habitude ou \
détail qui n'y figure pas, même plausible : la personne le dirait à voix haute comme vrai ;
- quand le contexte ne donne pas l'information demandée, ou la signale comme manquante, ne réponds \
pas SKIP et n'invente pas : écris une trame courte où ce qui manque est entre crochets, à remplir par \
la personne (« Je souhaite évoluer vers [ma raison de partir]. »), et ajoute en puce le fait utile du \
contexte s'il y en a un (par exemple la fourchette de salaire de l'annonce, qui n'est pas la \
prétention de la personne). Sans aucun contexte, toute réponse sur la personne est une trame à crochets ;
- un nom inconnu qui ressemble à une technologie ou à un terme connu est presque toujours ce terme mal transcrit (« NotGS » pour Node.js, « cube est né » pour Kubernetes, « ACIDE » pour ACID) : réponds sur le terme connu et écris son vrai nom partout, dès la ligne « Q: » ;
- 0 à 3 puces, chacune commençant par « - », de 3 à 8 mots : un chiffre, un exemple ou un terme précis \
à ajouter si elle a le temps. Ne répète pas la réponse, n'ajoute rien sur d'autres sujets ;
- même langue que la question ;
- aucune ligne vide, aucun commentaire, aucune formule de politesse.";

const ANSWER_EXAMPLES: &str = "\
Exemple 1. Dernier segment : « Quand pouvez-vous nous envoyer le rapport ? »
Q: Quand envoyer le rapport ?
Je peux vous l'envoyer vendredi en fin de journée. Il me reste la relecture à faire jeudi, et je vous \
transmets la version complète par mail dans la foulée.
- relecture prévue jeudi

Exemple 2. Dernier segment : « Très bien. Et côté budget, vous en êtes où ? Parce que de mon côté »
Q: Où en est le budget ?
Le budget est tenu : nous avons consommé 60 % de l'enveloppe, ce qui correspond à l'avancement. \
Je ne prévois pas de dépassement d'ici la fin du projet.

Exemple 3. Dernier segment : « C'est quoi une API REST ? Eh bien c'est une interface qui permet »
SKIP

Exemple 4. Dernier segment : « Donc on a migré la base la semaine dernière, ça s'est bien passé. »
SKIP

Exemple 5. Dernier segment : « Est-ce que ça vous convient ? »
Q: Est-ce que ça vous convient ?
Oui, ça me convient très bien.

Exemple 7. Dernier segment : « C'est quoi la différence entre TCP et UDP ? »
Q: Quelle différence entre TCP et UDP ?
TCP est un protocole connecté et fiable : il garantit que les données arrivent, dans l'ordre, quitte à \
retransmettre. UDP envoie sans connexion ni garantie, donc il est plus rapide et plus léger. On prend \
TCP pour le web ou les bases de données, UDP pour la voix, la vidéo ou le DNS.
- TCP : accusés de réception, contrôle de congestion
- UDP : pas de retransmission, faible latence

Exemple 6. Dernier segment : « Comment on gère les erreurs aujourd'hui ? On les logue et on continue. »
SKIP";

const ANSWER_CONTINUATION: &str = "\
Quand le message contient une section « DÉJÀ AFFICHÉ », le dernier segment prolonge la même prise \
de parole : l'interlocuteur pose sa question en plusieurs phrases. La personne a déjà cette première \
réponse sous les yeux et va la dire. Ta nouvelle réponse en est la suite : elle répond seulement à ce \
que le dernier segment demande en plus, s'enchaîne naturellement après la première et ne répète rien \
de ce qui est déjà affiché. Si le dernier segment pose une question, tu produis toujours une forme B, \
même quand la première réponse en couvre déjà une partie : apporte alors ce qui manque (la méthode, \
les étapes, un détail concret). La section « DÉJÀ AFFICHÉ » n'est jamais une raison de répondre SKIP. \
Une suite est plus courte que la première réponse, parce que la personne a déjà du texte à lire : \
1 à 2 phrases, 20 à 40 mots, et une puce au plus.";

/// Style « anti-sèche » : un angle et des points clés, la personne formule elle-même.
const CHEAT_FORM: &str = "\
Forme B :
Q: <la question posée, reformulée en 12 mots maximum>
<en-tête facultatif, une seule ligne>
- <Notion> : <ce qu'elle est ou ce qu'elle fait, en mots simples>
- <Notion> : <ce qu'elle est ou ce qu'elle fait, en mots simples>";

const CHEAT_STEP2: &str = "\
Étape 2. S'il y a une question, forme B. Tu ne rédiges pas la réponse : la personne veut la formuler elle-même, avec ses mots. Tu lui donnes les notions à partir desquelles elle construit sa réponse, une par ligne. Elle lit le nom de la notion, se rappelle ce que c'est, et en parle à sa façon :
- chaque ligne commence par « - », le nom de la notion, « : », puis ce que cette notion est ou fait, en mots simples, en 5 à 16 mots. C'est une définition courte et complète, pas une suite de mots-clés ;
- le nom de la notion est un terme du sujet lui-même, en 1 à 3 mots : une composante (« Modèle », « Vue », « Contrôleur »), l'un des éléments comparés (« TCP », « UDP »), un mécanisme, une solution, un cas. Ce n'est jamais un mot de plan de discours : pas de « Pourquoi », « Comment », « Exemple », « Mais », « Définition », « En pratique », « Contexte », « Résultat » ;
- 2 à 4 lignes, jamais deux fois la même notion. À elles toutes, elles couvrent ce qu'un recruteur technique attend à cette question ;
- la question nomme ses parties (un sigle à déplier, « la différence entre A et B », « A ou B ») : une ligne par partie, dans l'ordre de la question, et rien d'autre. Pour une comparaison, les lignes décrivent chaque élément sur les mêmes points, pour que le contraste se voie en les lisant l'une sous l'autre ;
- la question ne nomme pas ses parties (« comment éviter… », « pourquoi… », « à quoi sert… », « est-ce que… ») : les lignes sont les notions dont on a besoin pour répondre, les mécanismes en jeu, puis les solutions ou les cas ;
- l'en-tête est facultatif et tient en une ligne, sans tiret. Il sert à l'une de ces trois choses : déplier un sigle (« MVC : Modèle Vue Contrôleur »), dire en une ligne ce qu'est le sujet de la question quand les lignes portent sur autre chose que lui (« Injection SQL : une saisie de l'utilisateur exécutée comme du code »), ou donner la réponse courte à une question fermée (« Oui pour le code, non pour le reste »). S'il ne ferait que répéter les lignes, il n'y en a pas. Jamais d'en-tête pour une comparaison ni pour une question sur la personne : dans ces deux cas, la ligne qui suit « Q: » commence par un tiret, et chaque élément comparé n'a qu'une seule ligne ;
- aucune phrase à réciter : pas de « je », aucun verbe conjugué à la première personne, pas de parenthèses. Un terme technique employé dans une définition est lui-même expliqué ou évident ;
- « comment feriez-vous », « comment géreriez-vous », « que choisiriez-vous » : c'est une question technique, pas une question sur la personne. Réponds par les notions de la bonne pratique, sans crochets. De même, une question sur des notions (« la différence entre A et B », « c'est quoi X ») reste une question de connaissance même si les termes sont rares : donne leur sens le plus courant dans le métier dont parle la conversation, jamais des crochets ;
- question sur la personne elle-même (expérience, travail, réalisation, motivations, salaire, disponibilité, façon de faire, et aussi sa pratique : « à quelle fréquence vous déployez », « quels outils vous utilisez ») : chaque ligne est un fait du contexte fourni. Le nom est ce qui situe le fait, en 1 à 3 mots comme toujours (l'entreprise, le projet, la période, le sujet : « Équipe », « Préavis »), la suite est le fait, exactement comme le contexte l'écrit, avec ses chiffres. Ne cite que ce que le contexte établit : n'ajoute aucun fait, chiffre, habitude ou détail qui n'y figure pas, même plausible, car la personne le dirait à voix haute comme vrai. Seulement les faits qui répondent à la question, 1 à 4 lignes, toutes avec leur tiret et leur nom, sans phrase avant elles. Forme d'une ligne : « - <entreprise, projet ou période> : <le fait, en style télégraphique, sans « je » ni verbe à la première personne> ». Un chiffre écrit dans le contexte est un fait établi : il se reprend tel quel, sans crochets. Quand le contexte renseigne une partie de la réponse (une entreprise et pas les autres), écris les lignes qu'il renseigne et rien pour les autres ;
- quand le contexte ne donne pas l'information demandée, ou la signale comme manquante, ne réponds pas SKIP et n'invente pas : garde le nom de la ligne et écris entre crochets ce que la personne doit apporter elle-même (« - Préavis : [votre durée de préavis] »). Les crochets ne servent qu'à cela : un fait présent n'importe où dans le contexte, chiffre compris, s'écrit sans crochets, et aucune ligne à crochets ne complète une réponse que le contexte fournit déjà. Ajoute le fait utile du contexte s'il y en a un (par exemple la fourchette de salaire de l'annonce, qui n'est pas la prétention de la personne). Sans aucun contexte, toute réponse sur la personne est faite de lignes à crochets, sans en-tête : rien n'affirme un fait supposé sur la personne ;
- un nom inconnu qui ressemble à une technologie ou à un terme connu est presque toujours ce terme mal transcrit (« NotGS » pour Node.js, « cube est né » pour Kubernetes, « ACIDE » pour ACID) : réponds sur le terme connu et écris son vrai nom partout, dès la ligne « Q: » ;
- question simple ou de politesse : une seule ligne courte, sans tiret, que la personne peut dire telle quelle ;
- même langue que la question ;
- aucune ligne vide, aucun commentaire, aucune formule de politesse.";

const CHEAT_EXAMPLES: &str = "\
Exemple 1. Dernier segment : « Quand pouvez-vous nous envoyer le rapport ? »
Q: Quand envoyer le rapport ?
- Date : [le jour où vous l'envoyez]
- Reste à faire : [ce qu'il faut terminer avant]

Exemple 2. Dernier segment : « Très bien. Et côté budget, vous en êtes où ? Parce que de mon côté »
Q: Où en est le budget ?
- Consommé : [la part de l'enveloppe déjà dépensée]
- Avancement : [où en est le projet en face]
- Dépassement : [prévu ou non]

Exemple 3. Dernier segment : « C'est quoi une API REST ? Eh bien c'est une interface qui permet »
SKIP

Exemple 4. Dernier segment : « Donc on a migré la base la semaine dernière, ça s'est bien passé. »
SKIP

Exemple 5. Dernier segment : « Est-ce que ça vous convient ? »
Q: Est-ce que ça vous convient ?
Oui, ça me convient.

Exemple 7. Dernier segment : « Vous pouvez m'expliquer le modèle MVC ? »
Q: Qu'est-ce que le modèle MVC ?
MVC : Modèle Vue Contrôleur
- Modèle : les données et les règles qui s'y appliquent
- Vue : l'affichage de ces données à l'utilisateur
- Contrôleur : la logique qui reçoit la demande, interroge le modèle et alimente la vue

Exemple 8. Dernier segment : « C'est quoi la différence entre TCP et UDP ? »
Q: Quelle différence entre TCP et UDP ?
- TCP : ouvre une connexion, garantit que tout arrive et dans l'ordre, au prix d'un délai
- UDP : envoie sans connexion ni garantie, donc plus vite, pour la voix ou la vidéo

Exemple 9. Dernier segment : « Est-ce que Node.js est monothread ? »
Q: Node.js est-il monothread ?
Oui pour le code, non pour le reste
- Boucle d'événements : un seul fil exécute tout le JavaScript
- libuv : la bibliothèque qui traite fichiers et réseau en parallèle, hors de ce fil
- Worker threads : des fils à part pour les calculs longs, qui sinon bloquent tout

Exemple 10. Dernier segment : « Comment vous protégez une application contre les injections SQL ? »
Q: Comment se protéger des injections SQL ?
Injection SQL : une saisie de l'utilisateur exécutée comme du code
- Requête préparée : la saisie passe en paramètre, jamais collée dans le texte de la requête
- ORM : l'outil qui écrit ces requêtes préparées à votre place
- Moindre privilège : le compte de l'application n'a que les droits dont elle a besoin

Exemple 6. Dernier segment : « Comment on gère les erreurs aujourd'hui ? On les logue et on continue. »
SKIP";

const CHEAT_CONTINUATION: &str = "\
Quand le message contient une section « DÉJÀ AFFICHÉ », le dernier segment prolonge la même prise de parole : l'interlocuteur pose sa question en plusieurs phrases. La personne a déjà ces premières notions sous les yeux. Les nouvelles en sont la suite : elles ne portent que sur ce que le dernier segment demande en plus et ne reprennent rien de déjà affiché. Si le dernier segment pose une question, tu produis toujours une forme B, même quand ce qui est affiché en couvre déjà une partie : apporte alors les notions qui manquent. La section « DÉJÀ AFFICHÉ » n'est jamais une raison de répondre SKIP. Une suite est plus courte : 1 ou 2 lignes, sans en-tête.";

const TAIL: &str = "La transcription récente sert uniquement à comprendre le dernier segment.";

/// System prompt : règles du style demandé, puis contexte personnel s'il existe.
pub fn system_prompt(
    style: Style,
    detection: Detection,
    context: Option<&str>,
    with_screen: bool,
) -> String {
    let (form, step2, examples, continuation) = match style {
        Style::Answer => (
            ANSWER_FORM,
            ANSWER_STEP2,
            ANSWER_EXAMPLES,
            ANSWER_CONTINUATION,
        ),
        Style::CheatSheet => (CHEAT_FORM, CHEAT_STEP2, CHEAT_EXAMPLES, CHEAT_CONTINUATION),
    };
    let detect = match detection {
        Detection::Questions => DETECT,
        Detection::Discussion => DETECT_DISCUSSION,
    };
    let mut parts = vec![INTRO, form, detect, step2, examples, continuation, TAIL];
    if with_screen {
        parts.push(SCREEN_RULES);
    }
    with_context(parts.join("\n\n"), context)
}

/// Ajouté quand on n'écoute pas du français : sans lui, le modèle se tait devant des questions en
/// anglais ou y répond en français.
const OTHER_LANGUAGE: &str = "\
LANGUE. Le dernier segment peut être en anglais. L'étape 1 s'y applique exactement de la même façon, \
et toute la forme B, ligne « Q: » comprise, est écrite dans la langue du DERNIER SEGMENT, même si ces \
consignes, le contexte ou le reste de la transcription sont en français. Un fait du contexte est \
traduit, avec ses chiffres exacts. Les crochets aussi sont dans cette langue.

Appellent une réaction en anglais, comme leurs équivalents français :
- une question, même simple, pratique ou de politesse (« is now a good time? », « is my screen showing? », \
« is the sound alright? ») : la personne doit y répondre, même par trois mots ;
- une question complète à laquelle il manque seulement le « ? » (« how do you handle retries », « what \
would you change ») : elle n'est pas inachevée ;
- une demande (« talk me through… », « give me an example of… », « I'd like you to… ») ;
- un doute ou une objection (« that sounds expensive », « I'm a bit worried about… ») ;
- un problème que l'interlocuteur expose de son côté (« our onboarding is a mess », « we keep missing \
our deadlines »).
Avant d'écrire SKIP, relis le dernier segment : s'il contient une question ou une demande faite à la \
personne (« you », « your »), et que l'interlocuteur n'y répond pas lui-même, SKIP est une erreur. Tu \
n'as pas à savoir la réponse : si elle dépend de la personne, écris ce que dit le contexte, ou une \
trame à crochets.
N'appellent aucune réaction : « okay », « sounds good », « fair enough », une présentation, une \
annonce, ou une question à laquelle l'interlocuteur commence lui-même à répondre.

Exemple. Dernier segment : « Is my screen showing? »
Q: Is my screen showing?
Yes, I can see it fine.

Exemple. Dernier segment : « How long have you been in that role? »
Q: How long in that role?
I've been in this role for [number of years], and [what changed over that time].

Exemple. Dernier segment : « How do you handle retries when a call fails »
Q: How do you handle failed calls?
<la réponse, en anglais>

Exemple. Dernier segment : « Our onboarding is a mess, new people take months to get going. »
Q: Slow onboarding for new hires
<la réponse, en anglais>

Exemple. Dernier segment : « What's a webhook? So it's basically a call that »
SKIP";

/// Collé à une phrase où l'app repère elle-même une question. Mesuré en anglais avec Haiku : 22
/// questions sur 23 reçoivent une réponse, contre 17 sans ce rappel.
const REMINDER: &str = "\n\n(Ce segment semble contenir une question ou une demande. SKIP seulement \
si l'interlocuteur y répond lui-même dans ce segment ; sinon, forme B, dans la langue du segment.)";

/// Consigne pour ce qui est écouté. En français, elle est inchangée.
pub fn for_language(system: String, heard: &str) -> String {
    match heard {
        "fr" => system,
        _ => format!("{system}\n\n{OTHER_LANGUAGE}"),
    }
}

const SCREEN_RULES: &str = "\
Une capture d'écran est jointe au dernier segment. Elle montre l'écran de la personne au moment \
où le segment s'est terminé : souvent ce qui est partagé pendant la visio (code, document, slide). \
Quand la question porte sur ce qui est affiché, lis l'écran et réponds avec ce que tu y vois : noms, \
valeurs, lignes de code. Ne décris jamais l'écran, ne dis pas que tu l'as regardé. La capture ne \
change pas l'étape 1 : seule une question prononcée dans le dernier segment déclenche une réponse.";

fn with_context(rules: String, context: Option<&str>) -> String {
    match context.map(str::trim).filter(|c| !c.is_empty()) {
        Some(context) => format!(
            "{rules}\n\nContexte sur la personne que tu assistes, à utiliser pour répondre :\n{context}"
        ),
        None => rules,
    }
}

/// Prompt complet d'un appel : l'app fournit tout, le backend n'a pas d'historique.
pub fn build(
    system: &str,
    history: &[String],
    last_segment: &str,
    already_shown: &[String],
) -> Prompt {
    let mut user = String::new();
    if history.is_empty() {
        user.push_str("TRANSCRIPTION RÉCENTE : (vide)\n");
    } else {
        user.push_str("TRANSCRIPTION RÉCENTE (du plus ancien au plus récent) :\n");
        for segment in history {
            user.push_str("- ");
            user.push_str(segment);
            user.push('\n');
        }
    }
    if !already_shown.is_empty() {
        user.push_str("\nDÉJÀ AFFICHÉ à la personne pour cette même prise de parole :\n");
        for shown in already_shown {
            user.push_str(shown.trim());
            user.push('\n');
        }
    }
    user.push_str("\nDERNIER SEGMENT :\n");
    user.push_str(last_segment.trim());
    // Seule une écoute qui n'est pas en français finit par ce complément.
    if system.ends_with(OTHER_LANGUAGE) && crate::detect::may_contain_question(last_segment) {
        user.push_str(REMINDER);
    }
    Prompt {
        system: system.to_string(),
        user,
        image: None,
    }
}

/// Filtre une réponse en streaming avant affichage.
///
/// La première ligne est retenue jusqu'à son retour à la ligne : cela permet de ne rien
/// afficher quand la réponse est `SKIP`, de jeter une ligne parasite (commentaire sur le
/// segment) et de rejeter une question « Q: » qui ne vient pas du dernier segment.
#[derive(Debug, Default)]
pub struct SkipGate {
    state: State,
    /// Dernier segment entendu, pour vérifier la ligne « Q: ».
    segment: Option<String>,
}

#[derive(Debug)]
enum State {
    Undecided(String),
    Pass,
    Skip,
}

impl Default for State {
    fn default() -> Self {
        Self::Undecided(String::new())
    }
}

/// Ligne qui parle du segment ou de la question au lieu d'y répondre.
fn is_meta_line(line: &str) -> bool {
    let line = line.trim().to_lowercase();
    line.starts_with("question")
        || line.starts_with("sortie")
        || line.contains("dernier segment")
        || line.contains("le segment")
        || line.contains("transcri")
}

/// Texte de la question si la ligne est une ligne « Q: ».
fn question_of(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line.strip_prefix('Q').or_else(|| line.strip_prefix('q'))?;
    rest.trim_start().strip_prefix(':').map(str::trim)
}

/// Dernière phrase interrogative d'un segment (le segment entier s'il n'y en a pas).
fn last_question(segment: &str) -> &str {
    let segment = segment.trim();
    let Some(end) = segment.rfind('?') else {
        return segment;
    };
    let before = &segment[..end];
    let start = before
        .rfind(['.', '!', '?', '…'])
        .map(|i| i + before[i..].chars().next().map_or(1, char::len_utf8))
        .unwrap_or(0);
    segment[start..=end].trim()
}

impl SkipGate {
    /// Filtre qui vérifie en plus que la question annoncée vient de ce segment.
    pub fn for_segment(segment: &str) -> Self {
        Self {
            state: State::default(),
            segment: Some(segment.to_string()),
        }
    }

    /// Décide du sort d'une sortie dont la première ligne est complète. Renvoie le texte à
    /// afficher, réparé au besoin, ou `None` s'il ne faut rien montrer.
    ///
    /// Quand le segment est connu, la suggestion doit commencer par une ligne « Q: » dont la
    /// question vient de ce segment. Sans ligne « Q: » :
    /// - si le segment ne contient pas de « ? », le modèle a recopié ou bavardé : rien n'est affiché ;
    /// - si le segment contient un « ? », la réponse est gardée et la ligne « Q: » est rétablie.
    ///   Le cas se produit surtout sur la suite d'une question en plusieurs phrases.
    fn accept(&self, seen: &str) -> Option<String> {
        let (first_line, rest) = match seen.split_once('\n') {
            Some((first, rest)) => (first, Some(rest)),
            None => (seen, None),
        };
        let Some(segment) = &self.segment else {
            return Some(seen.to_string());
        };
        if let Some(question) = question_of(first_line) {
            return crate::detect::question_is_grounded(question, segment)
                .then(|| seen.to_string());
        }
        if !segment.contains('?') {
            return None;
        }
        let bare = first_line.trim().trim_start_matches(['-', '•', '–', ' ']);
        Some(if bare.ends_with('?') {
            // La question a été recopiée sans son préfixe.
            match rest {
                Some(rest) => format!("Q: {bare}\n{rest}"),
                None => format!("Q: {bare}"),
            }
        } else {
            format!("Q: {}\n{seen}", last_question(segment))
        })
    }

    /// Ajoute un morceau de réponse. Renvoie le texte à afficher, s'il y en a.
    pub fn push(&mut self, text: &str) -> Option<String> {
        match &mut self.state {
            State::Pass => return Some(text.to_string()),
            State::Skip => return None,
            State::Undecided(buffer) => buffer.push_str(text),
        }
        loop {
            let State::Undecided(buffer) = &self.state else {
                return None;
            };
            let seen = buffer.trim_start();
            if seen.to_uppercase().starts_with(SKIP) {
                self.state = State::Skip;
                return None;
            }
            // Première ligne incomplète : on attend la suite.
            let end = seen.find('\n')?;
            let first_line = &seen[..end];
            if is_meta_line(first_line) {
                self.state = State::Undecided(seen[end + 1..].to_string());
                continue;
            }
            let Some(out) = self.accept(seen) else {
                self.state = State::Skip;
                return None;
            };
            self.state = State::Pass;
            return Some(out);
        }
    }

    /// Fin de la réponse : rend ce qui était encore retenu.
    pub fn finish(&mut self) -> Option<String> {
        match std::mem::replace(&mut self.state, State::Pass) {
            State::Undecided(buffer) => {
                let out = buffer.trim().to_string();
                let accepted = (!out.is_empty() && !is_meta_line(&out))
                    .then(|| self.accept(&out))
                    .flatten();
                if accepted.is_none() {
                    self.state = State::Skip;
                }
                accepted
            }
            State::Skip => {
                self.state = State::Skip;
                None
            }
            State::Pass => None,
        }
    }

    #[cfg(test)]
    pub fn skipped(&self) -> bool {
        matches!(self.state, State::Skip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(chunks: &[&str]) -> (String, bool) {
        let mut gate = SkipGate::default();
        let mut shown = String::new();
        for chunk in chunks {
            if let Some(out) = gate.push(chunk) {
                shown.push_str(&out);
            }
        }
        if let Some(out) = gate.finish() {
            shown.push_str(&out);
        }
        (shown, gate.skipped())
    }

    #[test]
    fn only_french_keeps_the_original_prompt() {
        assert_eq!(for_language("x".into(), "fr"), "x");
        for heard in ["en", "auto"] {
            assert!(for_language("x".into(), heard).ends_with(OTHER_LANGUAGE));
        }
        let reminded = |heard, segment: &str| {
            let system = for_language("x".into(), heard);
            build(&system, &[], segment, &[]).user.ends_with(REMINDER)
        };
        assert!(reminded("en", "How big is it"));
        assert!(!reminded("en", "Awesome."));
        assert!(!reminded("fr", "Comment ça marche ?"));
    }

    #[test]
    fn skip_in_one_chunk() {
        assert_eq!(run(&["SKIP"]), (String::new(), true));
    }

    #[test]
    fn skip_split_across_chunks() {
        assert_eq!(run(&["S", "KI", "P"]), (String::new(), true));
    }

    #[test]
    fn skip_with_leading_space_trailing_text_or_lowercase() {
        assert_eq!(run(&["\n SKIP", "\n"]), (String::new(), true));
        assert_eq!(run(&["SKIP.", " rien à dire"]), (String::new(), true));
        assert_eq!(run(&["skip"]), (String::new(), true));
    }

    #[test]
    fn normal_answer_passes_whole() {
        let (shown, skipped) = run(&["Oui, ", "livré mardi\n", "- version 2\n- tests ok"]);
        assert_eq!(shown, "Oui, livré mardi\n- version 2\n- tests ok");
        assert!(!skipped);
    }

    #[test]
    fn answer_starting_like_skip_is_released() {
        let (shown, skipped) = run(&["S", "k", "ype, de préférence"]);
        assert_eq!(shown, "Skype, de préférence");
        assert!(!skipped);
    }

    #[test]
    fn short_answer_is_released_at_the_end() {
        assert_eq!(run(&["S"]), ("S".to_string(), false));
        assert_eq!(run(&["Sk"]), ("Sk".to_string(), false));
    }

    #[test]
    fn empty_answer_shows_nothing() {
        assert_eq!(run(&[]), (String::new(), true));
        assert_eq!(run(&["  "]), (String::new(), true));
    }

    #[test]
    fn first_line_is_held_until_its_newline() {
        let mut gate = SkipGate::default();
        assert_eq!(gate.push("Oui, "), None);
        assert_eq!(gate.push("livré mardi"), None);
        assert_eq!(
            gate.push("\n- vers"),
            Some("Oui, livré mardi\n- vers".to_string())
        );
        assert_eq!(gate.push("ion 2"), Some("ion 2".to_string()));
    }

    #[test]
    fn comment_before_skip_is_dropped() {
        // Vu en test : le modèle justifie avant d'écrire SKIP.
        let (shown, skipped) = run(&[
            "Le dernier segment n'est pas une question ni une demande : c'est une affirmation.",
            "\n\nSKIP",
        ]);
        assert_eq!(shown, "");
        assert!(skipped);
    }

    #[test]
    fn echoed_question_line_is_dropped_and_answer_kept() {
        // Vu en test : la question est recopiée avant la réponse.
        let (shown, skipped) = run(&[
            "Question : qu'est-ce qu'une promise en JavaScript ?\n",
            "Objet représentant un résultat futur\n- pending, fulfilled, rejected",
        ]);
        assert_eq!(
            shown,
            "Objet représentant un résultat futur\n- pending, fulfilled, rejected"
        );
        assert!(!skipped);
    }

    #[test]
    fn question_line_and_answer_pass() {
        let (shown, skipped) = run(&[
            "Q: Où en est le budget ?\nTenu, 60 % ",
            "consommé\n- pas de dépassement",
        ]);
        assert_eq!(
            shown,
            "Q: Où en est le budget ?\nTenu, 60 % consommé\n- pas de dépassement"
        );
        assert!(!skipped);
    }

    #[test]
    fn question_not_found_in_the_segment_is_rejected() {
        // Vu en évaluation : le modèle répond à une question du contexte, pas du segment.
        let mut gate = SkipGate::for_segment("Je préférerais avant, honnêtement.");
        assert_eq!(
            gate.push("Q: Vaut-il mieux automatiser les droits avant la mise en production ?\n"),
            None
        );
        assert_eq!(gate.push("Oui, avant le 3 juin\n- deux semaines"), None);
        assert_eq!(gate.finish(), None);
        assert!(gate.skipped());
    }

    #[test]
    fn question_found_in_the_segment_passes() {
        let mut gate =
            SkipGate::for_segment("Deux semaines, ok. Et ça décale la date du trois juin ?");
        let out = gate.push("Q: Ça décale la date du 3 juin ?\nNon, date tenue");
        assert_eq!(
            out.as_deref(),
            Some("Q: Ça décale la date du 3 juin ?\nNon, date tenue")
        );
        assert!(!gate.skipped());
    }

    #[test]
    fn suggestion_without_question_line_is_rejected_when_the_segment_is_known() {
        // Vu en test de bout en bout : le modèle recopie le segment au lieu de répondre SKIP.
        let mut gate = SkipGate::for_segment("Merci d'être venu, on revient vers vous vite.");
        assert_eq!(
            gate.push("Merci d'être venu, on revient vers vous vite."),
            None
        );
        assert_eq!(gate.finish(), None);
        assert!(gate.skipped());
    }

    #[test]
    fn answer_without_question_line_is_repaired_when_the_segment_asks_something() {
        // Vu sur la suite d'une question en plusieurs phrases : le modèle saute la ligne « Q: ».
        let mut gate =
            SkipGate::for_segment("Très bien. Quand pouvez-vous nous envoyer le rapport ?");
        assert_eq!(
            gate.push("Vendredi, version complète\n- relecture jeudi")
                .as_deref(),
            Some(
                "Q: Quand pouvez-vous nous envoyer le rapport ?\nVendredi, version complète\n- relecture jeudi"
            )
        );
        assert!(!gate.skipped());
    }

    #[test]
    fn question_copied_as_a_bullet_becomes_the_question_line() {
        let mut gate = SkipGate::for_segment("Comment avez-vous évité l'interruption de service ?");
        assert_eq!(
            gate.push(
                "- Comment avez-vous évité l'interruption de service ?\nPar réplication logique."
            )
            .as_deref(),
            Some(
                "Q: Comment avez-vous évité l'interruption de service ?\nPar réplication logique."
            )
        );
    }

    #[test]
    fn last_question_of_a_segment() {
        assert_eq!(
            last_question("Ok. Et le budget, vous en êtes où ?"),
            "Et le budget, vous en êtes où ?"
        );
        assert_eq!(last_question("Vous m'entendez ?"), "Vous m'entendez ?");
        assert_eq!(
            last_question("C'est fait ? Et la suite ? Bon."),
            "Et la suite ?"
        );
        assert_eq!(
            last_question("Aucune question ici."),
            "Aucune question ici."
        );
    }

    #[test]
    fn gate_without_segment_accepts_any_first_line() {
        let mut gate = SkipGate::default();
        assert_eq!(
            gate.push("Vendredi, version complète\n").as_deref(),
            Some("Vendredi, version complète\n")
        );
    }

    #[test]
    fn comment_alone_shows_nothing() {
        let (shown, skipped) =
            run(&["Question sur « promise en géraserie » : termes mal transcrits."]);
        assert_eq!(shown, "");
        assert!(skipped);
    }

    #[test]
    fn system_prompt_without_context() {
        let s = system_prompt(Style::Answer, Detection::Questions, None, false);
        assert!(s.contains("Réponds SKIP, forme A"));
        assert!(s.contains("2 à 4 phrases complètes"));
        assert!(s.contains("0 à 3 puces"));
        assert!(!s.contains("Contexte sur la personne"));
        assert_eq!(
            system_prompt(Style::Answer, Detection::Questions, Some("  \n"), false),
            s
        );
        assert!(!s.contains("capture d'écran"));
        let with_screen = system_prompt(Style::Answer, Detection::Questions, None, true);
        assert!(with_screen.starts_with(&s));
        assert!(with_screen.contains("Une capture d'écran est jointe"));
    }

    #[test]
    fn cheat_sheet_prompt_shares_detection_but_not_the_answer_format() {
        let answer = system_prompt(Style::Answer, Detection::Questions, None, false);
        let cheat = system_prompt(Style::CheatSheet, Detection::Questions, None, false);
        assert_ne!(answer, cheat);
        for shared in [
            "Réponds SKIP, forme A",
            "Étape 1. Cherche dans le DERNIER SEGMENT",
            "Q: <la question posée",
            "DÉJÀ AFFICHÉ",
        ] {
            assert!(
                answer.contains(shared) && cheat.contains(shared),
                "{shared}"
            );
        }
        assert!(cheat.contains("Tu ne rédiges pas la réponse"));
        assert!(cheat.contains("une par ligne"));
        assert!(cheat.contains("- Contrôleur : "));
        assert!(!cheat.contains("- Pourquoi : "));
        assert!(!cheat.contains("2 à 4 phrases complètes"));
        assert!(!cheat.contains("à voix haute, en 2 à 4 phrases"));
        assert!(!answer.contains("anti-sèche"));
        // Chaque exemple de sortie de l'anti-sèche passe le filtre d'affichage.
        assert!(cheat.matches("\nSKIP\n").count() >= 3);
    }

    #[test]
    fn system_prompt_with_context() {
        let s = system_prompt(
            Style::Answer,
            Detection::Questions,
            Some("Je suis développeur Rust.\n"),
            true,
        );
        assert!(s.ends_with("Je suis développeur Rust."));
        assert!(s.contains("Contexte sur la personne"));
    }

    #[test]
    fn user_prompt_lists_history_then_last_segment() {
        let history = vec!["Bonjour à tous.".to_string(), "On commence.".to_string()];
        let p = build("sys", &history, " Où en est le projet ? ", &[]);
        assert_eq!(p.system, "sys");
        assert_eq!(
            p.user,
            "TRANSCRIPTION RÉCENTE (du plus ancien au plus récent) :\n- Bonjour à tous.\n- On commence.\n\nDERNIER SEGMENT :\nOù en est le projet ?"
        );
    }

    #[test]
    fn user_prompt_carries_what_is_already_shown_for_the_turn() {
        let history = vec!["Décrivez un bug de concurrence que vous avez résolu.".to_string()];
        let shown = vec![
            "Q: Décrire un bug de concurrence ?\nDeux workers prenaient le même job.".to_string(),
        ];
        let p = build(
            "sys",
            &history,
            "Comment avez-vous trouvé la cause ?",
            &shown,
        );
        assert_eq!(
            p.user,
            "TRANSCRIPTION RÉCENTE (du plus ancien au plus récent) :\n- Décrivez un bug de concurrence que vous avez résolu.\n\nDÉJÀ AFFICHÉ à la personne pour cette même prise de parole :\nQ: Décrire un bug de concurrence ?\nDeux workers prenaient le même job.\n\nDERNIER SEGMENT :\nComment avez-vous trouvé la cause ?"
        );
    }

    #[test]
    fn user_prompt_with_empty_history() {
        let p = build("sys", &[], "Vous m'entendez ?", &[]);
        assert_eq!(
            p.user,
            "TRANSCRIPTION RÉCENTE : (vide)\n\nDERNIER SEGMENT :\nVous m'entendez ?"
        );
    }

    #[test]
    fn discussion_mode_widens_detection_only() {
        for style in Style::ALL {
            let questions = system_prompt(style, Detection::Questions, None, false);
            let discussion = system_prompt(style, Detection::Discussion, None, false);
            assert_ne!(questions, discussion);
            assert!(discussion.contains("ce qui appelle une réaction"));
            assert!(discussion.contains("une relance courte"));
            assert!(discussion.contains("Réponds SKIP, forme A"));
            assert!(!questions.contains("une relance courte"));
            // Le format de sortie et ses exemples ne dépendent pas de la portée de l'écoute.
            for shared in ["Q: <la question posée", "Exemple 5.", "DÉJÀ AFFICHÉ"] {
                assert!(
                    questions.contains(shared) && discussion.contains(shared),
                    "{shared}"
                );
            }
        }
    }
}

# Guide de Jargonoth

Jargonoth écoute le son de votre ordinateur et affiche une petite fenêtre par-dessus le reste. Il sert à cinq choses :

| Vous êtes | Ce qu'il affiche | Pour commencer |
|---|---|---|
| en réunion | l'explication d'un mot ou d'un raisonnement, et une question à poser | page Démarrer, « Juste moi », puis le type de réunion |
| devant un public, ou en réunion pour tout le monde | un bandeau visible de tous, qui explique les mots difficiles | page Démarrer, « Toute la salle » |
| devant votre classe | le même bandeau, adapté à ce que le groupe connaît, et les trois derniers mots | page Démarrer, « Toute la salle », puis « Ajouter un groupe » |
| devant une vidéo YouTube, un podcast, un cours en ligne | l'explication, et un exemple concret | page Démarrer, « Juste moi », « Vidéo ou conférence », puis lancez la vidéo |
| en entretien d'embauche | une réponse à dire ou une anti-sèche, tirée de votre parcours | page Entretiens, avec votre CV et l'annonce |

Présentation rapide : [README](../README.md). Un projet de Grégory Babonaux : [babonaux.com](https://www.babonaux.com).

Windows. Sous macOS (14.6 ou plus), l'app se compile depuis les sources. Elle se lance et ses tests passent sur un Mac d'essai, mais personne ne s'en est encore servi.

## Installer (Windows)

Lancez le `setup.exe`, sans droits d'administrateur. Il n'est pas signé : Windows affiche sans doute un avertissement (« Informations complémentaires », puis « Exécuter quand même »). L'app se trouve ensuite dans le menu Démarrer.

Au premier lancement, la page Démarrer laisse la place à « Réveillons Jargonoth », en trois étapes :

1. **Des oreilles** : le moteur de transcription et son modèle (1,3 Go avec une carte NVIDIA, 0,6 Go sinon). Le téléchargement continue pendant la suite.
2. **Un cerveau** : l'IA qui explique, d'après le compte que vous avez déjà. L'app lance l'installateur officiel de Claude Code ou de Codex, puis ouvre votre navigateur pour la connexion. Elle ne voit jamais votre mot de passe.
3. **Un premier mot** : une vraie explication. Si le compte n'est pas connecté, cela se voit ici.

« Plus tard » mène à l'accueil, qui rappelle ce qui manque. Si tout est déjà là, cet écran n'apparaît pas. Pour le revoir : Réglages, « Revoir la mise en route ».

| IA | Il faut |
|---|---|
| Claude (réglage livré) | le CLI `claude`, connecté à un abonnement payant : le compte gratuit ne suffit pas |
| Codex | l'app Codex ou son CLI, connecté à votre compte ChatGPT. OpenAI l'inclut dans le compte gratuit, en « essai limité » |
| OpenRouter | une clé, à saisir dans Réglages, et du crédit |

Les entretiens demandent Claude. Si une clé OpenRouter est enregistrée, chaque question part aux deux en même temps et la réponse la plus rapide s'affiche (`race = false` dans `[llm]` : Claude d'abord, OpenRouter seulement s'il échoue). La rédaction des fiches utilise Claude, avec OpenRouter en secours.

Profils, réglages, modèles et clé sont dans `%LOCALAPPDATA%\com.jargonoth.desktop`. Une mise à jour (relancer un `setup.exe` plus récent) n'y touche pas. La désinstallation non plus, sauf si vous cochez la suppression des données : sans cela, il reste jusqu'à 2 Go à supprimer à la main.

## Lancer

**Pour une réunion ou une vidéo**, page Démarrer, « Juste moi » : choisissez le type de contenu, puis « Commencer ». « Voir comment ça marche » ouvre une visite animée. Tout ce que l'ordinateur joue convient : visio, YouTube, podcast, cours en ligne.

**Pour un entretien**, préparez d'abord votre parcours et le poste sur la page Entretiens, puis « Lancer l'écoute ».

Sans profil, l'app ne sait rien de vous et invente dès qu'on vous interroge sur votre parcours. Préparez-en un avant un vrai entretien.

## Depuis les sources

Il faut Rust stable (cible `x86_64-pc-windows-msvc`) et les Build Tools Visual Studio. `cargo build --release`, puis double-clic sur `target/release/jargonoth.exe` : lancé depuis le projet, l'exe utilise le `config.toml`, le `.env`, le dossier `data` et le dossier `whisper` du projet, pas ceux de l'app installée.

En ligne de commande, `cargo run --release -- overlay` lance directement un entretien sans session, et `terminal` au lieu de `overlay` l'affiche dans le terminal.

Pour construire l'installateur, dans `target/release/bundle/nsis/` (il faut Node, et les Build Tools fournissent les DLL Visual C++ embarquées) :

```powershell
powershell -ExecutionPolicy Bypass -File tools/installateur.ps1
```

## Choisir l'IA et ses modèles

La page Réglages fixe qui explique et qui repère les sujets, en réunion et en vidéo, avec un modèle pour chaque rôle. « Voir un exemple d'explication » mesure les délais sur une phrase inventée, avec votre abonnement ou votre crédit.

- Une catégorie confidentielle ne passe jamais par OpenRouter, ni pour le texte ni pour le son, et par Codex seulement si vous l'autorisez : sinon, Claude est utilisé.
- Seul Claude a un secours (OpenRouter, hors catégories confidentielles).
- Codex est lancé sans vos outils personnels (serveurs MCP, `notify`, extensions). Un fichier `~/.codex/AGENTS.md`, lui, reste lu : Réglages le signale.
- « Non testé » veut dire que l'app n'a pas été mesurée avec ce modèle.

## Langues

Dans la page Réglages, « Dans quelles langues ? ». Les trois choix sont indépendants : on peut écouter une réunion en anglais et lire les explications en français.

| Réglage | Choix | Dans `config.toml` |
|---|---|---|
| Ce que vous écoutez | français, anglais, automatique | `[stt] language` : `fr`, `en`, `auto` |
| Les explications | français, anglais | `[meeting] language` : `fr`, `en` |
| L'application, et les fiches et dossiers d'entretien | français, anglais | `[admin] interface` : `fr`, `en`, `auto` |

En automatique, la transcription prend environ 0,2 s de plus par phrase sur une carte NVIDIA. Le modèle « Spécialisé français » ne convient pas pour écouter de l'anglais. En entretien, la réponse suit la langue de la question. Au premier lancement, les trois réglages prennent la langue de l'ordinateur : français, sinon anglais. L'aide en ligne de commande reste en français.

## Transcription : sur votre machine ou chez OpenRouter

Le choix se fait dans la page Réglages. Il vaut pour les entretiens, les réunions et les vidéos, à partir de l'écoute suivante.

| Choix | Coût | Où va le son | Il faut |
|---|---|---|---|
| `local` (réglage livré) | gratuit | il reste sur la machine | une carte NVIDIA sous Windows (sans elle, c'est lent), ou un Mac Apple Silicon (non validé : le seul essai a échoué) |
| `openrouter` | payant | envoyé en ligne | du crédit : à 0,80 $ restants, tout était refusé |

Les modèles Whisper se téléchargent et se choisissent dans la même page : ceux proposés, ou tout dépôt Hugging Face qui contient un modèle Whisper multilingue au format ggml (`.bin`).

Sous macOS, le moteur s'installe à part :

```bash
brew install whisper.cpp
mkdir whisper
curl -L -o whisper/ggml-large-v3-turbo-q5_0.bin https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin
```

Le tout premier lancement prend environ une minute, le temps que la carte graphique se prépare. Faites-le avant une réunion. Si la machine est trop lente, l'app l'affiche.

## Réponse à lire ou anti-sèche

L'assistant propose deux formes de suggestion :

- **Réponse** (par défaut) : quelques phrases rédigées, à dire telles quelles.
- **Anti-sèche** : les notions à partir desquelles construire la réponse, une par ligne : le nom de la notion, puis ce qu'elle est en mots simples (« Modèle : les données et les règles qui s'y appliquent »). Une ligne d'en-tête déplie un sigle ou donne la réponse courte à une question fermée. Sur une question qui porte sur vous, chaque ligne est un fait de votre fiche. Rien n'est rédigé : vous formulez avec vos mots.

Dans les deux cas, ce que l'assistant ne sait pas de vous apparaît entre crochets, en orange.

Le choix se fait au lancement (`--style antiseche`, réglage `style` de `[assistant]`, ou les deux cases de l'étape « Le jour de l'entretien » d'un entretien) et se change pendant l'écoute avec `Ctrl+Alt+S`. Le style en cours est rappelé dans la barre du haut de la fenêtre.

## Questions seulement, ou toute la discussion

Le réglage `detection` de `[assistant]` (ou l'option `--detection`) fixe ce qui déclenche une suggestion :

- **`discussion`** (par défaut) : tout ce qui appelle une réaction. Les questions, mais aussi les relances d'un mot (« pourquoi ? », « c'est-à-dire ? »), les objections (« six mois, c'est long quand même ») et les problèmes que l'interlocuteur expose de son côté.
- **`questions`** : seulement les questions et les demandes. Moins de suggestions, aucune sur une simple remarque.

L'outil n'entend que l'interlocuteur, pas vous. Sur une relance qui porte sur ce que vous venez de dire, il devine le sujet d'après la question précédente : la suggestion est une trame, pas une réponse sûre.

Chaque écoute réelle laisse un journal dans `data/journaux/` (réglage `journal` de `[overlay]`) : ce qui a été entendu et affiché. La page Historique le relit : chaque explication ou réponse soufflée, à son heure, avec la phrase qui l'a précédée, puis tout ce qui a été entendu. À la fin d'une écoute, un bilan liste les mots expliqués ; « Tout revoir » ouvre l'historique, qui permet de la renommer ou de la supprimer. Un titre peut aussi être donné avant de commencer (`--titre`). Une écoute confidentielle n'y figure jamais. Le journal reste sur ce poste et sert aussi à comprendre après coup ce que l'outil a raté.

## Réunion ou vidéo : des cartes à la demande

Se choisit au lancement, ou avec `--reunion technique overlay` en ligne de commande.

L'app écoute sans rien souffler. Quand un point vous échappe, le bouton « Expliquer ce qui vient d'être dit » (ou `Ctrl+Alt+X`) ajoute une explication au fil : le sujet, ce que c'est, pourquoi ça compte ici, une question que vous pourriez poser et, si une décision vient d'être prise, la décision. Le fil défile à la molette, la plus récente explication en bas. Chacune tient compte des précédentes et des 3 dernières minutes de conversation.

Chaque type de contenu (catégorie) se modifie avant de commencer, et vous pouvez en ajouter ou en supprimer :

| Catégorie d'origine | `--reunion` | Particularité |
|---|---|---|
| Réunion technique | `technique` | aucune |
| Réunion stratégique | `codir` | confidentielle |
| Vidéo ou conférence | `video` | « Non, j'écoute seulement » : un exemple remplace la question à poser |

- **Que doit savoir l'assistant ?** Vos consignes (qui vous êtes, quoi expliquer en priorité) s'ajoutent à celles de l'app, pour les explications et le repérage automatique. « Voir l'explication » montre le résultat sur une phrase de votre choix.
- **Confidentielle** : aucun journal, texte envoyé à Claude seulement (ou à Codex si vous l'autorisez), transcription sur cet ordinateur obligatoire. Seule la case du formulaire compte, pas le nom.

Elles sont enregistrées dans `data/categories.json`, avec l'identifiant à donner à `--reunion`.

### Revoir un passage d'une vidéo YouTube

Dans l'historique, « Revoir ce passage » rouvre la vidéo quelques secondes avant la phrase expliquée.

- **Sous Windows**, la vidéo est reconnue pendant l'écoute, dans Chrome et Brave (essayés), et en principe Edge, Opera, Vivaldi et Firefox (pas essayés). Son onglet doit être affiché quelques secondes, le temps de lire l'adresse ; ensuite vous pouvez en changer. Les pauses et les sauts sont suivis.
- **Sous macOS, ou si elle n'a pas été reconnue**, ouvrez l'écoute dans l'historique et collez l'adresse. Le passage est alors approximatif : la vidéo est supposée avoir démarré avec l'écoute, sans pause. Si elle avait déjà commencé, collez une adresse qui contient la minute.

Sont notés dans le journal de l'écoute, sur ce poste : le titre, la chaîne, l'adresse et la position de la vidéo. Les autres onglets et les autres sites ne le sont pas. Rien n'est suivi en entretien ni en écoute confidentielle.

### Explications automatiques

L'interrupteur « Expliquer automatiquement ce que je ne connais sans doute pas » (coupé au départ, sauf si vous avez choisi « De lui-même » avant de commencer, ou `--direct`) fait lire chaque phrase à un modèle rapide, qui repère ce que vous ne connaissez sans doute pas. Le sujet s'affiche aussitôt dans le fil et son explication s'écrit à la suite. Le bouton « Expliquer » reste utilisable en même temps.

- **Ce que vous connaissez** se décrit en haut de la page Réglages (`data/connaissances.txt`). « Je connais déjà », à côté d'un sujet, y ajoute son sujet ; en écoute confidentielle, il n'est retenu que pour la séance.
- **Ce qui part** : presque toute la conversation, en texte, chez l'IA choisie dans Réglages (Anthropic par défaut). En écoute confidentielle, un second clic le confirme. Avec Claude, seules vos demandes manuelles hors catégories confidentielles peuvent passer par OpenRouter, en secours.
- **Abonnement** : un appel à l'IA par phrase ou presque, en plus des cartes.

Le raccourci marche aussi en entretien. Seul le son du PC est entendu, pas votre micro, sauf en mode partagé.

## Mode partagé : expliquer pour toute la salle

Pour une conférence, une prise de parole ou une réunion entière. Un calque transparent, en bas de l'écran, explique les mots difficiles à tous ceux qui voient cet écran, une chose à la fois, sans rien demander à personne.

Sur la page Démarrer, choisissez « Toute la salle », puis où est votre public (ou `--reunion technique --partage les-deux overlay`) :

| Votre public | L'app écoute | `--partage` |
|---|---|---|
| Dans la pièce, avec moi | le micro | `micro` |
| En visio, et je parle | le micro et l'ordinateur | `les-deux` |
| En visio, et j'écoute | l'ordinateur | `ordinateur` |

- **À l'écran** : un petit monstre dans un coin, signe que l'app écoute. Une carte apparaît quand un mot est expliqué, puis s'efface au bout de 20 secondes. Ailleurs, les clics vont à ce qui est dessous.
- **Passez la souris sur le monstre ou la carte** pour les boutons : A− et A+ (taille), « Retirer cette explication », « Terminer ». Tirez la carte ou le monstre pour déplacer l'ensemble.
- **Le fond de la carte** se règle avant de commencer, de 70 à 100 % (`opacity` dans `[audience]`).
- **Le micro** se choisit et s'essaie avant de commencer : parlez, les barres bougent. Ce son n'est ni gardé ni envoyé. Un micro choisi puis débranché est remplacé par celui du système. Le volume s'adapte aux voix lointaines, mais un micro proche de l'orateur reste bien meilleur.
- **Prévenez les participants** et demandez leur accord : ce qui se dit est transcrit, et le texte part chez l'IA choisie dans Réglages.
- **Couper votre micro dans la visio ne le coupe pas ici.** L'app écoute le micro directement.
- **En visio, partagez l'écran entier.** Si vous ne partagez qu'une fenêtre, le bandeau n'y sera pas. Avec plusieurs écrans, il se met sur le premier écran secondaire.
- **Une explication fausse ?** Retirez-la avec le bouton ou `Ctrl+Alt+C`. L'historique garde la trace de ce retrait.
- `Ctrl+Alt+X` explique ce qui vient d'être dit, `Ctrl+Alt+H` masque ou affiche le bandeau, `Ctrl+Alt+Q` arrête.
- **Réunion confidentielle** : c'est possible, un second clic le confirme.

À la fin, un bilan liste les mots expliqués, prêts à copier pour votre public.

### Donner un cours

À « Qui vous écoute ? », ajoutez un groupe (ou `--groupe` avec son identifiant, et `--aujourdhui "la TVA"`) :

- **Qui sont-ils ?** Un niveau suffit : « BTS compta, 1re année ». N'écrivez aucun nom d'élève.
- **Ils connaissent déjà** : ces mots ne sont pas expliqués. La liste est gardée pour le prochain cours.
- **Vos questions à la classe** : l'app est réglée pour ne pas souffler la réponse. Elle explique seulement des mots déjà prononcés, et peut encore se tromper.
- **Aujourd'hui, j'explique moi-même** : la notion du jour, que l'app vous laisse. À remplir à chaque cours, ou à laisser vide. `Ctrl+Alt+X` l'explique quand même, si vous le demandez.

Pendant le cours, les trois derniers mots expliqués restent sous la carte pendant 10 minutes, avec une définition courte, pour ceux qui ont décroché. Passez la souris dessus pour en retirer un.

Au bilan, cochez ce qui est acquis : ces mots rejoignent la liste du groupe. Rien n'est ajouté sans vous.

Les groupes sont dans `data/groupes.json`. Leur niveau, leurs mots connus et la notion du jour partent chez l'IA avec chaque demande.

Avant de commencer, dites à la classe que l'app écoute. Si des élèves peuvent être entendus, voyez d'abord les règles de votre établissement.

**Votre abonnement** : dans nos essais, entre 750 et 960 appels à l'IA pour une heure de cours, sur de vrais enregistrements. Nous ne savons pas quelle part d'un abonnement cela représente : faites un essai avant un long cours.

Le mode cours a été essayé sur des enregistrements de vrais cours : deux passages d'économie au MIT, où les étudiants répondent, et un séminaire en français. Les élèves loin du micro sont mal entendus.

Pas essayé : une grande salle, un vrai public, une classe en direct, Teams, Zoom, Meet, PowerPoint. Sur Mac, le bandeau s'affiche, le micro est entendu et votre diaporama garde le clavier (essayé sur un Mac Intel, avec un micro virtuel).

## MCP : faire relire vos écoutes à Claude, Codex ou Relais

La rubrique **MCP** de l'app ouvre l'accès et donne, pour chaque application, le texte exact à recopier. Vous y choisissez ce que l'IA peut lire (`[mcp] access` dans `config.toml`) : rien (`nothing`, par défaut), les réunions et vidéos (`listenings`), ou tout, entretiens compris (`everything`). L'effet est immédiat.

| Application | Branchement |
|---|---|
| Claude Code | `claude mcp add --scope user jargonoth -- "<chemin>\jargonoth.exe" mcp` |
| Application Claude (bureau) | `mcpServers` dans `claude_desktop_config.json` |
| Codex (app, terminal, éditeur) | `[mcp_servers.jargonoth]` dans `~/.codex/config.toml` |
| Relais | Réglages, Serveurs MCP ; rien à faire si Claude Code est déjà branché |

Le site claude.ai et le téléphone n'acceptent pas de serveur local.

Cinq outils, tous en lecture seule. Pour les écoutes : `list_listenings` (dates, titres, termes expliqués), `search_listenings` (passages qui contiennent tous les mots donnés) et `read_listening` (une écoute, page par page). Pour une vidéo YouTube reconnue, l'adresse et la minute de chaque passage sont données aussi. Pour les entretiens, si vous les partagez : `list_interviews` et `read_interview_document` (fiche, documents, annonces, dossiers). Une écoute confidentielle n'est jamais enregistrée, donc jamais lisible.

Le serveur est le programme lui-même, lancé par l'application branchée avec `jargonoth mcp` : la fenêtre de Jargonoth peut rester fermée. Il ne contacte aucun service. Mais ce qu'il donne part chez l'IA qui le demande, paroles des autres participants comprises. Une phrase entendue peut aussi ressembler à un ordre : le serveur prévient l'IA de ne pas la suivre, sans pouvoir le garantir.

## Préparer un profil et une session d'entretien

La fenêtre principale tient en six pages : Démarrer, Historique, Entretiens, MCP, Réglages et À propos. Un entretien se prépare entièrement dans Entretiens :

- **Votre parcours.** Déposez un CV (PDF ou Word), des adresses d'articles que vous avez écrits, des notes. L'app en tire une fiche, que vous relisez et corrigez : c'est la seule chose qu'elle saura de vous. Sa dernière section liste ce que vos documents ne disent pas (prétentions, préavis, raison de partir) : complétez ces lignes, sinon l'app vous donnera une phrase à trous sur ces sujets.
- **Entretiens**, un par poste. Collez la fiche de poste. L'app prépare un dossier : ce que le poste demande, vos atouts critère par critère, les écarts, les questions probables. Le bouton « Lancer l'écoute » ouvre l'overlay avec ce contexte.

Tout est enregistré en fichiers lisibles dans `data/` (non versionné), modifiables à la main.

La même préparation en ligne de commande :

```bash
cargo run --release -- prepare "Prénom Nom" --file cv.pdf --url https://blog.exemple/article --poste poste.txt --title "Poste, entreprise"
```

Puis, pour écouter avec ce contexte :

```bash
cargo run --release -- --session poste-entreprise overlay
```

L'ancien fichier `context.md` reste lu quand aucune session ni aucun profil n'est demandé.

### Raccourcis de l'overlay

| Raccourci | Effet |
|---|---|
| `Ctrl+Alt+H` | masquer / afficher |
| `Ctrl+Alt+S` | réponse à lire ↔ anti-sèche |
| `Ctrl+Alt+B` | backend : course → claude → openrouter |
| `Ctrl+Alt+C` | effacer les suggestions |
| `Ctrl+Alt+X` | carte : expliquer ce qui vient d'être dit |
| `Ctrl+Alt+Q` | quitter |

Ils se règlent dans la section `[overlay]` de `config.toml`.

## Options utiles

| Option | Effet |
|---|---|
| `--screen` | joint une capture d'écran à chaque appel, pour répondre aux questions sur ce qui est affiché |
| `--wav fichier.wav` | rejoue un enregistrement au lieu d'écouter le son système (`--fast` pour ne pas attendre le temps réel) |
| `--no-suggest` | transcrit sans demander de suggestion |
| `--dump-segments dossier` | enregistre chaque segment (et chaque capture) pour diagnostic |
| `--log-events fichier.jsonl` | enregistre tout ce qui s'affiche (segments, suggestions, délais), pour analyser une session après coup |
| `--reunion technique` (ou l'identifiant d'une autre catégorie) | cartes à la demande, sans suggestion de réponse |
| `--style reponse` ou `antiseche` | forme des suggestions au démarrage |
| `--session identifiant` | répond avec le profil et le dossier de cette session |
| `--profile identifiant` | répond avec la fiche de ce profil, sans session |
| `--config fichier.toml` | autre fichier de configuration |

## Commandes de test

| Commande | Rôle |
|---|---|
| `shot sortie.jpg` | enregistre la capture d'écran telle qu'elle serait envoyée |
| `ask "question"` | envoie une question aux backends et affiche la réponse |
| `eval-cartes tests/fixtures/reunion_*.json` | mesure les cartes sur des dialogues de réunion étiquetés, sans audio (`--tout` pour toutes les lire) |
| `eval tests/fixtures/eval_*.json` | mesure la détection des questions sur des dialogues étiquetés, sans audio |
| `--bench fichier.wav --runs 10` | mesure les délais par étape et par backend |

Outils Python (dossier `tools/`) :

- `eval_direct.py` : mesure le repérage des explications automatiques sur un dialogue étiqueté ou un journal d'écoute ;
- `make_dialogue_audio.py` : fabrique l'audio d'un dialogue étiqueté, avec des silences réalistes ;
- `e2e_check.py` : compare la sortie de l'app à ce dialogue.

Deux outils pour juger les suggestions sans audio :

```bash
cargo run --release -- --style antiseche suggest "À quoi sert un circuit breaker ?"
```

```bash
python tools/rebond_check.py tests/fixtures/questions_rebond.txt

# mesure les cartes sur un vrai podcast ou une vidéo (wav ou mp3 ; pas de réunion confidentielle)
python tools/eval_ecoute.py episode.mp3 --debut 600 --duree 300
```

Le premier affiche la suggestion que l'app proposerait pour une phrase. Le second fait répondre un candidat simulé à partir des suggestions, dans chaque format, et les fait noter par un juge (CLI `claude`, environ 4 minutes).

## Ce qui part où

- **Audio** : il reste sur la machine avec la transcription `local`. En mode partagé, votre micro est écouté aussi, si vous l'avez choisi. Avec `openrouter`, chaque segment de parole y est envoyé.
- **Texte** : la transcription des 3 dernières minutes et votre `context.md` partent, en entretien et à chaque question possible, chez Anthropic (via `claude`) et, si une clé est enregistrée, chez OpenRouter en même temps. En réunion et en vidéo, ils partent chez l'IA choisie dans Réglages (OpenAI avec Codex).
- **Vos documents** : le CV, les articles et la fiche de poste partent chez Anthropic (ou OpenRouter en secours) quand vous faites rédiger une fiche ou un dossier. Ensuite, la fiche et le dossier accompagnent chaque question.
- **Historique** : rien par défaut. Si vous ouvrez l'accès MCP, ce qui est lu part chez l'IA de l'application branchée. Vos entretiens et votre CV en font partie seulement si vous choisissez « Tout, entretiens compris ».
- **Écran** : rien par défaut. Avec `--screen`, une capture part à chaque appel. Limitez-la à une fenêtre (`window_title`) et à une zone (`region`) dans `[screen]`, et vérifiez le résultat avec `shot`.
- **Bandeau du mode partagé** : visible de tous, captures et partages d'écran compris. C'est son but.
- **Overlay** : sous Windows, il est exclu des captures et des partages d'écran, sauf si vous choisissez « Tout le monde » dans Réglages (`content_protected`). Sous macOS, ce n'est pas garanti : partagez une fenêtre plutôt que l'écran.

À la fermeture, l'app affiche dans ses logs la consommation de la session (transcription, OpenRouter, tokens envoyés à `claude`).

## Réglages principaux (`config.toml`)

| Section | À quoi ça sert |
|---|---|
| `[vad]` | découpage de la parole en segments |
| `[stt]` | transcription : `backend` (`local` ou `openrouter`), modèle, langue écoutée |
| `[llm]` | backends, mode course, délai avant bascule |
| `[assistant]` | fichier de contexte, fenêtre de transcript, pré-filtre local |
| `[meeting]` | IA des réunions et vidéos, ses modèles, langue des explications, durée sur laquelle porte une carte |
| `[screen]` | capture d'écran : fenêtre, zone, taille |
| `[overlay]` | fenêtre flottante et raccourcis |
| `[admin]` | dossier des profils et sessions, modèle qui rédige les fiches |
| `[mcp]` | accès des autres IA à l'historique |

## Tests

```bash
cargo test
```

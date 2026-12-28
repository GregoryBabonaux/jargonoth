<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Il dévore le jargon, vous suivez enfin.**

Français | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[www.jargonoth.com](https://www.jargonoth.com/) | [Un projet de Grégory Babonaux](https://www.babonaux.com)

</div>

Cours, réunions, vidéos YouTube, podcasts : Jargonoth écoute le son de votre ordinateur et explique en direct les mots qui vous échappent. Vous donnez un cours ou une conférence ? Il les explique à toute la salle. En entretien d'embauche, il vous souffle des réponses. Ensuite, demandez à Claude ou à Codex ce qui s'est dit.

<div align="center"><img src="site/media/demo-fr.gif" alt="Il dévore le jargon, vous suivez enfin." width="825"></div>

<div align="center">

**[▶ Le monstre en 75 secondes](https://www.jargonoth.com/#film)**<br>Vidéo avec musique, sans voix : les explications sont à l'écran.

</div>

## Ce qu'il a dans le ventre

- **Serveur MCP intégré.** Claude et Codex lisent vos réunions, vos vidéos et, si vous le voulez, vos entretiens. Demandez une décision, un résumé, une fiche de révision : ils vont chercher dans tout ce qu'il a entendu.
- **Il explique à toute la salle.** Vous présentez ou vous animez une réunion : un bandeau explique le jargon à l'écran, sous les yeux de tous.
- **Il aide la classe à suivre.** Il explique les mots que votre groupe ne connaît pas encore, et vous laisse la leçon du jour.
- **Il explique en direct.** Le terme, l'enjeu, la question à poser. En 2 secondes environ lors de nos essais.
- **Il chasse tout seul.** Il repère le jargon que vous ne connaissez pas, sans un clic.
- **Il retrouve le passage.** Un clic, et la vidéo YouTube se rouvre juste avant la phrase.
- **Il garde le son chez vous.** Tout est transcrit sur votre ordinateur, gratuitement.
- **Il passe vos entretiens avec vous.** Une réponse ou une anti-sèche tirée de votre CV, dès que la question tombe.
- **Il est gratuit, code compris.** Open source, licence MIT. Il marche avec votre abonnement Claude ou ChatGPT.

## Un serveur MCP dans le ventre

Jargonoth est aussi un serveur MCP. Branchez-y Claude ou Codex : ils cherchent, lisent et recoupent toutes vos écoutes. Même quand sa fenêtre est fermée.

```bash
claude mcp add --scope user jargonoth -- "…\jargonoth.exe" mcp
```

Une seule ligne, une seule fois. L'app vous donne la commande exacte, prête à copier, pour chaque application. Testé avec Claude Code et Codex. Toute application qui accepte un serveur MCP local peut s'y brancher.

> **Qu'est-ce qu'on a décidé pour les clients débités deux fois ?**<br>
> Mardi, à 4 min 12 : l'idempotence passe après la refonte du logo. Personne n'a parlé de les rembourser.
>
> **Dans quelle vidéo on parlait de synérèse ?**<br>
> « L'omelette, niveau doctorat », à 12 min 35. Voici le lien vers le passage.
>
> **Fais-moi une fiche de révision sur la vidéo Kubernetes.**<br>
> Cinq notions, avec la minute de chacune : pod, ingress, rollout, sidecar, probe. On commence par le pod ?

*Exemples inventés*

### Cinq outils, tous en lecture seule

| | |
|---|---|
| `list_listenings` | Vos écoutes, avec leurs dates, leurs titres et les termes expliqués |
| `search_listenings` | Tous les passages où un sujet a été évoqué |
| `read_listening` | Une écoute entière : ce qui a été dit, ce qui a été expliqué, à quelle minute |
| `list_interviews` | Vos profils, CV et annonces, si vous les partagez |
| `read_interview_document` | Un de ces documents, en entier |

- **Fermé au départ.** Vous ouvrez vos réunions et vidéos, ou tout, entretiens compris.
- **Ce qu'ils lisent part chez eux.** Les paroles des autres participants aussi. Les réunions confidentielles, jamais enregistrées, restent hors de portée.

## Toute la salle comprend

Quelqu'un parle, un mot difficile passe, l'explication s'affiche en bas de l'écran. Personne n'a eu à lever la main.

<div align="center"><img src="site/media/salle-fr.gif" alt="Toute la salle comprend" width="825"></div>

- **Par-dessus votre écran.** Le bandeau est transparent, et vos clics passent au travers.
- **Une carte à la fois.** Elle s'efface au bout de 20 secondes. En cours, les trois derniers mots restent affichés dessous. Une explication ratée se retire d'un clic.
- **Dans la pièce ou en visio.** Dites où est votre public : il écoute le micro, l'ordinateur ou les deux. En visio, partagez l'écran entier.
- **Un glossaire à la fin.** Tous les mots expliqués, prêts à copier pour votre public.

## En cours, personne ne reste sur le carreau

Un mot inconnu suffit pour décrocher, et on n'ose pas toujours lever la main. Jargonoth l'explique à l'écran, et vous gardez le fil de votre cours.

> **Pour la calculer, on part de l'assiette.**<br>
> Assiette : Le montant sur lequel on calcule la taxe.
>
> **Et à votre avis, pourquoi un médecin n'en facture pas ?**<br>
> Il se tait. La question est pour la classe.
>
> **Voilà donc à quoi sert la TVA.**<br>
> Il vous la laisse. C'est votre notion du jour.

*Exemples inventés*

- **Avant.** Dites ce que le groupe connaît déjà et la notion que vous expliquez vous-même.
- **Pendant.** Les trois derniers mots restent à l'écran dix minutes, pour qui a perdu le fil.
- **Après.** Cochez ce qui est acquis. Au prochain cours, il n'explique plus ces mots au groupe.

**Et si c'est vous qui apprenez ?** Cours en ligne, vidéo ou podcast : il vous explique, à vous seul, les mots qui vous échappent. Ensuite, demandez une fiche de révision à Claude ou à Codex, avec la minute de chaque notion.

Essayé sur des enregistrements de vrais cours, pas encore avec une classe en direct. Il peut lui arriver de donner un indice. Prévenez vos élèves, et voyez les règles de votre établissement s'ils peuvent être entendus.

## Ses cinq terrains de chasse

- **Vos réunions.** Point technique, codir, appel client : il explique le terme et vous propose une question à poser.
- **Vos vidéos et podcasts.** YouTube, cours en ligne, conférence : tout ce que l'ordinateur joue. L'explication finit par un exemple concret.
- **Vos prises de parole.** Conférence, formation, réunion d'équipe : le public lit l'explication pendant que vous continuez.
- **Vos cours.** Dites ce que votre groupe connaît déjà et la notion que vous expliquez vous-même. Il se charge des autres mots. Quand vous interrogez la classe, il évite de souffler la réponse.
- **Vos entretiens d'embauche.** Donnez-lui votre CV et l'annonce. Quand la question tombe, il affiche une réponse à dire ou une simple anti-sèche.

<img src="site/media/accueil-fr.png" alt="L'accueil de Jargonoth demande qui doit comprendre : juste vous, ou toute la salle." width="825">

## Tapi dans un coin de l'écran

<img src="site/media/overlay-fr.png" alt="La petite fenêtre de Jargonoth : deux explications, avec une question à poser et une décision prise." width="400" align="right">

**Un clic, une explication.** Un point vous échappe ? Il explique ce qui vient d'être dit, pourquoi ça compte, et la question que vous pourriez poser. En 2 secondes environ lors de nos essais.

**Ou il chasse tout seul.** Il repère le jargon au fil de la conversation, sans que vous ayez à cliquer.

**Il recrache ce que vous savez déjà.** Dites-lui ce que vous maîtrisez : il n'explique que le reste. « Je connais déjà » complète la liste en un clic.

**Il parle français et anglais.** Écoutez une réunion dans une langue et lisez l'explication dans l'autre. Ses menus existent dans les deux.

<br clear="right">

## Après, il vous rend tout

Chaque écoute reste dans l'historique : les explications à leur heure, la phrase qui les a déclenchées et tout ce qui a été entendu.

**Revoir ce passage.** Pour une vidéo YouTube, un clic la rouvre juste avant la phrase expliquée. Il reconnaît la vidéo dans Chrome et Brave. Sinon, collez son adresse.

<img src="site/media/historique-fr.png" alt="La page Historique : une vidéo relue, avec un lien vers chaque passage." width="825">

## Où vont vos mots

| | |
|---|---|
| **Le son** | Il reste sur votre ordinateur, où il est transcrit. Vous pouvez choisir une transcription en ligne, plus légère pour la machine. |
| **Le texte** | Il part chez l'IA que vous choisissez : Claude, Codex ou OpenRouter. En mode automatique, c'est presque toute la conversation. En entretien, il part avec votre fiche chez Claude et, si vous avez une clé, chez OpenRouter en même temps : la réponse la plus rapide s'affiche. |
| **Les réunions confidentielles** | Rien n'est enregistré et rien ne passe par OpenRouter. Le texte part quand même chez Claude, ou chez Codex si vous l'autorisez. |
| **Les autres participants** | Ils ne savent pas qu'il écoute. Prévenez-les : selon le pays, c'est une obligation. |

## L'invoquer en trois gestes

1. **Installez-le.** Pas besoin d'être administrateur. L'installateur n'est pas signé : Windows affichera un avertissement. [Télécharger](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Donnez-lui des oreilles.** Un clic installe la transcription : 1,3 Go avec une carte NVIDIA, 0,6 Go sinon. Passez à la suite pendant qu'elles poussent.
3. **Donnez-lui un cerveau.** Un abonnement Claude, un compte ChatGPT (même gratuit, pour un essai limité) ou une clé OpenRouter. Pour les deux premiers, l'app lance l'installateur officiel, puis votre navigateur s'ouvre pour la connexion. Les entretiens demandent Claude.

<img src="site/media/depart-fr.png" alt="La mise en route en trois étapes : des oreilles, un cerveau, un premier mot." width="825">

## Ses faiblesses

- Le mode « Toute la salle » est tout neuf : mesuré sur des enregistrements, dont de vrais cours, pas encore devant un public ou une classe en direct, ni dans Teams, Zoom ou Meet.
- Pour vous seul, il entend l'ordinateur, pas votre micro : vos propres phrases lui échappent. Pour toute la salle, il peut écouter les deux.
- Sans carte NVIDIA, la transcription sur l'ordinateur est lente. Vous pouvez la confier à OpenRouter, en ligne.
- Sur Mac, il se lance et ses tests passent sur une machine d'essai, mais personne ne s'en est encore servi. Il faut le compiler soi-même.
- Il peut se tromper, comme toute IA. Vérifiez avant de décider.
- En entretien, certains recruteurs interdisent ce genre d'aide : à vous d'en juger.

## Lancer depuis les sources

Il faut Rust stable et les Build Tools Visual Studio.

```bash
git clone https://github.com/GregoryBabonaux/jargonoth
cd jargonoth
cargo run --release
```

Réglages, raccourcis, ligne de commande et mesures : [guide](docs/guide.md).

## Contribuer

Les coups de main les plus utiles : l'essayer sur un Mac, et lui apprendre une autre langue. Ouvrez une issue avant un gros changement.

## MIT

Licence MIT. Projet indépendant, sans lien avec Anthropic, OpenAI ni OpenRouter. [LICENSE](LICENSE)

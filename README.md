<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Il dévore le jargon, vous suivez enfin.**

Français | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[Un projet de Grégory Babonaux](https://www.babonaux.com)

</div>

Réunions, vidéos YouTube, podcasts : Jargonoth écoute le son de votre ordinateur et explique en direct les mots qui vous échappent. En entretien d'embauche, il vous souffle des réponses. Ensuite, demandez à Claude ou à Codex ce qui s'est dit.

<div align="center"><img src="site/media/demo-fr.gif" alt="Il dévore le jargon, vous suivez enfin." width="825"></div>

## Ses trois terrains de chasse

- **Vos réunions.** Point technique, codir, appel client : il explique le terme et vous propose une question à poser.
- **Vos vidéos et podcasts.** YouTube, cours en ligne, conférence : tout ce que l'ordinateur joue. L'explication finit par un exemple concret.
- **Vos entretiens d'embauche.** Donnez-lui votre CV et l'annonce. Quand la question tombe, il affiche une réponse à dire ou une simple anti-sèche.

## Tapi dans un coin de l'écran

<img src="site/media/overlay.png" alt="La petite fenêtre de Jargonoth : deux explications, avec une question à poser et une décision prise." width="400" align="right">

**Un clic, une explication.** Un point vous échappe ? Il explique ce qui vient d'être dit, pourquoi ça compte, et la question que vous pourriez poser. En 2 secondes environ lors de nos essais.

**Ou il chasse tout seul.** Il repère le jargon au fil de la conversation, sans que vous ayez à cliquer.

**Il recrache ce que vous savez déjà.** Dites-lui ce que vous maîtrisez : il n'explique que le reste. « Je connais déjà » complète la liste en un clic.

**Il comprend l'anglais.** Écoutez une réunion en anglais et lisez l'explication en français. L'inverse marche aussi.

<br clear="right">

## Interrogez sa mémoire

Branchez Claude ou Codex sur vos écoutes, par MCP : une commande à copier, une seule fois. Ensuite, posez vos questions comme d'habitude.

> **Qu'est-ce qu'on a décidé pour les clients débités deux fois ?**<br>
> Mardi, à 4 min 12 : l'idempotence passe après la refonte du logo. Personne n'a parlé de les rembourser.
>
> **Dans quelle vidéo on parlait de synérèse ?**<br>
> « L'omelette, niveau doctorat », à 12 min 35. Voici le lien vers le passage.

*Exemples inventés*

- **Fermé au départ.** Vous ouvrez vos réunions et vidéos, ou tout, entretiens compris.
- **Ce qu'ils lisent part chez eux.** Les paroles des autres participants aussi. Les réunions confidentielles, jamais enregistrées, restent hors de portée.

## Après, il vous rend tout

Chaque écoute reste dans l'historique : les explications à leur heure, la phrase qui les a déclenchées et tout ce qui a été entendu.

**Revoir ce passage.** Pour une vidéo YouTube, un clic la rouvre juste avant la phrase expliquée. Sous Windows, il reconnaît la vidéo dans Chrome et Brave. Sinon, collez son adresse.

<img src="site/media/historique.png" alt="La page Historique : une vidéo relue, avec un lien vers chaque passage." width="825">

## Où vont vos mots

| | |
|---|---|
| **Le son** | Il reste sur votre ordinateur, où il est transcrit. Vous pouvez choisir une transcription en ligne, plus légère pour la machine. |
| **Le texte** | Il part chez l'IA que vous choisissez : Claude, Codex ou OpenRouter. En mode automatique, c'est presque toute la conversation. En entretien, il part avec votre fiche chez Claude et, si vous avez une clé, chez OpenRouter en même temps : la réponse la plus rapide s'affiche. |
| **Les réunions confidentielles** | Rien n'est enregistré et rien ne passe par OpenRouter. Le texte part quand même chez Claude, ou chez Codex si vous l'autorisez. |
| **Les autres participants** | Ils ne savent pas qu'il écoute. Prévenez-les : selon le pays, c'est une obligation. |

## L'invoquer en trois gestes

1. **Installez-le.** Pas besoin d'être administrateur. L'installateur n'est pas signé : Windows affichera un avertissement. [Télécharger pour Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Laissez-le grandir.** Au premier lancement, un clic installe la transcription : 1,3 Go avec une carte NVIDIA, 0,6 Go sinon.
3. **Donnez-lui un cerveau.** Claude Code ou Codex, installé et connecté à votre compte, ou une clé OpenRouter. Les entretiens demandent Claude Code.

## Ses faiblesses

- Il écoute et explique en français ou en anglais. Ses menus existent dans ces deux langues.
- Sur Mac, il compile et ses tests passent, mais personne ne l'a encore essayé.
- Sans carte NVIDIA, la transcription sur l'ordinateur est lente.
- Il entend l'ordinateur, pas votre micro : vos propres phrases lui échappent.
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

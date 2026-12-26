<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Il dévore le jargon, vous comprenez la réunion.**

Français | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

</div>

Jargonoth écoute le son de votre ordinateur pendant une visio ou une vidéo, et explique en direct les mots qui vous échappent.

<div align="center"><img src="site/media/demo-fr.gif" alt="« Le COPIL a dépriorisé l'idempotence, donc on a débité les clients deux fois, mais l'EBITDA est excellent. »" width="825"></div>

## Pendant la visio, tapi dans un coin

<img src="site/media/overlay.png" alt="La petite fenêtre de Jargonoth : deux explications, avec une question à poser et une décision prise." width="400" align="right">

**Un clic, une explication.** Un point vous échappe ? Il explique ce qui vient d'être dit, pourquoi ça compte, et la question que vous pourriez poser. En 2 secondes environ lors de nos essais.

**Ou il chasse tout seul.** Il repère le jargon au fil de la conversation, sans que vous ayez à cliquer.

**Il recrache ce que vous savez déjà.** Dites-lui ce que vous maîtrisez : il n'explique que le reste. « Je connais déjà » complète la liste en un clic.

<br clear="right">

## Après, il vous rend tout

Chaque écoute reste dans l'historique : les explications à leur heure, la phrase qui les a déclenchées et tout ce qui a été entendu.

<img src="site/media/historique.png" alt="La page Historique : une écoute relue, explication par explication." width="825">

## Où vont vos mots

| | |
|---|---|
| **Le son** | Il reste sur votre ordinateur, où il est transcrit. Vous pouvez choisir une transcription en ligne, plus légère pour la machine. |
| **Le texte** | Il part chez l'IA que vous choisissez : Claude, Codex ou OpenRouter. En mode automatique, c'est presque toute la conversation. |
| **Les réunions confidentielles** | Rien n'est enregistré et rien ne passe par OpenRouter. Le texte part quand même chez Claude, ou chez Codex si vous l'autorisez. |
| **Les autres participants** | Ils ne savent pas qu'il écoute. Prévenez-les : selon le pays, c'est une obligation. |

## L'invoquer en trois gestes

1. **Installez-le.** Pas besoin d'être administrateur. L'installateur n'est pas signé : Windows affichera un avertissement. [Télécharger pour Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Laissez-le grandir.** Au premier lancement, un clic installe la transcription : 1,3 Go avec une carte NVIDIA, 0,6 Go sinon.
3. **Donnez-lui un cerveau.** Claude Code ou Codex, installé et connecté à votre compte, ou une clé OpenRouter.

## Ses faiblesses

- Il n'écoute, n'explique et ne s'affiche qu'en français.
- Sur Mac, il compile et ses tests passent, mais personne ne l'a encore essayé.
- Sans carte NVIDIA, la transcription sur l'ordinateur est lente.
- Il entend l'ordinateur, pas votre micro : vos propres phrases lui échappent.
- Il peut se tromper, comme toute IA. Vérifiez avant de décider.
- Il sait aussi souffler des réponses en entretien d'embauche. Certains recruteurs l'interdisent : à vous d'en juger.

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

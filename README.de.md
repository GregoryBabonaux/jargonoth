<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Es frisst den Jargon. Du verstehst das Meeting.**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | Deutsch | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

</div>

Jargonoth hört während eines Calls oder Videos den Ton deines Computers mit und erklärt live die Wörter, bei denen du aussteigst.

> [!NOTE]
> Bisher hört und erklärt Jargonoth nur Französisch. Hilfe beim Beibringen deiner Sprache ist willkommen.

<div align="center"><img src="site/media/demo-en.gif" alt="„Der Lenkungsausschuss hat die Idempotenz nach hinten geschoben, also haben wir alle Kunden doppelt belastet, aber das EBITDA sieht fantastisch aus.“" width="825"></div>

## Während des Calls lauert es in der Ecke

<img src="site/media/overlay.png" alt="Das kleine Fenster von Jargonoth, auf Französisch: zwei Erklärungen mit einer möglichen Frage und einer Entscheidung." width="400" align="right">

**Ein Klick, eine Erklärung.** Du kommst nicht mit? Es erklärt, was gerade gesagt wurde, warum es zählt und welche Frage du stellen könntest. In unseren Tests in etwa 2 Sekunden.

**Oder es jagt allein.** Es erkennt Jargon, während geredet wird, ganz ohne Klick.

**Was du schon weißt, spuckt es aus.** Sag ihm, womit du dich auskennst, dann erklärt es nur den Rest. Ein Knopf „Kenne ich schon“ ergänzt die Liste mit einem Klick.

<br clear="right">

## Danach gibt es alles zurück

Jede Sitzung bleibt im Verlauf: jede Erklärung mit ihrer Uhrzeit, der auslösende Satz und alles, was zu hören war.

<img src="site/media/historique.png" alt="Die Verlaufsseite, auf Französisch: eine Sitzung, Erklärung für Erklärung nachgelesen." width="825">

## Wohin deine Worte gehen

| | |
|---|---|
| **Der Ton** | Er bleibt auf deinem Computer und wird dort in Text umgewandelt. Alternativ geht das online, was den Rechner schont. |
| **Der Text** | Er geht an die KI deiner Wahl: Claude, Codex oder OpenRouter. Im Automatikmodus ist das fast das ganze Gespräch. |
| **Vertrauliche Meetings** | Nichts wird gespeichert, nichts läuft über OpenRouter. Der Text geht trotzdem an Claude, oder an Codex, wenn du es erlaubst. |
| **Die anderen im Call** | Sie wissen nicht, dass es mithört. Sag es ihnen: In manchen Ländern ist das Pflicht. |

## Beschwörung in drei Schritten

1. **Installieren.** Ohne Administratorrechte. Der Installer ist nicht signiert, Windows zeigt daher eine Warnung. [Für Windows herunterladen](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Wachsen lassen.** Beim ersten Start installiert ein Klick die Transkription: 1,3 GB mit NVIDIA-Karte, sonst 0,6 GB.
3. **Gib ihm ein Gehirn.** Claude Code oder Codex, installiert und mit deinem Konto verbunden, oder ein OpenRouter-Schlüssel.

## Seine Schwächen

- Es hört, erklärt und zeigt alles nur auf Französisch.
- Auf dem Mac kompiliert es und die Tests laufen durch, aber noch niemand hat es ausprobiert.
- Ohne NVIDIA-Karte ist die Transkription auf dem Computer langsam.
- Es hört den Computer, nicht dein Mikrofon: Deine eigenen Sätze entgehen ihm.
- Es kann sich irren, wie jede KI. Prüf nach, bevor du entscheidest.
- Es kann auch in Vorstellungsgesprächen Antworten vorschlagen. Manche Recruiter verbieten das: deine Entscheidung.

## Aus dem Quellcode starten

Nötig sind Rust (stable) und die Visual Studio Build Tools.

```bash
git clone https://github.com/GregoryBabonaux/jargonoth
cd jargonoth
cargo run --release
```

Einstellungen, Tastenkürzel, Kommandozeile und Messungen: [Anleitung, auf Französisch](docs/guide.md).

## Mitmachen

Am meisten hilft: auf einem Mac ausprobieren und ihm eine weitere Sprache beibringen. Bitte vor größeren Änderungen ein Issue öffnen.

## MIT

MIT-Lizenz. Unabhängiges Projekt, ohne Verbindung zu Anthropic, OpenAI oder OpenRouter. [LICENSE](LICENSE)

<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Es frisst den Jargon. Du kommst endlich mit.**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | Deutsch | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[Ein Projekt von Grégory Babonaux](https://www.babonaux.com)

</div>

Meetings, YouTube-Videos, Podcasts: Jargonoth hört den Ton deines Computers mit und erklärt live die Wörter, bei denen du aussteigst. Im Vorstellungsgespräch schlägt es dir Antworten vor.

> [!NOTE]
> Bisher versteht und erklärt Jargonoth nur auf Französisch oder Englisch, und auch die Menüs gibt es nur in diesen beiden Sprachen. Hilfe beim Beibringen deiner Sprache ist willkommen.

<div align="center"><img src="site/media/demo-en.gif" alt="Es frisst den Jargon. Du kommst endlich mit." width="825"></div>

## Seine drei Jagdreviere

- **Deine Meetings.** Technikrunde, Geschäftsleitung, Kundengespräch: Es erklärt den Begriff und schlägt dir eine Frage vor.
- **Deine Videos und Podcasts.** YouTube, Onlinekurse, Vorträge: alles, was der Computer abspielt. Die Erklärung endet mit einem konkreten Beispiel.
- **Deine Vorstellungsgespräche.** Gib ihm deinen Lebenslauf und die Anzeige. Kommt die Frage, zeigt es eine fertige Antwort oder nur einen Spickzettel.

## Es lauert in einer Ecke des Bildschirms

<img src="site/media/overlay.png" alt="Das kleine Fenster von Jargonoth, auf Französisch: zwei Erklärungen mit einer möglichen Frage und einer Entscheidung." width="400" align="right">

**Ein Klick, eine Erklärung.** Du kommst nicht mit? Es erklärt, was gerade gesagt wurde, warum es zählt und welche Frage du stellen könntest. In unseren Tests in etwa 2 Sekunden.

**Oder es jagt allein.** Es erkennt Jargon, während geredet wird, ganz ohne Klick.

**Was du schon weißt, spuckt es aus.** Sag ihm, womit du dich auskennst, dann erklärt es nur den Rest. Ein Knopf „Kenne ich schon“ ergänzt die Liste mit einem Klick.

<br clear="right">

## Danach gibt es alles zurück

Jede Sitzung bleibt im Verlauf: jede Erklärung mit ihrer Uhrzeit, der auslösende Satz und alles, was zu hören war. Ein YouTube-Video öffnest du mit einem Klick wieder an der richtigen Stelle. Verbinde es per MCP mit Claude oder Codex und frag nach einer Zusammenfassung oder einer getroffenen Entscheidung. Anfangs ist das ausgeschaltet: Was sie lesen, wird an sie gesendet.

<img src="site/media/historique.png" alt="Die Verlaufsseite, auf Französisch: eine Sitzung, Erklärung für Erklärung nachgelesen." width="825">

## Wohin deine Worte gehen

| | |
|---|---|
| **Der Ton** | Er bleibt auf deinem Computer und wird dort in Text umgewandelt. Alternativ geht das online, was den Rechner schont. |
| **Der Text** | Er geht an die KI deiner Wahl: Claude, Codex oder OpenRouter. Im Automatikmodus ist das fast das ganze Gespräch. Im Vorstellungsgespräch geht er mit deinem Profil an Claude und, falls du einen Schlüssel hast, gleichzeitig an OpenRouter: Die schnellste Antwort wird angezeigt. |
| **Vertrauliche Meetings** | Nichts wird gespeichert, nichts läuft über OpenRouter. Der Text geht trotzdem an Claude, oder an Codex, wenn du es erlaubst. |
| **Die anderen im Call** | Sie wissen nicht, dass es mithört. Sag es ihnen: In manchen Ländern ist das Pflicht. |

## Beschwörung in drei Schritten

1. **Installieren.** Ohne Administratorrechte. Der Installer ist nicht signiert, Windows zeigt daher eine Warnung. [Für Windows herunterladen](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Wachsen lassen.** Beim ersten Start installiert ein Klick die Transkription: 1,3 GB mit NVIDIA-Karte, sonst 0,6 GB.
3. **Gib ihm ein Gehirn.** Claude Code oder Codex, installiert und mit deinem Konto verbunden, oder ein OpenRouter-Schlüssel. Vorstellungsgespräche brauchen Claude Code.

## Seine Schwächen

- Es versteht und erklärt nur auf Französisch oder Englisch, und auch die Menüs gibt es nur in diesen beiden Sprachen.
- Auf dem Mac kompiliert es und die Tests laufen durch, aber noch niemand hat es ausprobiert.
- Ohne NVIDIA-Karte ist die Transkription auf dem Computer langsam.
- Es hört den Computer, nicht dein Mikrofon: Deine eigenen Sätze entgehen ihm.
- Es kann sich irren, wie jede KI. Prüf nach, bevor du entscheidest.
- In Vorstellungsgesprächen verbieten manche Recruiter solche Hilfe: deine Entscheidung.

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

<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Es frisst den Jargon. Du kommst endlich mit.**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | Deutsch | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[www.jargonoth.com](https://www.jargonoth.com/?lang=de) | [Ein Projekt von Grégory Babonaux](https://www.babonaux.com)

</div>

Unterricht, Meetings, YouTube-Videos, Podcasts: Jargonoth hört den Ton deines Computers mit und erklärt live die Wörter, bei denen du aussteigst. Du unterrichtest oder hältst einen Vortrag? Dann erklärt es sie dem ganzen Raum. Im Vorstellungsgespräch schlägt es dir Antworten vor. Danach kannst du Claude oder Codex fragen, was gesagt wurde.

> [!NOTE]
> Bisher versteht und erklärt Jargonoth nur auf Französisch oder Englisch, und auch die Menüs gibt es nur in diesen beiden Sprachen. Hilfe beim Beibringen deiner Sprache ist willkommen.

<div align="center"><img src="site/media/demo-en.gif" alt="Es frisst den Jargon. Du kommst endlich mit." width="825"></div>

<div align="center">

**[▶ Das Monster in 75 Sekunden](https://www.jargonoth.com/?lang=de#film)**<br>Video mit Musik, ohne Sprecher: Die Erklärungen stehen auf Englisch im Bild.

</div>

## Was in ihm steckt

- **MCP-Server eingebaut.** Claude und Codex lesen deine Meetings, deine Videos und, wenn du willst, deine Vorstellungsgespräche. Frag nach einer Entscheidung, einer Zusammenfassung oder Lernnotizen: Sie durchsuchen alles, was es gehört hat.
- **Es erklärt dem ganzen Raum.** Du präsentierst oder leitest ein Meeting: Ein Banner erklärt den Jargon auf dem Bildschirm, für alle sichtbar.
- **Es hilft der Klasse mitzukommen.** Es erklärt die Wörter, die deine Gruppe noch nicht kennt, und überlässt dir das Thema des Tages.
- **Es erklärt live.** Der Begriff, warum er zählt und die passende Frage. In unseren Tests in etwa 2 Sekunden.
- **Es jagt von allein.** Es erkennt den Jargon, den du nicht kennst, ganz ohne Klick.
- **Es findet die Stelle wieder.** Ein Klick, und das YouTube-Video öffnet sich kurz vor dem Satz.
- **Der Ton bleibt bei dir.** Alles wird kostenlos auf deinem Computer transkribiert.
- **Es sitzt im Vorstellungsgespräch neben dir.** Eine Antwort oder ein Spickzettel aus deinem Lebenslauf, sobald die Frage fällt.
- **Es ist kostenlos, samt Code.** Open Source, MIT-Lizenz. Es läuft mit deinem Claude- oder ChatGPT-Abo.

## Ein MCP-Server im Bauch

Jargonoth ist auch ein MCP-Server. Verbinde Claude oder Codex: Sie durchsuchen, lesen und vergleichen alle deine Sitzungen. Auch wenn sein Fenster geschlossen ist.

```bash
claude mcp add --scope user jargonoth -- "…\jargonoth.exe" mcp
```

Eine Zeile, ein einziges Mal. Die App gibt dir für jede Anwendung den genauen Befehl zum Kopieren. Getestet mit Claude Code und Codex. Jede Anwendung, die einen lokalen MCP-Server akzeptiert, lässt sich verbinden.

> **Was haben wir wegen der doppelt belasteten Kunden beschlossen?**<br>
> Dienstag, bei 4:12 Minuten: Idempotenz kommt nach dem neuen Logo. Von einer Rückerstattung war keine Rede.
>
> **In welchem Video ging es um Synärese?**<br>
> „Omelett auf Doktorniveau“, bei 12:35 Minuten. Hier ist der Link zu der Stelle.
>
> **Mach mir Lernnotizen zum Kubernetes-Video.**<br>
> Fünf Begriffe, jeder mit seiner Minute: Pod, Ingress, Rollout, Sidecar, Probe. Fangen wir mit dem Pod an?

*Erfundene Beispiele*

### Fünf Werkzeuge, alle nur lesend

| | |
|---|---|
| `list_listenings` | Deine Sitzungen mit Datum, Titel und erklärten Begriffen |
| `search_listenings` | Alle Stellen, an denen ein Thema vorkam |
| `read_listening` | Eine ganze Sitzung: was gesagt und was erklärt wurde, und wann |
| `list_interviews` | Deine Profile, Lebensläufe und Stellenanzeigen, wenn du sie freigibst |
| `read_interview_document` | Eines dieser Dokumente, vollständig |

- **Anfangs geschlossen.** Du gibst deine Meetings und Videos frei, oder alles, auch Vorstellungsgespräche.
- **Was sie lesen, wird an sie gesendet.** Auch das, was andere gesagt haben. Vertrauliche Meetings werden nie aufgezeichnet und bleiben deshalb außer Reichweite.

## Der ganze Raum versteht

Jemand redet, ein schwieriges Wort fällt, unten auf dem Bildschirm erscheint die Erklärung. Niemand musste sich melden.

<div align="center"><img src="site/media/salle-en.gif" alt="Der ganze Raum versteht" width="825"></div>

- **Über deinem Bildschirm.** Das Banner ist durchscheinend, und deine Klicks gehen hindurch.
- **Eine Karte nach der anderen.** Sie verschwindet nach 20 Sekunden. Im Unterricht bleiben die letzten drei Wörter darunter stehen. Eine misslungene Erklärung entfernst du mit einem Klick.
- **Im Raum oder im Videocall.** Sag, wo dein Publikum ist: Es hört das Mikrofon, den Computer oder beides. Teile im Videocall den ganzen Bildschirm.
- **Am Ende ein Glossar.** Alle erklärten Wörter, bereit zum Kopieren für dein Publikum.

## Im Unterricht bleibt niemand zurück

Ein unbekanntes Wort genügt, um den Faden zu verlieren, und nicht jeder traut sich zu fragen. Jargonoth erklärt es auf dem Bildschirm, während du weiter unterrichtest.

> **Die Vorsteuer holt sich die Firma vom Finanzamt zurück.**<br>
> Vorsteuer: Die Umsatzsteuer, die eine Firma auf ihre eigenen Einkäufe zahlt.
>
> **Und warum stellt ein Arzt wohl keine in Rechnung?**<br>
> Es schweigt. Die Frage ist für die Klasse.
>
> **Dafür ist die Umsatzsteuer also da.**<br>
> Das überlässt es dir. Es ist dein Thema des Tages.

*Erfundene Beispiele*

- **Vorher.** Sag, was die Gruppe schon kennt und welches Thema du selbst erklärst.
- **Währenddessen.** Die letzten drei Wörter bleiben zehn Minuten stehen, falls jemand den Faden verloren hat.
- **Danach.** Hake ab, was sitzt. Beim nächsten Mal erklärt es der Gruppe diese Wörter nicht mehr.

**Und wenn du selbst lernst?** Onlinekurs, Video oder Podcast: Es erklärt nur dir die Wörter, bei denen du aussteigst. Danach bittest du Claude oder Codex um Lernnotizen, mit der Minute zu jedem Begriff.

Mit Aufnahmen von echtem Unterricht erprobt, noch nicht live mit einer Klasse. Ab und zu kann ihm ein Hinweis herausrutschen. Sag deiner Klasse Bescheid und prüfe die Regeln deiner Schule, falls sie zu hören ist.

## Seine fünf Jagdreviere

- **Deine Meetings.** Technikrunde, Geschäftsleitung, Kundengespräch: Es erklärt den Begriff und schlägt dir eine Frage vor.
- **Deine Videos und Podcasts.** YouTube, Onlinekurse, Vorträge: alles, was der Computer abspielt. Die Erklärung endet mit einem konkreten Beispiel.
- **Deine Vorträge.** Konferenz, Schulung, Teammeeting: Das Publikum liest die Erklärung, während du weiterredest.
- **Dein Unterricht.** Sag, was deine Gruppe schon kennt und welches Thema du selbst erklärst. Um die anderen Wörter kümmert es sich. Fragst du die Klasse etwas, verrät es die Antwort möglichst nicht.
- **Deine Vorstellungsgespräche.** Gib ihm deinen Lebenslauf und die Anzeige. Kommt die Frage, zeigt es eine fertige Antwort oder nur einen Spickzettel.

<img src="site/media/accueil-en.png" alt="Die Startseite von Jargonoth, auf Englisch, fragt, wer verstehen soll: nur du oder der ganze Raum." width="825">

## Es lauert in einer Ecke des Bildschirms

<img src="site/media/overlay-en.png" alt="Das kleine Fenster von Jargonoth, auf Englisch: zwei Erklärungen mit einer möglichen Frage und einer Entscheidung." width="400" align="right">

**Ein Klick, eine Erklärung.** Du kommst nicht mit? Es erklärt, was gerade gesagt wurde, warum es zählt und welche Frage du stellen könntest. In unseren Tests in etwa 2 Sekunden.

**Oder es jagt allein.** Es erkennt Jargon, während geredet wird, ganz ohne Klick.

**Was du schon weißt, spuckt es aus.** Sag ihm, womit du dich auskennst, dann erklärt es nur den Rest. Ein Knopf „Kenne ich schon“ ergänzt die Liste mit einem Klick.

**Es versteht Französisch und Englisch.** Hör ein Meeting in der einen Sprache und lies die Erklärungen in der anderen.

<br clear="right">

## Danach gibt es alles zurück

Jede Sitzung bleibt im Verlauf: jede Erklärung mit ihrer Uhrzeit, der auslösende Satz und alles, was zu hören war.

**Die Stelle noch einmal ansehen.** Ein YouTube-Video öffnet sich mit einem Klick kurz vor dem erklärten Satz. Es erkennt das Video in Chrome und Brave. Sonst fügst du den Link ein.

<img src="site/media/historique-en.png" alt="Die Verlaufsseite, auf Englisch: ein Video, mit einem Link zu jeder Stelle." width="825">

## Wohin deine Worte gehen

| | |
|---|---|
| **Der Ton** | Er bleibt auf deinem Computer und wird dort in Text umgewandelt. Alternativ geht das online, was den Rechner schont. |
| **Der Text** | Er geht an die KI deiner Wahl: Claude, Codex oder OpenRouter. Im Automatikmodus ist das fast das ganze Gespräch. Im Vorstellungsgespräch geht er mit deinem Profil an Claude und, falls du einen Schlüssel hast, gleichzeitig an OpenRouter: Die schnellste Antwort wird angezeigt. |
| **Vertrauliche Meetings** | Nichts wird gespeichert, nichts läuft über OpenRouter. Der Text geht trotzdem an Claude, oder an Codex, wenn du es erlaubst. |
| **Die anderen im Call** | Sie wissen nicht, dass es mithört. Sag es ihnen: In manchen Ländern ist das Pflicht. |

## Beschwörung in drei Schritten

1. **Installieren.** Ohne Administratorrechte. Der Installer ist nicht signiert, Windows zeigt daher eine Warnung. [Herunterladen](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Gib ihm Ohren.** Ein Klick installiert die Transkription: 1,3 GB mit NVIDIA-Karte, sonst 0,6 GB. Mach weiter, während sie wachsen.
3. **Gib ihm ein Gehirn.** Ein Claude-Abo, ein ChatGPT-Konto (auch ein kostenloses, zum begrenzten Testen) oder ein OpenRouter-Schlüssel. Bei den ersten beiden startet die App den offiziellen Installer, danach öffnet sich dein Browser zum Anmelden. Vorstellungsgespräche brauchen Claude.

<img src="site/media/depart-en.png" alt="Die Einrichtung in drei Schritten, auf Englisch: Ohren, ein Gehirn, ein erstes Wort." width="825">

## Seine Schwächen

- Der Modus „Ganzer Raum“ ist brandneu: mit Aufnahmen gemessen, darunter echter Unterricht, noch nicht live vor Publikum oder einer Klasse und nicht in Teams, Zoom oder Meet.
- Erklärt es nur dir, hört es den Computer, nicht dein Mikrofon: Deine eigenen Sätze entgehen ihm. Für den ganzen Raum kann es beides hören.
- Ohne NVIDIA-Karte ist die Transkription auf dem Computer langsam. Du kannst sie OpenRouter überlassen, online.
- Auf dem Mac startet es und die Tests laufen auf einem Testrechner durch, aber richtig benutzt hat es noch niemand. Man muss es selbst kompilieren.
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

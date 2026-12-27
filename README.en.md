<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**It devours the jargon. You finally keep up.**

[Français](README.md) | English | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[A project by Grégory Babonaux](https://www.babonaux.com)

</div>

Meetings, YouTube videos, podcasts: Jargonoth listens to your computer's sound and explains the words that lose you, live. In job interviews, it suggests answers. Afterwards, ask Claude or Codex what was said.

<div align="center"><img src="site/media/demo-en.gif" alt="It devours the jargon. You finally keep up." width="825"></div>

## Its three hunting grounds

- **Your meetings.** Technical review, board meeting, client call: it explains the term and offers a question to ask.
- **Your videos and podcasts.** YouTube, online courses, talks: anything the computer plays. The explanation ends with a concrete example.
- **Your job interviews.** Give it your CV and the job ad. When the question lands, it shows an answer to say, or just a crib sheet.

## Lurking in a corner of the screen

<img src="site/media/overlay.png" alt="Jargonoth's small window, in French: two explanations, with a question to ask and a decision made." width="400" align="right">

**One click, one explanation.** Something lost you? It explains what was just said, why it matters, and a question you could ask. In about 2 seconds in our tests.

**Or it hunts on its own.** It spots jargon as people talk, without you clicking anything.

**It spits out what you already know.** Tell it what you're good at and it only explains the rest. An “I already know this” button adds to the list in one click.

**It speaks English and French.** Listen to a meeting in one and read the explanations in the other.

<br clear="right">

## Question its memory

Connect Claude or Codex to your sessions through MCP: one command to copy, once. Then ask your questions as you normally would.

> **What did we decide about the customers who were charged twice?**<br>
> Tuesday, at 4 min 12: idempotence comes after the logo redesign. Nobody mentioned refunding them.
>
> **Which video was talking about syneresis?**<br>
> “Omelettes, PhD level”, at 12 min 35. Here is the link to that moment.

*Made-up examples*

- **Closed at first.** You open your meetings and videos, or everything, interviews included.
- **Whatever they read is sent to them.** Including what other participants said. Confidential meetings are never recorded, so they stay out of reach.

## Afterwards, it gives everything back

Every session stays in the history: each explanation at its time, the sentence that triggered it, and everything that was heard.

**Watch this part again.** For a YouTube video, one click reopens it just before the sentence that was explained. On Windows, it recognises the video in Chrome and Brave. Otherwise, paste its link.

<img src="site/media/historique.png" alt="The history page, in French: a video reread, with a link to each moment." width="825">

## Where your words go

| | |
|---|---|
| **The sound** | It stays on your computer, where it is transcribed. You can pick online transcription instead, lighter on the machine. |
| **The text** | It goes to the AI you choose: Claude, Codex or OpenRouter. In automatic mode, that is almost the whole conversation. In interviews, it goes with your profile to Claude and, if you have a key, to OpenRouter at the same time: the fastest answer is shown. |
| **Confidential meetings** | Nothing is saved and nothing goes through OpenRouter. The text still goes to Claude, or to Codex if you allow it. |
| **The other people** | They don't know it is listening. Tell them: in some countries, you have to. |

## Summon it in three moves

1. **Install it.** No administrator rights needed. The installer isn't signed, so Windows will show a warning. [Download for Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Let it grow.** On first launch, one click installs transcription: 1.3 GB with an NVIDIA card, 0.6 GB without.
3. **Give it a brain.** Claude Code or Codex, installed and signed in to your account, or an OpenRouter key. Interviews need Claude Code.

## Its weaknesses

- It only listens, explains and shows its menus in English or French.
- On Mac it compiles and its tests pass, but nobody has tried it yet.
- Without an NVIDIA card, transcription on the computer is slow.
- It hears the computer, not your microphone: your own sentences escape it.
- It can be wrong, like any AI. Check before you decide.
- In interviews, some recruiters forbid this kind of help: that's your call.

## Run from source

You need stable Rust and the Visual Studio Build Tools.

```bash
git clone https://github.com/GregoryBabonaux/jargonoth
cd jargonoth
cargo run --release
```

Settings, shortcuts, command line and measurements: [guide, in French](docs/guide.md).

## Contributing

The most useful help: trying it on a Mac, and teaching it another language. Please open an issue before a large change.

## MIT

MIT License. Independent project, not affiliated with Anthropic, OpenAI or OpenRouter. [LICENSE](LICENSE)

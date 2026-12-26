<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**It devours the jargon. You follow the meeting.**

[Français](README.md) | English | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

</div>

Jargonoth listens to your computer's sound during a call or a video, and explains the words that lose you, live.

> [!NOTE]
> For now, Jargonoth only listens to and explains French. Help teaching it your language is welcome.

<div align="center"><img src="site/media/demo-en.gif" alt="“The SteerCo deprioritized idempotency, so we charged every customer twice, but the EBITDA looks fantastic.”" width="825"></div>

## During the call, lurking in a corner

<img src="site/media/overlay.png" alt="Jargonoth's small window, in French: two explanations, with a question to ask and a decision made." width="400" align="right">

**One click, one explanation.** Something lost you? It explains what was just said, why it matters, and a question you could ask. In about 2 seconds in our tests.

**Or it hunts on its own.** It spots jargon as people talk, without you clicking anything.

**It spits out what you already know.** Tell it what you're good at and it only explains the rest. An “I already know this” button adds to the list in one click.

<br clear="right">

## Afterwards, it gives everything back

Every session stays in the history: each explanation at its time, the sentence that triggered it, and everything that was heard.

<img src="site/media/historique.png" alt="The history page, in French: a session reread, explanation by explanation." width="825">

## Where your words go

| | |
|---|---|
| **The sound** | It stays on your computer, where it is transcribed. You can pick online transcription instead, lighter on the machine. |
| **The text** | It goes to the AI you choose: Claude, Codex or OpenRouter. In automatic mode, that is almost the whole conversation. |
| **Confidential meetings** | Nothing is saved and nothing goes through OpenRouter. The text still goes to Claude, or to Codex if you allow it. |
| **The other people** | They don't know it is listening. Tell them: in some countries, you have to. |

## Summon it in three moves

1. **Install it.** No administrator rights needed. The installer isn't signed, so Windows will show a warning. [Download for Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Let it grow.** On first launch, one click installs transcription: 1.3 GB with an NVIDIA card, 0.6 GB without.
3. **Give it a brain.** Claude Code or Codex, installed and signed in to your account, or an OpenRouter key.

## Its weaknesses

- It listens, explains and displays in French only.
- On Mac it compiles and its tests pass, but nobody has tried it yet.
- Without an NVIDIA card, transcription on the computer is slow.
- It hears the computer, not your microphone: your own sentences escape it.
- It can be wrong, like any AI. Check before you decide.
- It can also suggest answers in job interviews. Some recruiters forbid it: that's your call.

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

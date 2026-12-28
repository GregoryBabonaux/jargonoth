<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**It devours the jargon. You finally keep up.**

[Français](README.md) | English | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[www.jargonoth.com](https://www.jargonoth.com/?lang=en) | [A project by Grégory Babonaux](https://www.babonaux.com)

</div>

Lessons, meetings, YouTube videos, podcasts: Jargonoth listens to your computer's sound and explains the words that lose you, live. Teaching a class or giving a talk? It explains them to the whole room. In job interviews, it suggests answers. Afterwards, ask Claude or Codex what was said.

<div align="center"><img src="site/media/demo-en.gif" alt="It devours the jargon. You finally keep up." width="825"></div>

<div align="center">

**[▶ The monster in 75 seconds](https://www.jargonoth.com/?lang=en#film)**<br>Video with music, no voice: the explanations are on screen.

</div>

## What's in its belly

- **Built-in MCP server.** Claude and Codex read your meetings, your videos and, if you want, your interviews. Ask for a decision, a summary or revision notes: they search everything it has heard.
- **It explains to the whole room.** You're presenting or running a meeting: a banner explains the jargon on screen, for everyone to see.
- **It helps the class keep up.** It explains the words your group doesn't know yet, and leaves the day's lesson to you.
- **It explains live.** The term, why it matters, the question to ask. In about 2 seconds in our tests.
- **It hunts on its own.** It spots the jargon you don't know, without a click.
- **It finds the moment again.** One click, and the YouTube video reopens just before the sentence.
- **It keeps the sound at home.** Everything is transcribed on your computer, for free.
- **It sits through interviews with you.** An answer or a cheat sheet drawn from your CV, as soon as the question lands.
- **It's free, code included.** Open source, MIT licence. It works with your Claude or ChatGPT subscription.

## An MCP server in its belly

Jargonoth is also an MCP server. Plug in Claude or Codex: they search, read and cross-check all your sessions. Even when its window is closed.

```bash
claude mcp add --scope user jargonoth -- "…\jargonoth.exe" mcp
```

One line, once. The app gives you the exact command, ready to copy, for each application. Tested with Claude Code and Codex. Any application that accepts a local MCP server can plug in.

> **What did we decide about the customers who were charged twice?**<br>
> Tuesday, at 4 min 12: idempotence comes after the logo redesign. Nobody mentioned refunding them.
>
> **Which video was talking about syneresis?**<br>
> “Omelettes, PhD level”, at 12 min 35. Here is the link to that moment.
>
> **Make me revision notes from the Kubernetes video.**<br>
> Five ideas, each with its time: pod, ingress, rollout, sidecar, probe. Shall we start with the pod?

*Made-up examples*

### Five tools, all read-only

| | |
|---|---|
| `list_listenings` | Your sessions, with their dates, titles and explained terms |
| `search_listenings` | Every passage where a subject came up |
| `read_listening` | A whole session: what was said, what was explained, and when |
| `list_interviews` | Your profiles, CVs and job ads, if you share them |
| `read_interview_document` | One of those documents, in full |

- **Closed at first.** You open your meetings and videos, or everything, interviews included.
- **Whatever they read is sent to them.** Including what other participants said. Confidential meetings are never recorded, so they stay out of reach.

## The whole room gets it

Someone talks, a difficult word goes by, the explanation appears at the bottom of the screen. Nobody had to raise a hand.

<div align="center"><img src="site/media/salle-en.gif" alt="The whole room gets it" width="825"></div>

- **On top of your screen.** The banner is see-through, and your clicks go right through it.
- **One card at a time.** It fades after 20 seconds. In a lesson, the last three words stay on screen below it. A bad explanation goes away in one click.
- **In the room or on a call.** Say where your audience is: it listens to the microphone, the computer or both. On a call, share your entire screen.
- **A glossary at the end.** Every word it explained, ready to copy for your audience.

## In class, nobody gets left behind

One unknown word is enough to lose the thread, and raising a hand isn't always easy. Jargonoth explains it on screen while you get on with your lesson.

> **To work it out, start from the tax base.**<br>
> Tax base: The amount the tax is calculated on.
>
> **So why do you think a doctor doesn't charge any?**<br>
> It keeps quiet. The question is for the class.
>
> **And that's what VAT is for.**<br>
> It leaves this one to you. It's your topic of the day.

*Made-up examples*

- **Before.** Say what the group already knows and which topic you'll explain yourself.
- **During.** The last three words stay on screen for ten minutes, for anyone who lost the thread.
- **After.** Tick what has been learned. Next time, it won't explain those words to that group.

**What if you're the one learning?** Online course, video or podcast: it explains the words that lose you, just to you. Afterwards, ask Claude or Codex for revision notes, with the time of each idea.

Tried on recordings of real lessons, not yet with a live class. It may still give away a hint now and then. Tell your students, and check your school's rules if they can be heard.

## Its five hunting grounds

- **Your meetings.** Technical review, board meeting, client call: it explains the term and offers a question to ask.
- **Your videos and podcasts.** YouTube, online courses, talks: anything the computer plays. The explanation ends with a concrete example.
- **Your talks.** Conference, training, team meeting: the audience reads the explanation while you carry on.
- **Your lessons.** Say what your group already knows and which topic you'll explain yourself. It handles the other words. When you quiz the class, it avoids giving the answer away.
- **Your job interviews.** Give it your CV and the job ad. When the question lands, it shows an answer to say, or just a crib sheet.

<img src="site/media/accueil-en.png" alt="Jargonoth's home page asks who needs to understand: just you, or the whole room." width="825">

## Lurking in a corner of the screen

<img src="site/media/overlay-en.png" alt="Jargonoth's small window: two explanations, with a question to ask and a decision made." width="400" align="right">

**One click, one explanation.** Something lost you? It explains what was just said, why it matters, and a question you could ask. In about 2 seconds in our tests.

**Or it hunts on its own.** It spots jargon as people talk, without you clicking anything.

**It spits out what you already know.** Tell it what you're good at and it only explains the rest. An “I already know this” button adds to the list in one click.

**It speaks English and French.** Listen to a meeting in one and read the explanations in the other. Its menus come in both.

<br clear="right">

## Afterwards, it gives everything back

Every session stays in the history: each explanation at its time, the sentence that triggered it, and everything that was heard.

**Watch this part again.** For a YouTube video, one click reopens it just before the sentence that was explained. It recognises the video in Chrome and Brave. Otherwise, paste its link.

<img src="site/media/historique-en.png" alt="The history page: a video reread, with a link to each moment." width="825">

## Where your words go

| | |
|---|---|
| **The sound** | It stays on your computer, where it is transcribed. You can pick online transcription instead, lighter on the machine. |
| **The text** | It goes to the AI you choose: Claude, Codex or OpenRouter. In automatic mode, that is almost the whole conversation. In interviews, it goes with your profile to Claude and, if you have a key, to OpenRouter at the same time: the fastest answer is shown. |
| **Confidential meetings** | Nothing is saved and nothing goes through OpenRouter. The text still goes to Claude, or to Codex if you allow it. |
| **The other people** | They don't know it is listening. Tell them: in some countries, you have to. |

## Summon it in three moves

1. **Install it.** No administrator rights needed. The installer isn't signed, so Windows will show a warning. [Download](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Give it ears.** One click installs transcription: 1.3 GB with an NVIDIA card, 0.6 GB without. Move on while they grow.
3. **Give it a brain.** A Claude subscription, a ChatGPT account (even a free one, for a limited trial) or an OpenRouter key. For the first two, the app runs the official installer, then your browser opens to sign in. Interviews need Claude.

<img src="site/media/depart-en.png" alt="Setup in three steps: ears, a brain, a first word." width="825">

## Its weaknesses

- The “Whole room” mode is brand new: measured on recordings, including real lessons, not yet in front of a live audience or class, nor in Teams, Zoom or Meet.
- When it explains just to you, it hears the computer, not your microphone: your own sentences escape it. For the whole room, it can listen to both.
- Without an NVIDIA card, transcription on the computer is slow. You can hand it to OpenRouter, online.
- On Mac it starts and its tests pass on a test machine, but nobody has really used it yet. You have to compile it yourself.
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

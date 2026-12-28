"""Fabrique l'audio d'un dialogue étiqueté (tests/fixtures/eval_*.json).

Chaque segment est lu par la voix française de Windows, puis les segments sont mis bout à bout
avec des silences réalistes : long après une question (la personne répond, l'app n'entend
rien), court après une remarque. Le résultat simule ce que l'app capte pendant une visio :
la voix de l'interlocuteur seule.

Sortie : un WAV 16 kHz mono et un manifeste JSON (texte, étiquette, début et fin de chaque segment).

Usage : python tools/make_dialogue_audio.py tests/fixtures/eval_difficile.json sortie.wav
        [--degrade]   ajoute un souffle léger et coupe les aigus, comme une visio compressée
"""
import argparse
import json
import random
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

RATE = 16000
VOICE = "Microsoft Hortense Desktop"

PS_SCRIPT = r"""
param([string]$List, [string]$OutDir, [string]$Voice)
Add-Type -AssemblyName System.Speech
$items = Get-Content -Raw -Encoding UTF8 $List | ConvertFrom-Json
$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(16000, [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen, [System.Speech.AudioFormat.AudioChannel]::Mono)
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
$s.SelectVoice($Voice)
$i = 0
foreach ($item in $items) {
    $s.Rate = [int]$item.rate
    $s.SetOutputToWaveFile((Join-Path $OutDir ('line_{0:D3}.wav' -f $i)), $fmt)
    $s.Speak([string]$item.text)
    $i++
}
$s.Dispose()
"""


def synthesize(lines, workdir: Path):
    script = workdir / "tts.ps1"
    listing = workdir / "lines.json"
    script.write_text(PS_SCRIPT, encoding="utf-8-sig")
    listing.write_text(json.dumps(lines, ensure_ascii=False), encoding="utf-8")
    subprocess.run(
        ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(script),
         "-List", str(listing), "-OutDir", str(workdir), "-Voice", VOICE],
        check=True,
    )


def read_pcm(path: Path) -> bytes:
    with wave.open(str(path), "rb") as w:
        assert (w.getframerate(), w.getnchannels(), w.getsampwidth()) == (RATE, 1, 2), path
        return w.readframes(w.getnframes())


def degrade(pcm: bytes, rng: random.Random) -> bytes:
    """Coupe les aigus (moyenne glissante) et ajoute un souffle, sans dépendance externe."""
    import array

    samples = array.array("h", pcm)
    out = array.array("h", bytes(len(pcm)))
    window = 3  # passe-bas grossier, autour de 3,5 kHz
    acc = 0
    for i, value in enumerate(samples):
        acc += value
        if i >= window:
            acc -= samples[i - window]
        smoothed = acc // min(i + 1, window)
        noisy = smoothed + int(rng.gauss(0, 90))
        out[i] = max(-32768, min(32767, noisy))
    return out.tobytes()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("dialogue")
    parser.add_argument("output")
    parser.add_argument("--degrade", action="store_true")
    parser.add_argument("--seed", type=int, default=7)
    args = parser.parse_args()

    rng = random.Random(args.seed)
    data = json.loads(Path(args.dialogue).read_text(encoding="utf-8"))
    segments = data["segments"]
    lines = [{"text": s["text"], "rate": rng.choice([0, 0, 1, 1, 2])} for s in segments]

    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        synthesize(lines, tmp)
        pcm = bytearray(b"\0\0" * RATE)  # une seconde de silence au début
        manifest = []
        for i, segment in enumerate(segments):
            audio = read_pcm(tmp / f"line_{i:03d}.wav")
            start = len(pcm) / 2 / RATE
            pcm += audio
            end = len(pcm) / 2 / RATE
            manifest.append({"index": i + 1, "text": segment["text"], "expect": segment.get("expect", ""),
                             "start": round(start, 2), "end": round(end, 2)})
            text = segment["text"].rstrip()
            if "pause" in segment:
                pause = float(segment["pause"])    # rythme imposé par le dialogue
            elif segment.get("expect") == "answer":
                pause = rng.uniform(4.0, 6.0)      # la personne répond
            elif text.endswith(","):
                pause = rng.uniform(0.25, 0.45)    # phrase qui continue
            elif len(text) < 12:
                pause = rng.uniform(0.8, 1.6)      # mot isolé, hésitation
            else:
                pause = rng.uniform(0.7, 1.4)
            pcm += b"\0\0" * int(pause * RATE)
        pcm += b"\0\0" * RATE

    raw = bytes(pcm)
    if args.degrade:
        raw = degrade(raw, rng)
    with wave.open(args.output, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(raw)
    manifest_path = Path(args.output).with_suffix(".json")
    manifest_path.write_text(json.dumps({"name": data["name"], "segments": manifest}, ensure_ascii=False, indent=1),
                             encoding="utf-8")
    print(f"{args.output} : {len(raw) / 2 / RATE:.1f} s, {len(segments)} segments, manifeste {manifest_path}")


if __name__ == "__main__":
    sys.exit(main())

"""L'écho des haut-parleurs dans le micro abîme-t-il la transcription ?

En mode partagé, le son de l'ordinateur et le micro sont additionnés. Sans casque, le micro réentend
l'ordinateur un peu plus tard. Ce script fabrique cet écho dans un dialogue de synthèse, le fait
transcrire par l'app, puis compte les erreurs de mots et les passages répétés.

    python tools/eval_echo.py target/echo            fabrique, transcrit, mesure
    python tools/eval_echo.py --verifier             contrôle les calculs
"""

import argparse
import json
import re
import subprocess
import sys
import time
import unicodedata
import wave
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
RATE = 16000
DIALOGUES = ("direct_technique", "direct_codir")
# (retard en ms, volume en dB) ; None : sans écho.
VARIANTS = [None, (60, -12), (120, -12), (250, -12), (60, -3), (120, -3), (250, -3)]


def words(text):
    text = unicodedata.normalize("NFD", text.lower())
    text = "".join(c for c in text if not unicodedata.combining(c))
    return re.findall(r"[a-z0-9]+", text)


def word_errors(expected, heard):
    """Mots ajoutés, oubliés ou changés, rapportés aux mots attendus."""
    a, b = words(expected), words(heard)
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        previous, row[0] = row[0], i
        for j, y in enumerate(b, 1):
            previous, row[j] = row[j], min(row[j] + 1, row[j - 1] + 1, previous + (x != y))
    return row[-1] / max(len(a), 1)


def repeats(expected, heard, size=4):
    """Suites de quatre mots entendues plus souvent que prononcées."""
    def count(text):
        w = words(text)
        out = {}
        for i in range(len(w) - size + 1):
            key = tuple(w[i:i + size])
            out[key] = out.get(key, 0) + 1
        return out
    said = count(expected)
    return [" ".join(k) for k, n in count(heard).items() if n > max(said.get(k, 0), 1)]


def low_pass(pcm, cut=4000):
    """Un haut-parleur entendu à travers une pièce perd ses aigus."""
    n = np.arange(-32, 33)
    kernel = np.sinc(2 * cut / RATE * n) * np.hamming(len(n))
    return np.convolve(pcm, kernel / kernel.sum(), mode="same")


def add_echo(pcm, delay_ms, gain_db, echo=None):
    """`echo` : ce que le micro réentend, si ce n'est pas le même son."""
    delay = delay_ms * RATE // 1000
    out = np.concatenate([pcm, np.zeros(delay)])
    out[delay:] += (pcm if echo is None else echo) * 10 ** (gain_db / 20)
    return out


def read(path):
    with wave.open(str(path), "rb") as w:
        assert (w.getframerate(), w.getnchannels(), w.getsampwidth()) == (RATE, 1, 2), path
        return np.frombuffer(w.readframes(w.getnframes()), dtype="<i2") / 32768


def write(path, pcm):
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        # Bornée comme dans l'app : une somme trop forte sature.
        w.writeframes((np.clip(pcm, -1, 1) * 32767).astype("<i2").tobytes())


def transcribe(app, wav):
    """Phrases transcrites par l'app, avec le découpage d'une réunion."""
    log = wav.with_suffix(".jsonl")
    done = subprocess.run([app, "--reunion", "technique", "--no-suggest", "--fast", "--wav", wav, "--log-events", log],
                          cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    events = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines() if line.strip()]
    failed = [e["error"] for e in events if e["kind"] == "stt_error"]
    if done.returncode or failed:
        raise SystemExit(f"{wav.name} : {failed[:1] or done.stderr[-500:]}")
    return [e["text"] for e in events if e["kind"] == "segment"]


def check():
    assert word_errors("a b c", "a b c") == 0
    assert word_errors("a b c", "a x c") == 1 / 3
    assert repeats("un deux trois quatre", "un deux trois quatre un deux trois quatre") == ["un deux trois quatre"]
    pulse = np.zeros(10)
    pulse[0] = 0.5
    out = add_echo(pulse, 100, 0)
    assert list(np.flatnonzero(out)) == [0, 1600] and out[1600] == 0.5
    print("calculs corrects")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dossier", nargs="?", type=Path)
    parser.add_argument("--app", type=Path, default=ROOT / "target/release/jargonoth.exe")
    parser.add_argument("--verifier", action="store_true")
    args = parser.parse_args()
    check()
    if args.verifier:
        return
    folder = args.dossier.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    parts, expected = [], []
    for name in DIALOGUES:
        wav = folder / f"{name}.wav"
        if not wav.exists():
            subprocess.run([sys.executable, ROOT / "tools/make_dialogue_audio.py", ROOT / f"tests/fixtures/{name}.json", wav], check=True)
        parts.append(read(wav))
        expected += [s["text"] for s in json.loads(wav.with_suffix(".json").read_text(encoding="utf-8"))["segments"]]
    clean, expected = np.concatenate(parts), " ".join(expected)
    print(f"{len(clean) / RATE:.0f} s, {len(words(expected))} mots")
    for variant in VARIANTS:
        name = "sans" if variant is None else f"{variant[0]}ms{variant[1]}dB"
        wav = folder / f"echo_{name}.wav"
        write(wav, clean if variant is None else add_echo(clean, *variant, echo=low_pass(clean)))
        started = time.time()
        lines = transcribe(args.app, wav)
        heard = " ".join(lines)
        again = repeats(expected, heard)
        print(f"{name:>12} : {word_errors(expected, heard):6.1%} d'erreurs, {len(lines)} phrases, "
              f"{len(again)} répétitions {again[:3]} ({time.time() - started:.0f} s)", flush=True)


if __name__ == "__main__":
    main()

"""Mode partagé de bout en bout : un dialogue étiqueté est lu par une voix de synthèse, l'app l'écoute
en temps réel, et on relève ce que la salle lirait.

    python tools/eval_salle.py tests/fixtures/salle_reunion.json target/salle

Pour chaque explication : le délai depuis la fin de la phrase, le nombre de mots, et le texte à relire.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_WORDS = 25


def cards(events):
    """(délai en s, terme, explication, phrase entendue) des explications automatiques."""
    out, ended, heard, topics = [], 0, "", {}
    for e in events:
        if e["kind"] == "segment" and e["text"]:
            ended, heard = e["t_ms"] - e["total_ms"], e["text"]
        elif e["kind"] == "topic":
            topics[e["id"]] = (ended, heard, e["subject"])
        elif e["kind"] == "card" and e["id"]:
            since, said, subject = topics[e["id"]]
            text = e["fields"][0]["text"] if e["fields"] else ""
            term, _, meaning = text.partition(" = ")
            out.append(((e["t_ms"] - since) / 1000, term or subject, meaning, said, [f["label"] for f in e["fields"]]))
    return out


def main():
    source, folder = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    kind = json.loads(source.read_text(encoding="utf-8"))["kind"]
    wav, log = folder / f"{source.stem}.wav", folder / f"{source.stem}.jsonl"
    if not wav.exists():
        subprocess.run([sys.executable, ROOT / "tools/make_dialogue_audio.py", source, wav], check=True, stdout=subprocess.DEVNULL)
    done = subprocess.run([ROOT / "target/release/jargonoth.exe", "--reunion", kind, "--partage", "les-deux", "--wav", wav, "--log-events", log],
                          cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if done.returncode:
        sys.exit(done.stderr[-800:])
    found = cards([json.loads(line) for line in log.read_text(encoding="utf-8").splitlines() if line.strip()])
    print(f"## {source.stem} : {len(found)} explications")
    for delay, term, meaning, said, labels in found:
        size = len(re.findall(r"[\w'’-]+", meaning))
        flags = [f"{size} mots"] * (size > MAX_WORDS) + ["autres lignes"] * (len(labels) > 1) + ["RIEN"] * (not meaning)
        print(f"- [{delay:.1f} s, {size} mots{', ⚠ ' + ', '.join(flags) if flags else ''}] {term} : {meaning}\n    « {said} »")
    delays = sorted(d for d, *_ in found)
    if delays:
        print(f"délai : médiane {delays[len(delays) // 2]:.1f} s, max {delays[-1]:.1f} s")


if __name__ == "__main__":
    demo = [{"kind": "segment", "t_ms": 5000, "total_ms": 1000, "text": "le cache"}, {"kind": "topic", "t_ms": 5500, "id": 1, "subject": "cache"},
            {"kind": "card", "t_ms": 7000, "id": 1, "fields": [{"label": "À comprendre", "text": "Cache = une copie"}]}]
    assert cards(demo) == [(3.0, "Cache", "une copie", "le cache", ["À comprendre"])]
    main()

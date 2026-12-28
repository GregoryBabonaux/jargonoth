"""Mode partagé de bout en bout : un dialogue étiqueté est lu par une voix de synthèse, l'app l'écoute
en temps réel, et on relève ce que la salle lirait.

    python tools/eval_salle.py tests/fixtures/salle_reunion.json target/salle

Pour chaque explication : le délai depuis la fin de la phrase, le nombre de mots, et le texte à relire.
Un dialogue qui décrit un `groupe` est joué comme un cours : la définition courte est relevée aussi, et
les appels à l'IA sont ramenés à une heure. Le groupe vit dans le dossier de sortie, jamais dans data/.
"""

import json
import re
import subprocess
import sys
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_WORDS = 25
MAX_BRIEF = 8


def count(text):
    return len(re.findall(r"[\w'’-]+", text))


def lesson(group, folder):
    """Options d'un cours : une configuration et un groupe à part."""
    data = folder / "data"
    data.mkdir(exist_ok=True)
    (data / "groupes.json").write_text(json.dumps([{"id": "essai", "name": group["name"], "known": group["known"]}], ensure_ascii=False), encoding="utf-8")
    text, n = re.subn(r'(?m)^data_dir = .*$', lambda _: f'data_dir = "{data.as_posix()}"', (ROOT / "config.toml").read_text(encoding="utf-8"))
    assert n == 1, "data_dir introuvable dans config.toml"
    (folder / "config.toml").write_text(text, encoding="utf-8")
    return ["--config", folder / "config.toml", "--groupe", "essai", "--aujourdhui", group["today"]]


def cards(events):
    """(délai en s, terme, explication, phrase entendue, titres, définition courte) des explications automatiques."""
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
            brief = "".join(f["text"] for f in e["fields"] if f["label"] == "En bref")
            out.append(((e["t_ms"] - since) / 1000, term or subject, meaning, said, [f["label"] for f in e["fields"] if f["label"] != "En bref"], brief))
    return out


def main():
    source, folder = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    data = json.loads(source.read_text(encoding="utf-8"))
    kind, group = data["kind"], data.get("groupe")
    wav, log = folder / f"{source.stem}.wav", folder / f"{source.stem}.jsonl"
    if not wav.exists():
        subprocess.run([sys.executable, ROOT / "tools/make_dialogue_audio.py", source, wav], check=True, stdout=subprocess.DEVNULL)
    done = subprocess.run([ROOT / "target/release/jargonoth.exe", "--reunion", kind, "--partage", "les-deux", "--wav", wav, "--log-events", log, *(lesson(group, folder) if group else [])],
                          cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if done.returncode:
        sys.exit(done.stderr[-800:])
    events = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines() if line.strip()]
    found = cards(events)
    print(f"## {source.stem} : {len(found)} explications")
    for delay, term, meaning, said, labels, brief in found:
        size = count(meaning)
        flags = [f"{size} mots"] * (size > MAX_WORDS) + ["autres lignes"] * (len(labels) > 1) + ["RIEN"] * (not meaning)
        if group:
            flags += [f"en bref : {count(brief)} mots"] * (not 0 < count(brief) <= MAX_BRIEF)
        print(f"- [{delay:.1f} s, {size} mots{', ⚠ ' + ', '.join(flags) if flags else ''}] {term} : {meaning}\n    « {said} »" + f"\n    en bref : {brief}" * bool(group))
    delays = sorted(d for d, *_ in found)
    if delays:
        print(f"délai : médiane {delays[len(delays) // 2]:.1f} s, max {delays[-1]:.1f} s")
    calls = re.search(r"claude \(subscription\) : (\d+) appels", done.stderr + done.stdout)
    if group and calls:
        with wave.open(str(wav)) as sound:
            hours = sound.getnframes() / sound.getframerate() / 3600
        print(f"appels à Claude : {calls[1]} en {hours * 60:.1f} min, soit {int(calls[1]) / hours:.0f} par heure")


if __name__ == "__main__":
    demo = [{"kind": "segment", "t_ms": 5000, "total_ms": 1000, "text": "le cache"}, {"kind": "topic", "t_ms": 5500, "id": 1, "subject": "cache"},
            {"kind": "card", "t_ms": 7000, "id": 1, "fields": [{"label": "À comprendre", "text": "Cache = une copie"}, {"label": "En bref", "text": "copie rapide"}]}]
    assert cards(demo) == [(3.0, "Cache", "une copie", "le cache", ["À comprendre"], "copie rapide")]
    main()

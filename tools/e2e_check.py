"""Compare la sortie de l'app à un dialogue étiqueté, pour un test de bout en bout avec audio.

L'app découpe l'audio à sa façon : ses segments ne correspondent pas un à un aux lignes du
dialogue. Chaque segment transcrit est donc rattaché aux lignes dont il reprend les mots, puis :
- une ligne « answer » est comptée trouvée si un segment qui la contient a reçu une suggestion ;
- une suggestion est comptée en trop si son segment ne contient aucune ligne « answer » ni « either ».

Usage : python tools/e2e_check.py manifeste.json sortie_app.txt
"""
import json
import re
import statistics
import sys
import unicodedata
from pathlib import Path


def words(text):
    text = unicodedata.normalize("NFD", text.lower())
    text = "".join(c for c in text if unicodedata.category(c) != "Mn")
    return [w for w in re.split(r"[^a-z0-9]+", text) if len(w) >= 3]


def parse_app_output(text):
    """Renvoie la liste des segments : texte, suggestion éventuelle, délai."""
    segments = []
    current = None
    in_suggestion = False
    for line in text.splitlines():
        header = re.match(r"^#(\d+)\s+audio", line)
        if header:
            current = {"index": int(header.group(1)), "text": "", "suggestion": [], "first_ms": None}
            segments.append(current)
            in_suggestion = False
            continue
        if current is None:
            continue
        timing = re.search(r"\[#(\d+) fin de parole -> premiers mots : (\d+) ms", line)
        if timing:
            target = next((s for s in segments if s["index"] == int(timing.group(1))), current)
            target["first_ms"] = int(timing.group(2))
            in_suggestion = False
            continue
        if line.startswith("  >> "):
            in_suggestion = True
            current["suggestion"].append(line[5:].strip())
        elif in_suggestion and line.startswith("     "):
            current["suggestion"].append(line.strip())
        elif line.startswith("     ") and not current["text"]:
            current["text"] = line.strip()
    return segments


def attach(manifest_lines, app_segments):
    """Pour chaque segment de l'app, les lignes du dialogue auxquelles il correspond.

    Un segment correspond à une ligne s'il en contient au moins 60 % des mots, ou si, à l'inverse,
    au moins 60 % de ses propres mots viennent de cette ligne (cas d'une ligne coupée en deux).
    """
    result = []
    for segment in app_segments:
        heard_list = words(segment["text"])
        heard = set(heard_list)
        matched = []
        for line in manifest_lines:
            expected = words(line["text"])
            if not expected or not heard_list:
                continue
            expected_set = set(expected)
            covers_line = sum(1 for w in expected if w in heard) / len(expected)
            inside_line = sum(1 for w in heard_list if w in expected_set) / len(heard_list)
            common = len(heard & expected_set)
            if covers_line >= 0.6 or (inside_line >= 0.6 and common >= 2):
                matched.append(line)
        result.append(matched)
    return result


def main():
    manifest = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    output = Path(sys.argv[2]).read_text(encoding="utf-8", errors="replace")
    lines = manifest["segments"]
    segments = parse_app_output(output)
    attached = attach(lines, segments)

    answered_lines = set()
    noise = []
    for segment, matched in zip(segments, attached):
        if not segment["suggestion"]:
            continue
        expects = {line["expect"] for line in matched}
        if "answer" in expects:
            answered_lines.update(line["index"] for line in matched if line["expect"] == "answer")
        elif "either" not in expects:
            noise.append(segment)

    expected = [line for line in lines if line["expect"] == "answer"]
    heard_lines = {line["index"] for matched in attached for line in matched}
    missed = [line for line in expected if line["index"] not in answered_lines]
    delays = [s["first_ms"] for s in segments if s["first_ms"] is not None]

    print(f"Dialogue : {manifest['name']} ({len(lines)} lignes, {len(expected)} questions attendues)")
    print(f"Segments captés par l'app : {len(segments)}, lignes du dialogue retrouvées dans la transcription : "
          f"{len(heard_lines)} sur {len(lines)}")
    print(f"Questions avec suggestion : {len(expected) - len(missed)} sur {len(expected)}")
    print(f"Suggestions affichées : {sum(1 for s in segments if s['suggestion'])}, dont en trop : {len(noise)}")
    if delays:
        delays.sort()
        print(f"Délai fin de parole -> affichage : médiane {statistics.median(delays):.0f} ms, "
              f"min {delays[0]} ms, max {delays[-1]} ms (n={len(delays)})")
    for line in missed:
        status = "non transcrite" if line["index"] not in heard_lines else "transcrite, sans suggestion"
        print(f"  MANQUÉE #{line['index']} ({status}) : {line['text']}")
    for segment in noise:
        print(f"  EN TROP segment #{segment['index']} : « {segment['text'][:90]} » -> {segment['suggestion'][0][:80]}")


if __name__ == "__main__":
    main()

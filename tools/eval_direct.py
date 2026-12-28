"""Mesure le repérage automatique des sujets à expliquer, sans audio ni application.

Chaque phrase est lue dans l'ordre, comme en direct. Deux sources :
- un dialogue étiqueté (tests/fixtures/direct_*.json) : trouvés, ratés, signalés pour rien ;
- un journal d'écoute (data/journaux/*.jsonl) : signalements à côté des cartes demandées à la main.
"""

import argparse
import json
import pathlib
import subprocess
import threading
import time
import unicodedata
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parent.parent
PROMPT = ROOT / "src" / "reperage.md"
LESSON = ROOT / "src" / "groupe.md"
TOPIC = ROOT / "src" / "notion.md"
# Phrases de contexte relues à chaque appel, et retard toléré pour un sujet étiqueté.
CONTEXT, LATE = 8, 2


def normal(text):
    text = unicodedata.normalize("NFD", text.lower())
    return "".join(c for c in text if not unicodedata.combining(c))


def matches(subject, names):
    return any(normal(n) in normal(subject) for n in names.split("|"))


class Claude:
    """Un process neuf par appel, lancé en avance, comme dans l'application."""

    def __init__(self, model, system):
        self.command = [
            "claude", "--effort", "low", "-p", "--input-format", "stream-json", "--output-format", "stream-json",
            "--verbose", "--include-partial-messages", "--system-prompt", system, "--tools", "", "--model", model,
            "--strict-mcp-config", "--setting-sources", "", "--disable-slash-commands", "--no-session-persistence",
        ]
        self.next = self.spawn()

    def spawn(self):
        pipes = dict(stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        return subprocess.Popen(self.command, text=True, encoding="utf-8", **pipes)

    def ask(self, text):
        process, self.next = self.next, self.spawn()
        killer = threading.Timer(40, process.kill)
        killer.start()
        message = {"type": "user", "message": {"role": "user", "content": text}}
        started, answer, done, usage = time.monotonic(), "", None, {}
        process.stdin.write(json.dumps(message) + "\n")
        process.stdin.flush()
        for line in process.stdout:
            event = json.loads(line)
            inner = event.get("event", {})
            if inner.get("delta", {}).get("type") == "text_delta":
                answer += inner["delta"]["text"]
            if inner.get("type") == "message_stop":
                done = time.monotonic() - started
            if event["type"] == "result":
                if event.get("is_error"):
                    raise RuntimeError(event.get("result"))
                usage = event.get("usage", {}) | {"cost": event.get("total_cost_usd", 0)}
                break
        killer.cancel()
        process.kill()
        if done is None:
            raise RuntimeError("pas de réponse complète")
        return answer.strip(), done, usage

    def close(self):
        self.next.kill()


def audience(group):
    """(profil, ajout à la consigne) d'un groupe, comme groups.rs et live.rs."""
    known, today = group["known"], group["today"]
    profile = f"{group['name']}." + (f" Ils connaissent déjà : {known}." if known else "")
    read = lambda path: "\n\n" + path.read_text(encoding="utf-8").strip()
    return profile, read(LESSON) + (read(TOPIC).replace("{today}", today) if today else "")


def follow(profile, texts, model, lesson=""):
    """Signalements : [(numéro de phrase, sujet)], délais et consommation."""
    claude = Claude(model, PROMPT.read_text(encoding="utf-8") + lesson)
    time.sleep(1.5)
    found, delays, usages, failures = [], [], [], 0
    for i, text in enumerate(texts):
        known = ", ".join(s for _, s in found) or "rien"
        earlier = "\n".join(texts[max(0, i - CONTEXT):i])
        try:
            answer, delay, usage = claude.ask(
                f"PROFIL : {profile}\n\nDÉJÀ SIGNALÉ : {known}\n\nPLUS TÔT :\n{earlier}\n\nCE QUI VIENT D'ÊTRE DIT :\n{text}"
            )
        except (RuntimeError, OSError) as err:
            failures += 1
            print(f"appel en échec : {err}")
            continue
        delays.append(delay)
        usages.append(usage)
        # Le format peut être précédé d'un commentaire.
        subject = next((l.split(":", 1)[1].strip() for l in answer.splitlines() if l.startswith("SUJET")), None)
        if subject and not subject.endswith("RIEN"):
            found.append((i, subject))
    claude.close()
    return found, delays, usages, failures


def score(segments, found):
    """(sujets trouvés, ratés, signalés pour rien), chacun sous forme de textes."""
    wanted = [(i, names) for i, s in enumerate(segments) for names in s.get("expliquer", [])]
    hit, extra = set(), []
    for i, subject in found:
        near = [w for w in wanted if w[0] <= i <= w[0] + LATE and matches(subject, w[1])]
        fresh = [w for w in near if w not in hit]
        if fresh:
            hit.add(fresh[0])
        elif near or not any(matches(subject, n) for n in segments[i].get("libre", [])):
            trap = any(matches(subject, n) for s in segments for n in s.get("connu", []))
            extra.append(subject + (" (connu)" if trap else ""))
    return [n for w, n in wanted if (w, n) in hit], [n for w, n in wanted if (w, n) not in hit], extra


def load(path, profile, grouped):
    if path.suffix == ".jsonl":
        events = [json.loads(l) for l in path.read_text(encoding="utf-8").splitlines()]
        segments, asked = [], []
        for e in events:
            if e["kind"] == "segment" and e["text"].strip():
                segments.append({"text": e["text"]})
            elif e["kind"] == "card" and e["fields"]:
                asked.append((len(segments) - 1, e["fields"][0]["text"].split("=")[0].strip()))
        return path.stem, profile, segments, asked, ""
    data = json.loads(path.read_text(encoding="utf-8"))
    profile, lesson = audience(data["groupe"]) if grouped and "groupe" in data else (data["profil"], "")
    return data["name"], profile, data["segments"], None, lesson


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("files", nargs="+", type=pathlib.Path)
    parser.add_argument("--modele", default="claude-sonnet-5-6")
    parser.add_argument("--profil", default="", help="pour un journal ; un dialogue a le sien")
    parser.add_argument("--sans-groupe", action="store_true", help="un cours, comme si l'enseignant n'avait rien saisi")
    args = parser.parse_args()

    sets = [load(p, args.profil, not args.sans_groupe) for p in args.files]
    with ThreadPoolExecutor(4) as pool:
        results = list(pool.map(lambda s: follow(s[1], [x["text"] for x in s[2]], args.modele, s[4]), sets))

    delays, usages, failures = [], [], 0
    for (name, _, segments, asked, _), (found, d, u, f) in zip(sets, results):
        delays, usages, failures = delays + d, usages + u, failures + f
        print(f"\n## {name} ({args.modele}), {len(segments)} phrases, {len(found)} signalements")
        if asked is None:
            hit, missed, extra = score(segments, found)
            print(f"trouvés {len(hit)} sur {len(hit) + len(missed)}, pour rien {len(extra)}")
            print("  ratés :", "; ".join(missed) or "aucun")
            print("  pour rien :", "; ".join(extra) or "aucun")
        else:
            for i, subject in sorted([(i, "auto  : " + s) for i, s in found] + [(i, "clic  : " + s) for i, s in asked]):
                print(f"  {i + 1:3} {subject}   « {segments[i]['text'][-90:]} »")
    if delays:
        delays.sort()
        total = lambda k: sum(u.get(k) or 0 for u in usages) / len(usages)
        print(f"\nDélai : médiane {delays[len(delays) // 2]:.1f} s, p90 {delays[int(len(delays) * 0.9)]:.1f} s, max {delays[-1]:.1f} s")
        print(
            f"Par appel : {total('input_tokens'):.0f} tokens lus, {total('cache_read_input_tokens'):.0f} relus du cache, "
            f"{total('cache_creation_input_tokens'):.0f} mis en cache, {total('output_tokens'):.0f} écrits, "
            f"équivalent API {total('cost') * 100:.3f} centime de dollar"
        )
    print(f"Appels en échec : {failures}")


if __name__ == "__main__":
    # Contrôle du calcul avant toute dépense.
    demo = [{"text": "", "expliquer": ["index partiel"]}, {"text": "", "connu": ["route"]}, {"text": "", "libre": ["seuil"]}]
    assert score(demo, [(1, "Index partiel"), (1, "route"), (2, "seuil")]) == (["index partiel"], [], ["route (connu)"])
    assert score(demo, [])[1] == ["index partiel"]
    main()

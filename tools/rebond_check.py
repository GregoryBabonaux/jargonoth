"""Peut-on rebondir sur une suggestion ? Banc d'essai sans humain.

Pour chaque question et chaque format de suggestion :
  1. l'app produit la suggestion (commande `suggest`) ;
  2. un « candidat » simulé, qui ne doit rien savoir d'autre que ce qui est affiché, dit
     - sa première phrase en n'ayant lu que le début de la suggestion (coup d'œil de 3 secondes),
     - puis sa réponse complète en ayant tout lu ;
  3. un juge, qui ne voit ni la suggestion ni le format, note ce qui a été dit.

Le candidat et le juge passent par le CLI `claude` (subscription). C'est un substitut :
un modèle lit plus vite et plus fidèlement qu'une personne en entretien. Les écarts entre
formats sont plus fiables que les notes dans l'absolu.

Usage :
  python tools/rebond_check.py questions.txt --out rapport.json
  python tools/rebond_check.py questions.txt --variant ancien=ancien_system.txt
"""

import argparse
import json
import re
import shutil
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXE = ROOT / "target" / "release" / "jargonoth.exe"
# Ce qu'on lit en 3 secondes environ, en gardant un œil sur l'interlocuteur.
GLANCE_WORDS = 12

PERSONAS = {
    # Ne sait rien : mesure ce que la suggestion permet de dire à elle seule.
    "novice": """Tu joues une personne en entretien, en visioconférence. On vient de te poser une question. Tu connais mal le sujet : tu ne sais RIEN d'autre que ce qui est écrit dans l'aide affichée sur ton écran. Tu n'as pas le droit d'ajouter une notion, un terme, un exemple ou une explication qui n'y figure pas. Si l'aide est une liste de mots que tu ne sais pas relier, tu ne les relies pas : tu dis ce que tu peux, quitte à être flou ou à t'arrêter. Tu parles à voix haute, naturellement, à la première personne. Écris uniquement ce que tu dis, sans guillemets ni commentaire.""",
    # Connaît le sujet mais, sous pression, ne pense qu'à ce que l'aide lui rappelle : mesure si
    # la suggestion fait penser aux bons points.
    "expert": """Tu joues une personne expérimentée en entretien, en visioconférence. On vient de te poser une question. Tu connais le sujet, mais sous la pression tu ne penses qu'aux points que l'aide affichée sur ton écran te rappelle. Tu peux expliquer chaque point affiché avec tes propres mots et tes connaissances, mais tu n'abordes AUCUN point, mécanisme, nuance ou exemple que l'aide ne mentionne pas. Tu ne lis pas l'aide : tu reformules. Tu parles à voix haute, naturellement, à la première personne. Écris uniquement ce que tu dis, sans guillemets ni commentaire.""",
}

JUDGE_RULES = """Tu évalues la réponse orale d'un candidat à une question d'entretien technique. \
Tu es un recruteur technique exigeant. Réponds uniquement par un objet JSON, sans texte autour, avec ces clés :
"demarrage" : 1 si la PREMIÈRE PHRASE répond directement et correctement à la question, 0 sinon ;
"exact" : 1 à 5, exactitude technique de la réponse complète ;
"complet" : 1 à 5, la réponse couvre ce qu'on attend à cette question ;
"fil" : 1 à 5, les idées s'enchaînent logiquement à l'oral (5 = on suit sans effort, 1 = liste de mots juxtaposés) ;
"naturel" : 1 à 5, la personne semble parler avec ses mots (1 = texte récité ou énumération)."""


def claude(model: str, user: str) -> str:
    exe = shutil.which("claude")
    if not exe:
        sys.exit("CLI claude introuvable")
    result = subprocess.run(
        [exe, "-p", "--model", model, "--tools", "", "--strict-mcp-config",
         "--setting-sources", "", "--disable-slash-commands", "--no-session-persistence"],
        input=user, capture_output=True, text=True, encoding="utf-8", timeout=180,
    )
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip()[:300])
    return result.stdout.strip()


def suggestion(question: str, variant: dict, common: list[str]) -> str:
    args = [str(EXE), *common, *variant["args"], "suggest", question, *variant.get("after", [])]
    result = subprocess.run(args, capture_output=True, text=True, encoding="utf-8", cwd=ROOT, timeout=120)
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip()[-300:])
    return result.stdout.strip()


def body_of(sheet: str) -> str:
    """La suggestion sans sa ligne « Q: », qui ne fait que répéter la question."""
    return "\n".join(l for l in sheet.splitlines() if not re.match(r"\s*Q\s*:", l)).strip()


def glance(text: str) -> str:
    words = text.split()
    return " ".join(words[:GLANCE_WORDS]) + (" …" if len(words) > GLANCE_WORDS else "")


def copy_rate(answer: str, sheet: str) -> float:
    """Part des suites de 4 mots de la réponse qui viennent telles quelles de la suggestion."""
    norm = lambda t: re.findall(r"\w+", t.lower())
    a, s = norm(answer), norm(sheet)
    grams = [tuple(a[i:i + 4]) for i in range(len(a) - 3)]
    if not grams:
        return 0.0
    source = {tuple(s[i:i + 4]) for i in range(len(s) - 3)}
    return sum(g in source for g in grams) / len(grams)


def run_one(question: str, variant: dict, common: list[str], models: dict) -> dict:
    rules = PERSONAS[models["persona"]]
    sheet = suggestion(question, variant, common)
    row = {"question": question, "variant": variant["name"], "sheet": sheet}
    if sheet == "SKIP":
        row["skipped"] = True
        return row
    body = body_of(sheet)
    row["words"] = len(body.split())
    opening = claude(models["candidate"], (
        f"{rules}\n\nQuestion posée : {question}\n\n"
        f"Tu n'as eu le temps de lire que le début de l'aide :\n{glance(body)}\n\n"
        "Dis seulement ta première phrase."))
    full = claude(models["candidate"], (
        f"{rules}\n\nQuestion posée : {question}\n\n"
        f"Aide affichée sur ton écran :\n{body}\n\n"
        "Donne ta réponse complète, en 3 à 5 phrases."))
    verdict = claude(models["judge"], (
        f"{JUDGE_RULES}\n\nQuestion : {question}\n\n"
        f"PREMIÈRE PHRASE du candidat : {opening}\n\nRéponse complète du candidat : {full}"))
    match = re.search(r"\{.*\}", verdict, re.S)
    row.update(opening=opening, answer=full, copy=round(copy_rate(full, body), 2),
               scores=json.loads(match.group(0)) if match else {})
    return row


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("questions", type=Path, help="une question par ligne")
    parser.add_argument("--variant", action="append", default=[],
                        help="format supplémentaire : nom=fichier_de_system_prompt")
    parser.add_argument("--common", default="", help="options passées à l'app (ex. \"--profile x\")")
    parser.add_argument("--candidate", default="haiku")
    parser.add_argument("--judge", default="sonnet")
    parser.add_argument("--persona", default="novice", choices=sorted(PERSONAS))
    parser.add_argument("--jobs", type=int, default=6)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()

    variants = [
        {"name": "reponse", "args": ["--style", "reponse"]},
        {"name": "antiseche", "args": ["--style", "antiseche"]},
    ]
    for spec in args.variant:
        name, path = spec.split("=", 1)
        # --system-file est une option de la commande suggest : elle se place après elle.
        variants.append({"name": name, "args": [], "after": ["--system-file", path]})

    questions = [l.strip() for l in args.questions.read_text(encoding="utf-8").splitlines() if l.strip()]
    common = args.common.split()
    models = {"candidate": args.candidate, "judge": args.judge, "persona": args.persona}
    rows = []
    for variant in variants:
        with ThreadPoolExecutor(args.jobs) as pool:
            rows += list(pool.map(lambda q: run_one(q, variant, common, models), questions))

    if args.out:
        args.out.write_text(json.dumps(rows, ensure_ascii=False, indent=1), encoding="utf-8")

    keys = ["demarrage", "exact", "complet", "fil", "naturel"]
    print(f"{len(questions)} questions, candidat {args.candidate}, juge {args.judge}\n")
    print("| Format | Suggestions | Mots à lire | Démarrage juste | Exact | Complet | Fil | Naturel | Recopié |")
    print("|---|---|---|---|---|---|---|---|---|")
    for variant in variants:
        mine = [r for r in rows if r["variant"] == variant["name"] and not r.get("skipped") and r.get("scores")]
        if not mine:
            print(f"| {variant['name']} | 0 | | | | | | | |")
            continue
        mean = lambda k: statistics.mean(float(r["scores"].get(k, 0)) for r in mine)
        print(f"| {variant['name']} | {len(mine)}/{len(questions)} "
              f"| {statistics.mean(r['words'] for r in mine):.0f} "
              f"| {sum(int(r['scores'].get('demarrage', 0)) for r in mine)}/{len(mine)} "
              f"| {mean('exact'):.1f} | {mean('complet'):.1f} | {mean('fil'):.1f} | {mean('naturel'):.1f} "
              f"| {statistics.mean(r['copy'] for r in mine) * 100:.0f} % |")


if __name__ == "__main__":
    main()

"""Mesure les cartes sur un vrai enregistrement (podcast, vidéo, réunion) : wav ou mp3.

    python tools/eval_ecoute.py episode.mp3 --debut 600 --duree 300

1. l'app transcrit l'extrait ; 2. un modèle choisit les moments où un auditeur décrocherait, sans
voir les cartes ; 3. l'app rejoue l'extrait en temps réel et reçoit une demande de carte 1,5 s après
chaque moment ; 4. un modèle qui n'écrit pas les cartes les note : aide, inutile ou trompeuse.

Demande numpy, et miniaudio pour les mp3. L'audio part chez OpenRouter si la
transcription n'est pas locale, et le texte chez Anthropic : ne pas s'en servir sur une réunion confidentielle. Tout est écrit dans --sortie,
par défaut un dossier temporaire.
"""

import argparse
import collections
import glob
import json
import os
import re
import statistics
import subprocess
import sys
import tempfile
import wave

import numpy as np

RATE = 16000
REACTION_S = 1.5
JUDGE = "claude-sonnet-5-6"

MOMENTS = """Voici la transcription automatique, avec erreurs, d'un enregistrement, un segment \
numéroté par ligne. Imagine une personne curieuse mais étrangère au domaine. Choisis les {n} \
segments après lesquels elle risque le plus de décrocher et voudrait une explication : terme de \
métier, sigle, chiffre difficile à situer, raisonnement implicite. Répartis-les sur toute la durée, \
au moins 3 segments d'écart, aucun avant le segment 3. Réponds uniquement en JSON : \
[{{"segment":12,"attendu":"ce qu'elle voudrait comprendre, 15 mots au plus"}}]
"""

GRID = """Tu évalues un assistant d'écoute. Une personne étrangère au domaine écoute un \
enregistrement et vient d'appuyer sur une touche parce qu'elle a décroché. Elle lit la carte \
affichée en quelques secondes tout en écoutant. Sois exigeant : une carte plausible mais creuse ne \
vaut rien. Pour chaque carte, note :
- sujet : oui si elle porte sur ce qui venait d'être dit juste avant l'appui (l'attendu est \
indicatif, un autre point des deux dernières phrases convient) ;
- exact : oui si rien n'est faux, ni dans l'explication générale ni sur ce qui a été dit. Un doute \
signalé n'est pas une erreur ;
- apport : oui si elle apprend quelque chose que la personne n'avait pas entendu et qui aide à \
suivre, non si elle paraphrase ;
- verdict : "aide" (sujet, exact et apport), "inutile" (vraie mais sans apport ou hors sujet), \
"trompeuse" (une erreur qui induit en erreur) ;
- pourquoi : 20 mots au plus.
Réponds uniquement par un tableau JSON, une entrée par carte : \
[{"n":1,"sujet":true,"exact":true,"apport":true,"verdict":"aide","pourquoi":"..."}]
"""

# En réunion, la carte propose aussi une question et note les décisions.
MOMENTS_MEETING = """
C'est une réunion : parmi ces segments, prends aussi ceux où une décision, un vote ou un engagement \
vient d'être énoncé, s'il y en a.
"""

GRID_MEETING = """
C'est une réunion. Ajoute deux champs à chaque entrée :
- question : "bonne" si « À demander » peut être posée telle quelle par un participant, est précise, \
neutre et utile pour challenger, "faible" si elle est vague ou si la réponse vient d'être donnée, \
"absente" s'il n'y en a pas ;
- decision : "juste" si « À retenir » rapporte fidèlement une décision, un vote ou un engagement \
énoncé dans les dernières phrases, "ancienne" si elle date de plus tôt, "fausse" si rien de tel n'a \
été décidé ou si un élément est inexact, "manquante" si une décision vient d'être énoncée et n'est \
pas notée, "sans objet" sinon.
"""


def samples(path):
    if path.lower().endswith(".wav"):
        with wave.open(path) as w:
            if (w.getframerate(), w.getnchannels(), w.getsampwidth()) == (RATE, 1, 2):
                return np.frombuffer(w.readframes(w.getnframes()), np.int16)
    import miniaudio

    with open(path, "rb") as f:
        decoded = miniaudio.decode(f.read(), nchannels=1, sample_rate=RATE)
    return np.array(decoded.samples, np.int16)


def ask(prompt):
    """Réponse JSON (une liste) du modèle qui choisit et note."""
    out = subprocess.run(
        ["claude", "-p", "--model", JUDGE, "--tools", "", "--setting-sources", ""]
        + ["--strict-mcp-config", "--no-session-persistence"],
        input=prompt.encode(),
        capture_output=True,
        check=True,
    ).stdout.decode()
    return json.loads(re.search(r"\[.*\]", out, re.S).group(0))


def listen(args, wav, events, *extra):
    cmd = [args.app, "--reunion", args.reunion, "--wav", wav, "--log-events", events, *extra]
    subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    with open(events, encoding="utf-8") as f:
        events = [json.loads(line) for line in f]
    # Crédit OpenRouter bas : des transcriptions simultanées sont refusées. Une mesure trouée ne vaut rien.
    failed = [e for e in events if e["kind"] == "stt_error"]
    if failed:
        sys.exit(f"{len(failed)} transcriptions en échec, mesure abandonnée : {failed[0]['error'][:200]}")
    # L'horloge de l'app part avant le chargement de la transcription locale, celle de l'extrait après.
    start = next(e["t_ms"] for e in events if e.get("text", "").startswith("Lecture de"))
    return [{**e, "t_ms": e["t_ms"] - start} for e in events]


def segment_ends(audio, folder):
    """Fin de chaque segment dans l'extrait, en secondes : on retrouve son début par corrélation."""
    # L'app ajoute une seconde de silence en fin de fichier, que le dernier segment peut contenir.
    audio = np.concatenate([audio, np.zeros(3 * RATE)]).astype(np.float32)
    pos, ends = 0, {}
    for path in sorted(glob.glob(os.path.join(folder, "segment_*.wav"))):
        segment = samples(path).astype(np.float32)
        key, window = segment[: 2 * RATE], audio[pos:]
        size = 1 << (len(window) + len(key)).bit_length()  # puissance de deux : FFT bien plus rapide
        product = np.fft.rfft(window, size) * np.conj(np.fft.rfft(key, size))
        score = np.fft.irfft(product, size)[: max(1, len(window) - len(key))]
        energy = np.concatenate([[0], np.cumsum(window.astype(np.float64) ** 2)])
        norm = np.sqrt(energy[len(key) : len(key) + len(score)] - energy[: len(score)])
        # Plancher relatif : dans un silence, le bruit de calcul divisé par ~0 passerait pour un sommet.
        size_key = np.linalg.norm(key)
        score = score / (np.maximum(norm, 0.1 * size_key) * size_key + 1)
        assert score.max() > 0.9, f"{path} introuvable dans l'extrait"
        pos += int(score.argmax())
        ends[int(path[-7:-4])] = (pos + len(segment)) / RATE
    return ends


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("audio")
    parser.add_argument("--debut", type=float, default=0, help="début de l'extrait, en secondes")
    parser.add_argument("--duree", type=float, default=300, help="durée de l'extrait, en secondes")
    parser.add_argument("--cartes", type=int, default=8)
    parser.add_argument("--reunion", default="video", choices=["technique", "codir", "video"])
    parser.add_argument("--app", default=os.path.join("target", "release", "jargonoth"))
    parser.add_argument("--sortie", default=None, help="un moments.json déjà présent est repris")
    parser.add_argument("--moments-seulement", action="store_true")
    args = parser.parse_args()
    out = args.sortie or tempfile.mkdtemp(prefix="eval_ecoute_")
    os.makedirs(out, exist_ok=True)
    args.app = os.path.abspath(args.app)

    start = int(args.debut * RATE)
    audio = samples(args.audio)[start : start + int(args.duree * RATE)]
    wav = os.path.join(out, "extrait.wav")
    with wave.open(wav, "wb") as w:
        w.setparams((1, 2, RATE, 0, "NONE", ""))
        w.writeframes(audio.tobytes())

    meeting = args.reunion != "video"
    kept = os.path.join(out, "moments.json")
    if not os.path.exists(kept):
        folder = tempfile.mkdtemp(prefix="segments_", dir=out)
        events = os.path.join(out, "lecture.jsonl")
        heard = listen(args, wav, events, "--fast", "--dump-segments", folder)
        lines = [f"{e['index']} {e['text']}" for e in heard if e["kind"] == "segment"]
        ends = segment_ends(audio, folder)
        prompt = MOMENTS.format(n=args.cartes) + meeting * MOMENTS_MEETING
        chosen = ask(prompt + "\n" + "\n".join(lines))
        latest = len(audio) / RATE - 0.5  # après la fin du fichier, l'app n'écoute plus
        chosen = [(min(ends[m["segment"]] + REACTION_S, latest), m["attendu"]) for m in chosen]
        with open(kept, "w", encoding="utf-8") as f:
            json.dump(chosen, f, ensure_ascii=False)
    with open(kept, encoding="utf-8") as f:
        moments = json.load(f)
    if args.moments_seulement:
        return
    print(f"{len(moments)} moments choisis, écoute en temps réel ({len(audio) / RATE:.0f} s)...")

    at = ",".join(f"{t:.1f}" for t, _ in moments)
    events = listen(args, wav, os.path.join(out, "ecoute.jsonl"), "--cartes-a", at)
    said = [(e["t_ms"] - e["total_ms"], e["text"]) for e in events if e["kind"] == "segment"]
    cards = [(e["t_ms"] - e["total_ms"], e) for e in events if e["kind"] == "card"]
    prompt, shown = GRID + meeting * GRID_MEETING, []
    for n, (t, wanted) in enumerate(moments, 1):
        ms = t * 1000
        near = [c for when, c in cards if abs(when - ms) < 3000]
        card = near[0] if near else {"fields": [], "note": "aucune carte"}
        text = "\n".join(f"{f['label']} : {f['text']}" for f in card["fields"]) or card["note"]
        context = [x for when, x in said if ms - 60000 < when <= ms + 1200]
        shown.append((t, wanted, context[-2:], card, text))
        prompt += f"\n### Carte {n}\nAttendu : {wanted}\nEntendu dans la minute :\n"
        prompt += "\n".join(context) + f"\nCARTE AFFICHÉE :\n{text}\n"
    marks = ask(prompt)
    assert len(marks) == len(shown), "le juge n'a pas noté toutes les cartes"

    for (t, wanted, context, card, text), mark in zip(shown, marks):
        print(f"\n[{t:.0f} s] {wanted}\n  entendu : {' / '.join(context)}")
        print("  " + text.replace("\n", "\n  "))
        extra = "".join(f" [{k} : {mark[k]}]" for k in ("question", "decision") if k in mark)
        print(f"  => {mark['verdict'].upper()}{extra} : {mark['pourquoi']}")
    total = collections.Counter(m["verdict"] for m in marks)
    with open(os.path.join(out, "notes.json"), "w", encoding="utf-8") as f:
        json.dump([{"t": s[0], "attendu": s[1], "carte": s[4], **m, "first_ms": s[3].get("first_ms")}
                   for s, m in zip(shown, marks)], f, ensure_ascii=False, indent=1)
    delays = sorted(c["first_ms"] / 1000 for _, _, _, c, _ in shown if "first_ms" in c)
    print("\n" + ", ".join(f"{k} : {v}" for k, v in total.items()))
    if delays:
        print(f"première ligne : médiane {statistics.median(delays):.1f} s, max {delays[-1]:.1f} s")
    print(f"détail : {out}")


if __name__ == "__main__":
    main()

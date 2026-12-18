#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Classe les éléments d'un balayage de `tools/survey.py` d'après leurs captures : combien de scènes distinctes une démo
a-t-elle montrées ? (« ok » ne dit pas qu'elle affiche quelque chose : écran noir, boîte de réglages, plantage tardif.)

  python3 -I tools/scenes.py DOSSIER_DE_BALAYAGE [--list]

Une capture est « vivante » si son niveau moyen dépasse DARK, « variée » si en plus son écart-type dépasse FLAT (vignette
16×12 en niveaux de gris, comme `survey_diff.py`). Les scènes sont les captures variées distantes de plus de THRESHOLD.
Classes : rendu (3 scènes ou plus), peu de scènes (1 ou 2), écran uni, noir, plantage (état autre que ok/exit).
Avec `--list` : une ligne par élément (scènes, son, `audio_repeat`, message). Dépendance : ImageMagick (magick)."""
import collections
import json
import os
import subprocess
import sys

DARK, FLAT, THRESHOLD = 8.0, 6.0, 18.0


def thumb(path):
    r = subprocess.run(["magick", path, "-resize", "16x12!", "-colorspace", "Gray", "-depth", "8", "gray:-"], capture_output=True)
    return list(r.stdout) if len(r.stdout) == 192 else None


def mean_std(t):
    m = sum(t) / len(t)
    return m, (sum((x - m) ** 2 for x in t) / len(t)) ** 0.5


def scenes(d, r):
    """(captures, vivantes unies, variées, scènes distinctes) d'un élément."""
    ts = [thumb(os.path.join(d, "shots", r["id"], s)) for s in r.get("shots", [])]
    ts = [t for t in ts if t is not None]
    live = [t for t in ts if mean_std(t)[0] >= DARK]
    varied = [t for t in live if mean_std(t)[1] >= FLAT]
    uniq = []
    for t in varied:
        if all(sum(abs(a - b) for a, b in zip(t, u)) / 192 >= THRESHOLD for u in uniq):
            uniq.append(t)
    return len(ts), len(live) - len(varied), len(varied), len(uniq)


def klass(r, n_scenes, n_flat, n_var):
    if r["status"] not in ("ok", "exit"):
        return "plantage/" + r["status"]
    if n_scenes >= 3:
        return "rendu (3 scènes ou plus)"
    if n_scenes >= 1:
        return "peu de scènes (1-2)"
    return "écran uni" if n_flat and not n_var else "noir"


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(args) != 1:
        sys.exit(__doc__)
    d = args[0]
    rows = [json.loads(l) for l in open(os.path.join(d, "results.jsonl"))]
    count, lines = collections.Counter(), []
    for r in rows:
        n_shots, n_flat, n_var, n_scenes = scenes(d, r)
        c = klass(r, n_scenes, n_flat, n_var)
        count[c] += 1
        rep = (r.get("audio_repeat") or {}).get("total", "")
        lines.append((n_scenes, f"{r['status']:6} scènes={n_scenes:<2} son={r.get('sound_peak')!s:<6} rép={rep!s:<8} {r['id'][-52:]} {(r.get('message') or '')[:60]}"))
    print(f"{len(rows)} éléments :", ", ".join(f"{k} {n}" for k, n in count.most_common()))
    if "--list" in sys.argv:
        for _, l in sorted(lines):
            print(l)


if __name__ == "__main__":
    main()

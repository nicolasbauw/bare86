#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Non-régression : compare deux passages de `tools/survey.py` sur les mêmes éléments (ancien et nouveau
binaire de Bare86, mêmes options).

  python3 -I tools/survey_diff.py AVANT APRÈS [--out DOSSIER] [--all]

Pour chaque élément présent des deux côtés :
- état (`ok`, `exit`…), message de Bare86, écran figé (`static`) ;
- son figé (`sound_stuck`, survey.py : silence ou bourdon constant après une musique) apparu ou avancé ;
- son rejoué (`audio_repeat`, src/audiocheck.rs : blocs du flux DMA relus avant d'être réécrits) apparu ou multiplié par 10 ;
- images noires ;
- IRQ 0 en retard (`irq0_late`, au-delà de 0,5 ms : la marge du lecteur MIDAS) : signalé si la part passe de moins de
  2 % à plus de 5 %, sur au moins 200 IRQ ;
- scènes : chaque capture d'un côté est cherchée parmi toutes celles de l'autre (vignettes 16×12 en niveaux
  de gris, écart moyen sous `--threshold`), sans tenir compte de l'instant : les démos ne sont pas
  déterministes à la seconde près. `couv.` est la part des captures d'un côté retrouvées de l'autre (les
  images noires ou unies ne comptent pas). Une démo bloquée dans une scène ne montre plus les suivantes : la
  couverture de l'AVANT par l'APRÈS chute.

Un même binaire passé deux fois ne donne pas les mêmes images : la phase de l'animation change (caméra 3D,
plasma, nuages). Sur le CD 27, deux passages équivalents descendent jusqu'à 40 % de couverture (TARTOPOM),
et un blocage tardif (SMEGMA figée vers 50 s sur 60) n'en retire que deux captures. La couverture est donc
seulement affichée (`--min-coverage` pour en faire un signalement) ; le contrôle des images se fait à l'œil
sur les planches avant/après, et le son figé est le signal automatique d'un blocage. Avec `--out`, une planche par
élément signalé (AVANT au-dessus, APRÈS dessous ; tous les éléments avec `--all`) et un rapport (diff.md).
Code de sortie 1 si un élément est signalé. Dépendance : ImageMagick (magick, montage).
"""

import argparse
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

TW, TH = 16, 12
FLAT = 6.0  # écart-type (sur 255) en dessous duquel une vignette est unie (noir, fondu)
DARK = 8.0  # niveau moyen en dessous duquel une capture est noire


def load(d):
    last = {}
    for line in open(os.path.join(d, "results.jsonl")):
        r = json.loads(line)
        last[r["id"]] = r
    return last


def thumb(path):
    """Vignette en niveaux de gris (liste d'octets), ou None si illisible."""
    out = subprocess.run(["magick", path, "-resize", f"{TW}x{TH}!", "-colorspace", "Gray", "-depth", "8", "gray:-"],
                         capture_output=True).stdout
    return list(out) if len(out) == TW * TH else None


def stats(t):
    m = sum(t) / len(t)
    return m, (sum((x - m) ** 2 for x in t) / len(t)) ** 0.5


def dist(a, b):
    return sum(abs(x - y) for x, y in zip(a, b)) / len(a)


def thumbs(d, r, pool):
    names = [s for s in r.get("shots", []) if s != "f.png"] or [s for s in r.get("shots", [])]
    paths = [os.path.join(d, "shots", r["id"], s) for s in names]
    return [t for t in pool.map(thumb, paths) if t is not None]


def coverage(src, dst, threshold):
    """Part des vignettes non unies de `src` qui ont une voisine dans `dst` ; None si aucune à chercher."""
    seen = [t for t in src if stats(t)[1] >= FLAT]
    if not seen:
        return None
    if not dst:
        return 0.0
    return sum(1 for t in seen if min(dist(t, u) for u in dst) < threshold) / len(seen)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("before")
    ap.add_argument("after")
    ap.add_argument("--out", help="planches des éléments signalés et rapport diff.md")
    ap.add_argument("--threshold", type=float, default=18.0, help="écart moyen (sur 255) sous lequel deux vignettes sont la même scène")
    ap.add_argument("--min-coverage", type=float, default=0.0, help="couverture en dessous de laquelle un élément est signalé (0 : jamais, la couverture est seulement affichée)")
    ap.add_argument("--all", action="store_true", help="afficher aussi les éléments sans écart")
    args = ap.parse_args()
    a, b = load(args.before), load(args.after)
    common = sorted(set(a) & set(b))
    lines = [f"# {args.before} → {args.after}", "", f"{len(common)} éléments communs ; {len(set(a) - set(b))} seulement avant, {len(set(b) - set(a))} seulement après.", ""]
    flagged = []
    with ThreadPoolExecutor(8) as pool:
        for i in common:
            x, y = a[i], b[i]
            why = []
            if x.get("status") != y.get("status"):
                why.append(f"état {x.get('status')} → {y.get('status')}")
            if (x.get("message") or "") != (y.get("message") or ""):
                why.append(f"message {(x.get('message') or '')[:50]!r} → {(y.get('message') or '')[:50]!r}")
            if bool(x.get("static")) != bool(y.get("static")):
                why.append(f"figé {bool(x.get('static'))} → {bool(y.get('static'))}")
            sx, sy = x.get("sound_stuck"), y.get("sound_stuck")
            if sy is not None and (sx is None or sy < sx - 5):
                why.append(f"son figé à {sy} s" + (f" (avant : {sx} s)" if sx is not None else ""))
            elif sx is not None and sy is None:
                why.append(f"son figé à {sx} s avant, plus après")
            rx, ry = (x.get("audio_repeat") or {}).get("total", 0), (y.get("audio_repeat") or {}).get("total", 0)
            if ry >= 1000 and ry >= 10 * max(rx, 1):
                ay = y["audio_repeat"]
                why.append(f"son rejoué : {ry} fenêtres, canal {ay['ch']}, écart {ay['lag']} octets" + (f" (avant : {rx})" if rx else ""))
            lx, ly = x.get("irq0_late"), y.get("irq0_late")
            if lx and ly and lx[1] >= 200 and ly[1] >= 200 and lx[0] < 0.02 * lx[1] and ly[0] > 0.05 * ly[1]:
                why.append(f"IRQ 0 en retard {lx[0]}/{lx[1]} → {ly[0]}/{ly[1]}")
            tx, ty = thumbs(args.before, x, pool), thumbs(args.after, y, pool)
            dx = sum(1 for t in tx if stats(t)[0] < DARK)
            dy = sum(1 for t in ty if stats(t)[0] < DARK)
            if abs(dx - dy) > 1:
                why.append(f"images noires {dx} → {dy}")
            cab, cba = coverage(tx, ty, args.threshold), coverage(ty, tx, args.threshold)
            cov = "/".join("-" if c is None else f"{c:.0%}" for c in (cab, cba))
            if any(c is not None and c < args.min_coverage for c in (cab, cba)):
                why.append(f"scènes : couv. {cov}")
            if why or args.all:
                lines.append(f"- `{i}` — {x.get('status')} → {y.get('status')}, couv. {cov}" + (" : " + " ; ".join(why) if why else ""))
            if why:
                flagged.append(i)
    lines += ["", f"{len(flagged)} élément(s) signalé(s)."]
    print("\n".join(lines))
    if args.out:
        os.makedirs(args.out, exist_ok=True)
        for i in (common if args.all else flagged):
            sheets = [os.path.join(d, "sheets", i + ".png") for d in (args.before, args.after)]
            if all(os.path.exists(s) for s in sheets):
                subprocess.run(["montage", "-label", "avant", sheets[0], "-label", "après", sheets[1], "-tile", "1x",
                                "-geometry", "+2+6", "-pointsize", "13", os.path.join(args.out, i + ".png")],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        open(os.path.join(args.out, "diff.md"), "w").write("\n".join(lines) + "\n")
    return 1 if flagged else 0


if __name__ == "__main__":
    sys.exit(main())

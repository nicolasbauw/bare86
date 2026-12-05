#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Liste les résultats de balayage qui ont des ouvertures de fichiers échouées (champ `open_fail`, rempli par survey.py
d'après la sortie `[open-fail]` de Bare86) : une démo qui ne trouve pas ses données tourne souvent à vide. Les résultats
antérieurs au champ n'en ont pas : relancer ces éléments (`survey.py --redo`) pour les voir.

  python3 -I tools/open-fails.py --pc "CD PC Team" [--max-scenes 10]"""
import argparse
import glob
import json
import os


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pc", required=True)
    ap.add_argument("--max-scenes", type=int, default=10, help="ne montrer que les résultats d'au plus N scènes (défaut 10)")
    a = ap.parse_args()
    seen = set()
    for f in sorted(glob.glob(os.path.join(a.pc, "scan*", "results.jsonl"))):
        for l in open(f, encoding="utf-8", errors="replace"):
            try:
                x = json.loads(l)
            except ValueError:
                continue
            fails = x.get("open_fail")
            if not fails or (x.get("kept") or 0) > a.max_scenes or x.get("id") in seen:
                continue
            seen.add(x.get("id"))
            print(f"{x.get('item')} [{x.get('only') or x.get('exe')}] {x.get('kept', 0)} scène(s) : {', '.join(fails[:4])}")
    print(f"{len(seen)} résultat(s)")


if __name__ == "__main__":
    main()

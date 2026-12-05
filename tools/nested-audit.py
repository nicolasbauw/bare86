#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Audit des démos cachées (lecture seule) : pour chaque archive d'un CD, dépaquète TOUT (archives dans les archives,
sans limite de profondeur, alors que `survey.py` n'en dépaquette qu'un niveau), liste les exécutables et les compare aux
résultats existants (tous les `scan*/results.jsonl`). Rend, par archive, les exécutables SANS résultat, les archives
qui n'ont pas pu être dépaquetées et les exécutables déguisés (.DAT/.BAT).

  python3 -I tools/nested-audit.py --pc "CD PC Team" --cds 36-36 [--all] [--out rapport.tsv]

Par défaut seules les archives du périmètre (`docs/scope-cd.txt` + catégories) sont vues ; `--all` : tout le CD.
Rien n'est écrit dans `CD PC Team` : les extractions vont dans un dossier temporaire, effacé après chaque archive."""
import argparse
import glob
import json
import os
import shutil
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cdscan  # noqa: E402
import survey  # noqa: E402


def full_extract(path, dest):
    """Dépaquette `path` puis, tant qu'il en reste, les archives qu'il contient (profondeur 6 au plus).
    Rend la liste des archives qui n'ont rien donné."""
    survey.extract(path, dest)
    failed = []
    for _ in range(6):
        todo = []
        for root, _, files in os.walk(dest):
            for f in files:
                if f.lower().endswith(survey.ARCHIVES):
                    inner = os.path.join(root, f)
                    out = os.path.join(root, os.path.splitext(f)[0] + "_x")
                    if not os.path.isdir(out):
                        todo.append((inner, out))
        if not todo:
            break
        for inner, out in todo:
            try:
                ok = survey.extract(inner, out, 1)
            except Exception:  # noqa: BLE001
                ok = False
            if not ok:
                failed.append(os.path.relpath(inner, dest))
                os.makedirs(out, exist_ok=True)  # ne pas réessayer
    return failed


def executables(work):
    out = []
    for root, _, files in os.walk(work):
        for f in files:
            p = os.path.join(root, f)
            if f.lower().endswith((".exe", ".com")) and survey.kind(p):
                out.append((os.path.relpath(p, work).replace("\\", "/"), survey.kind(p), os.path.getsize(p)))
            elif os.path.splitext(f)[1].lower() in (".dat", "") and survey.disguised_bat(p):
                out.append((os.path.relpath(p, work).replace("\\", "/"), "déguisé", os.path.getsize(p)))
    return sorted(out)


def covered(pc):
    """item -> ensemble des exécutables (minuscules) qui ont un résultat dans un scan quelconque."""
    cov = {}
    for f in glob.glob(os.path.join(pc, "scan*", "results.jsonl")):
        for l in open(f, encoding="utf-8", errors="replace"):
            try:
                x = json.loads(l)
            except ValueError:
                continue
            e = x.get("only") or x.get("exe")
            if e:
                cov.setdefault(x.get("item"), set()).add(e.replace("\\", "/").lower())
    return cov


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pc", required=True)
    ap.add_argument("--cds", required=True, help="intervalle, ex. 27-40")
    ap.add_argument("--all", action="store_true", help="tout le CD, pas seulement le périmètre")
    ap.add_argument("--out", help="rapport TSV")
    ap.add_argument("--tmp", default=None, help="dossier d'extraction (défaut : temporaire)")
    a = ap.parse_args()
    sys.stdout.reconfigure(errors="replace")  # noms de fichiers non UTF-8 dans les archives
    pc = os.path.abspath(a.pc)
    src = os.path.join(pc, "dos-demos")
    lo, hi = (int(x) for x in a.cds.split("-"))
    rules = cdscan.load_scope_rules(os.path.join(HERE, "..", "docs", "scope-cd.txt"))
    cov = covered(pc)
    rows = []
    for cd in range(lo, hi + 1):
        items, allitems = cdscan.scope(src, cd, rules)
        for rel in (allitems if a.all else items):
            path = os.path.join(src, rel)
            if not os.path.isfile(path) or not rel.lower().endswith(survey.ARCHIVES):
                continue
            tmp = tempfile.mkdtemp(prefix="audit-", dir=a.tmp)
            try:
                failed = full_extract(path, tmp)
                exes = executables(tmp)
            finally:
                shutil.rmtree(tmp, ignore_errors=True)
            done = cov.get(rel, set())
            missing = [(p, k, s) for p, k, s in exes if p.lower() not in done]
            scope_flag = "périmètre" if rel in items else "hors"
            rows.append((cd, rel, scope_flag, len(exes), len(exes) - len(missing), missing, failed))
            if missing or failed:
                print(f"CD {cd} {rel} [{scope_flag}] : {len(exes)} exécutable(s), {len(missing)} sans résultat"
                      + (f", archives non dépaquetées : {failed}" if failed else ""))
                for p, k, s in missing:
                    print(f"      {p}  ({k}, {s} o)")
    if a.out:
        with open(a.out, "w", encoding="utf-8", errors="replace") as f:
            f.write("cd\titem\tportee\texes\tcouverts\tmanquants\tnon_depaquetees\n")
            for cd, rel, sc, n, c, missing, failed in rows:
                f.write(f"{cd}\t{rel}\t{sc}\t{n}\t{c}\t{';'.join(p for p, _, _ in missing)}\t{';'.join(failed)}\n")
    print(f"{len(rows)} archive(s) vue(s)")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Un dossier de résultats par CD (`scan-cdNN/`), composé à partir des meilleurs résultats déjà
obtenus dans tous les `scan*/` : on ne relance que ce qui manque ou reste faible.

  python3 -I tools/cdscan.py --pc "CD PC Team" --cds 27-41 [--compose] [--todo] [--prune]

Sans option : affiche seulement le bilan par CD. `--compose` crée/rafraîchit `scan-cdNN/`
(results.jsonl, shots/, sheets/, items-cdNN.txt, COMPARAISON.md) ; `--todo` écrit `todo-cdNN.txt`
(éléments à lancer : jamais traités ou en échec) dans chaque dossier ; `--compose` écarte aussi (`--prune` : seulement)
les captures et planches qui ne correspondent plus à aucun résultat, vers `cdscan-orphelins/scan-cdNN/`.

Périmètre d'un CD (démos et intros 64K) : dossiers de catégorie de `targets.py`, puis les
corrections de `docs/scope-cd.txt` (« + chemin » inclut, « - chemin » exclut ; préfixes de
chemin relatif à `dos-demos/`)."""
import argparse
import collections
import datetime
import glob
import json
import os
import re
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import survey  # noqa: E402
import targets  # noqa: E402

SKIP_SCANS = {"scan-une-scene-premier-essai-abandonne"}
GOOD = ("exit", "ok")


def cd_of(rel):
    m = re.match(r"(?:pcteam|sceneorg)_cd(\d+)", rel)
    return int(m.group(1)) if m else None


DUPS = {}  # id -> note : « ~ id | note » dans scope-cd.txt, même fichier qu'un autre résultat : écarté (pas traité deux fois)
# id -> dossier de balayage : « = id | scan-… | note » dans scope-cd.txt, résultat imposé (le meilleur selon `quality` est périmé :
# MELONI, dont l'ancien écran de fin animé comptait plus de scènes que la vraie intro, obtenue depuis avec d'autres touches)
PINS = {}


def load_scope_rules(path):
    """(inclusions, exclusions, notes) ; « ! chemin | note » : défaut connu (rangé dans le tableau, pas relancé)."""
    inc, exc, notes = [], [], {}
    if os.path.exists(path):
        for l in open(path, encoding="utf-8"):
            if l.lstrip()[:1] == "~":
                k, _, v = l.strip()[1:].partition("|")
                DUPS[k.strip()] = v.strip()
                continue
            if l.lstrip()[:1] == "!":
                k, _, v = l.strip()[1:].partition("|")
                notes[k.strip()] = v.strip()
                continue
            if l.lstrip()[:1] == "=":
                k, scan, _ = (f.strip() for f in (l.strip()[1:] + "||").split("|", 2))
                PINS[k] = scan
                continue
            l = l.split("#")[0].strip()
            if l[:1] == "+":
                inc.append(l[1:].strip())
            elif l[:1] == "-":
                exc.append(l[1:].strip())
    return inc, exc, notes


def under(rel, prefix):
    if prefix.endswith("$"):  # « chemin$ » : cet élément seulement, pas ce qu'il y a dessous
        return rel == prefix[:-1]
    return rel == prefix or rel.startswith(prefix.rstrip("/") + "/")


def scope(src, cd, rules):
    """(éléments du périmètre, tous les éléments du CD)."""
    inc, exc, _ = rules
    # Un CD peut porter, à côté des dossiers de PC Team, un miroir de scene.org (`sceneorg_cdNN`, rangé à part
    # à l'extraction) ; les CD 51, 61 et 76 n'ont que lui.
    allitems = sorted(
        os.path.relpath(i, src)
        for base in (os.path.join(src, f"{p}_cd{cd}") for p in ("pcteam", "sceneorg"))
        if os.path.isdir(base)
        for i in survey.collect(base)
    )
    out = []
    for rel in allitems:
        parts = rel.split("/")
        stem = os.path.splitext(parts[-1])[0]
        cat = any(targets.CATEGORY.match(p) for p in parts[1:-1]) or bool(targets.CATEGORY.match(stem))
        if any(under(rel, p) for p in inc):
            cat = True
        if any(under(rel, p) for p in exc):
            cat = False
        if cat:
            out.append(rel)
    return out, allitems


def all_results(pc):
    """id -> liste de (dossier de balayage, ordre, enregistrement)."""
    res = collections.defaultdict(list)
    order = 0
    for f in sorted(glob.glob(os.path.join(pc, "scan*", "results.jsonl")), key=os.path.getmtime):
        d = os.path.basename(os.path.dirname(f))
        if d in SKIP_SCANS:
            continue
        for l in open(f, encoding="utf-8"):
            try:
                x = json.loads(l)
            except ValueError:
                continue
            order += 1
            res[x.get("id")].append((d, order, x))
    return res


def quality(entry):
    d, order, x = entry
    ended = x.get("status") == "error" and "end of input" in str(x.get("message", ""))  # fin du script de touches : démo longue, pas un échec
    ended = ended or (x.get("status") == "timeout" and x.get("kept", 0) >= 5)  # limite de temps atteinte en pleine animation
    return (x.get("status") in GOOD or ended, x.get("kept", 0) > 0, min(x.get("kept", 0), 40), not x.get("static"), order)


def best_of(entries):
    return max(entries, key=quality)


def weak(x):
    """Raison pour laquelle un résultat reste à instruire (chaîne vide : correct)."""
    if x is None:
        return "jamais lancé"
    # « end of input » : la liste de touches s'est terminée avant la limite de temps, pas un échec de la démo
    ended = x.get("status") == "error" and "end of input" in str(x.get("message", ""))
    ended = ended or (x.get("status") == "timeout" and x.get("kept", 0) >= 5)
    if x.get("status") not in GOOD and not ended:
        return str(x.get("status"))
    if x.get("kept", 0) < 5:
        return f"{x.get('kept', 0)} scène(s)"
    if x.get("static"):
        return "statique"
    return ""


def sheet_id(name):
    """Identifiant d'une planche : `ID.png` ou `ID.N.png` (pages suivantes)."""
    return re.sub(r"(\.\d+)?\.png$", "", name)


def prune(pc, out):
    """Déplace dans `cdscan-orphelins/scan-cdNN/` les captures et planches qui ne correspondent à aucun résultat de
    `results.jsonl` (doublon `élément__exe`, élément sorti du périmètre ou renommé). Rend le nombre d'entrées déplacées."""
    ids = {json.loads(l)["id"] for l in open(os.path.join(out, "results.jsonl"), encoding="utf-8") if l.strip()}
    moved = 0
    for sub in ("shots", "sheets"):
        d = os.path.join(out, sub)
        for n in sorted(os.listdir(d)) if os.path.isdir(d) else []:
            if n in ids or (sub == "sheets" and (n[:-4] in ids or sheet_id(n) in ids)):
                continue
            t = os.path.join(pc, "cdscan-orphelins", os.path.basename(out), sub)
            os.makedirs(t, exist_ok=True)
            if os.path.exists(os.path.join(t, n)):
                shutil.rmtree(os.path.join(t, n)) if os.path.isdir(os.path.join(t, n)) else os.remove(os.path.join(t, n))
            shutil.move(os.path.join(d, n), os.path.join(t, n))
            moved += 1
    return moved


def compose(pc, cd, items, results, do_compose, do_todo, notes=None):
    notes = notes or {}
    out = os.path.join(pc, f"scan-cd{cd}")
    by_item = collections.defaultdict(list)
    for rid, entries in results.items():
        if rid in DUPS:
            continue
        pinned = [e for e in entries if e[0] == PINS.get(rid)]
        b = max(pinned, key=quality) if pinned else best_of(entries)
        by_item[b[2].get("item")].append((b, bool(pinned)))
    # Un même exécutable sous deux identifiants (« élément » des balayages ordinaires, « élément__exe » de ceux
    # qui suivent une liste d'exécutables : non-régression, essais) : une seule ligne, le meilleur résultat (ou
    # celui qu'épingle `scope-cd.txt`).
    for item, bs in by_item.items():
        per_exe = {}
        for b, pin in bs:
            k = str(b[2].get("exe") or b[2].get("only") or b[2].get("id")).lower()
            cur = per_exe.get(k)
            if cur is None or (pin, quality(b)) > (cur[1], quality(cur[0])):
                per_exe[k] = (b, pin)
        by_item[item] = [b for b, _ in per_exe.values()]
    rows, todo, kept_ids, weak_exes = [], [], [], []
    for rel in items:
        bests = by_item.get(rel, [])
        known = next((v for k, v in notes.items() if under(rel, k)), None)
        if known:
            for b in bests:
                rows.append((rel, b, "connu : " + known))
                kept_ids.append(b)
            if not bests:
                rows.append((rel, None, "connu : " + known))
            continue
        if not bests:
            rows.append((rel, None, None))
            todo.append(rel)
            continue
        # plusieurs exécutables possibles (exe-list) : on les garde tous
        for b in bests:
            rows.append((rel, b, weak(b[2])))
            kept_ids.append(b)
            if weak(b[2]) and len(bests) > 1:
                weak_exes.append((b[2].get("id"), weak(b[2])))
        if all(weak(b[2]) for b in bests):
            todo.append(rel)
    if do_compose:
        os.makedirs(os.path.join(out, "shots"), exist_ok=True)
        os.makedirs(os.path.join(out, "sheets"), exist_ok=True)
        with open(os.path.join(out, "results.jsonl"), "w", encoding="utf-8") as f:
            for d, _, x in kept_ids:
                f.write(json.dumps(x, ensure_ascii=False) + "\n")
        for d, _, x in kept_ids:
            rid = x["id"]
            if d == os.path.basename(out):
                # résultat déjà dans le dossier du CD (composition précédente) : même enregistrement ailleurs ? alors ses captures y sont à jour
                alt = next((e for e in results[rid] if e[0] != d and e[2].get("seconds") == x.get("seconds") and e[2].get("kept") == x.get("kept")), None)
                if alt:
                    d = alt[0]
            s = os.path.join(pc, d, "shots", rid)
            t = os.path.join(out, "shots", rid)
            if os.path.isdir(s) and os.path.abspath(s) != os.path.abspath(t):
                # le résultat retenu peut être plus récent que ce que le dossier du CD contient déjà : on remplace
                if not os.path.isdir(t) or sorted(os.listdir(s)) != sorted(os.listdir(t)):
                    shutil.rmtree(t, ignore_errors=True)
                    shutil.copytree(s, t)
            for sh in glob.glob(os.path.join(pc, d, "sheets", rid + ".png")) + glob.glob(os.path.join(pc, d, "sheets", rid + ".*.png")):
                t = os.path.join(out, "sheets", os.path.basename(sh))
                if os.path.abspath(sh) != os.path.abspath(t) and (not os.path.exists(t) or os.path.getsize(t) != os.path.getsize(sh)):
                    shutil.copy2(sh, t)
        with open(os.path.join(out, f"items-cd{cd}.txt"), "w", encoding="utf-8") as f:
            f.write("\n".join(items) + "\n")
        prune(pc, out)
    if do_todo and os.path.isdir(out):
        with open(os.path.join(out, f"todo-cd{cd}.txt"), "w", encoding="utf-8") as f:
            f.write("\n".join(todo) + ("\n" if todo else ""))
    compose.weak_exes = weak_exes
    return rows, todo, out


def comparison(pc, cd, rows, allitems, items, out):
    folders = collections.Counter("/".join(r.split("/")[1:3]) for r in allitems if r not in set(items))
    n_ok = len({r for r, b, w in rows if b and not w})
    lines = [f"# CD {cd} — contenu du CD et sorties", "",
             f"Généré le {datetime.date.today()} par `tools/cdscan.py`. Périmètre : démos et intros 64K "
             f"(dossiers de catégorie + `docs/scope-cd.txt`).", "",
             f"- Éléments du CD : {len(allitems)} · dans le périmètre : {len(items)} · corrects (≥ 5 scènes) : {n_ok}", "",
             "| élément | exécutable | statut | scènes | durée (s) | résultat issu de | à instruire |", "|:--|:--|:--|--:|--:|:--|:--|"]
    for rel, b, w in rows:
        if b is None:
            lines.append(f"| `{rel}` | | | | | | {w or 'jamais lancé'} |")
            continue
        d, _, x = b
        lines.append(f"| `{rel}` | {x.get('exe', '')} | {x.get('status')} | {x.get('kept', 0)} | {x.get('seconds', '')} | {d} | {w} |")
    lines += ["", "## Hors périmètre (non lancés)", ""]
    lines += [f"- `{k}` : {v}" for k, v in sorted(folders.items())]
    open(os.path.join(out, "COMPARAISON.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pc", required=True, help="dossier `CD PC Team` (contient dos-demos/ et les scan*/)")
    ap.add_argument("--cds", required=True, help="intervalle, ex. 27-41")
    ap.add_argument("--compose", action="store_true")
    ap.add_argument("--todo", action="store_true")
    ap.add_argument("--prune", action="store_true", help="seulement écarter les captures et planches orphelines (sans recomposer)")
    ap.add_argument("--scope-file", default=os.path.join(HERE, "..", "docs", "scope-cd.txt"))
    args = ap.parse_args()
    pc = os.path.abspath(args.pc)
    src = os.path.join(pc, "dos-demos")
    lo, _, hi = args.cds.partition("-")  # « 54 » ou « 27-41 »
    lo, hi = int(lo), int(hi or lo)
    if args.prune:
        for cd in range(lo, hi + 1):
            out = os.path.join(pc, f"scan-cd{cd}")
            if os.path.exists(os.path.join(out, "results.jsonl")):
                print(f"CD {cd}: {prune(pc, out)} entrée(s) écartée(s)")
        return 0
    rules = load_scope_rules(args.scope_file)
    results = all_results(pc)
    for cd in range(lo, hi + 1):
        items, allitems = scope(src, cd, rules)
        if not allitems:
            print(f"CD {cd}: absent de dos-demos")
            continue
        out = os.path.join(pc, f"scan-cd{cd}")
        if (args.compose or args.todo) and not os.path.isdir(out):
            os.makedirs(out)
        rows, todo, out = compose(pc, cd, items, results, args.compose, args.todo, rules[2])
        if args.compose:
            comparison(pc, cd, rows, allitems, items, out)
        n_ok = len({r for r, b, w in rows if b and not w})
        n_known = len({r for r, b, w in rows if (w or "").startswith("connu")})
        print(f"CD {cd}: {len(allitems)} éléments, périmètre {len(items)}, corrects {n_ok}, défauts connus {n_known}, à instruire {len(todo)}")
        for rel in todo:
            ws = [w for r, b, w in rows if r == rel]
            print("    ", rel, "—", ", ".join(w or "ok" for w in ws))
        for rid, w in compose.weak_exes:
            print("     exécutable faible dans une archive :", rid, "—", w)
    return 0


if __name__ == "__main__":
    sys.exit(main())

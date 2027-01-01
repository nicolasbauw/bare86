#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Base de profils de Bare86 (`data/profiles.txt`, lue par src/profiles.rs) à partir des balayages de survey.py :
pour chaque élément, le meilleur résultat (le plus de scènes) de tous les dossiers `scan*/results.jsonl` donne
l'exécutable lancé et les réglages de l'essai ; l'empreinte se calcule sur l'exécutable ré-extrait de l'archive.

  python3 -I tools/make-profiles.py --pc "CD PC Team" [--min-scenes 1] > data/profiles.txt

Réglages : ceux des balayages (`--mips 200 --gus`, règle des démos) remplacés ou complétés par les options du profil
(`profiles.json`) et par ce que survey a décidé seul (`--dpmi`, `--ems 0`, sans GUS) ; commande (`| …`) quand l'essai
n'a pas lancé l'exécutable seul (extendeur, fichier de commandes, paramètres). Touches et préparations (SETUP à passer,
fichiers à écrire) ne s'appliquent pas : elles sont signalées dans le nom.

Collection par demoparty (`<année>/<fête>/<archive>`, `scan-<année>/`) : `--collection` AJOUTE ses exécutables à une
base existante, dont les lignes sont gardées telles quelles.

  python3 -I tools/make-profiles.py --collection "Demoscene Collection" --base data/profiles.txt > nouvelle.txt
"""
import argparse
import glob
import hashlib
import json
import os
import re
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import survey  # noqa: E402

DEFAULT_MIPS = "200"  # survey.py --mips (défaut des balayages) ; la règle des démos de 1997 et avant

# Table révisée le 2026-12-17 (soir) d'après docs/ETALONNAGE-MIPS.md (références Overdoze sur Pentium 120, MMX 233, III 1000B ; Quake) :
# mesures bruitées, ordre de grandeur ; machines de 1995 au plus bas. Bridage selon l'époque de la démo (décision du 2026-12-17 ; 2000 à 2002 plafonnés plus bas le jour même : l33tro_oikea,
# 2002, était ridiculement trop rapide à 1300 ; seul 1999 est vérifié sur du vrai matériel, Viagra : ≈ 550) : 200 MIPS convenait aux démos de 1997 (Pentium 200 MMX) ;
# un PC de 1999 ou de 2002 n'est pas celui de 1997. Débit d'un PC haut de gamme de l'année de la fête, en « MIPS Bare86 » :
# prudent (un processeur récent fait plus d'une instruction par cycle). Année inconnue : 200.
ERA_MIPS = ((1995, 40), (1996, 60), (1997, 100), (1998, 170), (1999, 250), (2000, 450), (2001, 600), (2002, 800))
# Année d'un CD quand le nom de la fête n'en porte pas.
CD_YEAR = {**{n: 1997 for n in range(21, 34)}, **{n: 1998 for n in range(34, 44)}, **{n: 1999 for n in range(44, 56)},
           **{n: 2000 for n in range(56, 67)}, **{n: 2001 for n in range(67, 78)}, **{n: 2002 for n in range(78, 84)}}
SCENEORG_CD_YEAR = {51: 1999, 61: 2000, 71: 2001, 73: 2001, 76: 2001, 82: 2002}


def party_year(party, cd):
    """Année d'une démo d'après le nom de la fête (« EUS97 », « Mekka symposium 2000 », « 2k2 », « flag01 »), sinon d'après son CD."""
    for tok in re.findall(r"[A-Za-z_.]*(\d+k?\d?)(?![0-9])", party):
        if re.fullmatch(r"(19|20)\d\d", tok):
            return int(tok)
        m = re.fullmatch(r"(\d\d)", tok)
        if m:
            y = int(m.group(1))
            if 94 <= y <= 99 or y <= 4:
                return 1900 + y if y >= 90 else 2000 + y
        m = re.fullmatch(r"2k(\d?)", tok)
        if m:
            return 2000 + int(m.group(1) or 0)
    m = re.search(r"(\d+)$", cd)
    if m:
        return (SCENEORG_CD_YEAR if cd.startswith("sceneorg") else CD_YEAR).get(int(m.group(1)))
    return None


def era_mips(party, cd):
    """Bridage (chaîne) d'une démo de cette fête et de ce CD."""
    year = party_year(party, cd)
    mips = 200
    if year is not None:
        mips = ERA_MIPS[0][1]  # avant 1995 : on n'étalonne pas plus bas qu'un PC de 1995
        for y, m in ERA_MIPS:
            if year >= y:
                mips = m
    return str(mips)
EXTENDERS = ("dos4gw", "dos32a", "dos4g", "pmodew")


def best_results(pc):
    """(élément, exécutable demandé) -> (scènes, résultat), le meilleur de tous les balayages."""
    best = {}
    for f in sorted(glob.glob(os.path.join(pc, "scan*", "results.jsonl")), key=os.path.getmtime):
        for line in open(f, errors="replace"):
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if not r.get("item") or not r.get("exe"):
                continue
            if str(r.get("dossier", "")).startswith("_hors"):  # rangé hors périmètre (diaporama, magazine…)
                continue
            k = (r["item"], r.get("only"))
            kept = int(r.get("kept") or 0)
            if k not in best or kept >= best[k][0]:  # à égalité, le plus récent
                best[k] = (kept, r)
    return best


def find_ci(root, rel):
    """Chemin `rel` sous `root` sans tenir compte de la casse (unzip -LL met les noms en minuscules)."""
    cur = root
    for part in rel.split("/"):
        try:
            names = os.listdir(cur)
        except OSError:
            return None
        hit = next((n for n in names if n.lower() == part.lower()), None)
        if hit is None:
            return None
        cur = os.path.join(cur, hit)
    return cur


def is_pe(data):
    """Exécutable Windows (PE) : lancé par HX, qui a besoin de la Sound Blaster 16 (waveOut) ; pas de GUS."""
    if data[:2] != b"MZ" or len(data) < 0x40:
        return False
    off = int.from_bytes(data[0x3C:0x40], "little")
    return data[off:off + 4] == b"PE\0\0"


def options(r, profile, pe=False, mips=DEFAULT_MIPS):
    opts = list(profile.get("opts", []))
    out = []
    if "--mips" not in opts:
        out += ["--mips", mips]
    if "--no-gus" not in opts and not r.get("no_gus") and not pe:
        out.append("--gus")
    if r.get("dpmi") and "--dpmi" not in opts:
        out.append("--dpmi")
    if r.get("ems0") and "--ems" not in opts:
        out += ["--ems", "0"]
    return out + [o for o in opts if o not in ("--no-gus", "--no-retry")]


def command(r, shared_bats=()):
    """Commande de l'essai quand ce n'était pas l'exécutable seul (mots), sinon None."""
    if r.get("bat"):
        # Exécutable demandé précisément, ou .BAT commun à plusieurs démos de l'élément : il lance toute la série
        # (RUNIT.BAT d'ebobr).
        return None if r.get("only") or r["bat"] in shared_bats else [r["bat"]]
    args = r.get("args") or []
    if not args:
        return None
    # Extendeur en tête, ou commande imposée par le profil (`cmd`) qui nomme déjà le programme.
    if os.path.splitext(args[0].lower())[0] in EXTENDERS or args[0].lower() == os.path.basename(r["exe"]).lower():
        return list(args)
    return [os.path.basename(r["exe"])] + list(args)


def quote(w):
    return f'"{w}"' if any(c.isspace() for c in w) or not w else w


def name_of(item, exe, profile, label=""):
    parts = item.split("/")
    if len(parts) == 1:
        # Archive hors des CD (dossier d'un groupe, `--extra`) : le nom du dossier tient lieu de CD.
        return f"{os.path.basename(exe)} — {item} ({label or 'hors CD'})".replace("#", "")
    cd = parts[0].replace("pcteam_cd", "PC Team ")
    party = parts[1] if len(parts) > 2 else ""
    label = f"{os.path.basename(exe)} — {parts[-1]} ({party + ', ' if party else ''}{cd})"
    if profile.get("prep"):
        copies = [c.get("to", "").lower() for step in profile["prep"] for c in step.get("copy", [])]
        only_cws = copies == ["cwsdpmi.exe"] and all(set(step) == {"copy"} for step in profile["prep"])
        label += " ; tried after preparation (" + ("cwsdpmi.exe alongside" if only_cws else "SETUP, files") + ")"
    return label.replace("#", "")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pc", help="dossier « CD PC Team » (dos-demos/, scan*/, profiles.json)")
    ap.add_argument("--collection", help="dossier de la collection par demoparty (<année>/, scan-<année>/, profiles.json)")
    ap.add_argument("--base", help="avec --collection : base à compléter")
    ap.add_argument("--collection-mips", default="era", help="bridage sans --mips au profil : « era » (règle par époque) ou un nombre")
    ap.add_argument("--min-scenes", type=int, default=1, help="scènes minimales du meilleur essai (défaut 1)")
    ap.add_argument("--extra", action="append", default=[], metavar="DOSSIER[=ÉTIQUETTE]",
                    help="dossier d'archives hors de dos-demos/ (répétable) ; « Pulse » à côté de dos-demos/ est pris d'office")
    ap.add_argument("--items-out", help="fichier : un élément DOS profilé avec --gus par ligne (pour le balayage GUS seule)")
    args = ap.parse_args()
    if bool(args.pc) == bool(args.collection) or bool(args.collection) != bool(args.base):
        ap.error("--pc, ou bien --collection avec --base")
    years = {}  # élément de la collection -> année
    if args.collection:
        args.pc = args.collection
        for f in glob.glob(os.path.join(args.collection, "scan-*", "results.jsonl")):
            for line in open(f, errors="replace"):
                years[json.loads(line).get("item")] = int(os.path.basename(os.path.dirname(f))[5:])
    gus_items = set()
    src = os.path.join(args.pc, "dos-demos")
    extras = []  # (dossier, étiquette)
    for e in args.extra:
        d, _, label = e.partition("=")
        extras.append((d, label or os.path.basename(d.rstrip("/"))))
    if not extras and os.path.isdir(os.path.join(args.pc, "Pulse")):
        extras.append((os.path.join(args.pc, "Pulse"), "Pulse"))
    profiles = json.load(open(os.path.join(args.pc, "profiles.json")))
    best = best_results(args.pc)
    entries = {}  # (taille, empreinte) -> (scènes, ligne)
    tmp = tempfile.mkdtemp(prefix="make-profiles-")
    try:
        by_item = {}
        for (item, only), (kept, r) in best.items():
            if kept >= args.min_scenes:
                by_item.setdefault(item, []).append((only, kept, r))
        for n, (item, runs) in enumerate(sorted(by_item.items()), 1):
            path, label = os.path.join(args.collection, str(years[item]), item) if args.collection else os.path.join(src, item), ""
            if not os.path.exists(path):
                for d, lab in extras:
                    if os.path.exists(os.path.join(d, item)):
                        path, label = os.path.join(d, item), lab
                        break
            if os.path.isdir(path):
                root = path
            else:
                root = os.path.join(tmp, "x")
                shutil.rmtree(root, ignore_errors=True)
                if not os.path.isfile(path) or not survey.extract(path, root):
                    print(f"{item}: archive illisible", file=sys.stderr)
                    continue
            bats = [r.get("bat") for _, _, r in runs if r.get("bat")]
            shared = {b for b in bats if bats.count(b) > 1}
            for only, kept, r in runs:
                exe = find_ci(root, r["exe"])
                if not exe or not os.path.isfile(exe):
                    print(f"{item}: {r['exe']} introuvable", file=sys.stderr)
                    continue
                data = open(exe, "rb").read()
                key = (len(data), hashlib.sha256(data).hexdigest()[:16])
                profile = profiles.get(f"{item}|{only}" if only else item) or {}
                if args.collection:
                    mips = era_mips(str(years[item]), "") if args.collection_mips == "era" else args.collection_mips
                else:
                    mips = era_mips(item.split("/")[1] if item.count("/") > 1 else "", item.split("/")[0].replace("pcteam_cd", "PC Team "))
                line = f"{key[0]} {key[1]} {' '.join(quote(o) for o in options(r, profile, is_pe(data), mips))}"
                cmd = command(r, shared)
                if cmd:
                    line += " | " + " ".join(quote(w) for w in cmd)
                line += f" # {name_of(item, r['exe'], profile, label)}"
                if "--gus" in line.split(" # ")[0].split() and not only:
                    gus_items.add(item)
                if key not in entries or kept > entries[key][0]:
                    entries[key] = (kept, line)
            if n % 50 == 0:
                print(f"{n}/{len(by_item)}", file=sys.stderr)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    if args.base:
        added = len(entries)
        for line in open(args.base):
            w = line.split()
            if w and not line.startswith("#"):
                added -= (int(w[0]), w[1]) in entries
                entries[int(w[0]), w[1]] = (0, line.rstrip("\n"))
        print(added, "ajoutés", file=sys.stderr)
    print("# Profiles of programs recognised by their fingerprint (src/profiles.rs): generated by tools/make-profiles.py.")
    print("# SIZE FINGERPRINT OPTIONS... [| COMMAND] # NAME")
    for _, line in sorted(entries.values(), key=lambda e: e[1].split(" # ", 1)[1].lower()):
        print(line)
    if args.items_out:
        open(args.items_out, "w").write("\n".join(sorted(gus_items)) + "\n")
    print(len(entries), "profils", file=sys.stderr)


if __name__ == "__main__":
    main()

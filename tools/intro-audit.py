#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Audit des captures des intros (64K par défaut) dans les dossiers `scan-cdNN` composés : pour chaque élément DOS,
part des images noires et des écrans en mode texte (menus de configuration, messages), pour repérer les intros qui
ne montrent pas leurs effets alors qu'elles comptent comme « correctes ».

Usage : tools/intro-audit.py --pc "$PC" [--cds 21-83] [--scans scan-sceneorg-cd51,…] [--match REGEX] [--all-kinds] > audit.tsv
Colonnes : id, type (dos/win32/?), statut, scènes, captures, noires, texte, part utile (ni noire ni texte), élément.
Lecture seule (ImageMagick `identify` ; les exécutables des archives sont lus par `unzip -p`)."""

import argparse
import glob
import json
import os
import re
import struct
import subprocess
from concurrent.futures import ThreadPoolExecutor

DEFAULT_MATCH = r"64|intro"
EXCLUDE = r"(?<![0-9])4k|4kb|in4k|8k"


def kind_of(src, item, exe):
    """« win32 » si l'exécutable a un en-tête PE, « dos » sinon, « ? » s'il n'est pas lisible (archive imbriquée…)."""
    path = os.path.join(src, item)
    data = None
    try:
        if os.path.isdir(path):
            with open(os.path.join(path, exe), "rb") as f:
                data = f.read(4096)
        elif path.lower().endswith(".zip") and "_x/" not in exe:
            r = subprocess.run(["unzip", "-p", "-C", path, exe], capture_output=True, timeout=60)
            data = r.stdout[:4096] if r.returncode in (0, 1) and r.stdout else None
    except (OSError, subprocess.TimeoutExpired):
        data = None
    if not data or data[:2] != b"MZ" or len(data) < 0x40:
        return "?" if not data else "dos"
    lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    return "win32" if lfanew + 4 <= len(data) and data[lfanew:lfanew + 4] == b"PE\0\0" else "dos"


def shot_stats(folder):
    """(captures, noires, texte) d'un dossier de captures."""
    files = sorted(f for f in glob.glob(os.path.join(folder, "*.png")) if os.path.basename(f) != "f.png")
    if not files:
        return 0, 0, 0
    r = subprocess.run(["magick", "identify", "-format", "%w %h %[fx:mean] %k\n"] + files, capture_output=True, text=True)
    black = text = 0
    for line in r.stdout.splitlines():
        w, h, mean, colors = line.split()
        if float(mean) < 0.01 or int(colors) <= 2:
            black += 1
        elif (w, h) in (("640", "400"), ("720", "400")) and int(colors) <= 16:
            text += 1
    return len(files), black, text


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pc", required=True)
    ap.add_argument("--cds", default="21-83")
    ap.add_argument("--match", default=DEFAULT_MATCH)
    ap.add_argument("--scans", default="", help="dossiers de balayage en plus, séparés par des virgules (ex. scan-sceneorg-cd51)")
    ap.add_argument("--all-kinds", action="store_true", help="garder aussi les programmes Windows")
    a = ap.parse_args()
    lo, _, hi = a.cds.partition("-")
    rows = []
    scans = [f"scan-cd{cd}" for cd in range(int(lo), int(hi or lo) + 1)] + [x for x in a.scans.split(",") if x]
    for scan in scans:
        res = os.path.join(a.pc, scan, "results.jsonl")
        if not os.path.exists(res):
            continue
        for line in open(res):
            d = json.loads(line)
            if not re.search(a.match, d["item"], re.I) or re.search(EXCLUDE, d["item"], re.I):
                continue
            rows.append((scan, d))

    src = os.path.join(a.pc, "dos-demos")

    def one(row):
        scan, d = row
        k = kind_of(src, d["item"], d.get("exe") or "") if d.get("exe") else "?"
        if k == "win32" and not a.all_kinds:
            return None
        n, black, text = shot_stats(os.path.join(a.pc, scan, "shots", d["id"]))
        useful = (n - black - text) / n if n else 0.0
        return (d["id"], k, d.get("status", ""), d.get("kept", ""), n, black, text, f"{useful:.2f}", d["item"])

    with ThreadPoolExecutor(8) as ex:
        out = [r for r in ex.map(one, rows) if r]
    out.sort(key=lambda r: (float(r[7]), r[0]))
    print("id\ttype\tstatut\tscènes\tcaptures\tnoires\ttexte\tutile\télément")
    for r in out:
        print("\t".join(str(x) for x in r))


if __name__ == "__main__":
    main()

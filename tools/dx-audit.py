#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Pré-balayage statique : quelle API graphique (Direct3D 9, 8, 7, plus ancien, OpenGL, DirectDraw seul) les démos
Windows d'un ou plusieurs CD utilisent, sans rien lancer. Chaque élément du périmètre (`cdscan.scope`) est extrait ;
tous ses PE (exécutables et DLL) sont lus : table d'imports, chaînes (`d3d8.dll`, `Direct3DCreate8`… : chargement
dynamique) et GUID d'interfaces Direct3D 2/3/7 (obtenues par `QueryInterface` sur DirectDraw). Un PE compressé par
UPX est d'abord décompressé (`upx -d`) ; un autre compresseur (kkrunchy, crinkler…) donne « compressé ».

  python3 -I tools/dx-audit.py --pc "CD PC Team" --cds 71,73,82,83 [--prefix sceneorg] [--jobs 6] [--out f.tsv]

Sortie : une ligne par élément (classe, PE retenus, indices) puis le décompte par classe et par CD."""
import argparse
import collections
import concurrent.futures
import importlib.util
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import survey  # noqa: E402


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


cdscan = load("cdscan", "cdscan.py")
pe_imports = load("pe_imports", "pe-imports.py")


def guid(s):
    """GUID texte → 16 octets tels qu'en mémoire."""
    a, b, c, d, e = s.split("-")
    return bytes.fromhex(a)[::-1] + bytes.fromhex(b)[::-1] + bytes.fromhex(c)[::-1] + bytes.fromhex(d) + bytes.fromhex(e)


GUIDS = {
    "d3d7": guid("f5049e77-4861-11d2-a407-00a0c90629a8"),  # IID_IDirect3D7
    "d3d3": guid("bb223240-e72b-11d0-a9b4-00aa00c0993e"),  # IID_IDirect3D3 (DirectX 6)
    "d3d2": guid("6aae1ec1-662a-11d0-889d-00aa00bbb76a"),  # IID_IDirect3D2 (DirectX 5)
    "d3d1": guid("3bba0080-2421-11cf-a31a-00aa00b93356"),  # IID_IDirect3D (DirectX 2/3)
}
STRINGS = {
    "d3d9": re.compile(rb"d3d9\.dll|Direct3DCreate9", re.I),
    "d3d8": re.compile(rb"d3d8\.dll|Direct3DCreate8", re.I),
    "opengl": re.compile(rb"opengl32(\.dll)?\b", re.I),
    "ddraw": re.compile(rb"ddraw\.dll|DirectDrawCreate", re.I),
    "glide": re.compile(rb"glide[23]x\.dll", re.I),
}
# Classe d'un élément : la plus « forte » de ses PE.
ORDER = ["d3d9", "d3d8", "d3d7", "d3d3", "d3d2", "d3d1", "opengl", "glide", "ddraw", "gdi", "compressé", "dos", "aucun exécutable"]


def is_pe(path):
    try:
        with open(path, "rb") as f:
            h = f.read(0x40)
            if h[:2] != b"MZ":
                return None
            f.seek(int.from_bytes(h[0x3C:0x40], "little"))
            return f.read(4) == b"PE\0\0"
    except (OSError, ValueError):
        return None


def safe_imports(path):
    """Table d'imports ; une table illisible (compresseur maison, PE tronqué) compte comme compressée."""
    try:
        return pe_imports.imports(path) or {}
    except Exception:
        return {"?packed": []}


def examine(path, tmp):
    """Indices d'un PE : ensemble de classes, compressé ou non."""
    data = open(path, "rb").read()
    imp = safe_imports(path)
    sections = imp.get("?packed", [])
    packed = "?packed" in imp or any(s.upper().startswith("UPX") for s in sections) or b"UPX!" in data[:0x400]
    if packed or b"UPX!" in data[:0x1000]:
        cp = os.path.join(tmp, "upx-" + os.path.basename(path))
        shutil.copy(path, cp)
        if subprocess.run(["upx", "-q", "-d", cp], capture_output=True).returncode == 0:
            data = open(cp, "rb").read()
            imp = safe_imports(cp)
            packed = "?packed" in imp
    dlls = {d for d in imp if not d.startswith("?")}
    found = set()
    for k, g in GUIDS.items():
        if g in data:
            found.add(k)
    for k, rx in STRINGS.items():
        if rx.search(data):
            found.add(k)
    for d in dlls:
        if d.startswith("d3d9"):
            found.add("d3d9")
        elif d.startswith("d3d8"):
            found.add("d3d8")
        elif d == "opengl32.dll":
            found.add("opengl")
        elif d == "ddraw.dll":
            found.add("ddraw")
    # Peu d'imports et aucun indice : chargement dynamique de données compressées (kkrunchy, crinkler…).
    if not found and (packed or (len(dlls) <= 2 and sum(len(v) for v in imp.values()) <= 6)):
        found.add("compressé")
    if not found:
        found.add("gdi")
    return found


def one(item, src, workroot):
    tmp = tempfile.mkdtemp(dir=workroot)
    try:
        work = os.path.join(tmp, "w")
        os.makedirs(work)
        path = os.path.join(src, item)
        try:
            shutil.copytree(path, work, dirs_exist_ok=True) if os.path.isdir(path) else survey.extract(path, work)
        except Exception as e:  # archive illisible : classée sans exécutable
            return item, "aucun exécutable", [], f"extraction : {e}"
        pes, dos = [], False
        for root, _, files in os.walk(work):
            for f in files:
                if not f.lower().endswith((".exe", ".dll", ".scr")):
                    continue
                p = os.path.join(root, f)
                k = is_pe(p)
                if k:
                    pes.append(p)
                elif k is False and f.lower().endswith(".exe"):
                    dos = True
        if not pes:
            return item, "dos" if dos else "aucun exécutable", [], ""
        per = {os.path.relpath(p, work): examine(p, tmp) for p in pes}
        allk = set().union(*per.values())
        cls = next(c for c in ORDER if c in allk)
        # « compressé » ne l'emporte que si aucun PE n'a d'indice.
        if cls == "gdi" and "compressé" in allk:
            cls = "compressé"
        detail = "; ".join(f"{n}:{'+'.join(sorted(v))}" for n, v in sorted(per.items()))
        return item, cls, sorted(per), detail
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pc", required=True)
    ap.add_argument("--cds", required=True, help="liste ou intervalles : 71,73,82-83")
    ap.add_argument("--prefix", choices=["pcteam", "sceneorg"], help="seulement cette partie des CD")
    ap.add_argument("--jobs", type=int, default=6)
    ap.add_argument("--out", help="TSV détaillé")
    ap.add_argument("--work", default=tempfile.gettempdir())
    a = ap.parse_args()
    src = os.path.join(os.path.abspath(a.pc), "dos-demos")
    cds = []
    for part in a.cds.split(","):
        lo, _, hi = part.partition("-")
        cds += range(int(lo), int(hi or lo) + 1)
    rules = cdscan.load_scope_rules(os.path.join(HERE, "..", "docs", "scope-cd.txt"))
    jobs = []
    for cd in cds:
        items, _ = cdscan.scope(src, cd, rules)
        jobs += [(cd, i) for i in items if not a.prefix or i.startswith(a.prefix + "_")]
    rows = []
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
        futs = {ex.submit(one, i, src, a.work): cd for cd, i in jobs}
        for n, f in enumerate(concurrent.futures.as_completed(futs), 1):
            item, cls, pes, detail = f.result()
            rows.append((futs[f], item, cls, detail))
            print(f"[{n}/{len(jobs)}] {cls:16} {item}", file=sys.stderr)
    rows.sort()
    if a.out:
        with open(a.out, "w", encoding="utf-8") as f:
            f.write("cd\télément\tclasse\tdétail\n")
            for r in rows:
                f.write("\t".join(map(str, r)) + "\n")
    by = collections.defaultdict(collections.Counter)
    for cd, _, cls, _ in rows:
        by[cd][cls] += 1
        by["total"][cls] += 1
    print("classe\t" + "\t".join(str(c) for c in cds) + "\ttotal")
    for c in ORDER:
        if by["total"][c]:
            print(c + "\t" + "\t".join(str(by[cd][c]) for cd in cds) + f"\t{by['total'][c]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

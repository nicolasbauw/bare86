#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Copie de sauvegarde de tout ce que Bare86 et ses outils téléchargent, au cas où les sources disparaîtraient :
paquets d'origine (HX, fork de HX, wine9x officiel et fork, Visual C++ 6.0, DirectX 7.0a, DOS/32A, FreeDOS…),
empreintes vérifiées, et `git bundle` des dépôts de sources (forks, amonts, outils de construction).

  python3 -I tools/archive-downloads.py --dest DOSSIER [--no-git] [--no-freedos]

Adresses et empreintes : lues dans src/runtime.rs (et tools/make-freedos-img.py), donc à jour à chaque release.
Un fichier déjà présent avec la bonne empreinte n'est pas retéléchargé ; les releases précédentes restent (sous-dossier
par release). Écrit `SHA256SUMS` et `SOURCES.tsv` (fichier, adresse, licence) à la racine de DOSSIER.
"""
import argparse
import hashlib
import os
import re
import subprocess
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UA = {"User-Agent": "bare86-archive"}

# Hors de src/runtime.rs : (dossier, adresse, SHA-256 ou None, licence)
EXTRA = [
    ("wine9x-official", "https://github.com/JHRobotics/wine9x/releases/download/v1.7.55.45/wine9x-1.7.55.45-mmx.zip",
     "fd5d866affe22b911b0248d00a34f4e4b434f8759be0547d540e2ed409e1246b", "LGPL-2.1+ (Wine, JHRobotics)"),
    ("hx-dev", "https://github.com/Baron-von-Riedesel/HX/releases/download/v2.24/HXDEV224.zip",
     "40f7aebe01afd2ab252a43fb3130326b4a7be8d081873bb099be7767852678f1", "HX: freeware (Japheth)"),
]
# Dépôts de sources : (nom, adresse)
GIT = [
    ("HX-fork", "https://github.com/nicolasbauw/HX.git"),
    ("HX-upstream", "https://github.com/Baron-von-Riedesel/HX.git"),
    ("wine9x-fork", "https://github.com/nicolasbauw/wine9x.git"),
    ("wine9x-upstream", "https://github.com/JHRobotics/wine9x.git"),
    ("JWasm", "https://github.com/Baron-von-Riedesel/JWasm.git"),
    ("jwlink", "https://github.com/Baron-von-Riedesel/jwlink.git"),
]


def runtime_entries():
    """(dossier, adresse, empreinte, licence) des téléchargements de src/runtime.rs."""
    src = open(os.path.join(ROOT, "src", "runtime.rs")).read()
    const = lambda name: re.search(rf'const {name}: &str =\s*"([^"]+)"', src).group(1)
    out = []
    hx_rel = const("HX_RELEASE")
    for name, sha in re.findall(r'\("(HX\w+\.zip)",\s*"([0-9a-f]{64})"\)', src):
        out.append(("hx-" + const("HX_VERSION"), f"{hx_rel}/{name}", sha, "HX: freeware (Japheth)"))
    fork = const("HX_FORK_RELEASE")
    block = src[src.index("const HX_FORK_FILES"):]
    block = block[:block.index("];")]
    for name, sha in re.findall(r'\(\s*"([\w.]+)",\s*"([0-9a-f]{64})"', block):
        out.append(("hx-fork/" + fork.rsplit("/", 1)[1], f"{fork}/{name}", sha, "HX fork: freeware (Japheth) + changes"))
    for key, folder, lic in [("MSRT", "microsoft-vc6", "Microsoft redistributable"),
                             ("DX7", "microsoft-directx7a", "Microsoft redistributable"),
                             ("WINE9X", "wine9x-fork", "LGPL-2.1+ (Wine, JHRobotics, fork)"),
                             ("DOS32A", "dos32a", "DOS/32A licence (Narech Koumar)"),
                             ("DOS4GW", "dos4gw", "DOS/4GW, not free (Tenberry), as distributed by Open Watcom")]:
        url = const(key + "_URL")
        out.append((folder + ("/" + url.split("/download/")[1].split("/")[0] if key == "WINE9X" else ""), url, const(key + "_SHA256"), lic))
    return out


def freedos_entries():
    src = open(os.path.join(ROOT, "tools", "make-freedos-img.py")).read()
    repo = re.search(r'REPO = "([^"]+)"', src).group(1)
    return [("freedos", f"{repo}/{rel}", sha, "FreeDOS (GPL and others, see packages)")
            for rel, sha in re.findall(r'"((?:distributions|repositories)/[^"]+\.zip)",\s*"([0-9a-f]{64})"', src)]


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def fetch(dest, folder, url, sha):
    """Rend (chemin relatif, empreinte, état)."""
    name = url.rstrip("/").rsplit("/", 1)[1]
    rel = os.path.join(folder, name)
    path = os.path.join(dest, rel)
    if os.path.isfile(path) and (sha is None or sha256(path) == sha):
        return rel, sha256(path), "déjà là"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tmp = path + ".part"
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=900) as r, open(tmp, "wb") as f:
        while b := r.read(1 << 20):
            f.write(b)
    got = sha256(tmp)
    if sha and got != sha:
        os.remove(tmp)
        return rel, got, f"EMPREINTE INATTENDUE (attendu {sha})"
    os.replace(tmp, path)
    return rel, got, "téléchargé"


def bundle(dest, name, url):
    work = os.path.join(dest, "git", name + ".git")
    if os.path.isdir(work):
        subprocess.run(["git", "-C", work, "fetch", "-q", "--all", "--tags", "--prune"], check=True)
    else:
        os.makedirs(os.path.dirname(work), exist_ok=True)
        subprocess.run(["git", "clone", "-q", "--mirror", url, work], check=True)
    out = os.path.join(dest, "git", name + ".bundle")
    subprocess.run(["git", "-C", work, "bundle", "create", "-q", out, "--all"], check=True)
    return os.path.relpath(out, dest), sha256(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--dest", required=True)
    ap.add_argument("--no-git", action="store_true")
    ap.add_argument("--no-freedos", action="store_true", help="sans les images FreeDOS 1.4 (plusieurs centaines de Mo)")
    a = ap.parse_args()
    dest = os.path.abspath(a.dest)
    os.makedirs(dest, exist_ok=True)
    entries = runtime_entries() + EXTRA + ([] if a.no_freedos else freedos_entries())
    sums, sources, bad = {}, [], 0
    for folder, url, sha, lic in entries:
        try:
            rel, got, state = fetch(dest, folder, url, sha)
        except Exception as e:  # noqa: BLE001 : une source morte n'arrête pas les autres
            print(f"ÉCHEC   {url}: {e}")
            bad += 1
            continue
        print(f"{state:8} {rel}")
        if state.startswith("EMPREINTE"):
            bad += 1
            continue
        sums[rel] = got
        sources.append((rel, url, lic))
    if not a.no_git:
        for name, url in GIT:
            try:
                rel, got = bundle(dest, name, url)
                print(f"bundle   {rel}")
                sums[rel] = got
                sources.append((rel, url, "voir le dépôt"))
            except subprocess.CalledProcessError as e:
                print(f"ÉCHEC   git {url}: {e}")
                bad += 1
    # Les sommes et sources des passages précédents (anciennes releases) sont gardées.
    sumfile, srcfile = os.path.join(dest, "SHA256SUMS"), os.path.join(dest, "SOURCES.tsv")
    if os.path.isfile(sumfile):
        for line in open(sumfile):
            h, _, rel = line.rstrip("\n").partition("  ")
            if rel and rel not in sums and os.path.isfile(os.path.join(dest, rel)):
                sums[rel] = h
    if os.path.isfile(srcfile):
        known = {s[0] for s in sources}
        for line in open(srcfile):
            p = line.rstrip("\n").split("\t")
            if len(p) == 3 and p[0] not in known and os.path.isfile(os.path.join(dest, p[0])):
                sources.append(tuple(p))
    with open(sumfile, "w") as f:
        f.writelines(f"{h}  {rel}\n" for rel, h in sorted(sums.items()))
    with open(srcfile, "w") as f:
        f.writelines("\t".join(s) + "\n" for s in sorted(set(sources)))
    print(f"{len(sums)} fichiers dans {dest} ; {bad} échec(s)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

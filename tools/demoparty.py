#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Collection par demoparty : les démos PC les mieux classées de chaque party d'une année.

  python3 -I tools/demoparty.py --year 1995 --dest COLLECTION --known "CD PC Team/dos-demos" [--top 20]   (--top 0 : toutes)

Parties, compétitions, places et liens viennent du dump public de Demozoo (aucune clé d'API nécessaire) : le
classement est la place officielle en compétition ; les sorties hors compétition viennent après. Le dump est gardé
dans COLLECTION/_meta (`--refresh` pour le reprendre).

Quand une version finale d'une démo existe, elle seule est prise. Elle est reconnue parmi les liens de la
production ; les archives de scene.org qui y ressemblent sans y être liées sont seulement signalées (colonne
`final`), à vérifier à la main.

Chaque démo retenue est téléchargée depuis scene.org dans un dossier temporaire, puis copiée dans
COLLECTION/ANNÉE/Party/ seulement si elle n'est pas déjà dans `--known` (comparaison du contenu : taille et CRC
des fichiers). Résultat de chaque démo dans COLLECTION/ANNÉE/index.tsv. Les archives sont des données non fiables :
seul leur répertoire est lu, rien n'est exécuté.

Une démo dont le statut, dans index.tsv, commence par « écartée » (mis à la main) garde sa ligne et n'est plus
jamais téléchargée.
"""
import argparse
import collections
import csv
import gzip
import os
import re
import shutil
import subprocess
import tempfile
import time
import urllib.parse
import urllib.request
import zipfile
import zlib

AGENT = "bare86-collection/1.0"
MIRROR = "https://ftp.scene.org/pub"
TABLES = {"parties_party", "parties_competition", "parties_competitionplacing", "parties_party_releases",
          "productions_production", "productions_production_platforms", "productions_production_types",
          "productions_productiontype", "platforms_platform", "productions_productionlink", "sceneorg_file"}
ARCHIVES = (".zip", ".arj", ".rar", ".lzh", ".lha")
# Fichiers communs à beaucoup de démos : leur présence ne dit rien sur l'identité de la démo.
# Compétitions d'intros, de code… : hors sujet même quand Demozoo type la production « Demo ».
OTHER_COMPO = re.compile(r"intro|\b\d+ ?[kb]\b|code|wild", re.I)


def demo_compo(name):
    return "demo" in name.lower() or not OTHER_COMPO.search(name)


COMMON = re.compile(r"^(dos4gw|dos32a|cwsdpmi|pmodew|univbe|uvconfig|file_id\.diz)", re.I)


def stem(path):
    return os.path.splitext(os.path.basename(path))[0].lower()


def variants(name):
    """Noms (8.3 compris) que peut prendre la version finale de l'archive `name`."""
    out = set()
    for base in {name, name.replace("_", "")}:
        for suffix in ("f", "_f", "fi", "_fi", "fin", "_fin", "final", "_final"):
            out.add(base + suffix)
            out |= {base[:-n] + suffix for n in range(1, 6) if len(base) - n >= 3 and len(base) - n + len(suffix) == 8}
    return out - {name}


def is_final(path, others):
    """Version finale d'après le nom : « …final », « …fin », « …_f », ou variante en « f » d'un autre lien."""
    s = stem(path)
    return bool(re.search(r"(final|fin|_f)$", s)) or any(s in variants(o) for o in others)


def fetch(url, path):
    req = urllib.request.Request(url, headers={"User-Agent": AGENT})
    with urllib.request.urlopen(req, timeout=120) as r, open(path + ".part", "wb") as f:
        shutil.copyfileobj(r, f)
    os.replace(path + ".part", path)


def dump(meta, refresh):
    os.makedirs(meta, exist_ok=True)
    zoo = os.path.join(meta, "demozoo.sql.gz")
    if refresh or not os.path.exists(zoo):
        fetch("https://data.demozoo.org/demozoo-export.sql.gz", zoo)
    return zoo


def load_sql(path):
    """Tables utiles du dump PostgreSQL (blocs COPY)."""
    def value(v):
        if v == "\\N":
            return None
        return v.replace("\\t", "\t").replace("\\n", "\n").replace("\\r", "\r").replace("\\\\", "\\") if "\\" in v else v

    tables, cur, cols = {}, None, []
    with gzip.open(path, "rt", encoding="utf-8", errors="replace", newline="\n") as f:
        for line in f:
            if cur is None:
                if line.startswith("COPY public."):
                    name = line.split()[1][7:]
                    if name in TABLES:
                        cur, tables[name] = name, []
                        cols = [c.strip().strip('"') for c in line[line.index("(") + 1:line.rindex(")")].split(",")]
            elif line.startswith("\\."):
                cur = None
            else:
                tables[cur].append(dict(zip(cols, map(value, line.rstrip("\n").split("\t")))))
    return tables


def select(zoo, year, top):
    """Liste des démos retenues : au plus `top` par party, parmi les démos PC avec un fichier sur scene.org."""
    t = load_sql(zoo)
    pc = {p["id"] for p in t["platforms_platform"] if p["name"] in ("MS-Dos", "Windows")}
    demo = {p["id"] for p in t["productions_productiontype"] if p["name"] == "Demo"}
    plat, typ, links = collections.defaultdict(set), collections.defaultdict(set), collections.defaultdict(list)
    for r in t["productions_production_platforms"]:
        plat[r["production_id"]].add(r["platform_id"])
    for r in t["productions_production_types"]:
        typ[r["production_id"]].add(r["productiontype_id"])
    for r in t["productions_productionlink"]:
        links[r["production_id"]].append(r)
    size = {f["path"]: int(f["size"] or 0) for f in t["sceneorg_file"]}
    named = collections.defaultdict(list)
    for p in size:
        if p.lower().endswith(ARCHIVES) and "/music/" not in p.lower():
            named[stem(p)].append(p)
    title = {p["id"]: p["title"] for p in t["productions_production"]}
    parties = {p["id"]: p for p in t["parties_party"] if (p["start_date_date"] or "").startswith(str(year))}
    comps = {c["id"]: c for c in t["parties_competition"] if c["party_id"] in parties}

    per = collections.defaultdict(dict)  # party -> démo -> (place, compétition)
    for r in t["parties_competitionplacing"]:
        c, i = comps.get(r["competition_id"]), r["production_id"]
        if c and plat[i] & pc and typ[i] & demo and demo_compo(c["name"]):
            per[c["party_id"]][i] = (r["ranking"] or "", c["name"])
    other = {r["production_id"] for r in t["parties_competitionplacing"]
             if (c := comps.get(r["competition_id"])) and not demo_compo(c["name"])}
    for r in t["parties_party_releases"]:  # sorties à la party, hors compétition
        i = r["production_id"]
        if i not in other and r["party_id"] in parties and plat[i] & pc and typ[i] & demo:
            per[r["party_id"]].setdefault(i, ("", "hors compétition"))

    rows = []
    for party, prods in sorted(per.items(), key=lambda x: parties[x[0]]["name"].lower()):
        cand = []
        for i, (rank, compo) in prods.items():
            files = [l["parameter"] for l in links[i] if l["link_class"] == "SceneOrgFile" and l["is_download_link"] == "t"]
            # la version finale d'abord, puis celle de la party (les autres : miroirs)
            # un correctif seul (moins du quart du plus gros fichier) passe après la version complète
            full = max((size.get(p, 0) for p in files), default=0) // 4
            stems = {stem(p) for p in files}
            files.sort(key=lambda p: (0 < size.get(p, 0) < full, not is_final(p, stems), not p.startswith("/parties/"), p))
            maybe = sorted({p for s in stems for v in variants(s) - stems for p in named.get(v, [])}
                           if files and not is_final(files[0], stems) else [])
            place = int(m.group()) if (m := re.match(r"\d+", rank)) else 999
            cand.append((place, compo, title[i].lower(), {
                "party": parties[party]["name"], "title": title[i], "competition": compo, "placing": rank,
                "demozoo": f"https://demozoo.org/productions/{i}/", "files": files, "final": " ".join(maybe)}))
        cand.sort(key=lambda c: c[:3])
        kept = [c[3] for c in cand if c[3]["files"]][:top or None]
        rows += kept + [dict(c[3], status="sans fichier scene.org") for c in cand if not c[3]["files"]]
    return rows


def crc_of(path):
    crc = 0
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            crc = zlib.crc32(chunk, crc)
    return crc


def members(path):
    """(taille, CRC) des fichiers significatifs d'une archive, sans l'extraire."""
    out = set()
    try:
        if path.lower().endswith(".zip"):
            with zipfile.ZipFile(path) as z:
                entries = [(os.path.basename(i.filename), i.file_size, i.CRC) for i in z.infolist() if not i.is_dir()]
        else:
            r = subprocess.run(["7z", "l", "-slt", path], stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
            entries = []
            for block in r.stdout.decode("latin-1").split("----------", 1)[-1].split("\n\n"):
                e = dict(l.split(" = ", 1) for l in block.splitlines() if " = " in l)
                if e.get("CRC"):
                    entries.append((os.path.basename(e["Path"]), int(e["Size"]), int(e["CRC"], 16)))
        out = {(size, crc) for name, size, crc in entries if size > 1024 and not COMMON.match(name)}
    except (OSError, zipfile.BadZipFile, subprocess.TimeoutExpired, ValueError, KeyError):
        pass
    return out


def index_known(root):
    """(taille, CRC) -> premier chemin qui le contient, pour toutes les archives et tous les fichiers de `root`."""
    idx = {}
    for d, _, files in os.walk(root):
        for f in files:
            p = os.path.join(d, f)
            rel = os.path.relpath(p, root)
            try:
                if f.lower().endswith(ARCHIVES):
                    for m in members(p):
                        idx.setdefault(m, rel)
                elif 1024 < os.path.getsize(p) and not COMMON.match(f):
                    idx.setdefault((os.path.getsize(p), crc_of(p)), rel)
            except OSError:
                pass
    return idx


def known_as(path, idx):
    """Élément connu qui contient déjà au moins la moitié (en octets) de cette archive, ou None."""
    m = members(path) if path.lower().endswith(ARCHIVES) else {(os.path.getsize(path), crc_of(path))}
    found = [x for x in m if x in idx]
    if m and sum(s for s, _ in found) * 2 >= sum(s for s, _ in m):
        return idx[max(found)]
    return None


def excluded(index):
    """Lignes « écartée » d'un index existant, par lien Demozoo : elles sont reprises telles quelles."""
    try:
        with open(index, newline="", encoding="utf-8") as f:
            return {r["demozoo"]: r for r in csv.DictReader(f, delimiter="\t") if r["status"].startswith("écartée")}
    except FileNotFoundError:
        return {}


def safe(name):
    return re.sub(r'[<>:"/\\|?*\x00-\x1f]', "_", name).strip(" .")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--year", type=int, required=True)
    ap.add_argument("--dest", required=True, help="racine de la collection")
    ap.add_argument("--known", action="append", default=[], help="dossier de démos déjà traitées (répétable)")
    ap.add_argument("--top", type=int, default=20)
    ap.add_argument("--refresh", action="store_true", help="reprendre le dump")
    ap.add_argument("--dry-run", action="store_true", help="sélection seule, rien n'est téléchargé")
    a = ap.parse_args()

    rows = select(dump(os.path.join(a.dest, "_meta"), a.refresh), a.year, a.top)
    print(f"{len({r['party'] for r in rows})} parties, {sum('status' not in r for r in rows)} démos retenues", flush=True)
    for r in rows:
        if r.get("final"):
            print(f"version finale à vérifier : {r['party']} : {r['title']} : {r['final']}", flush=True)
    if a.dry_run:
        return
    idx = {}
    for k in a.known:
        for key, rel in index_known(k).items():
            idx.setdefault(key, rel)
    print(f"déjà traité : {len(idx)} fichiers indexés", flush=True)

    year = os.path.join(a.dest, str(a.year))
    os.makedirs(year, exist_ok=True)
    index = os.path.join(year, "index.tsv")
    out = excluded(index)
    rows = [out.pop(r["demozoo"], r) for r in rows] + list(out.values())
    with tempfile.TemporaryDirectory() as tmp:
        for n, r in enumerate(rows, 1):
            if "status" in r:
                continue
            name = safe(os.path.basename(r["files"][0]))
            final = os.path.join(year, safe(r["party"]), name)
            r["file"] = os.path.relpath(final, year)
            if os.path.exists(final):
                r["status"], r["url"] = "présent", MIRROR + r["files"][0]
                continue
            got = os.path.join(tmp, name)
            for src in r["files"]:
                try:
                    fetch(MIRROR + urllib.parse.quote(src, errors="surrogateescape"), got)
                    r["url"] = MIRROR + src
                    break
                except OSError as e:
                    r["status"] = f"échec : {e}"
                time.sleep(1)
            if "url" in r:
                if dup := known_as(got, idx):
                    r["status"] = "sur les CD : " + dup
                else:
                    os.makedirs(os.path.dirname(final), exist_ok=True)
                    shutil.copyfile(got, final)
                    r["status"] = "téléchargée"
                os.remove(got)
                time.sleep(1)
            print(f"{n}/{len(rows)} {r['party']} : {name} : {r['status']}", flush=True)

    cols = ["party", "competition", "placing", "title", "status", "file", "url", "demozoo", "final"]
    with open(index, "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, cols, delimiter="\t", extrasaction="ignore")
        w.writeheader()
        w.writerows(rows)
    print(collections.Counter(r["status"].split(" : ")[0] for r in rows))


if __name__ == "__main__":
    main()

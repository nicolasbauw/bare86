#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Installs the Bare86 game pack: Doom 1.9 shareware, Quake 1.06 shareware, GLQuake 0.97 and the Quake II demo,
each in its own directory with a ready-made `bare86.conf`, for `bare86 --launcher DIR`.

  python3 install-games.py [DIR] [--archives DIR] [--bare86 PATH] [--only doom,quake,glquake,quake2]
  python3 install-games.py --fetch-pack DIR   (only gathers the redistributable archives, for the release's game pack)

DIR: where to install (default: ~/bare86-games). The original archives are taken from `--archives` (default:
the `archives` directory next to this script, as in the release's game pack) when present, otherwise downloaded
from their official or archived address; their SHA-256 is always checked. Doom and Quake are installed by their
own installer (DEICE), run in Bare86; GLQuake and the Quake II demo are unpacked here. Nothing of the games is
modified; the profiles (`bare86.conf`) and Doom's `DEFAULT.CFG` are written by this script (CC0).

Needs Python 3.8+, Bare86 (found next to this script, then in the PATH) and, for GLQuake and Quake II, HX DOS
Extender, which `bare86 --install-runtime` downloads."""
import argparse
import hashlib
import io
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))

ARCHIVES = {
    "doom19s.zip": ("cacf0142b31ca1af00796b4a0339e07992ac5f21bc3f81e7532fe1b5e1b486e6",
                    ["https://www.gamers.org/pub/idgames/idstuff/doom/doom19s.zip",
                     "https://youfailit.net/pub/idgames/idstuff/doom/doom19s.zip"]),
    "quake106.zip": ("ec6c9d34b1ae0252ac0066045b6611a7919c2a0d78a3a66d9387a8f597553239",
                     ["https://www.gamers.org/pub/idgames/idstuff/quake/quake106.zip",
                      "https://youfailit.net/pub/idgames/idstuff/quake/quake106.zip"]),
    "glq1114.exe": ("a0396e30d68b0df469080466b0ec26baf8e69e4e73c0fbdcee21680f432321b8",
                    ["https://web.archive.org/web/20170610193118id_/http://www.quaketerminus.com/nqexes/glq1114.exe"]),
    "q2-314-demo-x86.exe": ("7ace5a43983f10d6bdc9d9b6e17a1032ba6223118d389bd170df89b945a04a1e",
                            ["https://deponie.yamagi.org/quake2/idstuff/q2-314-demo-x86.exe"]),
}

# Archives whose terms allow redistribution, unmodified and free of charge: shipped in the release's game pack.
# GLQuake's binary carries no such terms: always downloaded.
REDISTRIBUTABLE = ("doom19s.zip", "quake106.zip", "q2-314-demo-x86.exe")

# MD5 of the installed data files, as published for these versions.
DOOM1_WAD_MD5 = "f0cefca49926d00903cf57551d901abe"
QUAKE_PAK0_MD5 = "5906e5998fc3d896ddaf5e6a62e03abb"

PROFILES = {
    "doom": """# Doom 1.9 shareware (id Software, 1995), installed by its own DEICE.
# Sound Blaster Pro 2 for the effects and OPL3 music, as set in DEFAULT.CFG.
program = c/DOOMS/DOOM.EXE
sb = pro2
midi = off
""",
    "quake": """# Quake 1.06 shareware (id Software, 1996), installed by its own DEICE.
# DJGPP program with its CWSDPMI.EXE; software rendering, VESA modes from the video menu.
program = c/QUAKE_SW/QUAKE.EXE
args = -nocdaudio
""",
    "glquake": """# GLQuake 0.97 (id Software, 1997) with 3dfx's MiniGL (opengl32.dll), drawn by Bare86's glide2x.dll
# on the host's graphics card; Win32 program, run by HX DOS Extender. Data: Quake 1.06 shareware's pak0.pak.
mount = c
program = c/GLQUAKE/glquake.exe
mem = 64
""",
    "quake2": """# Quake II demo 3.14 (id Software, 1997), Win32 program run by HX DOS Extender,
# OpenGL through Bare86's opengl32.dll (the host's graphics card).
# s_primary 1: sound written to the DMA buffer (through HX's waveOut it goes silent after a vid_restart).
mount = c
program = c/QUAKE2/quake2.exe
args = +set vid_ref gl +set gl_driver opengl32 +set vid_fullscreen 1 +set gl_mode 3 +set s_primary 1
mem = 64
""",
}

DOOM_DEFAULT_CFG = """mouse_sensitivity\t\t5
sfx_volume\t\t8
music_volume\t\t8
show_messages\t\t1
key_right\t\t77
key_left\t\t75
key_up\t\t72
key_down\t\t80
key_strafeleft\t\t51
key_straferight\t\t52
key_fire\t\t29
key_use\t\t57
key_strafe\t\t56
key_speed\t\t54
use_mouse\t\t1
mouseb_fire\t\t0
mouseb_strafe\t\t1
mouseb_forward\t\t2
use_joystick\t\t0
joyb_fire\t\t0
joyb_strafe\t\t1
joyb_use\t\t3
joyb_speed\t\t2
screenblocks\t\t10
detaillevel\t\t0
snd_channels\t\t3
snd_musicdevice\t\t3
snd_sfxdevice\t\t3
snd_sbport\t\t544
snd_sbirq\t\t5
snd_sbdma\t\t1
snd_mport\t\t816
usegamma\t\t0
"""

NOTICES = {
    "doom": """Doom 1.9 shareware, (C) 1993-1995 id Software.
Original archive: doom19s.zip (idgames, idstuff/doom), SHA-256 cacf0142...86e6, installed unmodified by its DEICE.EXE.
The shareware episode may be copied and distributed freely, unmodified ("PLEASE DISTRIBUTE!!!", README.TXT).
""",
    "quake": """Quake 1.06 shareware, (C) 1996 id Software.
Original archive: quake106.zip (idgames, idstuff/quake), SHA-256 ec6c9d34...3239, installed unmodified by its DEICE.EXE.
Distribution terms: SLICNSE.TXT and LICINFO.TXT in QUAKE_SW (section 6, Permitted Distribution).
""",
    "glquake": """GLQuake 0.97 (glq1114.exe, 14 November 1997), (C) 1997 id Software; opengl32.dll is 3dfx's MiniGL.
Downloaded from the Wayback Machine's copy of quaketerminus.com (SHA-256 a0396e30...21b8) and unpacked unmodified.
Data: pak0.pak of Quake 1.06 shareware. WSOCK32.DLL: HX DOS Extender's stub (no network).
GLQuake is not redistributed by Bare86: this script downloads it.
""",
    "quake2": """Quake II demo 3.14, (C) 1997 id Software. Original archive: q2-314-demo-x86.exe (SHA-256 7ace5a43...1a1e),
unpacked unmodified. Its license (LICENSE.TXT) allows free electronic distribution. WSOCK32.DLL: HX DOS Extender's stub.
""",
}


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def md5(path):
    return hashlib.md5(open(path, "rb").read()).hexdigest()


def fetch(name, archives, cache):
    """Path of the original archive `name`, SHA-256 checked: from `archives`, else downloaded into `cache`."""
    want, urls = ARCHIVES[name]
    for d in (archives, cache):
        p = os.path.join(d, name) if d else None
        if p and os.path.exists(p):
            if sha256(p) == want:
                return p
            print(f"  {p}: wrong SHA-256, ignored")
    os.makedirs(cache, exist_ok=True)
    p = os.path.join(cache, name)
    for url in urls:
        print(f"  downloading {url}")
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "bare86-games-installer"})
            with urllib.request.urlopen(req, timeout=120) as r, open(p + ".part", "wb") as f:
                shutil.copyfileobj(r, f)
        except OSError as e:
            print(f"  failed: {e}")
            continue
        if sha256(p + ".part") == want:
            os.replace(p + ".part", p)
            return p
        print("  wrong SHA-256, trying the next address")
    raise SystemExit(f"{name}: no copy with the expected SHA-256 ({want})")


def run_bare86(bare86, cwd, keys, program, limit=300):
    """Runs a DOS program in Bare86's built-in DOS (no window), `cwd` as drive C:."""
    cmd = [bare86, "--no-realtime", "--limit", str(limit), "--mount", cwd, "--keys", keys, program]
    return subprocess.run(cmd, cwd=cwd, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")


def deice(bare86, zip_path, root, keys):
    """Unpacks an id Software shareware zip in `root` and runs its INSTALL.BAT (DEICE) with `keys`."""
    with zipfile.ZipFile(zip_path) as z:
        z.extractall(root)
    bat = next(f for f in os.listdir(root) if f.lower() == "install.bat")
    run_bare86(bare86, root, keys, bat)
    for f in os.listdir(root):
        p = os.path.join(root, f)
        if os.path.isfile(p):
            os.remove(p)  # installer files: the game is in its own directory


def find(root, *parts):
    """Path below `root`, whatever the case of each part."""
    p = root
    for part in parts:
        p = os.path.join(p, next((n for n in os.listdir(p) if n.lower() == part.lower()), part))
    return p


def pe_resources(data):
    """{(type, name): bytes} of a PE file's resources (types and names as ids or strings)."""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec, osz = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    opt = pe + 24
    rsrc = struct.unpack_from("<I", data, opt + 96 + 2 * 8)[0]
    secs = [struct.unpack_from("<IIII", data, opt + osz + 40 * i + 8) for i in range(nsec)]

    def off(rva):
        for vs, va, rs, ro in secs:
            if va <= rva < va + max(vs, rs):
                return rva - va + ro
        raise ValueError(f"RVA {rva:#x} outside the sections")
    base, out = off(rsrc), {}

    def key(v):
        if v & 0x80000000:
            o = base + (v & 0x7FFFFFFF)
            n = struct.unpack_from("<H", data, o)[0]
            return data[o + 2:o + 2 + 2 * n].decode("utf-16-le")
        return v

    def walk(o, path):
        nn, ni = struct.unpack_from("<HH", data, base + o + 12)
        for k in range(nn + ni):
            v, ptr = struct.unpack_from("<II", data, base + o + 16 + 8 * k)
            if ptr & 0x80000000:
                walk(ptr & 0x7FFFFFFF, path + [key(v)])
            else:
                rva, size = struct.unpack_from("<II", data, base + ptr)
                out[tuple(path[:2])] = data[off(rva):off(rva) + size]
    walk(0, [])
    return out


def szdd(data):
    """Expands a file compressed by Microsoft's COMPRESS.EXE (SZDD: LZSS, 4 KB window)."""
    if data[:8] != b"SZDD\x88\xf0\x27\x33":
        raise ValueError("not an SZDD file")
    size = struct.unpack_from("<I", data, 10)[0]
    win, pos, out, i = bytearray(b" " * 4096), 4096 - 16, bytearray(), 14
    while i < len(data) and len(out) < size:
        flags = data[i]
        i += 1
        for bit in range(8):
            if i >= len(data) or len(out) >= size:
                break
            if flags >> bit & 1:
                b = data[i]
                i += 1
                out.append(b)
                win[pos] = b
                pos = (pos + 1) & 0xFFF
            else:
                lo, hi = data[i], data[i + 1]
                i += 2
                src, n = lo | (hi & 0xF0) << 4, (hi & 0x0F) + 3
                for k in range(n):
                    b = win[(src + k) & 0xFFF]
                    out.append(b)
                    win[pos] = b
                    pos = (pos + 1) & 0xFFF
    return bytes(out[:size])


def hx_stub_wsock(bare86):
    """HX's stub WSOCK32.DLL (UNSUPP): the real one needs a packet driver. HX downloaded by Bare86 if missing."""
    env = dict(os.environ, BARE86_NO_DOS4GW="1")  # HX only: DOS/4GW is downloaded on the user's request
    r = subprocess.run([bare86, "--install-runtime"], capture_output=True, text=True, env=env)
    if r.returncode != 0:
        raise SystemExit(f"bare86 --install-runtime failed: {r.stderr.strip()}")
    return find(r.stdout.strip(), "UNSUPP", "WSOCK32.DLL")


def install_doom(dest, bare86, src):
    c = os.path.join(dest, "c")
    os.makedirs(c)
    deice(bare86, src("doom19s.zip"), c, "{until:Which drive}C{until:directory name}{enter}{until:to create}Y{until:ENTER=Accept}")
    game = find(c, "DOOMS")
    if md5(find(game, "DOOM1.WAD")) != DOOM1_WAD_MD5:
        raise SystemExit("Doom: DOOM1.WAD not installed as expected")
    open(os.path.join(game, "DEFAULT.CFG"), "w", newline="\r\n").write(DOOM_DEFAULT_CFG)


def install_quake(dest, bare86, src):
    c = os.path.join(dest, "c")
    os.makedirs(c)
    deice(bare86, src("quake106.zip"), c, "{until:Which drive}C{until:irectory}{enter}{wait:3000}Y{until:Prepare to enter}")
    if md5(find(c, "QUAKE_SW", "ID1", "PAK0.PAK")) != QUAKE_PAK0_MD5:
        raise SystemExit("Quake: PAK0.PAK not installed as expected")


def install_glquake(dest, bare86, src, quake_pak):
    game = os.path.join(dest, "c", "GLQUAKE")
    os.makedirs(os.path.join(game, "id1"))
    res = pe_resources(open(src("glq1114.exe"), "rb").read())
    for (typ, name), data in res.items():
        if typ == "DLL":
            open(os.path.join(game, name.lower()), "wb").write(szdd(data))
    if not os.path.exists(os.path.join(game, "glquake.exe")):
        raise SystemExit("GLQuake: glquake.exe not found in glq1114.exe")
    shutil.copy(quake_pak, os.path.join(game, "id1", "pak0.pak"))
    shutil.copy(hx_stub_wsock(bare86), os.path.join(game, "WSOCK32.DLL"))


def install_quake2(dest, bare86, src):
    game = os.path.join(dest, "c", "QUAKE2")
    os.makedirs(game)
    with zipfile.ZipFile(src("q2-314-demo-x86.exe")) as z:
        for n in z.namelist():
            if n.startswith("Install/Data/") and not n.endswith("/"):
                t = os.path.join(game, *n[len("Install/Data/"):].split("/"))
                os.makedirs(os.path.dirname(t), exist_ok=True)
                with z.open(n) as f, open(t, "wb") as g:
                    shutil.copyfileobj(f, g)
            elif n.lower() == "license.txt":
                with z.open(n) as f, open(os.path.join(game, "LICENSE.TXT"), "wb") as g:
                    shutil.copyfileobj(f, g)
    if not os.path.exists(os.path.join(game, "quake2.exe")):
        raise SystemExit("Quake II: quake2.exe not found in the archive")
    shutil.copy(hx_stub_wsock(bare86), os.path.join(game, "WSOCK32.DLL"))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dir", nargs="?", default=os.path.expanduser("~/bare86-games"))
    ap.add_argument("--archives", default=os.path.join(HERE, "archives"))
    ap.add_argument("--bare86")
    ap.add_argument("--only", default="doom,quake,glquake,quake2")
    ap.add_argument("--fetch-pack", metavar="DIR", help=argparse.SUPPRESS)
    a = ap.parse_args()
    if a.fetch_pack:
        for name in REDISTRIBUTABLE:
            fetch(name, None, a.fetch_pack)
        return 0
    bare86 = a.bare86 or next((p for p in (os.path.join(HERE, "bare86"), shutil.which("bare86")) if p and os.path.exists(p)), None)
    if not bare86:
        raise SystemExit("bare86 not found: put it next to this script, in the PATH, or give --bare86")
    bare86 = os.path.abspath(bare86)
    games = [g.strip() for g in a.only.split(",") if g.strip()]
    for g in games:
        if g not in PROFILES:
            raise SystemExit(f"unknown game: {g} (doom, quake, glquake, quake2)")
    root = os.path.abspath(a.dir)
    cache = os.path.join(root, ".archives")
    archives = a.archives if os.path.isdir(a.archives) else None
    src = lambda name: fetch(name, archives, cache)  # noqa: E731
    os.makedirs(root, exist_ok=True)
    quake_pak = None
    for g in games:
        dest = os.path.join(root, g)
        if os.path.exists(dest):
            print(f"{g}: {dest} already exists, skipped (remove it to reinstall)")
            continue
        print(f"{g}: installing into {dest}")
        tmp = tempfile.mkdtemp(prefix=f".{g}-", dir=root)
        try:
            if g == "doom":
                install_doom(tmp, bare86, src)
            elif g == "quake":
                install_quake(tmp, bare86, src)
            elif g == "glquake":
                if quake_pak is None:
                    # pak0.pak of the shareware: from the Quake just installed, else installed aside
                    qp = os.path.join(root, "quake", "c", "QUAKE_SW")
                    if not os.path.isdir(qp):
                        qtmp = tempfile.mkdtemp(prefix=".quake-pak-", dir=root)
                        install_quake(qtmp, bare86, src)
                        qp = find(qtmp, "c", "QUAKE_SW")
                    quake_pak = find(qp, "ID1", "PAK0.PAK")
                install_glquake(tmp, bare86, src, quake_pak)
            elif g == "quake2":
                install_quake2(tmp, bare86, src)
            open(os.path.join(tmp, "bare86.conf"), "w").write(PROFILES[g])
            open(os.path.join(tmp, "NOTICE.txt"), "w").write(NOTICES[g])
            os.replace(tmp, dest)
        except BaseException:
            shutil.rmtree(tmp, ignore_errors=True)
            raise
        print(f"{g}: done")
    for d in os.listdir(root):
        if d.startswith(".quake-pak-"):
            shutil.rmtree(os.path.join(root, d), ignore_errors=True)
    print(f"\nRun them with: bare86 --launcher {root}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

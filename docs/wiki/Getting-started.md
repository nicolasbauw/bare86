# Getting started with the Bare86 release

A release of Bare86 on GitHub holds:

| File | What it is |
|---|---|
| `bare86-VERSION-linux-x86_64.tar.gz` | The program (Linux x86-64), with README, LICENSE and the third-party notices |
| `bare86-games-VERSION.tar.gz` | The game pack: an installer for Doom, Quake, GLQuake and the Quake II demo, with the original archives that may be redistributed |
| `fd14-bare86.img.xz` | A ready-to-boot FreeDOS 1.4 hard disk image, with Open Watcom C/C++ and NASM |
| `fd14-bare86-NOTICE.txt` | What the image holds: FreeDOS packages, versions, licenses |
| `freedos-1.4-sources.tar` | Source packages of everything in the image (GPL) |
| `*.sha256` | Checksums |

## 1. Install Bare86

```sh
sha256sum -c bare86-VERSION-linux-x86_64.tar.gz.sha256
tar xzf bare86-VERSION-linux-x86_64.tar.gz
cd bare86-VERSION-linux-x86_64
./bare86 --help
```

Copy `bare86` somewhere in your `PATH` (for example `~/.local/bin`) to call it
from anywhere. Bare86 needs:

- an x86-64 processor with hardware virtualization (Intel VT-x or AMD-V) and
  access to `/dev/kvm`: on most distributions, being in the `kvm` group
  (`sudo usermod -aG kvm $USER`, then log in again);
- libslirp (package `libslirp0` or `libslirp`) and glibc 2.35 or later;
- for speed limits (`--mips`), which many demos need:
  `sudo sysctl kernel.perf_event_paranoid=1` (see README, Requirements).

A first try, the built-in DOS in a window:

```sh
bare86 --window
```

Type `DIR`, `VER`, `EXIT`. Any DOS program runs the same way:
`bare86 GAME.EXE` (its directory becomes drive C:).

## 2. The game pack

```sh
tar xzf bare86-games-VERSION.tar.gz
cd bare86-games-VERSION
python3 install-games.py            # installs into ~/bare86-games
bare86 --launcher ~/bare86-games
```

The installer needs Python 3.8 or later, and finds `bare86` next to it or in
the `PATH` (`--bare86 PATH` otherwise). It checks the SHA-256 of every
original archive and installs each game in its own directory with a ready
`bare86.conf`:

| Game | Directory | How |
|---|---|---|
| Doom 1.9 shareware | `doom` | its own installer (DEICE), run in Bare86 |
| Quake 1.06 shareware | `quake` | its own installer (DEICE), run in Bare86 |
| GLQuake 0.97 | `glquake` | downloaded (Wayback Machine copy of quaketerminus.com), unpacked; uses Quake's shareware data |
| Quake II demo 3.14 | `quake2` | unpacked from id Software's archive |

GLQuake and Quake II are Windows programs: Bare86 runs them with HX DOS
Extender, which the installer downloads once through `bare86
--install-runtime`. They draw through the host's graphics card (Glide and
OpenGL).

In the launcher, Enter starts a game in a window; when it ends, the list
comes back. `--only doom,quake` installs a few of them; a directory already
there is left alone (remove it to reinstall). Each game directory holds a
`NOTICE.txt` with the origin and terms of its files.

Keys while playing: Ctrl+Alt+M opens Bare86's menu, Alt+Enter toggles full
screen, Ctrl+Alt+S takes a screenshot, Ctrl+Alt+G releases the mouse; closing
the window ends the game (README, Window, keys and menu).

## 3. The FreeDOS image

Bare86 has its own DOS, but it can also boot a real one. The image is
FreeDOS 1.4 on a 512 MB FAT16 partition, installed by FreeDOS's own
installer, with the Open Watcom C/C++ compiler and NASM.

```sh
sha256sum -c fd14-bare86.img.xz.sha256
xz -d fd14-bare86.img.xz
cp fd14-bare86.img my-dos.img                # Bare86 writes to the image: keep the original
bare86 --window --hda my-dos.img --boot
```

FreeDOS starts with JEMMEX (XMS and EMS), its mouse and CD drivers, and Open
Watcom's environment. To try the compilers:

```bat
CD \EXAMPLES
WCL -bt=dos HELLO.C
HELLO
NASM -f bin HELLO.ASM -o HELLO.COM
HELLO.COM
```

To add it to the launcher, make a directory for it in the games directory:

```sh
mkdir ~/bare86-games/freedos
mv my-dos.img ~/bare86-games/freedos/
printf 'boot = true\nhda = my-dos.img\n' > ~/bare86-games/freedos/bare86.conf
```

### Moving files in and out

Under a real DOS, a host directory is not a drive: files travel through the
image, a CD image or a floppy image.

- **mtools**, Bare86 stopped (the partition starts at byte 32256):

  ```sh
  mdir  -i my-dos.img@@32256 ::/
  mcopy -i my-dos.img@@32256 -s ~/dos/MYGAME ::/MYGAME     # host to image
  mcopy -i my-dos.img@@32256 ::/EXAMPLES/HELLO.EXE .       # image to host
  ```

- **A CD image**, read-only, while FreeDOS runs: build it with
  `xorriso -as mkisofs -o files.iso ~/dos/MYGAME`, then
  `bare86 --hda my-dos.img --boot --cdrom files.iso`; it is drive D:. The
  menu (Ctrl+Alt+M) changes the CD without restarting.

- **The network**: `--net` adds an NE2000 card (see README, Network).

## 4. Where to go next

- `README.md`: every option, profiles, the launcher, the built-in DOS, CD-ROM,
  network, scripted sessions, writing DOS programs.
- `bare86 --binfmt`: run DOS and Windows programs directly (`./GAME.EXE`).
- Demos: Bare86 knows the settings of about 1,600 demos and intros of the
  1990s and early 2000s (built-in profiles); `--mips 200` is a good start
  for the others.

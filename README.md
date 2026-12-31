# Bare86

Bare86 runs DOS programs on Linux at native speed. It does not emulate the x86
processor: the DOS code runs directly on the host CPU, inside a minimal
virtual machine set up with KVM hardware virtualization. Only the BIOS, DOS and
the PC hardware (VGA, Sound Blaster, keyboard, mouse, disks, CD-ROM, network
card) are provided in software, by Bare86 itself, written in Rust.

The spirit is to run DOS programs transparently on Linux: type the name of a
program and it runs.

## Highlights

- **Native speed.** Doom 1.9's `timedemo demo1` runs at about 1,000 frames per
  second (900 to 1,150 from one run to the next; about 105 without the dynamic
  translator), Quake 1.06 at about 940 in 320×200 VGA, on a Ryzen AI 9 HX 370.
  A dynamic translator takes over for games that draw in planar VGA.
- **Speed throttling** (`--mips`), for programs that need a slower machine.
- **A built-in DOS, nothing to install**, or a real one (FreeDOS) booted from a
  disk image. DOS extenders (DOS/32A, HDPMI) included.
- **Some Windows programs**, through the HX DOS Extender; 3dfx Glide and OpenGL
  1.1 drawn by the host's graphics card.
- **Sound Blaster 16 and Gravis UltraSound**, FM music (OPL2/OPL3) and General
  MIDI, SB16 and ESS cards, PC speaker.
- **CD-ROM images** (`.iso`, `.cue` with audio tracks), floppy and hard disk
  images, a NE2000 network card with NAT.
- **A keyboard-driven window interface**: tabs for media, machine, sound, video…,
  restart with new settings, save them, and a Launch tab for your games and
  zipped demos.
- **Program profiles**: a known program starts with the settings found to work
  for it.

The whole list is on the [wiki](https://github.com/nicolasbauw/bare86/wiki/Features).

## Requirements

Linux on x86-64 with KVM: the processor's virtualization (Intel VT-x or AMD-V)
enabled in the firmware, and `/dev/kvm` accessible to your user (usually the
`kvm` group). To build: a recent stable Rust toolchain, a C compiler, GNU
binutils, `pkg-config`, SDL3 and libslirp (on Arch Linux:
`sudo pacman -S rust base-devel sdl3 libslirp`). Details, and two optional system
settings (speed limits, timing precision):
[Requirements](https://github.com/nicolasbauw/bare86/wiki/Requirements).

## Installing

A release on GitHub holds the program (Linux x86-64), a game pack (Doom, Quake,
GLQuake, the Quake II demo) and a FreeDOS image; see
[Getting started](https://github.com/nicolasbauw/bare86/wiki/Getting-started).
From source:

```sh
cargo build --release     # target/release/bare86
cargo test --release      # needs /dev/kvm
```

## First launch

```sh
bare86                                    # built-in DOS shell, current directory as C:
bare86 --window ~/games/doom/DOOM.EXE     # run a game in a window
bare86 --window --cdrom game.cue GAME.EXE # with its CD in D:
bare86 --window --hda freedos.img --boot  # boot a real DOS
bare86 --launcher ~/demos                 # list the games and zipped demos of a folder
```

Options go before the program name: everything after it is passed to the
program. Without `--window`, Bare86 runs in the terminal; graphics and sound need
the window (or `--shot` and `--wav`). `bare86 --help` lists the options.

In the window, **Ctrl+Alt+M** opens the interface: the Launch tab lists a folder
of games, game profiles and zipped demos and runs the one you choose; the other
tabs change the floppy and CD, the speed and the full screen at once, and every
other setting at the next start (**A** restarts with them, **S** saves them to
`bare86.conf`). **Esc** closes it, **Alt+Enter** toggles full screen,
**Ctrl+Alt+G** releases the mouse.

## Documentation

The [wiki](https://github.com/nicolasbauw/bare86/wiki) has the details:

- [The window interface](https://github.com/nicolasbauw/bare86/wiki/The-window-interface) and
  [the Launch tab](https://github.com/nicolasbauw/bare86/wiki/Launch-tab)
- [Options by tab](https://github.com/nicolasbauw/bare86/wiki/Options-by-tab) and
  [command-line options](https://github.com/nicolasbauw/bare86/wiki/Command-line-options)
- [Configuration file and program profiles](https://github.com/nicolasbauw/bare86/wiki/Configuration-and-profiles)
- [Troubleshooting](https://github.com/nicolasbauw/bare86/wiki/Troubleshooting)
- [Status and limits](https://github.com/nicolasbauw/bare86/wiki/Status-and-limits)
- [Developer corner](https://github.com/nicolasbauw/bare86/wiki/Developer-corner): writing DOS programs for Bare86

The wiki pages are kept in [docs/wiki](docs/wiki) and published from there; the
design journal (in French) is in [docs/JOURNAL.md](docs/JOURNAL.md), the
performance measurements in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

Bare86 is young and under active development: Linux x86-64 hosts only, a
Pentium MMX is reported as the processor, no IPX network yet; see
[Status and limits](https://github.com/nicolasbauw/bare86/wiki/Status-and-limits).

## License

Bare86 is free software, under the GNU General Public License version 3 or
later, see `LICENSE`. It includes in `third_party/` Nuked-OPL3 (LGPL 2.1 or
later) and a subset of libADLMIDI (LGPL 2.1 or later, GPL 3, MIT: see its
license files; its embedded FM banks carry their own terms), and the Terminus
font (SIL Open Font License 1.1) and unscii-8 (public domain) in `fonts/`.

When needed, Bare86 downloads third-party software that it does not include:
HX DOS Extender (freeware, with a fork of some of its files and a few DLLs it lacks), wine9x
(LGPL 2.1 or later, the Wine project's authors and JHRobotics; its licence is copied next to it as `WINE9X.TXT`) and
DOS/32A. This product uses DOS/32 Advanced DOS
Extender technology. DOS/4GW (Tenberry Software) is not free software and is not
part of Bare86: `--install-runtime` downloads it, on request, from Open Watcom.

Bare86 is by Nicolas BAUW, developed with [Claude Code](https://claude.com/claude-code).

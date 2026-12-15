**This is a beta.** Bare86 is feature-complete for 1.0 and has been run against thousands of demos, intros and games, but
it has been tried on a single machine (an AMD Ryzen AI 9 HX 370). Reports from other hardware are what this release is for:
please open an issue.

Bare86 runs DOS programs on Linux at native speed: the guest code runs on the host processor through KVM, while the BIOS,
DOS and PC hardware are provided in software.

**Getting started:** [docs/GETTING-STARTED.md](https://github.com/nicolasbauw/bare86/blob/v0.9.0-beta.1/docs/GETTING-STARTED.md):
installing the program, the game pack (Doom, Quake, GLQuake, Quake II demo) and the FreeDOS image. More in the
[wiki](https://github.com/nicolasbauw/bare86/wiki), including [why VM exits are needed](https://github.com/nicolasbauw/bare86/wiki/Why-VM-exits)
and [what the dynamic translator is](https://github.com/nicolasbauw/bare86/wiki/Dynamic-translator).

## Highlights

- **Native speed, without x86 emulation.** A small interpreter only serves what no hardware mapping can (planar VGA, dense
  port I/O), and a dynamic translator takes over the 32-bit code of games that draw in planar VGA: Doom's `timedemo demo1`
  runs at about 1,000 frames per second. Busy-waiting games and demos are put to sleep instead of holding a core.
- **A built-in DOS, nothing to install.** MS-DOS 5/6-compatible, with XMS, EMS, long file names, a shell, MSCDEX, and
  DPMI hosts and extenders handled automatically (DOS/4GW, DOS/32A, PMODE/W, CWSDPMI and HDPMI for DJGPP). Or boot a real
  DOS from a disk image (FreeDOS with JEMMEX, MS-DOS).
- **Video.** VGA (text, mode 13h, mode X, planar), SVGA through VESA VBE 2.0 with a linear framebuffer (VBE 1.2 and,
  partly, 3.0 as options), up to 1024×768 in 32 bits.
- **Sound.** Sound Blaster 16, Pro 1/2 and ESS AudioDrive; OPL2, OPL3, CQM and ESFM FM chips; Gravis UltraSound; MPU-401
  General MIDI played on FM banks (libADLMIDI); PC speaker.
- **3D on the host's graphics card.** 3dfx Glide 2 and OpenGL 1.1 with extensions up to shaders, drawn by the host GPU.
- **Windows programs** through HX DOS Extender (downloaded on first use), with Direct3D through wine9x and DirectDraw,
  DirectSound and DirectInput: Quake II, GLQuake, Kingpin, and many Windows demos of 1999–2002 run.
- **Hardware around it.** CD-ROM (ISO, CUE/BIN with audio tracks), floppy and hard disk images, NE2000 network with
  user-mode NAT, mouse, joystick, real-time clock.
- **Made for the demoscene.** About 1,600 built-in profiles set the right sound card, speed, memory and extender for demos
  and intros of the 1990s and early 2000s; `--mips` throttles to a period speed.
- **Built-in shell.** A welcome banner, `MEM`, `VER`, `DIR` and the usual commands; `bare86 --version`.
- **Comfort.** SDL3 window with sharp 4:3 scaling, full screen, in-window menu with tabs and a profile editor, running
  DOS and Windows programs directly from Linux (`binfmt_misc`), scripted windowless sessions, screenshots and video.

## Downloads

| File | |
|---|---|
| `bare86-v0.9.0-beta.1-linux-x86_64.tar.gz` | The program for Linux x86-64 (needs KVM, glibc 2.35+, libslirp) |
| `bare86-games-v0.9.0-beta.1.tar.gz` | Game pack: installer for Doom 1.9 shareware, Quake 1.06 shareware, GLQuake 0.97 and the Quake II demo |

The FreeDOS hard disk image (`fd14-bare86.img.xz`, with Open Watcom C/C++ and NASM) and its notice and sources are attached
separately when available.

## Known limits of this beta

- **Tested on one machine.** Intel hosts in particular have not been tried: the speed limit (`--mips`) and the dynamic
  translator rely on the host's performance counters.
- Some demos animate by frame rather than by time and run too fast on a fast machine, as in other emulators; their
  profiles set a low `--mips` as a workaround (COREDUMP, MINDSIEGE). Some demos crash intermittently (a few by Pulse).
- Linux x86-64 hosts only; the processor is reported as a Pentium MMX; no IPX network yet; Windows programs are less
  tested than DOS ones. Full list: wiki, *Status and limits*.

Not published on crates.io until 1.0.

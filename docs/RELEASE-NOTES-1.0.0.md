Bare86 runs DOS programs on Linux at native speed: the guest code runs on the host processor through KVM, while the BIOS,
DOS and PC hardware are provided in software. This first stable release is the result of running it against thousands of
demos, intros and games of the 1990s and early 2000s.

**Getting started:** [docs/GETTING-STARTED.md](https://github.com/nicolasbauw/bare86/blob/v1.0.0/docs/GETTING-STARTED.md):
installing the program, the game pack (Doom, Quake, GLQuake, Quake II demo) and the FreeDOS image.

## Highlights

- **Native speed, without x86 emulation.** A small interpreter only serves what no hardware mapping can (planar VGA, dense
  port I/O), and a dynamic translator takes over the 32-bit code of games that draw in planar VGA: Doom's `timedemo demo1`
  runs at about 1,150 frames per second. Busy-waiting games and demos are put to sleep instead of holding a core.
- **A built-in DOS, nothing to install.** MS-DOS 5/6-compatible, with XMS, EMS, long file names, a shell, MSCDEX, and
  DPMI hosts and extenders handled automatically (DOS/4GW, DOS/32A, PMODE/W, CWSDPMI and HDPMI for DJGPP). Or boot a real
  DOS from a disk image (FreeDOS with JEMMEX, MS-DOS).
- **Video.** VGA (text, mode 13h, mode X, planar), SVGA through VESA VBE 2.0 with a linear framebuffer (VBE 1.2 and,
  partly, 3.0 as options), up to 1024×768 in 32 bits.
- **Sound.** Sound Blaster 16, Pro 1/2 and ESS AudioDrive; OPL2, OPL3, CQM and ESFM FM chips (Nuked-OPL3, ESFMu); Gravis
  UltraSound; MPU-401 General MIDI played on FM banks (libADLMIDI); PC speaker.
- **3D on the host's graphics card.** 3dfx Glide 2 (Windows and DOS games) and OpenGL 1.1 with extensions up to shaders,
  drawn by the host GPU.
- **Windows programs** through HX DOS Extender (downloaded on first use), with Direct3D through wine9x and DirectDraw,
  DirectSound and DirectInput: Quake II, GLQuake, Kingpin, and many Windows demos of 1999–2002 run.
- **Hardware around it.** CD-ROM (ISO, CUE/BIN with audio tracks), floppy and hard disk images, NE2000 network with
  user-mode NAT, mouse (INT 33h and PS/2), joystick, real-time clock.
- **Made for the demoscene.** About 1,600 built-in profiles set the right sound card, speed, memory and extender for demos
  and intros of the 1990s and early 2000s; `--mips` throttles to a period speed.
- **Comfort.** SDL3 window with sharp 4:3 scaling, full screen, in-window menu, launcher with a profile editor, running
  DOS and Windows programs directly from Linux (`binfmt_misc`), scripted windowless sessions, screenshots and video.

## Downloads

| File | |
|---|---|
| `bare86-v1.0.0-linux-x86_64.tar.gz` | The program for Linux x86-64 (needs KVM, glibc 2.35+, libslirp) |
| `bare86-games-v1.0.0.tar.gz` | Game pack: installer for Doom 1.9 shareware, Quake 1.06 shareware, GLQuake 0.97 and the Quake II demo |
| `fd14-bare86.img.xz` | FreeDOS 1.4 hard disk image with Open Watcom C/C++ and NASM |
| `fd14-bare86-NOTICE.txt`, `freedos-1.4-sources.tar` | Contents, licenses and sources of the FreeDOS image |

Also on crates.io: `cargo install bare86` (builds from source; see README, Building).

## Known limits

Linux x86-64 hosts only; the processor is reported as a Pentium MMX; no IPX network yet; Windows programs are less tested
than DOS ones. Full list: README, *Status and limits*.

# Features

- **Native speed.** No instruction is emulated in the normal course of things.
  Doom 1.9's `timedemo demo1` runs at about 1,000 frames per second (900 to
  1,150 from one run to the next, full-width status bar, `screenblocks 10`;
  about 105 without the dynamic translator), and Quake 1.06 at about 940 frames per second in 320×200
  VGA and 600 in 640×480 VESA, on a Ryzen AI 9 HX 370. A small x86
  interpreter only takes over for bursts of accesses that no hardware mapping
  can serve: planar VGA writes (latches, bit mask, several planes at once) and
  dense port I/O (palette loads, sound and network chips).
- **Dynamic translator.** Games that draw in planar VGA switch planes
  column by column, one VM exit each (about 64 % of Doom's time), or go
  through the interpreter for their video memory accesses. When the
  statistics show such a loss, the 32-bit protected-mode code of the game
  (flat, as under DOS/4GW, or with segments sharing a base, as under Tran's
  PMODE; no paging) runs translated on the host around its
  video work, writing straight into the video planes, and goes back to
  native execution as soon as it stops touching the card. Doom's `timedemo
  demo1` goes from about 105 to about 1,150 frames per second; Rise of the
  Triad, capped at 35, uses about half the processor. Games that do not need
  it (mode 13h, VESA) never see it; 16-bit and real-mode code, which it cannot
  translate, only has its bursts of emulated video accesses handed to the
  interpreter; `--no-jit` (or `jit = off` in a profile) turns it off. How it works: [the dynamic translator](Dynamic-translator); with measurements:
  [docs/PERFORMANCE.md](https://github.com/nicolasbauw/bare86/blob/master/docs/PERFORMANCE.md).
- **Idle when the game waits.** A game that busy-waits for its next frame
  (polling the timer, the VGA status register, or a tick counter in memory)
  no longer keeps a host core at 100 %: Bare86 recognizes the wait and sleeps
  until the next interrupt (Quake at rest: about a third of a core; Doom
  playing its demos: two thirds, most of it actual work).
- **A built-in DOS, nothing to install.** Bare86 provides its own DOS (it
  reports version 5.00): a host directory becomes drive C:, `.COM` and `.EXE`
  programs start at once. XMS 3.0, EMS 4.0 (LIM) and the DOS extenders used by
  games work: DOS/4GW, DOS/32A, PMODE/W, CWSDPMI (DJGPP) (see DOS extenders). Long file names are
  supported (the Windows 95 API, INT 21h AX=71xxh): a host file keeps its name,
  and DOS programs that only know 8.3 names see a short alias (`LONGFI~1.TXT`).
- **Or a real DOS.** Boot FreeDOS (tested with 1.3, JEMMEX included) or another
  DOS from floppy and hard disk images, with its own drivers.
- **Some Windows programs, through HX DOS Extender.** The built-in DOS runs
  Win32 programs by name with Japheth's
  [HX DOS Extender](https://github.com/Baron-von-Riedesel/HX) (freeware, free
  to redistribute): console programs, and part of the games using DirectDraw,
  DirectSound and GDI. HX is taken from the game's `PATH` or `C:\HX`; if there
  is none, Bare86 downloads the official HXRT and HXGUI 2.23 archives once
  (with `curl`, SHA-256 checked) into `~/.local/share/bare86/HX` and shows it
  as drive Z:. It then replaces thirteen of its files with those of
  [a fork of HX](https://github.com/nicolasbauw/HX) (same download rules):
  `DPMILD32.EXE`, the PE loader; `DGDI32.DLL`, the GDI emulation; `DUSER32.DLL`,
  the USER32 emulation; `DKRNL32.DLL`, the KERNEL32 emulation; `DDDRAW.DLL`,
  `DSOUND.DLL` and `DINPUT.DLL`, DirectDraw, DirectSound and DirectInput;
  `WINMM.DLL` and `SB16.DLL`, the wave output and its Sound Blaster driver;
  `VESA32.DLL`, `OLE32.DLL`, `COMCTL32.DLL` and `VERSION.DLL`, which gained
  functions that demos import. It adds four that HX does not have:
  `MSVFW32.DLL`, `AVIFIL32.DLL`, `WININET.DLL` and `DINPUT8.DLL`. The
  loader maps the executable's own header, without which programs packed with
  Petite 2.3 stop with “This file has been tampered with”. The GDI emulation
  fixes `SetDIBits` and `StretchDIBits`, scales `StretchBlt`/`StretchDIBits`
  (nearest neighbour) and draws true colors on the 8 bit screen (the system
  palette was wrong and the nearest color was searched in 20 entries; a 64k
  intro that stayed black now shows its picture). Modal dialog boxes (options,
  “full screen?”) no longer stop on a stub box, and a small `MSVFW32.DLL` (the
  DrawDib functions of Video for Windows, which HX does not have) is added: a
  demo that loaded it no longer jumps to address 0. Programs of the late 1990s also
  expect Microsoft's Visual C++ 6.0
  runtime (`MSVCRT.DLL`, `MSVCP60.DLL`, `MFC42.DLL`…), which HX does not have:
  Bare86 downloads Microsoft's `vc6redistsetup_enu.exe` once (SHA-256 checked;
  Microsoft's own address is gone, so from the Wayback Machine's copy), takes
  those DLLs out of it and puts them next to HX's. Nothing of Microsoft's is
  shipped with Bare86. The Quake II demo
  runs full screen at 640×480 (`--mem 64`; it also needs HX's dummy
  `UNSUPP\WSOCK32.DLL` copied next to `quake2.exe`). **Direct3D** (1 to 9)
  comes from [wine9x](https://github.com/JHRobotics/wine9x) (LGPL), a port of
  Wine's WineD3D to Windows 9x that renders through OpenGL, hence through
  Bare86's own `opengl32.dll` and the host's graphics card: Bare86 downloads a
  release of its [fork](https://github.com/nicolasbauw/wine9x) once (SHA-256
  checked) into HX's directory and adds its
  `d3d8.dll`/`d3d9.dll`. Its DirectDraw, the only one with Direct3D 1 to 7,
  serves the programs that ask for Direct3D 1 to 7 (their executable holds
  the identifier of a Direct3D interface; `--ddraw wine` or `hx` forces the
  choice, e.g. for packed executables); the others keep HX's, better for
  DirectDraw in 2D. HX's desktop is set to 16 bits (Direct3D does not render
  in 256 colors). Direct3D 2, 7 and 8 demos of 1999–2002 run. Direct3D's
  retained mode (`d3drm.dll`, with `d3dxof.dll` for `.x` files) is
  Microsoft's, from the DirectX 7.0a package, downloaded once like the
  Visual C++ runtime (Wayback Machine copy of `download.microsoft.com`,
  SHA-256 checked); it runs over wine9x's DirectDraw. There is no Windows itself: no Windows 95/98 desktop.
- **3dfx Glide, drawn by the host's graphics card.** Bare86's own
  `glide2x.dll` (`guest/glide2x/`, prebuilt) passes the Glide 2 calls of a
  Win32 game to the host, which replays them with OpenGL (offscreen, through
  EGL) and shows the result instead of the VGA picture, like a Voodoo card's
  VGA pass-through. No Voodoo hardware is emulated. The built-in DOS shows
  this DLL in every directory that has no `glide2x.dll` of its own (a real
  file wins), so games find it without copying anything: the Quake II demo
  runs with its 3dfx MiniGL driver
  (`+set vid_ref gl +set gl_driver 3dfxgl`), at about 875 frames/s in its
  timedemo against 634 with the software renderer. DOS games linked to
  Glide (DOS/4GW) get the same code as `glide2x.ovl`, provided the same
  way: the 3dfx demo of Grand Theft Auto runs with it. Glide functions a
  game calls but Bare86 lacks are named on the terminal.
- **OpenGL 1.1, drawn by the host's graphics card.** Bare86's own
  `opengl32.dll` (`guest/opengl32/`, prebuilt, provided like `glide2x.dll`)
  passes the OpenGL calls of a Win32 game to the host, which replays them
  in an offscreen OpenGL context (compatibility profile): no translation
  layer, no Voodoo limits. HX's GDI forwards `ChoosePixelFormat` and
  `SwapBuffers` to it, as Windows 9x did. The Quake II demo runs with
  `+set vid_ref gl +set gl_driver opengl32` at about 990 frames/s in its
  timedemo (`+set gl_swapinterval 0`; otherwise frames are paced at 60 Hz,
  the DLL's default), and GLQuake runs once the 3dfx MiniGL
  (`opengl32.dll` in its directory) is removed. The context takes the size
  of the video mode the game has set. The Kingpin demo (OpenGL only) runs
  with `+set gl_driver opengl32`, in full screen up to 1024×768, with sound.
  Bare86 also provides its own `glu32.dll` (`guest/glu32/`: the GLU 1.1
  utilities on top of that OpenGL: `gluPerspective`, `gluLookAt`, quadrics,
  mipmaps…; the polygon tessellator and NURBS are exported but do nothing).
- **Video.** VGA text and graphics modes (mode 13h, mode X, 16-colour planar
  modes), SVGA through VESA VBE 2.0 with a linear framebuffer (or VBE 1.2 with
  banked windows; `--vbe3` reports 3.0 for the programs that require it): 320×200 to 1024×768 in 8, 15, 16, 24 and 32 bits per pixel,
  plus 320×240 and 512×384. Text mode uses the built-in Terminus 8×16 font. The window
  keeps a 4:3 aspect ratio with sharp scaling.
- **Sound.** Sound Blaster 16 (DSP 4.05, 8- and 16-bit DMA, mixer) at 220h,
  IRQ 5, DMA 1 and 5, with the `BLASTER` variable set, a Sound Blaster Pro
  1 or 2 with its output filters (`--sb pro1`, `--sb pro2`), or an ESS
  AudioDrive (`--sb ess`); FM synthesis on
  an OPL3, an OPL2 (the sound of the AdLib and early Sound Blasters), two
  OPL2 (Sound Blaster Pro 1), or the FM clones of cheap cards: Creative's CQM
  (Sound Blaster 16 Vibra, AWE64) and ESS's ESFM (AudioDrive), by
  [Nuked-OPL3](https://github.com/nukeykt/Nuked-OPL3), Nuked OPL2, Nuked CQM
  and [ESFMu](https://github.com/Kagamiin/ESFMu); PC speaker; MPU-401
  MIDI interface at 330h (UART mode), whose General MIDI music is played on
  OPL3 FM chips by [libADLMIDI](https://github.com/Wohlstand/libADLMIDI), with
  79 instrument banks (default: the Windows 9x FM synthesizer), and can be
  recorded to a standard MIDI file (`--midi-out`). With `--gus` (`gus = on`
  in a profile), a Gravis UltraSound instead (a PC has one sound card; `--also-sb` keeps the Sound Blaster too), at 240h (`--gus-base`), DMA 3, IRQ 7 (the
  `ULTRASND` variable is set): 1 MB of sample memory, 32 wavetable voices,
  volume ramps, timers, DMA uploads, after DOSBox Staging's emulation of the
  GF1; many demos of the 1990s were written for it.
- **Input.** Keyboard by physical key position (the DOS sees a US keyboard),
  mouse (INT 33h driver under the built-in DOS, PS/2 under a real DOS),
  joystick or game controller on the game port.
- **Disks.** Floppy images for A: and B:, hard disk image for C:. Several
  floppies can be given for A: and swapped while a program runs.
- **CD-ROM.** `.iso` images, and `.cue` sheets with their `.bin` files and
  audio tracks, which play through the sound mix. MSCDEX is built into the
  built-in DOS; a real DOS gets an ATAPI drive for its own CD drivers (FreeDOS
  mounts it as D: without any setup).
- **Network.** NE2000 network card with user-mode NAT
  ([libslirp](https://gitlab.freedesktop.org/slirp/libslirp), the one of
  QEMU): DHCP, DNS, outgoing TCP and UDP, port forwarding, no root rights.
  mTCP under FreeDOS downloads at about 9.5 MB/s.
- **Window.** SDL3 window, full screen, mouse capture, and a keyboard-driven
  interface (Ctrl+Alt+M) with a tab for each family of settings: change
  floppies and CDs, speed and display at once, change any other setting and
  restart with it, list and run games and zipped demos. See
  [The window interface](The-window-interface).
- **Speed control.** By default programs run at the full speed of the host
  processor, which is what late-90s games like Doom or Quake benefit from.
  Many programs of the period, demos especially, were written for a much
  slower processor and misbehave at full speed (timers that run too fast,
  effects skipped, early exits): throttle them to a given number of millions
  of instructions per second (`--mips`, or `mips = N` in their profile; 200 is
  a good start for demos), and change it while playing.
- **Scripting.** Scripted keyboard, screenshots, sound recording and a text
  screen dump make windowless test runs possible.

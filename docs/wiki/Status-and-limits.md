# Status and limits

Bare86 is young and under active development. What works is listed above;
among what does not, yet:

- Linux x86-64 hosts only. Windows and Intel macOS hosts are not planned.
- The processor is reported as a Pentium MMX: programs that check for SSE
  or a later processor refuse to run.
- Speed limits (`--mips`) count every instruction alike, whereas x87 and
  video memory work cost far more on a period processor: at a setting that
  suits 2D demos, 3D-heavy ones run faster than they did.
- VESA is 2.0 by default. `--vbe3` reports 3.0 for the programs that require
  it, with the 3.0 mode-information fields and the scheduled display start,
  but without the protected-mode entry point (PMID) or refresh-rate control.
- Built in, DOS/32A stands for DOS/4GW and HDPMI for DJGPP's DPMI host: a
  few programs need the original. `--install-runtime` downloads DOS/4GW,
  which is then used instead (see DOS extenders).
- No IPX network for multiplayer games yet.
- Under FreeDOS, a CD changed while running is not seen by the UDVD2 and
  SHSUCDX drivers (the built-in DOS sees it).
- The dynamic translator only serves 32-bit code without paging whose CS,
  DS and SS share a base (ES may have its own); Windows programs under HX,
  whose DPMI host turns paging on, never use it. It has been tried on Doom,
  Rise of the Triad, demos using Tran's PMODE and, for its emulated VGA
  accesses, Second Reality. If a program misbehaves where it did not
  before, try `--no-jit` (`jit = off`; it has no effect on Windows programs).
- OpenGL reports version 1.1, with extensions up to shaders (GLSL, ARB
  vertex and fragment programs), vertex buffer objects and framebuffer
  objects; paletted textures and hardware gamma are missing.
  `wglUseFontBitmaps` and `wglUseFontOutlines` draw the built-in 8x16 font.
- Windows programs are less tested than DOS ones, the OpenGL and Direct3D 8
  demos of 2001–2002 especially.

The design journal, with the decisions, measurements and the progress of
each step, is in [docs/JOURNAL.md](https://github.com/nicolasbauw/bare86/blob/master/docs/JOURNAL.md) (in French).

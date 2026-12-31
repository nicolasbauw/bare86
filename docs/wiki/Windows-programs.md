# Windows programs: HX and wine9x

Bare86 has no Windows. The Win32 programs it runs (games and demos of the late 1990s and early 2000s) run on the
built-in DOS, on top of two pieces of free software that are downloaded on first use, plus two DLLs of Bare86's own
that hand graphics to the host's graphics card. This page says what each piece does, why both are needed, and where to
look when a program does not work. The short feature list is in [Features](Features).

## The stack

```
 Win32 program (.exe)
      |  KERNEL32, USER32, GDI32, DirectDraw, DirectSound, DirectInput, WinMM, Direct3D, OpenGL, Glide...
      v
 HX DOS Extender  +  Bare86's fork of HX        <- the Win32 API, on top of the built-in DOS
      |                       |
      | DirectDraw (2D),      | Direct3D 1 to 9, and DirectDraw for
      | sound, input, GDI     | the programs that use Direct3D 1 to 7
      v                       v
 HX's DDRAW (VESA modes)   wine9x (WineD3D for Windows 9x)
                              |  OpenGL calls
      +-----------------------+
      v
 Bare86's opengl32.dll / glide2x.dll      <- send the calls out of the virtual machine
      v
 The host's graphics card (an OpenGL context, off screen); the picture is shown in Bare86's window
```

## Who does what

| Piece | What it is | What it provides | What it does not |
|:--|:--|:--|:--|
| **HX DOS Extender** (Japheth, freeware) | A DOS extender that also emulates the Win32 API on DOS | The DPMI host (`HDPMI32`), the loader for Windows `.exe` files (`DPMILD32`), emulations of KERNEL32, USER32, GDI32, DirectDraw (2D, on VESA modes), DirectSound, DirectInput, WinMM and other DLLs | No Direct3D, no `d3d8.dll`/`d3d9.dll`, no OpenGL, no Windows 95/98 desktop |
| **Bare86's fork of HX** | The same files, corrected and completed for the demos Bare86 runs | 19 files that replace HX's own or, for `MSVFW32.DLL`, `AVIFIL32.DLL`, `WININET.DLL` and `DINPUT8.DLL`, which HX does not have, are added | Still no Direct3D |
| **wine9x** (JHRobotics, LGPL; Bare86 uses [its own fork](https://github.com/nicolasbauw/wine9x)) | Wine 1.7.55's WineD3D, ported to run on Windows 9x | DirectDraw and Direct3D 1 to 7 (`winedd.dll`), Direct3D 8 (`wined8.dll`, installed as `D3D8.DLL`) and 9 (`wined9.dll`, as `D3D9.DLL`), all over OpenGL (`wined3d.dll`) | No Win32 API of its own: it needs one underneath |
| **Bare86's `opengl32.dll` and `glide2x.dll`** | Guest DLLs in `guest/`, prebuilt | The OpenGL 1.1 calls (with extensions up to GLSL) and the Glide 2 calls of a program, replayed by the host on its graphics card | Not Direct3D: wine9x sits above `opengl32.dll` |
| **Microsoft's DLLs** (downloaded, never shipped) | The Visual C++ 6.0 runtime (`MSVCRT.DLL`, `MSVCP60.DLL`, `MFC42.DLL`...) and, from DirectX 7.0a, Direct3D's retained mode (`d3drm.dll`, with `d3dxof.dll`) | What programs of that time expect to find | |

## Why both are needed

They do different jobs and neither can replace the other.

- **HX is the floor.** It makes a DOS machine look enough like Windows for a Win32 program to load and run: files,
  memory, threads, windows, the GDI, sound, keyboard and mouse. It has no 3D at all.
- **wine9x is the 3D layer.** It turns Direct3D calls into OpenGL calls, which Bare86's `opengl32.dll` sends to the
  host. wine9x was written to run on a real Windows 9x, so it itself calls KERNEL32, USER32 and GDI32: HX provides
  them. It also needs an OpenGL: Bare86's `opengl32.dll` provides it.
- **Bare86's relays are the exit door.** The guest has no graphics card. `opengl32.dll` and `glide2x.dll` pass the
  calls to the host (see [Why VM exits?](Why-VM-exits)), which draws them with OpenGL on the real GPU.

So a Direct3D 8 demo goes: program, `D3D8.DLL` (wine9x), `WINED3D.DLL`, `opengl32.dll` (Bare86), host GPU; and all the
while HX runs the program's windows, files and sound. An OpenGL game skips wine9x. A 2D DirectDraw game skips wine9x
and the 3D relays.

## Which DirectDraw?

Both HX and wine9x have a DirectDraw. HX's is better for 2D; wine9x's is the only one that also gives Direct3D 1 to 7
(the two APIs share objects). Bare86 chooses:

- `--ddraw auto` (the default): wine9x's if the program asks for Direct3D 1 to 7, which Bare86 sees in the program's
  file (the identifier of a Direct3D interface) or at run time. In that case Bare86 restarts the program, and
  remembers the choice in `~/.local/share/bare86/ddraw-wine.txt`. Otherwise HX's.
- `--ddraw wine` or `--ddraw hx` force it. Use `wine` for a packed executable, whose file does not show its imports.
- Direct3D 8 and 9 are always wine9x's: HX has none.

HX's desktop is set to 16 bits, because Direct3D does not render in 256 colors.

## What the fork of HX adds

For the programs that stopped on something HX lacked:

- the PE loader maps the executable's own header, without which programs packed with Petite 2.3 stop with "This file
  has been tampered with";
- the GDI fixes `SetDIBits` and `StretchDIBits`, scales `StretchBlt` and `StretchDIBits` (nearest neighbour), and
  draws true colors on the 8-bit screen (the system palette was wrong, and the nearest color was searched in 20
  entries: a 64k intro that stayed black now shows its picture);
- modal dialog boxes (options, "full screen?") no longer stop on a stub box;
- a small `MSVFW32.DLL` (the DrawDib functions of Video for Windows) means a demo that loaded it no longer jumps to
  address 0;
- many functions that demos import and HX lacked: a program packed with UPX or a similar packer resolves its imports
  late, and one missing function makes it exit at once, without a message.

The Quake II demo runs full screen at 640x480 (`--mem 64`; it also needs HX's dummy `UNSUPP\WSOCK32.DLL` copied next to
`quake2.exe`).

## Where the files come from

At the first Win32 program Bare86 downloads, with `curl` and a SHA-256 check, the official HX 2.23 archives, the fork's
files, wine9x's release, Microsoft's Visual C++ runtime (from the Wayback Machine's copy, as Microsoft's own address is
gone) and DirectX 7.0a's retained mode, into `~/.local/share/bare86/HX`, shown to the program as drive Z:. Nothing of
Microsoft's is shipped with Bare86. `bare86 --install-runtime` does it ahead of time. A DLL there that Bare86 does
not recognise (a hash it does not know) is never overwritten. The exact releases and hashes are in `src/runtime.rs`.

## When a program does not work

1. **Read the terminal.** `[opengl] glSomething: not implemented` is an OpenGL function the program called and the
   relay lacks (some are harmless probes); missing Glide functions are named too. `DPMILD32: Module=xxx.dll /
   File not found error` names a DLL that was not found; `vmdisp9x.dll` lines are noise (wine9x looks for a Windows 9x
   display driver).
2. **Read `hxstderr.log`**, written next to the program: the boxes the program tried to show appear as
   `[MessageBox] ...`, which is often the program saying what it lacks (a file, a driver, a 3D extension).
3. **Is a dialog waiting?** A black screen is often a "full screen?" box or a setup window waiting for an answer. Give
   it keys with `--keys` or a profile (see [Scripted sessions](Scripted-sessions)). Setup windows built from standard
   controls get no drawing in HX yet, so you may see a plain gray rectangle: it still reacts to the mouse.
4. **Does it exit at once, with no message?** Often an import that an emulated DLL lacks (see above).
5. **Is it a slow load?** Some demos show a black screen or a progress bar for a minute or more; give them time.

## Limits

- No Windows desktop, and no Windows 95/98 itself.
- Glide: only Glide 2 (`glide2x.dll`); a program that needs `glide3x.dll` does not run.
- Demos built as Java programs (they need Microsoft's Java virtual machine) do not run.
- Direct3D in Wine does not offer 8-bit paletted textures; wine9x's DirectDraw does offer them (bare86.5), for the programs that require them.
- Windows programs are less tested than DOS ones. In a sweep of 86 Direct3D 8 demos from scene.org, run 60 seconds
  each (December 2026), 44 showed three scenes or more, 19 showed one or two, 21 stayed black and 2 crashed.

## For developers

- The forks: [HX](https://github.com/nicolasbauw/HX) (releases named `v2.24-bare86.N`) and
  [wine9x](https://github.com/nicolasbauw/wine9x) (`v1.7.55.45-bare86.N`).
- A debug runtime, with HX's DDRAW and USER32 tracing every call into `hxstderr.log`, is built by
  `tools/hx-build/make-debug-runtime.sh` and used with `XDG_DATA_HOME=~/Dev/hx-build/xdg-debug` (see
  [Developer corner](Developer-corner)). `BARE86_KEEP_WINE9X=1` keeps a hand-built wine9x in place.

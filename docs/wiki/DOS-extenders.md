# DOS extenders

Most games and demos of the 1990s run in 32-bit protected mode through a DOS
extender, bound to the program or expected next to it. The built-in DOS
provides what each kind of program needs:

| Program | What it gets |
|---|---|
| Bound to the DOS/4GW stub, without `DOS4GW.EXE` (it was expected in the user's `PATH`, and is not freely redistributable) | [DOS/32A](https://sourceforge.net/projects/dos32a/), a compatible extender, under the name `DOS4GW.EXE`: downloaded from the FreeDOS 1.3 package repository the first time it is needed (fixed version, checked SHA-256) into `~/.local/share/bare86/DOS32A`. DOS/4GW itself, if you asked for it (below), takes its place |
| With its own extender (`DOS4GW.EXE` in its directory, or bound in: PMODE/W, DOS/32A, Tran's PMODE…) | Its own extender, unchanged |
| DJGPP (needs a DPMI host) | HDPMI32, from HX DOS Extender, loaded automatically; `cwsdpmi.exe` in the program's directory takes precedence |
| Windows (PE) | HX DOS Extender (see [Windows programs](Windows-programs)) |

## DOS/4GW

Some demos load no music, stop or fail to start under DOS/32A and run with the
DOS/4GW of their time. `bare86 --install-runtime` downloads DOS/4GW 1.97 as
distributed by [Open Watcom](https://github.com/open-watcom/open-watcom-v2)
(`bld/redist/dos4gw`, fixed revision, checked SHA-256) into
`~/.local/share/bare86/DOS4GW`.

DOS/4GW is not free software: it belongs to Tenberry Software, and its
redistribution terms are not clear. Bare86 never ships it and never downloads
it on its own.

Once installed, it is what programs bound to the DOS/4GW stub get. A
`DOS4GW.EXE` in the program's directory or in `PATH` still comes first. A few
programs do better with DOS/32A: give them `--dos32a` (`dos32a = on` in a
`bare86.conf` or profile). To remove DOS/4GW, delete that directory.

When a program fails under the extender it was given:

- **"DOS/32A run-time (6004) extended memory blocks have been corrupted"**, or
  a failure that only happens under DOS/32A: DOS/32A checks what DOS/4GW
  tolerated (small overruns of allocated blocks). Put the real `DOS4GW.EXE`
  (1.97, from the game's own files or an old installation) in the program's
  directory: Bare86 then leaves it to it.
- **"DOS/32A fatal (4006): 16bit fixup overflow"**, or "Not enough memory on exec"
  right at the start, for a program bound to the DOS/4GW stub: same remedy, the
  real `DOS4GW.EXE` next to the program, then `DOS4GW.EXE PROG.EXE` (or
  `program = DOS4GW.EXE` and `args = PROG.EXE` in `bare86.conf`).
- **A DJGPP program crashes under HDPMI**, or relies on x87 errors reaching
  IRQ 13: put `cwsdpmi.exe` (CWSDPMI r7) in its directory.
- **"No DPMI host" or "DPMI not found"** from a program that brings no
  extender: `--dpmi` (`dpmi = on` in a `bare86.conf` or profile) loads HDPMI32
  resident before it; `--no-dpmi` undoes it.
- A program whose `.BAT` file starts it through an extender
  (`DOS4GW PROG.EXE`) is run the same way: name the `.BAT` file, or set
  `program = DOS4GW.EXE` and `args = PROG.EXE` in `bare86.conf`.

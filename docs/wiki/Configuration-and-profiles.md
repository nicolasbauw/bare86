# Configuration file and program profiles

A configuration file holds the options of a game, one per line, written as
`option = value`, exactly as on the command line. `option = true` gives an
option without value, `false` leaves it out. `program = …` and `args = …` name
the program to run when the command line gives none. Relative paths (`mount`,
`program`, `fda`, `fdb`, `hda`, `cdrom`, `font`, `shot`, `wav`) start from the
directory of the file. Comments start with `#` or `;`.

```ini
# ~/games/doom/bare86.conf
window = true
mips = 100
mount = c
program = c/DOOM.EXE
args = -nosound
```

Bare86 reads `--config FILE` if given, otherwise `./bare86.conf`, otherwise
`~/.config/bare86/bare86.conf`; only one file is read. Options given on the
command line take precedence over the file.

## Program profiles

Bare86 knows the demos it was tried with: about a thousand DOS and Win32
demos of 1997–2002 (the demoscene sections of the PC Team CD-ROMs), each
recognized by a fingerprint of its executable (size and SHA-256). Started
directly, by `bare86 DEMO.EXE` or `./DEMO.EXE`, such a program gets the
settings it was tried with: speed (`--mips` set for the year of the demo: 40 in 1995,
60 in 1996, 100 in 1997, 170 in 1998, 250 in 1999, 450 in 2000, 600 in 2001, 800 in 2002;
lower for demos that need it), Gravis UltraSound, DPMI host, EMS, DirectDraw. When it was tried
another way than on its own (through `DOS4GW.EXE`, a `.BAT` file, with
arguments) and is started without arguments, that command runs instead. A
line on the terminal names the profile:

```
[profile] movie.exe — rpl_star.zip (ICING99, PC Team 48): --mips 200 --gus --also-sb | dos4gw.exe movie.exe
```

The profile comes first: `bare86.conf` and the command line take
precedence (`--no-gus`, `--no-dpmi` and `--mips 0` undo its settings), and
`--no-profile` ignores it. The base is built into Bare86 (`data/profiles.txt`,
made by `tools/make-profiles.py` from the test runs); a `profiles.txt` file in
Bare86's data directory (`~/.local/share/bare86`), in the same format, comes
before it:

```
# SIZE FINGERPRINT OPTIONS… [| COMMAND] # NAME
258048 0123456789abcdef --mips 100 --gus --also-sb # my demo
```

The fingerprint is the first 16 hexadecimal digits of the file's SHA-256
(`sha256sum DEMO.EXE | cut -c1-16`). Key presses of setup screens are not part
of a profile: a demo asking for its sound card waits for the answer.

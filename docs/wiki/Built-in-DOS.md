# The built-in DOS

Without `--boot`, Bare86 runs its own DOS. A host directory is drive C: (the
program's directory, or `--mount DIR`). Host file names that are valid 8.3
names appear in upper case; longer names get a short name (`LONGNA~1.TXT`).
Accented names appear in code page 437, whether the host file name is UTF-8 or the
raw bytes of a DOS archive; a Win32 program that asks for one in code page 1252
also finds it.
The shell, started without a program, greets you with a banner (version, how to open the interface) and knows `DIR`, `CD`/`CHDIR`, `MD`/`MKDIR`, `RD`/`RMDIR`, `DEL`/`ERASE`,
`REN`/`RENAME`, `COPY`, `TYPE`, `ECHO`, `SET`, `PATH`, `SUBST`, `CLS`, `VER`, `MEM` (conventional, extended and expanded memory, as MS-DOS 6 shows it) and `EXIT`, and runs programs
and batch files. `X:` changes the current drive. `BREAK`, `VERIFY`, `PROMPT`, `MODE` and `CTTY` are accepted and do nothing. A `.BAT` file (named on the command line, as `program = GAME.BAT`
in a profile, or typed at the prompt) is run by the shell: `ECHO ON/OFF` and
`@`, `REM`, `SET`, `%0`–`%9`, `%*` and `%VARIABLE%`, `GOTO` and labels, `CALL`
(a batch file or a `:label`), `IF [NOT] ERRORLEVEL n | EXIST file | a==b`,
`FOR %%x IN (…) DO` (with wildcards), `SHIFT`, `PAUSE`, `CHOICE` (`/C:keys`, `/N`, `/T:c,nn`, sets `ERRORLEVEL`), `LH`/`LOADHIGH`; `COPY` (wildcards,
`a+b` concatenation, a file or a directory as destination); `ECHO text > file`
writes a file. Redirections of programs (`> file`, `< file`) are ignored, pipes are not supported.

Memory: 640 KB of conventional memory, XMS through the built-in HIMEM-like
driver, EMS in a page frame at E000h. The environment holds
`BLASTER=A220 I5 D1 H5 P330 T6` (`A220 I5 D1 T4` with a Sound Blaster Pro), so that
games find the Sound Blaster and the MPU-401.

Protected-mode programs and their DOS extenders: see the next section.

Programs built with Turbo Pascal 7 or Borland Pascal 7 and its CRT unit stop
with "Runtime error 200" on any modern processor: the `Delay` calibration
overflows. The built-in DOS fixes it in memory when such a program starts, as
the TPPATCH tool did on disk. Tested with Second Reality (Future Crew, 1993).

# Running programs directly

Linux can hand DOS and Win32 programs to Bare86 by itself (binfmt_misc), so
that `./GAME.EXE` runs from a shell like a native program. Bare86 does not
change the system on its own: `bare86 --binfmt` prints the rules and how to
install them, as root:

```sh
bare86 --binfmt | sudo tee /etc/binfmt.d/zz-bare86.conf
sudo systemctl restart systemd-binfmt
chmod +x GAME.EXE                      # programs need the execute permission
```

`.EXE` files are recognized by their `MZ` signature, `.COM` files by their
extension. The file name sorts after Mono's `mono.conf`, which also claims the
`MZ` signature, so that Bare86's rules come first; .NET programs are handed
back to Mono. A program started this way gets:

- its profile: the `bare86.conf` next to it, or that of a parent directory
  whose `mount` contains it (`./quake2.exe` in `quake2/c/QUAKE2` uses
  `quake2/bare86.conf`); started without arguments, the profile's own program
  also gets the profile's `args`;
- when a graphical display is available and its output goes to a terminal,
  `--window-auto`: the program starts in the terminal, and a window opens at
  its first graphics mode (VGA, VESA, Glide or OpenGL), or at the first
  text screen it draws itself in video memory (a menu, a setup screen),
  taking over the keyboard; a utility that only prints never opens one. Otherwise
  (`./PKZIP.EXE | less`, or `--term` in the profile) it runs in the
  terminal, and its DOS output goes to the pipe or file;
- its exit code, returned to the shell.

Arguments written the Linux way are translated into DOS paths, under a narrow
rule: an argument that names an existing file or directory (or a file to
create in an existing directory) and contains a slash other than a leading
one (`./out.zip`, `"Mes Archives/notes.txt"`, `/home/me/games/doom/x.wad`),
and only if it lies on drive C: (the program's directory, or the profile's
`mount`). It becomes `C:\…` with the short names the DOS sees. DOS switches
(`/W`, `-timedemo`) and plain names are left alone. A path outside drive C:
is passed unchanged, with a warning: a DOS program gets no access to the rest
of the machine. To remove the rules: `sudo rm /etc/binfmt.d/zz-bare86.conf`, then
`echo -1 | sudo tee /proc/sys/fs/binfmt_misc/bare86-{exe,com,COM}`.

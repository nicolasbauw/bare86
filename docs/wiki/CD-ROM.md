# CD-ROM

`--cdrom IMAGE` takes an `.iso` file, or a `.cue` sheet with its `.bin` files
(one or several, with data and audio tracks, `PREGAP` and `INDEX` lines). File
names in the sheet are also found when their case differs.

- **Built-in DOS:** the CD is drive D:, with MSCDEX 2.23 built in: games find
  it, read files through DOS, and play the audio tracks.
- **Real DOS (`--boot`):** the CD is an ATAPI drive on the secondary IDE
  channel (ports 170h–177h and 376h, IRQ 15). FreeDOS loads its UDVD2 and
  SHSUCDX drivers at boot and mounts it as D:.

The audio tracks are mixed with the Sound Blaster. The Media tab of the
[window interface](The-window-interface) (Ctrl+Alt+M) changes or ejects the CD while
a program runs.

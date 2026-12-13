# Booting a real DOS

With `--boot`, Bare86 starts the boot sector of A: (or of C: without a floppy)
like a PC BIOS. The DOS then uses its own drivers: XMS and EMS come from its
memory managers, the mouse from its driver (PS/2 mouse), the CD from its CD
drivers. FreeDOS 1.3 installs from its own installation floppies, and runs
with JEMMEX; DOS/4GW games run under it at the same speed.

```sh
cp freedos.img work.img                  # Bare86 writes to the image
bare86 --window --hda work.img --boot
```

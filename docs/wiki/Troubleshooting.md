# Troubleshooting

**"cannot open /dev/kvm".** The processor's virtualization (Intel VT-x or AMD-V) must be
enabled in the firmware, and your user must be allowed to use `/dev/kvm` (usually the `kvm` group). See
[Requirements](Requirements).

**The speed limits do nothing.** `--mips` and Ctrl+Alt+− / + count instructions with a hardware
performance counter, which recent kernels restrict. Allow it once with
`sudo sysctl kernel.perf_event_paranoid=1` (details in [Requirements](Requirements)).

**No sound.** A graphics demo or game needs `--window` to be heard (or `--wav FILE` to record it). With
the GUS (`--gus`), the Sound Blaster is removed, because a PC has one sound card: a program that does not
know the GUS is then silent. Use **GUS + Sound Blaster** in the Sound tab (`--also-sb`), or drop `--gus`.
Windows programs (run through HX) need the Sound Blaster.

**Ctrl+Alt+M does nothing.** The shortcut follows the label of the key, so a layout other than the
one the desktop reports should not matter. Try `--menu-key K` to move the shortcut to another letter, in
case another program or the desktop takes Ctrl+Alt+M.

**A demo crashes or shows a black screen.** Try, one at a time: `--no-profile` (ignore the settings
recorded for the program), `--no-jit`, `--vbe1` (VESA 1.2 instead of 2.0, for programs that mishandle the
linear frame buffer), `--dpmi` (loads a DPMI host before the program, for those that need one), `--mips 200` (many demos
are timed to a period processor). The profile of a known program lists the settings that were found to work, and the
[status](Status-and-limits) lists what is known not to.

**A program needs the original DOS/4GW or another extender.** See [DOS extenders](DOS-extenders).

**The changes made in the interface are lost.** Settings changed there act at once (speed, floppy, CD, full
screen) or at the next start: press **A** to restart with them, **S** to keep them in `bare86.conf`. See
[The window interface](The-window-interface).

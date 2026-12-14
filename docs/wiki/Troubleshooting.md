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

**A demo stops on a text screen, or seems frozen at the start.** Many demos wait for a key at a setup or
menu screen (sound card, video mode, "press any key"). Press Enter or the key the screen asks for. In a
scripted session, add it to `--keys` (for example `{wait:3000}{enter}`).

**A demo crashes when it switches to a 640×480 true-colour mode.** Some demos draw 24-bit pixels through
the 64 KB VESA window and overrun it, because 65 536 is not a multiple of 3. Many real cards of the period
(S3, Matrox) give 32 bits in those modes: try `--truecolor 32` (Video tab).

**A demo plays, then crashes after a while, and not every time.** A few demos fail at random moments, and
the same demo can play to the end on the next run. Run it again; if it keeps failing, `--mips 200`,
`--no-jit` or a different speed can change the timing enough to get past it. These cases are listed in
[Status and limits](Status-and-limits) when they are known.

**The video recording drops frames.** The encoder cannot keep up with the demo: Bare86 then repeats the
last image (the number is printed at the end). Use a smaller profile (`standard` instead of `youtube-4k`),
or switch **Video encoder** to hardware (VAAPI) in the Capture tab.

**A program needs the original DOS/4GW or another extender.** See [DOS extenders](DOS-extenders).

**The changes made in the interface are lost.** Settings changed there act at once (speed, floppy, CD, full
screen) or at the next start: press **A** to restart with them, **S** to keep them in `bare86.conf`. See
[The window interface](The-window-interface).

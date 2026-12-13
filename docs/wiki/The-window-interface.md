# The window interface

In a window (`--window`), **Ctrl+Alt+M** opens the interface over the running program, which keeps
running but no longer receives the keyboard. It works with the keyboard only; **Esc** closes it. The
letter can be changed with `--menu-key`. (The shortcuts follow the label printed on the key, so they
are the same on QWERTY and AZERTY keyboards.)

The mouse is captured by a click in the window; the middle button, Ctrl+Alt+G or leaving the window
releases it. Bare86's own shortcuts all use Ctrl+Alt, so the function keys stay free for the programs:

| Keys | Action |
|---|---|
| Ctrl+Alt+M | The interface |
| Alt+Enter or Ctrl+Alt+F | Full screen |
| Ctrl+Alt+S | Screenshot (`bare86_NNN.png` in the current directory) |
| Ctrl+Alt+G | Release the mouse |
| Ctrl+Alt+D | Next floppy in A: (when `--fda` was repeated) |
| Ctrl+Alt+− / Ctrl+Alt++ | Slower / faster (3 to 400 MIPS, then full speed) |

## Tabs

Switch with **Tab** / **Shift+Tab**, **Ctrl+PgUp** / **Ctrl+PgDn**, or the digits **1** to **9** and **0**.

| Tab | What it holds |
|---|---|
| **Launch** | Games, zipped demos and programs of a folder; see [The Launch tab](Launch-tab) |
| **Media** | Floppy in A: and CD-ROM (changed at once, from a file browser), the other drives and the folder of the Launch tab |
| **Machine** | Speed (at once), memory, EMS, DPMI, dynamic translator, DOS variables |
| **Sound** | The sound card (one list: Sound Blaster, GUS only, GUS + Sound Blaster), GUS port, FM chip, MIDI |
| **Video** | Full screen (at once), VESA, true colour, DirectDraw, shaders, font |
| **Input** | Keyboard script and menu key |
| **Network** | NE2000 card and port forwarding |
| **Capture** | Screenshot (at once), screenshot series, video and sound recordings |
| **Advanced** | Traces, debugger, time limit |
| **Help** | The shortcuts, the version, and the address of this wiki |

The settings of each tab are listed, with the values they accept, in [Options by tab](Options-by-tab).

## Reading a row

- A list or a switch is changed with **←** and **→** (and **Space** for a switch). **Enter** does not
  change a value; it opens a file browser on a file or folder row, starts typing on a text or number
  row, and confirms what was typed. **Delete** puts the setting back to its default.
- A `*` in front of a row marks a setting changed in the interface and not yet applied. On the right
  (80-column window), the origin of the value: `profile` (the program's profile), `bare86.conf`,
  `command line`, or `changed` (changed here).
- The line at the bottom explains the selected row. **[restart]** means the setting only takes effect
  at the next start; the others (speed, floppy, CD, full screen, screenshot) act at once.
- Text and numbers are checked as you type; a wrong value is refused with the reason in the same line.
  Where a handful of values make sense (memory, EMS, GUS port, speed), a list replaces typing.

## Applying, saving, reverting

| Key | Action |
|---|---|
| **A** | Apply: Bare86 starts again with the new settings, after asking (**the program running now is lost**, as in a PC reset). *Save+restart* also writes them to `bare86.conf` first |
| **S** | Save the changed settings to `bare86.conf`. Only the changed lines are written; comments and the other options stay. Asks before creating the file |
| **R** | Revert the changes not yet applied |
| **Q** | Quit Bare86 (asks first) |

`bare86.conf` is the file read at start (`--config`, or the one of the current directory, or
`~/.config/bare86/`); when there is none, the one next to the program. A setting that the program's
profile or `bare86.conf` already sets cannot be removed from the command line: the interface says so
(with the reason) instead of restarting, and *Save* edits the file.

## Driving the interface by script

For tests and automation, `--ui-script` plays the interface with no window and no machine, on the
settings that the rest of the command line gives, and prints what it shows:

```sh
bare86 --mips 50 --ui-script "tab:Sound row:gus-base right right expect:220 a enter" GAME.EXE
# action: Relaunch(["--mips", "50", "--gus-base", "220", "GAME.EXE"])
```

| Word | Effect |
|---|---|
| `up down left right enter esc pgup pgdn home end bs del tab btab space`, or one character | A key |
| `text:abc` | Types these characters (`_` gives a space) |
| `tab:Sound`, `row:gus-base` | Chooses the tab or the row by name (`_` gives a space) |
| `dump`, `png:FILE` | Writes the page as text, or as an image |
| `expect:TEXT`, `reject:TEXT` | Fails (exit status 1, with the page) if the page does not contain, or does contain, the text |
| `win:WxH`, `speed:N` | Simulated window size, starting speed |

`@FILE` instead of the script reads it from a file. `Quit` and `Relaunch` end the script; the restart
is never carried out.

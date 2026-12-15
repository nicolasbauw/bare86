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
| Ctrl+Alt+R | Start or stop recording a video (`bare86_NNN.mkv`, with the profile of the Capture tab); the window title shows ● REC |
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
| **Capture** | Screenshot and video recording (at once), recording of the next program started from Launch, video size and quality, sound recording; see [Recording a video](#recording-a-video) |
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
## Recording a video

The **Capture** tab starts and stops a recording while the program runs: select **Record video** and press
Enter (or Ctrl+Alt+R anywhere). The file is `bare86_NNN.mkv` in the current directory, with the sound of the
session; the window title shows ● REC until it stops. **Record next launch** (Space) does the same for the next
program started from the Launch tab, from its first image, once.

Starting a program from the Launch tab, or applying a setting with **A**, restarts Bare86 and would lose a
recording in progress, so it is refused while one runs: stop it first (Ctrl+Alt+R), or turn on **Record next
launch** before choosing the program.

The rows below set the look of the file (they are restart settings, applied to the next recording or launch
with **A**):

| `--video-profile` | Image | Codec | For |
|---|---|---|---|
| `debug` | 640×480 | x264, the fastest | comparisons with a reference (`tools/compare.py`) |
| `standard` | 1440×1080 | x264 `fast`, AAC | sharing |
| `youtube-1080` | 1440×1080 | x264 `slow`, AAC | publishing |
| `youtube-1440` | 1920×1440 | x264 `medium`, AAC | publishing |
| `youtube-4k` | 2880×2160 | x264 `fast`, AAC | publishing (YouTube sorts it as 2160p) |
| `lossless` | 640×480 | FFV1, FLAC | archiving |

**Video encoder** (`--video-encoder`) switches between software (x264, the default) and hardware (the graphics card, through VAAPI). Hardware keeps the processor free for the emulated machine, encodes several times faster than real time, and is the way to record 4K on a modest machine; it gives the same size and quality as x264 `fast` at 4K, and files about 30 % bigger at 1080. If the card cannot encode, Bare86 says so and uses x264.

The image is always 4:3, as on the monitors of the time. Profiles other than `debug` and `lossless` enlarge the
machine's picture to the recording size with a "sharp bilinear" filter: every source pixel stays a flat block, and
only the seam between two pixels is blended over one output pixel. With plain neighbour copying a ratio such as 1.8
(the 640×400 text screen in a 4K recording) doubles pixels at irregular intervals, which shows on the glyphs; `debug`
(comparisons with a reference) and `lossless` (archive) keep that exact copy. The container is Matroska (`.mkv`), which YouTube accepts.
`--video-fps` is 70 (the speed of the VGA 320×200 modes), 60 or 30; `--video-scale` is `sharp` (whole pixels) or
`smooth` (bicubic). The recording follows real time: if the encoder cannot keep up (4K on a slow machine), the
missing frames repeat the previous one, and Bare86 says how many at the end.


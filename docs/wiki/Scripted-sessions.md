# Scripted and windowless sessions

Without a window, Bare86 can run a program from a script and keep the
results: useful for tests and for checking a program quickly.

```sh
bare86 --keys "{until:C:\>}DIR{enter}" --screen
bare86 --hda work.img --boot --keys "{until:C:\>}cd \DOOM{enter}doom -timedemo demo1{enter}{until:timed}" --wav /dev/null --screen
```

The `--keys` script types its text as is, and understands:

| Item | Meaning |
|---|---|
| `{enter}`, `{esc}`, `{tab}`, `{f1}`, `{up}`, `{alt+f}`, `{ctrl+c}`… | Named keys and combinations |
| `{press:KEY}`, `{release:KEY}` | Hold a key down (through the `{wait:…}` that follow), then release it |
| `{wait:MS}` | Pause for MS milliseconds |
| `{until:TEXT}` | Wait until TEXT appears on the text screen |
| `{speed:MIPS}`, `{speed:max}` | Change the speed |
| `{disk}`, `{fda:IMG}` | Next floppy in A:, or a given image |
| `{cd:IMG}`, `{cd:}` | Change the CD, or eject it |
| `{mouse:DX,DY,BUTTONS}` | Mouse motion and buttons |
| `{record:F.mkv}`, `{record-stop}` | Start a video recording (profile `debug`) and stop it; see `--video` |
| `{{` | A literal `{` |

The session ends once the script is typed and the program is waiting for a
key. `--limit` stops a run that hangs.

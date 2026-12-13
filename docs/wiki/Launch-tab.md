# The Launch tab

`bare86 --launcher ~/games` opens the window on the **Launch** tab, listing the folder `~/games`. Without
`--launcher`, the tab is the first of the [window interface](The-window-interface) (Ctrl+Alt+M) and lists
`--launch-dir`, or the current directory. `bare86` alone still starts the built-in DOS directly.

The list holds four kinds of entries:

| Entry | What it is | What **Enter** does |
|---|---|---|
| **game** | A subfolder with a `bare86.conf` (its profile; paths are relative to the folder) | Runs the profile, in a window |
| **folder** | A subfolder without a profile that holds a program (a demo already unpacked) | Finds the program in it, as for an archive, and runs it. **E** makes it a game, with a profile |
| **archive** | A `.zip`, a downloaded demo for instance | Unpacks it once into `~/.cache/bare86/archives`, finds the program in it and runs it |
| **program** | An `.EXE`, `.COM` or `.BAT` in the folder | Runs it; its settings come from the [program profiles](Configuration-and-profiles#program-profiles) |

**Which program of an archive or folder.** The programs that the profile database knows by their fingerprint
come first; then the executables that are not tools (setup, install, extenders, readmes). If one
remains it runs; if several do, a list lets you choose. An archive that holds no program says so.
Old compression methods (implode, shrink) need `unzip`, `7z` or `bsdtar` on the system; `.lha`, `.arj`
and `.rar` archives are not read.

**Coming back.** When the program ends by itself, the list comes back. If the program stopped on an error (a processor shutdown after a crash, for instance),
the list says so in a box, once. Closing the window, or quitting
with Q, does not bring the list back. Running a program from a session already in progress asks first, since that session is lost.

| Key | Action |
|---|---|
| **Enter** | Run the entry |
| **F** | Choose another folder (kept with **S**, as `launch-dir`) |
| **E** | Edit the profile of a game |
| **N** | New game: choose its program in a file browser; its folder is the subfolder of the listed folder that holds it, and its profile is created there |
| **X** | Leave the profile being edited |

## Editing a profile

**E** (or **N**) turns the tabs into the editor of that profile: Machine, Sound, Video, Media and the
others then show the settings of the profile instead of those of the session, with the same lists and
checks. **S** saves the profile (`bare86.conf` of the game: comments and the options the interface does
not handle are kept, and the lines changed are the only ones written), **A** runs it with its current
settings (*Save+run* also saves), **X** goes back to the session (asks if changes are not saved).

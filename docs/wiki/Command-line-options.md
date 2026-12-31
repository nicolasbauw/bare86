# Command-line options

The same options, grouped by tab of the window interface and with the values they accept, are listed in [Options by tab](Options-by-tab).

**Program and drives**

| Option | Effect |
|---|---|
| `--config FILE` | Configuration file to read instead of `./bare86.conf` or `~/.config/bare86/bare86.conf`, see [Configuration file](Configuration-and-profiles#configuration-file) |
| `--no-profile` | Ignore the profile of a known program, see [Program profiles](Configuration-and-profiles#program-profiles) |
| `--mount DIR` | Host directory mounted as C: (default: the program's directory, or the current directory for the shell) |
| `--mount-parent` | Mount the parent of the program's directory as C:, for a program in `bin/` whose data are in `../data` (the program still starts in its own folder). Has no effect with `--mount`. |
| `--fda IMG`, `--fdb IMG` | Floppy image for A: or B:. Repeat `--fda` for a set of floppies, swapped with Ctrl+Alt+D or the menu |
| `--hda IMG` | Hard disk image for C: (written in place: work on a copy) |
| `--cdrom IMG` | CD image (`.iso`, or `.cue` with its `.bin` files and audio tracks), see [CD-ROM](CD-ROM) |
| `--boot` | Boot from the disk images (A: if present, else C:) instead of the built-in DOS |
| `--net` | NE2000 network card with user-mode NAT, see [Network](Network) |
| `--net-fwd tcp:HOST:GUEST` | Forward a host port (on 127.0.0.1) to the guest; also `udp:`; implies `--net`; repeatable |

**Machine**

| Option | Effect |
|---|---|
| `--mem MB` | Total memory in MB (default 64, as a late-1990s PC; demos of 1997–1999 need 32 or more) |
| `--ems MB` | EMS memory in MB, in addition (default 4, 0 to 32) |
| `--ddraw MODE` | DirectDraw of Win32 programs under Bare86's HX: `hx` (HX's, 2D), `wine` (wine9x's, which also gives Direct3D 1 to 7) or `auto` (default: wine9x when the program asks for Direct3D 1–7, seen in its file or asked at run time; in the latter case Bare86 restarts it once with wine9x and remembers the choice in `~/.local/share/bare86/ddraw-wine.txt`); `ddraw = wine` in a profile |
| `--dpmi` | Load a DPMI host (HDPMI32, from HX) resident before the program, for programs that need one (the 4k intro Void 3); HX is downloaded on first use; `dpmi = on` in a profile |
| `--no-dpmi` | No DPMI host (undoes `--dpmi` of a profile) |
| `--shot-every S` | With `--shot F.png`: also `F-SSSS.png` every S seconds (seconds since the start), rendered at the same safe moments as `--video`; for unattended surveys (`tools/survey.py`) |
| `--mips N` | Throttle to N million instructions per second (default, and 0: full speed; many period programs, demos especially, need a limit, 200 being a good start); needs `kernel.perf_event_paranoid` at 1 or less, see [Requirements](Requirements) |
| `--vbe1` | VESA 1.2 card: banked windows only, no linear framebuffer |
| `--vbe3` | VESA 3.0 card (default 2.0), for programs that require it |
| `--set NAME=VALUE` | Environment variable for the built-in DOS (repeatable; in a profile, one `set = NAME=VALUE` line each), e.g. `DPMILDR=16` for Heretic II under HX |
| `--sb 16\|pro2\|pro1\|ess` | Sound card: Sound Blaster 16 (default), Sound Blaster Pro 2 (`pro` too: DSP 3.02, OPL3), Pro 1 (two OPL2 chips), or ESS AudioDrive ES1688 (Sound Blaster Pro compatible, ESS identification, ESFM FM: the aggressive, saturated FM sound of many cheap mid-90s PCs); the Creative Pro models filter their output like the real cards |
| `--gus` | Gravis UltraSound (GF1) at 240h, DMA 3, IRQ 7, instead of the Sound Blaster (no `BLASTER`, no DSP/FM ports); `gus = on` in a profile |
| `--also-sb` | With `--gus`: keep the Sound Blaster too (the mixed setup of the survey and of `data/profiles.txt`) |
| `--gus-base HEX` | GUS port base (default 240; 220 for programs that hard-code it); implies `--gus`; on a shared port (220h, 226h, 228h–22Bh) the GUS wins over the Sound Blaster/FM |
| `--no-gus` | No Gravis UltraSound (undoes `--gus` of a profile) |
| `--opl opl2\|dualopl2\|opl3\|cqm\|esfm` | FM chip, instead of the card's own: OPL2 (YM3812, AdLib and Sound Blaster 1.x/2.0), two OPL2, OPL3 (YMF262), Creative's CQM (Sound Blaster 16 Vibra and AWE64, with its metallic sound) or ESS's ESFM (AudioDrive cards); the last two are OPL3-compatible clones found on many cheap cards |
| `--midi opl3\|off` | General MIDI music played on OPL3 FM chips (default), or not played |
| `--midi-bank N` | FM instrument bank (default 58, the Windows 9x FM synthesizer; 14 is the bank of Doom); `--midi-bank list` prints them |
| `--midi-out F.mid` | Record the MIDI music sent to the MPU-401 to a standard MIDI file (valid at any time, even if the session stops abruptly) |

**Display and sound**

| Option | Effect |
|---|---|
| `--window` | SDL3 window, with sound |
| `--window-auto` | Window shown at the first graphics mode (VGA, VESA, Glide, OpenGL) or at the first text screen the program draws itself (menus, setup screens); until then, and for programs that only print, the terminal |
| `--fullscreen` | Window, full screen from the start |
| `--menu-key L` | Letter of the menu shortcut, Ctrl+Alt+L (default M) |
| `--launcher [DIR]` | Window opened on the Launch tab, which lists DIR (default: the current directory): game profiles, zipped demos, programs; see [The Launch tab](Launch-tab) |
| `--launch-dir DIR` | Folder the Launch tab lists (also set in the window, on the Media tab) |
| `--ui-script S` | Drive the window interface from a script (`S`, or `@FILE`) with no window and no machine, for tests and automation, see [Driving the interface by script](The-window-interface#driving-the-interface-by-script) |
| `--doc-options` | Print the options by interface tab, as Markdown (this wiki's [Options by tab](Options-by-tab) is generated that way) |
| `--install-runtime` | Download HX DOS Extender and the other Windows runtime files now (otherwise done at the first Win32 program) and [DOS/4GW](DOS-extenders#dos4gw) (only done by this option), then print their directories |
| `--binfmt` | Print the rules that let Linux run DOS and Win32 programs directly, see [Running programs directly](Running-programs-directly) |
| `--font F.psf` | PSF font for text mode (default: the built-in Terminus 8×16) |
| `--term` | Show the text screen live in the terminal |
| `--screen` | Print the text screen when the program ends |
| `--shot F.png` | Screenshot when the program ends |
| `--wav F.wav` | Record the sound to a file (without a window) |
| `--video F.mkv` | Record the screen and the sound through `ffmpeg`. By default 70 frames per second at 640×480 (to compare with a reference with `tools/compare.py`); the options below choose a size and a quality for videos to publish |
| `--video-profile P` | `debug` (default, 640×480, the fastest x264), `standard` (1440×1080), `youtube-1080`, `youtube-1440` (1920×1440), `youtube-4k` (2880×2160, the 4:3 size that YouTube sorts as 2160p), or `lossless` (FFV1 and FLAC). Key frame every 2 s, BT.709 colours, AAC audio for the publishing profiles |
| `--video-fps N` | `70` (default: the speed of the VGA 320×200 modes), `60` or `30` |
| `--video-encoder E` | `software` (default: x264) or `hardware` (the graphics card, H.264 by VAAPI; x264 if it cannot encode, and the lossless profile always uses FFV1). At 4K it matches x264 `fast` in size and quality; at 1080 the files are about 30 % bigger. The processor is spared, which keeps the emulated machine's timer interrupts on time |
| `--video-scale S` | `sharp` (default: whole pixels, neighbour enlargement) or `smooth` (bicubic) |

**Scripting and diagnostics**

| Option | Effect |
|---|---|
| `--keys SCRIPT` | Scripted keyboard, then end of the session, see [Scripted and windowless sessions](Scripted-sessions) |
| `--limit S` | Stop after S seconds and print the registers, the code at CS:IP and the screen |
| `--stats` | Machine counters at the end (VM exits, emulated video memory accesses, I/O ports…) |
| `--debug` | Debugger: registers, memory, single step |
| `--trace-int` | Log the interrupts serviced by the host |
| `--trace-io` | Report I/O ports with no device |
| `--no-jit` | No dynamic translator (by default it takes over, when the statistics show a gain, the 32-bit protected-mode code of games that lose time on planar VGA, such as Doom); `jit = off` in a profile |
| `--no-realtime` | Keep the emulated CPU at normal priority. By default Bare86 asks for real-time priority and silently goes without it if not allowed, see [Timing precision (optional)](Requirements#timing-precision-optional); `realtime = off` in a profile |
| `--no-pit-yield` | Do not give time back to the host during runs of reads of the timer counter (port 40h): for programs that use it as a random source rather than as a delay, whose precalculation then takes far too long (UTOPIC, AA_PCODE); `no-pit-yield = on` in a profile |
| `--no-glsl` | OpenGL of Win32 programs: do not offer GLSL (shader objects); Direct3D through wine9x then uses ARB programs and the fixed-function pipeline instead of its GLSL one (`--glsl`: the default); `glsl = off` in a profile |
| `--jit` | Dynamic translator always engaged, whatever the statistics (measurements) |
| `--no-interp` | No interpreter bursts: one VM exit per emulated video memory access (to measure what the interpreter brings) |
| `-h`, `--help` | Print the options |
| `-V`, `--version` | Print the version and exit |

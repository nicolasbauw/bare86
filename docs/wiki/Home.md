# Bare86 wiki

Bare86 runs DOS programs on Linux at native speed, inside a minimal virtual machine set up with KVM. It is for
people who run old games and demos, and who have read this far. The short version is in the
[README](https://github.com/nicolasbauw/bare86#readme); this wiki has the rest.

## First steps

- [Getting started](Getting-started): install a release, run Doom, boot FreeDOS
- [Requirements](Requirements) and [Building from source](Building)
- [Troubleshooting](Troubleshooting)

## Using Bare86

- [The window interface](The-window-interface): Ctrl+Alt+M, the tabs, applying and saving settings
- [The Launch tab](Launch-tab): games, zipped demos and programs of a folder
- [Options by tab](Options-by-tab) and [Command-line options](Command-line-options)
- [Configuration file and program profiles](Configuration-and-profiles)
- [Game music: FM or General MIDI](Game-music)
- [Running programs directly](Running-programs-directly) (`./GAME.EXE`)
- [The built-in DOS](Built-in-DOS), [DOS extenders](DOS-extenders), [Booting a real DOS](Booting-a-real-DOS)
- [Windows programs](Windows-programs): HX and wine9x, what each does, what to do when a program fails
- [CD-ROM](CD-ROM) and [Network](Network)
- [Scripted and windowless sessions](Scripted-sessions)

## About

- [Features](Features)
- [Status and limits](Status-and-limits)
- [Why VM exits?](Why-VM-exits): how the guest talks to the emulated PC, and what a memory mapping cannot do
- [The dynamic translator](Dynamic-translator): what "JIT" means here, and what it replaces
- [Developer corner](Developer-corner): writing DOS programs for Bare86

Bare86 is free software (GNU GPL 3 or later).

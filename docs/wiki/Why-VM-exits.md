# Why Bare86 needs VM exits

*For the curious: why the guest sometimes has to stop and hand over to the host, and why memory mappings cannot do everything.*

Bare86 does not emulate the processor. The DOS program's own instructions run on your CPU, inside a KVM virtual machine, at full speed. What the virtual machine lacks is the rest of a 1990s PC: the video card, the timer, the interrupt controller, the sound cards. Those are software in Bare86. Every time the program talks to one of them, the guest stops, Bare86 takes over, and the guest resumes. That round trip is a **VM exit**.

## What the memory mapping does, and does not do

A virtual machine's memory management (the host's MMU, through KVM) can map a range of guest addresses onto ordinary host memory. A program then reads and writes it at native speed and nothing leaves the guest. Bare86 does this for everything that behaves like plain memory: conventional and extended memory, EMS pages, the text screen, mode 13h, and the linear framebuffer of VESA modes. A demo that draws in a VESA linear mode causes no exit for its pixels at all (a typical run reports `mmio_exits: 0`).

A mapping can only store and return bytes. It cannot **do** anything when a byte is written or read. That is the whole limit, and two things need more.

## 1. I/O ports cannot be mapped

The `IN` and `OUT` instructions address a separate space of ports (3DAh for the video status, 40h–43h for the timer, 20h for the interrupt controller, 240h and up for a sound card…). It is not memory, so there is nothing to map: on x86, a port access that is not passed through to real hardware always stops the guest.

And the answer has to be computed. Reading port 3DAh must report "vertical retrace in progress" at the right moment; the timer's counter must count down in real time; writing a sound card register must start a note. A piece of RAM would answer the same thing every time. Demos lean heavily on this: one that waits for the retrace by reading 3DAh in a loop makes tens of thousands of exits per second. Bare86 trims the cost where it can (it puts the guest to sleep when a loop is only waiting, queues writes that need no answer, replays bursts of port accesses in one go), but a read that must return the current time cannot be avoided.

## 2. Some memory writes have side effects

Video memory in the 16-colour and "mode X" VGA modes is split into four planes behind one 64 KB window. A write goes through latches, bit masks and logical operations that depend on registers the program set earlier. No fixed mapping reproduces that, so such accesses stop the guest. Bare86 keeps them cheap in three ways: it maps the window onto a single plane when the program writes one plane at a time, it runs short bursts of the program in a small x86 interpreter on the host (one exit then covers hundreds of accesses), and for code that keeps hammering the card it translates the program's loops on the fly (the [dynamic translator](Dynamic-translator)).

The same logic explains the other exits: the BIOS and DOS services are run by the host, and interrupts must be injected by the host at the moment the emulated timer or card raises them.

## What it costs

A round trip is about 4 to 5 µs, most of it the kernel and KVM themselves, which Bare86 cannot shorten. A program that touches a device a few thousand times per second never notices. One that touches it millions of times does, and that is where the interpreter, the translator and the sleeps on busy waits earn their keep.

## Why this matters for `--mips`

The speed limit counts the instructions the guest executes. A program that draws straight into a linear framebuffer costs few counted instructions (and no exits), so its frame rate stays high even at a low setting. Programs whose animation advances by one step per frame then run too fast on a fast machine, as they do in other emulators (see [Status and limits](Status-and-limits) and the profiles in [Configuration and profiles](Configuration-and-profiles)).

More detail, with measurements: [docs/PERFORMANCE.md](https://github.com/nicolasbauw/bare86/blob/master/docs/PERFORMANCE.md) in the repository.

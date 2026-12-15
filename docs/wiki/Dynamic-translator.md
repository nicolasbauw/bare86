# What the dynamic translator is

*For the curious: what "JIT" means in Bare86, what it replaces, and what it does not do.*

## The short version

Most of a DOS game runs natively under KVM, with no translation at all. The **dynamic translator** (`--jit`, on by default in "auto" mode) is a second, separate mechanism for one kind of code: loops that keep touching the video card in a way that would otherwise cost a [VM exit](Why-VM-exits) per access. It translates that code, block by block, from 32-bit x86 to x86-64 and runs it in Bare86's own process instead of inside the virtual machine.

It is a real dynamic binary translator, but a simple one: the game and the host speak the same family of instruction sets, so most of the work is **re-encoding**, not translating.

## What it replaces

Before it, an access that cannot be mapped (a planar VGA write with its latches and masks, a burst of port writes) was handled by a small x86 **interpreter** in the host. The interpreter reads one guest instruction at a time and carries it out: about 30 ns per instruction. A game whose rendering loops execute millions of instructions per second spends most of its time there.

The translator takes over the same code and runs it as host machine code, at close to native speed. Doom's `timedemo demo1` goes from about 105 to about 1,000 frames per second.

So the picture is not "interpreted code gets recompiled to native". Both the interpreter and the translator take x86 guest code in; the translator just produces something the host processor runs directly, instead of something that Bare86's own code steps through.

## How a block is translated

Each basic block of the game is decoded and re-encoded for x86-64 almost unchanged:

- the guest's registers live in host registers;
- the flags are computed by the host processor itself;
- a memory operand becomes the same instruction on `[base + guest address]`;
- blocks are chained: once the next block is translated, the current one jumps straight to it; indirect jumps and returns go through a lookup table;
- `rep movs` (Doom's `memcpy`) runs as the host's own string instruction.

**Memory without checks.** Translated code reaches guest memory through a second mapping of it, in which the video window, the BIOS ROM and the pages holding translated code are protected. A normal access costs nothing extra. An access that faults (video memory, self-modifying code) is caught, done by the interpreter, and that instruction is translated with explicit checks from then on. Planar video writes go to per-plane views, so a plane switch is only a change of base address, with no VM exit.

## When it takes over

In "auto" mode a policy looks at the machine's counters every 250 ms and estimates the time lost to exits and interpreted instructions. Above about 5 %, the translator takes over the video work. Once engaged it checks that it helps, and retreats (for a time that doubles after each failure) if most of what it runs goes back to the interpreter. It also hands control back to native execution after 8,192 instructions without video activity, because native code is faster when the card is not involved.

Games that do not need it (mode 13h, VESA linear modes, Quake) never see it. This is also why Doom's frame rate varies by about 15 % from run to run: it depends on the moment the translator engages.

## What it does not do

- It only serves 32-bit protected-mode code without paging, whose segments have a 4 GB limit: flat (DOS/4GW, DOS/32A, PMODE/W) or sharing a common base (Tran's PMODE).
- 16-bit and real-mode code, rare instructions, segment loads and faults stay with the interpreter.
- Windows programs under HX never use it (their DPMI host turns paging on).
- It does not optimize or reorder anything. It is a translator, not a compiler.

## Options

`--no-jit` (or `jit = off` in a profile) turns it off, which is the first thing to try if a program misbehaves where it did not before; `--jit` keeps it always engaged, for measurements. See [Command-line options](Command-line-options) and [Status and limits](Status-and-limits).

More detail, with measurements: [docs/PERFORMANCE.md](https://github.com/nicolasbauw/bare86/blob/master/docs/PERFORMANCE.md) in the repository.

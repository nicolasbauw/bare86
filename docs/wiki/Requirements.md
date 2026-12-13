# Requirements

- Linux on x86-64, with KVM: the processor's virtualization (Intel VT-x or
  AMD-V) enabled in the firmware, and `/dev/kvm` accessible to your user
  (usually through the `kvm` group).
- To build: a recent stable Rust toolchain (edition 2024), a C compiler,
  GNU binutils (`as`, `ld`, `objcopy`, which assemble the BIOS ROM),
  `pkg-config`, and the SDL3 and libslirp development files.

On Arch Linux:

```sh
sudo pacman -S rust base-devel sdl3 libslirp
```

`xorriso` is optional: some tests use it to build CD images, and are skipped
without it.

- Speed limits (`--mips`, Ctrl+Alt+− and Ctrl+Alt++) count the guest's
  instructions with a hardware performance counter, which recent kernels
  restrict (`kernel.perf_event_paranoid` defaults to 2). Allow it once with
  `sudo sysctl kernel.perf_event_paranoid=1`, or for good with a file
  `/etc/sysctl.d/99-bare86.conf` holding `kernel.perf_event_paranoid = 1`.
  Without it, Bare86 says so and runs at full speed.

### Timing precision (optional)

Bare86 runs fine without any system setting. If your user may use real-time
priority, Bare86 uses it for the emulated CPU, so that other programs cannot
delay its timer interrupts. Without it, a few demos timed to the screen
refresh (e.g. Second Reality's city) can drift by about 1 %; games are not
affected.

Most desktops already allow it through rtkit, the service that gives
real-time priority to PipeWire and PulseAudio (installed by default on
Ubuntu and Fedora, for instance): Bare86 asks it when it cannot raise the
priority itself, and nothing needs to be done. Otherwise: on Arch, install
`realtime-privileges` and join the `realtime` group (or install `rtkit`); on
other distributions, add a `rtprio` limit in `/etc/security/limits.d/`. Log
out and back in afterwards. No special kernel is needed.

// SPDX-License-Identifier: GPL-3.0-or-later
//! Émulateur DOS : le code DOS s'exécute nativement sous KVM ; BIOS, DOS et
//! matériel PC sont fournis par l'hôte.

mod audio;
mod backend;
mod bench;
mod binfmt;
mod bios;
mod cdrom;
mod config;
mod crtdll;
mod debug;
mod disk;
mod dma;
mod dos;
mod ems;
mod font;
mod gameport;
mod glide;
mod gus;
mod vcodec;
mod video;
mod hle;
mod host;
mod ide;
mod iso9660;
mod jit;
mod audiocheck;
mod interp;
mod io;
mod kbc;
mod keyboard;
mod kvm;
mod library;
mod machine;
mod mem;
mod menu;
mod options;
mod mouse;
mod midisynth;
mod mpu401;
mod opengl;
mod ne2000;
mod net;
mod opl;
mod pic;
mod profiles;
mod pit;
mod render;
mod realtime;
mod rtc;
mod runtime;
mod settings;
mod sb16;
mod sdl;
mod term;
mod throttle;
mod tui;
mod ui;
mod uidrive;
mod timer;
mod vga;
mod xms;
#[cfg(test)]
mod tests;

use std::process::ExitCode;

use host::Host;
use machine::{Config, Pc};

const USAGE: &str = "\
usage: bare86 [options] [program [arguments…]]
  without a program: built-in shell on drive C:
  --config FILE             configuration file (default: ./bare86.conf, then
                            ~/.config/bare86/bare86.conf); one \"option = value\"
                            per line, as on the command line, which takes
                            precedence; \"program = …\" and \"args = …\" give the
                            program to run
  --no-profile              ignore the profile of the program: a program Bare86
                            knows (by a fingerprint of its executable: demos
                            tried with it) gets the settings it was tried with,
                            before those of the configuration file and of the
                            command line
  --mount DIR               host directory mounted as C: (default: the
                            program's directory, or the current directory for
                            the shell)
  --mount-parent            mount the parent of the program's directory as C:
                            (a program in bin/ whose data are in ../data)
  --fda IMG                 floppy image for drive A: (also --fdb for B:);
                            repeat --fda for a set of floppies, swapped with
                            Ctrl+Alt+D
  --hda IMG                 hard disk image for drive C:
  --cdrom IMG               CD-ROM image (.iso, or .cue with BIN files and
                            audio tracks, mixed with the sound card): drive D:
                            with MSCDEX under the built-in DOS; with --boot, an
                            ATAPI drive (secondary IDE master, 170h, IRQ 15)
                            for the DOS's own CD drivers
  --boot                    boot from the disk images (A: if present, else C:)
                            instead of the built-in DOS
  --net                     NE2000 network card (port 300h, IRQ 3) with
                            user-mode NAT: guest 10.0.2.15 by DHCP, gateway
                            10.0.2.2, DNS 10.0.2.3
  --net-fwd tcp:HOST:GUEST  forward a host port (127.0.0.1) to the guest (also
                            udp:…; implies --net; repeatable)
  --sb 16|pro2|pro1|ess     sound card: Sound Blaster 16 (default), Pro 2 (also
                            pro: DSP 3.02, OPL3), Pro 1 (two OPL2 chips), or
                            ESS AudioDrive ES1688 (Sound Blaster Pro
                            compatible, ESFM FM)
  --gus                     Gravis UltraSound (240h, DMA 3, IRQ 7, ULTRASND
                            set) in addition to the Sound Blaster (--no-gus:
                            without)
  --gus-base HEX            GUS port base (default 240; 220 for programs that
                            hard-code it; implies --gus)
  --also-sb                 keep the Sound Blaster with --gus (default: --gus
                            replaces it, a PC has one sound card)
  --opl opl2|dualopl2|opl3|cqm|esfm
                            FM chip, instead of the card's own: OPL2 (YM3812,
                            AdLib and early Sound Blasters), two OPL2, OPL3,
                            Creative's CQM (Sound Blaster 16 Vibra, AWE64) or
                            ESS's ESFM (AudioDrive cards), both OPL3-compatible
  --midi opl3|off           General MIDI music (MPU-401, 330h) played on OPL3
                            FM chips (default) or not played
  --midi-bank N             FM instrument bank (default 58: Windows 9x FM
                            synth); --midi-bank list prints the banks
  --midi-out F.mid          record the MIDI music sent to the MPU-401
  --set NAME=VALUE          environment variable for the built-in DOS
                            (repeatable; in a profile, one \"set = NAME=VALUE\"
                            line each), e.g. DPMILDR=16 for some Win32 programs
                            under HX
  --ddraw MODE              DirectDraw of Win32 programs under Bare86's HX: hx
                            (2D), wine (wine9x, which also gives Direct3D 1 to
                            7) or auto (default: wine9x if the program asks for
                            Direct3D 1 to 7, seen in its file or asked at run
                            time: then it restarts, and the choice is kept in
                            ~/.local/share/bare86/ddraw-wine.txt)
  --no-glsl                 OpenGL of Win32 programs: do not offer GLSL (shader
                            objects); Direct3D through wine9x then uses ARB
                            programs and the fixed-function pipeline instead of
                            its GLSL one (--glsl: the default)
  --dpmi                    load a DPMI host (HDPMI32, from HX) resident before
                            the program, for programs that need one (Void 3);
                            HX is downloaded on first use (--no-dpmi: without)
  --dos32a                  DOS/32A for programs bound to the DOS/4GW stub,
                            even if --install-runtime installed DOS/4GW
  --mips N                  throttle to N million instructions per second
  --mem MB                  total memory in MB (default 64)
  --ems MB                  EMS memory in MB, in addition (default 4, 0 to 32;
                            0: no EMS driver)
  --no-xms                  no XMS driver (programs that ask to remove it)
  --dos-version M.mm        DOS version reported to programs (default 5.00; some
                            insist on 6.22)
  --loadfix KB              keep KB of conventional memory below programs, as DOS
                            LOADFIX does (0 to 512; default 0)
  --tsc MHZ                 rate of the counter read by RDTSC, which programs take for
                            the CPU clock (0: the host's; does not slow execution)
  --unreal                  4 GB data segments in real mode (programs that write past 64 KB)
  --trace-int               log of interrupts serviced by the host
  --trace-io                report I/O ports with no device
  --debug                   debugger (registers, memory, single step)
  --screen                  print the text screen when the program ends
  --term                    show the text screen live in the terminal
  --shot F.png              screenshot when the program ends
  --shot-every S            with --shot F.png: also F-SSSS.png every S seconds
                            (SSSS: seconds since the start), for unattended
                            surveys
  --wav F.wav               record the sound to a file (without a window)
  --video F.mkv             record the screen and the sound (needs ffmpeg); 70
                            frames per second, 640×480, for comparisons with a
                            reference (tools/compare.py), unless a profile says
                            otherwise
  --video-profile P         debug (default), standard, youtube-1080,
                            youtube-1440, youtube-4k (2880×2160) or lossless:
                            size, codec and quality
  --video-fps N             70 (default, the speed of VGA 320×200), 60 or 30
  --video-scale S           sharp (default: whole pixels) or smooth (bicubic)
  --video-encoder E         software (default: x264) or hardware (the graphics
                            card, H.264 by VAAPI; x264 if it cannot encode)
  --window                  SDL3 window (vCPU on its own thread)
  --window-auto             window shown at the first graphics mode (VGA, VESA,
                            Glide, OpenGL) or at the first text screen the
                            program draws itself (menus, setup screens); until
                            then, and for programs that only print, the
                            terminal
  --fullscreen              window, full screen from the start
  --stats                   machine counters at the end (exits, emulated VRAM…)
  --vbe1                    VESA 1.2 card: banked windows only, no linear
                            framebuffer
  --vbe3                    VESA 3.0 card (default 2.0), for programs that
                            require it
  --vram MB                 video memory the VESA BIOS reports (2 to 16; default 16),
                            for programs that overflow with a large card
  --truecolor 24|32|24-only
                            bits per pixel of the VESA 1.2 true-colour modes
                            10Fh, 112h, 115h and 118h: 24 (packed, default) or
                            32 (as on S3 and Matrox PCI cards); 24-only: no
                            32-bit mode at all, like many 1996-1998 cards
  --no-jit                  no dynamic translator (by default it takes over the
                            32-bit protected-mode code of programs that lose
                            time on VGA, such as Doom, when the statistics show
                            a gain)
  --jit                     dynamic translator always on (measurements)
  --no-pit-yield            do not give time back to the host during runs of
                            reads of the timer counter (port 40h): for programs
                            that use it as a random source, not as a delay
                            (UTOPIC)
  --no-realtime             keep the emulated CPU at normal priority. By
                            default Bare86 asks for real-time priority and
                            silently goes without it if not allowed; it only
                            matters for demos timed to the screen refresh,
                            which can drift by about 1 % on a busy desktop
                            (--realtime: the default).
  --no-interp               no interpreter bursts: one VM exit per emulated
                            VRAM access (to measure what the interpreter
                            brings)
  --limit S                 stop after S seconds, with registers and code at
                            CS:IP
  window keys:              Ctrl+Alt+M menu (floppy and CD change, speed, full
                            screen, screenshot, shortcuts), Alt+Enter or
                            Ctrl+Alt+F full screen, Ctrl+Alt+S screenshot,
                            Ctrl+Alt+G (or middle button) releases the mouse,
                            Ctrl+Alt+D next floppy in A:, Ctrl+Alt+- slower,
                            Ctrl+Alt++ faster
  --menu-key L              letter of the menu shortcut (Ctrl+Alt+L, default M)
  --doc-options             print the options by interface tab, as Markdown
                            (wiki)
  --ui-script S             drive the window interface from a script (S, or
                            @FILE), with no window and no machine: keys (up
                            enter a ...), tab:NAME, row:LABEL, text:abc, dump,
                            png:FILE, expect:TEXT; see src/uidrive.rs. For
                            tests and automation
  --launcher [DIR]          window opened on the Launch tab, listing DIR
                            (default: the current directory): game profiles
                            (subfolders with a bare86.conf), zipped demos,
                            programs; Enter runs one
  --launch-dir DIR          folder the Launch tab lists (also set in the
                            window)
  --back-to DIR             when the program ends by itself, reopen the Launch
                            tab of DIR
  --launch-note T           (internal) text shown when the Launch tab reopens
                            after an error (set by the Launch tab)
  --binfmt                  print the binfmt_misc rules that let Linux run DOS
                            and Win32 programs directly (./GAME.EXE), and how
                            to install them; such a program gets its
                            bare86.conf (next to it, or a parent's profile that
                            mounts it) and a window
  --install-runtime         download HX DOS Extender and the other Windows
                            runtime files now (normally done at the first Win32
                            program) and DOS/4GW (only done by this option),
                            then print their directories
  --keyboard L              keyboard layout of the DOS: auto (the host's,
                            default), us, fr, de, uk, es or it
  --font F.psf              PSF font for text mode (default: built-in Terminus
                            8×16)
  --key-hold MS             how long scripted and window keys stay down at least
                            (1 to 2000; default 40)
  --keys SCRIPT             scripted keyboard instead of the terminal, then end
                            of session: text, {enter} {esc} {tab} {f1} {up}
                            {alt+f} {ctrl+c}… {wait:MS} pause, {speed:MIPS} or
                            {speed:max} speed change, {disk} next floppy in A:,
                            {fda:IMG} {cd:IMG} {cd:} change floppy or CD
                            (empty: eject), {until:TEXT} wait for TEXT on the
                            text screen, {mouse:DX,DY,BUTTONS} mouse motion,
                            {record:F.mkv} {record-stop} start or stop a video
                            recording
  --bench | --throttle | --remap
                            step 0 measurement benches";

fn main() -> ExitCode {
    // Priorité temps réel d'office pour le programme (pas pour les tests).
    let mut cfg = Config { realtime: true, ..Config::default() };
    let mut debug = false;
    let mut screen = false;
    let mut term = false;
    let mut shot: Option<String> = None;
    let mut window = false;
    // `--window` explicite : fenêtre montrée d'emblée, même avec `--window-auto`.
    let mut window_now = false;
    let mut wav: Option<String> = None;
    let mut ui_script: Option<String> = None;
    let mut back_to: Option<String> = None;
    let mut launch_note: Option<String> = None;
    let mut video: Option<String> = None;
    let mut video_profile = video::Profile::Debug;
    let mut video_fps = 70u32;
    let mut video_smooth = false;
    let mut video_hardware = false;
    let mut stats = false;
    // `None` : HDPMI d'office pour un exécutable DJGPP sans CWSDPMI.EXE à côté (`is_djgpp`).
    let mut dpmi: Option<bool> = None;
    let mut shot_every: Option<f64> = None;
    let mut font: Option<std::path::PathBuf> = None;
    let mut keyboard_layout: Option<String> = None;
    let mut keys = None;
    let mut program = None;
    let mut mem_given = false;
    let mut mount: Option<std::path::PathBuf> = None;
    let mut mount_parent = false;
    let mut tail = Vec::new();
    // Arguments du programme, un à un (traduction des chemins Linux).
    let mut program_args: Vec<String> = Vec::new();
    // Lancé par binfmt_misc : arguments à la façon de Linux.
    let mut host_paths = false;
    let mut fullscreen = false;
    let mut boot = false;
    let mut menu_letter = 'M';
    // Puce FM : celle de la carte (`--sb`), sauf choix explicite (`--opl`).
    let mut card_opl = opl::OplModel::Opl3;
    let mut opl_choice: Option<opl::OplModel> = None;
    let mut cli: Vec<String> = std::env::args().skip(1).collect();
    // Lancé par binfmt_misc (`./JEU.EXE`) : profil du programme, fenêtre.
    if let Some(program) = binfmt::invoked(&cli) {
        host_paths = true;
        let head = std::fs::read(&program).map(|b| b[..b.len().min(4096)].to_vec()).unwrap_or_default();
        if binfmt::is_dotnet(&head) {
            let Some(mono) = binfmt::dotnet_target() else {
                eprintln!("{}: .NET program, and Mono is not installed", program.display());
                return ExitCode::from(126);
            };
            use std::os::unix::process::CommandExt;
            let e = std::process::Command::new(mono).args(&cli).exec();
            eprintln!("mono: {e}");
            return ExitCode::from(126);
        }
        let mut options = Vec::new();
        if let Some(conf) = binfmt::profile_for(&program) {
            if cli.len() == 1 {
                cli.extend(binfmt::profile_args(&conf, &program));
            }
            options.extend(["--config".to_string(), conf.to_string_lossy().into_owned()]);
        }
        if binfmt::wants_window() && !cli.iter().any(|a| a == "--term") {
            options.push("--window-auto".into());
        }
        cli.splice(0..0, options);
    }
    // `--launcher [DIR]` : fenêtre ouverte sur l'onglet Launch, qui liste DIR.
    let mut open_launch = false;
    if let Some(i) = cli.iter().position(|a| a == "--launcher") {
        let dir = cli.get(i + 1).filter(|n| !n.starts_with("--")).cloned();
        cli.drain(i..i + 1 + usize::from(dir.is_some()));
        cli.push("--window".to_string());
        open_launch = true;
        if let Some(d) = dir {
            cli.extend(["--launch-dir".to_string(), d]);
        }
    }
    let conf = match config::load(&cli) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("configuration: {e}");
            return ExitCode::from(2);
        }
    };
    // Options du fichier d'abord : la ligne de commande l'emporte.
    let skip_config = cli.iter().position(|a| a == "--config").map(|i| [i, i + 1]);
    let cli_args: Vec<String> = cli.iter().enumerate().filter(|(i, _)| !skip_config.is_some_and(|s| s.contains(i))).map(|(_, a)| a.clone()).collect();
    // Profil de l'exécutable (reconnu à son empreinte) : ses options passent en premier, le fichier et la ligne de
    // commande l'emportent.
    let profile = if cli_args.iter().any(|a| a == "--no-profile") {
        None
    } else {
        let all: Vec<String> = conf.options.iter().chain(&cli_args).cloned().collect();
        profiles::program_in(&all)
            .or_else(|| conf.program.clone().map(|p| (p, conf.args.is_some())))
            .and_then(|(prog, has_args)| profiles::lookup(std::path::Path::new(&prog)).map(|p| (has_args, p)))
    };
    if let Some((_, p)) = &profile {
        let run = p.run.as_ref().map(|r| format!(" | {}", r.join(" "))).unwrap_or_default();
        eprintln!("[profile] {}: {}{run}", p.name, p.options.join(" "));
    }
    let profile_options = profile.as_ref().map(|(_, p)| p.options.clone()).unwrap_or_default();
    // Les trois étages de réglages, pour l'interface en fenêtre (valeurs et origines, relance, enregistrement).
    let settings = settings::Settings::from_layers(&profile_options, &conf.options, &cli_args);
    let conf_path = conf.path.clone();
    let mut args = profile_options.into_iter().chain(conf.options.clone()).chain(cli_args);
    while let Some(a) = args.next() {
        let bench = match a.as_str() {
            "--bench" => Some(bench::run as fn() -> _),
            "--throttle" => Some(bench::run_throttle as fn() -> _),
            "--remap" => Some(bench::run_remap as fn() -> _),
            _ => None,
        };
        if let Some(bench) = bench {
            return match bench() {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            };
        }
        let mut value = |name: &str| -> Option<f64> {
            let v = args.next().and_then(|v| v.parse().ok());
            if v.is_none() {
                eprintln!("{name}: number expected");
            }
            v
        };
        match a.as_str() {
            "--mips" => match value("--mips") {
                // 0 : pleine vitesse (comme sans l'option).
                Some(v) => cfg.mips = (v > 0.0).then_some(v),
                None => return ExitCode::from(2),
            },
            "--mem" => match value("--mem") {
                Some(v) if v >= 2.0 => {
                    cfg.extended_kb = (v as usize - 1) * 1024;
                    mem_given = true;
                }
                _ => return ExitCode::from(2),
            },
            "--ems" => match value("--ems") {
                Some(v) if (0.0..=32.0).contains(&v) => cfg.ems_kb = (v * 1024.0) as usize,
                _ => return ExitCode::from(2),
            },
            "--dos-version" => match args.next().and_then(|v| crate::dos::parse_version(&v)) {
                Some(v) => crate::dos::set_version(v),
                None => return ExitCode::from(2),
            },
            "--loadfix" => match value("--loadfix") {
                Some(v) if (0.0..=512.0).contains(&v) => crate::dos::set_loadfix(v as u16),
                _ => return ExitCode::from(2),
            },
            "--tsc" => match value("--tsc") {
                // 0 : la fréquence de l'hôte (comme sans l'option).
                Some(v) if v == 0.0 || (10.0..=10_000.0).contains(&v) => cfg.tsc_mhz = (v > 0.0).then_some(v as u32),
                _ => return ExitCode::from(2),
            },
            "--key-hold" => match value("--key-hold") {
                Some(v) if (1.0..=2000.0).contains(&v) => cfg.key_hold = std::time::Duration::from_millis(v as u64),
                _ => return ExitCode::from(2),
            },
            "--trace-int" => cfg.trace_int = true,
            "--shot-every" => match value("--shot-every") {
                Some(v) if v > 0.0 => shot_every = Some(v),
                _ => return ExitCode::from(2),
            },
            "--limit" => match value("--limit") {
                Some(v) if v > 0.0 => cfg.limit = Some(std::time::Duration::from_secs_f64(v)),
                _ => return ExitCode::from(2),
            },
            "--trace-io" => cfg.trace_io = true,
            "--fda" | "--fdb" | "--hda" => match args.next() {
                Some(p) => {
                    let list = &mut cfg.disks[match a.as_str() { "--fda" => 0, "--fdb" => 1, _ => 2 }];
                    // Seule A: accepte plusieurs images ; ailleurs, la dernière l'emporte.
                    if a != "--fda" {
                        list.clear();
                    }
                    list.push(p.into());
                }
                None => {
                    eprintln!("{a}: image expected");
                    return ExitCode::from(2);
                }
            },
            "--boot" => boot = true,
            "--gus" => cfg.gus = true,
            "--no-gus" => cfg.gus = false,
            "--also-sb" => cfg.also_sb = true,
            "--gus-base" => {
                // Base en hexadécimal (220, 240, 260…), implique --gus.
                let base = args.next().and_then(|v| u16::from_str_radix(v.trim_start_matches("0x"), 16).ok());
                match base {
                    Some(b) if (0x200..=0x3F0).contains(&b) && b % 0x10 == 0 => (cfg.gus, cfg.gus_base) = (true, b),
                    _ => {
                        eprintln!("--gus-base: hexadecimal base 200..3F0 in steps of 10 (e.g. 220)");
                        return ExitCode::from(2);
                    }
                }
            }
            "--no-profile" => {}
            "--sb" => match args.next().as_deref() {
                // SB Pro 2 (OPL3), SB Pro 1 (deux OPL2), SB16 (OPL3).
                Some("pro" | "pro2") => (cfg.sb_pro, cfg.sb_ess, card_opl) = (true, false, opl::OplModel::Opl3),
                Some("pro1") => (cfg.sb_pro, cfg.sb_ess, card_opl) = (true, false, opl::OplModel::DualOpl2),
                Some("16") => (cfg.sb_pro, cfg.sb_ess, card_opl) = (false, false, opl::OplModel::Opl3),
                Some("ess") => (cfg.sb_pro, cfg.sb_ess, card_opl) = (false, true, opl::OplModel::Esfm),
                _ => {
                    eprintln!("--sb: 16, pro2 (or pro), pro1 or ess expected");
                    return ExitCode::from(2);
                }
            },
            "--opl" => match args.next().map(|m| m.parse::<opl::OplModel>()) {
                Some(Ok(m)) => opl_choice = Some(m),
                Some(Err(e)) => {
                    eprintln!("--opl: {e}");
                    return ExitCode::from(2);
                }
                None => {
                    eprintln!("--opl: opl2, dualopl2, opl3, cqm or esfm expected");
                    return ExitCode::from(2);
                }
            },
            "--midi" => match args.next().as_deref() {
                Some("opl3") => cfg.midi_bank = cfg.midi_bank.or(Some(midisynth::DEFAULT_BANK)),
                Some("off") => cfg.midi_bank = None,
                _ => {
                    eprintln!("--midi: opl3 or off expected");
                    return ExitCode::from(2);
                }
            },
            "--midi-bank" => match args.next().as_deref() {
                Some("list") => {
                    for (i, n) in midisynth::bank_names().iter().enumerate() {
                        println!("{i:3}  {n}");
                    }
                    return ExitCode::SUCCESS;
                }
                Some(n) => match n.parse() {
                    Ok(b) => cfg.midi_bank = Some(b),
                    Err(_) => {
                        eprintln!("--midi-bank: number or \"list\" expected");
                        return ExitCode::from(2);
                    }
                },
                None => {
                    eprintln!("--midi-bank: number or \"list\" expected");
                    return ExitCode::from(2);
                }
            },
            "--midi-out" => match args.next() {
                Some(p) => cfg.midi_out = Some(p.into()),
                None => {
                    eprintln!("--midi-out: file expected");
                    return ExitCode::from(2);
                }
            },
            "--menu-key" => match args.next().and_then(|k| k.chars().next()).filter(char::is_ascii_alphabetic) {
                Some(c) => menu_letter = c.to_ascii_uppercase(),
                None => {
                    eprintln!("--menu-key: letter expected");
                    return ExitCode::from(2);
                }
            },
            "--cdrom" => match args.next() {
                Some(p) => cfg.cdrom = Some(p.into()),
                None => {
                    eprintln!("--cdrom: image expected");
                    return ExitCode::from(2);
                }
            },
            "--net" => {
                cfg.net.get_or_insert_with(Vec::new);
            }
            "--net-fwd" => match args.next().map(|f| f.parse::<net::Forward>()) {
                Some(Ok(f)) => cfg.net.get_or_insert_with(Vec::new).push(f),
                Some(Err(e)) => {
                    eprintln!("--net-fwd: {e}");
                    return ExitCode::from(2);
                }
                None => {
                    eprintln!("--net-fwd: tcp:HOST:GUEST expected");
                    return ExitCode::from(2);
                }
            },
            "--set" => match args.next().as_deref().and_then(|v| v.split_once('=')) {
                Some((name, value)) if !name.trim().is_empty() => cfg.env.push((name.trim().to_ascii_uppercase(), value.to_string())),
                _ => {
                    eprintln!("--set: NAME=VALUE expected");
                    return ExitCode::from(2);
                }
            },
            "--no-interp" => cfg.interp = false,
            "--jit" => cfg.jit = crate::jit::policy::Mode::On,
            "--no-jit" => cfg.jit = crate::jit::policy::Mode::Off,
            "--no-pit-yield" => cfg.pit_yield = false,
            "--no-xms" => cfg.xms = false,
            "--unreal" => crate::dos::set_unreal(true),
            "--realtime" => cfg.realtime = true,
            "--no-realtime" => cfg.realtime = false,
            "--vbe1" => cfg.vbe2 = false,
            "--vbe3" => cfg.vbe3 = true,
            "--vram" => match value("--vram") {
                Some(v) if (2.0..=16.0).contains(&v) => cfg.vram_mb = v as u8,
                _ => return ExitCode::from(2),
            },
            "--truecolor" => match args.next().as_deref() {
                Some("24") => (cfg.truecolor32, cfg.no_vbe32) = (false, false),
                Some("32") => (cfg.truecolor32, cfg.no_vbe32) = (true, false),
                Some("24-only") => (cfg.truecolor32, cfg.no_vbe32) = (false, true),
                _ => {
                    eprintln!("--truecolor: 24, 32 or 24-only expected");
                    return ExitCode::from(2);
                }
            },
            "--debug" => debug = true,
            "--screen" => screen = true,
            "--term" => term = true,
            "--shot" => shot = args.next(),
            "--doc-options" => {
                print!("{}", options::markdown());
                return ExitCode::SUCCESS;
            }
            "--wav" => wav = args.next(),
            "--ui-script" => ui_script = args.next(),
            "--video" => video = args.next(),
            "--video-profile" => match args.next().as_deref().and_then(video::Profile::parse) {
                Some(p) => video_profile = p,
                None => {
                    eprintln!("--video-profile: {} expected", video::PROFILE_NAMES.join(", "));
                    return ExitCode::from(2);
                }
            },
            "--video-fps" => match args.next().as_deref() {
                Some(v) if video::FPS_CHOICES.contains(&v) => video_fps = v.parse().unwrap_or(70),
                _ => {
                    eprintln!("--video-fps: {} expected", video::FPS_CHOICES.join(", "));
                    return ExitCode::from(2);
                }
            },
            "--video-encoder" => match args.next().as_deref() {
                Some("software") => video_hardware = false,
                Some("hardware") => video_hardware = true,
                _ => {
                    eprintln!("--video-encoder: software or hardware expected");
                    return ExitCode::from(2);
                }
            },
            "--video-scale" => match args.next().as_deref() {
                Some("sharp") => video_smooth = false,
                Some("smooth") => video_smooth = true,
                _ => {
                    eprintln!("--video-scale: sharp or smooth expected");
                    return ExitCode::from(2);
                }
            },
            "--window" => {
                window = true;
                window_now = true;
            }
            "--window-auto" => window = true,
            "--fullscreen" => {
                window = true;
                window_now = true;
                fullscreen = true;
            }
            "--stats" => stats = true,
            "--dpmi" => dpmi = Some(true),
            "--no-dpmi" => dpmi = Some(false),
            "--dos32a" => runtime::set_prefer_dos32a(true),
            "--glsl" => crate::opengl::set_glsl(true),
            "--no-glsl" => crate::opengl::set_glsl(false),
            "--ddraw" => match args.next().as_deref() {
                Some("auto") => crate::dos::win32::set_ddraw(crate::dos::win32::Ddraw::Auto),
                Some("hx") => crate::dos::win32::set_ddraw(crate::dos::win32::Ddraw::Hx),
                Some("wine") => crate::dos::win32::set_ddraw(crate::dos::win32::Ddraw::Wine),
                _ => {
                    eprintln!("--ddraw: auto, hx or wine expected");
                    return ExitCode::from(2);
                }
            },
            "--font" => font = args.next().map(Into::into),
            "--keyboard" => match args.next() {
                Some(l) => keyboard_layout = Some(l),
                None => {
                    eprintln!("--keyboard: layout expected");
                    return ExitCode::from(2);
                }
            },
            "--keys" => match args.next().map(|k| keyboard::parse_script(&k)) {
                Some(Ok(ev)) => keys = Some(ev),
                Some(Err(e)) => {
                    eprintln!("--keys: {e}");
                    return ExitCode::from(2);
                }
                None => {
                    eprintln!("--keys: script expected");
                    return ExitCode::from(2);
                }
            },
            "--launch-dir" => {
                args.next();
            }
            "--back-to" => back_to = args.next(),
            "--launch-note" => launch_note = args.next(),
            "--mount-parent" => mount_parent = true,
            "--mount" => match args.next() {
                Some(d) => mount = Some(d.into()),
                None => {
                    eprintln!("--mount: directory expected");
                    return ExitCode::from(2);
                }
            },
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("Bare86 {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--binfmt" => {
                let exe = match std::env::current_exe() {
                    Ok(e) => e,
                    Err(e) => {
                        eprintln!("--binfmt: {e}");
                        return ExitCode::FAILURE;
                    }
                };
                print!("{}", binfmt::rules(&exe));
                eprintln!("{}", binfmt::HELP);
                return ExitCode::SUCCESS;
            }
            "--install-runtime" => {
                // L'échec de l'un n'empêche pas l'autre. `BARE86_NO_DOS4GW` : l'installateur de jeux ne veut que HX,
                // et DOS/4GW n'est téléchargé qu'à la demande de l'utilisateur.
                let mut code = ExitCode::SUCCESS;
                let dos4gw = std::env::var_os("BARE86_NO_DOS4GW").is_none().then(runtime::dos4gw_or_install);
                for result in [Some(runtime::hx_dir_or_install()), dos4gw].into_iter().flatten() {
                    match result {
                        Ok(d) => println!("{}", d.display()),
                        Err(e) => {
                            eprintln!("--install-runtime: {e}");
                            code = ExitCode::FAILURE;
                        }
                    }
                }
                return code;
            }
            _ if a.starts_with("--") => {
                eprintln!("unknown option: {a}\n{USAGE}");
                return ExitCode::from(2);
            }
            _ => {
                // Le reste de la ligne appartient au programme DOS.
                program = Some(a);
                for arg in args.by_ref() {
                    tail.push(b' ');
                    tail.extend_from_slice(arg.as_bytes());
                    program_args.push(arg);
                }
            }
        }
    }
    if program.is_none()
        && let Some(p) = conf.program
    {
        program = Some(p);
        if let Some(a) = conf.args {
            tail.push(b' ');
            tail.extend_from_slice(a.as_bytes());
        }
    }
    // DOS ignore la casse : « ibmcompo.exe » désigne IBMCOMPO.EXE (chemin de l'hôte, sensible à la casse sous Linux).
    if let Some(p) = &program
        && let Some(found) = path_ignoring_case(std::path::Path::new(p))
    {
        program = Some(found.to_string_lossy().into_owned());
    }
    // Commande du profil (extendeur, fichier de commandes, paramètres), quand le programme est lancé sans argument.
    if let Some((false, p)) = &profile
        && let Some(run) = &p.run
        && let Some(prog) = &program
        && tail.is_empty()
    {
        let dir = std::path::Path::new(prog).parent().map(std::path::Path::to_path_buf).unwrap_or_default();
        // Nom sans tenir compte de la casse (fichiers de CD en majuscules, commande en minuscules ou l'inverse).
        let found = std::fs::read_dir(if dir.as_os_str().is_empty() { std::path::Path::new(".") } else { &dir })
            .ok()
            .and_then(|d| d.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&run[0])))
            .map(|e| dir.join(e.file_name()));
        match found {
            Some(path) => {
                program = Some(path.to_string_lossy().into_owned());
                for a in &run[1..] {
                    tail.push(b' ');
                    tail.extend_from_slice(a.as_bytes());
                    program_args.push(a.clone());
                }
            }
            None => eprintln!("[profile] {}: not found next to the program", run[0]),
        }
    }
    cfg.opl = opl_choice.unwrap_or(card_opl);
    // Un programme Windows (sous HX) charge toute son image en mémoire, BSS compris : certains en réservent des dizaines de
    // Mo (madeby.exe : 32 Mo) et, à 64 Mo, finissent en triple faute dans HDPMI. Sans `--mem`, 256 Mo pour eux.
    if let Some(p) = &program
        && let Ok(image) = std::fs::read(p)
        && dos::win32::is_win32(&image)
    {
        if !mem_given {
            // Une image de plus de 100 Mo (deep2 de Dilemma : BSS de 255,6 Mo, puis des textures et des tampons de sommets par-dessus) demande
            // le double de sa taille, au plus 1 Go. La mémoire invitée n'est consommée qu'une fois touchée.
            let image_mb = dos::win32::image_size(&image).div_ceil(1 << 20);
            cfg.extended_kb = if image_mb > 100 { (255 * 1024).max((image_mb * 2).min(1024) * 1024) } else { 255 * 1024 };
        }
        // HX n'a pas de pilote GUS : le son des programmes Windows passe par la SB16 (waveOut), que `--gus` retire.
        if cfg.gus && !cfg.also_sb {
            eprintln!("warning: --gus removes the Sound Blaster, which HX needs for the sound of Windows programs (no sound); use --also-sb or drop --gus");
        }
    }
    // Arguments à traduire : ceux de la ligne de commande seulement.
    let program_args = if host_paths { Some(program_args) } else { None };
    let video = video.map(|path| video::Settings { path, profile: video_profile, fps: video_fps, smooth: video_smooth, hardware: video_hardware });
    let opts = RunOptions { cfg, program, mount, mount_parent, tail, program_args, debug, screen, shot, video, font, stats, boot, dpmi, shot_every };
    let menu = menu::State {
        floppy: opts.cfg.disks[0].first().cloned(),
        floppies: opts.cfg.disks[0].clone(),
        cd_drive: opts.cfg.cdrom.is_some(),
        cd: opts.cfg.cdrom.clone(),
        speed: opts.cfg.mips,
        fullscreen,
        menu_letter,
        message: None,
        recording: None,
    };
    // Disposition du clavier du DOS : celle de l'hôte par défaut (US avec un script de touches : résultat fixe).
    match keyboard_layout.as_deref() {
        Some("auto") | None => {
            if keys.is_none() {
                if let Some(l) = keyboard::detect() {
                    let _ = keyboard::set_layout(l);
                }
            }
        }
        Some(l) => {
            if let Err(e) = keyboard::set_layout(l) {
                eprintln!("--keyboard: {e}");
                return ExitCode::from(2);
            }
        }
    }
    // « Enregistrer » écrit dans le fichier lu, sinon dans le dossier du programme (ou le dossier courant).
    let conf_path = conf_path.unwrap_or_else(|| {
        let dir = opts.program.as_deref().and_then(|p| std::path::Path::new(p).parent()).filter(|d| !d.as_os_str().is_empty());
        dir.unwrap_or(std::path::Path::new("")).join(library::PROFILE)
    });
    let ui_ctx = ui::Context { settings, cli: cli.clone(), conf_path, open_launch, note: launch_note };
    // Interface pilotée par script : ni fenêtre ni machine.
    if let Some(script) = ui_script {
        let mut out = String::new();
        let played = uidrive::load(&script).and_then(|s| uidrive::play(&s, menu, ui_ctx, &mut out));
        print!("{out}");
        return match played {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("ui-script: {e}");
                ExitCode::from(1)
            }
        };
    }
    // Nom du programme, pour dire à la liste Launch lequel s'est arrêté sur une erreur.
    let program_name = opts.program.as_deref().map(|p| std::path::Path::new(p).file_name().map_or(p.to_string(), |n| n.to_string_lossy().into_owned()));
    let result = if window {
        let host_keys = keys;
        sdl::run("Bare86", menu, ui_ctx, !window_now, move |mut host| {
            if let Some(ev) = host_keys {
                host.input = Box::new(host::ScriptedInput(ev.into()));
            }
            launch(&opts, host)
        })
    } else {
        let mut host = match keys {
            Some(ev) => Host { input: Box::new(host::ScriptedInput(ev.into())), ..Host::headless(Box::new(host::Stdout)) },
            None => Host::terminal(),
        };
        if let Some(path) = &wav {
            host.audio = Box::new(audio::WavSink::new(path));
        }
        if term {
            host.text = Box::new(host::Discard);
            host.term = Some(term::TermScreen::new());
        }
        launch(&opts, host)
    };
    // Lancé depuis l'onglet Launch : le programme a fini de lui-même (la fenêtre n'a pas été fermée), retour à la liste.
    if let Some(dir) = back_to.filter(|_| window && !sdl::user_quit()) {
        use std::os::unix::process::CommandExt;
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            cmd.args(["--launcher", &dir]);
            if let Err(e) = &result {
                eprintln!("error: {e}");
                // La liste dit pourquoi le programme s'est arrêté.
                cmd.args(["--launch-note", &format!("{}: {e}", program_name.unwrap_or_default())]);
            }
            let e = cmd.exec();
            eprintln!("cannot reopen the Launch tab: {e}");
        }
    }
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// Ce qu'il faut pour construire et lancer la machine (sur le thread du vCPU).
struct RunOptions {
    /// `--shot-every` : période des captures (avec `--shot`).
    shot_every: Option<f64>,
    cfg: Config,
    program: Option<String>,
    mount: Option<std::path::PathBuf>,
    /// `--mount-parent` : C: est le dossier parent de celui du programme (sans effet avec `--mount`).
    mount_parent: bool,
    tail: Vec<u8>,
    /// Programme lancé depuis Linux (binfmt) : ses arguments, dont les
    /// chemins sous le lecteur C: sont traduits (`binfmt::dos_argument`).
    program_args: Option<Vec<String>>,
    debug: bool,
    screen: bool,
    /// Hôte DPMI de HX (HDPMI32) chargé en résident avant le programme (`None` : selon `is_djgpp`).
    dpmi: Option<bool>,
    shot: Option<String>,
    video: Option<video::Settings>,
    font: Option<std::path::PathBuf>,
    stats: bool,
    boot: bool,
}

fn launch(o: &RunOptions, host: Host) -> Result<u8, String> {
    let mut pc = Pc::new(&o.cfg, host)?;
    pc.set_font(match &o.font {
        Some(p) => font::Font::load(p)?,
        None => font::Font::builtin(),
    });
    if let Some(v) = &o.video {
        pc.record_video(v)?;
    }
    if let (Some(every), Some(shot)) = (o.shot_every, &o.shot) {
        pc.shot_every(shot.strip_suffix(".png").unwrap_or(shot), std::time::Duration::from_secs_f64(every));
    }
    // Fichier de commandes (.BAT) donné comme programme : exécuté par le shell interne.
    let mut batch: Option<(Vec<u8>, Vec<u8>)> = None;
    match &o.program {
        _ if o.boot => {
            let drive = if !o.cfg.disks[0].is_empty() { 0 } else if !o.cfg.disks[2].is_empty() { 0x80 } else { 1 };
            pc.boot_disk(drive)?;
        }
        // DOS intégré : l'image du CD est aussi montée en D: (MSCDEX).
        _ if o.cfg.cdrom.is_some()
            && let Err(e) = pc.mount_cd(3) =>
        {
            return Err(e.to_string());
        }
        Some(path) => {
            let path = std::path::Path::new(path);
            let root = match &o.mount {
                Some(m) => m.clone(),
                None => {
                    let dir: std::path::PathBuf = path.parent().map(|p| if p.as_os_str().is_empty() { ".".into() } else { p.to_path_buf() }).unwrap_or(".".into());
                    if o.mount_parent {
                        // Le programme est dans bin/ et lit ../data : C: est le dossier au-dessus (le chemin est
                        // canonicalisé avant la comparaison, voir `dos_path_of`).
                        std::fs::canonicalize(&dir).ok().and_then(|d| d.parent().map(|p| p.to_path_buf())).unwrap_or(dir)
                    } else {
                        dir
                    }
                }
            };
            pc.mount(2, root);
            let dos = pc.dos_path_of(path).ok_or_else(|| format!("{}: not found under drive C:", path.display()))?;
            // Le programme démarre dans son répertoire (avec --mount, il peut
            // être plus bas que la racine) : les jeux y cherchent leurs données.
            if let Some(cut) = dos.iter().rposition(|&c| c == b'\\') {
                let _ = pc.chdir(&dos[..cut.max(2)]);
            }
            let tail = match &o.program_args {
                Some(args) => {
                    let mut tail = Vec::new();
                    for a in args {
                        tail.push(b' ');
                        match binfmt::dos_argument(a, &|p| pc.dos_path_of(p)) {
                            Ok(Some(dos)) => tail.extend_from_slice(&dos),
                            Ok(None) => tail.extend_from_slice(a.as_bytes()),
                            Err(()) => {
                                eprintln!("{a}: outside drive C:, passed unchanged");
                                tail.extend_from_slice(a.as_bytes());
                            }
                        }
                    }
                    tail
                }
                None => o.tail.clone(),
            };
            // Un exécutable DJGPP (stub « go32stub ») cherche un hôte DPMI et s'arrête sur « no DPMI - Get
            // csdpmi*b.zip » sans lui : on en charge un d'office, comme `--dpmi`, sauf si CWSDPMI.EXE est à côté
            // (le stub le charge lui-même : mabinogi, « cwsdpmi required », boucle sans fin sous HDPMI).
            if o.dpmi.unwrap_or_else(|| is_djgpp(path) && !has_cwsdpmi(path)) {
                pc.load_dpmi_host()?;
            }
            if dos.rsplit(|&b| b == b'.').next().is_some_and(|e| e.eq_ignore_ascii_case(b"BAT")) {
                batch = Some((dos, tail));
            } else {
                pc.load_program(&dos, &tail)?;
            }
        }
        None => {
            pc.mount(2, o.mount.clone().unwrap_or_else(|| ".".into()));
        }
    }
    // Sans programme : le shell interne ; `--shot` et `--stats` valent aussi
    // pour une session de shell (fin de l'entrée, EXIT ou limite de temps).
    let code = if let Some((path, tail)) = &batch {
        pc.run_batch(path, tail)
    } else if o.program.is_none() && !o.boot {
        pc.shell()
    } else if o.debug {
        debug::repl(&mut pc).map(|c| c.unwrap_or(0))
    } else {
        pc.run()
    };
    // `--ddraw auto` : le programme a demandé Direct3D à la DirectDraw de HX (exécutable compressé, que la détection
    // au chargement ne voit pas) ; son empreinte est retenue, la relance lui sert celle de wine9x.
    if pc.restart_wine_ddraw {
        drop(pc);
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let status = std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .env(dos::win32::RESTARTED_ENV, "1")
            .status()
            .map_err(|e| e.to_string())?;
        std::process::exit(status.code().unwrap_or(1));
    }
    if o.screen {
        println!("\n{}", pc.screen_text().join("\n").trim_end());
    }
    if o.stats {
        pc.collect_render_times();
        eprintln!("{:#?}", pc.stats);
        // Framebuffer SVGA : octets non nuls (une démo VBE qui reste noire écrit-elle quelque chose ?).
        let (nonzero, first) = pc.fb_nonzero();
        eprintln!("framebuffer: {nonzero} non-zero bytes, first at {first:?}");
    }
    pc.profile_report(); // BARE86_PROFILE_IP
    machine::probe_report(); // sonde BARE86_JITPROBE
    if let Some(path) = &o.shot {
        match pc.frame() {
            Some((w, h, px)) => {
                if let Err(e) = std::fs::write(path, render::png(w, h, &px)) {
                    eprintln!("{path}: {e}");
                }
            }
            None => eprintln!("--shot: text mode without a font (--font)"),
        }
    }
    Ok(code?)
}

/// Fichier désigné par `path` à la casse près, quand le chemin exact n'existe pas.
fn path_ignoring_case(path: &std::path::Path) -> Option<std::path::PathBuf> {
    if path.exists() {
        return None;
    }
    let mut found = std::path::PathBuf::new();
    for part in path.components() {
        let exact = found.join(part);
        found = if exact.exists() {
            exact
        } else {
            let name = part.as_os_str().to_str()?;
            let dir = if found.as_os_str().is_empty() { std::path::Path::new(".") } else { &found };
            let entry = std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
            found.join(entry.file_name())
        };
    }
    Some(found)
}

/// Exécutable DJGPP : en-tête MZ et stub « go32stub » dans les premiers kilo-octets.
/// CWSDPMI.EXE dans le dossier du programme, où le stub DJGPP le cherche en premier.
fn has_cwsdpmi(path: &std::path::Path) -> bool {
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
    std::fs::read_dir(dir).is_ok_and(|mut it| {
        it.any(|e| e.is_ok_and(|e| e.file_name().to_str().is_some_and(|n| n.eq_ignore_ascii_case("CWSDPMI.EXE"))))
    })
}

fn is_djgpp(path: &std::path::Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 4096];
    let Ok(mut f) = std::fs::File::open(path) else { return false };
    let n = f.read(&mut head).unwrap_or(0);
    head[..n].starts_with(b"MZ") && head[..n].windows(8).any(|w| w == b"go32stub")
}

#[cfg(test)]
mod usage_tests {
    /// `profiles::VALUE_OPTIONS` : exactement les options de l'aide suivies d'une valeur.
    #[test]
    fn value_options_match_the_usage() {
        let mut from_usage: Vec<&str> = super::USAGE
            .lines()
            .filter_map(|l| {
                // « --opt VALEUR  description » : la valeur suit après une espace, la description après deux.
                let head = l.strip_prefix("  --")?.split("  ").next()?;
                let mut w = head.split(' ');
                let opt = w.next()?;
                let value = w.next()?;
                (!value.starts_with('[') && !value.starts_with('|')).then_some(&l[2..4 + opt.len()])
            })
            .collect();
        from_usage.extend(["--fdb", "--shot-every"]);
        from_usage.sort_unstable();
        from_usage.dedup();
        let mut known = crate::profiles::VALUE_OPTIONS.to_vec();
        known.sort_unstable();
        assert_eq!(from_usage, known);
    }

    #[test]
    fn program_path_is_matched_ignoring_case() {
        let dir = std::env::temp_dir().join(format!("bare86-case-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Sub")).unwrap();
        std::fs::write(dir.join("Sub/DEMO.EXE"), b"").unwrap();
        assert_eq!(super::path_ignoring_case(&dir.join("sub/demo.exe")), Some(dir.join("Sub/DEMO.EXE")));
        assert_eq!(super::path_ignoring_case(&dir.join("Sub/DEMO.EXE")), None);
        assert_eq!(super::path_ignoring_case(&dir.join("sub/other.exe")), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}


// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests de la machine sur de petits programmes assemblés par build.rs
//! (asm/tests/*.S), exécutés sans fenêtre.

use crate::debug;
use crate::bios;
use crate::host::{Capture, Host, InputEvent, ScriptedInput};
use crate::machine::{Config, Pc};

macro_rules! program {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".bin"))
    };
}

fn machine(cfg: &Config, image: &[u8]) -> (Pc, Capture) {
    machine_with_input(cfg, image, &[])
}

fn machine_with_input(cfg: &Config, image: &[u8], input: &[InputEvent]) -> (Pc, Capture) {
    let out = Capture::default();
    let mut host = Host::headless(Box::new(out.clone()));
    host.input = Box::new(ScriptedInput(input.iter().cloned().collect()));
    let mut pc = Pc::new(cfg, host).expect("machine");
    pc.load_com(image).expect("chargement");
    (pc, out)
}

fn run(image: &[u8]) -> (u8, String, Pc) {
    // Machine de 16 Mo : les programmes de test en vérifient le découpage
    // (CMOS, INT 15h E801h).
    let cfg = Config { extended_kb: 15 * 1024, ..Config::default() };
    let (mut pc, out) = machine(&cfg, image);
    let code = pc.run().expect("exécution");
    let text = String::from_utf8_lossy(&out.0.borrow()).into_owned();
    (code, text, pc)
}

#[test]
fn hello_prints_and_exits() {
    let (code, text, _) = run(program!("hello"));
    assert_eq!((code, text.as_str()), (0, "Hello from KVM!\r\n"));
}

#[test]
fn exit_code() {
    assert_eq!(run(program!("exit42")).0, 42);
}

#[test]
fn com_start_registers_and_bios_palette() {
    assert_eq!(run(program!("startregs")).0, 0, "n° du contrôle en échec (voir asm/tests/startregs.S)");
}

#[test]
fn ret_reaches_int20() {
    let (code, text, _) = run(program!("ret"));
    assert_eq!((code, text.as_str()), (0, "R"));
}

#[test]
fn memory_map() {
    assert_eq!(run(program!("memmap")).0, 0, "n° du contrôle en échec (voir asm/tests/memmap.S)");
}

#[test]
fn vga_window_goes_through_interpreter() {
    let (code, _, pc) = run(program!("vga"));
    assert_eq!(code, 0xE7);
    assert_eq!(pc.vga_byte(0), 0xE7);
    // REP STOSB de 1000 octets : une seule sortie MMIO, le reste interprété.
    assert!(pc.stats.mmio_exits <= 2, "{:?}", pc.stats);
    assert!(pc.stats.interpreted >= 1000, "{:?}", pc.stats);
}

#[test]
fn vga_window_without_interpreter() {
    // Même programme, une sortie de VM par accès : même résultat.
    let cfg = Config { interp: false, ..Config::default() };
    let cases: [(&str, &[u8], u8, usize); 2] = [("vga", program!("vga"), 0xE7, 0), ("pmode", program!("pmode"), 0x5A, 999)];
    for (name, image, byte, at) in cases {
        let (mut pc, _) = machine(&cfg, image);
        assert_eq!(pc.run().expect("exécution"), byte, "{name}");
        assert_eq!(pc.vga_byte(at), byte, "{name}");
        assert_eq!(pc.stats.interpreted, 0, "{name}");
        assert!(pc.stats.mmio_exits >= 1000, "{name} : {:?}", pc.stats);
    }
}

#[test]
fn vbe_banks() {
    let (code, _, pc) = run(program!("vbe"));
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/vbe.S)");
    let vga = pc.vga();
    let fb = vga.fb();
    assert_eq!((fb[0], fb[0x1_0000], fb[0x2_0000]), (0x11, 0x22, 0x33));
}

#[test]
fn vbe_15_bit_banked_mode() {
    // 010Dh sans framebuffer linéaire (coffee, Takeover 98) : les écritures par banque arrivent dans le framebuffer.
    let (code, _, pc) = run(program!("vbe15"));
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/vbe15.S)");
    let vga = pc.vga();
    let fb = vga.fb();
    assert_eq!((fb[0], fb[1]), (0x00, 0x7C));
    assert_eq!((fb[0x1_0000], fb[0x1_0001]), (0xE0, 0x03));
}

#[test]
fn vbe_protected_mode_interface() {
    let (code, _, pc) = run(program!("vbe_pm"));
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/vbe_pm.S)");
    let vga = pc.vga();
    let fb = vga.fb();
    assert_eq!((fb[0], fb[0x1_0000]), (0x11, 0x22));
    let v = vga.vbe.as_ref().expect("mode VBE");
    assert_eq!(v.bank, 1);
    assert_eq!(v.start, ((2 << 16) | 0x100) * 4);
    assert_eq!((vga.dac[7], vga.dac[8]), ([3, 2, 1], [6, 5, 4]));
}

#[test]
fn protected_mode_burst() {
    let (code, _, pc) = run(program!("pmode"));
    assert_eq!(code, 0x5A);
    assert_eq!(pc.vga_byte(999), 0x5A);
    // Rafale en mode protégé 32 bits : quelques sorties MMIO seulement.
    assert!(pc.stats.mmio_exits <= 2, "{:?}", pc.stats);
    assert!(pc.stats.interpreted >= 1000, "{:?}", pc.stats);
}

#[test]
fn unhandled_interrupt_is_reported() {
    let (code, _, pc) = run(program!("unhandled"));
    assert_eq!(code, 7);
    assert!(pc.unhandled().iter().any(|&(v, _)| v == 0x99));
}

#[test]
fn single_step() {
    let (mut pc, _) = machine(&Config::default(), program!("hello"));
    // mov dx, msg ; mov ah, 9 : deux pas.
    assert_eq!(debug::step(&mut pc, 2).unwrap(), None);
    let cpu = pc.vm.state().unwrap();
    assert_eq!(cpu.ip, 0x105);
    assert_eq!(cpu.gpr[2] & 0xFFFF, 0x10C);
    assert_eq!((cpu.gpr[0] >> 8) & 0xFF, 9);
    // Le reste s'exécute normalement.
    assert_eq!(pc.run().unwrap(), 0);
}

#[test]
fn disassembler() {
    let (pc, _) = machine(&Config::default(), program!("hello"));
    let cs = pc.vm.state().unwrap().seg[1].selector;
    let lines = debug::disassemble(pc.vm.mem(), cs, 0x100, 2);
    assert!(lines[0].ends_with("mov dx,10Ch"), "{lines:?}");
    assert!(lines[1].ends_with("mov ah,9"), "{lines:?}");
}

#[test]
fn throttled_run_completes() {
    // Compteur d'instructions refusé par le noyau (perf_event_paranoid ≥ 2) :
    // rien à vérifier ici.
    if let Err(e) = crate::throttle::Throttle::new(50.0) {
        eprintln!("{}: test skipped", crate::throttle::explain(&e));
        return;
    }
    let cfg = Config { mips: Some(50.0), ..Config::default() };
    let (mut pc, _) = machine(&cfg, program!("exit42"));
    assert_eq!(pc.run().unwrap(), 42);
}

#[test]
fn hello_reaches_text_screen() {
    let (_, _, pc) = run(program!("hello"));
    assert_eq!(pc.screen_text()[0], "Hello from KVM!");
}

#[test]
fn bios_text_mode() {
    let (code, text, pc) = run(program!("bios_text"));
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/bios_text.S)");
    assert_eq!(text, "L1\r\nL2Hi");
    let screen = pc.screen_text();
    // Après défilement d'une ligne : L1 disparaît, tout remonte.
    assert_eq!(screen[0], "L2");
    assert_eq!(screen[9], "     XXX");
    assert_eq!(screen[11], "Hi");
    assert_eq!(screen[24], "");
    let mem = pc.vm.mem();
    assert_eq!(bios::screen_attr(mem, 9, 5), 0x1E);
    assert_eq!(bios::screen_attr(mem, 11, 1), 0x70);
    assert_eq!(bios::screen_attr(mem, 24, 0), 0x07);
    // 13h avec AL=1 : curseur après la chaîne (avant défilement).
    assert_eq!(mem.read_u16(0x450), 0x0C02);
}

#[test]
fn bios_info() {
    assert_eq!(run(program!("bios_info")).0, 0, "n° du contrôle en échec (voir asm/tests/bios_info.S)");
}

#[test]
fn mscdex_on_iso() {
    let Some((iso, dir)) = crate::iso9660::tests::xorriso_iso("ESSAI", &[("lisez.txt", b"Bonjour du CD")]) else { return };
    let out = Capture::default();
    let cfg = Config { cdrom: Some(iso.clone()), ..Config::default() };
    let mut pc = Pc::new(&cfg, Host::headless(Box::new(out.clone()))).expect("machine");
    pc.mount_cd(3).expect("montage du CD");
    pc.load_com(program!("mscdex")).expect("chargement");
    let code = pc.run().expect("exécution");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/mscdex.S)");
}

/// Changement de CD à chaud (menu) : la machine démarre avec « AUTRE »
/// (sans fichier), passe sur « ESSAI » ; le programme ne réussit que si D:
/// et MSCDEX voient le nouveau disque.
#[test]
fn cd_change_reaches_dos() {
    let Some((first, dir1)) = crate::iso9660::tests::xorriso_iso("AUTRE", &[("vide.txt", b"")]) else { return };
    let Some((second, dir2)) = crate::iso9660::tests::xorriso_iso("ESSAI", &[("lisez.txt", b"Bonjour du CD")]) else { return };
    let cfg = Config { cdrom: Some(first), ..Config::default() };
    let mut pc = Pc::new(&cfg, Host::headless(Box::new(Capture::default()))).expect("machine");
    pc.mount_cd(3).expect("montage du CD");
    pc.change_cd(Some(&second)).expect("changement de CD");
    pc.load_com(program!("mscdex")).expect("chargement");
    let code = pc.run().expect("exécution");
    std::fs::remove_dir_all(&dir1).unwrap();
    std::fs::remove_dir_all(&dir2).unwrap();
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/mscdex.S)");
}

/// Pistes audio par MSCDEX : l'ISO de xorriso en piste de données
/// MODE1/2352, puis 400 secteurs audio.
#[test]
fn mscdex_audio_tracks() {
    let Some((iso, dir)) = crate::iso9660::tests::xorriso_iso("AUDIO", &[("lisez.txt", b"x")]) else { return };
    let data: Vec<u8> = std::fs::read(&iso)
        .unwrap()
        .chunks(2048)
        .flat_map(|s| {
            let mut raw = vec![0u8; 2352];
            raw[16..16 + s.len()].copy_from_slice(s);
            raw
        })
        .collect();
    std::fs::write(dir.join("data.bin"), data).unwrap();
    std::fs::write(dir.join("audio.bin"), vec![0x40u8; 400 * 2352]).unwrap();
    let cue = "FILE \"data.bin\" BINARY\n TRACK 01 MODE1/2352\n  INDEX 01 00:00:00\nFILE \"audio.bin\" BINARY\n TRACK 02 AUDIO\n  INDEX 01 00:00:00\n";
    std::fs::write(dir.join("disc.cue"), cue).unwrap();
    let cfg = Config { cdrom: Some(dir.join("disc.cue")), ..Config::default() };
    let out = Capture::default();
    let mut pc = Pc::new(&cfg, Host::headless(Box::new(out.clone()))).expect("machine");
    pc.mount_cd(3).expect("montage du CD");
    pc.load_com(program!("cdaudio")).expect("chargement");
    let code = pc.run().expect("exécution");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/cdaudio.S)");
}

#[test]
fn xms_driver() {
    assert_eq!(run(program!("xms")).0, 0, "n° du contrôle en échec (voir asm/tests/xms.S)");
}

#[test]
fn ems_driver() {
    assert_eq!(run(program!("ems")).0, 0, "n° du contrôle en échec (voir asm/tests/ems.S)");
}

#[test]
fn bios_keyboard() {
    // Maj + h, puis « i » tapé au terminal.
    let keys = [InputEvent::Key(0x2A), InputEvent::Key(0x23), InputEvent::Key(0xA3), InputEvent::Key(0xAA), InputEvent::Text(b'i')];
    let (mut pc, out) = machine_with_input(&Config::default(), program!("bios_kbd"), &keys);
    assert_eq!(pc.run().unwrap(), 0, "n° du contrôle en échec (voir asm/tests/bios_kbd.S)");
    assert_eq!(&*out.0.borrow(), b"Hi");
}

#[test]
fn bios_keyboard_without_input_fails_cleanly() {
    let (mut pc, _) = machine(&Config::default(), program!("bios_kbd"));
    let err = pc.run().unwrap_err();
    assert!(err.0.contains("end of input"), "{err}");
}

#[test]
fn bios_ticks_follow_host_clock() {
    let ticks = run(program!("bios_tick")).0;
    assert!((1..=3).contains(&ticks), "{ticks} tics pour 110 ms");
}

/// Temps CPU du fil courant (celui qui exécute le vCPU), en secondes.
fn thread_cpu_seconds() -> f64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: horloge du fil appelant, structure valide.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 / 1e9
}

/// Attente d'une touche par INT 21h AH=0Bh en boucle (avec INT 1Ah entre deux) : Bare86 endort la boucle au lieu
/// d'occuper un cœur (elle tenait un cœur entier ; ≈ 0,1 depuis).
#[test]
fn key_status_loop_sleeps() {
    // Une pause dans l'entrée : sans elle, le banc arrête la session dès que le programme attend une touche.
    let cfg = Config { extended_kb: 15 * 1024, ..Config::default() };
    let (mut pc, _) = machine_with_input(&cfg, program!("idle0b"), &[InputEvent::Wait(10_000)]);
    let (cpu0, t0) = (thread_cpu_seconds(), std::time::Instant::now());
    let code = pc.run().expect("exécution");
    let (cpu, wall) = (thread_cpu_seconds() - cpu0, t0.elapsed().as_secs_f64());
    assert_eq!(code, 0);
    assert!(wall > 1.2, "boucle trop courte ({wall:.2} s)");
    assert!(cpu / wall < 0.5, "la boucle INT 21h AH=0Bh occupe {:.2} cœur ({cpu:.2} s en {wall:.2} s)", cpu / wall);
}

/// Attente d'Échap par lecture du port 60h en boucle : endormie (elle tenait un cœur), et la touche arrive quand même.
#[test]
fn keyboard_port_loop_sleeps() {
    // Limite : un blocage rare de la suite complète (docs/A-FAIRE.md, « Test bloqué ») échoue au lieu de figer.
    let cfg = Config { extended_kb: 15 * 1024, limit: Some(std::time::Duration::from_secs(30)), ..Config::default() };
    let (mut pc, _) = machine_with_input(&cfg, program!("idle60"), &[InputEvent::Wait(1500), InputEvent::Key(0x01), InputEvent::Key(0x81)]);
    let (cpu0, t0) = (thread_cpu_seconds(), std::time::Instant::now());
    let code = pc.run().expect("exécution");
    let (cpu, wall) = (thread_cpu_seconds() - cpu0, t0.elapsed().as_secs_f64());
    assert_eq!(code, 0);
    assert!(wall > 1.2 && wall < 5.0, "durée {wall:.2} s : la touche n'est pas arrivée à temps");
    assert!(cpu / wall < 0.5, "la lecture du port 60h en boucle occupe {:.2} cœur ({cpu:.2} s en {wall:.2} s)", cpu / wall);
}

/// Critère de l'étape 2 : programme C Open Watcom (c/tests/textdemo.c,
/// compilé par c/build.sh) ; écran texte par INT 10h, printf, getch.
#[test]
fn watcom_text_program() {
    let image = include_bytes!("../c/tests/textdemo.com");
    let (mut pc, out) = machine_with_input(&Config::default(), image, &[InputEvent::Text(b'k')]);
    assert_eq!(pc.run().unwrap(), 0);
    assert!(pc.unhandled().is_empty(), "{:?}", pc.unhandled());
    assert_eq!(&*out.0.borrow(), b"Touche ? k (107)\r\n");
    let screen = pc.screen_text();
    assert_eq!(screen[4], "         Open Watcom en mode texte");
    assert_eq!(screen[6], "         Touche ? k (107)");
    assert_eq!(bios::screen_attr(pc.vm.mem(), 4, 9), 0x1E);
}

/// Étape 3 : exécutables MZ Open Watcom sur un répertoire hôte monté
/// (fichiers, recherche, répertoires, mémoire, processus enfant).
#[test]
fn watcom_files_and_exec() {
    let dir = std::env::temp_dir().join(format!("bare86-c3-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("files.exe"), include_bytes!("../c/tests/files.exe")).unwrap();
    std::fs::write(dir.join("child.exe"), include_bytes!("../c/tests/child.exe")).unwrap();
    let out = Capture::default();
    let mut pc = Pc::new(&Config::default(), Host::headless(Box::new(out.clone()))).unwrap();
    pc.mount(2, dir.clone());
    pc.load_program(b"C:\\FILES.EXE", b" un deux").unwrap();
    let code = pc.run().unwrap();
    let text = String::from_utf8_lossy(&out.0.borrow()).into_owned();
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("enfant : salut") && text.ends_with("fin\r\n"), "{text}");
    assert!(pc.unhandled().is_empty(), "{:?}", pc.unhandled());
    let mut left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    left.sort();
    assert_eq!(left, ["child.exe", "files.exe"]);
    // Tout est rendu : PSP et environnement du shell racine, puis un bloc libre.
    let chain = crate::dos::mcb_chain(pc.vm.mem());
    assert_eq!(chain.len(), 3, "{chain:x?}");
    assert_eq!(chain[0].0, chain[1].0);
    assert_eq!(chain[2].0, 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Un enfant qui écrase la pile de son parent : le retour d'EXEC suit PSP:0Ah, comme sous DOS.
#[test]
fn exec_returns_even_if_the_child_trashed_the_parent_stack() {
    let dir = std::env::temp_dir().join(format!("bare86-execret-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.com"), program!("execret")).unwrap();
    let mut pc = Pc::new(&Config::default(), Host::headless(Box::new(Capture::default()))).unwrap();
    pc.mount(2, dir.clone());
    pc.load_program(b"C:\\P.COM", b"").unwrap();
    assert_eq!(pc.run().unwrap(), 0, "n° du contrôle en échec (voir asm/tests/execret.S)");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Shell interne : commandes internes et lancement d'un programme.
#[test]
fn shell_session() {
    let dir = std::env::temp_dir().join(format!("bare86-shell-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("child.exe"), include_bytes!("../c/tests/child.exe")).unwrap();
    std::fs::write(dir.join("Notes de cours.txt"), b"bonjour\r\n\x1Acache").unwrap();
    let typed = b"md jeux\ncd jeux\ncd\ncd..\ntype notesd~1.txt\nchild salut\nfoo\nmem\nexit\nver\n";
    let out = Capture::default();
    let mut host = Host::headless(Box::new(out.clone()));
    host.input = Box::new(ScriptedInput(typed.iter().map(|&c| InputEvent::Text(c)).collect()));
    let mut pc = Pc::new(&Config::default(), host).unwrap();
    pc.mount(2, dir.clone());
    assert_eq!(pc.shell().unwrap(), 7);
    let text = String::from_utf8_lossy(&out.0.borrow()).into_owned();
    for want in ["C:\\JEUX>cd\r\nC:\\JEUX\r\n", "bonjour\r\nC:\\>", "enfant : salut", "Bad command", "Welcome to Bare86", "Conventional", "Extended (XMS)", "Largest executable program size"] {
        assert!(text.contains(want), "{want:?} absent de :\n{text}");
    }
    assert!(!text.contains("cache") && !text.contains("MS-DOS version"), "{text}");
    assert!(dir.join("JEUX").is_dir());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `CHOICE.COM` virtuel : une touche refusée est ignorée, le code de sortie est le rang de la bonne.
#[test]
fn virtual_choice_com() {
    let dir = std::env::temp_dir().join(format!("bare86-choice-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = Capture::default();
    let mut host = Host::headless(Box::new(out.clone()));
    host.input = Box::new(ScriptedInput("x2".bytes().map(InputEvent::Text).collect()));
    let mut pc = Pc::new(&Config::default(), host).unwrap();
    pc.mount(2, dir.clone());
    pc.load_program(b"C:\\CHOICE.COM", b" /C:123 Choix").unwrap();
    let code = pc.run().unwrap();
    let text = String::from_utf8_lossy(&out.0.borrow()).into_owned();
    assert_eq!((code, text.as_str()), (2, "Choix [1,2,3]?2\r\n"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn child_psp_inherits_the_command_tail() {
    let (code, _, _) = run(program!("psp55"));
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/psp55.S)");
}

#[test]
fn fcb_files() {
    let dir = std::env::temp_dir().join(format!("bare86-fcb-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut pc = Pc::new(&Config::default(), Host::headless(Box::new(Capture::default()))).unwrap();
    pc.mount(2, dir.clone());
    pc.load_com(program!("fcb")).unwrap();
    assert_eq!(pc.run().unwrap(), 0, "n° du contrôle en échec (voir asm/tests/fcb.S)");
    assert!(pc.unhandled().is_empty(), "{:?}", pc.unhandled());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Noms longs (INT 21h AX=71xxh) sur un répertoire hôte : tout est
/// défait à la fin, les noms longs existent bien sur l'hôte entre-temps.
#[test]
fn long_file_names() {
    let dir = std::env::temp_dir().join(format!("bare86-lfn-asm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut pc = Pc::new(&Config::default(), Host::headless(Box::new(Capture::default()))).unwrap();
    pc.mount(2, dir.clone());
    pc.load_com(program!("lfn")).unwrap();
    assert_eq!(pc.run().unwrap(), 0, "n° du contrôle en échec (voir asm/tests/lfn.S)");
    assert!(pc.unhandled().is_empty(), "{:?}", pc.unhandled());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// IRQ 0 injectée : INT 08h du BIOS, INT 1Ch, HLT, PIT reprogrammé.
#[test]
fn timer_interrupts() {
    let start = std::time::Instant::now();
    let (code, _, pc) = run(program!("irq"));
    let t = start.elapsed();
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/irq.S)");
    // 5 tics à 18,2 Hz (~275 ms) puis 100 ms à 1 kHz.
    assert!(t > std::time::Duration::from_millis(300) && t < std::time::Duration::from_millis(1500), "{t:?}");
    assert!(pc.stats.irqs >= 105, "{:?}", pc.stats);
}

/// Clavier lu par le programme lui-même (INT 09h détournée, port 60h).
#[test]
fn keyboard_irq_hooked() {
    let keys = [InputEvent::Text(b'q'), InputEvent::Key(0x1E), InputEvent::Key(0x9E), InputEvent::Text(b'z'), InputEvent::Key(0x39)];
    let cfg = Config { limit: Some(std::time::Duration::from_secs(30)), ..Config::default() };
    let (mut pc, _) = machine_with_input(&cfg, program!("int9"), &keys);
    assert_eq!(pc.run().unwrap(), 0x39);
}

#[test]
fn mouse_and_cmos() {
    let (code, _, pc) = run(program!("mouse"));
    assert_eq!(code, 0, "n° du contrôle en échec (voir asm/tests/mouse.S)");
    assert!(pc.unhandled().is_empty(), "{:?}", pc.unhandled());
    // AX=0003h servi en ROM : les deux lectures de position sans appel hôte
    // (restent : reset, position, plage, sortie).
    assert_eq!(pc.stats.host_calls, 4, "{:?}", pc.stats);
}

/// Fenêtre A0000 : mappage direct quand la VGA se comporte comme de la RAM,
/// logique des plans émulée sinon (docs/JOURNAL.md, « décision sur la mémoire vidéo »).
#[test]
fn vram_mapping_strategy() {
    let (code, _, pc) = run(program!("vram"));
    assert_eq!(code, 0);
    let v = pc.vga();
    // Mode 13h écrit nativement, puis réparti dans les plans au passage en mode X.
    assert_eq!(v.plane_byte(3, 0x8000 + 600 * 4), 0x21);
    // Plans 1 et 2 écrits ; copie par les latches de 0 vers 8000h. Le contenu
    // du mode 13h n'occupe que les décalages multiples de 4 de chaque plan.
    assert_eq!((v.plane_byte(1, 15999), v.plane_byte(2, 15999)), (0x55, 0x66));
    assert_eq!([0, 1, 2, 3].map(|p| v.plane_byte(p, 0x8000 + 96)), [0x21, 0x55, 0x66, 0x21]);
    assert_eq!([0, 1, 2, 3].map(|p| v.plane_byte(p, 0x8000 + 99)), [0x00, 0x55, 0x66, 0x00]);
    // Premier octet de la copie : MOVS à deux accès MMIO (lecture puis écriture).
    assert_eq!([0, 1, 2, 3].map(|p| v.plane_byte(p, 0x8000)), [0x21, 0x55, 0x66, 0x21]);
    let s = &pc.stats;
    // Émulés : le premier plan (16 000, avant le seuil) et la copie (2 × 100).
    assert!(s.vram_emulated >= 16_200 && s.vram_emulated < 17_000, "{s:?}");
    assert!(s.vram_maps >= 2 && s.vram_unmaps >= 1, "{s:?}");
}

fn frame_of(image: &[u8]) -> (usize, usize, Vec<u32>) {
    let (code, _, pc) = run(image);
    assert_eq!(code, 0);
    pc.frame().expect("mode graphique")
}

#[test]
fn render_mode_13h() {
    let (w, h, px) = frame_of(program!("draw13"));
    assert_eq!((w, h), (320, 200));
    assert_eq!((px[5 * 320 + 10], px[5 * 320 + 11], px[5 * 320 + 12]), (0xAA0000, 0xFF8100, 0));
}

#[test]
fn render_mode_12h() {
    let (w, h, px) = frame_of(program!("draw12"));
    assert_eq!((w, h), (640, 480));
    assert_eq!((px[50 * 640 + 99], px[50 * 640 + 100], px[50 * 640 + 101]), (0, 0xFFFF55, 0));
}

#[test]
fn render_mode_x() {
    let (w, h, px) = frame_of(program!("drawx"));
    assert_eq!((w, h), (320, 200));
    assert_eq!((px[3 * 320 + 6], px[3 * 320 + 7]), (0, 0xAA0000));
}

use crate::backend::Backend;

#[test]
fn flags_show_a_386() {
    assert_eq!(run(program!("cpu386")).0, 7, "bits IOPL/NT de FLAGS relus après POPF");
}

#[test]
fn a20_gate() {
    assert_eq!(run(program!("a20")).0, 0, "n° du contrôle en échec (voir asm/tests/a20.S)");
}

/// Banc de la mémoire vidéo (asm/bench/vrambench.S), avec puis sans les
/// rafales de l'interpréteur :
/// `cargo test --release vram_bench -- --ignored --nocapture`.
#[test]
#[ignore]
fn vram_bench() {
    for interp in [true, false] {
        let cfg = Config { interp, ..Config::default() };
        let (mut pc, out) = machine(&cfg, program!("vrambench"));
        assert_eq!(pc.run().expect("exécution"), 0);
        println!("--- {} ---", if interp { "avec l'interpréteur" } else { "sans (--no-interp)" });
        println!("{}", String::from_utf8_lossy(&out.0.borrow()).trim_end());
        println!("{:?}", pc.stats);
    }
}

#[test]
fn int10_vga_functionality_info() {
    assert_eq!(run(program!("vgainfo")).0, 0, "n° du contrôle en échec (voir asm/tests/vgainfo.S)");
}

#[test]
fn int10_graphics_pixels_text_and_scroll() {
    assert_eq!(run(program!("gfxbios")).0, 0, "n° du contrôle en échec (voir asm/tests/gfxbios.S)");
}

#[test]
fn bios_and_dos_completion_services() {
    assert_eq!(run(program!("biosmisc")).0, 0, "n° du contrôle en échec (voir asm/tests/biosmisc.S)");
}

#[test]
fn software_int_06_is_not_an_invalid_instruction_loop() {
    assert_eq!(run(program!("swint6")).0, 0);
}

#[test]
fn dos_calls_let_a_pending_irq_in() {
    assert_eq!(run(program!("sti21")).0, 0, "n° du contrôle en échec (voir asm/tests/sti21.S)");
}

#[test]
fn vbe_info_pointers_are_normalised() {
    assert_eq!(run(program!("vbeinfo")).0, 0, "n° du contrôle en échec (voir asm/tests/vbeinfo.S)");
}

#[test]
fn user_vectors_are_null_and_24_only_hides_32_bit_modes() {
    let cfg = Config { no_vbe32: true, ..Config::default() };
    let (pc, _) = machine(&cfg, program!("hello"));
    let mem = pc.vm.mem();
    // Vecteurs 60h-66h nuls comme sur un vrai BIOS (dallas, kmonofnl) ; 67h reste l'EMS.
    for n in 0x60..=0x66usize {
        assert_eq!(mem.read_u32(n * 4), 0, "INT {n:02X}h");
    }
    assert_ne!(mem.read_u32(0x67 * 4), 0);
    // Liste des modes en F000:EA00 : sans 120h-123h (32 bits), avec 112h (24 bits), terminée par FFFFh.
    let list: Vec<u16> = (0..64).map(|i| mem.read_u16(0xF_EA00 + 2 * i)).take_while(|&m| m != 0xFFFF).collect();
    assert!(list.contains(&0x112) && !list.iter().any(|m| (0x120..=0x123).contains(m)), "{list:X?}");
}

/// IRQ en attente au moment où `popf` rend IF pendant un passage au mode protégé, avant le saut
/// lointain qui recharge CS (wanda5, ~1 démarrage sur 15 sous charge) : livrée là, elle empilait le
/// CS du mode réel et l'`iret` levait #GP. Le programme provoque la course à coup sûr, pour un CS
/// lu comme sélecteur de GDT puis de LDT.
#[test]
fn irq_during_protected_mode_entry_waits_for_cs_reload() {
    let (code, _, _) = run(program!("cstrans"));
    assert_eq!(code, 0, "voir asm/tests/cstrans.S (1 = #GP sur le CS empilé, 2 = IRQ perdue, +10 : CS lu dans la LDT)");
}

/// Un seul test de latence à la fois : ils mesurent le temps de l'hôte.
static LATENCY_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Latence de l'IRQ 0 réarmée toutes les 2 ms (lecteur MIDAS) : pas plus de 2 % au-delà de 0,5 ms,
/// la marge de MIDAS avant la synchronisation verticale. Un sommeil de 1 ms dans `idle_poll` ou une
/// tranche de bridage de 1 ms en mettaient un quart à un tiers au-delà (Singularity et inside,
/// musique 6 à 10 % trop lente). Seuil large : `cargo test` charge la machine en parallèle.
fn check_irq0_latency(cfg: &Config) {
    let _guard = LATENCY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Une pause dans l'entrée : sans elle, la session s'arrête au premier INT 16h.
    let (mut pc, _) = machine_with_input(cfg, program!("irqlat"), &[InputEvent::Wait(10_000)]);
    assert_eq!(pc.run().expect("exécution"), 0);
    let h = &pc.stats.irq0_latency;
    eprintln!("irq0_latency {h:?}");
    assert!(h.total() >= 740, "{h:?}");
    assert!(h.at_least(500) * 50 <= h.total(), "IRQ 0 en retard : {h:?}");
}

/// Longues écritures `rep stosw` dans la VRAM des plans, servies par l'interpréteur, sous une IRQ 0 à
/// 1 kHz : le `rep` est découpé en tranches qui consultent le battement (countup, Abort99 : IRQ levées
/// 0,5 à 1,6 ms en retard quand une copie de 64 000 octets passait d'un bloc).
#[test]
fn irq0_latency_during_interpreted_rep() {
    let _guard = LATENCY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (code, _, pc) = run(program!("repvram"));
    assert_eq!(code, 0);
    let h = &pc.stats.irq0_latency;
    eprintln!("irq0_latency {h:?} interpreted {}", pc.stats.interpreted);
    assert!(pc.stats.interpreted >= 1_000_000, "{:?}", pc.stats);
    assert!(h.total() >= 290, "{h:?}");
    assert!(h.at_least(500) * 50 <= h.total(), "IRQ 0 en retard : {h:?}");
}

/// Lecture verrouillée du compteur interruptions coupées (chronomètres de démos) : ni pause au milieu,
/// qui la portait à 230 µs, ni trois sorties de VM (14 µs) : servie en rafale, moins d'une µs.
/// Interruptions ouvertes, une attente en rafale cède toujours l'hôte.
#[test]
fn pit_reads_are_not_stretched_with_interrupts_off() {
    let _guard = LATENCY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (code, text, pc) = run(program!("pitread"));
    assert_eq!(code, 0, "{text}");
    let v: Vec<u32> = text.split_whitespace().map(|w| u32::from_str_radix(w, 16).expect("hexadécimal")).collect();
    eprintln!("pitread {v:?} pit_yields {}", pc.stats.pit_yields);
    // v[0] : lectures de plus de 10 µs sur 20 000. Seuil large : `cargo test` charge la machine.
    assert!(v[0] < 2000, "{text}");
    assert!(pc.stats.pit_yields > 0, "{:?}", pc.stats);
}

/// Canal 0 lu interruptions coupées (chronomètre de « Meep ») : comme sur la puce, le compte repart à
/// l'échéance et l'IRQ 0 attend au PIC, puis `popf` la fait servir avant l'instruction suivante. Avec ou
/// sans rafales de l'interpréteur. Figé jusqu'à l'acquittement, le compte ne repartait qu'au bout de
/// `FREEZE_MAX` (100 ms par tour, 2 s en tout), ou pas du tout en rafale.
#[test]
fn pit_count_wraps_and_irq0_waits_with_interrupts_off() {
    let _guard = LATENCY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for interp in [true, false] {
        let cfg = Config { extended_kb: 15 * 1024, interp, ..Config::default() };
        let (mut pc, out) = machine(&cfg, program!("pitrace"));
        let start = std::time::Instant::now();
        let code = pc.run().expect("exécution");
        let text = String::from_utf8_lossy(&out.0.borrow()).into_owned();
        // Tours sans compte reparti, puis tours où l'IRQ 0 n'a pas été servie à `popf`.
        assert_eq!((code, text.trim()), (0, "0000 0000"), "interp {interp}");
        assert!(start.elapsed() < std::time::Duration::from_secs(1), "interp {interp}: {:?}", start.elapsed());
    }
}

#[test]
fn irq0_served_during_video_mode_sets() {
    let _guard = LATENCY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (mut pc, out) = machine(&Config { extended_kb: 15 * 1024, ..Config::default() }, program!("modeset"));
    assert_eq!(pc.run().expect("exécution"), 0);
    let text = String::from_utf8_lossy(&out.0.borrow()).into_owned();
    // Dix changements de mode d'au moins 30 ms, IRQ 0 à 1 kHz : 300 au moins, sauf gigue de l'hôte ; puis
    // un changement sous `cli`, pendant lequel aucune IRQ n'est servie.
    let n: Vec<u16> = text.split_whitespace().filter_map(|w| u16::from_str_radix(w, 16).ok()).collect();
    assert_eq!(n.len(), 2, "sortie {text:?}");
    assert!(n[0] >= 250, "{} IRQ 0 servies pendant les changements de mode", n[0]);
    assert_eq!(n[1], 0, "IRQ 0 servies pendant un changement de mode sous cli");
}

#[test]
fn irq0_latency_free_running() {
    check_irq0_latency(&Config::default());
}

#[test]
fn irq0_latency_throttled() {
    if let Err(e) = crate::throttle::Throttle::new(200.0) {
        eprintln!("{}: test skipped", crate::throttle::explain(&e));
        return;
    }
    check_irq0_latency(&Config { mips: Some(200.0), ..Config::default() });
}

/// INT 16h AH=01h rend IF levé (BIOS d'IBM) : WexT386 recopie ces drapeaux au retour en mode protégé.
#[test]
fn key_status_returns_with_interrupts_enabled() {
    let cfg = Config { extended_kb: 15 * 1024, ..Config::default() };
    let (mut pc, _) = machine_with_input(&cfg, program!("kbdif"), &[InputEvent::Wait(10_000)]);
    assert_eq!(pc.run().expect("exécution"), 0, "n° de l'appel rendu avec IF = 0");
}

/// INT 15h AH=86h laisse passer les IRQ 0 pendant l'attente (un sommeil de l'hôte d'un bloc gelait
/// l'horloge : deurknop, am98, perdait près de la moitié de ses tics).
#[test]
fn bios_delay_keeps_timer_running() {
    let start = std::time::Instant::now();
    let (ticks, _, _) = run(program!("delay86"));
    let t = start.elapsed();
    assert!((3..=6).contains(&ticks), "{ticks} tics pendant 200 ms");
    assert!(t >= std::time::Duration::from_millis(200), "{t:?}");
}

/// Erreur x87 démasquée en mode PC (CR0.NE = 0) : FERR# → IRQ 13 → INT 75h du BIOS (port F0h, INT 02h), et le
/// calcul reprend ; sans quoi le #MF du processeur virtuel revient sans fin (mabinogi).
#[test]
fn x87_error_goes_through_ferr_and_irq13() {
    let cfg = Config { limit: Some(std::time::Duration::from_secs(5)), ..Config::default() };
    let (mut pc, _) = machine(&cfg, program!("ferr"));
    assert_eq!(pc.run().expect("exécution sans fin : FERR# non émulé"), 0, "voir asm/tests/ferr.S");
}

/// Après une rafale de l'interpréteur qui a exécuté `cli`, aucune IRQ n'est injectée sur la foi de l'IF
/// de la dernière sortie de KVM (SD_COLF : IRQ 0 prise dans le basculement de mode de DOS/4GW).
#[test]
fn no_irq_injected_after_burst_cleared_if() {
    let cfg = Config { limit: Some(std::time::Duration::from_secs(30)), ..Config::default() };
    let (mut pc, _) = machine(&cfg, program!("cliburst"));
    assert_eq!(pc.run().expect("exécution"), 0, "voir asm/tests/cliburst.S");
}

/// `--vbe3` : version 3.0, champs VBE 3.0 du bloc de mode, début d'affichage programmé (4F07h BL=02h/04h), horloge pixel.
#[test]
fn vbe3_reports_version_and_scheduled_display_start() {
    let cfg = Config { vbe3: true, limit: Some(std::time::Duration::from_secs(10)), ..Config::default() };
    let (mut pc, _) = machine(&cfg, program!("vbe3"));
    assert_eq!(pc.run().expect("exécution"), 0, "voir asm/tests/vbe3.S");
}

/// INT 10h AX=4F07h BL=80h attend le début du blanc vertical (une trame par appel, même fait pendant un blanc).
#[test]
fn vbe_display_start_waits_for_vertical_retrace() {
    let cfg = Config { limit: Some(std::time::Duration::from_secs(20)), ..Config::default() };
    let (mut pc, _) = machine(&cfg, program!("vblwait"));
    let started = std::time::Instant::now();
    assert_eq!(pc.run().expect("exécution"), 0, "voir asm/tests/vblwait.S");
    let took = started.elapsed();
    assert!(took >= std::time::Duration::from_millis(800), "70 appels en {took:?} : pas d'attente du retour vertical");
}

/// Une rafale de l'interpréteur ne s'arrête pas entre `mov ss` et l'instruction suivante : une IRQ injectée là
/// empilerait sur la nouvelle pile avec l'ancien SP.
#[test]
fn burst_keeps_mov_ss_interrupt_shadow() {
    let cfg = Config { limit: Some(std::time::Duration::from_secs(30)), ..Config::default() };
    let (mut pc, _) = machine(&cfg, program!("ssburst"));
    assert_eq!(pc.run().expect("exécution"), 0, "voir asm/tests/ssburst.S");
}

#[test]
fn dos_file_io_goes_through_video_memory() {
    let dir = std::env::temp_dir().join(format!("bare86-dosvram-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut pc = Pc::new(&Config::default(), Host::headless(Box::new(Capture::default()))).unwrap();
    pc.mount(2, dir.clone());
    pc.load_com(program!("dosvram")).unwrap();
    assert_eq!(pc.run().unwrap(), 0, "n° du contrôle en échec (voir asm/tests/dosvram.S)");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn dos_version_is_read_as_major_and_hundredths() {
    use crate::dos::parse_version;
    assert_eq!(parse_version("6.22"), Some(0x1606));
    assert_eq!(parse_version("5.00"), Some(0x0005));
    assert_eq!(parse_version("6.2"), Some(0x1406));
    for bad in ["6", "6.", ".2", "6.222", "1.0", "a.b", "+6.2"] {
        assert_eq!(parse_version(bad), None, "{bad}");
    }
}

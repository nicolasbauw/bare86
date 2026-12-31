//! Table unique des options de la ligne de commande : nom, type, valeurs, mode
//! (à chaud ou au prochain lancement), onglet de l'interface, valeur par
//! défaut, aide d'une ligne. Elle sert à l'interface en fenêtre (réglages,
//! validation, relance), et servira à produire l'aide et le wiki.
//!
//! Elle ne remplace pas l'analyseur d'arguments de `main.rs` : des tests
//! vérifient qu'elle reste d'accord avec lui et avec le texte d'aide (`USAGE`).

// Pas encore utilisée par l'interface (étape 2 du plan) : seuls les tests la lisent.

/// Onglet de l'interface où l'option est réglée.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Tab {
    /// Disquettes, CD, disques, dossier monté, démarrage d'un vrai DOS.
    Media,
    Machine,
    Sound,
    Video,
    Input,
    Network,
    Capture,
    /// Diagnostic et mesures.
    Advanced,
}

impl Tab {
    pub const ALL: [Tab; 8] = [Tab::Media, Tab::Machine, Tab::Sound, Tab::Video, Tab::Input, Tab::Network, Tab::Capture, Tab::Advanced];

    pub fn title(self) -> &'static str {
        match self {
            Tab::Media => "Media",
            Tab::Machine => "Machine",
            Tab::Sound => "Sound",
            Tab::Video => "Video",
            Tab::Input => "Input",
            Tab::Network => "Network",
            Tab::Capture => "Capture",
            Tab::Advanced => "Advanced",
        }
    }
}

/// Quand un changement prend effet.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Tout de suite, machine en marche (C).
    Live,
    /// Au prochain lancement : « Appliquer » relance Bare86 (R).
    Restart,
}

/// Cas d'un chemin : de quoi filtrer l'explorateur de fichiers.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PathKind {
    Dir,
    /// Fichier existant (image de disque, police…).
    File,
    /// Fichier à créer (capture, enregistrement).
    Output,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Kind {
    /// Présente ou absente ; avec `off`, un second drapeau la contredit
    /// (trois états : par défaut, activée, désactivée).
    Flag,
    /// Une valeur parmi une liste fermée.
    Choice(&'static [&'static str]),
    /// Nombre (borné).
    Number { min: f64, max: f64 },
    /// Nombre hexadécimal, de `min` à `max` par pas de `step`.
    Hex { min: u16, max: u16, step: u16 },
    Text,
    Path(PathKind),
}

#[derive(Copy, Clone, Debug)]
pub struct Opt {
    /// Nom sur la ligne de commande (`--mem`).
    pub name: &'static str,
    /// Drapeau contraire (`--no-gus` pour `--gus`).
    pub off: Option<&'static str>,
    pub kind: Kind,
    /// Peut être répétée (`--fda`, `--set`, `--net-fwd`).
    pub repeat: bool,
    pub tab: Tab,
    pub mode: Mode,
    /// Valeur sans l'option, en clair (pour l'interface).
    pub default: &'static str,
    /// Aide d'une ligne (76 caractères au plus : la grille fait 80 colonnes).
    pub help: &'static str,
    /// Une valeur valide, pour les essais (vide pour un drapeau, ou pour un choix : toutes sont essayées).
    #[cfg_attr(not(test), allow(dead_code))]
    pub sample: &'static str,
}

impl Opt {
    /// L'option est suivie d'une valeur sur la ligne de commande.
    pub fn takes_value(&self) -> bool {
        !matches!(self.kind, Kind::Flag)
    }

    const fn new(name: &'static str, kind: Kind, tab: Tab, mode: Mode, default: &'static str, help: &'static str, sample: &'static str) -> Self {
        Self { name, off: None, kind, repeat: false, tab, mode, default, help, sample }
    }

    const fn off(mut self, off: &'static str) -> Self {
        self.off = Some(off);
        self
    }

    const fn repeat(mut self) -> Self {
        self.repeat = true;
        self
    }
}

use Kind::{Choice, Flag, Hex, Number, Path, Text};
use Mode::{Live, Restart};
use PathKind::{Dir, File, Output};

const fn opt(name: &'static str, kind: Kind, tab: Tab, mode: Mode, default: &'static str, help: &'static str, sample: &'static str) -> Opt {
    Opt::new(name, kind, tab, mode, default, help, sample)
}

/// Les options réglables, dans l'ordre d'affichage de chaque onglet.
pub const OPTIONS: &[Opt] = &[
    // — Media —
    opt("--launch-dir", Path(Dir), Tab::Media, Live, "current directory", "Folder the Launch tab lists: games, zipped demos, programs", "~/demos"),
    opt("--mount", Path(Dir), Tab::Media, Restart, "program's directory", "Host directory mounted as C:", "dir"),
    opt("--mount-parent", Flag, Tab::Media, Restart, "off", "Mount the program's parent as C: (exe in bin/, data in ../data)", ""),
    opt("--fda", Path(File), Tab::Media, Live, "none", "Floppy image(s) for A: (several: swap with Ctrl+Alt+D)", "a.img").repeat(),
    opt("--fdb", Path(File), Tab::Media, Restart, "none", "Floppy image for B:", "b.img"),
    opt("--hda", Path(File), Tab::Media, Restart, "none", "Hard disk image for C:", "c.img"),
    opt("--cdrom", Path(File), Tab::Media, Live, "none", "CD-ROM image (.iso, or .cue with BIN and audio tracks)", "d.iso"),
    opt("--boot", Flag, Tab::Media, Restart, "off", "Boot from the disk images instead of the built-in DOS", ""),
    // — Machine —
    opt("--mips", Number { min: 0.0, max: 100_000.0 }, Tab::Machine, Live, "full speed", "Throttle to N million instructions per second (0: full speed)", "200"),
    opt("--mem", Number { min: 2.0, max: 4000.0 }, Tab::Machine, Restart, "64", "Total memory in MB", "64"),
    opt("--ems", Number { min: 0.0, max: 32.0 }, Tab::Machine, Restart, "4", "EMS memory in MB, in addition (0 to 32)", "4"),
    opt("--no-xms", Flag, Tab::Machine, Restart, "off", "No XMS driver (programs that refuse one)", ""),
    opt("--dos-version", Text, Tab::Machine, Restart, "5.00", "DOS version reported to programs (some insist on 6.22)", "6.22"),
    opt("--loadfix", Number { min: 0.0, max: 512.0 }, Tab::Machine, Restart, "0", "KB kept below programs, as DOS LOADFIX does (they load higher)", "64"),
    opt("--tsc", Number { min: 0.0, max: 10_000.0 }, Tab::Machine, Restart, "host", "Clock that RDTSC shows, in MHz (no slow-down)", "200"),
    opt("--unreal", Flag, Tab::Machine, Restart, "off", "4 GB data segments in real mode (programs that write past 64 KB)", ""),
    opt("--dpmi", Flag, Tab::Machine, Restart, "auto", "Load a DPMI host (HDPMI32 from HX) before the program", "").off("--no-dpmi"),
    opt("--dos32a", Flag, Tab::Machine, Restart, "off", "DOS/32A even if --install-runtime installed DOS/4GW", ""),
    opt("--jit", Flag, Tab::Machine, Restart, "auto", "Dynamic translator: always on (--no-jit: off; auto by default)", "").off("--no-jit"),
    opt("--no-pit-yield", Flag, Tab::Machine, Restart, "off", "Keep the CPU during timer-counter reads (random-source programs)", ""),
    opt("--realtime", Flag, Tab::Machine, Restart, "on", "Ask for real-time priority (--no-realtime: normal priority)", "").off("--no-realtime"),
    opt("--no-profile", Flag, Tab::Machine, Restart, "off", "Ignore the known settings of the program (its profile)", ""),
    opt("--set", Text, Tab::Machine, Restart, "none", "DOS environment variable NAME=VALUE (repeatable)", "A=B").repeat(),
    // — Sound —
    opt("--sb", Choice(&["16", "pro2", "pro", "pro1", "ess"]), Tab::Sound, Restart, "16", "Sound card: Sound Blaster 16, Pro 2, Pro 1, or ESS AudioDrive", ""),
    opt("--gus", Flag, Tab::Sound, Restart, "off", "Gravis UltraSound (replaces the Sound Blaster unless --also-sb)", "").off("--no-gus"),
    opt("--gus-base", Hex { min: 0x200, max: 0x3F0, step: 0x10 }, Tab::Sound, Restart, "240", "GUS port base (220 for programs that hard-code it)", "220"),
    opt("--also-sb", Flag, Tab::Sound, Restart, "off", "Keep the Sound Blaster with the GUS", ""),
    opt("--opl", Choice(&["opl2", "dualopl2", "opl3", "cqm", "esfm"]), Tab::Sound, Restart, "card's own", "FM chip, instead of the card's own", ""),
    opt("--midi", Choice(&["opl3", "off"]), Tab::Sound, Restart, "opl3", "General MIDI music (MPU-401) played on FM chips, or not played", ""),
    opt("--midi-bank", Number { min: 0.0, max: 999.0 }, Tab::Sound, Restart, "58", "FM instrument bank (--midi-bank list prints the banks)", "58"),
    opt("--midi-out", Path(Output), Tab::Sound, Restart, "none", "Record the MIDI music sent to the MPU-401 (.mid)", "out.mid"),
    // — Video —
    opt("--fullscreen", Flag, Tab::Video, Live, "off", "Window, full screen from the start (Ctrl+Alt+F at any time)", ""),
    opt("--vbe1", Flag, Tab::Video, Restart, "off", "VESA 1.2 card: banked windows only, no linear framebuffer", ""),
    opt("--vbe3", Flag, Tab::Video, Restart, "off", "VESA 3.0 card (default 2.0), for programs that require it", ""),
    opt("--vram", Number { min: 2.0, max: 16.0 }, Tab::Video, Restart, "16", "Video memory reported in MB (some programs overflow with more)", "4"),
    opt("--truecolor", Choice(&["24", "32", "24-only"]), Tab::Video, Restart, "24", "Bits per pixel of the VESA 1.2 true-colour modes", ""),
    opt("--ddraw", Choice(&["auto", "hx", "wine"]), Tab::Video, Restart, "auto", "DirectDraw of Win32 programs: HX (2D) or wine9x (Direct3D)", ""),
    opt("--glsl", Flag, Tab::Video, Restart, "on", "OpenGL of Win32 programs: offer GLSL (--no-glsl: ARB programs)", "").off("--no-glsl"),
    opt("--font", Path(File), Tab::Video, Restart, "built-in 8x16", "PSF font for text mode", "f.psf"),
    // — Input —
    opt("--keyboard", Choice(&["auto", "us", "fr", "de", "uk", "es", "it"]), Tab::Input, Restart, "auto", "Keyboard layout of the DOS (auto: the host's)", ""),
    opt("--menu-key", Text, Tab::Input, Restart, "M", "Letter of the menu shortcut (Ctrl+Alt+letter)", "M"),
    opt("--key-hold", Number { min: 1.0, max: 2000.0 }, Tab::Input, Restart, "40", "Shortest key press, in ms (slow menus)", "200"),
    opt("--keys", Text, Tab::Input, Restart, "none", "Scripted keyboard instead of the terminal, then end of session", "{enter}"),
    // — Network —
    opt("--net", Flag, Tab::Network, Restart, "off", "NE2000 network card (300h, IRQ 3) with user-mode NAT", ""),
    opt("--net-fwd", Text, Tab::Network, Restart, "none", "Forward a host port to the guest: tcp:HOST:GUEST (implies --net)", "tcp:8080:80").repeat(),
    // — Capture —
    opt("--shot", Path(Output), Tab::Capture, Restart, "none", "Screenshot when the program ends (.png)", "s.png"),
    opt("--shot-every", Number { min: 0.001, max: 86_400.0 }, Tab::Capture, Restart, "off", "With --shot: also a screenshot every S seconds", "5"),
    opt("--wav", Path(Output), Tab::Capture, Restart, "none", "Record the sound to a file (without a window)", "s.wav"),
    opt("--video", Path(Output), Tab::Capture, Restart, "none", "Record the screen and sound to a video file (needs ffmpeg)", "v.mkv"),
    opt("--video-profile", Choice(&["debug", "standard", "youtube-1080", "youtube-1440", "youtube-4k", "lossless"]), Tab::Capture, Restart, "debug", "Video size and quality: debug, youtube-4k, lossless", ""),
    opt("--video-fps", Choice(&["70", "60", "30"]), Tab::Capture, Restart, "70", "Video frames per second (70: the speed of VGA 320x200)", ""),
    opt("--video-encoder", Choice(&["software", "hardware"]), Tab::Capture, Restart, "software", "Video encoder: software (x264) or the graphics card (VAAPI)", ""),
    opt("--video-scale", Choice(&["sharp", "smooth"]), Tab::Capture, Restart, "sharp", "Video enlargement: sharp whole pixels, or smooth (bicubic)", ""),
    opt("--screen", Flag, Tab::Capture, Restart, "off", "Print the text screen when the program ends", ""),
    opt("--stats", Flag, Tab::Capture, Restart, "off", "Machine counters at the end (exits, emulated VRAM…)", ""),
    // — Advanced —
    opt("--trace-int", Flag, Tab::Advanced, Restart, "off", "Log of interrupts serviced by the host", ""),
    opt("--trace-io", Flag, Tab::Advanced, Restart, "off", "Report I/O ports with no device", ""),
    opt("--debug", Flag, Tab::Advanced, Restart, "off", "Debugger (registers, memory, single step)", ""),
    opt("--limit", Number { min: 0.001, max: 86_400.0 }, Tab::Advanced, Restart, "none", "Stop after S seconds, with registers and code at CS:IP", "10"),
    opt("--no-interp", Flag, Tab::Advanced, Restart, "off", "No interpreter bursts (to measure what the interpreter brings)", ""),
];

/// Options de l'aide qui ne sont pas des réglages : fichier de configuration,
/// actions qui impriment puis quittent, mode d'affichage (l'interface existe
/// déjà en fenêtre), mesures.
#[cfg(test)]
pub const NOT_SETTINGS: &[&str] = &[
    "--config", "--help", "-h", "--version", "--binfmt", "--install-runtime", "--launcher", "--back-to", "--launch-note", "--ui-script", "--doc-options", "--window", "--window-auto", "--term", "--bench", "--throttle", "--remap",
];

/// Les options de l'onglet `tab` en tableau Markdown (pour le wiki : `bare86 --doc-options`).
pub fn markdown() -> String {
    let mut out = String::new();
    for tab in Tab::ALL {
        out.push_str(&format!("### {}\n\n| Option | Value | Default | Applies | What it does |\n|---|---|---|---|---|\n", tab.title()));
        for o in in_tab(tab) {
            let name = match o.off {
                Some(off) => format!("`{}`, `{off}`", o.name),
                None => format!("`{}`", o.name),
            };
            let value = match o.kind {
                Kind::Flag => "none".to_string(),
                Kind::Choice(list) => list.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(" \\| "),
                Kind::Number { min, max } => format!("number, {min} to {max}"),
                Kind::Hex { min, max, .. } => format!("hexadecimal, {min:X} to {max:X}"),
                Kind::Text => "text".to_string(),
                Kind::Path(PathKind::Dir) => "folder".to_string(),
                Kind::Path(PathKind::File) => "file".to_string(),
                Kind::Path(PathKind::Output) => "file to create".to_string(),
            };
            let value = if o.repeat { format!("{value}, repeatable") } else { value };
            let applies = if o.mode == Mode::Live { "at once" } else { "next start" };
            out.push_str(&format!("| {name} | {value} | {} | {applies} | {} |\n", o.default, o.help));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
pub fn find(name: &str) -> Option<&'static Opt> {
    OPTIONS.iter().find(|o| o.name == name || o.off == Some(name))
}

pub fn in_tab(tab: Tab) -> impl Iterator<Item = &'static Opt> {
    OPTIONS.iter().filter(move |o| o.tab == tab)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Mots `--option` (et `-h`) cités par le texte d'aide.
    fn usage_options() -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        for w in crate::USAGE.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
            if w.starts_with("--") && w.len() > 2 && !w.ends_with('-') {
                found.insert(w.to_string());
            }
        }
        // « -h | --help » est géré par l'analyseur sans figurer dans l'aide.
        found.insert("-h".into());
        found.insert("--help".into());
        found.insert("--version".into());
        found
    }

    fn table_names() -> BTreeSet<String> {
        let mut s: BTreeSet<String> = OPTIONS.iter().flat_map(|o| std::iter::once(o.name).chain(o.off)).map(String::from).collect();
        s.extend(NOT_SETTINGS.iter().map(|n| n.to_string()));
        s
    }

    #[test]
    fn table_and_usage_name_the_same_options() {
        let usage = usage_options();
        let table = table_names();
        let missing: Vec<_> = usage.difference(&table).collect();
        let stale: Vec<_> = table.difference(&usage).collect();
        assert!(missing.is_empty(), "in the help, not in the table: {missing:?}");
        assert!(stale.is_empty(), "in the table, not in the help: {stale:?}");
    }

    /// La page « Options by tab » du wiki est engendrée par `bare86 --doc-options` : elle ne doit pas diverger.
    #[test]
    fn the_wiki_options_page_is_up_to_date() {
        let page = include_str!("../docs/wiki/Options-by-tab.md");
        let (a, b) = (page.find("<!-- options:begin -->\n").unwrap() + 23, page.find("\n<!-- options:end -->").unwrap());
        assert_eq!(&page[a..b], markdown().trim_end_matches('\n'), "regenerate with: bare86 --doc-options");
    }

    #[test]
    fn no_duplicates() {
        let mut seen = BTreeSet::new();
        for o in OPTIONS {
            for n in std::iter::once(o.name).chain(o.off) {
                assert!(seen.insert(n), "{n} twice");
            }
        }
        assert!(NOT_SETTINGS.iter().all(|n| find(n).is_none()), "a non-setting is also in the table");
    }

    #[test]
    fn value_options_agree_with_the_argument_scanner() {
        let mut from_table: Vec<&str> = OPTIONS.iter().filter(|o| o.takes_value()).map(|o| o.name).chain(["--config", "--ui-script", "--back-to", "--launch-note"]).collect();
        from_table.sort_unstable();
        let mut known = crate::profiles::VALUE_OPTIONS.to_vec();
        known.sort_unstable();
        assert_eq!(from_table, known);
    }

    #[test]
    fn entries_are_well_formed() {
        for o in OPTIONS {
            assert!(o.name.starts_with("--"), "{}", o.name);
            assert!(!o.help.is_empty() && !o.help.contains('\n'), "{}: help", o.name);
            assert!(o.help.chars().count() <= 76, "{}: help of {} characters", o.name, o.help.chars().count());
            assert!(!o.default.is_empty(), "{}: default", o.name);
            assert!(o.off.is_none() || o.kind == Kind::Flag, "{}: only a flag has an opposite", o.name);
            match o.kind {
                Kind::Flag => assert!(o.sample.is_empty(), "{}", o.name),
                Kind::Choice(v) => assert!(v.len() >= 2 && o.sample.is_empty(), "{}", o.name),
                _ => assert!(!o.sample.is_empty(), "{}: sample", o.name),
            }
            if let Kind::Number { min, max } = o.kind {
                assert!(min < max, "{}", o.name);
            }
        }
        // Chaque onglet a au moins une option.
        for t in Tab::ALL {
            assert!(in_tab(t).next().is_some(), "{t:?} is empty");
        }
    }

    /// Chaque forme de la table est acceptée par l'analyseur d'arguments : le
    /// vrai binaire reçoit l'option puis `--help` (qui n'est atteint que si
    /// l'option est valide). Ignoré si le binaire n'est pas construit.
    #[test]
    fn the_real_parser_accepts_every_form() {
        let Ok(exe) = std::env::current_exe() else { return };
        let Some(bin) = exe.parent().and_then(|p| p.parent()).map(|p| p.join("bare86")).filter(|p| p.is_file()) else {
            eprintln!("bare86 binary not built: skipped");
            return;
        };
        let dir = std::env::temp_dir().join(format!("bare86-options-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut failures = Vec::new();
        let mut try_args = |args: &[&str]| {
            let out = std::process::Command::new(&bin)
                .args(args)
                .arg("--help")
                .current_dir(&dir)
                .env("HOME", &dir)
                .env("XDG_CONFIG_HOME", &dir)
                .output()
                .expect("run bare86");
            if !out.status.success() || !String::from_utf8_lossy(&out.stdout).starts_with("usage:") {
                failures.push(format!("{args:?}: {}", String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("")));
            }
        };
        for o in OPTIONS {
            match o.kind {
                Kind::Flag => {
                    try_args(&[o.name]);
                    if let Some(off) = o.off {
                        try_args(&[off]);
                    }
                }
                Kind::Choice(values) => values.iter().for_each(|v| try_args(&[o.name, v])),
                _ => try_args(&[o.name, o.sample]),
            }
        }
        std::fs::remove_dir_all(&dir).ok();
        assert!(failures.is_empty(), "refused by the real parser:\n{}", failures.join("\n"));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Clavier : scancodes du jeu 1 et mots clavier du BIOS
//! (scancode << 8 | ASCII), tels que les rend INT 16h. Les touches sont
//! envoyées par position physique (scancodes) ; la disposition (US, FR, DE…)
//! dit quel caractère chacune donne, comme KEYB sous DOS.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Touches à caractère, dans l'ordre des tables d'une disposition : `, 1–0 - =,
/// QWERTY…, ASDF…, `\`, ZXCV…, touche ISO (`<>`).
const SCANS: [u8; 47] = [
    0x29, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
    0x19, 0x1A, 0x1B, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32,
    0x33, 0x34, 0x35,
];
const ISO_KEY: u8 = 0x56;
const TABLE_LEN: usize = 0x57;

/// Une disposition : 48 caractères par table (espaces ignorés, `∅` : rien), en Unicode, convertis en CP437.
struct Layout {
    name: &'static str,
    normal: &'static str,
    shift: &'static str,
    altgr: &'static str,
}

const NONE: &str = "∅ ∅∅∅∅∅∅∅∅∅∅∅∅ ∅∅∅∅∅∅∅∅∅∅∅∅ ∅∅∅∅∅∅∅∅∅∅∅ ∅ ∅∅∅∅∅∅∅∅∅∅ ∅";

const LAYOUTS: &[Layout] = &[
    Layout {
        name: "us",
        normal: "` 1234567890-= qwertyuiop[] asdfghjkl;' \\ zxcvbnm,./ \\",
        shift: "~ !@#$%^&*()_+ QWERTYUIOP{} ASDFGHJKL:\" | ZXCVBNM<>? |",
        altgr: NONE,
    },
    Layout {
        name: "fr",
        normal: "² &é\"'(-è_çà)= azertyuiop^$ qsdfghjklmù * wxcvbn,;:! <",
        shift: "∅ 1234567890°+ AZERTYUIOP¨£ QSDFGHJKLM% µ WXCVBN?./§ >",
        altgr: "∅ ∅~#{[|`\\^@]} ∅∅∅∅∅∅∅∅∅∅∅∅ ∅∅∅∅∅∅∅∅∅∅∅ ∅ ∅∅∅∅∅∅∅∅∅∅ ∅",
    },
    Layout {
        name: "de",
        normal: "^ 1234567890ß´ qwertzuiopü+ asdfghjklöä # yxcvbnm,.- <",
        shift: "° !\"§$%&/()=?` QWERTZUIOPÜ* ASDFGHJKLÖÄ ' YXCVBNM;:_ >",
        altgr: "∅ ∅²³∅∅∅{[]}\\∅ @∅∅∅∅∅∅∅∅∅∅~ ∅∅∅∅∅∅∅∅∅∅∅ ∅ ∅∅∅∅∅∅µ∅∅∅ |",
    },
    Layout {
        name: "uk",
        normal: "` 1234567890-= qwertyuiop[] asdfghjkl;' # zxcvbnm,./ \\",
        shift: "¬ !\"£$%^&*()_+ QWERTYUIOP{} ASDFGHJKL:@ ~ ZXCVBNM<>? |",
        altgr: NONE,
    },
    Layout {
        name: "es",
        normal: "º 1234567890'¡ qwertyuiop`+ asdfghjklñ´ ç zxcvbnm,.- <",
        shift: "ª !\"·$%&/()=?¿ QWERTYUIOP^* ASDFGHJKLÑ¨ Ç ZXCVBNM;:_ >",
        altgr: "\\ |@#~∅¬∅∅∅∅∅∅ ∅∅∅∅∅∅∅∅∅∅[] ∅∅∅∅∅∅∅∅∅∅{ } ∅∅∅∅∅∅∅∅∅∅ ∅",
    },
    Layout {
        name: "it",
        normal: "\\ 1234567890'ì qwertyuiopè+ asdfghjklòà ù zxcvbnm,.- <",
        shift: "| !\"£$%&/()=?^ QWERTYUIOPé* ASDFGHJKLç° § ZXCVBNM;:_ >",
        altgr: "∅ ∅∅∅∅∅∅∅∅∅∅∅∅ ∅∅∅∅∅∅∅∅∅∅[] ∅∅∅∅∅∅∅∅∅@# ∅ ∅∅∅∅∅∅∅∅∅∅ ∅",
    },
];

/// Noms des dispositions connues.
pub fn layout_names() -> Vec<&'static str> {
    LAYOUTS.iter().map(|l| l.name).collect()
}

/// Caractère Unicode → octet CP437 ; 0 s'il n'y est pas.
pub fn to_cp437(c: char) -> u8 {
    if c.is_ascii() && c != '\0' {
        return c as u8;
    }
    (0x80..=0xFFu8).find(|&b| crate::bios::cp437(b) == c).unwrap_or(0)
}

/// Les trois tables d'une disposition, indexées par scancode.
struct Tables {
    normal: [u8; TABLE_LEN],
    shift: [u8; TABLE_LEN],
    altgr: [u8; TABLE_LEN],
}

fn build(l: &Layout) -> Tables {
    // Touches sans disposition : Échap, Retour arrière, Tab, Entrée, étoile du pavé, espace.
    let mut t = Tables { normal: [0; TABLE_LEN], shift: [0; TABLE_LEN], altgr: [0; TABLE_LEN] };
    for (scan, ch) in [(0x01, 0x1B), (0x0E, 0x08), (0x0F, b'\t'), (0x1C, b'\r'), (0x37, b'*'), (0x39, b' ')] {
        t.normal[scan] = ch;
        t.shift[scan] = ch;
    }
    let fill = |dst: &mut [u8; TABLE_LEN], src: &str| {
        let chars: Vec<char> = src.chars().filter(|c| !c.is_whitespace()).collect();
        assert_eq!(chars.len(), 48, "layout {}", l.name);
        for (&scan, &c) in SCANS.iter().chain(&[ISO_KEY]).zip(&chars) {
            dst[usize::from(scan)] = if c == '∅' { 0 } else { to_cp437(c) };
        }
    };
    fill(&mut t.normal, l.normal);
    fill(&mut t.shift, l.shift);
    fill(&mut t.altgr, l.altgr);
    t
}

static ACTIVE: AtomicUsize = AtomicUsize::new(0);

fn tables() -> &'static Tables {
    static ALL: std::sync::OnceLock<Vec<Tables>> = std::sync::OnceLock::new();
    &ALL.get_or_init(|| LAYOUTS.iter().map(build).collect())[ACTIVE.load(Ordering::Relaxed)]
}

/// Choisit la disposition (`us` par défaut) ; `Err` si elle est inconnue.
pub fn set_layout(name: &str) -> Result<(), String> {
    let name = match name {
        "gb" => "uk",
        n => n,
    };
    match LAYOUTS.iter().position(|l| l.name == name) {
        Some(i) => {
            ACTIVE.store(i, Ordering::Relaxed);
            Ok(())
        }
        None => Err(format!("unknown keyboard layout {name:?} (one of: auto, {})", layout_names().join(", "))),
    }
}

/// Disposition du clavier de l'utilisateur (nom XKB, ex. `fr`), d'après l'environnement puis la configuration
/// du système ; `None` si rien n'est trouvé ou si elle n'a pas de table.
pub fn detect() -> Option<&'static str> {
    // « fr,us », « fr(mac) », `"fr"` : le premier nom.
    let first = |v: &str| {
        let v = v.trim().trim_matches('"');
        let end = v.find([',', '(', '"', ' ']).unwrap_or(v.len());
        Some(v[..end].to_ascii_lowercase()).filter(|s| !s.is_empty())
    };
    // `CLÉ=valeur` ou `CLÉ="valeur"` d'un fichier de configuration.
    let from_file = |path: &str, key: &str| {
        let text = std::fs::read_to_string(path).ok()?;
        text.lines().find_map(|l| first(l.trim().strip_prefix(key)?.strip_prefix('=')?))
    };
    let mut found: Vec<String> = Vec::new();
    found.extend(std::env::var("XKB_DEFAULT_LAYOUT").ok().and_then(|v| first(&v)));
    found.extend(from_file("/etc/vconsole.conf", "XKBLAYOUT"));
    found.extend(from_file("/etc/default/keyboard", "XKBLAYOUT"));
    // Fichiers de Xorg : `Option "XkbLayout" "fr"`.
    if let Ok(dir) = std::fs::read_dir("/etc/X11/xorg.conf.d") {
        for f in dir.flatten() {
            let text = std::fs::read_to_string(f.path()).unwrap_or_default();
            found.extend(text.lines().find_map(|l| {
                let rest = l.trim().strip_prefix("Option")?.trim_start().strip_prefix("\"XkbLayout\"")?;
                first(rest)
            }));
        }
    }
    found.extend(from_file("/etc/vconsole.conf", "KEYMAP"));
    found.into_iter().map(|n| if n == "gb" { "uk".to_string() } else { n }).find_map(|n| LAYOUTS.iter().find(|l| l.name == n).map(|l| l.name))
}

/// Bits de l'état des touches de modification (BDA 0417h).
pub const RSHIFT: u8 = 1 << 0;
pub const LSHIFT: u8 = 1 << 1;
pub const CTRL: u8 = 1 << 2;
pub const ALT: u8 = 1 << 3;
pub const CAPS: u8 = 1 << 6;
/// Alt de droite (AltGr), dans `KB_FLAG_3` du BDA (0496h).
pub const ALTGR: u8 = 1 << 3;

/// Bit d'état d'une touche de modification (appui / relâchement suivis).
pub fn modifier(scan: u8) -> Option<u8> {
    match scan {
        0x2A => Some(LSHIFT),
        0x36 => Some(RSHIFT),
        0x1D => Some(CTRL),
        0x38 => Some(ALT),
        _ => None,
    }
}

/// Mot clavier pour l'appui sur `scan` selon l'état `shift` ; `None` pour
/// les touches sans caractère ni code étendu (verrouillages, modificateurs).
#[cfg(test)]
pub fn key_word(scan: u8, shift: u8) -> Option<u16> {
    key_word_altgr(scan, shift, false)
}

/// Comme `key_word`, avec AltGr (Alt de droite) enfoncé ou non : il donne le troisième caractère de la touche,
/// à défaut de quoi il compte comme Alt.
pub fn key_word_altgr(scan: u8, shift: u8, altgr: bool) -> Option<u16> {
    let s = u16::from(scan) << 8;
    let shifted = shift & (LSHIFT | RSHIFT) != 0;
    match scan {
        // F1–F10 : codes étendus 3Bh, 54h (Maj), 5Eh (Ctrl), 68h (Alt).
        0x3B..=0x44 => {
            let base = if shift & ALT != 0 {
                0x68
            } else if shift & CTRL != 0 {
                0x5E
            } else if shifted {
                0x54
            } else {
                0x3B
            };
            Some(u16::from(base + scan - 0x3B) << 8)
        }
        // F11, F12.
        0x57 | 0x58 => Some(u16::from(scan + 0x2E) << 8),
        0x4A => Some(s | u16::from(b'-')),
        0x4E => Some(s | u16::from(b'+')),
        // Pavé : flèches, Origine, Fin, Pg, Inser, Suppr (sans Verr Num).
        0x47..=0x53 => Some(s),
        0x0F if shifted => Some(s),
        _ => {
            let t = tables();
            let i = usize::from(scan);
            let (ch, sh, ag) = (*t.normal.get(i)?, t.shift[i], t.altgr[i]);
            if ch == 0 && sh == 0 && ag == 0 {
                return None;
            }
            if altgr && ag != 0 {
                return Some(s | u16::from(ag));
            }
            if shift & ALT != 0 {
                return Some(s);
            }
            if shift & CTRL != 0 {
                return match ch {
                    b'a'..=b'z' => Some(s | u16::from(ch & 0x1F)),
                    b'\r' => Some(s | 0x0A),
                    0x08 => Some(s | 0x7F),
                    0x1B => Some(s | 0x1B),
                    _ => None,
                };
            }
            let caps = shift & CAPS != 0 && ch.is_ascii_alphabetic();
            Some(s | u16::from(if shifted != caps { sh } else { ch }))
        }
    }
}

/// Mot clavier pour un caractère tapé au terminal (recherche inverse).
pub fn char_word(c: u8) -> Option<u16> {
    let at = |i: usize| Some(((i as u16) << 8) | u16::from(c));
    match c {
        b'\n' => return Some(0x1C0D),
        0x7F => return Some(0x0E08),
        0 => return None,
        _ => {}
    }
    let t = tables();
    for table in [&t.normal, &t.shift, &t.altgr] {
        if let Some(i) = table.iter().position(|&x| x == c) {
            return at(i);
        }
    }
    if (1..=26).contains(&c) {
        return t.normal.iter().position(|&x| x == b'a' + c - 1).and_then(at);
    }
    None
}

/// Scancodes (appui, relâchement) d'un caractère tapé au terminal, avec Maj,
/// AltGr (E0h 38h) ou Ctrl autour si le caractère l'exige.
pub fn text_scancodes(c: u8) -> Vec<u8> {
    let Some(w) = char_word(c) else { return Vec::new() };
    let scan = (w >> 8) as u8;
    let ascii = w as u8;
    let t = tables();
    let i = usize::from(scan);
    let (pre, post): (&[u8], &[u8]) = if ascii != 0 && t.normal[i] != ascii && t.shift[i] == ascii {
        (&[0x2A], &[0xAA])
    } else if ascii != 0 && t.normal[i] != ascii && t.altgr[i] == ascii {
        (&[0xE0, 0x38], &[0xE0, 0xB8])
    } else if (1..=26).contains(&ascii) && !matches!(ascii, 0x08 | 0x09 | 0x0D) {
        (&[0x1D], &[0x9D])
    } else {
        (&[], &[])
    };
    let mut v = pre.to_vec();
    v.extend([scan, scan | 0x80]);
    v.extend(post);
    v
}

/// État du clavier suivi à la main, pour qui lit les scancodes sans le BIOS (le shell de l'hôte) : un octet à la
/// fois, rend le caractère de l'appui.
#[derive(Default)]
pub struct KeyState {
    shift: u8,
    e0: bool,
    altgr: bool,
}

impl KeyState {
    pub fn key(&mut self, code: u8) -> Option<u8> {
        if code == 0xE0 {
            self.e0 = true;
            return None;
        }
        let extended = std::mem::take(&mut self.e0);
        let (scan, make) = (code & 0x7F, code & 0x80 == 0);
        if extended && scan == 0x38 {
            self.altgr = make;
        }
        if let Some(bit) = modifier(scan) {
            self.shift = if make { self.shift | bit } else { self.shift & !bit };
            None
        } else if make {
            key_word_altgr(scan, self.shift, self.altgr).map(|w| w as u8)
        } else {
            None
        }
    }
}

/// Journal des touches (`BARE86_KEYLOG=1`, diagnostic) : touches de la
/// fenêtre et octets livrés au contrôleur clavier.
pub fn keylog() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BARE86_KEYLOG").is_some())
}

/// Script de touches pour `--keys` : texte tapé tel quel, touches nommées
/// entre accolades (`{enter}`, `{esc}`, `{f1}`, `{up}`, `{alt+f}`,
/// `{ctrl+c}`…), pauses (`{wait:500}`, en ms), vitesse (`{speed:25}` en
/// MIPS, `{speed:max}`), disquette suivante (`{disk}`), disquette ou CD
/// choisis (`{fda:IMAGE}`, `{cd:IMAGE}`, `{cd:}` pour éjecter), souris
/// (`{mouse:dx,dy,boutons}`), attente
/// d'un texte à l'écran (`{until:Press a key}`), touche maintenue
/// (`{press:up}` … `{release:up}`), `{{` pour une accolade. Une
/// fin de session suit le script.
pub fn parse_script(spec: &str) -> Result<Vec<crate::host::InputEvent>, String> {
    use crate::host::InputEvent::{Key, Quit, Text};
    let mut out = Vec::new();
    let mut rest = spec.as_bytes();
    while let Some((&c, tail)) = rest.split_first() {
        rest = tail;
        if c != b'{' || rest.first() == Some(&b'{') {
            if c == b'{' {
                rest = &rest[1..];
            }
            out.push(Text(if c == b'\n' { b'\r' } else { c }));
            continue;
        }
        let end = rest.iter().position(|&c| c == b'}').ok_or("\"{\" without \"}\"")?;
        let raw = String::from_utf8_lossy(&rest[..end]).into_owned();
        let name = raw.to_ascii_lowercase();
        rest = &rest[end + 1..];
        if let Some(ms) = name.strip_prefix("wait:") {
            out.push(crate::host::InputEvent::Wait(ms.parse().map_err(|_| format!("invalid duration: {ms}"))?));
            continue;
        }
        if name.starts_with("until:") {
            out.push(crate::host::InputEvent::Until(raw["until:".len()..].to_string()));
            continue;
        }
        if let Some(v) = name.strip_prefix("mouse:") {
            let n: Vec<i32> = v.split(',').map(|x| x.trim().parse().map_err(|_| format!("mouse: {v}"))).collect::<Result<_, _>>()?;
            let [dx, dy, buttons] = n[..] else { return Err(format!("mouse: dx,dy,buttons expected ({v})")) };
            out.push(crate::host::InputEvent::Mouse { dx, dy, buttons: buttons as u8 });
            continue;
        }
        if name == "disk" {
            out.push(crate::host::InputEvent::NextDisk);
            continue;
        }
        if name.starts_with("fda:") {
            out.push(crate::host::InputEvent::InsertFloppy(raw["fda:".len()..].into()));
            continue;
        }
        if name.starts_with("cd:") {
            let path = &raw["cd:".len()..];
            out.push(crate::host::InputEvent::InsertCd((!path.is_empty()).then(|| path.into())));
            continue;
        }
        // Enregistrement vidéo en cours de session, avec les réglages par défaut (profil debug) : `{record:F.mkv}`, `{record-stop}`.
        if name.starts_with("record:") && raw.len() > "record:".len() {
            out.push(crate::host::InputEvent::Record(Some(crate::video::Settings::from_values(&raw["record:".len()..], "", "", "", ""))));
            continue;
        }
        if name == "record-stop" {
            out.push(crate::host::InputEvent::Record(None));
            continue;
        }
        if let Some(v) = name.strip_prefix("speed:") {
            let mips = if v == "max" { None } else { Some(v.parse().map_err(|_| format!("invalid speed: {v}"))?) };
            out.push(crate::host::InputEvent::Speed(mips));
            continue;
        }
        // Touche enfoncée (`{press:up}`) ou relâchée (`{release:up}`)
        // seule : appui maintenu le temps des `{wait:…}` qui suivent.
        let (only, name) = match (name.strip_prefix("press:"), name.strip_prefix("release:")) {
            (Some(k), _) => (Some(true), k.to_string()),
            (_, Some(k)) => (Some(false), k.to_string()),
            _ => (None, name),
        };
        let (mods, key) = match name.rsplit_once('+') {
            Some((m, k)) => (m.to_string(), k.to_string()),
            None => (String::new(), name.clone()),
        };
        let scan = match key.as_str() {
            "enter" => 0x1C,
            "esc" => 0x01,
            "tab" => 0x0F,
            "bs" | "backspace" => 0x0E,
            "space" => 0x39,
            "up" => 0x48,
            "down" => 0x50,
            "left" => 0x4B,
            "right" => 0x4D,
            "home" => 0x47,
            "end" => 0x4F,
            "pgup" => 0x49,
            "pgdn" => 0x51,
            "ins" => 0x52,
            "del" => 0x53,
            k if k.len() == 1 => {
                let ch = k.as_bytes()[0];
                tables().normal.iter().position(|&x| x == ch && ch != 0).ok_or(format!("unknown key: {k}"))? as u8
            }
            k if k.starts_with('f') => match k[1..].parse::<u8>() {
                Ok(n @ 1..=10) => 0x3A + n,
                Ok(11) => 0x57,
                Ok(12) => 0x58,
                _ => return Err(format!("unknown key: {k}")),
            },
            k => return Err(format!("unknown key: {k}")),
        };
        let mods: Vec<u8> = mods
            .split('+')
            .filter(|m| !m.is_empty())
            .map(|m| match m {
                "alt" => Ok(0x38),
                "ctrl" => Ok(0x1D),
                "shift" => Ok(0x2A),
                _ => Err(format!("unknown modifier: {m}")),
            })
            .collect::<Result<_, _>>()?;
        // Flèches et pavé de navigation : touches étendues du clavier MF2
        // (préfixe E0h), distinctes de leurs doubles du pavé numérique.
        let extended = matches!(key.as_str(), "up" | "down" | "left" | "right" | "home" | "end" | "pgup" | "pgdn" | "ins" | "del");
        if only != Some(false) {
            out.extend(mods.iter().map(|&m| Key(m)));
            if extended {
                out.push(Key(0xE0));
            }
            out.push(Key(scan));
        }
        if only != Some(true) {
            if extended {
                out.push(Key(0xE0));
            }
            out.push(Key(scan | 0x80));
            out.extend(mods.iter().rev().map(|&m| Key(m | 0x80)));
        }
    }
    out.push(Quit);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque disposition est complète, et la disposition française donne les caractères d'un AZERTY.
    #[test]
    fn layouts() {
        for l in LAYOUTS {
            build(l);
        }
        let fr = build(LAYOUTS.iter().find(|l| l.name == "fr").unwrap());
        assert_eq!((fr.normal[0x10], fr.normal[0x1E], fr.normal[0x32]), (b'a', b'q', b','));
        assert_eq!((fr.normal[0x03], fr.shift[0x03], fr.altgr[0x03]), (0x82, b'2', b'~'));
        assert_eq!((fr.normal[0x0B], fr.shift[0x0B], fr.altgr[0x0B]), (0x85, b'0', b'@'));
        assert_eq!((fr.normal[0x56], fr.shift[0x56]), (b'<', b'>'));
        assert_eq!(set_layout("xx").is_err(), true);
    }

    #[test]
    fn words() {
        assert_eq!(key_word(0x1E, 0), Some(0x1E61));
        assert_eq!(key_word(0x1E, LSHIFT), Some(0x1E41));
        assert_eq!(key_word(0x1E, CAPS | RSHIFT), Some(0x1E61));
        assert_eq!(key_word(0x1E, CTRL), Some(0x1E01));
        assert_eq!(key_word(0x1E, ALT), Some(0x1E00));
        assert_eq!(key_word(0x3B, 0), Some(0x3B00));
        assert_eq!(key_word(0x3C, ALT), Some(0x6900));
        assert_eq!(key_word(0x2A, 0), None);
        assert_eq!(char_word(b'H'), Some(0x2348));
        assert_eq!(char_word(b'\n'), Some(0x1C0D));
        assert_eq!(char_word(3), Some(0x2E03));
        assert_eq!(char_word(b'~'), Some(0x297E));
    }

    #[test]
    fn script() {
        use crate::host::InputEvent::{Key, Quit, Text};
        let ev = parse_script("a{alt+f}{{{enter}").unwrap();
        assert_eq!(ev, [Text(b'a'), Key(0x38), Key(0x21), Key(0xA1), Key(0xB8), Text(b'{'), Key(0x1C), Key(0x9C), Quit]);
        assert!(parse_script("{nope}").is_err());
        assert_eq!(parse_script("{wait:250}").unwrap(), [crate::host::InputEvent::Wait(250), Quit]);
    }

    #[test]
    fn text_to_scancodes() {
        assert_eq!(text_scancodes(b'a'), [0x1E, 0x9E]);
        assert_eq!(text_scancodes(b'A'), [0x2A, 0x1E, 0x9E, 0xAA]);
        assert_eq!(text_scancodes(b'\n'), [0x1C, 0x9C]);
        assert_eq!(text_scancodes(3), [0x1D, 0x2E, 0xAE, 0x9D]);
        assert_eq!(text_scancodes(b'*'), [0x37, 0xB7]);
    }
}

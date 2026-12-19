// SPDX-License-Identifier: GPL-3.0-or-later
//! Lecteurs : répertoires hôtes montés (comme `mount c` de DOSBox), chemins
//! DOS, noms 8.3 et recherche par motif.
//!
//! Un nom hôte valide en 8.3 est vu en majuscules ; les autres reçoivent
//! un nom court généré (`LONGNO~1.TXT`), stable tant que le répertoire ne
//! change pas. Les fichiers cachés hôtes (`.git`…) sont ignorés.

use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use super::vfs::{self, Meta};
use std::time::SystemTime;

pub const ERR_FILE_NOT_FOUND: u16 = 0x02;
pub const ERR_PATH_NOT_FOUND: u16 = 0x03;
pub const ERR_ACCESS_DENIED: u16 = 0x05;
pub const ERR_INVALID_DRIVE: u16 = 0x0F;
pub const ERR_NO_MORE_FILES: u16 = 0x12;
/// Lecteur non prêt (CD éjecté).
pub const ERR_NOT_READY: u16 = 0x15;

pub const ATTR_READONLY: u8 = 0x01;
pub const ATTR_VOLUME: u8 = 0x08;
pub const ATTR_DIR: u8 = 0x10;
pub const ATTR_ARCHIVE: u8 = 0x20;

pub struct OpenFile {
    pub file: vfs::VFile,
}

/// Périphériques reconnus dans les noms de fichiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Con,
    Nul,
    Aux,
    Prn,
    /// « EMMXXXX0 », le pilote EMS (présent si la machine a de l'EMS) : les
    /// programmes l'ouvrent pour vérifier sa présence (Second Reality).
    Ems,
}

fn device(name: &[u8], ems: bool) -> Option<Device> {
    let base = name.split(|&c| c == b'.').next().unwrap_or(name);
    Some(match base {
        b"CON" => Device::Con,
        b"EMMXXXX0" if ems => Device::Ems,
        b"NUL" => Device::Nul,
        b"AUX" | b"COM1" | b"COM2" | b"COM3" | b"COM4" => Device::Aux,
        b"PRN" | b"LPT1" | b"LPT2" | b"LPT3" => Device::Prn,
        _ => return None,
    })
}

fn valid_char(c: u8) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit() || c >= 0x80 || b"!#$%&'()-@^_`{}~".contains(&c)
}

/// Majuscules du DOS : ASCII et lettres accentuées de la page de code 437
/// (« ö » 94h devient « Ö » 99h : `ALKU.MÖH` s'ouvre aussi par `alku.mäh`).
fn oem_upper(s: &[u8]) -> Vec<u8> {
    s.iter()
        .map(|&c| match c {
            0x81 => 0x9A,
            0x82 => 0x90,
            0x84 => 0x8E,
            0x86 => 0x8F,
            0x87 => 0x80,
            0x91 => 0x92,
            0x94 => 0x99,
            0xA4 => 0xA5,
            _ => c.to_ascii_uppercase(),
        })
        .collect()
}

/// Composant DOS en majuscules, tronqué en 8.3 comme le fait DOS.
fn to_83(comp: &[u8]) -> Result<Vec<u8>, u16> {
    let up = oem_upper(comp);
    let (base, ext) = match up.iter().position(|&c| c == b'.') {
        Some(i) => (&up[..i], &up[i + 1..]),
        None => (&up[..], &[][..]),
    };
    // Blancs de fin du nom et de l'extension : le DOS les compare au remplissage du nom de
    // répertoire (11 octets), « CRACK   .DAT » désigne donc CRACK.DAT (Supra3d, SPID).
    let trim = |s: &[u8]| {
        let n = s.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
        s[..n].to_vec()
    };
    let (base, ext) = (trim(base), trim(ext));
    let (base, ext) = (&base[..], &ext[..]);
    let ok = |s: &[u8]| s.iter().all(|&c| valid_char(c) || c == b'?' || c == b'*');
    if base.is_empty() || !ok(base) || !ok(ext) || ext.contains(&b'.') {
        return Err(ERR_PATH_NOT_FOUND);
    }
    let mut out = base[..base.len().min(8)].to_vec();
    if !ext.is_empty() {
        out.push(b'.');
        out.extend_from_slice(&ext[..ext.len().min(3)]);
    }
    Ok(out)
}

/// Moitié haute de la page de code 437 (80h–FFh).
const CP437_HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

/// Caractère en octet CP437, s'il y figure.
fn cp437_byte(c: char) -> Option<u8> {
    if c.is_ascii() {
        return Some(c as u8);
    }
    CP437_HIGH.chars().position(|h| h == c).map(|i| 0x80 + i as u8)
}

/// Nom hôte en UTF-8 (« bär13.raw », extrait par un outil récent) traduit en CP437, la page de code des noms
/// DOS ; `None` s'il n'est pas de l'UTF-8 ou a un caractère hors de CP437.
fn utf8_to_oem(name: &[u8]) -> Option<Vec<u8>> {
    std::str::from_utf8(name).ok()?.chars().map(cp437_byte).collect()
}

/// Caractère d'un octet ANSI (CP1252, celui des programmes Windows).
fn ansi_char(c: u8) -> char {
    const CP1252_80: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
    match c {
        0..=0x7F => char::from(c),
        0x80..=0x9F => CP1252_80.chars().nth(usize::from(c - 0x80)).unwrap_or('?'),
        _ => char::from(c),
    }
}

/// Octet ANSI (CP1252, celui des programmes Windows) en CP437 : « ä » E4h devient 84h.
fn ansi_to_oem(c: u8) -> u8 {
    if c < 0x80 {
        return c;
    }
    cp437_byte(ansi_char(c)).unwrap_or(c)
}

/// Un composant long demandé par un programme (octets ANSI sous HX, OEM pour un programme DOS) désigne-t-il ce nom hôte
/// (UTF-8 accentué, « Bug élitres.jpg ») ? Casse indifférente, accents compris (« É » E9h/C9h, « Ä » 8Eh).
fn host_name_matches(host: &[u8], comp: &[u8]) -> bool {
    let Ok(host) = std::str::from_utf8(host) else { return false };
    if host.is_ascii() || comp.is_ascii() {
        return false;
    }
    let host = host.to_lowercase();
    let ansi: String = comp.iter().map(|&c| ansi_char(c)).collect();
    let oem: String = comp.iter().map(|&c| if c < 0x80 { char::from(c) } else { CP437_HIGH.chars().nth(usize::from(c - 0x80)).unwrap_or('?') }).collect();
    if host == ansi.to_lowercase() || host == oem.to_lowercase() {
        return true;
    }
    // Archive de Windows dont les noms (octets ANSI bruts) ont été lus comme de l'OEM à l'extraction (« SILMõ.BMP » devenu « SILM⌡.BMP ») :
    // le nom hôte, remis en octets CP437, est le nom ANSI demandé.
    utf8_to_oem(host.as_bytes()).is_some_and(|b| b.iter().map(|&c| ansi_char(c)).collect::<String>().to_lowercase() == ansi.to_lowercase())
}

/// Nom court d'une entrée égal au composant demandé : tel quel, ou, pour un programme Windows qui donne ses
/// noms en CP1252 (« b\xE4r13.raw » sous HX), une fois traduit en CP437.
fn short_matches(short: &[u8], comp: &[u8]) -> bool {
    short == comp || (comp.iter().any(|&c| c >= 0x80) && short == oem_upper(&comp.iter().map(|&c| ansi_to_oem(c)).collect::<Vec<_>>()))
}

/// Nom hôte vu par DOS s'il est déjà valide en 8.3. Octets ≥ 80h : un nom qui
/// n'est pas de l'UTF-8 (nom OEM d'une archive DOS) est pris tel quel, un nom
/// UTF-8 accentué est traduit en CP437 (sinon il reçoit un nom court généré).
fn native_83(name: &[u8]) -> Option<Vec<u8>> {
    let translated;
    let name = if !name.is_ascii() && std::str::from_utf8(name).is_ok() {
        translated = utf8_to_oem(name)?;
        &translated[..]
    } else {
        name
    };
    let up = oem_upper(name);
    if name == b"." || name == b".." {
        return None;
    }
    let (base, ext) = match up.iter().rposition(|&c| c == b'.') {
        Some(i) => (&up[..i], &up[i + 1..]),
        None => (&up[..], &[][..]),
    };
    let fits = !base.is_empty() && base.len() <= 8 && ext.len() <= 3 && !(up.ends_with(b"."));
    (fits && base.iter().chain(ext).all(|&c| valid_char(c))).then_some(up)
}

/// Une entrée de répertoire hôte, avec son nom court.
pub struct DirEntry {
    pub short: Vec<u8>,
    pub host: PathBuf,
    pub meta: Meta,
}

/// Entrées d'un répertoire hôte, triées, avec leurs noms courts.
pub fn list(dir: &Path) -> Vec<DirEntry> {
    let Ok(rd) = vfs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<(String, PathBuf, Meta)> = rd.into_iter().filter(|(n, _, _)| !n.starts_with('.')).collect();
    names.sort_by(|a, b| a.0.cmp(&b.0));
    let mut taken: Vec<Vec<u8>> = Vec::new();
    let mut out = Vec::new();
    // Les noms natifs d'abord, pour qu'un nom généré ne leur prenne pas leur place.
    let mut pending = Vec::new();
    for (name, path, meta) in names {
        let raw = path.file_name().map_or(name.as_bytes(), |n| n.as_bytes());
        match native_83(raw) {
            Some(s) if !taken.contains(&s) => {
                taken.push(s.clone());
                out.push(DirEntry { short: s, host: path, meta });
            }
            _ => pending.push((name, path, meta)),
        }
    }
    for (name, path, meta) in pending {
        let up = name.as_bytes().to_ascii_uppercase();
        let (stem, ext) = match up.iter().rposition(|&c| c == b'.') {
            Some(i) if i > 0 => (&up[..i], &up[i + 1..]),
            _ => (&up[..], &[][..]),
        };
        let clean = |s: &[u8]| s.iter().copied().filter(|&c| valid_char(c) && c < 0x80).collect::<Vec<u8>>();
        let (stem, ext) = (clean(stem), clean(ext));
        let ext = &ext[..ext.len().min(3)];
        let short = (1..).find_map(|n: u32| {
            let tag = format!("~{n}");
            let keep = 8 - tag.len();
            let mut s = stem[..stem.len().min(keep)].to_vec();
            s.extend_from_slice(tag.as_bytes());
            if !ext.is_empty() {
                s.push(b'.');
                s.extend_from_slice(ext);
            }
            (!taken.contains(&s)).then_some(s)
        });
        let Some(short) = short else { continue };
        taken.push(short.clone());
        out.push(DirEntry { short, host: path, meta });
    }
    out
}

/// Chemin DOS résolu.
pub enum Target {
    Device(Device),
    /// Fichier ou répertoire : chemin hôte (existant ou à créer), existence,
    /// chemin DOS canonique (« C:\JEUX\DOOM.EXE »).
    Path { host: PathBuf, exists: bool, dos: Vec<u8> },
}

pub struct Drives {
    roots: [Option<PathBuf>; 26],
    /// Répertoire courant par lecteur, sans lecteur ni « \ » initial.
    cwd: [Vec<u8>; 26],
    pub current: u8,
    /// Pilote EMS présent (périphérique « EMMXXXX0 »).
    pub ems: bool,
    /// Lecteurs créés par SUBST, avec le chemin DOS qu'ils désignent.
    substs: [Option<Vec<u8>>; 26],
}

impl Drives {
    pub fn new() -> Self {
        Self { roots: Default::default(), cwd: Default::default(), current: 2, ems: false, substs: Default::default() }
    }

    /// Racine hôte d'un lecteur monté.
    pub fn root(&self, drive: u8) -> Option<&PathBuf> {
        self.roots.get(usize::from(drive))?.as_ref()
    }

    pub fn mount(&mut self, drive: u8, root: PathBuf) {
        self.roots[usize::from(drive)] = Some(root);
        self.cwd[usize::from(drive)].clear();
    }

    /// SUBST X: CHEMIN : le lecteur X désigne un répertoire existant d'un autre lecteur (X.BAT de X-Side, Slach Party 99 :
    /// « subst v: dfinal », chemins « v:\final\… » écrits en dur). Refusé si X est déjà un lecteur.
    pub fn subst(&mut self, drive: u8, path: &[u8]) -> Result<(), u16> {
        if usize::from(drive) >= self.roots.len() || self.is_mounted(drive) {
            return Err(ERR_INVALID_DRIVE);
        }
        let (from, comps) = self.split(path)?;
        let host = self.host_dir(from, &comps)?;
        self.mount(drive, host);
        self.substs[usize::from(drive)] = Some(canonical(from, &comps));
        Ok(())
    }

    /// SUBST X: /D : seulement un lecteur créé par SUBST.
    pub fn unsubst(&mut self, drive: u8) -> Result<(), u16> {
        if self.substs.get(usize::from(drive)).is_none_or(Option::is_none) {
            return Err(ERR_INVALID_DRIVE);
        }
        self.substs[usize::from(drive)] = None;
        self.roots[usize::from(drive)] = None;
        if self.current == drive {
            self.current = 2;
        }
        Ok(())
    }

    /// Lecteurs créés par SUBST : (lecteur, chemin DOS désigné).
    pub fn substs(&self) -> impl Iterator<Item = (u8, &[u8])> {
        self.substs.iter().enumerate().filter_map(|(d, p)| Some((d as u8, p.as_deref()?)))
    }

    /// Chemin DOS d'un fichier hôte situé sous un lecteur monté.
    pub fn dos_path_of(&self, host: &Path) -> Option<Vec<u8>> {
        let host = vfs::canonicalize(host)?;
        for (drive, root) in self.roots.iter().enumerate() {
            let Some(root) = root.as_ref().and_then(|r| vfs::canonicalize(r)) else { continue };
            let Ok(rel) = host.strip_prefix(&root) else { continue };
            let mut dir = root.clone();
            let mut comps = Vec::new();
            for c in rel.components() {
                let next = dir.join(c);
                let e = list(&dir).into_iter().find(|e| e.host == next)?;
                comps.push(e.short);
                dir = next;
            }
            return Some(canonical(drive as u8, &comps));
        }
        None
    }

    /// Racine hôte d'un lecteur ; un lecteur de CD sans disque (racine « \0cd:D:empty », voir `mscdex`) n'est pas
    /// prêt, comme sous MSCDEX (et non vide).
    fn ready_root(&self, drive: u8) -> Result<PathBuf, u16> {
        let root = self.roots.get(usize::from(drive)).cloned().flatten().ok_or(ERR_INVALID_DRIVE)?;
        let s = root.as_os_str().as_encoded_bytes();
        if s.starts_with(b"\0cd:") && s.ends_with(b":empty") {
            return Err(ERR_NOT_READY);
        }
        Ok(root)
    }

    pub fn is_mounted(&self, drive: u8) -> bool {
        self.roots.get(usize::from(drive)).is_some_and(Option::is_some)
    }

    /// Répertoire courant du lecteur, sans « X:\ ».
    pub fn cwd(&self, drive: u8) -> &[u8] {
        &self.cwd[usize::from(drive)]
    }

    /// Lecteur et composants canoniques d'un chemin DOS.
    pub fn split(&self, path: &[u8]) -> Result<(u8, Vec<Vec<u8>>), u16> {
        let (drive, rest) = if path.len() >= 2 && path[1] == b':' {
            let d = path[0].to_ascii_uppercase();
            if !d.is_ascii_uppercase() {
                return Err(ERR_INVALID_DRIVE);
            }
            (d - b'A', &path[2..])
        } else {
            (self.current, path)
        };
        if !self.is_mounted(drive) {
            return Err(ERR_INVALID_DRIVE);
        }
        let mut comps: Vec<Vec<u8>> = Vec::new();
        let absolute = matches!(rest.first(), Some(b'\\' | b'/'));
        if !absolute {
            for c in self.cwd[usize::from(drive)].split(|&c| c == b'\\').filter(|c| !c.is_empty()) {
                comps.push(c.to_vec());
            }
        }
        for c in rest.split(|&c| c == b'\\' || c == b'/') {
            match c {
                b"" | b"." => {}
                b".." => {
                    if comps.pop().is_none() {
                        return Err(ERR_PATH_NOT_FOUND);
                    }
                }
                _ => comps.push(to_83(c)?),
            }
        }
        Ok((drive, comps))
    }

    /// Répertoire hôte correspondant aux composants (qui doivent exister).
    fn host_dir(&self, drive: u8, comps: &[Vec<u8>]) -> Result<PathBuf, u16> {
        let mut dir = self.ready_root(drive)?;
        for c in comps {
            let e = list(&dir).into_iter().find(|e| short_matches(&e.short, c) && e.meta.is_dir()).ok_or(ERR_PATH_NOT_FOUND)?;
            dir = e.host;
        }
        Ok(dir)
    }

    pub fn resolve(&self, path: &[u8]) -> Result<Target, u16> {
        let (drive, comps) = self.split(path)?;
        let dos = canonical(drive, &comps);
        let Some((last, parents)) = comps.split_last() else {
            // Racine du lecteur.
            return Ok(Target::Path { host: self.host_dir(drive, &[])?, exists: true, dos });
        };
        if let Some(d) = device(last, self.ems) {
            return Ok(Target::Device(d));
        }
        if last.contains(&b'?') || last.contains(&b'*') {
            return Err(ERR_PATH_NOT_FOUND);
        }
        let dir = self.host_dir(drive, parents)?;
        Ok(match list(&dir).into_iter().find(|e| short_matches(&e.short, last)) {
            Some(e) => Target::Path { host: e.host, exists: true, dos },
            None => {
                let host = dir.join(String::from_utf8_lossy(last).as_ref());
                // Absent de l'hôte : peut-être un fichier fourni par Bare86.
                let exists = vfs::is_file(&host);
                Target::Path { host, exists, dos }
            }
        })
    }

    /// Répertoire hôte et motif FCB d'une recherche (« C:\JEUX\*.EXE »).
    pub fn search(&self, path: &[u8]) -> Result<(PathBuf, [u8; 11]), u16> {
        let (drive, comps) = self.split(path)?;
        let (pattern, parents) = match comps.split_last() {
            Some((last, parents)) => (fcb_pattern(last), parents),
            None => (fcb_pattern(b"*.*"), &comps[..]),
        };
        Ok((self.host_dir(drive, parents)?, pattern))
    }

    pub fn chdir(&mut self, path: &[u8]) -> Result<(), u16> {
        let (drive, comps) = self.split(path)?;
        self.host_dir(drive, &comps)?;
        self.cwd[usize::from(drive)] = comps.join(&b'\\');
        Ok(())
    }

    // ---- Noms longs (INT 21h AX=71xxh) ----

    /// Lecteur et composants bruts d'un chemin à noms longs (répertoire
    /// courant, « . » et « .. » appliqués) : noms courts ou longs, tels quels.
    fn split_long(&self, path: &[u8]) -> Result<(u8, Vec<Vec<u8>>), u16> {
        let (drive, rest) = if path.len() >= 2 && path[1] == b':' {
            let d = path[0].to_ascii_uppercase();
            if !d.is_ascii_uppercase() {
                return Err(ERR_INVALID_DRIVE);
            }
            (d - b'A', &path[2..])
        } else {
            (self.current, path)
        };
        if !self.is_mounted(drive) {
            return Err(ERR_INVALID_DRIVE);
        }
        let mut comps: Vec<Vec<u8>> = Vec::new();
        if !matches!(rest.first(), Some(b'\\' | b'/')) {
            comps.extend(self.cwd[usize::from(drive)].split(|&c| c == b'\\').filter(|c| !c.is_empty()).map(<[u8]>::to_vec));
        }
        for c in rest.split(|&c| c == b'\\' || c == b'/') {
            // Comme Windows : points et blancs de fin ignorés.
            let c = trim_long(c);
            match c {
                b"" | b"." => {}
                b".." => {
                    if comps.pop().is_none() {
                        return Err(ERR_PATH_NOT_FOUND);
                    }
                }
                _ if c.iter().any(|&b| b < b' ' || b"\"<>|:".contains(&b)) => return Err(ERR_PATH_NOT_FOUND),
                _ => comps.push(c.to_vec()),
            }
        }
        Ok((drive, comps))
    }

    /// Entrée de `dir` désignée par un composant court ou long.
    fn find_long(dir: &Path, comp: &[u8]) -> Option<DirEntry> {
        let up = oem_upper(comp);
        list(dir).into_iter().find(|e| short_matches(&e.short, &up) || long_name(e).eq_ignore_ascii_case(comp) || host_name_matches(&long_name(e), comp))
    }

    /// Répertoire hôte et noms courts des composants (qui doivent exister).
    fn walk_long(&self, drive: u8, comps: &[Vec<u8>]) -> Result<(PathBuf, Vec<Vec<u8>>), u16> {
        let mut dir = self.ready_root(drive)?;
        let mut shorts = Vec::new();
        for c in comps {
            let e = Self::find_long(&dir, c).filter(|e| e.meta.is_dir()).ok_or(ERR_PATH_NOT_FOUND)?;
            shorts.push(e.short);
            dir = e.host;
        }
        Ok((dir, shorts))
    }

    /// Comme `resolve`, composants courts ou longs ; un fichier absent garde
    /// son nom long sur l'hôte (création).
    pub fn resolve_long(&self, path: &[u8]) -> Result<Target, u16> {
        let (drive, comps) = self.split_long(path)?;
        let Some((last, parents)) = comps.split_last() else {
            let host = self.host_dir(drive, &[])?;
            return Ok(Target::Path { host, exists: true, dos: canonical(drive, &[]) });
        };
        if let Some(d) = device(&last.to_ascii_uppercase(), self.ems) {
            return Ok(Target::Device(d));
        }
        if last.contains(&b'?') || last.contains(&b'*') {
            return Err(ERR_PATH_NOT_FOUND);
        }
        let (dir, mut shorts) = self.walk_long(drive, parents)?;
        Ok(match Self::find_long(&dir, last) {
            Some(e) => {
                shorts.push(e.short);
                Target::Path { host: e.host, exists: true, dos: canonical(drive, &shorts) }
            }
            None => {
                shorts.push(last.to_ascii_uppercase());
                let host = dir.join(String::from_utf8_lossy(last).as_ref());
                let exists = vfs::is_file(&host);
                Target::Path { host, exists, dos: canonical(drive, &shorts) }
            }
        })
    }

    /// Recherche à noms longs : répertoire et motif (dernier composant, `*`
    /// s'il n'y en a pas).
    pub fn search_long(&self, path: &[u8]) -> Result<LongSearch, u16> {
        let (drive, comps) = self.split_long(path)?;
        let (pattern, parents) = match comps.split_last() {
            Some((last, parents)) => (last.clone(), parents),
            None => (b"*".to_vec(), &comps[..]),
        };
        let (dir, parents) = self.walk_long(drive, parents)?;
        Ok(LongSearch { dir, parents, pattern })
    }

    /// Chemin long (« C:\Program Files\Jeu ») d'un chemin DOS existant.
    pub fn long_path(&self, path: &[u8]) -> Result<Vec<u8>, u16> {
        let (drive, comps) = self.split_long(path)?;
        let mut dir = self.ready_root(drive)?;
        let mut longs = Vec::new();
        for c in &comps {
            let e = Self::find_long(&dir, c).ok_or(ERR_PATH_NOT_FOUND)?;
            longs.push(long_name(&e));
            dir = e.host;
        }
        Ok(canonical(drive, &longs))
    }
}

/// Répertoire d'une recherche à noms longs : chemin hôte, noms courts de ses
/// composants (vide à la racine), motif.
#[derive(Debug, PartialEq)]
pub struct LongSearch {
    pub dir: PathBuf,
    pub parents: Vec<Vec<u8>>,
    pub pattern: Vec<u8>,
}

/// Points et blancs de fin d'un composant long retirés (sauf « . », « .. »).
fn trim_long(c: &[u8]) -> &[u8] {
    if c == b"." || c == b".." {
        return c;
    }
    let end = c.iter().rposition(|&b| b != b'.' && b != b' ').map_or(0, |i| i + 1);
    &c[..end]
}

/// Nom long d'une entrée : son nom sur l'hôte.
pub fn long_name(e: &DirEntry) -> Vec<u8> {
    e.host.file_name().map(|n| n.to_string_lossy().as_bytes().to_vec()).unwrap_or_default()
}

/// Motif Win32 (`*`, `?`) sur un nom, sans tenir compte de la casse ;
/// « *.* » désigne tout, y compris les noms sans point.
pub fn long_matches(pattern: &[u8], name: &[u8]) -> bool {
    let pattern = if pattern == b"*.*" { &b"*"[..] } else { pattern };
    let (p, n) = (pattern.to_ascii_uppercase(), name.to_ascii_uppercase());
    // Correspondance gloutonne avec retour sur la dernière étoile.
    let (mut pi, mut ni, mut star, mut mark) = (0, 0, None, 0);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == b'*')
}

/// « C:\A\B » à partir des composants.
pub fn canonical(drive: u8, comps: &[Vec<u8>]) -> Vec<u8> {
    let mut s = vec![b'A' + drive, b':', b'\\'];
    s.extend_from_slice(&comps.join(&b'\\'));
    s
}

/// Nom 8.3 en champs FCB (8 + 3, complétés de blancs), « * » développé en « ? ».
pub fn fcb_pattern(name: &[u8]) -> [u8; 11] {
    let mut out = [b' '; 11];
    let (base, ext) = match name.iter().position(|&c| c == b'.') {
        Some(i) => (&name[..i], &name[i + 1..]),
        None => (name, &[][..]),
    };
    let fill = |field: &mut [u8], src: &[u8]| {
        for (i, slot) in field.iter_mut().enumerate() {
            match src.get(i) {
                Some(b'*') => {
                    field[i..].fill(b'?');
                    return;
                }
                Some(&c) => *slot = c.to_ascii_uppercase(),
                None => return,
            }
        }
    };
    let (b, e) = out.split_at_mut(8);
    fill(b, base);
    fill(e, ext);
    out
}

pub fn fcb_matches(pattern: &[u8; 11], name: &[u8]) -> bool {
    let n = fcb_pattern(name);
    pattern.iter().zip(n).all(|(&p, c)| p == b'?' || p == c)
}

/// Attributs DOS d'un fichier.
pub fn attributes(meta: &Meta) -> u8 {
    let mut a = if meta.is_dir() { ATTR_DIR } else { ATTR_ARCHIVE };
    if meta.readonly() {
        a |= ATTR_READONLY;
    }
    a
}

/// Date et heure DOS (heure locale) : (heure, date).
pub fn dos_time(t: SystemTime) -> (u16, u16) {
    let secs = t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    // SAFETY: localtime_r remplit `tm`, initialisé à zéro.
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&secs, &mut tm);
        tm
    };
    let year = (tm.tm_year + 1900 - 1980).clamp(0, 127) as u16;
    let time = ((tm.tm_hour as u16) << 11) | ((tm.tm_min as u16) << 5) | (tm.tm_sec as u16 / 2);
    let date = (year << 9) | (((tm.tm_mon + 1) as u16) << 5) | tm.tm_mday as u16;
    (time, date)
}

/// Instant correspondant à une date et heure DOS (heure locale).
pub fn from_dos_time(time: u16, date: u16) -> SystemTime {
    // SAFETY: mktime lit `tm`, entièrement initialisé.
    let secs = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        tm.tm_year = i32::from(date >> 9) + 80;
        tm.tm_mon = i32::from((date >> 5) & 15) - 1;
        tm.tm_mday = i32::from(date & 31);
        tm.tm_hour = i32::from(time >> 11);
        tm.tm_min = i32::from((time >> 5) & 63);
        tm.tm_sec = i32::from(time & 31) * 2;
        tm.tm_isdst = -1;
        libc::mktime(&mut tm)
    };
    SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs.max(0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn names() {
        assert_eq!(to_83(b"readme.txt").unwrap(), b"README.TXT");
        assert_eq!(to_83(b"longfilename.text").unwrap(), b"LONGFILE.TEX");
        assert_eq!(native_83(b"Doom.wad").unwrap(), b"DOOM.WAD");
        assert!(native_83(b"long name.txt").is_none());
        assert_eq!(&fcb_pattern(b"*.EXE"), b"????????EXE");
        assert_eq!(&fcb_pattern(b"A?C"), b"A?C        ");
        assert!(fcb_matches(&fcb_pattern(b"*.*"), b"README"));
        assert!(fcb_matches(&fcb_pattern(b"R*.T?T"), b"README.TXT"));
        assert!(!fcb_matches(&fcb_pattern(b"*.EXE"), b"README.TXT"));
    }

    #[test]
    fn short_names_and_resolution() {
        let dir = std::env::temp_dir().join(format!("bare86-fs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Sub Dir")).unwrap();
        for f in ["long file name.txt", "longfi~1.txt", "readme.txt", ".hidden"] {
            fs::write(dir.join(f), b"x").unwrap();
        }
        let names: Vec<_> = list(&dir).into_iter().map(|e| String::from_utf8(e.short).unwrap()).collect();
        assert_eq!(names, ["LONGFI~1.TXT", "README.TXT", "SUBDIR~1", "LONGFI~2.TXT"]);
        let mut d = Drives::new();
        d.mount(2, dir.clone());
        d.chdir(b"subdir~1").unwrap();
        let Target::Path { host, exists, dos } = d.resolve(b"..\\LONGFI~2.TXT").unwrap() else { panic!() };
        assert!(exists);
        assert_eq!(host, dir.join("long file name.txt"));
        assert_eq!(dos, b"C:\\LONGFI~2.TXT");
        assert!(matches!(d.resolve(b"c:\\nul.txt").unwrap(), Target::Device(Device::Nul)));
        assert_eq!(d.resolve(b"D:\\X").err(), Some(ERR_INVALID_DRIVE));
        assert_eq!(d.resolve(b"\\NOPE\\X").err(), Some(ERR_PATH_NOT_FOUND));
        fs::remove_dir_all(&dir).unwrap();
    }

    /// SUBST V: DFINAL (X-Side) : V:\FINAL\X désigne C:\DFINAL\FINAL\X ; refusé sur un lecteur existant, /D seulement sur un SUBST.
    #[test]
    fn subst_drive() {
        let dir = std::env::temp_dir().join(format!("bare86-subst-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("dfinal").join("final")).unwrap();
        fs::write(dir.join("dfinal").join("final").join("logo.tga"), b"x").unwrap();
        let mut d = Drives::new();
        d.mount(2, dir.clone());
        assert_eq!(d.subst(2, b"dfinal").err(), Some(ERR_INVALID_DRIVE));
        assert_eq!(d.subst(21, b"nope").err(), Some(ERR_PATH_NOT_FOUND));
        d.subst(21, b"dfinal").unwrap();
        let Target::Path { host, exists, dos } = d.resolve(b"v:\\final\\logo.tga").unwrap() else { panic!() };
        assert!(exists);
        assert_eq!(host, dir.join("dfinal").join("final").join("logo.tga"));
        assert_eq!(dos, b"V:\\FINAL\\LOGO.TGA");
        assert_eq!(d.substs().collect::<Vec<_>>(), [(21, &b"C:\\DFINAL"[..])]);
        assert_eq!(d.unsubst(2).err(), Some(ERR_INVALID_DRIVE));
        d.unsubst(21).unwrap();
        assert_eq!(d.resolve(b"V:\\FINAL").err(), Some(ERR_INVALID_DRIVE));
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Nom OEM d'une archive DOS (octet 99h, « Ö » en 437, invalide en UTF-8) :
    /// visible de DOS, et ouvert avec la lettre minuscule (94h).
    #[test]
    fn oem_host_name() {
        use std::ffi::OsStr;
        let dir = std::env::temp_dir().join(format!("bare86-oem-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(OsStr::from_bytes(b"ALKU.M\x99H")), b"x").unwrap();
        let mut d = Drives::new();
        d.mount(2, dir.clone());
        for p in [&b"C:\\ALKU.M\x99H"[..], b"alku.m\x94h"] {
            match d.resolve(p) {
                Ok(Target::Path { exists, .. }) => assert!(exists, "{p:?}"),
                _ => panic!("{p:?}"),
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ejected_cd_not_ready() {
        let mut d = Drives::new();
        d.mount(3, PathBuf::from("\0cd:D:empty"));
        assert!(matches!(d.resolve(b"D:\\README.TXT"), Err(ERR_NOT_READY)));
        assert!(matches!(d.search(b"D:\\*.*"), Err(ERR_NOT_READY)));
    }

    #[test]
    fn utf8_host_name() {
        let dir = std::env::temp_dir().join(format!("bare86-utf8-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bär")).unwrap();
        fs::write(dir.join("bär").join("bär13.raw"), b"x").unwrap();
        let mut d = Drives::new();
        d.mount(2, dir.clone());
        // CP437 (programme DOS : « ä » 84h) et CP1252 (programme Windows sous HX : E4h), toutes casses.
        for p in [&b"C:\\B\x8eR\\B\x8eR13.RAW"[..], b"b\x84r\\b\x84r13.raw", b"b\xe4r\\b\xe4r13.raw", b"B\xc4R\\b\xe4r13.raw"] {
            match d.resolve(p) {
                Ok(Target::Path { exists, host, .. }) => {
                    assert!(exists, "{p:?}");
                    assert_eq!(host, dir.join("bär").join("bär13.raw"));
                }
                _ => panic!("{p:?}"),
            }
        }
        assert_eq!(CP437_HIGH.chars().count(), 128);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn utf8_long_name_asked_in_ansi() {
        let dir = std::env::temp_dir().join(format!("bare86-utf8long-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bug élitres.jpg"), b"x").unwrap();
        let mut d = Drives::new();
        d.mount(2, dir.clone());
        // « Bug élitres.jpg » en CP1252 (É = C9h ou é = E9h) et en CP437 (82h).
        for p in [&b"Bug \xe9litres.jpg"[..], b"BUG \xc9LITRES.JPG", b"bug \x82litres.jpg"] {
            let Target::Path { host, exists, .. } = d.resolve_long(p).unwrap() else { panic!() };
            assert!(exists, "{p:?}");
            assert_eq!(host, dir.join("bug élitres.jpg"));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn long_names() {
        let dir = std::env::temp_dir().join(format!("bare86-lfn-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Sub Dir")).unwrap();
        fs::write(dir.join("Sub Dir").join("Long File Name.txt"), b"x").unwrap();
        let mut d = Drives::new();
        d.mount(2, dir.clone());
        // Composants longs, courts, mélangés ; casse indifférente.
        for p in [&b"C:\\sub dir\\long file name.TXT"[..], b"\\SUBDIR~1\\Long File Name.txt", b"sub dir\\LONGFI~1.TXT"] {
            let Target::Path { host, exists, dos } = d.resolve_long(p).unwrap() else { panic!() };
            assert!(exists);
            assert_eq!(host, dir.join("Sub Dir").join("Long File Name.txt"));
            assert_eq!(dos, b"C:\\SUBDIR~1\\LONGFI~1.TXT");
        }
        // Fichier à créer : nom long gardé sur l'hôte.
        let Target::Path { host, exists, .. } = d.resolve_long(b"Sub Dir\\New File.dat").unwrap() else { panic!() };
        assert!(!exists);
        assert_eq!(host, dir.join("Sub Dir").join("New File.dat"));
        assert_eq!(d.long_path(b"C:\\SUBDIR~1\\LONGFI~1.TXT").unwrap(), b"C:\\Sub Dir\\Long File Name.txt");
        let want = LongSearch { dir: dir.join("Sub Dir"), parents: vec![b"SUBDIR~1".to_vec()], pattern: b"*.txt".to_vec() };
        assert_eq!(d.search_long(b"Sub Dir\\*.txt").unwrap(), want);
        assert_eq!(d.resolve_long(b"a|b").err(), Some(ERR_PATH_NOT_FOUND));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn win32_patterns() {
        assert!(long_matches(b"*.*", b"README"));
        assert!(long_matches(b"*", b"Long File Name.txt"));
        assert!(long_matches(b"long*.TXT", b"Long File Name.txt"));
        assert!(long_matches(b"*name*", b"Long File Name.txt"));
        assert!(long_matches(b"?ong*", b"long"));
        assert!(!long_matches(b"*.exe", b"Long File Name.txt"));
        assert!(!long_matches(b"a?", b"a"));
    }
}

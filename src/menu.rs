// SPDX-License-Identifier: GPL-3.0-or-later
//! Briques communes de l'interface : `State` et `Action` échangés avec la fenêtre (voir `ui.rs`), et, pour
//! le lanceur (`launcher.rs`) jusqu'à sa fusion dans l'interface, l'explorateur de fichiers, la grille 64×20
//! en cellules CP437 (palette CGA, police intégrée) et sa rastérisation.

use std::path::{Path, PathBuf};

use crate::font::Font;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    PageUp,
    PageDown,
    Home,
    End,
    Backspace,
    /// Modifier (lanceur : E ou F2).
    Edit,
    /// Effacer un champ (Suppr).
    Delete,
}

#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    Close,
    Speed(Option<f64>),
    Fullscreen,
    Screenshot,
    Floppy(PathBuf),
    /// Nouveau disque (ou éjection).
    Cd(Option<PathBuf>),
    Quit,
    /// Relancer Bare86 avec ces arguments (interface : « Appliquer »).
    Relaunch(Vec<String>),
}

/// Ce que montre le menu ; tenu à jour par la fenêtre.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub floppy: Option<PathBuf>,
    /// Lecteur de CD présent (`--cdrom` au lancement), et son disque.
    pub cd_drive: bool,
    pub cd: Option<PathBuf>,
    pub speed: Option<f64>,
    pub fullscreen: bool,
    /// Images de A: données au lancement (`--fda` répété, Ctrl+Alt+D).
    pub floppies: Vec<PathBuf>,
    /// Lettre du raccourci du menu (Ctrl+Alt+lettre).
    pub menu_letter: char,
    /// Message affiché en bas du menu (erreur d'ouverture d'une image…).
    pub message: Option<String>,
}

pub const COLS: usize = 64;
pub const ROWS: usize = 20;

/// Ce que cherche l'explorateur de fichiers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Target {
    Floppy,
    Cd,
    /// Programme DOS (.EXE, .COM, .BAT).
    Program,
    /// Image de disque dur.
    HardDisk,
}

impl Target {
    fn extensions(self) -> &'static [&'static str] {
        match self {
            Target::Floppy => &["img", "ima", "vfd", "flp", "dsk"],
            Target::Cd => &["iso", "cue"],
            Target::Program => &["exe", "com", "bat"],
            Target::HardDisk => &["img", "ima", "hdd", "vhd"],
        }
    }

    fn title(self) -> &'static str {
        match self {
            Target::Floppy => "Floppy image for A:",
            Target::Cd => "CD image (.iso, .cue)",
            Target::Program => "Program to run (.EXE, .COM, .BAT)",
            Target::HardDisk => "Hard disk image for C:",
        }
    }
}

/// Fin d'une navigation dans l'explorateur.
#[derive(Debug, PartialEq)]
pub(crate) enum Browsed {
    Pending,
    Chosen(PathBuf),
    Cancelled,
}

pub(crate) struct Browser {
    pub(crate) target: Target,
    dir: PathBuf,
    /// Entrées : nom, répertoire.
    entries: Vec<(String, bool)>,
    sel: usize,
    top: usize,
}

impl Browser {
    /// Liste de `dir`, l'image `current` présélectionnée si elle y est.
    pub(crate) fn open(target: Target, dir: PathBuf, current: Option<&Path>) -> Self {
        let mut b = Self { target, dir, entries: Vec::new(), sel: 0, top: 0 };
        b.load();
        let name = current.and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned());
        if let Some(i) = name.and_then(|n| b.entries.iter().position(|(e, d)| !d && *e == n)) {
            b.sel = i;
            b.top = i.saturating_sub(LIST_ROWS - 1);
        }
        b
    }

    /// Répertoires puis images du bon type, triés ; « .. » en tête.
    fn load(&mut self) {
        let exts = self.target.extensions();
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            for e in rd.filter_map(|e| e.ok()) {
                let Ok(name) = e.file_name().into_string() else { continue };
                if name.starts_with('.') {
                    continue;
                }
                let path = e.path();
                if path.is_dir() {
                    dirs.push(name);
                } else if path.extension().and_then(|x| x.to_str()).is_some_and(|x| exts.iter().any(|e| x.eq_ignore_ascii_case(e))) {
                    files.push(name);
                }
            }
        }
        dirs.sort_by_key(|n| n.to_lowercase());
        files.sort_by_key(|n| n.to_lowercase());
        self.entries = Vec::new();
        if self.dir.parent().is_some() {
            self.entries.push(("..".into(), true));
        }
        self.entries.extend(dirs.into_iter().map(|d| (d, true)));
        self.entries.extend(files.into_iter().map(|f| (f, false)));
        self.sel = 0;
        self.top = 0;
    }

    fn enter(&mut self) -> Option<PathBuf> {
        let (name, is_dir) = self.entries.get(self.sel)?.clone();
        if !is_dir {
            return Some(self.dir.join(name));
        }
        let next = if name == ".." { self.dir.parent()?.to_path_buf() } else { self.dir.join(name) };
        let from = self.dir.file_name().map(|n| n.to_string_lossy().into_owned());
        self.dir = next;
        self.load();
        // En remontant, le répertoire quitté reste sélectionné.
        if let Some(i) = from.and_then(|f| self.entries.iter().position(|(n, _)| *n == f)) {
            self.sel = i;
        }
        None
    }

    /// Touche de navigation : Entrée choisit (ou entre dans un dossier), ←
    /// ou Retour arrière remonte, Échap abandonne.
    pub(crate) fn key(&mut self, key: Key) -> Browsed {
        let n = self.entries.len();
        match key {
            Key::Esc => return Browsed::Cancelled,
            Key::Up => self.sel = self.sel.saturating_sub(1),
            Key::Down => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Key::PageUp => self.sel = self.sel.saturating_sub(LIST_ROWS),
            Key::PageDown => self.sel = (self.sel + LIST_ROWS).min(n.saturating_sub(1)),
            Key::Home => self.sel = 0,
            Key::End => self.sel = n.saturating_sub(1),
            Key::Backspace | Key::Left => {
                if let Some(i) = self.entries.iter().position(|(n, _)| n == "..") {
                    self.sel = i;
                    self.enter();
                }
            }
            Key::Edit | Key::Delete => {}
            Key::Enter | Key::Right => {
                if let Some(path) = self.enter().filter(|_| key == Key::Enter) {
                    return Browsed::Chosen(path);
                }
            }
        }
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + LIST_ROWS {
            self.top = self.sel + 1 - LIST_ROWS;
        }
        Browsed::Pending
    }

    /// Cadre, dossier courant et liste.
    pub(crate) fn draw(&self, s: &mut Screen) {
        s.frame(self.target.title());
        let dir = self.dir.to_string_lossy();
        let dir: String = if dir.chars().count() > COLS - 6 {
            let tail: String = dir.chars().rev().take(COLS - 9).collect::<Vec<_>>().into_iter().rev().collect();
            format!("...{tail}")
        } else {
            dir.into_owned()
        };
        s.text(2, 3, &dir, ATTR_TITLE);
        if self.entries.is_empty() {
            s.text(4, 3, "(nothing here)", ATTR_TEXT);
        }
        for (row, (i, (name, is_dir))) in self.entries.iter().enumerate().skip(self.top).take(LIST_ROWS).enumerate() {
            let text = if *is_dir { format!("{name}/") } else { name.clone() };
            s.item(4 + row, &text, i == self.sel);
        }
        s.footer("Enter select   ← parent folder   Esc back");
    }
}

/// Lignes visibles de la liste de fichiers.
const LIST_ROWS: usize = ROWS - 6;

/// Liste plein cadre (lanceur) : titre, lignes, ligne choisie, pied ;
/// défile pour garder la ligne choisie visible.
pub fn list_page(title: &str, lines: &[String], sel: usize, empty: &str, footer: &str) -> Vec<(u8, u8)> {
    let mut s = Screen::new();
    s.frame(title);
    let rows = ROWS - 5;
    let top = sel.saturating_sub(rows - 1);
    if lines.is_empty() {
        s.text(2, 3, empty, ATTR_TEXT);
    }
    for (row, (i, l)) in lines.iter().enumerate().skip(top).take(rows).enumerate() {
        s.item(2 + row, l, i == sel);
    }
    s.footer(footer);
    s.cells
}

const ATTR_BOX: u8 = 0x1F;
const ATTR_TEXT: u8 = 0x17;
const ATTR_TITLE: u8 = 0x1E;
const ATTR_SEL: u8 = 0x70;

/// CP437 d'un caractère ; lettre sans accent à défaut.
pub(crate) fn cp437_of(c: char) -> u8 {
    if c.is_ascii() && !c.is_ascii_control() {
        return c as u8;
    }
    if let Some(b) = (0x80..=0xFFu8).chain(1..0x20).find(|&b| crate::bios::cp437(b) == c) {
        return b;
    }
    let plain = match c {
        'À' | 'Â' => 'A',
        'È' | 'Ê' | 'Ë' => 'E',
        'Î' | 'Ï' => 'I',
        'Ô' => 'O',
        'Ù' | 'Û' => 'U',
        'œ' => 'o',
        _ => '?',
    };
    plain as u8
}

pub(crate) struct Screen {
    pub(crate) cells: Vec<(u8, u8)>,
}

impl Screen {
    pub(crate) fn new() -> Self {
        Self { cells: vec![(b' ', ATTR_TEXT); COLS * ROWS] }
    }

    fn put(&mut self, row: usize, col: usize, c: u8, attr: u8) {
        if row < ROWS && col < COLS {
            self.cells[row * COLS + col] = (c, attr);
        }
    }

    pub(crate) fn text(&mut self, row: usize, col: usize, text: &str, attr: u8) {
        for (i, ch) in text.chars().enumerate() {
            if col + i >= COLS - 1 {
                break;
            }
            self.put(row, col + i, cp437_of(ch), attr);
        }
    }

    /// Cadre double, titre centré.
    pub(crate) fn frame(&mut self, title: &str) {
        for col in 0..COLS {
            self.put(0, col, 0xCD, ATTR_BOX);
            self.put(ROWS - 1, col, 0xCD, ATTR_BOX);
        }
        for row in 0..ROWS {
            self.put(row, 0, 0xBA, ATTR_BOX);
            self.put(row, COLS - 1, 0xBA, ATTR_BOX);
        }
        self.put(0, 0, 0xC9, ATTR_BOX);
        self.put(0, COLS - 1, 0xBB, ATTR_BOX);
        self.put(ROWS - 1, 0, 0xC8, ATTR_BOX);
        self.put(ROWS - 1, COLS - 1, 0xBC, ATTR_BOX);
        let t: String = format!(" {title} ").chars().take(COLS - 4).collect();
        let col = (COLS - t.chars().count()) / 2;
        self.text(0, col, &t, ATTR_TITLE);
    }

    /// Ligne de menu, en vidéo inverse si choisie.
    pub(crate) fn item(&mut self, row: usize, text: &str, selected: bool) {
        let attr = if selected { ATTR_SEL } else { ATTR_TEXT };
        for col in 2..COLS - 2 {
            self.put(row, col, b' ', attr);
        }
        self.text(row, 3, text, attr);
    }

    pub(crate) fn footer(&mut self, text: &str) {
        let col = (COLS - text.chars().count()) / 2;
        self.text(ROWS - 2, col, text, ATTR_BOX);
    }
}

/// Palette CGA (XRGB).
pub(crate) const PALETTE: [u32; 16] = [
    0x000000, 0x0000AA, 0x00AA00, 0x00AAAA, 0xAA0000, 0xAA00AA, 0xAA5500, 0xAAAAAA, 0x555555, 0x5555FF, 0x55FF55, 0x55FFFF, 0xFF5555,
    0xFF55FF, 0xFFFF55, 0xFFFFFF,
];

/// Pixels XRGB des cellules : (`COLS` × largeur de police) × (`ROWS` × hauteur).
pub fn rasterize(cells: &[(u8, u8)], font: &Font) -> (usize, usize, Vec<u32>) {
    let (fw, fh) = (font.width, font.height);
    let (w, h) = (COLS * fw, ROWS * fh);
    let mut px = vec![0u32; w * h];
    for (i, &(c, attr)) in cells.iter().enumerate() {
        let (row, col) = (i / COLS, i % COLS);
        let (fg, bg) = (PALETTE[usize::from(attr & 0x0F)], PALETTE[usize::from(attr >> 4 & 0x07)]);
        for y in 0..fh {
            let bits = font.row(c, y);
            let line = &mut px[(row * fh + y) * w + col * fw..][..fw];
            for (x, p) in line.iter_mut().enumerate() {
                *p = if bits & (0x80 >> x) != 0 { fg } else { bg };
            }
        }
    }
    (w, h, px)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_of(cells: &[(u8, u8)]) -> String {
        cells.chunks(COLS).map(|r| r.iter().map(|&(c, _)| crate::bios::cp437(c)).collect::<String>() + "\n").collect()
    }

    fn screen_of(b: &Browser) -> String {
        let mut s = Screen::new();
        b.draw(&mut s);
        text_of(&s.cells)
    }

    #[test]
    fn browser_filters_and_navigates() {
        let dir = std::env::temp_dir().join(format!("bare86-menu-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Jeux")).unwrap();
        for f in ["b.ISO", "a.cue", "a.bin", "notes.txt", ".cache.iso"] {
            std::fs::write(dir.join(f), b"").unwrap();
        }
        std::fs::write(dir.join("Jeux/c.iso"), b"").unwrap();
        let base = dir.canonicalize().unwrap();
        let mut b = Browser::open(Target::Cd, base.clone(), Some(&base.join("b.ISO")));
        let t = screen_of(&b);
        assert!(t.contains("Jeux/") && t.contains("a.cue") && t.contains("b.ISO"), "{t}");
        assert!(!t.contains("a.bin") && !t.contains("notes.txt") && !t.contains(".cache"), "{t}");
        // « .. », Jeux/, a.cue, b.ISO : le disque en cours est présélectionné.
        assert_eq!(b.key(Key::Enter), Browsed::Chosen(base.join("b.ISO")));
        // Entrer dans Jeux, choisir c.iso.
        let mut b = Browser::open(Target::Cd, base.clone(), None);
        b.key(Key::Home);
        b.key(Key::Down);
        assert_eq!(b.key(Key::Enter), Browsed::Pending);
        b.key(Key::Down);
        assert_eq!(b.key(Key::Enter), Browsed::Chosen(base.join("Jeux/c.iso")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rasterize_size_and_colours() {
        let cells = list_page("Games", &["one".into(), "two".into()], 0, "", "Esc");
        let font = Font::builtin();
        let (w, h, px) = rasterize(&cells, &font);
        assert_eq!((w, h, px.len()), (COLS * 8, ROWS * 16, COLS * 8 * ROWS * 16));
        // Fond bleu, ligne choisie sur fond gris.
        assert!(px.contains(&0x0000AA) && px.contains(&0xAAAAAA));
        assert_eq!(cp437_of('é'), 0x82);
        assert_eq!(cp437_of('È'), b'E');
        assert_eq!(cp437_of('◄'), 0x11);
    }
}

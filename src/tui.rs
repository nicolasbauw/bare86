// SPDX-License-Identifier: GPL-3.0-or-later
//! Boîte à outils texte de l'interface en fenêtre : une grille de cellules
//! CP437 de 80×25 (palette CGA, police intégrée) et des éléments simples,
//! sans SDL, qui se pilotent au clavier et se testent sans fenêtre.
//!
//! - `Grid` : la grille, ses primitives de dessin (texte, cadre, lignes) et
//!   `rasterize` (pixels XRGB à poser par-dessus l'image) ;
//! - `Tabs` : barre d'onglets ;
//! - `Form` : liste de réglages (choix, nombre ou texte, chemin) avec défilement ;
//! - `Dialog` : boîte de confirmation à boutons ;
//! - `FilePicker` : explorateur de dossiers ou de fichiers.
//!
//! Disposition d'une page : cadre, onglets (ligne 1), corps (lignes 3 à 20),
//! aide d'une ligne (22), raccourcis (23).

// Pas encore utilisée par la fenêtre (étape 4 du plan) : seuls les tests la lisent.

use std::path::{Path, PathBuf};

use crate::font::Font;

use crate::options::PathKind;

/// Grande grille (par défaut) et grille compacte : `choose_grid` prend la plus grande qui se lit nettement.
pub const COLS: usize = 80;
pub const ROWS: usize = 25;
pub const COMPACT_COLS: usize = 64;
pub const COMPACT_ROWS: usize = 20;
/// Hauteur minimale d'une page : cadre, onglets, quelques lignes, aide, raccourcis.
pub const MIN_ROWS: usize = 12;
pub const TABS_ROW: usize = 1;
pub const BODY_TOP: usize = 3;
/// Lignes du corps d'une page de la grande grille (avant le premier affichage).
const DEFAULT_BODY_ROWS: usize = ROWS - 7;

/// Attributs de couleur (fond << 4 | texte), palette CGA.
pub mod attr {
    pub const BOX: u8 = 0x1F;
    pub const TEXT: u8 = 0x17;
    pub const TITLE: u8 = 0x1E;
    /// Ligne choisie.
    pub const SEL: u8 = 0x70;
    pub const ERROR: u8 = 0x1C;
    pub const TAB: u8 = 0x1B;
    pub const TAB_SEL: u8 = 0x70;
    pub const VALUE: u8 = 0x1F;
    pub const DIM: u8 = 0x13;
    /// Réglage modifié, pas encore appliqué.
    pub const CHANGED: u8 = 0x1E;
    /// Champ en cours de saisie.
    pub const EDIT: u8 = 0x0F;
    pub const DIALOG: u8 = 0x70;
    pub const DIALOG_TITLE: u8 = 0x74;
    pub const BUTTON_SEL: u8 = 0x1F;
}

/// Touche, telle que la fenêtre la traduit.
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
    Delete,
    Tab,
    BackTab,
    /// Ctrl+Page précédente / suivante : onglet précédent / suivant.
    TabPrev,
    TabNext,
    /// Caractère saisi (l'espace compris).
    Char(char),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub row: usize,
    pub col: usize,
    pub h: usize,
    pub w: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<(u8, u8)>,
}

impl Grid {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self { cols, rows, cells: vec![(b' ', attr::TEXT); cols * rows] }
    }

    #[cfg(test)]
    pub fn standard() -> Self {
        Self::new(COLS, ROWS)
    }

    pub fn put(&mut self, row: usize, col: usize, c: u8, a: u8) {
        if row < self.rows && col < self.cols {
            self.cells[row * self.cols + col] = (c, a);
        }
    }

    /// Texte à partir de (`row`, `col`), coupé au bord de la grille ; rend le nombre de cellules écrites.
    pub fn text(&mut self, row: usize, col: usize, text: &str, a: u8) -> usize {
        let mut n = 0;
        for (i, ch) in text.chars().enumerate() {
            if col + i >= self.cols {
                break;
            }
            self.put(row, col + i, cp437_of(ch), a);
            n += 1;
        }
        n
    }

    /// Texte dans une zone de `width` cellules : coupé avec « … » s'il est trop long, complété d'espaces sinon.
    pub fn field(&mut self, row: usize, col: usize, width: usize, text: &str, a: u8) {
        let n = text.chars().count();
        let shown: String = if n > width { text.chars().take(width.saturating_sub(3)).chain("...".chars()).collect() } else { text.to_string() };
        let written = self.text(row, col, &shown, a);
        for i in written..width {
            self.put(row, col + i, b' ', a);
        }
    }

    pub fn fill(&mut self, r: Rect, c: u8, a: u8) {
        for row in r.row..r.row + r.h {
            for col in r.col..r.col + r.w {
                self.put(row, col, c, a);
            }
        }
    }

    /// Cadre double avec titre centré sur le bord haut.
    pub fn frame(&mut self, r: Rect, title: &str, a_box: u8, a_title: u8) {
        if r.h < 2 || r.w < 2 {
            return;
        }
        let (bottom, right) = (r.row + r.h - 1, r.col + r.w - 1);
        for col in r.col..=right {
            self.put(r.row, col, 0xCD, a_box);
            self.put(bottom, col, 0xCD, a_box);
        }
        for row in r.row..=bottom {
            self.put(row, r.col, 0xBA, a_box);
            self.put(row, right, 0xBA, a_box);
        }
        self.put(r.row, r.col, 0xC9, a_box);
        self.put(r.row, right, 0xBB, a_box);
        self.put(bottom, r.col, 0xC8, a_box);
        self.put(bottom, right, 0xBC, a_box);
        if !title.is_empty() {
            let t: String = format!(" {title} ").chars().take(r.w.saturating_sub(4)).collect();
            self.text(r.row, r.col + (r.w - t.chars().count()) / 2, &t, a_title);
        }
    }

    /// Trait horizontal qui rejoint le cadre (╟──╢).
    pub fn hline(&mut self, row: usize, a: u8) {
        for col in 1..self.cols.saturating_sub(1) {
            self.put(row, col, 0xC4, a);
        }
        self.put(row, 0, 0xC7, a);
        self.put(row, self.cols - 1, 0xB6, a);
    }

    /// Texte centré sur une ligne.
    pub fn centered(&mut self, row: usize, text: &str, a: u8) {
        let n = text.chars().count().min(self.cols.saturating_sub(4));
        self.text(row, (self.cols - n) / 2, &text.chars().take(n).collect::<String>(), a);
    }

    /// Lignes du corps de page : entre le trait sous les onglets et celui au-dessus de l'aide.
    pub fn body_rows(&self) -> usize {
        self.rows.saturating_sub(BODY_TOP + 4)
    }

    /// Ligne de l'aide d'une ligne, puis celle des raccourcis.
    pub fn help_row(&self) -> usize {
        self.rows.saturating_sub(3)
    }

    pub fn footer_row(&self) -> usize {
        self.rows.saturating_sub(2)
    }

    /// Les caractères, une ligne par rangée (tests et diagnostic).
    pub fn to_text(&self) -> String {
        self.cells.chunks(self.cols).map(|r| r.iter().map(|&(c, _)| crate::bios::cp437(c)).collect::<String>().trim_end().to_string() + "\n").collect()
    }
}

/// Cadre de page : bordure, titre, traits sous les onglets et au-dessus de l'aide.
pub fn chrome(g: &mut Grid, title: &str) {
    let full = Rect { row: 0, col: 0, h: g.rows, w: g.cols };
    g.fill(full, b' ', attr::TEXT);
    g.frame(full, title, attr::BOX, attr::TITLE);
    g.hline(BODY_TOP - 1, attr::BOX);
    g.hline(g.rows.saturating_sub(4), attr::BOX);
}

/// Aide d'une ligne (ligne 22).
pub fn help(g: &mut Grid, text: &str, a: u8) {
    g.field(g.help_row(), 2, g.cols - 4, text, a);
}

/// Raccourcis (ligne 23), centrés.
pub fn footer(g: &mut Grid, text: &str) {
    g.centered(g.footer_row(), text, attr::BOX);
}

/// Pixels XRGB de la grille : (`cols` × largeur de police) × (`rows` × hauteur).
pub fn rasterize(g: &Grid, font: &Font) -> (usize, usize, Vec<u32>) {
    let (fw, fh) = (font.width, font.height);
    let (w, h) = (g.cols * fw, g.rows * fh);
    let mut px = vec![0u32; w * h];
    for (i, &(c, a)) in g.cells.iter().enumerate() {
        let (row, col) = (i / g.cols, i % g.cols);
        let (fg, bg) = (PALETTE[usize::from(a & 0x0F)], PALETTE[usize::from(a >> 4 & 0x07)]);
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

/// Facteur d'agrandissement dans une fenêtre `win` : entier (points nets), le plus grand qui tient à
/// 2 % de marge ; fractionnaire seulement dans une fenêtre plus petite que l'image (réduction).
pub fn scale(win: (f32, f32), image: (usize, usize)) -> f32 {
    let fit = (win.0 * 0.98 / image.0 as f32).min(win.1 * 0.98 / image.1 as f32);
    if fit < 1.0 { fit.max(0.1) } else { fit.floor() }
}

/// Grille à utiliser dans une fenêtre `win` pour des cellules de `cell` points, quand la page voudrait
/// `wanted` lignes : la grande (80 colonnes) ou la compacte (64), selon celle qui s'affiche le plus large à
/// un facteur entier ; la hauteur est celle que la page demande, plafonnée par la grille. Une fenêtre où la
/// grande ne tient qu'en ×1 prend ainsi la compacte en ×2 : plus lisible, toujours nette.
pub fn choose_grid(win: (f32, f32), cell: (usize, usize), wanted: usize) -> (usize, usize) {
    let sized = |cols: usize, max_rows: usize| (cols, wanted.clamp(MIN_ROWS, max_rows));
    let shown = |(c, r): (usize, usize)| scale(win, (c * cell.0, r * cell.1)) * (c * cell.0) as f32;
    let (big, small) = (sized(COLS, ROWS), sized(COMPACT_COLS, COMPACT_ROWS));
    if shown(small) > shown(big) { small } else { big }
}

// ───────────────────────────── Onglets ─────────────────────────────

pub struct Tabs {
    titles: Vec<String>,
    sel: usize,
}

impl Tabs {
    pub fn new<S: Into<String>>(titles: impl IntoIterator<Item = S>) -> Self {
        Self { titles: titles.into_iter().map(Into::into).collect(), sel: 0 }
    }

    pub fn sel(&self) -> usize {
        self.sel
    }

    pub fn select(&mut self, i: usize) {
        self.sel = i.min(self.titles.len().saturating_sub(1));
    }

    /// Changement d'onglet (Tab, Maj+Tab, Ctrl+Page précédente et suivante) ; `true` s'il a eu lieu.
    pub fn key(&mut self, key: Key) -> bool {
        let n = self.titles.len();
        if n == 0 {
            return false;
        }
        match key {
            Key::Tab | Key::TabNext => self.sel = (self.sel + 1) % n,
            Key::BackTab | Key::TabPrev => self.sel = (self.sel + n - 1) % n,
            _ => return false,
        }
        true
    }

    /// Les onglets, sur `row`, de la colonne 3 à `cols − 4` : la barre défile pour garder l'onglet
    /// choisi visible (◄ ► aux bouts). Chaque onglet est précédé d'une espace ; le choisi est en
    /// vidéo inverse, avec l'espace de part et d'autre.
    pub fn draw(&self, g: &mut Grid, row: usize) {
        let width = |t: &String| t.chars().count() + 1;
        let avail = g.cols.saturating_sub(6);
        let mut start = 0;
        while start < self.sel && self.titles[start..=self.sel].iter().map(width).sum::<usize>() > avail {
            start += 1;
        }
        let mut col = 3;
        let mut last = start;
        let mut sel_end = None;
        for (i, t) in self.titles.iter().enumerate().skip(start) {
            if col - 3 + width(t) > avail {
                break;
            }
            let a = if i == self.sel { attr::TAB_SEL } else { attr::TAB };
            col += g.text(row, col, &format!(" {t}"), a);
            if i == self.sel {
                sel_end = Some(col);
            }
            last = i;
        }
        if let Some(c) = sel_end {
            g.put(row, c, b' ', attr::TAB_SEL);
        }
        if start > 0 {
            g.put(row, 1, 0x11, attr::TITLE);
        }
        if last + 1 < self.titles.len() {
            g.put(row, g.cols - 2, 0x10, attr::TITLE);
        }
    }
}

/// Haut de liste qui garde la ligne choisie visible (la grille a pu changer de hauteur depuis la dernière touche).
fn keep_visible(top: usize, sel: usize, rows: usize) -> usize {
    if sel < top {
        sel
    } else if rows > 0 && sel >= top + rows {
        sel + 1 - rows
    } else {
        top
    }
}

// ───────────────────────────── Formulaire ─────────────────────────────

/// Contrôle d'une saisie : `Err(message)` la refuse.
#[derive(Clone)]
pub struct Check(std::rc::Rc<dyn Fn(&str) -> Result<(), String>>);

impl Check {
    pub fn new(f: impl Fn(&str) -> Result<(), String> + 'static) -> Self {
        Self(std::rc::Rc::new(f))
    }
}

impl std::fmt::Debug for Check {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Check")
    }
}

/// Éditeur d'une ligne de réglage.
#[derive(Clone, Debug)]
pub enum Editor {
    /// Une valeur parmi une liste fermée ; la première est la valeur par défaut. Cases à cocher
    /// (« no », « yes ») et trois états (« default », « on », « off ») sont des cas particuliers.
    Cycle { choices: Vec<String>, sel: usize },
    /// Texte ou nombre saisi ; vide : valeur par défaut. `check` refuse une saisie (message).
    Text { value: String, check: Option<Check> },
    /// Chemin : Entrée ouvre l'explorateur (`FormEvent::Browse`), Espace permet de le taper.
    Path {
        value: String,
        #[allow(dead_code)] // la nature du chemin (fichier, dossier) est choisie par l'appelant
        kind: PathKind,
    },
}

impl Editor {
    pub fn cycle<S: Into<String>>(choices: impl IntoIterator<Item = S>, sel: usize) -> Self {
        Editor::Cycle { choices: choices.into_iter().map(Into::into).collect(), sel }
    }

    /// Valeur affichée (vide si c'est le défaut pour un texte).
    pub fn shown(&self) -> String {
        match self {
            Editor::Cycle { choices, sel } => choices.get(*sel).cloned().unwrap_or_default(),
            Editor::Text { value, .. } | Editor::Path { value, .. } => value.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    pub label: String,
    /// Aide d'une ligne, au pied de la page quand la ligne est choisie.
    pub help: String,
    pub editor: Editor,
    /// Valeur affichée quand le texte est vide (« default »…).
    pub placeholder: String,
    /// Modifié, pas encore appliqué (marque « * »).
    pub changed: bool,
    /// Origine du réglage, à droite (« profile », « bare86.conf »…).
    pub note: String,
}

impl Row {
    pub fn new(label: &str, help: &str, editor: Editor) -> Self {
        Self { label: label.into(), help: help.into(), editor, placeholder: "default".into(), changed: false, note: String::new() }
    }
}

#[derive(Debug, PartialEq)]
pub enum FormEvent {
    None,
    /// La valeur de la ligne a changé.
    Changed(usize),
    /// Choisir un chemin pour la ligne (le résultat revient par `set_path`).
    Browse(usize),
    /// Saisie refusée : message.
    Rejected(String),
}

pub struct Form {
    pub rows: Vec<Row>,
    sel: usize,
    top: usize,
    /// Saisie en cours : tampon et erreur de la dernière validation.
    editing: Option<(String, Option<String>)>,
    /// Lignes visibles, selon la grille du dernier affichage.
    visible: std::cell::Cell<usize>,
}

const LABEL_COL: usize = 4;
const LABEL_W: usize = 22;
const VALUE_COL: usize = 28;
const VALUE_W: usize = 34;
const NOTE_COL: usize = 63;
/// Colonnes à partir desquelles la note d'origine à droite (profil, fichier…) a sa place.
const NOTE_MIN_COLS: usize = 80;

impl Form {
    pub fn new(rows: Vec<Row>) -> Self {
        Self { rows, sel: 0, top: 0, editing: None, visible: std::cell::Cell::new(DEFAULT_BODY_ROWS) }
    }

    pub fn sel(&self) -> usize {
        self.sel
    }

    /// Place la sélection sur la ligne `i` (pilotage par script).
    pub fn select(&mut self, i: usize) {
        self.sel = i.min(self.rows.len().saturating_sub(1));
        self.scroll();
    }

    /// Une saisie est en cours : toutes les touches lui reviennent (Échap l'abandonne).
    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    /// Aide de la ligne choisie, ou erreur de la saisie.
    pub fn help_line(&self) -> (String, u8) {
        if let Some((_, Some(e))) = &self.editing {
            return (e.clone(), attr::ERROR);
        }
        (self.rows.get(self.sel).map(|r| r.help.clone()).unwrap_or_default(), attr::TEXT)
    }

    pub fn set_path(&mut self, row: usize, path: &str) {
        if let Some(Row { editor: Editor::Path { value, .. }, changed, .. }) = self.rows.get_mut(row) {
            *value = path.to_string();
            *changed = true;
        }
    }

    fn scroll(&mut self) {
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + self.visible.get() {
            self.top = self.sel + 1 - self.visible.get();
        }
    }

    pub fn key(&mut self, key: Key) -> FormEvent {
        if self.rows.is_empty() {
            return FormEvent::None;
        }
        if self.editing.is_some() {
            return self.key_editing(key);
        }
        let last = self.rows.len() - 1;
        let i = self.sel;
        match key {
            Key::Up => self.sel = i.saturating_sub(1),
            Key::Down => self.sel = (i + 1).min(last),
            Key::PageUp => self.sel = i.saturating_sub(self.visible.get()),
            Key::PageDown => self.sel = (i + self.visible.get()).min(last),
            Key::Home => self.sel = 0,
            Key::End => self.sel = last,
            Key::Left | Key::Right | Key::Char(' ') | Key::Enter => return self.activate(key),
            Key::Delete | Key::Backspace => return self.reset(),
            _ => {}
        }
        self.scroll();
        FormEvent::None
    }

    fn reset(&mut self) -> FormEvent {
        let i = self.sel;
        let changed = match &mut self.rows[i].editor {
            Editor::Cycle { sel, .. } => std::mem::replace(sel, 0) != 0,
            Editor::Text { value, .. } | Editor::Path { value, .. } => !std::mem::take(value).is_empty(),
        };
        if changed {
            self.rows[i].changed = true;
            FormEvent::Changed(i)
        } else {
            FormEvent::None
        }
    }

    fn activate(&mut self, key: Key) -> FormEvent {
        let i = self.sel;
        match &mut self.rows[i].editor {
            Editor::Cycle { choices, sel } => {
                let n = choices.len();
                // Entrée ne change pas la valeur : seules ←→ (et Espace, pour une case) la changent.
                if n < 2 || key == Key::Enter {
                    return FormEvent::None;
                }
                *sel = if key == Key::Left { (*sel + n - 1) % n } else { (*sel + 1) % n };
                self.rows[i].changed = true;
                FormEvent::Changed(i)
            }
            Editor::Text { value, .. } => {
                if matches!(key, Key::Enter | Key::Char(' ')) {
                    self.editing = Some((value.clone(), None));
                }
                FormEvent::None
            }
            Editor::Path { value, .. } => {
                match key {
                    Key::Enter => return FormEvent::Browse(i),
                    Key::Char(' ') => self.editing = Some((value.clone(), None)),
                    _ => {}
                }
                FormEvent::None
            }
        }
    }

    fn key_editing(&mut self, key: Key) -> FormEvent {
        let i = self.sel;
        let Some((buf, err)) = &mut self.editing else { return FormEvent::None };
        *err = None;
        match key {
            Key::Esc => self.editing = None,
            Key::Char(c) if !c.is_control() => buf.push(c),
            Key::Backspace => {
                buf.pop();
            }
            Key::Delete => buf.clear(),
            Key::Enter => {
                let text = buf.trim().to_string();
                let check = match &self.rows[i].editor {
                    Editor::Text { check, .. } => check.clone(),
                    _ => None,
                };
                // Le contrôle vaut pour un texte non vide (vide : retour au défaut).
                let verdict = match (check, text.is_empty()) {
                    (Some(c), false) => (c.0)(&text),
                    _ => Ok(()),
                };
                return match verdict {
                    Ok(()) => {
                        if let Editor::Text { value, .. } | Editor::Path { value, .. } = &mut self.rows[i].editor {
                            *value = text;
                        }
                        self.rows[i].changed = true;
                        self.editing = None;
                        FormEvent::Changed(i)
                    }
                    Err(e) => {
                        *err = Some(e.clone());
                        FormEvent::Rejected(e)
                    }
                };
            }
            _ => {}
        }
        FormEvent::None
    }

    /// Dessine les lignes dans le corps de la page.
    pub fn draw(&self, g: &mut Grid) {
        let visible = g.body_rows();
        self.visible.set(visible);
        let value_w = if g.cols >= NOTE_MIN_COLS { VALUE_W } else { (g.cols - 2).saturating_sub(VALUE_COL) };
        let top = keep_visible(self.top, self.sel, visible);
        for (n, (i, row)) in self.rows.iter().enumerate().skip(top).take(visible).enumerate() {
            let y = BODY_TOP + n;
            let selected = i == self.sel;
            let base = if selected { attr::SEL } else { attr::TEXT };
            for col in 2..g.cols - 2 {
                g.put(y, col, b' ', base);
            }
            if row.changed {
                g.put(y, 2, b'*', if selected { attr::SEL } else { attr::CHANGED });
            }
            g.field(y, LABEL_COL, LABEL_W, &row.label, base);
            let editing = selected.then_some(self.editing.as_ref()).flatten();
            let (shown, a) = match (editing, &row.editor) {
                (Some((buf, _)), _) => (format!("{buf}_"), attr::EDIT),
                (None, Editor::Cycle { choices, .. }) if choices.len() > 1 => (format!("◄ {} ►", row.editor.shown()), if selected { attr::SEL } else { attr::VALUE }),
                (None, Editor::Cycle { .. }) => (row.editor.shown(), base),
                (None, e) if e.shown().is_empty() => (row.placeholder.clone(), if selected { attr::SEL } else { attr::DIM }),
                (None, e) => (e.shown(), if selected { attr::SEL } else { attr::VALUE }),
            };
            // Un chemin long garde sa fin (le nom du fichier).
            let shown = if shown.chars().count() > value_w { format!("...{}", shown.chars().rev().take(value_w.saturating_sub(3)).collect::<Vec<_>>().into_iter().rev().collect::<String>()) } else { shown };
            g.field(y, VALUE_COL, value_w, &shown, a);
            if !row.note.is_empty() && g.cols >= NOTE_MIN_COLS {
                g.field(y, NOTE_COL, g.cols - 2 - NOTE_COL, &row.note, if selected { attr::SEL } else { attr::DIM });
            }
        }
        if top > 0 {
            g.put(BODY_TOP, g.cols - 2, 0x18, attr::TITLE);
        }
        if top + visible < self.rows.len() {
            g.put(BODY_TOP + visible - 1, g.cols - 2, 0x19, attr::TITLE);
        }
    }
}

// ───────────────────────────── Liste ─────────────────────────────

#[derive(Debug, PartialEq, Eq)]
pub enum ListEvent {
    None,
    /// Entrée sur cette ligne.
    Chosen(usize),
}

/// Liste de lignes de texte, une choisie, qui défile (onglet Games, choix d'un programme).
pub struct List {
    pub items: Vec<String>,
    sel: usize,
    top: std::cell::Cell<usize>,
    visible: std::cell::Cell<usize>,
}

impl List {
    pub fn new(items: Vec<String>) -> Self {
        Self { items, sel: 0, top: std::cell::Cell::new(0), visible: std::cell::Cell::new(DEFAULT_BODY_ROWS) }
    }

    pub fn sel(&self) -> usize {
        self.sel
    }

    pub fn select(&mut self, i: usize) {
        self.sel = i.min(self.items.len().saturating_sub(1));
    }

    pub fn key(&mut self, key: Key) -> ListEvent {
        let Some(last) = self.items.len().checked_sub(1) else { return ListEvent::None };
        let page = self.visible.get().max(1);
        match key {
            Key::Up => self.sel = self.sel.saturating_sub(1),
            Key::Down => self.sel = (self.sel + 1).min(last),
            Key::PageUp => self.sel = self.sel.saturating_sub(page),
            Key::PageDown => self.sel = (self.sel + page).min(last),
            Key::Home => self.sel = 0,
            Key::End => self.sel = last,
            Key::Enter => return ListEvent::Chosen(self.sel.min(last)),
            _ => {}
        }
        ListEvent::None
    }

    /// Dessine `rows` lignes à partir de la ligne `first` du corps ; `empty` si la liste l'est.
    pub fn draw(&self, g: &mut Grid, first: usize, rows: usize, empty: &str) {
        self.visible.set(rows);
        if self.items.is_empty() {
            g.field(BODY_TOP + first, 4, g.cols.saturating_sub(6), empty, attr::DIM);
            return;
        }
        let top = keep_visible(self.top.get(), self.sel, rows);
        self.top.set(top);
        for (n, (i, item)) in self.items.iter().enumerate().skip(top).take(rows).enumerate() {
            let y = BODY_TOP + first + n;
            let a = if i == self.sel { attr::SEL } else { attr::TEXT };
            for col in 2..g.cols - 2 {
                g.put(y, col, b' ', a);
            }
            g.field(y, 3, g.cols.saturating_sub(6), item, a);
        }
        if top > 0 {
            g.put(BODY_TOP + first, g.cols - 2, 0x18, attr::TITLE);
        }
        if top + rows < self.items.len() {
            g.put(BODY_TOP + first + rows - 1, g.cols - 2, 0x19, attr::TITLE);
        }
    }
}

// ───────────────────────────── Boîte de dialogue ─────────────────────────────

#[derive(Debug, PartialEq, Eq)]
pub enum DialogResult {
    Pending,
    /// Bouton choisi (indice).
    Button(usize),
    Cancelled,
}

pub struct Dialog {
    title: String,
    lines: Vec<String>,
    buttons: Vec<String>,
    sel: usize,
}

impl Dialog {
    pub fn new(title: &str, lines: &[&str], buttons: &[&str]) -> Self {
        Self { title: title.into(), lines: lines.iter().map(|s| s.to_string()).collect(), buttons: buttons.iter().map(|s| s.to_string()).collect(), sel: 0 }
    }

    pub fn key(&mut self, key: Key) -> DialogResult {
        let n = self.buttons.len();
        match key {
            Key::Esc => return DialogResult::Cancelled,
            Key::Left | Key::BackTab | Key::Up => self.sel = (self.sel + n.max(1) - 1) % n.max(1),
            Key::Right | Key::Tab | Key::Down => self.sel = (self.sel + 1) % n.max(1),
            Key::Enter if n > 0 => return DialogResult::Button(self.sel),
            // Initiale d'un bouton.
            Key::Char(c) => {
                if let Some(i) = self.buttons.iter().position(|b| b.chars().next().is_some_and(|f| f.eq_ignore_ascii_case(&c))) {
                    return DialogResult::Button(i);
                }
            }
            _ => {}
        }
        DialogResult::Pending
    }

    /// Boîte centrée par-dessus la page.
    pub fn draw(&self, g: &mut Grid) {
        let buttons: Vec<String> = self.buttons.iter().map(|b| format!(" {b} ")).collect();
        let buttons_w: usize = buttons.iter().map(|b| b.chars().count() + 2).sum();
        let inner = self.lines.iter().map(|l| l.chars().count()).chain([buttons_w, self.title.chars().count() + 4]).max().unwrap_or(0);
        let w = (inner + 6).min(g.cols - 2);
        let h = self.lines.len() + 5;
        let r = Rect { row: (g.rows.saturating_sub(h)) / 2, col: (g.cols - w) / 2, h, w };
        g.fill(r, b' ', attr::DIALOG);
        g.frame(r, &self.title, attr::DIALOG, attr::DIALOG_TITLE);
        for (i, l) in self.lines.iter().enumerate() {
            g.field(r.row + 2 + i, r.col + 3, w - 6, l, attr::DIALOG);
        }
        let mut col = r.col + (w - buttons_w) / 2;
        for (i, b) in buttons.iter().enumerate() {
            let a = if i == self.sel { attr::BUTTON_SEL } else { attr::DIALOG };
            col += g.text(r.row + h - 2, col, b, a) + 2;
        }
    }
}

// ───────────────────────────── Explorateur ─────────────────────────────

#[derive(Debug, PartialEq, Eq)]
pub enum Picked {
    Pending,
    Chosen(PathBuf),
    Cancelled,
}

/// Choix d'un fichier existant (filtré par extensions) ou d'un dossier.
pub struct FilePicker {
    title: String,
    dir_only: bool,
    exts: Vec<String>,
    dir: PathBuf,
    /// Entrées : nom, dossier.
    entries: Vec<(String, bool)>,
    sel: usize,
    top: usize,
    /// Lignes de liste visibles, selon la grille du dernier affichage.
    rows: std::cell::Cell<usize>,
}

/// Première entrée du mode « dossier » : choisir le dossier affiché.
const THIS_FOLDER: &str = "[ select this folder ]";

impl FilePicker {
    /// Nom de l'entrée choisie (« / » à la fin d'un dossier).
    #[cfg(test)]
    pub fn current(&self) -> Option<String> {
        self.entries.get(self.sel).map(|(n, d)| if *d { format!("{n}/") } else { n.clone() })
    }

    /// `kind` : `PathKind::Dir` ou `File` (un fichier à créer se tape, il ne se choisit pas) ; `exts` : extensions
    /// proposées (sans point ; vide : tous les fichiers) ; `current` : valeur actuelle, pour partir de son dossier.
    pub fn open(title: &str, kind: PathKind, exts: &[&str], current: Option<&Path>) -> Self {
        let start = current
            .map(|p| if p.is_dir() { p } else { p.parent().unwrap_or(p) })
            .filter(|p| !p.as_os_str().is_empty() && p.is_dir())
            .map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("/"));
        let mut p = Self { title: title.into(), dir_only: kind == PathKind::Dir, exts: exts.iter().map(|e| e.to_ascii_lowercase()).collect(), dir: start, entries: Vec::new(), sel: 0, top: 0, rows: std::cell::Cell::new(DEFAULT_BODY_ROWS - 2) };
        p.load();
        let name = current.and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned());
        if let Some(i) = name.and_then(|n| p.entries.iter().position(|(e, _)| *e == n)) {
            p.sel = i;
            p.scroll();
        }
        p
    }

    #[cfg(test)]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn load(&mut self) {
        let (mut dirs, mut files) = (Vec::new(), Vec::new());
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            for e in rd.filter_map(Result::ok) {
                let Ok(name) = e.file_name().into_string() else { continue };
                if name.starts_with('.') {
                    continue;
                }
                let path = e.path();
                if path.is_dir() {
                    dirs.push(name);
                } else if !self.dir_only
                    && (self.exts.is_empty() || path.extension().and_then(|x| x.to_str()).is_some_and(|x| self.exts.iter().any(|e| x.eq_ignore_ascii_case(e))))
                {
                    files.push(name);
                }
            }
        }
        dirs.sort_by_key(|n| n.to_lowercase());
        files.sort_by_key(|n| n.to_lowercase());
        self.entries.clear();
        if self.dir_only {
            self.entries.push((THIS_FOLDER.into(), false));
        }
        if self.dir.parent().is_some() {
            self.entries.push(("..".into(), true));
        }
        self.entries.extend(dirs.into_iter().map(|d| (d, true)));
        self.entries.extend(files.into_iter().map(|f| (f, false)));
        self.sel = 0;
        self.top = 0;
    }

    fn scroll(&mut self) {
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + self.rows.get() {
            self.top = self.sel + 1 - self.rows.get();
        }
    }

    fn enter(&mut self) -> Option<PathBuf> {
        let (name, is_dir) = self.entries.get(self.sel)?.clone();
        if self.dir_only && name == THIS_FOLDER {
            return Some(self.dir.clone());
        }
        if !is_dir {
            return Some(self.dir.join(name));
        }
        let next = if name == ".." { self.dir.parent()?.to_path_buf() } else { self.dir.join(&name) };
        let from = self.dir.file_name().map(|n| n.to_string_lossy().into_owned());
        self.dir = next;
        self.load();
        // En remontant, le dossier quitté reste sélectionné.
        if let Some(i) = from.filter(|_| name == "..").and_then(|f| self.entries.iter().position(|(n, _)| *n == f)) {
            self.sel = i;
        }
        None
    }

    pub fn key(&mut self, key: Key) -> Picked {
        let n = self.entries.len();
        match key {
            Key::Esc => return Picked::Cancelled,
            Key::Up => self.sel = self.sel.saturating_sub(1),
            Key::Down => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Key::PageUp => self.sel = self.sel.saturating_sub(self.rows.get()),
            Key::PageDown => self.sel = (self.sel + self.rows.get()).min(n.saturating_sub(1)),
            Key::Home => self.sel = 0,
            Key::End => self.sel = n.saturating_sub(1),
            Key::Left | Key::Backspace => {
                if let Some(i) = self.entries.iter().position(|(e, _)| e == "..") {
                    self.sel = i;
                    self.enter();
                }
            }
            Key::Enter | Key::Right => {
                if let Some(path) = self.enter().filter(|_| key == Key::Enter || self.dir_only_chosen()) {
                    return Picked::Chosen(path);
                }
            }
            _ => {}
        }
        self.scroll();
        Picked::Pending
    }

    /// `→` sur « select this folder » choisit aussi (sinon il n'entre que dans les dossiers).
    fn dir_only_chosen(&self) -> bool {
        false
    }

    pub fn draw(&self, g: &mut Grid) {
        let list_rows = g.body_rows().saturating_sub(2);
        self.rows.set(list_rows);
        let dir = self.dir.to_string_lossy();
        let width = g.cols - 6;
        let shown: String = if dir.chars().count() > width { format!("...{}", dir.chars().rev().take(width - 3).collect::<Vec<_>>().into_iter().rev().collect::<String>()) } else { dir.into_owned() };
        g.text(BODY_TOP, 3, &self.title, attr::TITLE);
        g.field(BODY_TOP + 1, 3, width, &shown, attr::VALUE);
        if self.entries.is_empty() {
            g.text(BODY_TOP + 3, 3, "(nothing here)", attr::DIM);
        }
        let top = keep_visible(self.top, self.sel, list_rows);
        for (n, (i, (name, is_dir))) in self.entries.iter().enumerate().skip(top).take(list_rows).enumerate() {
            let y = BODY_TOP + 2 + n;
            let a = if i == self.sel { attr::SEL } else { attr::TEXT };
            for col in 2..g.cols - 2 {
                g.put(y, col, b' ', a);
            }
            let text = if *is_dir { format!("{name}/") } else { name.clone() };
            g.field(y, 3, width, &text, a);
        }
        if top > 0 {
            g.put(BODY_TOP + 2, g.cols - 2, 0x18, attr::TITLE);
        }
        if top + list_rows < self.entries.len() {
            g.put(BODY_TOP + 1 + list_rows, g.cols - 2, 0x19, attr::TITLE);
        }
    }
}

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


/// Palette CGA (XRGB).
pub(crate) const PALETTE: [u32; 16] = [
    0x000000, 0x0000AA, 0x00AA00, 0x00AAAA, 0xAA0000, 0xAA00AA, 0xAA5500, 0xAAAAAA, 0x555555, 0x5555FF, 0x55FF55, 0x55FFFF, 0xFF5555,
    0xFF55FF, 0xFFFF55, 0xFFFFFF,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| Row::new(&format!("Option {i}"), &format!("help {i}"), Editor::cycle(["off", "on"], 0))).collect()
    }

    fn positive(s: &str) -> Result<(), String> {
        s.parse::<f64>().ok().filter(|v| *v > 0.0).map(|_| ()).ok_or_else(|| "a positive number".into())
    }

    #[test]
    fn grid_primitives_clip_and_frame() {
        let mut g = Grid::new(10, 4);
        assert_eq!(g.text(0, 7, "abcdef", attr::TEXT), 3);
        g.field(1, 0, 6, "hello world", attr::TEXT);
        assert!(g.to_text().starts_with("       abc\nhel...\n"), "{}", g.to_text());
        let mut g = Grid::new(12, 5);
        g.frame(Rect { row: 0, col: 0, h: 5, w: 12 }, "T", attr::BOX, attr::TITLE);
        let t = g.to_text();
        assert!(t.starts_with("╔═══ T ════╗\n") && t.ends_with("╚══════════╝\n"), "{t}");
    }

    #[test]
    fn tabs_cycle_and_scroll_in_a_narrow_grid() {
        let mut t = Tabs::new(["Games", "Media", "Machine", "Sound", "Video"]);
        assert!(t.key(Key::TabNext) && t.sel() == 1);
        assert!(t.key(Key::BackTab) && t.key(Key::TabPrev) && t.sel() == 4);
        assert!(!t.key(Key::Enter));
        // Grille étroite : l'onglet choisi reste visible, avec ◄ ►.
        let mut g = Grid::new(30, 3);
        t.select(4);
        t.draw(&mut g, 1);
        let line = g.to_text().lines().nth(1).unwrap().to_string();
        assert!(line.contains("Video") && line.trim_start().starts_with('◄'), "{line}");
        t.select(0);
        let mut g = Grid::new(30, 3);
        t.draw(&mut g, 1);
        let line = g.to_text().lines().nth(1).unwrap().to_string();
        assert!(line.contains("Games") && line.ends_with('►'), "{line}");
        // Largeur standard : tout tient.
        let t = Tabs::new(["Games", "Media", "Machine", "Sound", "Video", "Input", "Network", "Capture", "Advanced", "Help"]);
        let mut g = Grid::standard();
        t.draw(&mut g, 1);
        let line = g.to_text().lines().nth(1).unwrap().to_string();
        assert!(line.contains("Advanced") && line.contains("Help") && !line.contains('►'), "{line}");
    }

    #[test]
    fn form_cycles_resets_and_marks_changes() {
        let mut f = Form::new(vec![
            Row::new("Case", "a switch", Editor::cycle(["off", "on"], 0)),
            Row::new("Mode", "three states", Editor::cycle(["default", "on", "off"], 0)),
        ]);
        assert_eq!(f.key(Key::Char(' ')), FormEvent::Changed(0));
        assert_eq!(f.rows[0].editor.shown(), "on");
        assert!(f.rows[0].changed);
        assert_eq!(f.key(Key::Down), FormEvent::None);
        assert_eq!(f.key(Key::Left), FormEvent::Changed(1));
        assert_eq!(f.rows[1].editor.shown(), "off");
        assert_eq!(f.key(Key::Right), FormEvent::Changed(1));
        assert_eq!(f.rows[1].editor.shown(), "default");
        // Suppr : retour au défaut ; sans effet s'il y est déjà.
        // Entrée ne change rien ; Espace avance, comme une case à cocher.
        assert_eq!(f.key(Key::Enter), FormEvent::None);
        assert_eq!(f.rows[1].editor.shown(), "default");
        assert_eq!(f.key(Key::Char(' ')), FormEvent::Changed(1));
        assert_eq!(f.rows[1].editor.shown(), "on");
        assert_eq!(f.key(Key::Delete), FormEvent::Changed(1));
        assert_eq!(f.rows[1].editor.shown(), "default");
        assert_eq!(f.key(Key::Delete), FormEvent::None);
    }

    #[test]
    fn form_text_editing_validates() {
        let mut f = Form::new(vec![Row::new("Speed", "MIPS", Editor::Text { value: String::new(), check: Some(Check::new(positive)) })]);
        assert!(!f.is_editing());
        f.key(Key::Enter);
        assert!(f.is_editing());
        for c in "-5".chars() {
            f.key(Key::Char(c));
        }
        assert_eq!(f.key(Key::Enter), FormEvent::Rejected("a positive number".into()));
        assert!(f.is_editing());
        assert_eq!(f.help_line(), ("a positive number".into(), attr::ERROR));
        // Retour arrière, puis une valeur acceptée.
        f.key(Key::Backspace);
        f.key(Key::Backspace);
        for c in "200".chars() {
            f.key(Key::Char(c));
        }
        assert_eq!(f.key(Key::Enter), FormEvent::Changed(0));
        assert!(!f.is_editing());
        assert_eq!(f.rows[0].editor.shown(), "200");
        // Échap abandonne ; vide revient au défaut sans contrôle.
        f.key(Key::Enter);
        f.key(Key::Char('x'));
        f.key(Key::Esc);
        assert_eq!(f.rows[0].editor.shown(), "200");
        f.key(Key::Enter);
        f.key(Key::Delete);
        assert_eq!(f.key(Key::Enter), FormEvent::Changed(0));
        assert_eq!(f.rows[0].editor.shown(), "");
    }

    #[test]
    fn form_path_asks_the_caller_to_browse() {
        let mut f = Form::new(vec![Row::new("Hard disk", "image", Editor::Path { value: String::new(), kind: PathKind::File })]);
        assert_eq!(f.key(Key::Enter), FormEvent::Browse(0));
        f.set_path(0, "/jeux/c.img");
        assert_eq!(f.rows[0].editor.shown(), "/jeux/c.img");
        assert!(f.rows[0].changed);
        // Espace : la taper.
        f.key(Key::Char(' '));
        assert!(f.is_editing());
        f.key(Key::Esc);
    }

    #[test]
    fn form_scrolls_to_keep_the_selection_visible() {
        let mut f = Form::new(rows(40));
        for _ in 0..30 {
            f.key(Key::Down);
        }
        let mut g = Grid::standard();
        f.draw(&mut g);
        let t = g.to_text();
        assert!(t.contains("Option 30") && !t.contains("Option 0 ") && t.contains('↑'), "{t}");
        f.key(Key::Home);
        let mut g = Grid::standard();
        f.draw(&mut g);
        let t = g.to_text();
        assert!(t.contains("Option 0") && !t.contains("Option 30") && t.contains("↓"), "{t}");
        f.key(Key::End);
        assert_eq!(f.sel(), 39);
        f.key(Key::PageUp);
        assert_eq!(f.sel(), 39 - 18);
    }

    #[test]
    fn dialog_buttons() {
        let mut d = Dialog::new("Restart", &["The guest program will be lost."], &["Restart", "Cancel"]);
        assert_eq!(d.key(Key::Right), DialogResult::Pending);
        assert_eq!(d.key(Key::Enter), DialogResult::Button(1));
        assert_eq!(d.key(Key::Left), DialogResult::Pending);
        assert_eq!(d.key(Key::Enter), DialogResult::Button(0));
        assert_eq!(d.key(Key::Char('c')), DialogResult::Button(1));
        assert_eq!(d.key(Key::Esc), DialogResult::Cancelled);
        let mut g = Grid::standard();
        chrome(&mut g, "Bare86");
        d.draw(&mut g);
        let t = g.to_text();
        assert!(t.contains("The guest program will be lost.") && t.contains(" Restart ") && t.contains(" Cancel "), "{t}");
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bare86-tui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Games")).unwrap();
        for f in ["b.ISO", "a.cue", "a.bin", "notes.txt", ".hidden.iso"] {
            std::fs::write(dir.join(f), b"").unwrap();
        }
        std::fs::write(dir.join("Games/c.iso"), b"").unwrap();
        dir.canonicalize().unwrap()
    }

    #[test]
    fn picker_filters_files_and_navigates() {
        let dir = scratch("file");
        let mut p = FilePicker::open("CD image", PathKind::File, &["iso", "cue"], Some(&dir.join("b.ISO")));
        let mut g = Grid::standard();
        p.draw(&mut g);
        let t = g.to_text();
        assert!(t.contains("Games/") && t.contains("a.cue") && t.contains("b.ISO"), "{t}");
        assert!(!t.contains("a.bin") && !t.contains("notes.txt") && !t.contains(".hidden"), "{t}");
        // « .. », Games/, a.cue, b.ISO : l'image actuelle est présélectionnée.
        assert_eq!(p.key(Key::Enter), Picked::Chosen(dir.join("b.ISO")));
        p.key(Key::Home);
        p.key(Key::Down);
        assert_eq!(p.key(Key::Enter), Picked::Pending);
        assert_eq!(p.dir(), dir.join("Games"));
        p.key(Key::Down);
        assert_eq!(p.key(Key::Enter), Picked::Chosen(dir.join("Games/c.iso")));
        // Retour : le dossier quitté est sélectionné.
        assert_eq!(p.key(Key::Left), Picked::Pending);
        assert_eq!(p.dir(), dir);
        assert_eq!(p.key(Key::Esc), Picked::Cancelled);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn picker_chooses_a_folder() {
        let dir = scratch("dir");
        let mut p = FilePicker::open("Mount", PathKind::Dir, &[], Some(&dir));
        let mut g = Grid::standard();
        p.draw(&mut g);
        let t = g.to_text();
        assert!(t.contains("[ select this folder ]") && t.contains("Games/") && !t.contains("a.cue"), "{t}");
        assert_eq!(p.key(Key::Enter), Picked::Chosen(dir.clone()));
        // Entrer dans Games, le choisir.
        p.key(Key::Down);
        p.key(Key::Down);
        assert_eq!(p.key(Key::Enter), Picked::Pending);
        assert_eq!(p.key(Key::Home), Picked::Pending);
        assert_eq!(p.key(Key::Enter), Picked::Chosen(dir.join("Games")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn scale_is_whole_and_the_grid_follows_the_window() {
        let cell = (8, 16);
        let big = (COLS * 8, ROWS * 16);
        assert_eq!(scale((1400.0, 900.0), big), 2.0);
        assert_eq!(scale((1280.0, 800.0), big), 1.0);
        // Fenêtre plus petite que l'image : réduction.
        let k = scale((400.0, 300.0), big);
        assert!(k < 1.0 && k > 0.4, "{k}");
        // Où la grande ne tient qu'en ×1, la compacte tient en ×2 : plus large à l'écran.
        assert_eq!(choose_grid((1296.0, 972.0), cell, 25), (COMPACT_COLS, COMPACT_ROWS));
        // Où la grande tient en ×2, elle l'emporte (1280 de large contre 1024 pour la compacte).
        assert_eq!(choose_grid((1400.0, 900.0), cell, 25), (COLS, ROWS));
        // Petite fenêtre : la grande en ×1 (640) l'emporte sur la compacte en ×1 (512).
        assert_eq!(choose_grid((960.0, 720.0), cell, 25), (COLS, ROWS));
        // La hauteur suit la page, dans les limites de la grille.
        assert_eq!(choose_grid((1400.0, 900.0), cell, 17), (COLS, 17));
        assert_eq!(choose_grid((1296.0, 972.0), cell, 30), (COMPACT_COLS, COMPACT_ROWS));
        assert_eq!(choose_grid((1400.0, 900.0), cell, 3), (COLS, MIN_ROWS));
    }

    #[test]
    fn a_compact_grid_lays_out_and_scrolls() {
        let mut f = Form::new(rows(30));
        let mut g = Grid::new(COMPACT_COLS, COMPACT_ROWS);
        assert_eq!((g.body_rows(), g.help_row(), g.footer_row()), (13, 17, 18));
        for _ in 0..20 {
            f.key(Key::Down);
        }
        chrome(&mut g, "Bare86");
        f.rows[20].note = "profile".into();
        f.draw(&mut g);
        help(&mut g, "a help line", attr::TEXT);
        footer(&mut g, "Esc close");
        let t = g.to_text();
        assert!(t.contains("Option 20") && !t.contains("Option 2 ") && t.contains('↑') && t.contains("a help line") && t.contains("Esc close"), "{t}");
        assert!(t.lines().all(|l| l.chars().count() <= COMPACT_COLS), "{t}");
        // Le bord droit reste un cadre : aucune note ne le recouvre.
        assert!(t.lines().skip(1).take(COMPACT_ROWS - 2).filter(|l| !l.is_empty()).all(|l| l.chars().last().is_some_and(|c| "║╢╟↑↓".contains(c))), "{t}");
        let mut p = FilePicker::open("Title", PathKind::Dir, &[], None);
        let mut g = Grid::new(COMPACT_COLS, COMPACT_ROWS);
        chrome(&mut g, "Bare86");
        p.draw(&mut g);
        assert_eq!(p.key(Key::End), Picked::Pending);
    }

    /// Une page complète : onglets, formulaire, aide et pied de page ; PNG dans `BARE86_TUI_PNG` si défini
    /// (pour la relire à l'œil).
    #[test]
    fn a_full_page_renders() {
        let mut tabs = Tabs::new(["Games", "Media", "Machine", "Sound", "Video", "Input", "Network", "Capture", "Advanced", "Help"]);
        tabs.select(2);
        let mut form = Form::new(vec![
            Row::new("Speed (MIPS)", "Throttle to N million instructions per second (0: full speed)", Editor::Text { value: "200".into(), check: Some(Check::new(positive)) }),
            Row::new("Memory (MB)", "Total memory in MB", Editor::Text { value: String::new(), check: None }),
            Row::new("DPMI host", "Load a DPMI host (HDPMI32 from HX) before the program", Editor::cycle(["default", "on", "off"], 1)),
            Row::new("Hard disk", "Hard disk image for C:", Editor::Path { value: "/home/user/games/doom/disk-with-a-long-name/c.img".into(), kind: PathKind::File }),
        ]);
        form.rows[0].changed = true;
        form.rows[0].note = "bare86.conf".into();
        form.rows[2].note = "profile".into();
        form.key(Key::Down);
        let mut g = Grid::standard();
        chrome(&mut g, "Bare86");
        tabs.draw(&mut g, TABS_ROW);
        form.draw(&mut g);
        let (h, a) = form.help_line();
        help(&mut g, &h, a);
        footer(&mut g, "↑↓ select  ←→ change  Enter edit  Del default  Ctrl+PgUp/PgDn tab  Esc close");
        let t = g.to_text();
        assert!(t.contains("* Speed (MIPS)") && t.contains("200") && t.contains("bare86.conf"), "{t}");
        assert!(t.contains("Total memory in MB") && t.contains("◄ on ►") && t.contains("..."), "{t}");
        assert!(t.contains("Esc close"), "{t}");
        assert_eq!(g.to_text().lines().count(), ROWS);
        let (w, hgt, px) = rasterize(&g, &Font::builtin());
        assert_eq!((w, hgt), (640, 400));
        // Fond bleu, ligne choisie sur fond gris.
        assert!(px.contains(&0x0000AA) && px.contains(&0xAAAAAA));
        if let Some(dir) = std::env::var_os("BARE86_TUI_PNG") {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(Path::new(&dir).join("page.png"), crate::render::png(w, hgt, &px)).unwrap();
            let mut d = Dialog::new("Restart Bare86?", &["Changed settings need a restart.", "The program running now will be lost."], &["Restart", "Save only", "Cancel"]);
            d.key(Key::Right);
            d.draw(&mut g);
            let (w, hgt, px) = rasterize(&g, &Font::builtin());
            std::fs::write(Path::new(&dir).join("dialog.png"), crate::render::png(w, hgt, &px)).unwrap();
        }
    }
}

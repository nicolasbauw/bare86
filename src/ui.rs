// SPDX-License-Identifier: GPL-3.0-or-later
//! Interface en fenêtre (Ctrl+Alt+M) : pages à onglets bâties sur `tui`, qui
//! remplacent peu à peu le menu de `menu.rs`. Étape 4 du plan
//! (`docs/INTERFACE-PLAN.md`) : les onglets du menu actuel, tous à chaud —
//! Media (disquette, CD), Machine (vitesse), Video (plein écran), Capture,
//! Help — plus Q pour quitter Bare86.
//!
//! Indépendante de SDL, comme le menu : la fenêtre traduit ses touches en
//! `tui::Key`, exécute les `menu::Action` rendues et affiche la grille de
//! `render`. Les lignes se recalculent à chaque affichage d'après l'état
//! (`menu::State`) : ce que la fenêtre a changé s'y reflète tout de suite.

use std::path::{Path, PathBuf};

use crate::menu::{Action, State};
use crate::options::PathKind;
use crate::tui::{self, attr, Dialog, DialogResult, Editor, FilePicker, Form, FormEvent, Grid, Key, Picked, Row, Tabs};

const TABS: [&str; 5] = ["Media", "Machine", "Video", "Capture", "Help"];
const MEDIA: usize = 0;
const MACHINE: usize = 1;
const VIDEO: usize = 2;
const CAPTURE: usize = 3;
const HELP: usize = 4;

/// Lignes de corps d'une page, au moins (la page d'aide en a besoin).
const BODY_MIN: usize = 9;

const FLOPPY_EXTS: &[&str] = &["img", "ima", "vfd", "flp", "dsk"];
const CD_EXTS: &[&str] = &["iso", "cue"];

enum Overlay {
    Picker(FilePicker, Pick),
    Quit(Dialog),
}

#[derive(Clone, Copy)]
enum Pick {
    Floppy,
    Cd,
}

pub struct Ui {
    tabs: Tabs,
    forms: Vec<Form>,
    overlay: Option<Overlay>,
}

/// Ligne dont la valeur est montrée avec ◄ ► mais ne se règle que par l'interface (touches ←→ gérées par la page).
fn stepper(text: &str) -> Editor {
    Editor::cycle([text, text], 0)
}

fn path_text(p: Option<&Path>) -> String {
    p.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        Self { tabs: Tabs::new(TABS), forms: (0..TABS.len()).map(|_| Form::new(Vec::new())).collect(), overlay: None }
    }

    fn tab(&self) -> usize {
        self.tabs.sel()
    }

    /// Les lignes de chaque page, d'après l'état de la fenêtre.
    fn sync(&mut self, st: &State) {
        let speed = st.speed.map_or("unthrottled".to_string(), |m| format!("{m} MIPS"));
        let mut floppy = Row::new("Floppy A:", "Enter: choose an image   Space: type a path", Editor::Path { value: path_text(st.floppy.as_deref()), kind: PathKind::File });
        floppy.placeholder = "(none)".into();
        let mut cd = Row::new("CD-ROM", "Enter: choose an image (.iso, .cue)   Del: eject", Editor::Path { value: path_text(st.cd.as_deref()), kind: PathKind::File });
        cd.placeholder = if st.cd_drive { "(none)".into() } else { "(no drive: start with --cdrom)".into() };
        let set = |f: &mut Form, rows: Vec<Row>| f.rows = rows;
        set(&mut self.forms[MEDIA], vec![floppy, cd]);
        set(
            &mut self.forms[MACHINE],
            vec![Row::new("Speed", "←→ change the emulated CPU speed (also Ctrl+Alt+− and +)", stepper(&speed))],
        );
        set(
            &mut self.forms[VIDEO],
            vec![Row::new("Full screen", "Space or ←→ toggle (Alt+Enter anywhere)", Editor::cycle(["no", "yes"], usize::from(st.fullscreen)))],
        );
        set(
            &mut self.forms[CAPTURE],
            vec![Row::new("Screenshot", "Enter: save bare86_NNN.png in the current directory (Ctrl+Alt+S)", Editor::cycle(["press Enter", "press Enter"], 0))],
        );
    }

    /// Touche : rend l'action à exécuter par la fenêtre.
    pub fn key(&mut self, key: Key, st: &State) -> Action {
        self.sync(st);
        match self.overlay.take() {
            Some(Overlay::Quit(mut d)) => {
                return match d.key(key) {
                    DialogResult::Pending => {
                        self.overlay = Some(Overlay::Quit(d));
                        Action::None
                    }
                    DialogResult::Button(0) => Action::Quit,
                    _ => Action::None,
                };
            }
            Some(Overlay::Picker(mut p, what)) => {
                return match p.key(key) {
                    Picked::Pending => {
                        self.overlay = Some(Overlay::Picker(p, what));
                        Action::None
                    }
                    Picked::Cancelled => Action::None,
                    Picked::Chosen(path) => match what {
                        Pick::Floppy => Action::Floppy(path),
                        Pick::Cd => Action::Cd(Some(path)),
                    },
                };
            }
            None => {}
        }
        let tab = self.tab();
        // Saisie en cours dans la page : toutes les touches lui reviennent.
        if self.forms[tab].is_editing() {
            return self.form_event(tab, key, st);
        }
        match key {
            Key::Esc => return Action::Close,
            Key::Char('q' | 'Q') => {
                self.overlay = Some(Overlay::Quit(Dialog::new("Quit Bare86", &["The guest program will be closed."], &["Quit", "Cancel"])));
                return Action::None;
            }
            Key::Char(c @ '1'..='9') if (c as usize - '1' as usize) < TABS.len() => {
                self.tabs.select(c as usize - '1' as usize);
                return Action::None;
            }
            _ if self.tabs.key(key) => return Action::None,
            _ => {}
        }
        // Lignes à part : la vitesse se règle par cran, la capture par Entrée.
        match (tab, key) {
            (MACHINE, Key::Left | Key::Right) => return Action::Speed(crate::sdl::step_speed(st.speed, key == Key::Right)),
            // Entrée valide sans changer : le réglage s'applique dès les flèches.
            (MACHINE, Key::Enter | Key::Char(' ')) => return Action::None,
            (CAPTURE, Key::Enter | Key::Char(' ')) => return Action::Screenshot,
            _ => {}
        }
        self.form_event(tab, key, st)
    }

    fn form_event(&mut self, tab: usize, key: Key, st: &State) -> Action {
        let ev = self.forms[tab].key(key);
        match (tab, ev) {
            (MEDIA, FormEvent::Browse(0)) => {
                self.overlay = Some(Overlay::Picker(FilePicker::open("Floppy image for A:", PathKind::File, FLOPPY_EXTS, st.floppy.as_deref()), Pick::Floppy));
                Action::None
            }
            (MEDIA, FormEvent::Browse(_)) if st.cd_drive => {
                self.overlay = Some(Overlay::Picker(FilePicker::open("CD image (.iso, .cue)", PathKind::File, CD_EXTS, st.cd.as_deref()), Pick::Cd));
                Action::None
            }
            // Chemin tapé, ou effacé (Suppr) : à la fenêtre de l'essayer.
            (MEDIA, FormEvent::Changed(0)) => match &self.forms[MEDIA].rows[0].editor {
                Editor::Path { value, .. } if !value.is_empty() => Action::Floppy(PathBuf::from(value)),
                _ => Action::None,
            },
            (MEDIA, FormEvent::Changed(1)) if st.cd_drive => match &self.forms[MEDIA].rows[1].editor {
                Editor::Path { value, .. } if value.is_empty() => Action::Cd(None),
                Editor::Path { value, .. } => Action::Cd(Some(PathBuf::from(value))),
                _ => Action::None,
            },
            (VIDEO, FormEvent::Changed(0)) => Action::Fullscreen,
            _ => Action::None,
        }
    }

    /// Lignes que la page voudrait : de quoi montrer ses lignes sans vide inutile (au moins `BODY_MIN`),
    /// et toute la hauteur pour l'explorateur de fichiers.
    fn wanted_rows(&self) -> usize {
        if matches!(self.overlay, Some(Overlay::Picker(..))) {
            return tui::ROWS;
        }
        let body = self.forms.iter().map(|f| f.rows.len()).max().unwrap_or(0).max(BODY_MIN);
        body + 7
    }

    /// La page, prête à être affichée par-dessus l'image d'une fenêtre `win` : la grille (80 ou 64
    /// colonnes, hauteur de la page) est celle qui s'y lit le mieux à un facteur entier.
    pub fn render(&mut self, st: &State, win: (f32, f32), cell: (usize, usize)) -> Grid {
        self.sync(st);
        let (cols, rows) = tui::choose_grid(win, cell, self.wanted_rows());
        let mut g = Grid::new(cols, rows);
        tui::chrome(&mut g, "Bare86");
        self.tabs.draw(&mut g, tui::TABS_ROW);
        let tab = self.tab();
        let (mut help, mut help_attr) = (String::new(), attr::TEXT);
        match (&self.overlay, tab) {
            (Some(Overlay::Picker(p, _)), _) => {
                p.draw(&mut g);
                help = "Enter choose   ← parent folder   Esc cancel".into();
            }
            (_, HELP) => self.draw_help(&mut g, st),
            _ => {
                let form = &self.forms[tab];
                form.draw(&mut g);
                (help, help_attr) = form.help_line();
            }
        }
        if let Some(m) = &st.message {
            (help, help_attr) = (m.clone(), attr::ERROR);
        }
        tui::help(&mut g, &help, help_attr);
        let keys = if g.cols >= tui::COLS { "↑↓ select   ←→ change   Enter choose   Tab next tab   Q quit   Esc close" } else { "↑↓ ←→ Enter   Tab tabs   Q quit   Esc close" };
        tui::footer(&mut g, keys);
        if let Some(Overlay::Quit(d)) = &self.overlay {
            d.draw(&mut g);
        }
        g
    }

    fn draw_help(&self, g: &mut Grid, st: &State) {
        let menu = format!("Ctrl+Alt+{}", st.menu_letter);
        let lines: [(&str, &str); 8] = [
            (menu.as_str(), "this window"),
            ("Alt+Enter, Ctrl+Alt+F", "full screen"),
            ("Ctrl+Alt+D", "next floppy in A:"),
            ("Ctrl+Alt+S", "screenshot"),
            ("Ctrl+Alt+G, middle button", "release the mouse"),
            ("Ctrl+Alt+−  /  Ctrl+Alt++", "slower / faster"),
            ("Tab, Ctrl+PgUp/PgDn, 1-5", "change tab"),
            ("Q", "quit Bare86"),
        ];
        let room = g.cols.saturating_sub(2);
        for (i, (k, d)) in lines.iter().enumerate() {
            g.field(tui::BODY_TOP + i, 4, 27, k, attr::VALUE);
            g.field(tui::BODY_TOP + i, 32, room.saturating_sub(32), d, attr::TEXT);
        }
        g.field(tui::BODY_TOP + 8, 4, room.saturating_sub(4), "A click in the window captures the mouse.", attr::DIM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st() -> State {
        State { cd_drive: true, cd: Some("/jeux/a.iso".into()), speed: Some(50.0), menu_letter: 'M', ..State::default() }
    }

    /// Fenêtre où la grande grille tient en ×2.
    const BIG: (f32, f32) = (1400.0, 900.0);
    const CELL: (usize, usize) = (8, 16);

    fn text(ui: &mut Ui, st: &State) -> String {
        ui.render(st, BIG, CELL).to_text()
    }

    #[test]
    fn media_page_shows_the_state_and_opens_pickers() {
        let st = st();
        let mut ui = Ui::new();
        let t = text(&mut ui, &st);
        assert!(t.contains("Floppy A:") && t.contains("(none)") && t.contains("/jeux/a.iso"), "{t}");
        // Entrée sur la disquette : l'explorateur ; Échap l'abandonne sans fermer l'interface.
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert!(text(&mut ui, &st).contains("Floppy image for A:"));
        assert_eq!(ui.key(Key::Esc, &st), Action::None);
        assert!(text(&mut ui, &st).contains("Floppy A:"));
        // Échap sans explorateur ferme.
        assert_eq!(ui.key(Key::Esc, &st), Action::Close);
        // CD : Suppr éjecte.
        ui.key(Key::Down, &st);
        assert_eq!(ui.key(Key::Delete, &st), Action::Cd(None));
    }

    #[test]
    fn picking_an_image_returns_the_action() {
        let dir = std::env::temp_dir().join(format!("bare86-ui-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("disk1.img"), b"").unwrap();
        std::fs::write(dir.join("notes.txt"), b"").unwrap();
        let st = State { floppy: Some(dir.join("disk1.img")), ..st() };
        let mut ui = Ui::new();
        ui.key(Key::Enter, &st);
        let t = text(&mut ui, &st);
        assert!(t.contains("disk1.img") && !t.contains("notes.txt"), "{t}");
        // L'image actuelle est présélectionnée.
        assert_eq!(ui.key(Key::Enter, &st), Action::Floppy(dir.canonicalize().unwrap().join("disk1.img")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn no_cd_drive_gives_a_hint_and_no_picker() {
        let st = State { cd_drive: false, ..State::default() };
        let mut ui = Ui::new();
        ui.key(Key::Down, &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("(no drive: start with --cdrom)") && !t.contains("CD image"), "{t}");
    }

    #[test]
    fn tabs_carry_speed_fullscreen_and_screenshot() {
        let st = st();
        let mut ui = Ui::new();
        ui.key(Key::Tab, &st);
        let t = text(&mut ui, &st);
        assert!(t.contains("◄ 50 MIPS ►"), "{t}");
        assert_eq!(ui.key(Key::Right, &st), Action::Speed(Some(100.0)));
        assert_eq!(ui.key(Key::Left, &st), Action::Speed(Some(crate::sdl::step_speed(Some(50.0), false).unwrap())));
        // Entrée et Espace ne changent rien : la vitesse reste là où les flèches l'ont mise.
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert_eq!(ui.key(Key::Char(' '), &st), Action::None);
        ui.key(Key::Tab, &st);
        assert!(text(&mut ui, &st).contains("◄ no ►"));
        assert_eq!(ui.key(Key::Char(' '), &st), Action::Fullscreen);
        ui.key(Key::TabNext, &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Screenshot);
        // Chiffre : accès direct ; la page d'aide liste les raccourcis.
        ui.key(Key::Char('5'), &st);
        let t = text(&mut ui, &st);
        assert!(t.contains("Ctrl+Alt+M") && t.contains("release the mouse"), "{t}");
        ui.key(Key::Char('1'), &st);
        assert!(text(&mut ui, &st).contains("Floppy A:"));
    }

    #[test]
    fn the_menu_letter_is_shown_in_the_help() {
        let mut ui = Ui::new();
        ui.key(Key::Char('5'), &st());
        assert!(text(&mut ui, &State { menu_letter: 'K', ..st() }).contains("Ctrl+Alt+K"));
    }

    #[test]
    fn the_page_is_as_tall_as_it_needs_and_compact_in_a_tight_window() {
        let st = st();
        let mut ui = Ui::new();
        let g = ui.render(&st, BIG, CELL);
        assert_eq!((g.cols, g.rows), (tui::COLS, BODY_MIN + 7));
        // Fenêtre où la grande grille ne tient qu'en ×1 : la compacte, plus lisible en ×2.
        let g = ui.render(&st, (1296.0, 972.0), CELL);
        assert_eq!(g.cols, tui::COMPACT_COLS);
        let t = g.to_text();
        assert!(t.contains("Floppy A:") && t.contains("Esc close") && t.lines().all(|l| l.chars().count() <= tui::COMPACT_COLS), "{t}");
        if let Some(dir) = std::env::var_os("BARE86_TUI_PNG") {
            std::fs::create_dir_all(&dir).unwrap();
            for (name, win) in [("ui-big", BIG), ("ui-compact", (1296.0, 972.0))] {
                let (w, h, px) = tui::rasterize(&ui.render(&st, win, CELL), &crate::font::Font::builtin());
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}.png")), crate::render::png(w, h, &px)).unwrap();
            }
        }
        // L'explorateur prend toute la hauteur.
        ui.key(Key::Enter, &st);
        assert_eq!(ui.render(&st, BIG, CELL).rows, tui::ROWS);
        ui.key(Key::Esc, &st);
        assert_eq!(ui.render(&st, BIG, CELL).rows, BODY_MIN + 7);
        // L'aide reste lisible en grille compacte.
        ui.key(Key::Char('5'), &st);
        let t = ui.render(&st, (1296.0, 972.0), CELL).to_text();
        assert!(t.contains("release the mouse") && t.contains("captures the mouse") && t.lines().all(|l| l.chars().count() <= tui::COMPACT_COLS), "{t}");
    }

    #[test]
    fn quit_asks_first() {
        let st = st();
        let mut ui = Ui::new();
        assert_eq!(ui.key(Key::Char('q'), &st), Action::None);
        assert!(text(&mut ui, &st).contains("The guest program will be closed."));
        // Annuler (second bouton, ou initiale C).
        assert_eq!(ui.key(Key::Char('c'), &st), Action::None);
        assert!(!text(&mut ui, &st).contains("will be closed"));
        ui.key(Key::Char('q'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Quit);
    }

    #[test]
    fn errors_show_in_the_help_line() {
        let mut ui = Ui::new();
        let st = State { message: Some("a.img: not a floppy image".into()), ..st() };
        assert!(text(&mut ui, &st).contains("a.img: not a floppy image"));
    }

    #[test]
    fn typed_path_is_offered_to_the_window() {
        let st = st();
        let mut ui = Ui::new();
        ui.key(Key::Char(' '), &st);
        for c in "/tmp/x.img".chars() {
            ui.key(Key::Char(c), &st);
        }
        assert_eq!(ui.key(Key::Enter, &st), Action::Floppy("/tmp/x.img".into()));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Interface en fenêtre (Ctrl+Alt+M) : pages à onglets bâties sur `tui`, qui
//! remplacent peu à peu le menu de `menu.rs` (plan : `docs/INTERFACE-PLAN.md`).
//!
//! Chaque onglet liste les options de la table (`options.rs`) qui lui sont
//! attribuées, avec la valeur en vigueur et son origine (`settings.rs`). Les
//! réglages « à chaud » (disquette, CD, vitesse, plein écran, capture) agissent
//! tout de suite par une `menu::Action` ; les autres se préparent, puis :
//!
//! - **A** applique : Bare86 se relance avec les nouveaux arguments (après
//!   confirmation : le programme en cours est perdu) ;
//! - **S** enregistre les réglages modifiés dans `bare86.conf` ;
//! - **R** rétablit les réglages modifiés non appliqués.
//!
//! Indépendante de SDL, comme le menu : la fenêtre traduit ses touches en
//! `tui::Key`, exécute les `menu::Action` rendues et affiche la grille de
//! `render`. L'état des réglages à chaud est relu de `menu::State` à chaque
//! touche et à chaque affichage : ce que la fenêtre a changé s'y reflète.

use std::path::{Path, PathBuf};

use crate::config::Document;
use crate::library::{self, Candidate, Entry, Plan};
use crate::menu::{Action, State};
use crate::options::{self, Kind, Mode, Opt, PathKind, Tab};
use crate::settings::{self, Settings, Source, Val};
use crate::tui::{self, attr, Check, Dialog, DialogResult, Editor, FilePicker, Form, FormEvent, Grid, Key, List, ListEvent, Picked, Row, Tabs};

/// Réglages de la session, tels que `main` les a lus, et de quoi relancer ou enregistrer.
#[derive(Clone)]
pub struct Context {
    pub settings: Settings,
    /// Ligne de commande en vigueur (sans le nom du programme), pour la relance.
    pub cli: Vec<String>,
    /// `bare86.conf` où « enregistrer » écrit.
    pub conf_path: PathBuf,
    /// Ouverte au démarrage sur l'onglet Launch (`--launcher`) : rien de précieux ne tourne encore.
    pub open_launch: bool,
    /// Pourquoi le programme précédent s'est arrêté (`--launch-note`) : montré à l'ouverture de la liste.
    pub note: Option<String>,
}

impl Default for Context {
    fn default() -> Self {
        Self { settings: Settings::new(), cli: Vec::new(), conf_path: PathBuf::from("bare86.conf"), open_launch: false, note: None }
    }
}

/// Options qui ont leur propre ligne, à chaud : elles se lisent de `State`, pas de la table.
const LIVE: &[&str] = &["--fda", "--cdrom", "--mips", "--fullscreen"];

/// Options réunies dans la ligne « Sound card » (une seule liste au lieu de `--gus` et `--also-sb`).
const FOLDED: &[&str] = &["--gus", "--also-sb"];

/// Valeurs proposées pour une option hexadécimale réglée aux flèches (les cavaliers d'une vraie GUS).
fn presets(opt: &Opt) -> Option<&'static [&'static str]> {
    match opt.name {
        "--gus-base" => Some(&["210", "220", "230", "240", "250", "260"]),
        "--mips" => Some(&["3", "6", "12", "25", "50", "100", "200", "400"]),
        "--mem" => Some(&["16", "32", "48", "64", "96", "128", "192", "256", "512", "1024"]),
        "--ems" => Some(&["0", "1", "2", "4", "8", "16", "32"]),
        "--shot-every" => Some(&["0.5", "1", "2", "5", "10", "30", "60"]),
        "--limit" => Some(&["5", "10", "30", "60", "120", "300", "600"]),
        _ => None,
    }
}

const CARDS: [&str; 3] = ["Sound Blaster", "GUS only", "GUS + Sound Blaster"];

/// Lignes de corps d'une page, au moins (la page d'aide en a besoin).
const BODY_MIN: usize = 9;

const FLOPPY_EXTS: &[&str] = &["img", "ima", "vfd", "flp", "dsk"];
const CD_EXTS: &[&str] = &["iso", "cue"];
const HDD_EXTS: &[&str] = &["img", "ima", "hdd", "vhd"];
const FONT_EXTS: &[&str] = &["psf", "gz"];
const PROGRAM_EXTS: &[&str] = &["exe", "com", "bat"];

/// Où trouver le détail de chaque réglage.
const WIKI: &str = "github.com/nicolasbauw/bare86/wiki";

/// Séparateur des valeurs d'une option répétable dans une seule ligne (`--set`, `--net-fwd`).
const LIST_SEP: &str = " | ";

#[derive(Clone, Copy)]
enum RowKind {
    Opt(&'static Opt),
    Floppy,
    Cd,
    Speed,
    Fullscreen,
    Screenshot,
    /// Enregistrement vidéo : démarre ou s'arrête tout de suite.
    Record,
    /// Enregistrement du prochain programme lancé depuis l'onglet Launch.
    RecordNext,
    /// Carte son : Sound Blaster, GUS seule (elle remplace la Sound Blaster), ou les deux.
    Card,
}

struct Page {
    title: &'static str,
    tab: Option<Tab>,
    /// L'onglet Launch (liste des jeux, archives et programmes du dossier).
    launch: bool,
    form: Form,
    kinds: Vec<RowKind>,
}

/// L'onglet Launch : le dossier listé et ce qu'il offre.
struct Library {
    root: PathBuf,
    entries: Vec<Entry>,
    list: List,
    /// Dossier relu au prochain affichage.
    stale: bool,
}

/// Profil de jeu en cours de modification : l'interface travaille sur ses réglages, ceux de la session sont mis de côté.
struct ProfileEdit {
    name: String,
    saved: Context,
    /// Programme d'un nouveau jeu, écrit dans le profil à l'enregistrement.
    program: Option<String>,
}

enum Overlay {
    Picker(FilePicker, Pick),
    /// Plusieurs programmes dans une archive : lequel lancer.
    Choose(List, Vec<Candidate>),
    Dialog(Dialog, Then),
}

#[derive(Clone, Copy)]
enum Pick {
    Floppy,
    Cd,
    /// Ligne `row` de la page `page` (une option à chemin).
    Option(usize, usize),
    /// Dossier de l'onglet Launch.
    LaunchFolder,
    /// Programme d'un nouveau jeu.
    NewGame,
}

/// Ce que fait chaque bouton d'une boîte de dialogue.
enum Then {
    Quit,
    /// Relancer avec ces arguments ; le bouton « Save+restart » enregistre d'abord.
    Apply(Vec<String>),
    /// Créer `bare86.conf` (il n'existe pas encore).
    Create,
    /// Simple information.
    Info,
    /// Lancer une entrée de l'onglet Launch (arguments complets).
    Launch(Vec<String>),
    /// Enregistrer le nouveau profil, puis le lancer.
    SaveRun(Vec<String>),
    /// Quitter le profil en cours de modification : des réglages ne sont pas enregistrés.
    LeaveProfile,
}

pub struct Ui {
    tabs: Tabs,
    pages: Vec<Page>,
    overlay: Option<Overlay>,
    ctx: Context,
    /// Dernier résultat d'une action de l'interface (enregistré, rien à faire…), jusqu'à la touche suivante.
    notice: Option<String>,
    launch: Library,
    profile: Option<ProfileEdit>,
    /// Le prochain programme lancé depuis l'onglet Launch est enregistré en vidéo (une seule fois).
    record_next: bool,
}

fn path_text(p: Option<&Path>) -> String {
    p.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Ligne montrée avec ◄ ► mais réglée par la page (vitesse).
fn stepper(text: &str) -> Editor {
    Editor::cycle([text, text], 0)
}

/// Deux valeurs d'option de même nombre (« 50 » et « 50.0 »), ou égales.
fn same_value(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Values(x), Val::Values(y)) => match (x.first().and_then(|s| s.parse::<f64>().ok()), y.first().and_then(|s| s.parse::<f64>().ok())) {
            (Some(p), Some(q)) => p == q,
            _ => x == y,
        },
        _ => a == b,
    }
}

impl Default for Ui {
    fn default() -> Self {
        Self::new(Context::default())
    }
}

impl Ui {
    pub fn new(ctx: Context) -> Self {
        let page = |title, tab, launch| Page { title, tab, launch, form: Form::new(Vec::new()), kinds: Vec::new() };
        let mut pages = vec![page("Launch", None, true)];
        pages.extend(Tab::ALL.iter().map(|&t| page(t.title(), Some(t), false)));
        pages.push(page("Help", None, false));
        let mut tabs = Tabs::new(pages.iter().map(|p| p.title));
        // Ouverte par `--launcher` : sur la liste. Sinon sur Media (changer de disquette ou de CD).
        tabs.select(if ctx.open_launch { 0 } else { 1 });
        let launch = Library { root: PathBuf::new(), entries: Vec::new(), list: List::new(Vec::new()), stale: true };
        let mut ui = Self { tabs, pages, overlay: None, ctx, notice: None, launch, profile: None, record_next: false };
        if let Some(note) = ui.ctx.note.take() {
            // Le programme lancé depuis la liste s'est arrêté sur une erreur : la dire, comme le faisait l'ancien lanceur.
            let lines: Vec<String> = note.chars().collect::<Vec<_>>().chunks(58).map(|c| c.iter().collect()).collect();
            ui.info("The program stopped", &lines);
        }
        ui
    }

    /// Ouverture suivante : l'état des réglages se garde, pas ce qui était ouvert par-dessus.
    pub fn reopen(&mut self) {
        self.launch.stale = true;
        self.overlay = None;
        self.notice = None;
    }

    /// Choisit l'onglet de ce titre (sans tenir compte de la casse) ; `false` s'il n'existe pas.
    pub fn select_tab(&mut self, title: &str, st: &State) -> bool {
        self.sync(st);
        match self.pages.iter().position(|p| p.title.eq_ignore_ascii_case(title)) {
            Some(i) => {
                self.tabs.select(i);
                true
            }
            None => false,
        }
    }

    /// Place la sélection sur la ligne de cette étiquette, dans l'onglet courant ; `false` s'il n'y en a pas.
    pub fn select_row(&mut self, label: &str, st: &State) -> bool {
        self.sync(st);
        let page = self.page_index();
        match self.pages[page].form.rows.iter().position(|r| r.label.eq_ignore_ascii_case(label)) {
            Some(i) => {
                self.pages[page].form.select(i);
                true
            }
            None => false,
        }
    }

    #[cfg(test)]
    fn picker_current(&self) -> Option<String> {
        match &self.overlay {
            Some(Overlay::Picker(p, _)) => p.current(),
            _ => None,
        }
    }

    fn page_index(&self) -> usize {
        self.tabs.sel()
    }

    // ── Réglages ↔ lignes ──

    /// Pose `want` pour `name` ; une valeur équivalente à celle de départ redonne celle de départ.
    fn follow(&mut self, name: &str, want: Val) {
        let s = &mut self.ctx.settings;
        let want = if same_value(s.get(name).initial(), &want) { s.get(name).initial().clone() } else { want };
        if s.get(name).val != want {
            s.set(name, want);
        }
    }

    /// Reporte dans les réglages ce que la fenêtre a changé à chaud (vitesse, plein écran, images), pour que
    /// la relance et l'enregistrement les gardent.
    fn sync_live(&mut self, st: &State) {
        // Vitesse : « --mips 0 » = pleine vitesse ; sans option au départ, elle reste absente.
        let mips = match (st.speed, self.ctx.settings.get("--mips").initial()) {
            (Some(m), _) => Val::Values(vec![format!("{m}")]),
            (None, Val::Default) => Val::Default,
            (None, _) => Val::Values(vec!["0".into()]),
        };
        self.follow("--mips", mips);
        self.follow("--fullscreen", if st.fullscreen { Val::On } else { Val::Default });
        // Disquette en place : celle de départ tant qu'elle est dans la liste de départ.
        if let Some(f) = &st.floppy {
            let here = f.to_string_lossy().into_owned();
            let initial = self.ctx.settings.get("--fda").initial().clone();
            let want = match &initial {
                Val::Values(list) if list.contains(&here) => initial,
                _ => Val::Values(vec![here]),
            };
            self.follow("--fda", want);
        }
        if st.cd_drive || st.cd.is_some() {
            let want = st.cd.as_ref().map_or(Val::Default, |p| Val::Values(vec![p.to_string_lossy().into_owned()]));
            self.follow("--cdrom", want);
        }
    }

    fn option_row(&self, opt: &'static Opt) -> Row {
        let it = self.ctx.settings.get(opt.name);
        let mut help = opt.help.to_string();
        if opt.mode == Mode::Restart {
            help.push_str(" [restart]");
        }
        let default_text = format!("default ({})", opt.default);
        // Saisie au clavier : texte, nombre, chemin à créer, ou liste de valeurs d'une option répétable.
        let text_editor = || {
                let value = match &it.val {
                    Val::Values(v) => v.join(LIST_SEP),
                    _ => String::new(),
                };
                let check = Check::new(move |s: &str| {
                    let items: Vec<&str> = if opt.repeat { s.split(LIST_SEP.trim()).map(str::trim).filter(|x| !x.is_empty()).collect() } else { vec![s] };
                    items.iter().try_for_each(|x| settings::validate(opt, x))
                });
                Editor::Text { value, check: Some(check) }
        };
        let editor = match opt.kind {
            Kind::Flag => match opt.off {
                Some(_) => Editor::cycle(
                    [default_text.as_str(), "on", "off"],
                    match it.val {
                        Val::On => 1,
                        Val::Off => 2,
                        _ => 0,
                    },
                ),
                None => Editor::cycle(["no", "yes"], usize::from(it.val == Val::On)),
            },
            Kind::Choice(list) => {
                let mut choices = vec![default_text.clone()];
                choices.extend(list.iter().map(|s| s.to_string()));
                let sel = list.iter().position(|c| *c == it.first()).map_or(0, |i| i + 1);
                Editor::Cycle { choices, sel }
            }
            Kind::Hex { .. } | Kind::Number { .. } if presets(opt).is_some() => {
                let mut choices = vec![default_text.clone()];
                choices.extend(presets(opt).unwrap_or_default().iter().map(|s| s.to_string()));
                // Une valeur hors liste (posée dans le fichier) reste visible et choisissable.
                let cur = it.first();
                if !cur.is_empty() && !choices.contains(&cur) {
                    choices.push(cur.clone());
                }
                let sel = choices.iter().skip(1).position(|c| *c == cur).map_or(0, |i| i + 1);
                Editor::Cycle { choices, sel }
            }
            Kind::Path(PathKind::Output) | Kind::Number { .. } | Kind::Hex { .. } | Kind::Text => text_editor(),
            Kind::Path(_) if opt.repeat => text_editor(),
            Kind::Path(kind) => Editor::Path { value: it.first(), kind },
        };
        let mut row = Row::new(opt.name.trim_start_matches("--"), &help, editor);
        row.placeholder = default_text;
        row.changed = it.modified();
        row.note = match it.source {
            Source::Default => "",
            Source::Profile => "profile",
            Source::Conf => "bare86.conf",
            Source::Cli => "command line",
            Source::Interface => "changed",
        }
        .into();
        row
    }

    fn card_row(&self) -> Row {
        let s = &self.ctx.settings;
        let sel = match (&s.get("--gus").val, &s.get("--also-sb").val) {
            (Val::On, Val::On) => 2,
            (Val::On, _) => 1,
            _ => 0,
        };
        let mut row = Row::new("Sound card", "GUS only removes the Sound Blaster: no GUS support, no sound [restart]", Editor::Cycle { choices: CARDS.iter().map(|c| c.to_string()).collect(), sel });
        row.changed = s.get("--gus").modified() || s.get("--also-sb").modified();
        row.note = match (s.get("--gus").source, s.get("--also-sb").source) {
            (Source::Interface, _) | (_, Source::Interface) => "changed",
            (Source::Cli, _) | (_, Source::Cli) => "command line",
            (Source::Conf, _) | (_, Source::Conf) => "bare86.conf",
            (Source::Profile, _) | (_, Source::Profile) => "profile",
            _ => "",
        }
        .into();
        row
    }

    /// Pose `--gus` et `--also-sb` d'après la carte choisie.
    fn commit_card(&mut self, page: usize, row: usize) {
        let Editor::Cycle { sel, .. } = self.pages[page].form.rows[row].editor else { return };
        let s = &mut self.ctx.settings;
        // Sans GUS : le contraire n'est écrit que si un étage inférieur l'avait posée.
        let no_gus = if matches!(s.get("--gus").initial(), Val::Default) { Val::Default } else { Val::Off };
        let (gus, also) = match sel {
            0 => (no_gus, Val::Default),
            1 => (Val::On, Val::Default),
            _ => (Val::On, Val::On),
        };
        s.set("--gus", gus);
        s.set("--also-sb", also);
    }

    /// Les lignes de chaque page, d'après les réglages et l'état de la fenêtre.
    fn sync(&mut self, st: &State) {
        // Les réglages à chaud sont ceux de la session ; un profil en cours de modification a les siens.
        if self.profile.is_none() {
            self.sync_live(st);
        }
        self.refresh_launch();
        let speed = st.speed.map_or("unthrottled".to_string(), |m| format!("{m} MIPS"));
        for i in 0..self.pages.len() {
            let Some(tab) = self.pages[i].tab else { continue };
            // Une session a ses réglages à chaud (lignes à part) ; un profil n'a que ses options.
            let live_rows = self.profile.is_none();
            let mut kinds: Vec<RowKind> = match tab {
                Tab::Media if live_rows => vec![RowKind::Floppy, RowKind::Cd],
                Tab::Machine if live_rows => vec![RowKind::Speed],
                Tab::Video if live_rows => vec![RowKind::Fullscreen],
                Tab::Capture if live_rows => vec![RowKind::Screenshot, RowKind::Record, RowKind::RecordNext],
                Tab::Sound => vec![RowKind::Card],
                _ => Vec::new(),
            };
            kinds.extend(options::in_tab(tab).filter(|o| (!live_rows || !LIVE.contains(&o.name)) && !FOLDED.contains(&o.name)).map(RowKind::Opt));
            let rows: Vec<Row> = kinds
                .iter()
                .map(|k| match *k {
                    RowKind::Floppy => {
                        let mut r = Row::new("Floppy A:", "Enter: choose an image   Space: type a path", Editor::Path { value: path_text(st.floppy.as_deref()), kind: PathKind::File });
                        r.placeholder = "(none)".into();
                        r
                    }
                    RowKind::Cd => {
                        let mut r = Row::new("CD-ROM", "Enter: choose an image (.iso, .cue)   Del: eject", Editor::Path { value: path_text(st.cd.as_deref()), kind: PathKind::File });
                        r.placeholder = if st.cd_drive { "(none)".into() } else { "(no drive: start with --cdrom)".into() };
                        r
                    }
                    RowKind::Speed => Row::new("Speed", "←→ change the emulated CPU speed (also Ctrl+Alt+− and +)", stepper(&speed)),
                    RowKind::Fullscreen => Row::new("Full screen", "Space or ←→ toggle (Alt+Enter anywhere)", Editor::cycle(["no", "yes"], usize::from(st.fullscreen))),
                    RowKind::Screenshot => Row::new("Screenshot", "Enter: save bare86_NNN.png here (also Ctrl+Alt+S)", Editor::cycle(["press Enter", "press Enter"], 0)),
                    RowKind::Record => match st.recording.as_deref() {
                        Some(f) => Row::new("Record video", &format!("Recording to {f}: Enter stops (also Ctrl+Alt+R)"), Editor::cycle(["recording", "recording"], 0)),
                        None => Row::new("Record video", "Enter: start (also Ctrl+Alt+R); the video options below set size and quality", Editor::cycle(["press Enter", "press Enter"], 0)),
                    },
                    RowKind::RecordNext => Row::new("Record next launch", "Space or ←→: the next program started from the Launch tab is recorded", Editor::cycle(["no", "yes"], usize::from(self.record_next))),
                    RowKind::Card => self.card_row(),
                    RowKind::Opt(o) => self.option_row(o),
                })
                .collect();
            self.pages[i].form.rows = rows;
            self.pages[i].kinds = kinds;
        }
    }

    /// Valeur de l'option d'après la ligne éditée.
    fn commit(&mut self, page: usize, row: usize) {
        let RowKind::Opt(opt) = self.pages[page].kinds[row] else { return };
        let val = match (&self.pages[page].form.rows[row].editor, opt.kind) {
            (Editor::Cycle { sel, .. }, Kind::Flag) => match (*sel, opt.off) {
                (1, _) => Val::On,
                (2, Some(_)) => Val::Off,
                _ => Val::Default,
            },
            (Editor::Cycle { choices, sel }, Kind::Choice(_) | Kind::Hex { .. } | Kind::Number { .. }) if *sel > 0 => Val::Values(vec![choices[*sel].clone()]),
            (Editor::Text { value, .. } | Editor::Path { value, .. }, _) if !value.trim().is_empty() => {
                if opt.repeat {
                    Val::Values(value.split(LIST_SEP.trim()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
                } else {
                    Val::Values(vec![value.trim().to_string()])
                }
            }
            _ => Val::Default,
        };
        self.ctx.settings.set(opt.name, val);
    }

    // ── Touches ──

    /// Touche : rend l'action à exécuter par la fenêtre.
    pub fn key(&mut self, key: Key, st: &State) -> Action {
        self.notice = None;
        self.sync(st);
        match self.overlay.take() {
            Some(Overlay::Dialog(mut d, then)) => {
                return match d.key(key) {
                    DialogResult::Pending => {
                        self.overlay = Some(Overlay::Dialog(d, then));
                        Action::None
                    }
                    DialogResult::Button(b) => self.dialog_done(then, b),
                    DialogResult::Cancelled => Action::None,
                };
            }
            Some(Overlay::Choose(mut list, candidates)) => {
                return match (key, list.key(key)) {
                    (Key::Esc, _) => Action::None,
                    (_, ListEvent::Chosen(i)) => self.launch(candidates[i].args.clone()),
                    _ => {
                        self.overlay = Some(Overlay::Choose(list, candidates));
                        Action::None
                    }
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
                        Pick::Option(page, row) => {
                            self.pages[page].form.set_path(row, &path.to_string_lossy());
                            self.commit(page, row);
                            Action::None
                        }
                        Pick::LaunchFolder => {
                            self.session_mut().settings.set("--launch-dir", Val::Values(vec![path.to_string_lossy().into_owned()]));
                            self.launch.stale = true;
                            Action::None
                        }
                        Pick::NewGame => self.new_game(&path),
                    },
                };
            }
            None => {}
        }
        let page = self.page_index();
        // Saisie en cours dans la page : toutes les touches lui reviennent.
        if self.pages[page].form.is_editing() {
            return self.form_event(page, key, st);
        }
        if self.pages[page].launch
            && let Some(action) = self.launch_key(key)
        {
            return action;
        }
        match key {
            Key::Esc => return Action::Close,
            Key::Char('x' | 'X') if self.profile.is_some() => return self.leave_profile(false),
            Key::Char('q' | 'Q') => {
                self.overlay = Some(Overlay::Dialog(Dialog::new("Quit Bare86", &["The guest program will be closed."], &["Quit", "Cancel"]), Then::Quit));
                return Action::None;
            }
            Key::Char('a' | 'A') => return self.apply(),
            Key::Char('s' | 'S') => return self.save(false),
            Key::Char('r' | 'R') => {
                self.ctx.settings.revert_pending();
                self.notice = Some("Pending changes reverted".into());
                return Action::None;
            }
            Key::Char(c @ ('0'..='9')) if (c as usize + 9 - '0' as usize) % 10 < self.pages.len() => {
                self.tabs.select((c as usize + 9 - '0' as usize) % 10);
                return Action::None;
            }
            _ if self.tabs.key(key) => return Action::None,
            _ => {}
        }
        // Lignes à part : la vitesse se règle par cran, la capture par Entrée.
        if let Some(&kind) = self.pages[page].kinds.get(self.pages[page].form.sel()) {
            match (kind, key) {
                (RowKind::Speed, Key::Left | Key::Right) => return Action::Speed(crate::sdl::step_speed(st.speed, key == Key::Right)),
                // Entrée valide sans changer : le réglage s'applique dès les flèches.
                (RowKind::Speed, Key::Enter | Key::Char(' ')) => return Action::None,
                (RowKind::Screenshot, Key::Enter | Key::Char(' ')) => return Action::Screenshot,
                (RowKind::Record, Key::Enter | Key::Char(' ')) => return self.record_action(st.recording.is_some()),
                (RowKind::Record, Key::Left | Key::Right) => return Action::None,
                (RowKind::RecordNext, Key::Left | Key::Right | Key::Char(' ')) => {
                    self.record_next = !self.record_next;
                    return Action::None;
                }
                _ => {}
            }
        }
        self.form_event(page, key, st)
    }

    fn form_event(&mut self, page: usize, key: Key, st: &State) -> Action {
        let ev = self.pages[page].form.key(key);
        let row = match ev {
            FormEvent::Browse(r) | FormEvent::Changed(r) => r,
            _ => return Action::None,
        };
        let Some(&kind) = self.pages[page].kinds.get(row) else { return Action::None };
        match (kind, ev) {
            (RowKind::Floppy, FormEvent::Browse(_)) => {
                self.overlay = Some(Overlay::Picker(FilePicker::open("Floppy image for A:", PathKind::File, FLOPPY_EXTS, st.floppy.as_deref()), Pick::Floppy));
                Action::None
            }
            (RowKind::Cd, FormEvent::Browse(_)) if st.cd_drive => {
                self.overlay = Some(Overlay::Picker(FilePicker::open("CD image (.iso, .cue)", PathKind::File, CD_EXTS, st.cd.as_deref()), Pick::Cd));
                Action::None
            }
            // Chemin tapé, ou effacé (Suppr) : à la fenêtre de l'essayer.
            (RowKind::Floppy, FormEvent::Changed(_)) => match &self.pages[page].form.rows[row].editor {
                Editor::Path { value, .. } if !value.is_empty() => Action::Floppy(PathBuf::from(value)),
                _ => Action::None,
            },
            (RowKind::Cd, FormEvent::Changed(_)) if st.cd_drive => match &self.pages[page].form.rows[row].editor {
                Editor::Path { value, .. } if value.is_empty() => Action::Cd(None),
                Editor::Path { value, .. } => Action::Cd(Some(PathBuf::from(value))),
                _ => Action::None,
            },
            (RowKind::Fullscreen, FormEvent::Changed(_)) => Action::Fullscreen,
            (RowKind::Opt(opt), FormEvent::Browse(_)) => {
                let (kind, exts): (PathKind, &[&str]) = match opt.name {
                    "--mount" | "--launch-dir" => (PathKind::Dir, &[]),
                    "--hda" => (PathKind::File, HDD_EXTS),
                    "--fdb" => (PathKind::File, FLOPPY_EXTS),
                    "--font" => (PathKind::File, FONT_EXTS),
                    _ => (PathKind::File, &[]),
                };
                let current = match &self.pages[page].form.rows[row].editor {
                    Editor::Path { value, .. } if !value.is_empty() => Some(PathBuf::from(value)),
                    _ => None,
                };
                self.overlay = Some(Overlay::Picker(FilePicker::open(opt.help, kind, exts, current.as_deref()), Pick::Option(page, row)));
                Action::None
            }
            (RowKind::Card, FormEvent::Changed(_)) => {
                self.commit_card(page, row);
                Action::None
            }
            (RowKind::Opt(_), FormEvent::Changed(_)) => {
                self.commit(page, row);
                Action::None
            }
            _ => Action::None,
        }
    }

    // ── Onglet Launch, profils de jeux ──

    /// Réglages de la session (ceux du profil en cours de modification sont à part).
    fn session(&self) -> &Context {
        self.profile.as_ref().map_or(&self.ctx, |p| &p.saved)
    }

    fn session_mut(&mut self) -> &mut Context {
        match &mut self.profile {
            Some(p) => &mut p.saved,
            None => &mut self.ctx,
        }
    }

    /// Dossier listé : `--launch-dir`, le dossier courant sinon.
    fn launch_root(&self) -> PathBuf {
        let text = self.session().settings.get("--launch-dir").first();
        let root = PathBuf::from(if text.is_empty() { ".".to_string() } else { text });
        root.canonicalize().unwrap_or(root)
    }

    /// Relit le dossier s'il a changé ou si la liste est périmée ; garde la même entrée choisie si elle existe encore.
    fn refresh_launch(&mut self) {
        let root = self.launch_root();
        if !self.launch.stale && self.launch.root == root {
            return;
        }
        let keep = self.launch.entries.get(self.launch.list.sel()).map(|e| e.path.clone());
        self.launch.entries = library::scan(&root);
        self.launch.root = root;
        self.launch.stale = false;
        self.launch.list = List::new(self.launch.entries.iter().map(|e| e.name.clone()).collect());
        if let Some(i) = keep.and_then(|k| self.launch.entries.iter().position(|e| e.path == k)) {
            self.launch.list.select(i);
        }
    }

    /// Touches propres à la liste ; `None` : pas pour elle.
    fn launch_key(&mut self, key: Key) -> Option<Action> {
        match key {
            Key::Char('f' | 'F') => {
                let root = self.launch.root.clone();
                self.overlay = Some(Overlay::Picker(FilePicker::open("Folder of games and demos", PathKind::Dir, &[], Some(&root.join("x"))), Pick::LaunchFolder));
                Some(Action::None)
            }
            Key::Char('n' | 'N') => {
                let root = self.launch.root.clone();
                self.overlay = Some(Overlay::Picker(FilePicker::open("Program of the new game", PathKind::File, PROGRAM_EXTS, Some(&root.join("x"))), Pick::NewGame));
                Some(Action::None)
            }
            Key::Char('e' | 'E') => {
                let entry = self.launch.entries.get(self.launch.list.sel()).cloned();
                Some(match entry {
                    Some(e) if e.kind == library::Kind::Game => self.edit_profile(e.path, e.name, None),
                    // Un dossier de démo : son programme devient un jeu, avec un profil à modifier.
                    Some(e) if e.kind == library::Kind::Folder => match library::plan(&e, &library::cache_dir()) {
                        Ok(Plan::Run(args)) => self.new_game(Path::new(args.last().map_or("", String::as_str))),
                        Ok(Plan::Pick(_)) => self.say("Several programs here: N chooses the one that gets a profile".into()),
                        Err(e) => self.info("Cannot make a profile", &[e]),
                    },
                    Some(_) => self.say("Only a game folder has a profile to edit (N makes one for a program)".into()),
                    None => Action::None,
                })
            }
            Key::Up | Key::Down | Key::PageUp | Key::PageDown | Key::Home | Key::End | Key::Enter => Some(match self.launch.list.key(key) {
                ListEvent::Chosen(i) => self.launch_entry(i),
                ListEvent::None => Action::None,
            }),
            _ => None,
        }
    }

    fn launch_entry(&mut self, i: usize) -> Action {
        let Some(entry) = self.launch.entries.get(i).cloned() else { return Action::None };
        match library::plan(&entry, &library::cache_dir()) {
            Err(e) => self.info("Cannot run it", &[e]),
            Ok(Plan::Run(args)) => self.launch(args),
            Ok(Plan::Pick(c)) => {
                let labels = c.iter().map(|c| c.label.clone()).collect();
                self.overlay = Some(Overlay::Choose(List::new(labels), c));
                Action::None
            }
        }
    }

    /// Réglages d'enregistrement vidéo d'après les options de l'onglet Capture, vers `path`.
    pub fn video_settings(&self, path: &str) -> crate::video::Settings {
        let s = &self.ctx.settings;
        crate::video::Settings::from_values(path, &s.get("--video-profile").first(), &s.get("--video-fps").first(), &s.get("--video-scale").first(), &s.get("--video-encoder").first())
    }

    /// Démarrer ou arrêter l'enregistrement vidéo (Entrée sur la ligne, ou Ctrl+Alt+R).
    pub fn record_action(&self, recording: bool) -> Action {
        Action::Record((!recording).then(|| self.video_settings(&crate::video::Settings::free_name())))
    }

    /// Lance ce programme à la place de la session (la liste revient quand il se termine) ; une session ouverte
    /// par `--launcher` n'a rien à perdre, une autre demande d'abord.
    fn launch(&mut self, mut args: Vec<String>) -> Action {
        args.splice(0..0, ["--back-to".to_string(), self.launch.root.to_string_lossy().into_owned()]);
        if std::mem::take(&mut self.record_next) {
            args.splice(2..2, self.video_settings(&crate::video::Settings::free_name()).args());
        }
        if self.session().open_launch {
            return Action::Relaunch(args);
        }
        self.overlay = Some(Overlay::Dialog(Dialog::new("Run it", &["The program running now will be lost."], &["Run", "Cancel"]), Then::Launch(args)));
        Action::None
    }

    /// Nouveau jeu : son dossier est le sous-dossier du dossier des jeux qui contient le programme choisi.
    fn new_game(&mut self, program: &Path) -> Action {
        let root = self.launch.root.clone();
        let dir = match program.strip_prefix(&root).ok().and_then(|r| r.components().next()) {
            Some(first) if program.parent() != Some(root.as_path()) => root.join(first),
            _ => program.parent().map_or_else(|| root.clone(), Path::to_path_buf),
        };
        let rel = program.strip_prefix(&dir).map_or_else(|_| program.to_string_lossy().into_owned(), |r| r.to_string_lossy().into_owned());
        let name = dir.file_name().map_or("game".into(), |n| n.to_string_lossy().into_owned());
        self.edit_profile(dir.join(library::PROFILE), name, Some(rel))
    }

    /// Passe aux réglages du profil : les onglets le modifient, S l'enregistre, A le lance, X le quitte.
    fn edit_profile(&mut self, conf: PathBuf, name: String, program: Option<String>) -> Action {
        if self.profile.is_some() {
            return self.say("Already editing a profile: X leaves it first".into());
        }
        let options = if conf.is_file() {
            match crate::config::load(&["--config".to_string(), conf.to_string_lossy().into_owned()]) {
                Ok(c) => c.options,
                Err(e) => return self.info("Cannot read the profile", &[e]),
            }
        } else {
            Vec::new()
        };
        let cli = vec!["--config".to_string(), conf.to_string_lossy().into_owned(), "--window".to_string()];
        let settings = Settings::from_layers(&[], &options, &[]);
        let saved = std::mem::replace(&mut self.ctx, Context { settings, cli, conf_path: conf, open_launch: false, note: None });
        self.profile = Some(ProfileEdit { name, saved, program });
        self.tabs.select(2);
        self.notice = Some("Profile: the tabs edit it. S saves, A runs it, X leaves".into());
        Action::None
    }

    /// Retour aux réglages de la session ; `force` : sans demander, même si le profil a des changements non enregistrés.
    fn leave_profile(&mut self, force: bool) -> Action {
        if !force && (self.ctx.settings.modified().count() > 0 || self.profile.as_ref().is_some_and(|p| p.program.is_some())) {
            self.overlay = Some(Overlay::Dialog(Dialog::new("Leave the profile", &["Changes not saved will be lost."], &["Leave", "Cancel"]), Then::LeaveProfile));
            return Action::None;
        }
        if let Some(p) = self.profile.take() {
            self.ctx = p.saved;
            self.launch.stale = true;
            self.tabs.select(0);
        }
        Action::None
    }

    // ── Appliquer, enregistrer ──

    fn say(&mut self, text: String) -> Action {
        self.notice = Some(text);
        Action::None
    }

    fn info(&mut self, title: &str, lines: &[String]) -> Action {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        self.overlay = Some(Overlay::Dialog(Dialog::new(title, &lines, &["OK"]), Then::Info));
        Action::None
    }

    /// « Appliquer » : relance avec les réglages modifiés, après confirmation.
    fn apply(&mut self) -> Action {
        if self.profile.is_some() {
            return self.run_profile();
        }
        let pending = self.ctx.settings.pending();
        if pending == 0 {
            return self.say("Nothing to apply: changes made here are already live".into());
        }
        match self.ctx.settings.relaunch_args(&self.ctx.cli) {
            Err(why) => self.info("Cannot restart with these settings", &why),
            Ok(args) => {
                let head = format!("{pending} setting{} changed.", if pending == 1 { "" } else { "s" });
                self.overlay = Some(Overlay::Dialog(
                    Dialog::new("Restart Bare86", &[head.as_str(), "The program running now will be lost."], &["Restart", "Save+restart", "Cancel"]),
                    Then::Apply(args),
                ));
                Action::None
            }
        }
    }

    /// Lance le profil en cours de modification, avec ses réglages actuels.
    fn run_profile(&mut self) -> Action {
        let root = self.launch.root.to_string_lossy().into_owned();
        let Some(p) = &self.profile else { return Action::None };
        let name = p.name.clone();
        let new = p.program.is_some();
        match self.ctx.settings.relaunch_args(&self.ctx.cli) {
            Err(why) => self.info("Cannot run with these settings", &why),
            Ok(mut args) => {
                args.splice(0..0, ["--back-to".to_string(), root]);
                if std::mem::take(&mut self.record_next) {
                    args.splice(2..2, self.video_settings(&crate::video::Settings::free_name()).args());
                }
                let (lines, buttons, then): (Vec<String>, &[&str], Then) = if new {
                    (vec![format!("{name} is new: its profile is saved first.")], &["Save+run", "Cancel"], Then::SaveRun(args))
                } else if self.ctx.settings.modified().count() > 0 {
                    (vec![format!("{name}: changes are used for this run.")], &["Run", "Save+run", "Cancel"], Then::Apply(args))
                } else {
                    (vec![format!("Run {name}.")], &["Run", "Cancel"], Then::Apply(args))
                };
                let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                self.overlay = Some(Overlay::Dialog(Dialog::new("Run the profile", &lines, buttons), then));
                Action::None
            }
        }
    }

    fn dialog_done(&mut self, then: Then, button: usize) -> Action {
        match (then, button) {
            (Then::Quit, 0) => Action::Quit,
            (Then::Apply(args), 0) => Action::Relaunch(args),
            (Then::SaveRun(args), 0) => match self.write_conf() {
                Ok(_) => Action::Relaunch(args),
                Err(e) => self.info("Cannot save bare86.conf", &[e]),
            },
            (Then::Apply(args), 1) if self.profile.is_some() && self.ctx.settings.modified().count() == 0 => {
                let _ = args;
                Action::None
            }
            (Then::Apply(args), 1) => match self.write_conf() {
                Ok(_) => Action::Relaunch(args),
                Err(e) => self.info("Cannot save bare86.conf", &[e]),
            },
            (Then::Create, 0) => self.save(true),
            (Then::Launch(args), 0) => Action::Relaunch(args),
            (Then::LeaveProfile, 0) => self.leave_profile(true),
            _ => Action::None,
        }
    }

    /// Reporte les réglages modifiés dans le fichier ; rend le nombre de réglages écrits.
    fn write_conf(&mut self) -> Result<usize, String> {
        let program = self.profile.as_ref().and_then(|p| p.program.clone());
        let n = self.ctx.settings.modified().count() + usize::from(program.is_some());
        if n == 0 {
            return Ok(0);
        }
        let path = self.ctx.conf_path.clone();
        let mut doc = Document::load(&path);
        if let Some(program) = &program {
            doc.set("program", Some(program));
        }
        self.ctx.settings.write_conf(&mut doc);
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, doc.text()).map_err(|e| format!("{}: {e}", path.display()))?;
        // Un profil enregistré est l'état de départ : plus rien n'est « à appliquer ».
        if let Some(p) = &mut self.profile {
            p.program = None;
            self.ctx.settings.mark_saved();
            self.launch.stale = true;
        }
        Ok(n)
    }

    /// « Enregistrer » ; `create` : le fichier à créer a été confirmé.
    fn save(&mut self, create: bool) -> Action {
        if self.ctx.settings.modified().count() == 0 && !self.profile.as_ref().is_some_and(|p| p.program.is_some()) {
            return self.say("No change to save".into());
        }
        let path = self.ctx.conf_path.clone();
        if !create && !path.exists() {
            let line = path.to_string_lossy().into_owned();
            self.overlay = Some(Overlay::Dialog(Dialog::new("Create bare86.conf", &["No configuration file yet; create:", line.as_str()], &["Create", "Cancel"]), Then::Create));
            return Action::None;
        }
        match self.write_conf() {
            Ok(n) => self.say(format!("Saved {n} setting{} to {}", if n == 1 { "" } else { "s" }, path.display())),
            Err(e) => self.info("Cannot save bare86.conf", &[e]),
        }
    }

    // ── Affichage ──

    /// Lignes que la page voudrait : de quoi montrer ses lignes sans vide inutile (au moins `BODY_MIN`),
    /// et toute la hauteur pour l'explorateur de fichiers.
    fn wanted_rows(&self) -> usize {
        if matches!(self.overlay, Some(Overlay::Picker(..))) {
            return tui::ROWS;
        }
        let body = self.pages.iter().map(|p| p.form.rows.len()).max().unwrap_or(0).max(BODY_MIN);
        body + 7
    }

    /// La page, prête à être affichée par-dessus l'image d'une fenêtre `win` : la grille (80 ou 64
    /// colonnes, hauteur de la page) est celle qui s'y lit le mieux à un facteur entier.
    pub fn render(&mut self, st: &State, win: (f32, f32), cell: (usize, usize)) -> Grid {
        self.sync(st);
        let (cols, rows) = tui::choose_grid(win, cell, self.wanted_rows());
        let mut g = Grid::new(cols, rows);
        let pending = self.ctx.settings.pending();
        let title = match (&self.profile, pending) {
            (Some(p), 0) => format!("Bare86 - profile {}", p.name),
            (Some(p), n) => format!("Bare86 - profile {} - {n} changed", p.name),
            (None, 0) => "Bare86".to_string(),
            (None, n) => format!("Bare86 - {n} to apply (A)"),
        };
        tui::chrome(&mut g, &title);
        self.tabs.draw(&mut g, tui::TABS_ROW);
        let page = self.page_index();
        let (mut help, mut help_attr) = (String::new(), attr::TEXT);
        let launch_page = self.pages[page].launch;
        match (&self.overlay, self.pages[page].tab) {
            (Some(Overlay::Picker(p, _)), _) => {
                p.draw(&mut g);
                help = "Enter choose   ← parent folder   Esc cancel".into();
            }
            (Some(Overlay::Choose(list, _)), _) => {
                g.text(tui::BODY_TOP, 3, "Several programs in this archive:", attr::TITLE);
                let n = g.body_rows().saturating_sub(2);
                list.draw(&mut g, 2, n, "");
                help = "Enter run   Esc back".into();
            }
            _ if launch_page => (help, help_attr) = self.draw_launch(&mut g),
            (_, None) => self.draw_help(&mut g, st),
            _ => {
                let form = &self.pages[page].form;
                form.draw(&mut g);
                (help, help_attr) = form.help_line();
            }
        }
        if let Some(n) = &self.notice {
            (help, help_attr) = (n.clone(), attr::CHANGED);
        }
        if let Some(m) = &st.message {
            (help, help_attr) = (m.clone(), attr::ERROR);
        }
        tui::help(&mut g, &help, help_attr);
        let wide = g.cols >= tui::COLS;
        let keys = match (&self.profile, launch_page, wide) {
            (Some(_), _, true) => "↑↓←→   Tab tabs   A run   S save   R revert   X leave profile   Esc close",
            (Some(_), _, false) => "↑↓←→  A run  S save  X leave  Esc",
            (None, true, true) => "↑↓ Enter run   F folder   E edit profile   N new game   Tab tabs   Q quit   Esc close",
            (None, true, false) => "↑↓ Enter run  F folder  E edit  N new",
            (None, false, true) => "↑↓←→ Enter   Tab tabs   A apply   S save   R revert   Q quit   Esc close",
            (None, false, false) => "↑↓←→ Enter  A apply  S save  R undo  Esc",
        };
        tui::footer(&mut g, keys);
        if let Some(Overlay::Dialog(d, _)) = &self.overlay {
            d.draw(&mut g);
        }
        g
    }

    /// La liste de l'onglet Launch ; rend la ligne d'aide.
    fn draw_launch(&mut self, g: &mut Grid) -> (String, u8) {
        let root = self.launch.root.to_string_lossy().into_owned();
        let room = g.cols.saturating_sub(12);
        let shown = if root.chars().count() > room { format!("...{}", root.chars().rev().take(room.saturating_sub(3)).collect::<Vec<_>>().into_iter().rev().collect::<String>()) } else { root };
        g.text(tui::BODY_TOP, 3, "Folder:", attr::DIM);
        g.field(tui::BODY_TOP, 11, g.cols.saturating_sub(13), &shown, attr::VALUE);
        self.launch.list.items = self.launch.entries.iter().map(|e| e.line(g.cols.saturating_sub(8))).collect();
        let empty = "Nothing to run here. F picks a folder of games, .zip demos or programs.";
        let n = g.body_rows().saturating_sub(2);
        self.launch.list.draw(g, 2, n, empty);
        let help = match self.launch.entries.get(self.launch.list.sel()).map(|e| e.kind) {
            Some(library::Kind::Game) => "Enter runs the game's profile   E edits it",
            Some(library::Kind::Archive) => "Enter unpacks the archive (once) and runs the demo found in it",
            Some(library::Kind::Folder) => "Enter runs the program found here   E makes it a game with a profile",
            Some(library::Kind::Program) => "Enter runs the program (its settings come from the profile database)",
            None => "",
        };
        (help.into(), attr::TEXT)
    }

    fn draw_help(&self, g: &mut Grid, st: &State) {
        let menu = format!("Ctrl+Alt+{}", st.menu_letter);
        let lines: [(&str, &str); 9] = [
            (menu.as_str(), "this window"),
            ("Alt+Enter, Ctrl+Alt+F", "full screen"),
            ("Ctrl+Alt+S  /  Ctrl+Alt+D", "screenshot  /  next floppy in A:"),
            ("Ctrl+Alt+R", "start / stop recording a video"),
            ("Ctrl+Alt+G, middle button", "release the mouse"),
            ("Ctrl+Alt+−  /  Ctrl+Alt++", "slower / faster"),
            ("Tab, Ctrl+PgUp/PgDn, 1-9, 0", "change tab"),
            ("A / S / R / X", "apply+restart / save / revert / leave profile"),
            ("Q", "quit Bare86"),
        ];
        let room = g.cols.saturating_sub(2);
        for (i, (k, d)) in lines.iter().enumerate() {
            g.field(tui::BODY_TOP + i, 3, 29, k, attr::VALUE);
            g.field(tui::BODY_TOP + i, 33, room.saturating_sub(33), d, attr::TEXT);
        }
        let about = format!("Bare86 {} - {WIKI}", env!("CARGO_PKG_VERSION"));
        g.field(tui::BODY_TOP + lines.len() + 1, 3, room.saturating_sub(3), &about, attr::DIM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st() -> State {
        State { cd_drive: true, cd: Some("/jeux/a.iso".into()), speed: Some(50.0), menu_letter: 'M', ..State::default() }
    }

    /// État de fenêtre d'une session sans CD ni vitesse imposée (comme `bare86 GAME.EXE`).
    fn plain() -> State {
        State { menu_letter: 'M', ..State::default() }
    }

    /// Fenêtre où la grande grille tient en ×2.
    const BIG: (f32, f32) = (1400.0, 900.0);
    const CELL: (usize, usize) = (8, 16);

    fn text(ui: &mut Ui, st: &State) -> String {
        ui.render(st, BIG, CELL).to_text()
    }

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    /// Interface lancée avec ces étages de réglages (profil, fichier, ligne de commande).
    fn ui_with(profile: &[&str], conf: &[&str], cli: &[&str], conf_path: &str) -> Ui {
        let settings = Settings::from_layers(&v(profile), &v(conf), &v(cli));
        Ui::new(Context { settings, cli: v(cli), conf_path: conf_path.into(), open_launch: false, note: None })
    }

    fn go_to(ui: &mut Ui, st: &State, title: &str) {
        for i in 0..10u8 {
            ui.key(Key::Char(char::from(if i < 9 { b'1' + i } else { b'0' })), st);
            if ui.pages[ui.page_index()].title == title {
                return;
            }
        }
        panic!("no tab {title}");
    }

    /// Descend jusqu'à la ligne nommée.
    fn go_to_row(ui: &mut Ui, st: &State, label: &str) {
        ui.key(Key::Home, st);
        for _ in 0..40 {
            let p = &ui.pages[ui.page_index()];
            if p.form.rows[p.form.sel()].label == label {
                return;
            }
            ui.key(Key::Down, st);
        }
        let p = &ui.pages[ui.page_index()];
        panic!("no row {label} on {}: {:?}", p.title, p.form.rows.iter().map(|r| r.label.clone()).collect::<Vec<_>>());
    }

    #[test]
    fn media_page_shows_the_state_and_opens_pickers() {
        let st = st();
        let mut ui = Ui::default();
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
        let mut ui = Ui::default();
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
        let mut ui = Ui::default();
        ui.key(Key::Down, &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("(no drive: start with --cdrom)") && !t.contains("CD image"), "{t}");
    }

    #[test]
    fn video_recording_starts_and_stops_from_the_capture_tab() {
        let mut ui = Ui::default();
        let st = st();
        go_to(&mut ui, &st, "Capture");
        go_to_row(&mut ui, &st, "Record video");
        let Action::Record(Some(s)) = ui.key(Key::Enter, &st) else { panic!("expected a start") };
        assert!(s.path.starts_with("bare86_") && s.path.ends_with(".mkv"), "{}", s.path);
        assert_eq!((s.profile, s.fps, s.smooth), (crate::video::Profile::Debug, 70, false));
        // Enregistrement en cours : la ligne le dit et Entrée l'arrête.
        let st = State { recording: Some(s.path.clone()), ..st };
        let t = text(&mut ui, &st);
        assert!(t.contains("recording") && t.contains(&s.path), "{t}");
        assert_eq!(ui.key(Key::Enter, &st), Action::Record(None));
    }

    #[test]
    fn video_options_reach_the_recording_settings() {
        let ctx = Context { settings: Settings::from_layers(&[], &[], &["--video-profile".into(), "youtube-4k".into(), "--video-fps".into(), "60".into(), "--video-scale".into(), "smooth".into()]), ..Context::default() };
        let mut ui = Ui::new(ctx);
        let st = st();
        go_to(&mut ui, &st, "Capture");
        go_to_row(&mut ui, &st, "Record video");
        let Action::Record(Some(s)) = ui.key(Key::Enter, &st) else { panic!("expected a start") };
        assert_eq!((s.profile, s.fps, s.smooth), (crate::video::Profile::Youtube4k, 60, true));
    }

    #[test]
    fn recording_the_next_launch_adds_the_video_options_once() {
        let dir = std::env::temp_dir().join(format!("bare86-ui-rec-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("tool.exe"), b"MZ").unwrap();
        let ctx = Context { open_launch: true, settings: Settings::from_layers(&[], &[], &["--launch-dir".into(), dir.to_string_lossy().into_owned(), "--video-profile".into(), "standard".into()]), ..Context::default() };
        let mut ui = Ui::new(ctx);
        let st = st();
        go_to(&mut ui, &st, "Capture");
        go_to_row(&mut ui, &st, "Record next launch");
        assert_eq!(ui.key(Key::Char(' '), &st), Action::None);
        assert!(text(&mut ui, &st).lines().any(|l| l.contains("Record next launch") && l.contains("◄ yes ►")));
        go_to(&mut ui, &st, "Launch");
        let Action::Relaunch(args) = ui.key(Key::Enter, &st) else { panic!("expected a launch") };
        let i = args.iter().position(|a| a == "--video").expect("--video");
        assert!(args[i + 1].ends_with(".mkv") && args.windows(2).any(|w| w == ["--video-profile", "standard"]), "{args:?}");
        // Une seule fois : le flag est retombé.
        go_to(&mut ui, &st, "Capture");
        let t = text(&mut ui, &st);
        assert!(t.lines().any(|l| l.contains("Record next launch") && l.contains("◄ no ►")), "{t}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tabs_carry_speed_fullscreen_and_screenshot() {
        let st = st();
        let mut ui = Ui::default();
        go_to(&mut ui, &st, "Machine");
        let t = text(&mut ui, &st);
        assert!(t.contains("◄ 50 MIPS ►"), "{t}");
        assert_eq!(ui.key(Key::Right, &st), Action::Speed(Some(100.0)));
        assert_eq!(ui.key(Key::Left, &st), Action::Speed(Some(crate::sdl::step_speed(Some(50.0), false).unwrap())));
        // Entrée et Espace ne changent rien : la vitesse reste là où les flèches l'ont mise.
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert_eq!(ui.key(Key::Char(' '), &st), Action::None);
        go_to(&mut ui, &st, "Video");
        assert!(text(&mut ui, &st).contains("◄ no ►"));
        assert_eq!(ui.key(Key::Char(' '), &st), Action::Fullscreen);
        go_to(&mut ui, &st, "Capture");
        assert_eq!(ui.key(Key::Enter, &st), Action::Screenshot);
        // La page d'aide liste les raccourcis.
        go_to(&mut ui, &st, "Help");
        let t = text(&mut ui, &st);
        assert!(t.contains("Ctrl+Alt+M") && t.contains("release the mouse") && t.contains("revert"), "{t}");
        ui.key(Key::Char('2'), &st);
        assert!(text(&mut ui, &st).contains("Floppy A:"));
    }

    #[test]
    fn the_menu_letter_is_shown_in_the_help() {
        let mut ui = Ui::default();
        go_to(&mut ui, &st(), "Help");
        assert!(text(&mut ui, &State { menu_letter: 'K', ..st() }).contains("Ctrl+Alt+K"));
    }

    #[test]
    fn quit_asks_first() {
        let st = st();
        let mut ui = Ui::default();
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
        let mut ui = Ui::default();
        let st = State { message: Some("a.img: not a floppy image".into()), ..st() };
        assert!(text(&mut ui, &st).contains("a.img: not a floppy image"));
    }

    #[test]
    fn typed_path_is_offered_to_the_window() {
        let st = st();
        let mut ui = Ui::default();
        ui.key(Key::Char(' '), &st);
        for c in "/tmp/x.img".chars() {
            ui.key(Key::Char(c), &st);
        }
        assert_eq!(ui.key(Key::Enter, &st), Action::Floppy("/tmp/x.img".into()));
    }

    /// Aucune ligne d'aide (ni de pied de page) n'est tronquée dans la grande grille, quelle que soit la ligne choisie.
    /// Le programme lancé depuis la liste s'est arrêté sur une erreur : la liste rouverte le dit, une fois.
    #[test]
    fn the_reopened_launch_tab_says_why_the_program_stopped() {
        let st = st();
        let mut ctx = Context { open_launch: true, ..Context::default() };
        ctx.note = Some("DEMO.EXE: processor shutdown (triple fault?)".into());
        let mut ui = Ui::new(ctx);
        let t = text(&mut ui, &st);
        assert!(t.contains("The program stopped") && t.contains("triple fault"), "{t}");
        ui.key(Key::Enter, &st);
        assert!(!text(&mut ui, &st).contains("The program stopped"));
        ui.reopen();
        assert!(!text(&mut ui, &st).contains("The program stopped"));
    }

    #[test]
    fn no_help_line_is_cut_off_in_the_wide_grid() {
        let st = st();
        let mut ui = Ui::default();
        let mut seen = 0;
        for tab in ["Launch", "Media", "Machine", "Sound", "Video", "Input", "Network", "Capture", "Advanced", "Help"] {
            go_to(&mut ui, &st, tab);
            for _ in 0..80 {
                let g = ui.render(&st, BIG, CELL);
                assert!(g.cols >= 80);
                for l in g.to_text().lines() {
                    seen += 1;
                    assert!(!l.contains("..."), "{tab}: truncated line: {l}");
                }
                ui.key(Key::Down, &st);
            }
        }
        assert!(seen > 500);
    }

    #[test]
    fn the_page_is_as_tall_as_it_needs_and_compact_in_a_tight_window() {
        let st = st();
        let mut ui = Ui::default();
        let rows = ui.render(&st, BIG, CELL).rows;
        // Au moins BODY_MIN lignes de corps ; plus si une page a plus de réglages.
        assert!(rows >= BODY_MIN + 7 && rows <= tui::ROWS, "{rows}");
        // Fenêtre où la grande grille ne tient qu'en ×1 : la compacte, plus lisible en ×2.
        let g = ui.render(&st, (1296.0, 972.0), CELL);
        assert_eq!(g.cols, tui::COMPACT_COLS);
        let t = g.to_text();
        assert!(t.contains("Floppy A:") && t.contains("A apply") && t.lines().all(|l| l.chars().count() <= tui::COMPACT_COLS), "{t}");
        if let Some(dir) = std::env::var_os("BARE86_TUI_PNG") {
            std::fs::create_dir_all(&dir).unwrap();
            go_to(&mut ui, &st, "Machine");
            for (name, win) in [("ui-big", BIG), ("ui-compact", (1296.0, 972.0))] {
                let (w, h, px) = tui::rasterize(&ui.render(&st, win, CELL), &crate::font::Font::builtin());
                std::fs::write(Path::new(&dir).join(format!("{name}.png")), crate::render::png(w, h, &px)).unwrap();
            }
            go_to(&mut ui, &st, "Media");
        }
        // L'explorateur prend toute la hauteur.
        ui.key(Key::Enter, &st);
        assert_eq!(ui.render(&st, BIG, CELL).rows, tui::ROWS);
        ui.key(Key::Esc, &st);
        assert_eq!(ui.render(&st, BIG, CELL).rows, rows);
        // L'aide reste lisible en grille compacte.
        go_to(&mut ui, &st, "Help");
        let t = ui.render(&st, (1296.0, 972.0), CELL).to_text();
        assert!(t.contains("release the mouse") && t.lines().all(|l| l.chars().count() <= tui::COMPACT_COLS), "{t}");
    }

    // ── Réglages, relance, enregistrement ──

    #[test]
    fn rows_show_the_value_and_where_it_comes_from() {
        let mut ui = ui_with(&["--ems", "0"], &["--sb", "pro2"], &["--mem", "32", "--no-jit", "GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Machine");
        let t = text(&mut ui, &st);
        assert!(t.contains("mem") && t.contains("32") && t.contains("command line"), "{t}");
        assert!(t.contains("ems") && t.contains("profile"), "{t}");
        go_to(&mut ui, &st, "Sound");
        let t = text(&mut ui, &st);
        assert!(t.contains("pro2") && t.contains("bare86.conf"), "{t}");
        // Un réglage inchangé n'est pas marqué.
        assert!(!t.contains("* sb"), "{t}");
    }

    #[test]
    fn changing_a_setting_marks_it_and_counts_it_in_the_title() {
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "sb");
        assert_eq!(ui.key(Key::Right, &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("* sb") && t.contains("16") && t.contains("1 to apply (A)") && t.contains("changed"), "{t}");
        // Retour au défaut par Suppr.
        ui.key(Key::Delete, &st);
        assert!(!text(&mut ui, &st).contains("to apply"));
        // Rétablir : tout ce qui est en attente.
        ui.key(Key::Right, &st);
        assert!(text(&mut ui, &st).contains("to apply"));
        ui.key(Key::Char('r'), &st);
        let t = text(&mut ui, &st);
        assert!(!t.contains("to apply"), "{t}");
        assert_eq!(ui.ctx.settings.pending(), 0);
    }

    #[test]
    fn typed_values_are_checked() {
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "midi-bank");
        ui.key(Key::Enter, &st);
        for c in "1234".chars() {
            ui.key(Key::Char(c), &st);
        }
        ui.key(Key::Enter, &st);
        // Refusé : toujours en saisie, message d'erreur dans l'aide.
        assert!(text(&mut ui, &st).contains("between 0 and 999"));
        ui.key(Key::Backspace, &st);
        ui.key(Key::Enter, &st);
        let t = text(&mut ui, &st);
        assert!(t.contains("123") && t.contains("1 to apply"), "{t}");
    }

    #[test]
    fn apply_restarts_with_the_new_arguments_after_confirmation() {
        let mut ui = ui_with(&[], &[], &["--mips", "50", "GAME.EXE", "/x"], "bare86.conf");
        let st = State { speed: Some(50.0), ..plain() };
        assert_eq!(ui.key(Key::Char('a'), &st), Action::None);
        assert!(text(&mut ui, &st).contains("Nothing to apply"));
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "Sound card");
        ui.key(Key::Right, &st); // Sound Blaster → GUS only
        assert_eq!(ui.key(Key::Char('a'), &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("1 setting changed.") && t.contains("will be lost") && t.contains("Save+restart"), "{t}");
        // Annuler ne relance pas.
        assert_eq!(ui.key(Key::Char('c'), &st), Action::None);
        ui.key(Key::Char('a'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--mips", "50", "--gus", "GAME.EXE", "/x"])));
    }

    #[test]
    fn live_changes_are_kept_in_the_restart() {
        // La vitesse changée à chaud (50 → 100) suit la relance, sans être « à appliquer ».
        let mut ui = ui_with(&[], &[], &["--mips", "50", "GAME.EXE"], "bare86.conf");
        let st100 = State { speed: Some(100.0), ..plain() };
        ui.sync(&st100);
        assert_eq!(ui.ctx.settings.pending(), 0);
        go_to(&mut ui, &st100, "Machine");
        go_to_row(&mut ui, &st100, "mem");
        for _ in 0..3 {
            ui.key(Key::Right, &st100); // 16, 32, 48
        }
        ui.key(Key::Char('a'), &st100);
        assert_eq!(ui.key(Key::Enter, &st100), Action::Relaunch(v(&["--mips", "100", "--mem", "48", "GAME.EXE"])));
    }

    #[test]
    fn a_setting_from_the_file_cannot_be_dropped_and_the_dialog_says_so() {
        let mut ui = ui_with(&[], &["--vbe1"], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Video");
        go_to_row(&mut ui, &st, "vbe1");
        ui.key(Key::Left, &st); // yes → no
        assert_eq!(ui.key(Key::Char('a'), &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("Cannot restart with these settings") && t.contains("--vbe1"), "{t}");
        // OK referme la boîte, sans relancer.
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert!(!text(&mut ui, &st).contains("Cannot restart"));
    }

    #[test]
    fn save_writes_only_the_modified_settings_to_the_conf() {
        let dir = std::env::temp_dir().join(format!("bare86-ui-conf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("bare86.conf");
        std::fs::write(&conf, "# Doom\nmips = 50 ; rapide\nvbe1 = true\n").unwrap();
        let mut ui = ui_with(&[], &["--mips", "50", "--vbe1"], &["GAME.EXE"], conf.to_str().unwrap());
        let st = State { speed: Some(50.0), ..plain() };
        ui.key(Key::Char('s'), &st);
        assert!(text(&mut ui, &st).contains("No change to save"));
        go_to(&mut ui, &st, "Machine");
        go_to_row(&mut ui, &st, "ems");
        for _ in 0..5 {
            ui.key(Key::Right, &st); // 0, 1, 2, 4, 8
        }
        ui.key(Key::Char('s'), &st);
        assert!(text(&mut ui, &st).contains("Saved 1 setting to"));
        assert_eq!(std::fs::read_to_string(&conf).unwrap(), "# Doom\nmips = 50 ; rapide\nvbe1 = true\nems = 8\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_asks_before_creating_the_file() {
        let dir = std::env::temp_dir().join(format!("bare86-ui-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let conf = dir.join("sub/bare86.conf");
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], conf.to_str().unwrap());
        let st = plain();
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "Sound card");
        ui.key(Key::Right, &st);
        ui.key(Key::Char('s'), &st);
        assert!(text(&mut ui, &st).contains("Create bare86.conf") && !conf.exists());
        // Annuler : rien n'est créé.
        ui.key(Key::Esc, &st);
        assert!(!conf.exists());
        ui.key(Key::Char('s'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert_eq!(std::fs::read_to_string(&conf).unwrap(), "gus = true\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_and_restart_writes_then_relaunches() {
        let dir = std::env::temp_dir().join(format!("bare86-ui-sr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let conf = dir.join("bare86.conf");
        std::fs::write(&conf, "").unwrap();
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], conf.to_str().unwrap());
        let st = plain();
        go_to(&mut ui, &st, "Network");
        go_to_row(&mut ui, &st, "net");
        ui.key(Key::Right, &st);
        ui.key(Key::Char('a'), &st);
        // L'initiale « S » du bouton « Save+restart » : enregistre, puis relance.
        assert_eq!(ui.key(Key::Char('s'), &st), Action::Relaunch(v(&["--net", "GAME.EXE"])));
        assert_eq!(std::fs::read_to_string(&conf).unwrap(), "net = true\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_path_option_is_chosen_in_the_browser() {
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Media");
        go_to_row(&mut ui, &st, "mount");
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert!(text(&mut ui, &st).contains("[ select this folder ]"));
        // Le dossier de départ est choisi tel quel.
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("1 to apply"), "{t}");
    }

    #[test]
    fn one_sound_card_list_replaces_gus_and_also_sb() {
        let mut ui = ui_with(&["--gus"], &[], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Sound");
        let t = text(&mut ui, &st);
        assert!(t.contains("Sound card") && t.contains("GUS only") && t.contains("profile"), "{t}");
        // Les deux options ne sont plus des lignes à part.
        assert!(!t.contains(" also-sb") && !t.contains("\n gus "), "{t}");
        go_to_row(&mut ui, &st, "Sound card");
        ui.key(Key::Right, &st); // GUS only → GUS + Sound Blaster
        ui.key(Key::Char('a'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--also-sb", "GAME.EXE"]))); // la GUS vient du profil, qui se réapplique
        // Retour à la Sound Blaster : `--no-gus`, car le profil posait la GUS.
        let mut ui = ui_with(&["--gus"], &[], &["GAME.EXE"], "bare86.conf");
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "Sound card");
        ui.key(Key::Left, &st);
        ui.key(Key::Char('a'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--no-gus", "GAME.EXE"])));
    }

    #[test]
    fn gus_base_is_picked_with_the_arrows() {
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "gus-base");
        let t = text(&mut ui, &st);
        assert!(t.contains("default (240)"), "{t}");
        ui.key(Key::Right, &st); // 210
        ui.key(Key::Right, &st); // 220
        assert!(text(&mut ui, &st).contains("◄ 220 ►"));
        ui.key(Key::Char('a'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--gus-base", "220", "GAME.EXE"])));
        // Une valeur du fichier hors liste reste choisissable.
        let mut ui = ui_with(&[], &["--gus-base", "2A0"], &["GAME.EXE"], "bare86.conf");
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "gus-base");
        assert!(text(&mut ui, &st).contains("◄ 2A0 ►"));
    }

    // ── Onglet Launch et profils ──

    /// Dossier de jeux : un jeu avec profil, une démo zippée (un seul exécutable), un programme seul.
    fn launch_dir(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("bare86-ui-games-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Doom")).unwrap();
        std::fs::write(root.join("Doom/bare86.conf"), "# Doom\nprogram = DOOM.EXE\nmips = 100\n").unwrap();
        std::fs::write(root.join("Doom/DOOM.EXE"), b"MZ").unwrap();
        std::fs::write(root.join("tool.exe"), b"MZ").unwrap();
        root
    }

    fn launch_ui(root: &Path, open_launch: bool) -> Ui {
        let cli = v(&["--launch-dir", root.to_str().unwrap()]);
        let settings = Settings::from_layers(&[], &[], &cli);
        Ui::new(Context { settings, cli, conf_path: root.join("bare86.conf"), open_launch, note: None })
    }

    #[test]
    fn the_launch_tab_lists_and_launches() {
        let root = launch_dir("list");
        let st = plain();
        let mut ui = launch_ui(&root, true);
        // Ouverte par --launcher : sur la liste, rien de précieux à perdre.
        let t = text(&mut ui, &st);
        assert!(t.contains("Folder:") && t.contains("Doom") && t.contains("game") && t.contains("tool.exe") && t.contains("program"), "{t}");
        let canon = root.canonicalize().unwrap();
        let back = canon.to_string_lossy().into_owned();
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--back-to", &back, "--config", &canon.join("Doom/bare86.conf").to_string_lossy(), "--window"])));
        ui.key(Key::Down, &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--back-to", &back, "--window", &canon.join("tool.exe").to_string_lossy()])));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_running_session_asks_before_launching() {
        let root = launch_dir("ask");
        let st = plain();
        let mut ui = launch_ui(&root, false);
        go_to(&mut ui, &st, "Launch");
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        assert!(text(&mut ui, &st).contains("The program running now will be lost."));
        assert_eq!(ui.key(Key::Esc, &st), Action::None);
        ui.key(Key::Enter, &st);
        assert!(matches!(ui.key(Key::Enter, &st), Action::Relaunch(_)));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_zipped_demo_is_unpacked_and_run_or_picked() {
        let root = launch_dir("zip");
        let cache = std::env::temp_dir().join(format!("bare86-ui-cache-{}", std::process::id()));
        // SAFETY: test seul à lire cette variable ici ; les autres tests ne dépendent pas du cache.
        unsafe { std::env::set_var("XDG_CACHE_HOME", &cache) };
        let zip = |files: &[(&str, &[u8])]| crate::library::tests_zip(files);
        std::fs::write(root.join("aa_one.zip"), zip(&[("ONE.EXE", b"MZ one")])).unwrap();
        std::fs::write(root.join("bb_two.zip"), zip(&[("A.EXE", b"MZ a"), ("B.EXE", b"MZ b")])).unwrap();
        let st = plain();
        let mut ui = launch_ui(&root, true);
        text(&mut ui, &st);
        let Action::Relaunch(args) = ui.key(Key::Enter, &st) else { panic!("one demo expected") };
        assert!(args.iter().any(|a| a.ends_with("ONE.EXE") && a.starts_with(cache.to_str().unwrap())), "{args:?}");
        ui.key(Key::Down, &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("Several programs in this archive:") && t.contains("A.EXE") && t.contains("B.EXE"), "{t}");
        ui.key(Key::Down, &st);
        let Action::Relaunch(args) = ui.key(Key::Enter, &st) else { panic!("a program was chosen") };
        assert!(args.last().unwrap().ends_with("B.EXE"), "{args:?}");
        std::fs::remove_dir_all(&root).unwrap();
        std::fs::remove_dir_all(&cache).unwrap();
    }

    #[test]
    fn a_profile_is_edited_saved_and_run() {
        let root = launch_dir("edit");
        let st = plain();
        let mut ui = launch_ui(&root, true);
        text(&mut ui, &st);
        assert_eq!(ui.key(Key::Char('e'), &st), Action::None);
        let t = text(&mut ui, &st);
        assert!(t.contains("profile Doom"), "{t}");
        // Les onglets montrent le profil : vitesse du fichier, sans lignes de session.
        go_to(&mut ui, &st, "Machine");
        go_to_row(&mut ui, &st, "mips");
        let t = text(&mut ui, &st);
        assert!(t.contains("100") && t.contains("bare86.conf") && !t.contains("Speed"), "{t}");
        ui.key(Key::Right, &st); // 100 → 200
        assert!(text(&mut ui, &st).contains("profile Doom - 0 changed") || text(&mut ui, &st).contains("200"));
        ui.key(Key::Char('s'), &st);
        assert_eq!(std::fs::read_to_string(root.join("Doom/bare86.conf")).unwrap(), "# Doom\nprogram = DOOM.EXE\nmips = 200\n");
        // Lancer : le profil avec ses réglages, puis retour à la liste.
        ui.key(Key::Char('a'), &st);
        let canon = root.canonicalize().unwrap();
        let conf = canon.join("Doom/bare86.conf").to_string_lossy().into_owned();
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--back-to", &canon.to_string_lossy(), "--config", &conf, "--window"])));
        // X : retour à la session.
        ui.key(Key::Char('x'), &st);
        assert!(!text(&mut ui, &st).contains("profile Doom"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn leaving_a_profile_with_unsaved_changes_asks() {
        let root = launch_dir("leave");
        let st = plain();
        let mut ui = launch_ui(&root, true);
        text(&mut ui, &st);
        ui.key(Key::Char('e'), &st);
        go_to(&mut ui, &st, "Sound");
        go_to_row(&mut ui, &st, "Sound card");
        ui.key(Key::Right, &st);
        ui.key(Key::Char('x'), &st);
        assert!(text(&mut ui, &st).contains("Changes not saved will be lost."));
        ui.key(Key::Esc, &st); // annuler : on reste dans le profil
        assert!(text(&mut ui, &st).contains("profile Doom"));
        ui.key(Key::Char('x'), &st);
        ui.key(Key::Enter, &st); // Leave
        assert!(!text(&mut ui, &st).contains("profile Doom"));
        assert!(std::fs::read_to_string(root.join("Doom/bare86.conf")).unwrap().find("gus").is_none());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_new_game_gets_its_folder_and_profile() {
        let root = launch_dir("new");
        std::fs::create_dir_all(root.join("Quake/ID1")).unwrap();
        std::fs::write(root.join("Quake/QUAKE.EXE"), b"MZ").unwrap();
        let st = plain();
        let mut ui = launch_ui(&root, true);
        text(&mut ui, &st);
        ui.key(Key::Char('n'), &st);
        let t = text(&mut ui, &st);
        assert!(t.contains("Program of the new game") && t.contains("Quake/") && t.contains("tool.exe"), "{t}");
        // Entrer dans Quake/, choisir QUAKE.EXE.
        for _ in 0..8 {
            if text(&mut ui, &st).contains("Quake/") && ui.picker_current().is_some_and(|c| c == "Quake/") {
                break;
            }
            ui.key(Key::Down, &st);
        }
        ui.key(Key::Enter, &st);
        for _ in 0..8 {
            if ui.picker_current().is_some_and(|c| c == "QUAKE.EXE") {
                break;
            }
            ui.key(Key::Down, &st);
        }
        ui.key(Key::Enter, &st);
        assert!(text(&mut ui, &st).contains("profile Quake"));
        ui.key(Key::Char('s'), &st); // le fichier n'existe pas : confirmation
        ui.key(Key::Enter, &st);
        assert_eq!(std::fs::read_to_string(root.join("Quake/bare86.conf")).unwrap(), "program = QUAKE.EXE\n");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn digits_reach_ten_tabs_and_the_launch_folder_is_a_setting() {
        let st = plain();
        let mut ui = Ui::default();
        for (key, title) in [('1', "Launch"), ('2', "Media"), ('9', "Advanced"), ('0', "Help")] {
            ui.key(Key::Char(key), &st);
            assert_eq!(ui.pages[ui.page_index()].title, title);
        }
        go_to(&mut ui, &st, "Media");
        assert!(text(&mut ui, &st).contains("launch-dir") && text(&mut ui, &st).contains("default (current directory)"));
    }

    #[test]
    fn repeatable_options_are_edited_as_one_line() {
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], "bare86.conf");
        let st = plain();
        go_to(&mut ui, &st, "Machine");
        go_to_row(&mut ui, &st, "set");
        ui.key(Key::Enter, &st);
        for c in "A=1 | B=2".chars() {
            ui.key(Key::Char(c), &st);
        }
        ui.key(Key::Enter, &st);
        ui.key(Key::Char('a'), &st);
        assert_eq!(ui.key(Key::Enter, &st), Action::Relaunch(v(&["--set", "A=1", "--set", "B=2", "GAME.EXE"])));
        // Une entrée mal formée est refusée.
        let mut ui = ui_with(&[], &[], &["GAME.EXE"], "bare86.conf");
        go_to(&mut ui, &st, "Machine");
        go_to_row(&mut ui, &st, "set");
        ui.key(Key::Enter, &st);
        for c in "AB".chars() {
            ui.key(Key::Char(c), &st);
        }
        ui.key(Key::Enter, &st);
        assert!(text(&mut ui, &st).contains("NAME=VALUE"));
    }
}

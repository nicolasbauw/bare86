// SPDX-License-Identifier: GPL-3.0-or-later
//! Pilotage de l'interface par script (`--ui-script`) : sans fenêtre ni machine, pour l'automatisation et
//! les tests. Le script joue les mêmes appels que la fenêtre (`Ui::key`, `Ui::render`) sur les réglages
//! de la ligne de commande, du fichier et du profil, tels que `bare86` les aurait lus.
//!
//! Le script est une suite de mots séparés par des blancs :
//! - touches : `up down left right enter esc pgup pgdn home end bs del tab btab tabprev tabnext space`,
//!   ou un seul caractère (`a`, `q`, `3`) ;
//! - `text:abc` tape ces caractères (`_` donne une espace) ;
//! - `tab:Sound` choisit l'onglet de ce titre, `row:gus-base` la ligne de cette étiquette (`_` : espace) ;
//! - `dump` écrit la page en texte ; `png:FICHIER` l'écrit en image ;
//! - `expect:texte` et `reject:texte` échouent si la page contient (ou non) ce texte ;
//! - `win:LxH` règle la taille de fenêtre simulée (1400x900 par défaut), `speed:N` la vitesse de départ.
//!
//! Chaque `Action` rendue est écrite (`action: Speed(Some(100.0))`) et son effet reporté sur l'état, comme le
//! fait la fenêtre. `Quit` et `Relaunch` terminent le script ; la relance n'est jamais exécutée.

use crate::menu::{Action, State};
use crate::tui::{self, Key};
use crate::ui::{Context, Ui};

const DEFAULT_WIN: (f32, f32) = (1400.0, 900.0);

fn key_of(word: &str) -> Option<Key> {
    Some(match word {
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "enter" => Key::Enter,
        "esc" => Key::Esc,
        "pgup" => Key::PageUp,
        "pgdn" => Key::PageDown,
        "home" => Key::Home,
        "end" => Key::End,
        "bs" => Key::Backspace,
        "del" => Key::Delete,
        "tab" => Key::Tab,
        "btab" => Key::BackTab,
        "tabprev" => Key::TabPrev,
        "tabnext" => Key::TabNext,
        "space" => Key::Char(' '),
        w if w.chars().count() == 1 => Key::Char(w.chars().next()?),
        _ => return None,
    })
}

/// Reporte sur l'état ce que la fenêtre ferait d'une action ; `true` si le script doit s'arrêter.
fn effect(action: &Action, st: &mut State) -> bool {
    match action {
        Action::Speed(s) => st.speed = *s,
        Action::Fullscreen => st.fullscreen = !st.fullscreen,
        Action::Floppy(p) => st.floppy = Some(p.clone()),
        Action::Cd(p) => st.cd = p.clone(),
        Action::Quit | Action::Relaunch(_) => return true,
        Action::Record(Some(s)) => st.recording = Some(s.path.clone()),
        Action::Record(None) => st.recording = None,
        Action::None | Action::Close | Action::Screenshot => {}
    }
    false
}

/// Joue `script` ; le texte rendu (pages, actions) est écrit dans `out`.
pub fn play(script: &str, mut st: State, ctx: Context, out: &mut String) -> Result<(), String> {
    let mut ui = Ui::new(ctx);
    let mut win = DEFAULT_WIN;
    let cell = (8, 16);
    let page = |ui: &mut Ui, st: &State, win| ui.render(st, win, cell);
    for word in script.split_whitespace() {
        let fail = |out: &String, what: String| Err(format!("{what}\n{out}"));
        if let Some(rest) = word.strip_prefix("text:") {
            for c in rest.chars() {
                let c = if c == '_' { ' ' } else { c };
                let a = ui.key(Key::Char(c), &st);
                out.push_str(&show(&a));
                if effect(&a, &mut st) {
                    return Ok(());
                }
            }
        } else if let Some(title) = word.strip_prefix("tab:") {
            if !ui.select_tab(&title.replace('_', " "), &st) {
                return fail(out, format!("no tab named {title}"));
            }
        } else if let Some(label) = word.strip_prefix("row:") {
            if !ui.select_row(&label.replace('_', " "), &st) {
                return fail(out, format!("no row named {label} on this tab"));
            }
        } else if let Some(want) = word.strip_prefix("expect:").or_else(|| word.strip_prefix("reject:")) {
            let want = want.replace('_', " ");
            let has = page(&mut ui, &st, win).to_text().contains(&want);
            if has != word.starts_with("expect:") {
                out.push_str(&page(&mut ui, &st, win).to_text());
                return fail(out, format!("{} {want:?}", if has { "unexpected" } else { "missing" }));
            }
        } else if let Some(path) = word.strip_prefix("png:") {
            let (w, h, px) = tui::rasterize(&page(&mut ui, &st, win), &crate::font::Font::builtin());
            std::fs::write(path, crate::render::png(w, h, &px)).map_err(|e| format!("{path}: {e}"))?;
        } else if let Some(size) = word.strip_prefix("win:") {
            let parsed = size.split_once('x').and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?)));
            win = parsed.ok_or(format!("win:{size}: expected WIDTHxHEIGHT"))?;
        } else if let Some(n) = word.strip_prefix("speed:") {
            st.speed = Some(n.parse().map_err(|_| format!("speed:{n}: not a number"))?);
        } else if word == "dump" {
            out.push_str(&page(&mut ui, &st, win).to_text());
        } else if let Some(key) = key_of(word) {
            let a = ui.key(key, &st);
            out.push_str(&show(&a));
            if effect(&a, &mut st) {
                return Ok(());
            }
        } else {
            return Err(format!("unknown word in the script: {word}"));
        }
    }
    Ok(())
}

fn show(a: &Action) -> String {
    if *a == Action::None { String::new() } else { format!("action: {a:?}\n") }
}

/// Script donné en ligne, ou `@fichier`.
pub fn load(arg: &str) -> Result<String, String> {
    match arg.strip_prefix('@') {
        Some(path) => std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}")),
        None => Ok(arg.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn ctx(cli: &[&str]) -> Context {
        let cli: Vec<String> = cli.iter().map(|s| s.to_string()).collect();
        Context { settings: Settings::from_layers(&[], &[], &cli), cli, conf_path: "bare86.conf".into(), open_launch: false, note: None }
    }

    fn run(script: &str, cli: &[&str]) -> Result<String, String> {
        let mut out = String::new();
        play(script, State { menu_letter: 'M', ..State::default() }, ctx(cli), &mut out).map(|_| out)
    }

    #[test]
    fn a_script_drives_the_pages_and_reports_actions() {
        let out = run("speed:50 tab:Sound row:gus-base right right expect:◄_220_► a enter", &["--mips", "50", "GAME.EXE"]).unwrap();
        assert!(out.contains("action: Relaunch([\"--mips\", \"50\", \"--gus-base\", \"220\", \"GAME.EXE\"])"), "{out}");
    }

    #[test]
    fn actions_change_the_state_the_next_pages_show() {
        let out = run("tab:Machine speed:50 right dump", &[]).unwrap();
        assert!(out.contains("action: Speed(Some(100.0))") && out.contains("100 MIPS"), "{out}");
    }

    #[test]
    fn failed_expectations_and_bad_words_are_errors() {
        let e = run("expect:Nonexistent", &[]).unwrap_err();
        assert!(e.starts_with("missing \"Nonexistent\"") && e.contains("Floppy A:"), "{e}");
        assert!(run("reject:Floppy", &[]).unwrap_err().starts_with("unexpected"));
        assert!(run("tab:Nowhere", &[]).unwrap_err().contains("no tab named Nowhere"));
        assert!(run("row:nothing", &[]).unwrap_err().contains("no row named"));
        assert!(run("frobnicate", &[]).unwrap_err().contains("unknown word"));
    }

    #[test]
    fn quit_and_relaunch_end_the_script() {
        let out = run("q enter dump", &[]).unwrap();
        assert!(out.ends_with("action: Quit\n"), "{out}");
    }

    #[test]
    fn text_is_typed_and_png_written() {
        let png = std::env::temp_dir().join(format!("bare86-uidrive-{}.png", std::process::id()));
        let script = format!("tab:Machine row:set enter text:A=1 enter png:{}", png.display());
        run(&script, &[]).unwrap();
        assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
        std::fs::remove_file(&png).unwrap();
    }
}

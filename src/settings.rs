//! Réglages effectifs : la valeur de chaque option de la table (`options.rs`)
//! telle que Bare86 la voit, avec **l'étage** qui la donne (défaut, profil du
//! programme, `bare86.conf`, ligne de commande) et ce que l'interface y a
//! changé. De là :
//!
//! - les arguments d'une **relance** (`relaunch_args`) : la ligne de commande
//!   d'origine, avec les options modifiées en dernier (la ligne de commande
//!   l'emporte sur le fichier, qui l'emporte sur le profil) ;
//! - l'écriture dans `bare86.conf` (`write_conf`) sans toucher aux lignes que
//!   l'interface n'a pas modifiées.
//!
//! Un réglage venu du profil ou du fichier ne peut pas être « retiré » par la
//! ligne de commande (un drapeau sans contraire ne se contredit pas) : la
//! relance le signale, il faut d'abord l'enlever du fichier.

// Pas encore utilisé par l'interface (étapes 4 et 5 du plan) : seuls les tests le lisent.

use crate::config::Document;
use crate::options::{self, Kind, Opt, OPTIONS};

/// Étage qui a donné la valeur (le dernier qui l'a posée).
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub enum Source {
    Default,
    Profile,
    Conf,
    Cli,
    /// Modifiée dans l'interface, pas encore appliquée.
    Interface,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Val {
    /// Option absente : comportement par défaut.
    Default,
    /// Drapeau présent.
    On,
    /// Drapeau contraire présent (`--no-gus`).
    Off,
    /// Valeur(s) : une seule, sauf option répétable.
    Values(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct Item {
    pub val: Val,
    pub source: Source,
    /// Le profil ou le fichier a posé cette option (la ligne de commande ne peut pas la retirer).
    pub lower: bool,
    initial: Val,
}

impl Item {
    pub fn modified(&self) -> bool {
        self.val != self.initial
    }

    /// Première valeur d'une option à valeur (vide sinon) : chemin, nombre, choix.
    pub fn first(&self) -> String {
        match &self.val {
            Val::Values(v) => v.first().cloned().unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// Valeur à l'ouverture de l'interface (celle de la ligne de commande, du fichier ou du profil).
    pub fn initial(&self) -> &Val {
        &self.initial
    }
}

#[derive(Clone)]
pub struct Settings {
    items: Vec<Item>,
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

/// Index dans `OPTIONS` du réglage nommé (par son nom ou son contraire).
fn index(name: &str) -> Option<usize> {
    OPTIONS.iter().position(|o| o.name == name || o.off == Some(name))
}

impl Settings {
    pub fn new() -> Self {
        Self { items: OPTIONS.iter().map(|_| Item { val: Val::Default, source: Source::Default, lower: false, initial: Val::Default }).collect() }
    }

    /// Les étages dans l'ordre où Bare86 les lit : profil, fichier, ligne de commande
    /// (celle-ci sans le programme ni ses arguments, qui ne sont pas des options).
    pub fn from_layers(profile: &[String], conf: &[String], cli: &[String]) -> Self {
        let mut s = Self::new();
        s.apply(profile, Source::Profile);
        s.apply(conf, Source::Conf);
        s.apply(cli, Source::Cli);
        for it in &mut s.items {
            it.initial = it.val.clone();
        }
        s
    }

    fn apply(&mut self, args: &[String], source: Source) {
        let mut i = 0;
        while i < args.len() {
            let a = args[i].as_str();
            i += 1;
            if let Some(n) = index(a) {
                let opt = &OPTIONS[n];
                let it = &mut self.items[n];
                if opt.takes_value() {
                    let Some(v) = args.get(i) else { return };
                    i += 1;
                    match (&mut it.val, opt.repeat) {
                        (Val::Values(list), true) => list.push(v.clone()),
                        (val, _) => *val = Val::Values(vec![v.clone()]),
                    }
                } else {
                    it.val = if opt.off == Some(a) { Val::Off } else { Val::On };
                }
                it.source = source;
                it.lower |= source < Source::Cli;
            } else if crate::profiles::VALUE_OPTIONS.contains(&a) {
                // `--config`, `--back-to`, `--ui-script` : hors de la table, mais leur valeur n'est pas le programme.
                i += 1;
            } else if !a.starts_with('-') {
                // Le programme : la suite est à lui.
                return;
            }
        }
    }

    fn at(&self, name: &str) -> (&'static Opt, &Item) {
        let n = index(name).unwrap_or_else(|| panic!("{name}: not in the options table"));
        (&OPTIONS[n], &self.items[n])
    }

    pub fn get(&self, name: &str) -> &Item {
        self.at(name).1
    }

    /// Change un réglage (l'interface). Les valeurs sont contrôlées par `validate`.
    pub fn set(&mut self, name: &str, val: Val) {
        let n = index(name).unwrap_or_else(|| panic!("{name}: not in the options table"));
        let it = &mut self.items[n];
        it.source = if val == it.initial { it.source } else { Source::Interface };
        it.val = val;
    }

    #[cfg(test)]
    /// Retour au comportement par défaut.
    pub fn reset(&mut self, name: &str) {
        self.set(name, Val::Default);
    }

    /// Réglages changés depuis l'ouverture de l'interface.
    pub fn modified(&self) -> impl Iterator<Item = &'static Opt> + '_ {
        OPTIONS.iter().zip(&self.items).filter(|(_, it)| it.modified()).map(|(o, _)| o)
    }

    #[cfg(test)]
    /// Une relance est nécessaire pour appliquer (au moins un réglage « R » modifié).
    pub fn needs_restart(&self) -> bool {
        self.pending() > 0
    }

    /// Réglages « R » modifiés, pas encore appliqués.
    pub fn pending(&self) -> usize {
        self.modified().filter(|o| o.mode == options::Mode::Restart).count()
    }

    /// Réglages enregistrés dans le fichier : ils deviennent l'état de départ (plus rien n'est « modifié »).
    pub fn mark_saved(&mut self) {
        for it in &mut self.items {
            if it.modified() {
                it.initial = it.val.clone();
                it.source = Source::Conf;
            }
        }
    }

    /// Annule les modifications des réglages « R » (celles à chaud sont déjà appliquées : elles restent).
    pub fn revert_pending(&mut self) {
        for (o, it) in OPTIONS.iter().zip(&mut self.items) {
            if o.mode == options::Mode::Restart && it.modified() {
                it.val = it.initial.clone();
            }
        }
    }

    /// Arguments de relance : `cli` est la ligne de commande d'origine (sans le nom du programme
    /// Bare86). Les options modifiées sont retirées de la partie « options » puis remises en fin
    /// de celle-ci, avant le programme DOS et ses arguments. `Err` : réglages qu'une ligne de
    /// commande ne peut pas exprimer, avec la raison.
    pub fn relaunch_args(&self, cli: &[String]) -> Result<Vec<String>, Vec<String>> {
        let split = options_len(cli);
        let (head, tail) = cli.split_at(split);
        let changed: Vec<(&'static Opt, &Item)> = OPTIONS.iter().zip(&self.items).filter(|(_, it)| it.modified()).collect();
        let mut kept: Vec<String> = Vec::new();
        let mut i = 0;
        while i < head.len() {
            let a = &head[i];
            let hit = changed.iter().find(|(o, _)| o.name == a || o.off == Some(a.as_str()));
            i += 1;
            match hit {
                Some((o, _)) => i += usize::from(o.takes_value()),
                None => kept.push(a.clone()),
            }
        }
        let (mut add, mut refused) = (Vec::new(), Vec::new());
        for (o, it) in changed {
            match &it.val {
                Val::On => add.push(o.name.to_string()),
                Val::Off => add.push(o.off.expect("only a pair has Off").to_string()),
                Val::Values(v) if !(o.repeat && it.lower) => {
                    for x in v {
                        add.extend([o.name.to_string(), x.clone()]);
                    }
                }
                Val::Values(_) => refused.push(format!("{}: also set by the profile or bare86.conf; edit the file first", o.name)),
                Val::Default if it.lower => refused.push(format!("{}: set by the profile or bare86.conf; remove it there first", o.name)),
                Val::Default => {}
            }
        }
        if !refused.is_empty() {
            return Err(refused);
        }
        Ok(kept.into_iter().chain(add).chain(tail.iter().cloned()).collect())
    }

    /// Reporte dans `bare86.conf` les réglages modifiés, et eux seuls.
    pub fn write_conf(&self, doc: &mut Document) {
        for (o, it) in OPTIONS.iter().zip(&self.items).filter(|(_, it)| it.modified()) {
            let key = o.name.trim_start_matches("--");
            let off = o.off.map(|n| n.trim_start_matches("--"));
            if let Some(off) = off {
                doc.set(off, None);
            }
            match &it.val {
                Val::Default => {
                    doc.set(key, None);
                    if o.repeat {
                        doc.set_many(key, &[]);
                    }
                }
                Val::On => doc.set(key, Some("true")),
                Val::Off => {
                    doc.set(key, None);
                    doc.set(off.expect("only a pair has Off"), Some("true"));
                }
                Val::Values(v) if o.repeat => doc.set_many(key, v),
                Val::Values(v) => doc.set(key, v.first().map(String::as_str)),
            }
        }
    }
}

/// Nombre d'arguments de tête qui sont des options (avant le programme DOS).
fn options_len(cli: &[String]) -> usize {
    let mut i = 0;
    while i < cli.len() {
        let a = cli[i].as_str();
        if crate::profiles::VALUE_OPTIONS.contains(&a) {
            i += 2;
        } else if a.starts_with('-') {
            i += 1;
        } else {
            break;
        }
    }
    i.min(cli.len())
}

/// Contrôle une valeur saisie dans l'interface, avec le même critère que l'analyseur d'arguments.
pub fn validate(opt: &Opt, value: &str) -> Result<(), String> {
    match opt.kind {
        Kind::Flag => Ok(()),
        Kind::Choice(list) => list.contains(&value).then_some(()).ok_or_else(|| format!("one of: {}", list.join(", "))),
        Kind::Number { min, max } => match value.trim().parse::<f64>() {
            Ok(v) if (min..=max).contains(&v) => Ok(()),
            Ok(_) => Err(format!("between {min} and {max}")),
            Err(_) => Err("a number".into()),
        },
        Kind::Hex { min, max, step } => match u16::from_str_radix(value.trim_start_matches("0x"), 16) {
            Ok(v) if (min..=max).contains(&v) && v % step == 0 => Ok(()),
            _ => Err(format!("hexadecimal, {min:X} to {max:X} in steps of {step:X}")),
        },
        Kind::Path(_) => (!value.trim().is_empty()).then_some(()).ok_or_else(|| "a path".into()),
        Kind::Text => match opt.name {
            "--menu-key" => (value.len() == 1 && value.chars().all(|c| c.is_ascii_alphabetic())).then_some(()).ok_or_else(|| "one letter".into()),
            "--set" => value.split_once('=').filter(|(n, _)| !n.trim().is_empty()).map(|_| ()).ok_or_else(|| "NAME=VALUE".into()),
            "--net-fwd" => value.parse::<crate::net::Forward>().map(|_| ()),
            "--keys" => crate::keyboard::parse_script(value).map(|_| ()),
            _ => Ok(()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn value(s: &Settings, name: &str) -> Val {
        s.get(name).val.clone()
    }

    #[test]
    fn the_last_layer_wins_and_is_named() {
        let s = Settings::from_layers(&v(&["--mips", "50", "--vbe1"]), &v(&["--mips", "100", "--no-gus"]), &v(&["--gus", "--mem", "32"]));
        assert_eq!(value(&s, "--mips"), Val::Values(v(&["100"])));
        assert_eq!((s.get("--mips").source, s.get("--mips").lower), (Source::Conf, true));
        assert_eq!(value(&s, "--gus"), Val::On);
        assert_eq!((s.get("--gus").source, s.get("--gus").lower), (Source::Cli, true));
        assert_eq!((s.get("--mem").source, s.get("--mem").lower), (Source::Cli, false));
        assert_eq!(value(&s, "--vbe1"), Val::On);
        assert_eq!(value(&s, "--ems"), Val::Default);
        assert!(!s.needs_restart());
    }

    #[test]
    fn repeatable_options_accumulate_across_layers() {
        let s = Settings::from_layers(&v(&[]), &v(&["--fda", "a.img", "--set", "A=1"]), &v(&["--fda", "b.img", "--set", "B=2", "--fdb", "x", "--fdb", "y"]));
        assert_eq!(value(&s, "--fda"), Val::Values(v(&["a.img", "b.img"])));
        assert_eq!(value(&s, "--set"), Val::Values(v(&["A=1", "B=2"])));
        assert_eq!(value(&s, "--fdb"), Val::Values(v(&["y"])));
    }

    #[test]
    fn the_program_and_its_arguments_are_not_options() {
        let s = Settings::from_layers(&v(&[]), &v(&[]), &v(&["--config", "x.conf", "--mips", "9", "GAME.EXE", "--gus", "--mem", "1"]));
        assert_eq!(value(&s, "--mips"), Val::Values(v(&["9"])));
        assert_eq!(value(&s, "--gus"), Val::Default);
        assert_eq!(value(&s, "--mem"), Val::Default);
    }

    #[test]
    fn relaunch_puts_changes_last_before_the_program() {
        let cli = v(&["--mips", "200", "--fullscreen", "--sb", "pro2", "DEMO.EXE", "--mips", "/x"]);
        let mut s = Settings::from_layers(&v(&[]), &v(&[]), &cli);
        s.set("--mips", Val::Values(v(&["300"])));
        s.reset("--fullscreen");
        s.set("--gus", Val::On);
        assert!(s.needs_restart() || s.modified().count() == 3);
        let args = s.relaunch_args(&cli).unwrap();
        // « --mips /x » après le programme est à lui : intact.
        assert_eq!(args, v(&["--sb", "pro2", "--mips", "300", "--gus", "DEMO.EXE", "--mips", "/x"]));
        // Les nouveaux arguments redonnent les nouveaux réglages.
        let back = Settings::from_layers(&v(&[]), &v(&[]), &args);
        assert_eq!(value(&back, "--mips"), Val::Values(v(&["300"])));
        assert_eq!(value(&back, "--fullscreen"), Val::Default);
        assert_eq!(value(&back, "--gus"), Val::On);
    }

    #[test]
    fn a_pair_is_overridden_by_its_opposite() {
        // « --gus » du fichier : « --no-gus » sur la ligne de commande l'emporte.
        let mut s = Settings::from_layers(&v(&[]), &v(&["--gus"]), &v(&[]));
        s.set("--gus", Val::Off);
        assert_eq!(s.relaunch_args(&v(&["GAME.EXE"])).unwrap(), v(&["--no-gus", "GAME.EXE"]));
        assert_eq!(s.get("--gus").source, Source::Interface);
    }

    #[test]
    fn a_setting_from_the_file_cannot_be_removed_from_the_command_line() {
        let mut s = Settings::from_layers(&v(&["--vbe1"]), &v(&["--fullscreen", "--fda", "a.img"]), &v(&[]));
        s.reset("--vbe1");
        s.reset("--fullscreen");
        s.set("--fda", Val::Values(v(&["z.img"])));
        let Err(why) = s.relaunch_args(&v(&["GAME.EXE"])) else { panic!("expected a refusal") };
        assert_eq!(why.len(), 3, "{why:?}");
        assert!(why.iter().all(|w| w.contains("profile or bare86.conf")), "{why:?}");
        // Sans cet étage, c'est exprimable : retiré de la ligne de commande.
        let cli = v(&["--fullscreen", "GAME.EXE"]);
        let mut s = Settings::from_layers(&v(&[]), &v(&[]), &cli);
        s.reset("--fullscreen");
        assert_eq!(s.relaunch_args(&cli).unwrap(), v(&["GAME.EXE"]));
    }

    #[test]
    fn unchanged_settings_leave_the_command_line_alone() {
        let cli = v(&["--mips", "200", "--config", "c.conf", "GAME.EXE"]);
        let mut s = Settings::from_layers(&v(&[]), &v(&[]), &cli);
        s.set("--mips", Val::Values(v(&["200"])));
        assert_eq!(s.modified().count(), 0);
        assert_eq!(s.relaunch_args(&cli).unwrap(), cli);
    }

    #[test]
    fn conf_gets_only_the_modified_options() {
        let mut doc = Document::parse("# Doom\nmips = 50 ; rapide\nvbe1 = true\nfda = a.img\nfda = b.img\ngus = true\n");
        let mut s = Settings::from_layers(&v(&[]), &v(&["--mips", "50", "--vbe1", "--fda", "a.img", "--fda", "b.img", "--gus"]), &v(&[]));
        s.set("--mips", Val::Values(v(&["100"])));
        s.reset("--vbe1");
        s.set("--fda", Val::Values(v(&["c.img"])));
        s.set("--gus", Val::Off);
        s.set("--jit", Val::Off);
        s.set("--set", Val::Values(v(&["A=1", "B=2"])));
        s.write_conf(&mut doc);
        assert_eq!(doc.text(), "# Doom\nmips = 100\nfda = c.img\nno-jit = true\nset = A=1\nset = B=2\nno-gus = true\n");
        // Relu par l'analyseur ordinaire.
        let c = crate::config::parse(&doc.text(), std::path::Path::new("/j")).unwrap();
        let back = Settings::from_layers(&v(&[]), &c.options, &v(&[]));
        assert_eq!(value(&back, "--mips"), Val::Values(v(&["100"])));
        assert_eq!(value(&back, "--vbe1"), Val::Default);
        assert_eq!(value(&back, "--gus"), Val::Off);
        assert_eq!(value(&back, "--jit"), Val::Off);
        assert_eq!(value(&back, "--set"), Val::Values(v(&["A=1", "B=2"])));
    }

    #[test]
    fn validation_matches_the_parser() {
        let ok = |n: &str, x: &str| validate(options::find(n).unwrap(), x);
        assert!(ok("--sb", "pro2").is_ok() && ok("--sb", "sb16").is_err());
        assert!(ok("--mem", "64").is_ok() && ok("--mem", "1").is_err() && ok("--mem", "abc").is_err());
        assert!(ok("--ems", "32").is_ok() && ok("--ems", "33").is_err());
        assert!(ok("--gus-base", "220").is_ok() && ok("--gus-base", "225").is_err() && ok("--gus-base", "100").is_err());
        assert!(ok("--menu-key", "k").is_ok() && ok("--menu-key", "kk").is_err() && ok("--menu-key", "1").is_err());
        assert!(ok("--set", "A=B").is_ok() && ok("--set", "AB").is_err());
        assert!(ok("--net-fwd", "tcp:8080:80").is_ok() && ok("--net-fwd", "x").is_err());
        assert!(ok("--keys", "{enter}").is_ok());
        assert!(ok("--hda", "").is_err());
    }
}

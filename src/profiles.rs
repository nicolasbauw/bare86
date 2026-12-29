// SPDX-License-Identifier: GPL-3.0-or-later
//! Profils de programmes reconnus à l'empreinte de leur exécutable : les réglages avec lesquels une démo a été
//! essayée (vitesse, carte son, DirectDraw…) s'appliquent quand on la lance directement, sans option.
//!
//! Deux sources : la base livrée avec Bare86 (`data/profiles.txt`, produite par `tools/make-profiles.py`) et un
//! fichier local facultatif, `profiles.txt` du répertoire de données (`~/.local/share/bare86`), qui l'emporte.
//! Une ligne par exécutable :
//!
//! ```text
//! TAILLE EMPREINTE OPTIONS… [| COMMANDE] # NOM
//! ```
//!
//! `EMPREINTE` : les 16 premiers chiffres hexadécimaux du SHA-256 du fichier ; `OPTIONS` : comme sur la ligne de
//! commande ; `COMMANDE` (après `|`) : ce qu'il faut lancer à la place, dans le répertoire de l'exécutable, quand on
//! ne lui donne aucun argument (extendeur : `DOS4GW.EXE MOVIE.EXE`, fichier de commandes, paramètres). Les options du
//! profil passent avant celles de `bare86.conf` et de la ligne de commande, qui l'emportent donc.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const BUILTIN: &str = include_str!("../data/profiles.txt");

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub name: String,
    pub options: Vec<String>,
    /// Commande lancée à la place du programme (sans argument donné) : mots, le premier étant le programme.
    pub run: Option<Vec<String>>,
}

/// Mots d'une ligne : séparés par des blancs, une chaîne entre guillemets doubles fait un seul mot.
fn words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut quoted, mut any) = (false, false);
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                cur.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(cur);
    }
    out
}

/// Ligne de la base : (taille, empreinte, profil) ; `None` pour une ligne vide ou un commentaire.
fn parse_line(line: &str) -> Option<(u64, String, Profile)> {
    let (body, name) = match line.split_once('#') {
        Some((b, n)) => (b, n.trim()),
        None => (line, ""),
    };
    let (opts, run) = match body.split_once('|') {
        Some((o, r)) => (o, Some(words(r)).filter(|w| !w.is_empty())),
        None => (body, None),
    };
    let mut w = words(opts).into_iter();
    let size = w.next()?.parse().ok()?;
    let hash = w.next()?.to_ascii_lowercase();
    Some((size, hash, Profile { name: name.to_string(), options: w.collect(), run }))
}

/// Empreinte d'un fichier telle que la base l'écrit.
pub fn fingerprint(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))[..16].to_string()
}

/// Profil de `program` dans `text` (une base) : la taille d'abord, l'empreinte seulement si elle correspond.
fn find_in(text: &str, size: u64, hash: &mut dyn FnMut() -> Option<String>) -> Option<Profile> {
    let mut known: Option<Option<String>> = None;
    for line in text.lines() {
        let Some((s, h, p)) = parse_line(line) else { continue };
        if s != size {
            continue;
        }
        if known.get_or_insert_with(&mut *hash).as_deref() == Some(h.as_str()) {
            return Some(p);
        }
    }
    None
}

fn local_file() -> Option<PathBuf> {
    crate::runtime::data_dir().map(|d| d.join("profiles.txt"))
}

/// Profil de l'exécutable `program`, s'il est connu (fichier local d'abord, puis base intégrée).
pub fn lookup(program: &Path) -> Option<Profile> {
    let size = std::fs::metadata(program).ok()?.len();
    let mut cached: Option<Option<String>> = None;
    let mut hash = || cached.get_or_insert_with(|| std::fs::read(program).ok().map(|d| fingerprint(&d))).clone();
    let local = local_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    find_in(&local, size, &mut hash).or_else(|| find_in(BUILTIN, size, &mut hash))
}

/// Options de la ligne de commande qui prennent une valeur (le mot suivant) : de quoi trouver le programme avant
/// d'analyser les options. Tenu à jour avec l'aide (`USAGE`) : un test le vérifie.
pub const VALUE_OPTIONS: &[&str] = &[
    "--config", "--mount", "--fda", "--fdb", "--hda", "--cdrom", "--net-fwd", "--sb", "--opl", "--midi", "--midi-bank",
    "--midi-out", "--set", "--ddraw", "--mips", "--mem", "--vram", "--ems", "--dos-version", "--loadfix", "--tsc", "--key-hold", "--shot", "--shot-every", "--wav", "--video", "--video-profile", "--video-fps", "--video-scale", "--video-encoder", "--limit", "--ui-script", "--launch-dir", "--back-to", "--launch-note",
    "--menu-key", "--font", "--keyboard", "--keys", "--gus-base", "--truecolor",
];

/// Programme nommé par une suite d'arguments (fichier, options, ligne de commande), et s'il a des arguments.
pub fn program_in(args: &[String]) -> Option<(String, bool)> {
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if VALUE_OPTIONS.contains(&a.as_str()) {
            i += 2;
        } else if a.starts_with("--") || a == "-h" {
            i += 1;
        } else {
            return Some((a.clone(), i + 1 < args.len()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_with_command_and_name() {
        let (size, hash, p) = parse_line("258048 0123456789ABCDEF --mips 200 --gus | DOS4GW.EXE \"MY DEMO.EXE\" -x # Demo (Party 98)").unwrap();
        assert_eq!((size, hash.as_str()), (258048, "0123456789abcdef"));
        assert_eq!(p.options, ["--mips", "200", "--gus"]);
        assert_eq!(p.run.unwrap(), ["DOS4GW.EXE", "MY DEMO.EXE", "-x"]);
        assert_eq!(p.name, "Demo (Party 98)");
        assert!(parse_line("# commentaire").is_none());
        assert!(parse_line("   ").is_none());
    }

    #[test]
    fn hash_only_when_the_size_matches() {
        let base = "10 aaaaaaaaaaaaaaaa --mips 60 # A\n20 bbbbbbbbbbbbbbbb --ems 0 # B\n";
        let mut calls = 0;
        let found = find_in(base, 20, &mut || {
            calls += 1;
            Some("bbbbbbbbbbbbbbbb".into())
        });
        assert_eq!(found.unwrap().options, ["--ems", "0"]);
        assert_eq!(calls, 1);
        let mut never = || -> Option<String> { panic!("no hash for an unknown size") };
        assert!(find_in(base, 30, &mut never).is_none());
    }

    #[test]
    fn program_found_after_options_with_values() {
        let a: Vec<String> = ["--mips", "100", "--gus", "--keys", "{enter}", "DEMO.EXE", "/s"].map(String::from).into();
        assert_eq!(program_in(&a), Some(("DEMO.EXE".into(), true)));
        let b: Vec<String> = ["--window", "--set", "A=B"].map(String::from).into();
        assert_eq!(program_in(&b), None);
    }

    #[test]
    fn builtin_base_parses() {
        for line in BUILTIN.lines() {
            let t = line.trim();
            assert!(t.is_empty() || t.starts_with('#') || parse_line(t).is_some(), "{line}");
        }
    }
}

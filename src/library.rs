// SPDX-License-Identifier: GPL-3.0-or-later
//! Bibliothèque de l'onglet Launch : ce qu'un dossier offre à lancer. Trois sortes d'entrées :
//!
//! - un **jeu** : un sous-dossier qui a un `bare86.conf` (son profil, chemins relatifs à ce dossier) ;
//! - une **archive** `.zip` (une démo téléchargée, par exemple) : décompressée une fois dans le cache, puis le
//!   programme à lancer est choisi parmi ses exécutables, de préférence ceux que la base de profils reconnaît ;
//! - un **dossier** de démo déjà décompressée (sans profil) : le programme à lancer y est choisi comme dans une archive ;
//! - un **programme** (`.EXE`, `.COM`, `.BAT`) posé dans le dossier.
//!
//! Lancer une entrée, c'est donner à `bare86` les arguments de `Plan` : le profil du jeu (`--config`), ou le
//! programme, dont les réglages viennent alors de la base de profils (empreinte) et du `bare86.conf` voisin.
//! Sans fenêtre ni SDL : l'onglet et les tests l'utilisent tels quels.

use std::path::{Path, PathBuf};

pub const PROFILE: &str = "bare86.conf";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Game,
    Archive,
    Folder,
    Program,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Nom affiché : dossier du jeu, ou nom du fichier.
    pub name: String,
    /// `bare86.conf` d'un jeu, archive, ou programme.
    pub path: PathBuf,
    pub kind: Kind,
}

impl Entry {
    /// Ligne de liste : nom, genre, et de quoi reconnaître d'un coup d'œil.
    pub fn line(&self, width: usize) -> String {
        let what = match self.kind {
            Kind::Game => "game",
            Kind::Archive => "archive",
            Kind::Folder => "folder",
            Kind::Program => "program",
        };
        let name_w = width.saturating_sub(10).max(8);
        let mut name: String = self.name.chars().take(name_w).collect();
        if self.name.chars().count() > name_w {
            name.pop();
            name.push('~');
        }
        format!("{name:<name_w$} {what:>8}")
    }
}

fn is_program(name: &str) -> bool {
    matches!(ext(name).as_str(), "exe" | "com" | "bat")
}

fn ext(name: &str) -> String {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Le dossier contient un programme (sous-dossiers compris, jusqu'à 4 niveaux) : de quoi le proposer.
fn has_program(dir: &Path, depth: usize) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    rd.filter_map(|e| e.ok()).any(|e| {
        let p = e.path();
        if p.is_dir() { depth < 4 && has_program(&p, depth + 1) } else { is_program(&e.file_name().to_string_lossy()) }
    })
}

/// Ce que le dossier offre : jeux, archives et programmes, triés par nom (sans tenir compte de la casse).
pub fn scan(root: &Path) -> Vec<Entry> {
    let Ok(rd) = std::fs::read_dir(root) else { return Vec::new() };
    let mut v: Vec<Entry> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let path = e.path();
            let name = path.file_name()?.to_string_lossy().into_owned();
            if name.starts_with('.') {
                return None;
            }
            if path.is_dir() {
                let conf = path.join(PROFILE);
                if conf.is_file() {
                    return Some(Entry { name, path: conf, kind: Kind::Game });
                }
                return has_program(&path, 0).then_some(Entry { name, path, kind: Kind::Folder });
            }
            match ext(&name).as_str() {
                "zip" => Some(Entry { name, path, kind: Kind::Archive }),
                _ if is_program(&name) => Some(Entry { name, path, kind: Kind::Program }),
                _ => None,
            }
        })
        .collect();
    v.sort_by_key(|e| e.name.to_lowercase());
    v
}

/// Un programme parmi plusieurs possibles : libellé et arguments pour `bare86`.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub label: String,
    pub args: Vec<String>,
}

/// Comment lancer une entrée.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    Run(Vec<String>),
    /// Plusieurs programmes se valent : à l'utilisateur de choisir.
    Pick(Vec<Candidate>),
}

fn run_args(program: &Path) -> Vec<String> {
    vec!["--window".into(), program.to_string_lossy().into_owned()]
}

/// Programmes d'un dossier décompressé (sous-dossiers compris, jusqu'à 4 niveaux), chemins relatifs, triés.
fn programs_in(dir: &Path) -> Vec<PathBuf> {
    fn walk(base: &Path, dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() && depth < 4 {
                walk(base, &p, depth + 1, out);
            } else if is_program(&e.file_name().to_string_lossy()) {
                out.extend(p.strip_prefix(base).ok().map(Path::to_path_buf));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, 0, &mut out);
    out.sort_by_key(|p| (p.components().count(), p.to_string_lossy().to_lowercase()));
    out
}

/// Outils d'installation, extendeurs et lisez-moi : jamais la démo elle-même.
fn is_helper(path: &Path) -> bool {
    let name = path.file_stem().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    ["setup", "install", "config", "uninst", "pkunzip", "pkzip", "cwsdpmi", "dos4gw", "dos32a", "pmodew", "hdpmi", "readme", "vesa", "univbe", "sbsetup"]
        .iter()
        .any(|h| name.starts_with(h))
}

/// Le programme d'une démo décompressée : ceux que la base de profils reconnaît d'abord, puis les exécutables
/// qui ne sont pas des outils ; un seul candidat, ou plusieurs à départager.
pub fn choose(dir: &Path, programs: &[PathBuf], known: &dyn Fn(&Path) -> bool) -> Result<Plan, String> {
    let at = |p: &Path| dir.join(p);
    let mut pool: Vec<&PathBuf> = programs.iter().filter(|p| known(&at(p))).collect();
    if pool.is_empty() {
        pool = programs.iter().filter(|p| !is_helper(p)).collect();
    }
    if pool.is_empty() {
        pool = programs.iter().collect();
    }
    // À profondeur égale (la plus faible), s'il n'en reste qu'un, c'est lui.
    let best = pool.iter().map(|p| p.components().count()).min().ok_or("no program (.EXE, .COM, .BAT) in the archive")?;
    let shallow: Vec<&PathBuf> = pool.iter().copied().filter(|p| p.components().count() == best).collect();
    match shallow.as_slice() {
        [one] => Ok(Plan::Run(run_args(&at(one)))),
        _ => Ok(Plan::Pick(pool.iter().map(|p| Candidate { label: p.to_string_lossy().into_owned(), args: run_args(&at(p)) }).collect())),
    }
}

/// Dossier de cache des archives décompressées.
pub fn cache_dir() -> PathBuf {
    match std::env::var_os("XDG_CACHE_HOME").filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d).join("bare86/archives"),
        None => std::env::var_os("HOME").map_or_else(|| std::env::temp_dir().join("bare86-archives"), |h| PathBuf::from(h).join(".cache/bare86/archives")),
    }
}

/// Décompresse l'archive dans le cache (une seule fois : le dossier porte l'empreinte du fichier) ; rend le dossier.
pub fn extract(zip: &Path, cache: &Path) -> Result<PathBuf, String> {
    let data = std::fs::read(zip).map_err(|e| format!("{}: {e}", zip.display()))?;
    let stem: String = zip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    let dir = cache.join(format!("{stem}-{}", &crate::profiles::fingerprint(&data)[..10]));
    let done = dir.join(".bare86-extracted");
    if done.is_file() {
        return Ok(dir);
    }
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let result = match crate::runtime::unzip(&data) {
        Ok(files) => files.into_iter().try_for_each(|(rel, bytes)| {
            let to = dir.join(&rel);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            std::fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))
        }),
        // Méthode ancienne (implode, shrink…) : un outil du système, s'il y en a un.
        Err(e) if e.contains("unsupported method") => external_unzip(zip, &dir).map_err(|x| format!("{e}; {x}")),
        Err(e) => Err(e),
    };
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(e);
    }
    std::fs::write(&done, b"").map_err(|e| format!("{}: {e}", done.display()))?;
    Ok(dir)
}

fn external_unzip(zip: &Path, dir: &Path) -> Result<(), String> {
    let attempts: [(&str, Vec<String>); 3] = [
        ("unzip", vec!["-qq".into(), "-o".into(), zip.to_string_lossy().into_owned(), "-d".into(), dir.to_string_lossy().into_owned()]),
        ("7z", vec!["x".into(), "-y".into(), format!("-o{}", dir.display()), zip.to_string_lossy().into_owned()]),
        ("bsdtar", vec!["-xf".into(), zip.to_string_lossy().into_owned(), "-C".into(), dir.to_string_lossy().into_owned()]),
    ];
    for (tool, args) in attempts {
        if std::process::Command::new(tool).args(&args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success()) {
            return Ok(());
        }
    }
    Err("no unzip, 7z or bsdtar to read this old archive".into())
}

/// Comment lancer une entrée ; une archive est décompressée au passage.
pub fn plan(entry: &Entry, cache: &Path) -> Result<Plan, String> {
    match entry.kind {
        Kind::Game => Ok(Plan::Run(vec!["--config".into(), entry.path.to_string_lossy().into_owned(), "--window".into()])),
        Kind::Program => Ok(Plan::Run(run_args(&entry.path))),
        Kind::Archive => {
            let dir = extract(&entry.path, cache)?;
            let programs = programs_in(&dir);
            choose(&dir, &programs, &|p| crate::profiles::lookup(p).is_some())
        }
        Kind::Folder => choose(&entry.path, &programs_in(&entry.path), &|p| crate::profiles::lookup(p).is_some()),
    }
}

/// Archive zip à fichiers stockés (pour les tests).
#[cfg(test)]
pub(crate) fn tests_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let (mut zip, mut central) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let local = zip.len() as u32;
        zip.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        zip.extend_from_slice(&[0; 4]);
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&[0; 8]);
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&[0; 2]);
        zip.extend_from_slice(name.as_bytes());
        zip.extend_from_slice(data);
        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&[0; 6]);
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&[0; 8]);
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&local.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd = zip.len() as u32;
    zip.extend_from_slice(&central);
    zip.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    zip.extend_from_slice(&[0; 6]);
    zip.extend_from_slice(&(files.len() as u16).to_le_bytes());
    zip.extend_from_slice(&(central.len() as u32).to_le_bytes());
    zip.extend_from_slice(&cd.to_le_bytes());
    zip.extend_from_slice(&[0; 2]);
    zip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bare86-lib-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn scan_lists_games_archives_and_programs() {
        let root = temp("scan");
        std::fs::create_dir_all(root.join("Doom")).unwrap();
        std::fs::write(root.join("Doom/bare86.conf"), "program = DOOM.EXE\n").unwrap();
        std::fs::create_dir_all(root.join("empty")).unwrap();
        std::fs::create_dir_all(root.join("Smegma/data")).unwrap();
        std::fs::write(root.join("Smegma/SMEGMA.EXE"), b"MZ").unwrap();
        std::fs::write(root.join("Smegma/data/x.dat"), b"x").unwrap();
        std::fs::create_dir_all(root.join("docs_only")).unwrap();
        std::fs::write(root.join("docs_only/readme.txt"), b"x").unwrap();
        std::fs::create_dir_all(root.join(".hidden")).unwrap();
        std::fs::write(root.join(".hidden/bare86.conf"), "").unwrap();
        for f in ["b_demo.ZIP", "a.exe", "notes.txt", "c.tar"] {
            std::fs::write(root.join(f), b"x").unwrap();
        }
        let got: Vec<(String, Kind)> = scan(&root).into_iter().map(|e| (e.name, e.kind)).collect();
        assert_eq!(got, vec![("a.exe".into(), Kind::Program), ("b_demo.ZIP".into(), Kind::Archive), ("Doom".into(), Kind::Game), ("Smegma".into(), Kind::Folder)]);
        assert!(scan(&root)[2].line(40).contains("game") && scan(&root)[3].line(40).contains("folder") && scan(&root)[1].line(40).starts_with("b_demo.ZIP"));
        // Un dossier de démo décompressée se lance comme une archive.
        let Plan::Run(args) = plan(&scan(&root)[3], Path::new("/nope")).unwrap() else { panic!("one program expected") };
        assert!(args[1].ends_with("Smegma/SMEGMA.EXE"), "{args:?}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn game_and_program_plans() {
        let e = Entry { name: "Doom".into(), path: "/g/Doom/bare86.conf".into(), kind: Kind::Game };
        assert_eq!(plan(&e, Path::new("/nope")).unwrap(), Plan::Run(vec!["--config".into(), "/g/Doom/bare86.conf".into(), "--window".into()]));
        let e = Entry { name: "a.exe".into(), path: "/g/a.exe".into(), kind: Kind::Program };
        assert_eq!(plan(&e, Path::new("/nope")).unwrap(), Plan::Run(vec!["--window".into(), "/g/a.exe".into()]));
    }

    #[test]
    fn an_archive_is_extracted_once_and_its_demo_found() {
        let (root, cache) = (temp("arc"), temp("cache"));
        let zip = tests_zip(&[("DEMO/DEMO.EXE", b"MZ demo"), ("DEMO/SETUP.EXE", b"MZ setup"), ("README.TXT", b"hi")]);
        std::fs::write(root.join("cool.zip"), &zip).unwrap();
        let entry = scan(&root).remove(0);
        let Plan::Run(args) = plan(&entry, &cache).unwrap() else { panic!("one demo expected") };
        assert_eq!(args[0], "--window");
        assert!(args[1].ends_with("DEMO/DEMO.EXE") && args[1].starts_with(cache.to_str().unwrap()), "{args:?}");
        assert_eq!(std::fs::read(&args[1]).unwrap(), b"MZ demo");
        // Deuxième lancement : rien n'est décompressé de nouveau.
        std::fs::write(&args[1], b"changed").unwrap();
        plan(&entry, &cache).unwrap();
        assert_eq!(std::fs::read(&args[1]).unwrap(), b"changed");
        std::fs::remove_dir_all(&root).unwrap();
        std::fs::remove_dir_all(&cache).unwrap();
    }

    #[test]
    fn choosing_among_several_programs() {
        let dir = Path::new("/x");
        let p = |s: &str| PathBuf::from(s);
        let none = |_: &Path| false;
        // Les outils sont écartés ; un seul reste.
        let r = choose(dir, &[p("go.exe"), p("setup.exe"), p("dos4gw.exe")], &none).unwrap();
        assert_eq!(r, Plan::Run(vec!["--window".into(), "/x/go.exe".into()]));
        // Deux candidats à profondeur égale : à choisir.
        let Plan::Pick(c) = choose(dir, &[p("a.exe"), p("b.com")], &none).unwrap() else { panic!() };
        assert_eq!(c.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(), ["a.exe", "b.com"]);
        // La base de profils tranche.
        let known = |q: &Path| q.ends_with("b.com");
        assert_eq!(choose(dir, &[p("a.exe"), p("b.com")], &known).unwrap(), Plan::Run(vec!["--window".into(), "/x/b.com".into()]));
        // Un programme moins profond passe devant ; seuls des outils : on les prend quand même.
        assert_eq!(choose(dir, &[p("sub/deep.exe"), p("top.exe")], &none).unwrap(), Plan::Run(vec!["--window".into(), "/x/top.exe".into()]));
        assert!(matches!(choose(dir, &[p("setup.exe")], &none).unwrap(), Plan::Run(_)));
        assert!(choose(dir, &[], &none).unwrap_err().contains("no program"));
    }

    #[test]
    fn unsafe_paths_and_missing_archives_are_errors() {
        let (root, cache) = (temp("bad"), temp("badcache"));
        std::fs::write(root.join("evil.zip"), tests_zip(&[("../x.exe", b"MZ")])).unwrap();
        let e = Entry { name: "evil.zip".into(), path: root.join("evil.zip"), kind: Kind::Archive };
        assert!(plan(&e, &cache).unwrap_err().contains("unsafe path"));
        assert!(!root.join("x.exe").exists());
        let e = Entry { name: "gone.zip".into(), path: root.join("gone.zip"), kind: Kind::Archive };
        assert!(plan(&e, &cache).is_err());
        std::fs::remove_dir_all(&root).unwrap();
        std::fs::remove_dir_all(&cache).unwrap();
    }
}

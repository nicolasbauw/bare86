// SPDX-License-Identifier: GPL-3.0-or-later
//! Programmes Win32 sous le DOS intégré, par HX DOS Extender (Japheth,
//! freeware) : un exécutable PE est lancé par le chargeur PE de HX,
//! `DPMILD32.EXE`, comme le ferait son TSR `HXLDR32` (que notre shell ne
//! déclenche pas : il lance les programmes côté hôte, sans INT 21h AH=4Bh).
//! Les PE dont le stub charge déjà HX (outil PESTUB) passent aussi par là :
//! leur stub ferait de même, mais sans pouvoir compléter le PATH. Un PE à
//! stub inconnu (programme DOS à extendeur intégré, WDOSX) tourne tel quel.

/// Répertoires de HX essayés après ceux du PATH : celui du jeu, puis celui
/// que Bare86 installe et monte en Z: (`runtime::hx_dir`).
const DEFAULT_DIRS: [&[u8]; 2] = [b"C:\\HX\\BIN", b"Z:\\BIN"];
/// Lecteur où Bare86 monte son HX.
pub const HX_DRIVE: u8 = 25;
const LOADER: &[u8] = b"DPMILD32.EXE";

/// DirectDraw servie aux programmes Win32 par le HX de Bare86 : celle de HX (2D, par défaut) ou celle de wine9x
/// (`WINEDD.DLL`), la seule qui donne Direct3D 1 à 7 (`QueryInterface(IID_IDirect3D…)` sur l'objet DirectDraw) mais
/// qui dégrade des démos DirectDraw en 2D. `--ddraw auto` (défaut) : wine9x si l'exécutable contient l'identifiant
/// d'une interface Direct3D 1 à 7 ; `hx` et `wine` forcent le choix (exécutables compressés). Direct3D 8 et 9
/// (`d3d8.dll`, `d3d9.dll`) viennent toujours de wine9x : HX n'en a pas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ddraw {
    Auto,
    Hx,
    Wine,
}

static DDRAW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Choix de `--ddraw`.
pub fn set_ddraw(d: Ddraw) {
    DDRAW.store(d as u8, std::sync::atomic::Ordering::Relaxed);
}

/// IID_IDirect3D, IID_IDirect3D2, IID_IDirect3D3, IID_IDirect3D7 (GUID tels qu'en mémoire).
const D3D_IIDS: [[u8; 16]; 4] = [
    [0x80, 0x00, 0xBA, 0x3B, 0x21, 0x24, 0xCF, 0x11, 0xA3, 0x1A, 0x00, 0xAA, 0x00, 0xB9, 0x33, 0x56],
    [0xC1, 0x1E, 0xAE, 0x6A, 0x2A, 0x66, 0xD0, 0x11, 0x88, 0x9D, 0x00, 0xAA, 0x00, 0xBB, 0xB7, 0x6A],
    [0x40, 0x32, 0x22, 0xBB, 0x2B, 0xE7, 0xD0, 0x11, 0xA9, 0xB4, 0x00, 0xAA, 0x00, 0xC0, 0x99, 0x3E],
    [0x77, 0x9E, 0x04, 0xF5, 0x61, 0x48, 0xD2, 0x11, 0xA4, 0x07, 0x00, 0xA0, 0xC9, 0x06, 0x29, 0xA8],
];

/// Le programme veut-il la DirectDraw de wine9x ?
///
/// `auto` : identifiant d'une interface Direct3D 1 à 7 dans l'exécutable, ou empreinte de l'exécutable dans le cache
/// des programmes qui ont demandé Direct3D à la DirectDraw de HX (exécutables compressés : voir `d3d_refused`).
pub fn wants_wine_ddraw(image: &[u8]) -> bool {
    match DDRAW.load(std::sync::atomic::Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let hash = image_hash(image);
            let wine = D3D_IIDS.iter().any(|iid| image.windows(16).any(|w| w == iid)) || d3d_cache().contains(&hash);
            *HX_DDRAW_PROGRAM.lock().unwrap() = (!wine).then_some(hash);
            wine
        }
    }
}

/// Port des avis du runtime Win32 de Bare86 (DirectDraw du fork de HX) : `out 0E4h, al`, AL = avis.
pub const NOTICE_PORT: u16 = 0xE4;
/// Avis : `QueryInterface` de la DirectDraw de HX a refusé l'interface dont ESI donne l'identifiant (16 octets).
pub const NOTICE_INTERFACE_REFUSED: u8 = 1;

/// Empreinte du dernier programme Win32 lancé avec la DirectDraw de HX en mode `auto`.
static HX_DDRAW_PROGRAM: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn image_hash(image: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(image))
}

/// Cache : `$XDG_DATA_HOME/bare86/ddraw-wine.txt`, une empreinte SHA-256 par ligne.
fn d3d_cache_path() -> Option<std::path::PathBuf> {
    crate::runtime::data_dir().map(|d| d.join("ddraw-wine.txt"))
}

fn d3d_cache() -> Vec<String> {
    d3d_cache_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| t.lines().map(|l| l.split_whitespace().next().unwrap_or("").to_string()).collect())
        .unwrap_or_default()
}

/// La DirectDraw de HX a refusé l'interface `iid` : si c'est Direct3D 1 à 7 et que le programme a été lancé en mode
/// `auto` avec elle, son empreinte entre dans le cache et la réponse est vraie (relancer avec celle de wine9x).
pub fn d3d_refused(iid: &[u8; 16]) -> bool {
    if !D3D_IIDS.contains(iid) || std::env::var_os(RESTARTED_ENV).is_some() {
        return false;
    }
    let Some(hash) = HX_DDRAW_PROGRAM.lock().unwrap().take() else { return false };
    if let Some(path) = d3d_cache_path() {
        use std::io::Write;
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{hash}");
        }
    }
    eprintln!("[win32] Direct3D asked of HX's DirectDraw: restarting with wine9x's (remembered for this program)");
    true
}

/// Variable d'environnement posée sur la relance : pas de seconde relance.
pub const RESTARTED_ENV: &str = "BARE86_DDRAW_RESTARTED";

/// Chargeur à lancer à la place du programme.
pub struct Loader {
    pub image: Vec<u8>,
    /// Chemin DOS de DPMILD32.EXE.
    pub path: Vec<u8>,
    /// Ligne de commande : le programme, puis ses arguments.
    pub tail: Vec<u8>,
    /// Répertoire de HX (ses DLL), à mettre dans le PATH du programme.
    pub dir: Vec<u8>,
}

/// Stubs des PE pour Windows : Microsoft, Borland, HX (PESTUB).
const WINDOWS_STUBS: [&[u8]; 3] = [b"cannot be run in DOS mode", b"must be run under Win32", b"DPMILD32"];

/// `SizeOfImage` du PE (octets), 0 s'il manque. HX charge toute l'image en mémoire, BSS compris.
pub fn image_size(image: &[u8]) -> usize {
    let dword = |at: usize| image.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let Some(pe) = dword(0x3C) else { return 0 };
    if image.get(pe..pe + 4) != Some(b"PE\0\0") {
        return 0;
    }
    dword(pe + 24 + 56).unwrap_or(0)
}

/// Exécutable PE pour Windows, au stub connu.
pub fn is_win32(image: &[u8]) -> bool {
    let word = |at: usize| image.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let dword = |at: usize| image.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if !image.starts_with(b"MZ") {
        return false;
    }
    let Some(pe) = dword(0x3C).map(|o| o as usize) else { return false };
    // En-tête PE dans l'en-tête MZ (e_lfanew < 40h : packers des intros 64K, love, fresnel2, fr-minus-04) : pas de stub DOS
    // possible, et les champs MZ (dont e_lfarlc) sont ceux du PE. Signature, i386 et en-tête optionnel PE32 suffisent.
    let pe32 = || image.get(pe..pe + 4) == Some(b"PE\0\0") && word(pe + 4) == Some(0x14C) && word(pe + 24) == Some(0x10B);
    if (4..0x40).contains(&pe) {
        return pe32();
    }
    // En-tête MZ vide (e_cp ou e_cparhdr nul : aucun programme DOS à lancer ; intros 4K de Mekka 2001 déposées par un
    // .COM, karpov, illusion, stoerfall_ost) : son stub tournerait 64 Ko de zéros puis bouclerait sur une #GP.
    if (word(4) == Some(0) || word(8) == Some(0)) && pe32() && imports_kernel32(image) {
        return true;
    }
    if word(0x18).is_none_or(|r| r < 0x40) {
        return false;
    }
    image.get(pe..pe + 4) == Some(b"PE\0\0")
        && (WINDOWS_STUBS.iter().any(|s| image[..pe].windows(s.len()).any(|w| w == *s)) || imports_kernel32(image))
}

/// Stub inconnu (Watcom : « this is a Windows NT windowed executable », MASM, outils de démo…) : le PE est
/// pour Windows s'il importe KERNEL32.DLL ; un PE de DOS étendu (WDOSX…) n'importe rien de Windows.
fn imports_kernel32(image: &[u8]) -> bool {
    const NAME: &[u8] = b"KERNEL32.DLL";
    image.windows(NAME.len()).any(|w| w.eq_ignore_ascii_case(NAME))
}

/// Chargeur de HX pour `image` (chemin DOS `path`, arguments `tail`), cherché
/// dans les répertoires de `path_var` puis dans `C:\HX\BIN` et `Z:\BIN` ; `read` rend le
/// contenu et le chemin canonique d'un fichier. `None` : pas un PE pour
/// Windows, ou HX introuvable (le stub du programme s'exécute alors).
pub fn loader_for(
    image: &[u8],
    path: &[u8],
    tail: &[u8],
    path_var: &[u8],
    read: impl Fn(&[u8]) -> Option<(Vec<u8>, Vec<u8>)>,
) -> Option<Loader> {
    if !is_win32(image) {
        return None;
    }
    let dirs = path_var.split(|&c| c == b';').map(<[u8]>::trim_ascii).filter(|d| !d.is_empty()).chain(DEFAULT_DIRS);
    for dir in dirs {
        let dir = dir.strip_suffix(b"\\").unwrap_or(dir);
        if let Some((image, path_found)) = read(&[dir, b"\\", LOADER].concat()) {
            let dir = path_found[..path_found.len() - LOADER.len() - 1].to_vec();
            let args = tail.trim_ascii_start();
            let mut line = [&b" "[..], path].concat();
            if !args.is_empty() {
                line.push(b' ');
                line.extend_from_slice(args);
            }
            if line.len() > 126 {
                // Limite du PSP, que DPMILD32 reprend pour le programme.
                eprintln!("[win32] command line longer than 126 characters: truncated");
            }
            return Some(Loader { image, path: path_found, tail: line, dir });
        }
    }
    None
}

/// Variables d'un bloc d'environnement (`env_block`), et la suite du bloc
/// (compte et chemin du programme).
fn split_env(env: &[u8]) -> (Vec<Vec<u8>>, &[u8]) {
    // Fin des variables : le premier NUL qui suit un NUL (ou en tête).
    let end = (0..env.len()).find(|&i| env[i] == 0 && (i == 0 || env[i - 1] == 0)).unwrap_or(env.len());
    let vars = env[..end].split(|&c| c == 0).filter(|v| !v.is_empty()).map(<[u8]>::to_vec).collect();
    (vars, env.get(end + 1..).unwrap_or(&[]))
}

fn join_env(vars: &[Vec<u8>], rest: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = vars.iter().flat_map(|v| v.iter().copied().chain([0])).collect();
    out.push(0);
    out.extend_from_slice(rest);
    out
}

/// Bloc d'environnement (`env_block`) dont le PATH contient `dir`.
pub fn with_path_dir(env: &[u8], dir: &[u8]) -> Vec<u8> {
    let (mut vars, rest) = split_env(env);
    let same = |d: &[u8]| {
        let d = d.trim_ascii();
        d.strip_suffix(b"\\").unwrap_or(d).eq_ignore_ascii_case(dir)
    };
    match vars.iter_mut().find(|v| v.len() >= 5 && v[..5].eq_ignore_ascii_case(b"PATH=")) {
        Some(v) if v[5..].split(|&c| c == b';').any(same) => {}
        Some(v) => {
            if v.len() > 5 && !v.ends_with(b";") {
                v.push(b';');
            }
            v.extend_from_slice(dir);
        }
        None => vars.push([&b"PATH="[..], dir].concat()),
    }
    join_env(&vars, rest)
}

/// Bloc d'environnement (`env_block`) avec `TEMP` et `TMP` (`dir`) s'ils
/// manquent : un programme Windows les trouve toujours (getenv sans repli).
pub fn with_temp_dir(env: &[u8], dir: &[u8]) -> Vec<u8> {
    let (mut vars, rest) = split_env(env);
    for name in [&b"TEMP="[..], b"TMP="] {
        if !vars.iter().any(|v| v.len() >= name.len() && v[..name.len()].eq_ignore_ascii_case(name)) {
            vars.push([name, dir].concat());
        }
    }
    join_env(&vars, rest)
}

#[cfg(test)]
mod tests {
    #[test]
    fn temp_and_tmp_are_added_once() {
        let env = b"PATH=C:\\\0tmp=D:\\T\0\0\x01\0C:\\A.EXE\0";
        let out = super::with_temp_dir(env, b"C:\\DEMO");
        assert_eq!(out, b"PATH=C:\\\0tmp=D:\\T\0TEMP=C:\\DEMO\0\0\x01\0C:\\A.EXE\0");
        assert_eq!(super::with_temp_dir(&out, b"C:\\"), out);
    }

    #[test]
    fn image_size_reads_size_of_image() {
        let mut img = vec![0u8; 0x200];
        img[0] = b'M';
        img[1] = b'Z';
        img[0x3C] = 0x80;
        img[0x80..0x84].copy_from_slice(b"PE\0\0");
        img[0x80 + 24 + 56..0x80 + 24 + 60].copy_from_slice(&0x0F3A_6000u32.to_le_bytes());
        assert_eq!(image_size(&img), 0x0F3A_6000);
        assert_eq!(image_size(&img[..0x40]), 0);
        assert_eq!(image_size(b"not a pe"), 0);
    }

    use super::*;

    const STUB: &[u8] = b"This program cannot be run in DOS mode.";

    /// PE minimal : en-tête MZ, stub `stub`, signature PE en 80h.
    fn pe(stub: &[u8]) -> Vec<u8> {
        let mut d = vec![0u8; 0x84];
        d[..2].copy_from_slice(b"MZ");
        d[0x18] = 0x40;
        d[0x3C] = 0x80;
        d[0x40..0x40 + stub.len()].copy_from_slice(stub);
        d[0x80..0x84].copy_from_slice(b"PE\0\0");
        d
    }

    #[test]
    fn windows_pe_is_recognized() {
        assert!(is_win32(&pe(b"This program cannot be run in DOS mode.")));
        assert!(is_win32(&pe(b"This program must be run under Win32")));
        assert!(is_win32(&pe(b"DPMILD32.EXE")));
        // PE à extendeur DOS intégré, exécutable DOS ordinaire.
        assert!(!is_win32(&pe(b"WDOSX")));
        // Stub inconnu (Watcom : « this is a Windows NT windowed executable ») : Windows si le PE importe KERNEL32.DLL.
        let mut watcom = pe(b"this is a Windows NT windowed executable");
        assert!(!is_win32(&watcom));
        watcom.extend_from_slice(b"\0KERNEL32.dll\0");
        assert!(is_win32(&watcom));
        let mut mz = pe(b"cannot be run in DOS mode");
        mz[0x18] = 0x1E;
        assert!(!is_win32(&mz));
        assert!(!is_win32(b"MZ"));
    }

    /// En-tête PE logé dans l'en-tête MZ (e_lfanew = 0Ch, packers d'intros 64K : love, fresnel2, fr-minus-04) : pas de
    /// stub ni de e_lfarlc, reconnu par la signature, la machine i386 et l'en-tête optionnel PE32.
    #[test]
    fn pe_header_inside_mz_header() {
        let mut d = vec![0u8; 0x100];
        d[..2].copy_from_slice(b"MZ");
        d[0x3C] = 0x0C;
        d[0x0C..0x10].copy_from_slice(b"PE\0\0");
        d[0x10..0x12].copy_from_slice(&0x14Cu16.to_le_bytes());
        d[0x24..0x26].copy_from_slice(&0x10Bu16.to_le_bytes());
        assert!(is_win32(&d));
        d[0x10] = 0x64; // AMD64 : pas pour HX
        assert!(!is_win32(&d));
    }

    /// En-tête MZ tout à zéro sauf e_lfanew (intros 4K déposées par un .COM : karpov, illusion) : pas de programme
    /// DOS, reconnu par la signature PE32 i386 et l'import de KERNEL32.DLL.
    #[test]
    fn empty_mz_header() {
        let mut d = vec![0u8; 0x100];
        d[..2].copy_from_slice(b"MZ");
        d[0x3C] = 0xB0;
        d[0xB0..0xB4].copy_from_slice(b"PE\0\0");
        d[0xB4..0xB6].copy_from_slice(&0x14Cu16.to_le_bytes());
        d[0xC8..0xCA].copy_from_slice(&0x10Bu16.to_le_bytes());
        assert!(!is_win32(&d));
        d.extend_from_slice(b"KERNEL32.dll\0");
        assert!(is_win32(&d));
        // Programme DOS (e_cp et e_cparhdr non nuls) : son stub tourne.
        d[4] = 1;
        d[8] = 4;
        assert!(!is_win32(&d));
    }

    #[test]
    fn loader_from_path_or_default_dir() {
        let read = |p: &[u8]| (p == b"C:\\HX\\BIN\\DPMILD32.EXE").then(|| (b"MZ".to_vec(), p.to_vec()));
        let l = loader_for(&pe(STUB), b"C:\\Q2\\QUAKE2.EXE", b" +map base1", b"C:\\;D:\\TOOLS", read).unwrap();
        assert_eq!(l.path, b"C:\\HX\\BIN\\DPMILD32.EXE");
        assert_eq!(l.tail, b" C:\\Q2\\QUAKE2.EXE +map base1");
        assert_eq!(l.dir, b"C:\\HX\\BIN");
        let read = |p: &[u8]| (p == b"D:\\HX\\DPMILD32.EXE").then(|| (b"MZ".to_vec(), p.to_vec()));
        let l = loader_for(&pe(STUB), b"C:\\A.EXE", b"", b"D:\\HX\\", read).unwrap();
        assert_eq!((l.dir.as_slice(), l.tail.as_slice()), (&b"D:\\HX"[..], &b" C:\\A.EXE"[..]));
        assert!(loader_for(&pe(STUB), b"C:\\A.EXE", b"", b"", |_: &[u8]| None).is_none());
    }

    #[test]
    fn path_gets_the_hx_directory_once() {
        let env = b"COMSPEC=C:\\COMMAND.COM\0PATH=C:\\\0\0\x01\0C:\\HX\\BIN\\DPMILD32.EXE\0";
        let out = with_path_dir(env, b"C:\\HX\\BIN");
        assert_eq!(out, b"COMSPEC=C:\\COMMAND.COM\0PATH=C:\\;C:\\HX\\BIN\0\0\x01\0C:\\HX\\BIN\\DPMILD32.EXE\0");
        assert_eq!(with_path_dir(&out, b"C:\\HX\\BIN"), out);
        assert_eq!(with_path_dir(b"\0\x01\0X\0", b"C:\\HX"), b"PATH=C:\\HX\0\0\x01\0X\0");
    }
}

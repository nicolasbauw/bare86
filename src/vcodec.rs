// SPDX-License-Identifier: GPL-3.0-or-later
//! Décodage vidéo servi par l'hôte : l'`AVIFIL32.DLL` du fork de HX envoie
//! le contenu d'un fichier AVI (Indeo, DivX, MS-MPEG4…, tout ce que sait
//! décoder FFmpeg) puis demande les images une à une. L'hôte confie le
//! décodage au programme `ffmpeg` du système (interface stable, contrairement
//! aux structures de libavcodec qui changent à chaque version majeure) et
//! rend des images BGR 24 bits, de haut en bas, sans rembourrage.
//!
//! Appel par `out 0E5h, al` : EBX = tampon dans DS, ECX = longueur en octets,
//! EAX = valeur rendue. Mots de 32 bits : `[opération, arguments…]`.
//! - 1 OUVRIR (largeur, hauteur) : poignée, 0 si `ffmpeg` manque
//! - 2 DONNEES (poignée, adresse, longueur) : ajoute des octets au fichier
//! - 3 DEMARRER (poignée) : 1 si la première image se décode
//! - 4 IMAGE (poignée, numéro, adresse, capacité) : 1 si l'image est écrite
//! - 5 FERMER (poignée)
//! - 9 TRACE (adresse, longueur) : écrit un texte du programme sur la sortie d'erreur (diagnostic)
//!
//! Les images sont comptées à la sortie de `ffmpeg` (un paquet vide du fichier
//! ne donne pas d'image) : c'est à l'appelant d'en tenir compte.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};

/// Port d'appel du décodeur vidéo de l'hôte.
pub const PORT: u16 = 0xE5;

const OPEN: u32 = 1;
const DATA: u32 = 2;
const START: u32 = 3;
const FRAME: u32 = 4;
const CLOSE: u32 = 5;
const TRACE: u32 = 9;

/// Taille maximale d'une image acceptée (largeur × hauteur × 3).
const MAX_FRAME: usize = 64 << 20;

struct Stream {
    w: usize,
    h: usize,
    path: PathBuf,
    file: Option<std::fs::File>,
    child: Option<Child>,
    out: Option<ChildStdout>,
    /// numéro de la prochaine image que `ffmpeg` va écrire
    next: u32,
    /// dernière image lue
    last: Option<(u32, Vec<u8>)>,
    /// l'option de cadence que cette version de `ffmpeg` comprend
    legacy_vsync: bool,
    failed: bool,
}

impl Stream {
    fn stop(&mut self) {
        self.out = None;
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    fn spawn(&mut self) -> bool {
        self.stop();
        self.next = 0;
        self.last = None;
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-v", "error", "-nostdin", "-i"]).arg(&self.path);
        cmd.args(["-map", "0:v:0", "-an", "-f", "rawvideo", "-pix_fmt", "bgr24"]);
        cmd.args(if self.legacy_vsync { ["-vsync", "0"] } else { ["-fps_mode", "passthrough"] });
        cmd.arg("-").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        let Ok(mut child) = cmd.spawn() else { return false };
        self.out = child.stdout.take();
        self.child = Some(child);
        true
    }

    /// Lit l'image suivante ; faux en fin de flux.
    fn read_next(&mut self) -> bool {
        let n = self.w * self.h * 3;
        let Some(out) = self.out.as_mut() else { return false };
        let mut buf = vec![0u8; n];
        if out.read_exact(&mut buf).is_err() {
            return false;
        }
        self.last = Some((self.next, buf));
        self.next += 1;
        true
    }

    fn start(&mut self) -> bool {
        self.file = None;
        for legacy in [false, true] {
            self.legacy_vsync = legacy;
            if self.spawn() && self.read_next() {
                return true;
            }
        }
        self.stop();
        self.failed = true;
        false
    }

    /// L'image `index` (la dernière image du fichier si on la dépasse).
    fn frame(&mut self, index: u32) -> Option<&[u8]> {
        if self.failed {
            return None;
        }
        if let Some((i, _)) = &self.last {
            if index < *i && !self.spawn() {
                return None;
            }
        }
        while self.last.as_ref().is_none_or(|(i, _)| *i < index) {
            if !self.read_next() {
                break;
            }
        }
        self.last.as_ref().map(|(_, b)| b.as_slice())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_file(&self.path);
    }
}

#[derive(Default)]
pub struct Vcodec {
    streams: HashMap<u32, Stream>,
    counter: u32,
}

impl Vcodec {
    /// Exécute une commande ; `read` lit la mémoire du programme, `write`
    /// l'y écrit.
    pub fn execute(
        &mut self,
        words: &[u32],
        read: &mut dyn FnMut(u32, &mut [u8]),
        write: &mut dyn FnMut(u32, &[u8]),
    ) -> u32 {
        let w = |i: usize| words.get(i).copied().unwrap_or(0);
        if trace() {
            eprintln!("[vcodec] {:?}", words);
        }
        match w(0) {
            OPEN => {
                let (width, height) = (w(1) as usize, w(2) as usize);
                if width == 0 || height == 0 || width * height * 3 > MAX_FRAME || !ffmpeg_present() {
                    return 0;
                }
                self.counter += 1;
                let path = std::env::temp_dir().join(format!("bare86-vcodec-{}-{}.avi", std::process::id(), self.counter));
                let Ok(file) = std::fs::File::create(&path) else { return 0 };
                self.streams.insert(
                    self.counter,
                    Stream {
                        w: width, h: height, path, file: Some(file), child: None, out: None,
                        next: 0, last: None, legacy_vsync: false, failed: false,
                    },
                );
                self.counter
            }
            DATA => {
                let Some(s) = self.streams.get_mut(&w(1)) else { return 0 };
                let len = (w(3) as usize).min(16 << 20);
                let mut buf = vec![0u8; len];
                read(w(2), &mut buf);
                u32::from(s.file.as_mut().is_some_and(|f| f.write_all(&buf).is_ok()))
            }
            START => {
                let ok = self.streams.get_mut(&w(1)).is_some_and(|s| s.start());
                if trace() {
                    eprintln!("[vcodec] start -> {ok}");
                }
                u32::from(ok)
            }
            FRAME => {
                let Some(s) = self.streams.get_mut(&w(1)) else { return 0 };
                let cap = w(4) as usize;
                match s.frame(w(2)) {
                    Some(img) if img.len() <= cap => {
                        write(w(3), img);
                        1
                    }
                    _ => 0,
                }
            }
            CLOSE => {
                self.streams.remove(&w(1));
                1
            }
            TRACE => {
                let mut buf = vec![0u8; (w(2) as usize).min(512)];
                read(w(1), &mut buf);
                eprintln!("[avifil32] {}", String::from_utf8_lossy(&buf));
                1
            }
            _ => 0,
        }
    }
}

fn ffmpeg_present() -> bool {
    Command::new("ffmpeg").arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// `BARE86_VCODEC=1` : journal des appels sur la sortie d'erreur (diagnostic).
fn trace() -> bool {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *T.get_or_init(|| std::env::var_os("BARE86_VCODEC").is_some())
}

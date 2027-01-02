// SPDX-License-Identifier: GPL-3.0-or-later
//! Enregistrement vidéo de la session (`--video F.mkv`) : une image toutes les
//! 1/70 s de temps réel (ou 1/60, 1/30), la dernière répétée si la machine
//! n'en a pas rendu de nouvelle, encodée par `ffmpeg` avec le son de la
//! session. La cadence fixe permet de compter les images distinctes par
//! seconde, c'est-à-dire la fluidité réelle (`tools/compare.py`).
//!
//! Le profil (`--video-profile`) règle la taille de l'image, le codec et la
//! qualité : `debug` (640×480, x264 le plus rapide : comparaisons), les
//! profils de publication (1080, 1440, 4K en 4:3, x264 plus lent) et `lossless`
//! (FFV1 et FLAC). Bare86 met l'image à l'échelle au plus proche vers une
//! petite toile (`Profile::canvas`) ; ffmpeg l'agrandit ensuite d'un facteur
//! entier (pixels nets) ou, avec `--video-scale smooth`, en bicubique.
//! Le son arrive par un tube nommé : les échantillons sont complétés par du
//! silence quand le mixeur a sauté du temps, pour que l'image et le son
//! restent calés sur l'horloge réelle.
//!
//! Mise à l'échelle et écriture vers ffmpeg (≈ 86 Mo/s) dans un thread à
//! part : faites dans le thread du vCPU, elles retardaient l'IRQ du
//! minuteur au point de faire manquer leurs retours de trame aux démos
//! (Second Reality à 45 % de sa vitesse : la mesure faussait le mesuré).

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, channel, sync_channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::audio::{AudioTap, RATE};
use crate::render::Image;

/// Cadences proposées (images par seconde) ; 70 est celle des modes VGA 320×200.
pub const FPS_CHOICES: [&str; 3] = ["70", "60", "30"];
/// Premier nœud de rendu de la carte graphique (`/dev/dri/renderD128`…), s'il y en a un.
fn render_node() -> Option<std::path::PathBuf> {
    (128..136).map(|n| std::path::PathBuf::from(format!("/dev/dri/renderD{n}"))).find(|p| p.exists())
}

/// La carte graphique sait-elle encoder en H.264 (VAAPI) ? Un essai de 320×240 avec ffmpeg, une image (sous 128×128 environ le matériel refuse d encoder).
fn hardware_available(node: &std::path::Path) -> bool {
    Command::new("ffmpeg")
        .args(["-v", "error", "-vaapi_device"])
        .arg(node)
        .args(["-f", "lavfi", "-i", "nullsrc=size=320x240", "-frames:v", "1", "-vf", "format=nv12,hwupload", "-c:v", "h264_vaapi", "-f", "null", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub const PROFILE_NAMES: [&str; 6] = ["debug", "standard", "youtube-1080", "youtube-1440", "youtube-4k", "lossless"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Debug,
    Standard,
    Youtube1080,
    Youtube1440,
    Youtube4k,
    Lossless,
}

impl Profile {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "debug" => Self::Debug,
            "standard" => Self::Standard,
            "youtube-1080" => Self::Youtube1080,
            "youtube-1440" => Self::Youtube1440,
            "youtube-4k" => Self::Youtube4k,
            "lossless" => Self::Lossless,
            _ => return None,
        })
    }

    /// Taille du fichier (toujours 4:3, comme l'écran d'un PC de l'époque).
    pub fn target(self) -> (usize, usize) {
        match self {
            Self::Debug | Self::Lossless => (640, 480),
            Self::Standard | Self::Youtube1080 => (1440, 1080),
            Self::Youtube1440 => (1920, 1440),
            Self::Youtube4k => (2880, 2160),
        }
    }

    /// Mise à l'échelle « bilinéaire nette » de l'image de la machine vers la toile (voir `Sharp`) : tous les profils
    /// sauf ceux de comparaison (`debug`, calé sur les références) et d'archivage (`lossless`, pixels exacts).
    fn sharp_resample(self) -> bool {
        !matches!(self, Self::Debug | Self::Lossless)
    }

    /// Taille de l'image remise à ffmpeg : un diviseur entier de `target`, pour que l'agrandissement garde des pixels nets.
    pub fn canvas(self) -> (usize, usize) {
        match self {
            Self::Debug | Self::Lossless | Self::Youtube1440 => (640, 480),
            Self::Standard | Self::Youtube1080 => (720, 540),
            Self::Youtube4k => (960, 720),
        }
    }

    /// Valeur de qualité (QP) de l'encodeur matériel : mesurée sur Sunflower (20 s, SSIM contre la source sans perte) ;
    /// en 4K, QP 21 égale x264 `fast` CRF 18 en taille et en qualité, en 1080 il pèse environ 30 % de plus.
    fn hardware_qp(self) -> &'static str {
        match self {
            Self::Debug => "18",
            Self::Standard => "24",
            _ => "21",
        }
    }

    /// Le profil sans perte n'a pas d'encodeur matériel (FFV1).
    pub fn has_hardware(self) -> bool {
        self != Self::Lossless
    }

    /// Codec vidéo et audio ; `hardware` : H.264 par VAAPI (carte graphique), l'audio ne change pas.
    fn codec_args(self, fps: u32, hardware: bool) -> Vec<String> {
        let gop = (fps * 2).to_string(); // une image clé toutes les 2 s, comme le demande YouTube
        if hardware && self.has_hardware() {
            let audio: &[&str] = if self == Self::Debug { &["-c:a", "pcm_s16le"] } else if self == Self::Standard { &["-c:a", "aac", "-b:a", "192k"] } else { &["-c:a", "aac", "-b:a", "320k"] };
            let mut v: Vec<&str> = vec!["-c:v", "h264_vaapi", "-qp", self.hardware_qp(), "-g", &gop];
            v.extend(audio);
            return v.into_iter().map(String::from).collect();
        }
        let v: Vec<&str> = match self {
            Self::Debug => vec!["-c:v", "libx264", "-preset", "ultrafast", "-crf", "16", "-pix_fmt", "yuv420p", "-c:a", "pcm_s16le"],
            Self::Standard => vec!["-c:v", "libx264", "-preset", "fast", "-crf", "20", "-g", &gop, "-c:a", "aac", "-b:a", "192k"],
            Self::Youtube1080 => vec!["-c:v", "libx264", "-preset", "slow", "-crf", "18", "-bf", "2", "-g", &gop, "-c:a", "aac", "-b:a", "320k"],
            Self::Youtube1440 => vec!["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-bf", "2", "-g", &gop, "-c:a", "aac", "-b:a", "320k"],
            Self::Youtube4k => vec!["-c:v", "libx264", "-preset", "fast", "-crf", "18", "-bf", "2", "-g", &gop, "-c:a", "aac", "-b:a", "320k"],
            Self::Lossless => vec!["-c:v", "ffv1", "-level", "3", "-coder", "1", "-context", "1", "-g", "1", "-slicecrc", "1", "-pix_fmt", "bgr0", "-c:a", "flac"],
        };
        let mut v: Vec<String> = v.into_iter().map(String::from).collect();
        // Mesures (étape 5 du plan) : BARE86_VIDEO_PRESET=veryfast|fast|medium|slow remplace le préréglage x264 du profil.
        if let Some(p) = std::env::var_os("BARE86_VIDEO_PRESET").and_then(|p| p.into_string().ok())
            && let Some(i) = v.iter().position(|a| a == "-preset")
        {
            v[i + 1] = p;
        }
        v
    }

    /// Le profil de comparaison garde la conversion de couleur par défaut de ffmpeg (inchangée depuis le début : `tools/compare.py`) ;
    /// les autres convertissent en BT.709 et l'indiquent, pour que YouTube ne délave pas les couleurs.
    fn filter(self, smooth: bool, hardware: bool) -> Option<String> {
        let (tw, th) = self.target();
        let hw = hardware && self.has_hardware();
        match self {
            Self::Debug | Self::Lossless if !hw => None,
            // Carte graphique : l'image est mise à l'échelle par le processeur (au plus proche, comme ci-dessus), puis envoyée à la carte.
            Self::Debug => Some("format=nv12,hwupload".into()),
            _ => Some(format!(
                "scale={tw}:{th}:flags={}:out_color_matrix=bt709:out_range=tv,format={}",
                if smooth { "bicubic" } else { "neighbor" },
                if hw { "nv12,hwupload" } else { "yuv420p" }
            )),
        }
    }

    fn color_args(self) -> &'static [&'static str] {
        match self {
            Self::Debug | Self::Lossless => &[],
            _ => &["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub path: String,
    pub profile: Profile,
    pub fps: u32,
    pub smooth: bool,
    /// Encodeur de la carte graphique (VAAPI) au lieu de x264 ; repli sur x264 si elle ne peut pas encoder.
    pub hardware: bool,
}

impl Settings {
    /// Réglages d'après les valeurs textuelles des options (`--video-profile`, `--video-fps`, `--video-scale` ; vide : le défaut).
    pub fn from_values(path: &str, profile: &str, fps: &str, scale: &str, encoder: &str) -> Self {
        Self {
            path: path.to_string(),
            profile: Profile::parse(profile).unwrap_or(Profile::Debug),
            fps: fps.parse().ok().filter(|f: &u32| FPS_CHOICES.contains(&f.to_string().as_str())).unwrap_or(70),
            smooth: scale == "smooth",
            hardware: encoder == "hardware",
        }
    }

    /// Premier `bare86_NNN.mkv` libre du dossier courant.
    pub fn free_name() -> String {
        (1..10_000).map(|n| format!("bare86_{n:03}.mkv")).find(|p| !std::path::Path::new(p).exists()).unwrap_or_else(|| "bare86.mkv".into())
    }

    /// Les trois options qui décrivent ces réglages, pour la ligne de commande d'une relance.
    pub fn args(&self) -> Vec<String> {
        let name = PROFILE_NAMES[[Profile::Debug, Profile::Standard, Profile::Youtube1080, Profile::Youtube1440, Profile::Youtube4k, Profile::Lossless].iter().position(|p| *p == self.profile).unwrap_or(0)];
        vec![
            "--video".into(),
            self.path.clone(),
            "--video-profile".into(),
            name.into(),
            "--video-fps".into(),
            self.fps.to_string(),
            "--video-scale".into(),
            if self.smooth { "smooth" } else { "sharp" }.into(),
            "--video-encoder".into(),
            if self.hardware { "hardware" } else { "software" }.into(),
        ]
    }
}

/// Image de la machine, rendue par le fil de l'encodeur, ou `None` si
/// la précédente reste ; nombre de fois qu'elle doit être écrite.
type Job = (Option<Image>, u64);

pub struct VideoOut {
    tx: Option<SyncSender<Job>>,
    writer: Option<JoinHandle<()>>,
    start: Instant,
    fps: u32,
    frames: u64,
    /// Images pas encore remises à l'encodeur (file pleine) : envoyées avec les suivantes.
    pending: Option<Job>,
    /// Images écrites en double parce que l'encodeur était en retard.
    dropped: u64,
    /// Son : arrêté (le tube se ferme) quand la vidéo s'arrête.
    tap: AudioTap,
    audio_writer: Option<JoinHandle<()>>,
    fifo: Option<std::path::PathBuf>,
}

/// Tube nommé pour le son, dans le dossier d'exécution de l'utilisateur.
fn make_fifo() -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let path = dir.join(format!("bare86-video-{}-{}.pcm", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0)));
    let c = std::ffi::CString::new(path.to_str()?).ok()?;
    // SAFETY: chemin C valide ; mkfifo ne retient pas le pointeur.
    (unsafe { libc::mkfifo(c.as_ptr(), 0o600) } == 0).then_some(path)
}

impl VideoOut {
    pub fn start(s: &Settings, tap: &AudioTap) -> Result<Self, String> {
        let (cw, ch) = s.profile.canvas();
        let fifo = make_fifo();
        // Encodeur matériel demandé : seulement si la carte sait encoder, sinon x264 (et on le dit).
        let node = if s.hardware && s.profile.has_hardware() {
            let node = render_node().filter(|n| hardware_available(n));
            if node.is_none() {
                eprintln!("--video-encoder hardware: no graphics card can encode H.264 here (VAAPI), using x264");
            }
            node
        } else {
            None
        };
        let hardware = node.is_some();
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-y", "-loglevel", "error"]);
        if let Some(n) = &node {
            cmd.arg("-vaapi_device").arg(n);
        }
        cmd.args(["-f", "rawvideo", "-pix_fmt", "bgr0", "-s"])
            .arg(format!("{cw}x{ch}"))
            .args(["-r", &s.fps.to_string(), "-i", "-"]);
        if let Some(f) = &fifo {
            cmd.args(["-f", "s16le", "-ar", &RATE.to_string(), "-ac", "2", "-i"]).arg(f);
        } else {
            eprintln!("--video: no named pipe available, recording without sound");
        }
        cmd.args(["-map", "0:v"]);
        if fifo.is_some() {
            cmd.args(["-map", "1:a"]);
        }
        if let Some(vf) = s.profile.filter(s.smooth, hardware) {
            cmd.args(["-vf", &vf]);
        }
        cmd.args(s.profile.color_args()).args(s.profile.codec_args(s.fps, hardware));
        if fifo.is_none() {
            cmd.arg("-an");
        }
        let child = cmd.arg(&s.path).stdin(Stdio::piped()).spawn().map_err(|e| format!("--video: ffmpeg: {e}"))?;
        let start = Instant::now();
        // Son : un fil écrit dans le tube (l'ouverture attend que ffmpeg l'ouvre à son tour).
        let mut audio_writer = None;
        if let Some(f) = &fifo {
            let (atx, arx) = channel::<(Instant, Vec<i16>)>();
            let path = f.clone();
            audio_writer = std::thread::Builder::new().name("video-audio".into()).spawn(move || write_audio(&path, arx, start)).ok();
            tap.set(Some(atx));
        }
        // File courte. Si l'encodage prend du retard, le vCPU n'attend PAS : il garde la dernière image en souffrance
        // et l'envoie plus tard avec son nombre de répétitions (la vidéo répète des images). Attendre retardait les IRQ du
        // minuteur et ralentissait la musique des démos dans les scènes lentes à encoder (AI-MELON, CD 29, 2026-12-12).
        let (tx, rx) = sync_channel(8);
        let sharp = s.profile.sharp_resample();
        let writer = std::thread::Builder::new().name("video".into()).spawn(move || write_frames(child, rx, (cw, ch), sharp)).map_err(|e| format!("--video: {e}"))?;
        Ok(Self { tx: Some(tx), writer: Some(writer), start, fps: s.fps, frames: 0, pending: None, dropped: 0, tap: tap.clone(), audio_writer, fifo })
    }

    fn time_of(&self, n: u64) -> Instant {
        self.start + Duration::from_nanos(n * 1_000_000_000 / u64::from(self.fps))
    }

    /// Une image est due.
    pub fn due(&self, now: Instant) -> bool {
        now >= self.time_of(self.frames)
    }

    /// Retard de l'image due (nul si aucune ne l'est).
    pub fn late(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.time_of(self.frames))
    }

    /// Image courante de la machine (`None` : la précédente reste), à écrire
    /// autant de fois qu'il faut pour rattraper l'horloge.
    /// L'image est cédée, pas recopiée : cet appel est fait par le fil du processeur émulé.
    pub fn push(&mut self, frame: Option<Image>, now: Instant) {
        let mut n = 0;
        while self.due(now) {
            self.frames += 1;
            n += 1;
        }
        if n == 0 {
            return;
        }
        let mut job = (frame, n);
        if let Some((old, m)) = self.pending.take() {
            // L'image en souffrance n'a jamais été écrite : elle reste la bonne si rien n'a changé depuis.
            if job.0.is_none() {
                job.0 = old;
            } else {
                self.dropped += m;
            }
            job.1 += m;
        }
        let Some(tx) = &self.tx else { return };
        match tx.try_send(job) {
            Ok(()) => {}
            Err(TrySendError::Full(job)) => self.pending = Some(job),
            Err(TrySendError::Disconnected(_)) => {
                eprintln!("--video: encoder stopped");
                self.tx = None;
            }
        }
    }
}

/// Écrit le son dans le tube. Le mixeur saute du temps quand il a trop de retard, et ne produit rien tant que la machine
/// dort : le silence manquant est ajouté pour que le nombre d'échantillons suive l'horloge réelle, donc l'image.
fn write_audio(path: &std::path::Path, rx: Receiver<(Instant, Vec<i16>)>, start: Instant) {
    let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(path) else { return };
    let mut written: u64 = 0; // trames stéréo
    for (at, block) in rx {
        let frames = (block.len() / 2) as u64;
        let expected = (at.saturating_duration_since(start).as_micros() as u64 * u64::from(RATE)) / 1_000_000;
        if expected > written + frames + u64::from(RATE) / 50 {
            let gap = (expected - written - frames) as usize;
            if f.write_all(&vec![0u8; gap * 4]).is_err() {
                return;
            }
            written += gap as u64;
        }
        let bytes: Vec<u8> = block.iter().flat_map(|s| s.to_le_bytes()).collect();
        if f.write_all(&bytes).is_err() {
            return;
        }
        written += frames;
    }
}

/// Mise à l'échelle d'une image de la machine vers la toile : par grands pixels nets, avec seulement une ou deux
/// colonnes ou lignes de transition aux bords (« bilinéaire net »). Au plus proche, un rapport non entier double des
/// pixels de façon irrégulière (la police de l'invite, à l'échelle 1,5 ou 1,8) ; ici une source de 1 pixel couvre
/// `rapport` pixels de la toile, mêlée à sa voisine sur un pixel de toile seulement.
struct Sharp {
    src: (usize, usize),
    cols: Vec<(usize, usize, u32)>,
    rows: Vec<(usize, usize, u32)>,
    mid: Vec<u8>,
}

impl Sharp {
    /// Pour chaque pixel de sortie : les deux pixels sources voisins et le poids du second (0 à 256).
    fn axis(n_src: usize, n_out: usize) -> Vec<(usize, usize, u32)> {
        let ratio = n_out as f64 / n_src as f64;
        (0..n_out)
            .map(|o| {
                let s = (o as f64 + 0.5) / ratio - 0.5;
                let i0 = s.floor();
                let f = ((s - i0 - 0.5) * ratio + 0.5).clamp(0.0, 1.0);
                let (a, b) = (i0.max(0.0) as usize, (i0 + 1.0).max(0.0) as usize);
                (a.min(n_src - 1), b.min(n_src - 1), (f * 256.0) as u32)
            })
            .collect()
    }

    fn new(src: (usize, usize), out: (usize, usize)) -> Self {
        Self { src, cols: Self::axis(src.0, out.0), rows: Self::axis(src.1, out.1), mid: vec![0; src.1 * out.0 * 4] }
    }

    fn mix(a: u8, b: u8, f: u32) -> u8 {
        ((u32::from(a) * (256 - f) + u32::from(b) * f) >> 8) as u8
    }

    fn scale(&mut self, px: &[u32], out: &mut [u8]) {
        let (w, h) = self.src;
        let ow = self.cols.len();
        // Colonnes : une ligne source donne une ligne intermédiaire de la largeur de la toile.
        for y in 0..h {
            let row = &px[y * w..(y + 1) * w];
            for (x, &(a, b, f)) in self.cols.iter().enumerate() {
                let dst = &mut self.mid[(y * ow + x) * 4..][..4];
                let (pa, pb) = (row[a].to_le_bytes(), row[b].to_le_bytes());
                if f == 0 || a == b {
                    dst.copy_from_slice(&pa);
                } else {
                    for c in 0..4 {
                        dst[c] = Self::mix(pa[c], pb[c], f);
                    }
                }
            }
        }
        // Lignes : une ligne de la toile mêle deux lignes intermédiaires.
        for (y, &(a, b, f)) in self.rows.iter().enumerate() {
            let dst = &mut out[y * ow * 4..(y + 1) * ow * 4];
            let la = &self.mid[a * ow * 4..(a + 1) * ow * 4];
            if f == 0 || a == b {
                dst.copy_from_slice(la);
            } else {
                let lb = &self.mid[b * ow * 4..(b + 1) * ow * 4];
                for i in 0..dst.len() {
                    dst[i] = Self::mix(la[i], lb[i], f);
                }
            }
        }
    }
}

fn write_frames(mut child: Child, rx: Receiver<Job>, (width, height): (usize, usize), sharp: bool) {
    let mut stdin = child.stdin.take();
    let mut image = vec![0u8; width * height * 4];
    let mut resampler: Option<Sharp> = None;
    for (frame, n) in rx {
        if let Some((w, h, px)) = frame.and_then(Image::into_pixels)
            && w > 0
            && h > 0
        {
            if sharp {
                if resampler.as_ref().is_none_or(|r| r.src != (w, h)) {
                    resampler = Some(Sharp::new((w, h), (width, height)));
                }
                if let Some(r) = &mut resampler {
                    r.scale(&px, &mut image);
                }
            } else {
                for y in 0..height {
                    let row = &px[(y * h / height) * w..];
                    for x in 0..width {
                        image[(y * width + x) * 4..][..4].copy_from_slice(&row[x * w / width].to_le_bytes());
                    }
                }
            }
        }
        for _ in 0..n {
            if let Some(s) = &mut stdin
                && s.write_all(&image).is_err()
            {
                eprintln!("--video: ffmpeg stopped");
                stdin = None;
            }
        }
    }
    drop(stdin);
    let _ = child.wait();
}

impl Drop for VideoOut {
    fn drop(&mut self) {
        // L'image courante dure jusqu'à l'arrêt : sans cela, l'attente d'une touche au shell raccourcit la vidéo.
        self.push(None, Instant::now());
        if let (Some(tx), Some(job)) = (&self.tx, self.pending.take()) {
            let _ = tx.send(job);
        }
        if self.dropped > 0 {
            eprintln!("--video: encoder behind, {} frame(s) of {} replaced by the next one", self.dropped, self.frames);
        }
        drop(self.tx.take());
        self.tap.set(None); // ferme le canal du son : le fil du tube finit, ffmpeg voit la fin de l'entrée
        if let Some(w) = self.audio_writer.take() {
            let _ = w.join();
        }
        if let Some(w) = self.writer.take() {
            let _ = w.join();
        }
        if let Some(f) = self.fifo.take() {
            let _ = std::fs::remove_file(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharp_resampling_keeps_whole_pixels_and_blends_only_at_the_seams() {
        let value = |s: &Sharp, px: &[u32], out_w: usize, out_h: usize| {
            let mut out = vec![0u8; out_w * out_h * 4];
            let mut s = Sharp::new(s.src, (out_w, out_h));
            s.scale(px, &mut out);
            out.chunks(4).map(|p| p[0]).collect::<Vec<u8>>()
        };
        let probe = Sharp::new((2, 1), (4, 1));
        // Rapport entier : des pixels exacts, sans mélange.
        assert_eq!(value(&probe, &[10, 200], 4, 1), vec![10, 10, 200, 200]);
        // Rapport 3 pour 2 : les deux pixels d'extrémité restent purs, seule la couture du milieu est mêlée.
        let v = value(&probe, &[10, 200], 3, 1);
        assert_eq!((v[0], v[2]), (10, 200));
        assert!(v[1] > 10 && v[1] < 200, "{v:?}");
        // Mêmes tailles : copie.
        assert_eq!(value(&probe, &[7, 9], 2, 1), vec![7, 9]);
    }

    #[test]
    fn profiles_parse_and_enlarge_by_whole_factors() {
        for name in PROFILE_NAMES {
            let p = Profile::parse(name).unwrap_or_else(|| panic!("{name}"));
            let ((tw, th), (cw, ch)) = (p.target(), p.canvas());
            assert_eq!((tw % cw, th % ch), (0, 0), "{name}: the enlargement is not a whole factor");
            assert_eq!(tw * 3, th * 4, "{name}: not 4:3");
        }
        assert!(Profile::parse("4k").is_none());
        assert!(FPS_CHOICES.iter().all(|f| f.parse::<u32>().is_ok()));
    }

    #[test]
    fn only_the_comparison_profiles_keep_the_default_colour_conversion() {
        assert!(Profile::Debug.filter(false, false).is_none() && Profile::Lossless.filter(true, false).is_none());
        assert!(Profile::Lossless.filter(true, true).is_none(), "no hardware encoder for the lossless profile");
        assert_eq!(Profile::Debug.filter(false, true).as_deref(), Some("format=nv12,hwupload"));
        let f = Profile::Youtube4k.filter(false, false).unwrap();
        assert!(f.contains("2880:2160") && f.contains("neighbor") && f.contains("bt709"));
        assert!(Profile::Youtube4k.filter(true, false).unwrap().contains("bicubic"));
        assert!(Profile::Youtube4k.filter(false, true).unwrap().ends_with("format=nv12,hwupload"));
    }

    #[test]
    fn a_two_second_key_frame_interval_follows_the_frame_rate() {
        let a = Profile::Youtube1080.codec_args(60, false);
        let i = a.iter().position(|x| x == "-g").unwrap();
        assert_eq!(a[i + 1], "120");
    }

    #[test]
    fn the_hardware_encoder_keeps_the_audio_and_spares_the_lossless_profile() {
        let hw = Profile::Youtube4k.codec_args(70, true);
        assert!(hw.iter().any(|a| a == "h264_vaapi") && !hw.iter().any(|a| a == "libx264") && hw.iter().any(|a| a == "aac"));
        assert!(hw.windows(2).any(|w| w == ["-qp", "21"]) && hw.windows(2).any(|w| w == ["-g", "140"]));
        assert!(Profile::Lossless.codec_args(70, true).iter().any(|a| a == "ffv1"));
        let s = Settings::from_values("v.mkv", "youtube-1440", "60", "smooth", "hardware");
        assert!(s.hardware && s.smooth && s.fps == 60);
        assert!(s.args().windows(2).any(|w| w == ["--video-encoder", "hardware"]));
    }
}

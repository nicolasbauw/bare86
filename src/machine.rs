// SPDX-License-Identifier: GPL-3.0-or-later
//! Le PC émulé : carte mémoire, boucle vCPU, aiguillage des sorties de VM.
//!
//! Carte mémoire :
//! ```text
//! 00000–9FFFF  RAM conventionnelle (640 Ko)
//! A0000–AFFFF  fenêtre graphique VGA : non mappée, chaque accès sort (MMIO)
//! B0000–BFFFF  mémoire texte : RAM
//! C0000–EFFFF  ROM d'extension / UMB : RAM
//! F0000–FFFFF  ROM BIOS : lecture seule
//! 100000–…     mémoire étendue (HMA comprise, A20 active)
//! ```

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::backend::{Backend, Error, Exit, Result};
use crate::bios::{self, Bios, ROM, ROM_SEG};
use crate::dos;
use crate::hle::{AX, CF, Flow, Regs, set_ret_flag};
use crate::host::Host;
use crate::interp::{self, Mmio};
use crate::io::IoBus;
use crate::kvm::{KvmVm, Region, VGA_WINDOW};
use crate::host::InputEvent;
use crate::kbc::{Kbc, KbcPorts};
use crate::keyboard;
use crate::pic::{Pic, PicPorts};
use crate::pit::{Pit, PitPorts};
use crate::render::Image;
use crate::throttle::Throttle;
use crate::timer::Heartbeat;
use crate::vga::{Access, Vga, VgaPorts};

/// Attente maximale sur HLT sans échéance de minuterie (entrées à relire).
const HALT_MAX: Duration = Duration::from_millis(10);

/// Image de l'écran : mode graphique, ou texte si une police est fournie
/// (clignotement à environ 1,9 Hz depuis `started`).
/// Image de la vidéo (`--video`) prise depuis le shell, quand aucun programme ne tourne : le shell attend les
/// touches sans repasser par la boucle de la machine, qui rend ces images pendant un programme.
fn shell_video(
    video: &mut Option<crate::video::VideoOut>,
    vga: &crate::vga::Vga,
    mem: &crate::mem::GuestMem,
    font: Option<&std::sync::Arc<crate::font::Font>>,
    started: Instant,
) {
    let Some(v) = video else { return };
    let now = Instant::now();
    if v.due(now) {
        let frame = frame_of(vga, mem, font, started);
        v.push(frame, now);
    }
}

/// Capture périodique (`--shot-every`) prise depuis le shell, quand aucun programme ne tourne.
fn shell_shot(
    shots: &mut Option<(String, Duration, Instant)>,
    vga: &crate::vga::Vga,
    mem: &crate::mem::GuestMem,
    font: Option<&std::sync::Arc<crate::font::Font>>,
    started: Instant,
) {
    let Some((base, every, next)) = shots else { return };
    let now = Instant::now();
    if now < *next {
        return;
    }
    let secs = next.saturating_duration_since(started).as_secs();
    if let Some((w, h, px)) = frame_of(vga, mem, font, started).and_then(Image::into_pixels) {
        let path = format!("{base}-{secs:04}.png");
        if let Err(e) = std::fs::write(&path, crate::render::png(w, h, &px)) {
            eprintln!("{path}: {e}");
        }
    }
    while *next <= now {
        *next += *every;
    }
}

fn frame_of(
    vga: &Vga,
    mem: &crate::mem::GuestMem,
    font: Option<&std::sync::Arc<crate::font::Font>>,
    started: Instant,
) -> Option<Image> {
    let blink_on = (started.elapsed().as_millis() / 267).is_multiple_of(2);
    Image::of_vga(vga, mem, font, blink_on)
}

/// Le programme a remplacé l'INT 09h de la ROM (il lit le clavier lui-même).
fn int09_hooked(mem: &crate::mem::GuestMem) -> bool {
    mem.read_u32(0x09 * 4) != (u32::from(ROM_SEG) << 16 | u32::from(bios::INT09))
}

/// Prochaine interruption d'horloge : IRQ 0 du PIT ou IRQ 8 périodique de
/// la RTC.
fn next_timer_irq(pit: &RefCell<crate::pit::Pit>, rtc: &RefCell<crate::rtc::Rtc>, gus: Option<&Rc<RefCell<crate::gus::Gus>>>) -> Option<Instant> {
    [pit.borrow().next_irq0(), rtc.borrow().next_irq(), gus.and_then(|g| g.borrow().next_irq_due())].into_iter().flatten().min()
}

/// Battement : la période de l'IRQ 0, entre 50 µs et 10 ms.
fn heartbeat_period(irq0: Duration) -> Duration {
    irq0.clamp(Duration::from_micros(50), Duration::from_millis(10))
}

/// Instructions exécutées (par l'interpréteur) entre la commande d'un
/// transfert Sound Blaster court et son IRQ : assez pour que le pilote ait
/// remis à zéro le drapeau qu'il attend, assez peu pour rester dans sa
/// boucle d'attente (≈ 10 µs à la vitesse native, calibrée pour un 386).
const SHORT_TRANSFER_STEPS: u32 = 64;

/// Échange d'image exécuté, dont l'appelant attend le balayage.
struct SwapWait {
    /// Appelant : OpenGL (sinon Glide), SS:ESP, tampon de commandes.
    key: (bool, u16, u32, u32),
    due: Instant,
    ret: u32,
}

/// Port d'appel hôte utilisé par les stubs.
pub const HOST_CALL_PORT: u16 = 0xE0;
/// Port par lequel l'INT 09h de la ROM confie un scancode à l'hôte.
const HOST_KBD_PORT: u16 = 0xE1;
/// Intervalle entre deux scancodes livrés au 8042.
const KEY_SPACING: Duration = Duration::from_millis(2);
/// Durée d'appui d'une touche avant son relâchement, par défaut (`--key-hold`).
pub const KEY_HOLD: Duration = Duration::from_millis(40);
/// Attente maximale de la fin de l'IRQ 1 avant l'octet suivant.
const KEY_IRQ_WAIT: Duration = Duration::from_millis(50);
/// Touche précédente restée plus longtemps dans le tampon du BIOS : le programme n'y lit pas (port 60h
/// interrogé directement, mindflow), la suivante est livrée quand même.
const KEY_BIOS_WAIT: Duration = Duration::from_secs(2);
/// Délai laissé à un programme qui scrute le clavier après la fin de l'entrée.
const QUIT_GRACE: Duration = Duration::from_millis(300);
/// Période des images envoyées à l'affichage (70 Hz, comme la VGA).
/// Nombre d'INT 06h servis d'affilée au-delà duquel on arrête le programme (une boucle de fautes, pas une reprise).
const UD_LOOP_LIMIT: u32 = 50_000;
const FRAME_PERIOD: Duration = Duration::from_micros(14_286);
/// Rendu de l'image quand le prochain blanc vertical est à au moins
/// `PRESENT_AFTER` (et au plus `PRESENT_BEFORE` : pas pendant celui-ci).
const PRESENT_AFTER: Duration = Duration::from_millis(4);
const PRESENT_BEFORE: Duration = Duration::from_millis(12);
/// Rendu de l'image seulement si la prochaine interruption d'horloge (PIT,
/// RTC, GUS) est à au moins `RENDER_CLEAR` : le rendu (0,05 à 0,4 ms) la
/// retarderait d'autant. Au-delà de `FRAME_PERIOD / 4` de retard, l'image
/// est rendue sans cette condition (horloge trop rapide pour laisser un
/// créneau libre).
const RENDER_CLEAR: Duration = Duration::from_millis(2);
/// Période de rafraîchissement de l'écran du terminal.
const TERM_FRAME: Duration = Duration::from_millis(33);

/// Scrutation du PIT (`Pc::pit_poll`) : écart maximal entre deux lectures
/// d'une même série, durée de série avant de céder, temps cédé par lecture.
const PIT_POLL_GAP: Duration = Duration::from_micros(100);
const PIT_POLL_AFTER: Duration = Duration::from_millis(2);
const PIT_POLL_SLEEP: Duration = Duration::from_micros(100);

/// IP et registres généraux : identiques d'un passage à l'autre, la boucle ne fait qu'attendre.
type SpinRegs = [u32; 9];

fn spin_regs(c: &interp::Cpu) -> SpinRegs {
    let g = c.gpr;
    [c.ip, g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]]
}

/// Lectures rapprochées du port clavier : début de la série, dernière lecture, registres vus alors.
#[derive(Clone, Copy)]
struct KbdPolls {
    start: Instant,
    last: Instant,
    regs: Option<SpinRegs>,
}
/// Lectures rapprochées de 3DAh avant de dormir jusqu'au blanc vertical : à 2 ms, une démo qui
/// attend le retour de balayage (coredump) brûlait ces 2 ms à ≈ 10 µs par lecture (une sortie de VM)
/// à chaque image, soit ≈ 30 % d'un cœur ; à 0,5 ms, 18 %. Le lecteur MIDAS de coredump, qui mesure
/// la trame en scrutant 3DAh, échouait alors plus souvent : réveils tardifs, front vu en retard
/// (réglé par la chaîne de `vga::timer_now`).
const VGA_POLL_AFTER: Duration = Duration::from_micros(500);
/// Sonde d'attente active (`Pc::spin_check`) : instructions exécutées à
/// blanc au plus ; sommeil maximal (borne aussi le retard des IRQ sans
/// échéance connue, comme la fin d'un bloc DMA de la Sound Blaster :
/// dormir jusqu'à l'IRQ 0 coûtait plus à Doom, 77 % d'un cœur contre 69 %) ;
/// délai de la sonde qui suit le réveil ; nouvelles tentatives après un
/// échec quand la boucle a été vue.
const SPIN_PROBE_MAX: u64 = 256;
const SPIN_SLEEP_MAX: Duration = Duration::from_millis(1);
const SPIN_REPROBE: Duration = Duration::from_micros(100);
/// Nouvelle tentative d'injection après un passage au mode protégé inachevé (`Pc::cs_in_transition`).
const CS_TRANSITION_RETRY: Duration = Duration::from_micros(20);
const CS_TRANSITION_MAX: Duration = Duration::from_millis(1);
/// Croissance de la mémoire résidente partagée (en pages de 4 Ko : 32 Mo) qui déclenche l'allègement du
/// bus ouvert. WARP, qui balaie l'espace d'adresses, gagne 22 Mo/s.
/// IRQ du coprocesseur (FERR#) et port qui la reconnaît (IGNNE#), sur un AT.
const FPU_IRQ: u8 = 13;
const FPU_CLEAR_BUSY: u16 = 0xF0;
/// Intervalle d'examen de FERR# : la boucle de #MF d'un programme figé ne fait aucune sortie.
const FERR_CHECK: Duration = Duration::from_millis(2);
const TRIM_GROWTH: u64 = 8192;

/// Pages résidentes partagées du processus (troisième champ de `/proc/self/statm`) : les pages du bus
/// ouvert y comptent, une fois par mappage.
fn shared_resident() -> Option<u64> {
    std::fs::read_to_string("/proc/self/statm").ok()?.split_whitespace().nth(2)?.parse().ok()
}
const SPIN_RETRIES: u32 = 6;

/// Écart maximal entre deux tours complets du haut de la boucle quand les
/// sorties passent par le chemin court (`Pc::resume`).
const FAST_PATH_MAX: Duration = Duration::from_micros(500);


/// Réveil avant le blanc vertical (`Pc::vga_poll`) : une dizaine de lignes.
const VBLANK_MARGIN: Duration = Duration::from_micros(300);

/// Instructions sans accès VRAM avant que l'interpréteur rende la main.
const IDLE_LIMIT: u64 = 256;
/// Instructions sans activité de la carte avant que le traducteur rende la
/// main : au-delà, une sortie évitée ne paie plus le surcoût du code
/// traduit sur le natif (≈ 0,5 ns par instruction contre ≈ 4 µs par sortie).
const JIT_IDLE: u64 = 8192;
/// Plafond d'instructions par rafale interprétée.
const BURST_BUDGET: u64 = 100_000;
/// Plafond d'une rafale traduite (≈ 20 ms au pire) : elle rend surtout la
/// main au signal du battement (`timer::kick_pending`), comme le vCPU ; un
/// plafond de 100 000 coupait les boucles de rendu de Doom toutes les
/// ≈ 150 µs (≈ 40 000 allers-retours avec le natif par timedemo).
const JIT_BUDGET: u64 = 10_000_000;

#[derive(Clone)]
pub struct Config {
    /// Mémoire étendue au-delà du premier Mo, en Ko.
    pub extended_kb: usize,
    /// Mémoire EMS en Ko (gardée côté hôte, en plus de la mémoire étendue).
    pub ems_kb: usize,
    /// XMS annoncée (INT 2Fh AX=43xxh) ; `--no-xms` la retire (démos qui refusent un gestionnaire XMS).
    pub xms: bool,
    /// Débit visé en MIPS ; `None` : vitesse native.
    pub mips: Option<f64>,
    /// Journal des interruptions servies par l'hôte.
    pub trace_int: bool,
    /// Ports d'E/S sans périphérique signalés.
    pub trace_io: bool,
    /// Rafales de l'interpréteur après une sortie MMIO (sinon : une sortie
    /// de VM par accès à la VRAM émulée ; `--no-interp`, pour mesurer).
    pub interp: bool,
    /// Traducteur dynamique pour le code 32 bits plat : automatique par
    /// défaut, forcé (`--jit`) ou coupé (`--no-jit`).
    pub jit: crate::jit::policy::Mode,
    /// Thread du vCPU en priorité temps réel quand le droit est présent
    /// (d'office ; `--no-realtime` le coupe).
    pub realtime: bool,
    /// VBE 2.0 avec framebuffer linéaire (sinon VBE 1.2, `--vbe1`).
    pub vbe2: bool,
    /// VBE 3.0 annoncé (`--vbe3`) : pour les programmes qui exigent cette version (Janina & Malila, Proxy 2001).
    pub vbe3: bool,
    /// Mémoire vidéo annoncée par le BIOS VBE, en Mo (`--vram` ; 16 par défaut, l'allocation reste de 16 Mo).
    pub vram_mb: u8,
    /// Modes « 16,8 millions de couleurs » de VBE 1.2 (10Fh, 112h, 115h, 118h) en 32 bits par point (`--truecolor 32`,
    /// comme les cartes S3 et Matrox PCI) au lieu de 24 (points de trois octets, par défaut).
    pub truecolor32: bool,
    /// Pas de modes 32 bits par point (`--truecolor 24-only`, carte « 16 M couleurs » en 24 bits seulement, comme
    /// beaucoup de cartes de 1996-1998) : absents de la liste et refusés par 4F01h/4F02h.
    pub no_vbe32: bool,
    /// Cède du temps à l'hôte pendant les séries de lectures du PIT (attente active sur le compteur) ; `--no-pit-yield` le coupe
    /// pour les programmes qui lisent le compteur comme source de hasard (UTOPIC : précalcul de 80 s au lieu de quelques secondes).
    pub pit_yield: bool,
    /// Fréquence du compteur que lit `RDTSC`, en MHz (`None` : celle de l'hôte).
    pub tsc_mhz: Option<u32>,
    /// Durée d'appui des touches avant leur relâchement.
    pub key_hold: Duration,
    /// Durée maximale d'exécution (diagnostic : registres affichés à l'arrêt).
    pub limit: Option<Duration>,
    /// Images de A:, B: et C: (`--fda`, `--fdb`, `--hda`) ; plusieurs pour
    /// A: (changement de disquette).
    pub disks: [Vec<std::path::PathBuf>; 3],
    /// Carte NE2000 et NAT en espace utilisateur (`--net`), avec les ports
    /// de l'hôte redirigés vers l'invité.
    pub net: Option<Vec<crate::net::Forward>>,
    /// Image du CD (lecteur ATAPI en maître du canal IDE secondaire).
    pub cdrom: Option<std::path::PathBuf>,
    /// Sound Blaster Pro au lieu de la SB16 (`--sb pro`).
    pub sb_pro: bool,
    /// Variables d'environnement du DOS intégré (`--set`).
    pub env: Vec<(String, String)>,
    /// ESS AudioDrive ES1688 (`--sb ess`) : compatible SB Pro, FM ESFM.
    pub sb_ess: bool,
    /// Gravis UltraSound en 240h, DMA 3, IRQ 7 (`ULTRASND`), en plus de la
    /// Sound Blaster.
    pub gus: bool,
    /// Base des ports de la GUS (`--gus-base`).
    pub gus_base: u16,
    /// `--also-sb` : la Sound Blaster reste présente avec la GUS (sinon `--gus` la remplace : un PC n'a qu'une carte son).
    pub also_sb: bool,
    /// Puce FM : OPL3 (SB Pro 2, SB16), OPL2, double OPL2 (SB Pro 1).
    pub opl: crate::opl::OplModel,
    /// Enregistrement de la musique MIDI (MPU-401) en fichier MIDI standard.
    pub midi_out: Option<std::path::PathBuf>,
    /// Banque du synthétiseur General MIDI sur OPL3 ; `None` : pas de synthèse.
    pub midi_bank: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self { extended_kb: 63 * 1024, ems_kb: 4096, xms: true, mips: None, trace_int: false, trace_io: false, interp: true, jit: crate::jit::policy::Mode::Auto, realtime: false, vbe2: true, vbe3: false, vram_mb: 16, truecolor32: false, no_vbe32: false, pit_yield: true, tsc_mhz: None, key_hold: KEY_HOLD, limit: None, disks: Default::default(), net: None, cdrom: None, sb_pro: false, env: Vec::new(), sb_ess: false, gus: false, gus_base: crate::gus::BASE, also_sb: false, opl: crate::opl::OplModel::Opl3, midi_out: None, midi_bank: Some(crate::midisynth::DEFAULT_BANK) }
    }
}

/// Accès MMIO vus par l'interpréteur : fenêtre VGA (logique des plans),
/// écritures en ROM (ignorées).
struct MmioBus<'a> {
    vga: &'a mut Vga,
    accesses: u64,
    reads: u64,
    /// Ports servis pendant une rafale (`IoBus::serves_in_burst`).
    io: Option<&'a mut IoBus>,
    port_accesses: u64,
    /// Traversée d'un choix de plan de lecture (`Access::PlaneRead`) :
    /// registres VGA servis ici, arrêt dès que la configuration en sort.
    plane_read: bool,
    // Sonde BARE86_JITPROBE : registres de plans servis pendant la rafale.
    probe: bool,
    plane_outs: u64,
    /// Minuterie et contrôleur d'interruptions (`Mmio::irq_waiting`, `Mmio::port_if_off`).
    timers: Option<(&'a RefCell<crate::pit::Pit>, &'a RefCell<crate::pic::Pic>)>,
}

// Sonde du traducteur dynamique (BARE86_JITPROBE, branche dyntrans) :
// après un `out 3C5h`, l'interpréteur continue en servant les registres
// de plans ; statistiques des rafales.
#[derive(Default)]
struct ProbeStats {
    bursts: u64,
    instructions: u64,
    outs: u64,
    /// Rafales par nombre de sorties 3C5h absorbées (0, 1, 2–9, 10–99, 100+).
    by_outs: [u64; 5],
    reasons: std::collections::BTreeMap<String, u64>,
}
static PROBE: std::sync::Mutex<Option<ProbeStats>> = std::sync::Mutex::new(None);
fn probe_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BARE86_JITPROBE").is_some())
}
static JIT_REPORT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
pub fn probe_report() {
    crate::jit::why::report();
    if let Some(r) = JIT_REPORT.lock().unwrap().as_ref() {
        eprintln!("[jit] {r}");
    }
    if let Some(p) = PROBE.lock().unwrap().as_ref() {
        eprintln!("[jitprobe] bursts {} instructions {} (avg {:.0}) outs3C5 {} (instr/out {:.1}) by_outs {:?}", p.bursts, p.instructions, p.instructions as f64 / p.bursts.max(1) as f64, p.outs, p.instructions as f64 / p.outs.max(1) as f64, p.by_outs);
        let mut v: Vec<_> = p.reasons.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        for (r, n) in v.iter().take(25) {
            eprintln!("[jitprobe]   {n:>9} {r}");
        }
    }
}

/// Bus de la sonde d'attente active (`interp::probe_spin`) : la VRAM et la
/// ROM sont signalées (la sonde échoue) sans être lues, pour ne pas toucher
/// aux verrous de la carte.
struct SpinBus;

impl Mmio for SpinBus {
    fn claims(&self, addr: u32, _write: bool) -> bool {
        let a = addr as usize;
        VGA_WINDOW.contains(&a) || ROM.contains(&a)
    }
    fn read8(&mut self, _addr: u32) -> u8 {
        0xFF
    }
    fn write8(&mut self, _addr: u32, _v: u8) {}
}

/// Ports d'index et de données du séquenceur et du contrôleur graphique.
fn vga_plane_port(port: u16) -> bool {
    matches!(port, 0x3C4 | 0x3C5 | 0x3CE | 0x3CF)
}

/// Les services de l'hôte travaillent dans la RAM : la partie d'un tampon qui tombe dans la fenêtre A0000 passe par
/// la carte vidéo, comme les accès du processeur. « Disgust » (Camorra) lit ses objets en A000.
fn video_part(at: usize, len: usize) -> std::ops::Range<usize> {
    let start = at.clamp(VGA_WINDOW.start, VGA_WINDOW.end);
    start..(at + len).clamp(start, VGA_WINDOW.end)
}

fn video_to_ram(vga: &RefCell<crate::vga::Vga>, mem: &crate::mem::GuestMem, part: std::ops::Range<usize>) {
    if !part.is_empty() {
        let mut vga = vga.borrow_mut();
        let bytes: Vec<u8> = part.clone().map(|a| vga.read(a - VGA_WINDOW.start)).collect();
        mem.write(part.start, &bytes);
    }
}

fn ram_to_video(vga: &RefCell<crate::vga::Vga>, mem: &crate::mem::GuestMem, part: std::ops::Range<usize>) {
    if !part.is_empty() {
        let mut vga = vga.borrow_mut();
        let mut bytes = vec![0; part.len()];
        mem.read(part.start, &mut bytes);
        for (a, b) in part.zip(bytes) {
            vga.write(a - VGA_WINDOW.start, b);
        }
        vga.touch();
    }
}

/// IRQ 0 échue : levée au PIC.
fn raise_due_irq0(pit: &RefCell<crate::pit::Pit>, pic: &RefCell<crate::pic::Pic>, now: Instant) {
    let mut pit = pit.borrow_mut();
    let masked = pic.borrow().irq0_masked();
    if let Some(due) = pit.next_irq0()
        && pit.take_irq0(now, masked)
    {
        pic.borrow_mut().raise(0);
        if !masked {
            crate::vga::irq0_taken(due, now);
        }
    }
}

/// Lecture du canal 0 du PIT interruptions coupées : comme sur la puce, l'IRQ 0 échue est déjà levée
/// (elle attend IF) et le compte est reparti. Interruptions ouvertes, il reste figé jusqu'à
/// l'acquittement (`Pit::ticks`) : la puce aurait déjà servi l'IRQ, chez nous elle ne part qu'après
/// la lecture. Le chronomètre de « Meep » lit le compte sous `cli`, puis son cumul après `popf` :
/// figé, le compte se combinait avec un cumul déjà avancé par l'IRQ, et l'heure reculait ensuite.
fn pit_read_with_interrupts_off(pit: &RefCell<crate::pit::Pit>, pic: &RefCell<crate::pic::Pic>) {
    let now = Instant::now();
    raise_due_irq0(pit, pic, now);
    pit.borrow_mut().show_raised_period(now);
}

/// Commande du PIT qui fige le compte du canal 0 : verrouillage (bits 7-6 à 0), ou relecture groupée
/// (C0h-FFh) du compte (bit 5 à 0) avec le canal 0 (bit 1).
fn pit_ch0_latch_cmd(port: u16, v: u32) -> bool {
    port == 0x43 && if v & 0xC0 == 0xC0 { v & 0x22 == 0x02 } else { v & 0xF0 == 0 }
}

/// Commande de verrouillage d'un compteur du PIT (43h, bits 5-4 à 0, hors relecture groupée) : sans effet
/// sur les échéances d'IRQ, contrairement aux changements de mode et aux écritures de compte.
fn pit_latch_cmd(port: u16, v: u32) -> bool {
    port == 0x43 && v & 0x30 == 0 && v & 0xC0 != 0xC0
}

/// Ports de la palette (DAC) : index d'écriture, de lecture, données.
fn vga_dac_port(port: u16) -> bool {
    matches!(port, 0x3C7..=0x3C9)
}

impl MmioBus<'_> {
    /// Port VGA servi directement pendant une rafale (la carte est déjà
    /// empruntée par le bus) : la palette en rafale ordinaire, les plans
    /// pendant la traversée d'un choix de plan de lecture.
    fn serves_vga(&self, port: u16) -> bool {
        (self.io.is_some() && vga_dac_port(port)) || ((self.plane_read || self.probe) && vga_plane_port(port))
    }
}

impl Mmio for MmioBus<'_> {
    fn claims(&self, addr: u32, write: bool) -> bool {
        let a = addr as usize;
        VGA_WINDOW.contains(&a) || (write && ROM.contains(&a))
    }
    fn read8(&mut self, addr: u32) -> u8 {
        self.accesses += 1;
        self.reads += 1;
        self.vga.read(addr as usize - VGA_WINDOW.start)
    }
    fn write8(&mut self, addr: u32, v: u8) {
        if VGA_WINDOW.contains(&(addr as usize)) {
            self.accesses += 1;
            self.vga.write(addr as usize - VGA_WINDOW.start, v);
        }
    }
    fn port_claims(&self, port: u16) -> bool {
        self.serves_vga(port) || self.io.as_ref().is_some_and(|io| io.serves_in_burst(port))
    }
    fn irq_waiting(&self) -> bool {
        self.timers.is_some_and(|(_, pic)| pic.borrow().pending().is_some())
    }
    fn port_if_off(&mut self, port: u16, out: Option<u32>) {
        if let Some((pit, pic)) = self.timers
            && out.map_or(port == 0x40, |v| pit_ch0_latch_cmd(port, v))
        {
            pit_read_with_interrupts_off(pit, pic);
        }
    }
    fn port_claims_if_off(&self, port: u16, out: Option<u32>) -> bool {
        self.io.is_some() && out.map_or(matches!(port, 0x40..=0x42), |v| pit_latch_cmd(port, v))
    }
    fn port_in(&mut self, port: u16, size: u8) -> u32 {
        self.port_accesses += 1;
        if crate::jit::why::on() {
            crate::jit::why::port(port);
        }
        if self.serves_vga(port) {
            let lo = u32::from(self.vga.port_read(port));
            return if size == 2 { lo | u32::from(self.vga.port_read(port + 1)) << 8 } else { lo };
        }
        let mut data = [0u8; 4];
        let n = usize::from(size);
        if let Some(io) = &mut self.io {
            io.read(port, size, &mut data[..n]);
        }
        u32::from_le_bytes(data)
    }
    fn port_out(&mut self, port: u16, size: u8, v: u32) {
        self.port_accesses += 1;
        if crate::jit::why::on() {
            crate::jit::why::port(port);
        }
        if self.serves_vga(port) {
            if port == 0x3C5 || (port == 0x3C4 && size == 2) {
                self.plane_outs += 1;
            }
            self.vga.port_write(port, v as u8);
            if size == 2 {
                self.vga.port_write(port + 1, (v >> 8) as u8);
            }
            return;
        }
        if let Some(io) = &mut self.io {
            io.write(port, size, &v.to_le_bytes()[..usize::from(size)]);
        }
    }
    fn stop(&self) -> bool {
        // Signal du battement (échéance d'une IRQ) : rendre la main comme
        // le code traduit. Sinon l'IRQ attend la fin de la rafale (jusqu'à
        // 100 000 instructions, plusieurs ms), et un programme qui
        // reprogramme le PIT à chaque IRQ (copper de Second Reality, trois
        // par trame) accumule ces retards : sa musique ralentissait de 10 à
        // 20 % dans les scènes en 16 bits à rafales interprétées.
        crate::timer::kick_pending() || self.plane_read && !matches!(self.vga.access(), Access::PlaneRead(_))
    }
    fn direct_write_window(&mut self) -> u64 {
        self.vga.direct_write_window().map_or(0, |p| p as u64)
    }
    fn direct_read_window(&mut self) -> u64 {
        self.vga.direct_read_window().map_or(0, |p| p as u64)
    }
    fn direct_read_at(&mut self, off: u32) {
        self.vga.direct_read_at(off as usize);
    }
    fn vram_mapping(&self) -> Option<(i32, u64, usize)> {
        Some(self.vga.vram_mapping())
    }
    fn plane_mask_fast(&mut self) -> Option<crate::vga::PlaneMaskFast> {
        if self.serves_vga(0x3C5) { self.vga.plane_mask_fast() } else { None }
    }
    fn activity(&self) -> u64 {
        self.accesses + self.port_accesses
    }
}

/// Suivi du mappage de la fenêtre A0000 (docs/JOURNAL.md, « décision sur la
/// mémoire vidéo ») : linéaire tout de suite, plan unique après
/// `MAP_THRESHOLD` accès émulés sans quitter le mode « un plan » (les
/// changements de plan ne remettent pas le compte à zéro), puis
/// maintenu d'un plan à l'autre : un changement de plan ne coûte que deux
/// copies de 64 Ko (scène de `Vram`), moins qu'une sortie MMIO.
#[derive(Default)]
struct WindowState {
    mapped: bool,
    /// Mappée en lecture seule (`Access::PlaneRead`).
    readonly: bool,
    /// Écritures émulées depuis le dernier choix d'un plan de lecture : la
    /// lecture seule est gardée en deçà de `RO_WRITE_LIMIT`.
    writes_since_read: u64,
    epoch: u64,
    emulated_in_epoch: u64,
    /// Lectures émulées dans cette configuration (plan de lecture ≠ plan écrit).
    reads_in_epoch: u64,
    /// Configurations successives en mode « un plan » (`emulated_in_epoch`
    /// les cumule alors).
    plane_streak: bool,
}

const MAP_THRESHOLD: u64 = 600;

/// Écritures tolérées en lecture seule après un choix de plan de lecture,
/// quand la traversée par l'interpréteur n'a pas suffi : un motif « plan lu
/// = p » puis « plan écrit = p » avec quelques copies reste en lecture
/// seule (pas deux remappages par plan) ; le rendu repasse en écriture.
const RO_WRITE_LIMIT: u64 = 1024;

#[derive(Default)]
pub struct Stats {
    pub exits: u64,
    pub mmio_exits: u64,
    pub interpreted: u64,
    /// Temps passé dans les rafales interprétées (ns) : avec `interpreted`,
    /// le coût moyen d'une instruction interprétée.
    pub interp_ns: u64,
    pub host_calls: u64,
    pub irqs: u64,
    /// Accès à la VRAM passés par la logique des plans (MMIO, interpréteur).
    pub vram_emulated: u64,
    /// Mappages et démappages de la fenêtre A0000.
    pub vram_maps: u64,
    pub vram_unmaps: u64,
    /// Changements de page de l'affichage (écritures du registre 0Ch du CRTC).
    pub page_flips: u64,
    /// Accès aux ports servis en rafale par l'interpréteur (sans sortie).
    pub burst_ports: u64,
    /// Temps cédés à l'hôte pendant une attente active sur le PIT.
    pub pit_yields: u64,
    /// Sommeils jusqu'au blanc vertical pendant une attente sur 3DAh.
    pub vga_yields: u64,
    pub kbd_yields: u64,
    /// Sommeils pendant une attente active sans sortie (`Pc::spin_check`).
    pub spin_sleeps: u64,
    /// Sorties servies par le chemin court (registres de plans).
    pub fast_exits: u64,
    /// Sorties sur les registres de plans (3C4h, 3C5h, 3CEh, 3CFh).
    pub plane_exits: u64,
    /// Rafales et instructions du traducteur dynamique, et parmi elles
    /// celles rendues à l'interpréteur ; engagements et retraits.
    pub jit_bursts: u64,
    pub jit_instructions: u64,
    /// Instructions des rafales du traducteur engagé passées à
    /// l'interpréteur (code qu'il ne traduit pas : mode réel, 16 bits).
    pub jit_interpreted: u64,
    pub jit_fallbacks: u64,
    pub jit_engagements: u64,
    pub jit_retreats: u64,
    /// Images échangées par Glide et par OpenGL (`grBufferSwap`,
    /// `wglSwapBuffers`).
    pub glide_swaps: u64,
    pub opengl_swaps: u64,
    /// Sorties d'E/S par port (lectures et écritures).
    pub io_ports: PortCounts,
    /// Retard de l'IRQ 0 entre son échéance et son acquittement par l'invité.
    pub irq0_latency: LatencyHistogram,
    /// Durée d'une passe du mélange son (GUS, Sound Blaster, CD, MIDI) dans le fil du processeur.
    pub mix_time: LatencyHistogram,
    /// Durée du rendu d'une image (fenêtre, vidéo, capture) dans le fil du processeur.
    pub render_time: LatencyHistogram,
}

/// Histogramme de latences, par tranches de largeur croissante (`LATENCY_EDGES_US`).
///
/// Il couvre les deux retards de l'émulation qui faussent le tempo : l'IRQ levée tard (sorties de VM
/// espacées, sommeil de l'hôte trop long) et l'IRQ levée mais injectée tard (sections `cli` étirées
/// par la préemption du vCPU, report). Celui que le programme crée lui-même par un `cli` long s'y
/// ajoute ; seuls des programmes qui coupent peu les interruptions le mesurent seul. Le lecteur MIDAS
/// arme son IRQ 0,5 ms avant la synchronisation verticale : au-delà, une trame est perdue.
#[derive(Default, Clone)]
pub struct LatencyHistogram {
    pub counts: [u64; LATENCY_EDGES_US.len() + 1],
    pub max_us: u64,
    pub sum_us: u64,
}

/// Bornes supérieures des tranches, en µs ; la dernière tranche est au-delà.
pub const LATENCY_EDGES_US: [u64; 10] = [10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 20000];

impl LatencyHistogram {
    pub fn add(&mut self, latency: Duration) {
        let us = latency.as_micros() as u64;
        let i = LATENCY_EDGES_US.iter().position(|&e| us < e).unwrap_or(LATENCY_EDGES_US.len());
        self.counts[i] += 1;
        self.max_us = self.max_us.max(us);
        self.sum_us += us;
    }

    pub fn total(&self) -> u64 {
        self.counts.iter().sum()
    }

    /// Nombre de latences d'au moins `us` µs (une borne de `LATENCY_EDGES_US`).
    pub fn at_least(&self, us: u64) -> u64 {
        let i = LATENCY_EDGES_US.iter().position(|&e| e == us).expect("borne de l'histogramme") + 1;
        self.counts[i..].iter().sum()
    }

    /// Borne supérieure (µs) de la tranche qui contient le quantile `q` (0..1) ; `None` au-delà de
    /// la dernière borne ou sans mesure.
    pub fn quantile_bound(&self, q: f64) -> Option<u64> {
        let total = self.total();
        if total == 0 {
            return None;
        }
        let target = (q * total as f64).ceil().max(1.0) as u64;
        let mut seen = 0;
        for (i, &c) in self.counts.iter().enumerate() {
            seen += c;
            if seen >= target {
                return LATENCY_EDGES_US.get(i).copied();
            }
        }
        None
    }
}

impl std::fmt::Debug for LatencyHistogram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let q = |q: f64| self.quantile_bound(q).map_or("more".to_string(), |b| format!("<{b}us"));
        let mean = self.sum_us.checked_div(self.total()).unwrap_or(0);
        write!(f, "n={} mean:{mean}us p50{} p99{} p999{} max:{}us >=500us:{}", self.total(), q(0.5), q(0.99), q(0.999), self.max_us, self.at_least(500))
    }
}

/// Compteur par port, indexé directement : incrémenté à chaque sortie d'E/S
/// (une table de hachage y coûtait un SipHash, ≈ 0,6 % du temps de Doom).
pub struct PortCounts(Box<[u64]>);

impl Default for PortCounts {
    fn default() -> Self {
        Self(vec![0; 0x10000].into_boxed_slice())
    }
}

impl PortCounts {
    pub fn add(&mut self, port: u16) {
        self.0[usize::from(port)] += 1;
    }
}

impl std::fmt::Debug for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ports: Vec<String> = self.top_ports(20).iter().map(|(p, c)| format!("{p:03X}h: {c}")).collect();
        f.debug_struct("Stats")
            .field("exits", &self.exits)
            .field("mmio_exits", &self.mmio_exits)
            .field("interpreted", &self.interpreted)
            .field("interp_ns", &self.interp_ns)
            .field("interp_ns_per_instruction", &format_args!("{:.1}", self.interp_ns as f64 / self.interpreted.max(1) as f64))
            .field("host_calls", &self.host_calls)
            .field("irqs", &self.irqs)
            .field("irq0_latency", &self.irq0_latency)
            .field("mix_time", &self.mix_time)
            .field("render_time", &self.render_time)
            .field("vram_emulated", &self.vram_emulated)
            .field("vram_maps", &self.vram_maps)
            .field("vram_unmaps", &self.vram_unmaps)
            .field("page_flips", &self.page_flips)
            .field("burst_ports", &self.burst_ports)
            .field("pit_yields", &self.pit_yields)
            .field("vga_yields", &self.vga_yields)
            .field("kbd_yields", &self.kbd_yields)
            .field("spin_sleeps", &self.spin_sleeps)
            .field("fast_exits", &self.fast_exits)
            .field("plane_exits", &self.plane_exits)
            .field("jit_bursts", &self.jit_bursts)
            .field("jit_instructions", &self.jit_instructions)
            .field("jit_interpreted", &self.jit_interpreted)
            .field("jit_fallbacks", &self.jit_fallbacks)
            .field("jit_engagements", &self.jit_engagements)
            .field("jit_retreats", &self.jit_retreats)
            .field("glide_swaps", &self.glide_swaps)
            .field("opengl_swaps", &self.opengl_swaps)
            .field("io_ports", &ports)
            .finish()
    }
}

impl Stats {
    /// Les `n` ports les plus sollicités, du plus au moins fréquent.
    pub fn top_ports(&self, n: usize) -> Vec<(u16, u64)> {
        let mut v: Vec<_> = (0..=u16::MAX).map(|p| (p, self.io_ports.0[usize::from(p)])).filter(|&(_, c)| c > 0).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.truncate(n);
        v
    }
}

pub enum Event {
    /// Le programme s'est terminé (code de sortie).
    Exit(u8),
    /// Fin d'un pas (pas à pas).
    Step,
    /// Point d'arrêt matériel (`BARE86_HWBP`) atteint, sous le débogueur.
    Breakpoint,
}

/// Fil d'écriture des captures périodiques (`--shot-every`). La compression et l'écriture d'un PNG prennent des
/// millisecondes (davantage sur un disque USB) : faites dans le fil du processeur, elles arrêtaient le programme à
/// chaque capture, et « Phenotype » (Wired 95, GUS) s'y figeait six fois sur six à une image toutes les 2 s (2026-12-26).
#[derive(Default)]
struct ShotWriter(Option<(std::sync::mpsc::Sender<Shot>, std::thread::JoinHandle<()>)>);

type Shot = (String, Image);

impl ShotWriter {
    fn push(&mut self, path: String, image: Image) {
        let (tx, _) = self.0.get_or_insert_with(|| {
            let (tx, rx) = std::sync::mpsc::channel::<Shot>();
            let thread = std::thread::spawn(move || {
                for (path, image) in rx {
                    if let Some((w, h, px)) = image.into_pixels()
                        && let Err(e) = std::fs::write(&path, crate::render::png(w, h, &px))
                    {
                        eprintln!("{path}: {e}");
                    }
                }
            });
            (tx, thread)
        });
        // Le fil ne s'arrête qu'à la fermeture du canal : l'envoi ne peut pas échouer.
        let _ = tx.send((path, image));
    }
}

/// Les captures en attente sont écrites avant la fin.
impl Drop for ShotWriter {
    fn drop(&mut self) {
        if let Some((tx, thread)) = self.0.take() {
            drop(tx);
            let _ = thread.join();
        }
    }
}

pub struct Pc<B: Backend = KvmVm> {
    pub vm: B,
    /// Le point d'arrêt matériel arrête `resume` (débogueur, commande `g`).
    pub stop_at_breakpoint: bool,
    /// Session arrêtée pour relancer le programme avec la DirectDraw de wine9x (`--ddraw auto`, Direct3D demandé).
    pub restart_wine_ddraw: bool,
    pub io: IoBus,
    pub host: Host,
    pub stats: Stats,
    bios: Bios,
    dos: dos::Dos,
    vga: Rc<RefCell<Vga>>,
    window: WindowState,
    throttle: Option<Throttle>,
    pic: Rc<RefCell<Pic>>,
    pit: Rc<RefCell<Pit>>,
    heartbeat: Heartbeat,
    kbc: Rc<RefCell<Kbc>>,
    xms: crate::xms::Xms,
    dma: Rc<RefCell<crate::dma::Dma>>,
    gameport: Rc<RefCell<crate::gameport::Gameport>>,
    sb: Rc<RefCell<crate::sb16::Sb16>>,
    gus: Option<Rc<RefCell<crate::gus::Gus>>>,
    /// Horloge temps réel : interruption périodique (IRQ 8).
    rtc: Rc<RefCell<crate::rtc::Rtc>>,
    opl: Rc<RefCell<crate::opl::Opl>>,
    mixer: crate::audio::Mixer,
    ems: crate::ems::Ems,
    /// Scancodes en route vers le 8042, livrés au rythme d'une frappe.
    keys: VecDeque<u8>,
    last_scancode: Option<Instant>,
    /// Dernier appui livré (son relâchement attend KEY_HOLD).
    last_made: Option<u8>,
    /// Touches enfoncées (scancode, 100h pour E0h), pour écarter la
    /// répétition automatique sous HX ; préfixe E0h reçu en attente.
    keys_down: Vec<u16>,
    key_e0: bool,
    /// Le programme attend une touche (appel repris après HLT).
    waiting_key: bool,
    /// Fin de l'entrée constatée, tout étant lu : début du délai de grâce.
    drained_at: Option<Instant>,
    /// Le programme a scruté le clavier depuis (délai de grâce applicable).
    polled_after_drain: bool,
    /// Pause d'un script en cours : pas de nouvelle entrée avant.
    input_paused_until: Option<Instant>,
    /// Script en attente d'un texte à l'écran (`{until:…}`), et dernier examen.
    until_text: Option<(String, Instant)>,
    font: Option<std::sync::Arc<crate::font::Font>>,
    /// Glide (3dfx) servi par l'hôte, créé au premier appel de la DLL.
    glide: std::cell::RefCell<Option<Box<crate::glide::Glide>>>,
    /// OpenGL 1.1 servi par l'hôte, créé au premier appel de la DLL.
    opengl: std::cell::RefCell<Option<Box<crate::opengl::OpenGl>>>,
    /// Échanges d'image (OpenGL, Glide) qui attendent le balayage.
    swap_waits: Vec<SwapWait>,
    /// Décodage vidéo servi par l'hôte (`vcodec`), pour l'AVIFIL32.DLL de HX.
    vcodec: std::cell::RefCell<crate::vcodec::Vcodec>,
    started: Instant,
    limit: Option<Duration>,
    last_frame: Option<Instant>,
    /// Page texte telle que l'ont laissée les services de l'hôte (BIOS,
    /// DOS : toute la sortie texte passe par eux) ; `None` une fois un
    /// écran texte écrit directement par le programme repéré.
    text_shadow: Option<Vec<u8>>,
    /// Le programme écrit lui-même son écran texte (menu, installateur) :
    /// la fenêtre de `--window-auto` est montrée comme pour un mode graphique.
    text_ui: bool,
    /// Enregistrement vidéo (`--video`).
    video: Option<crate::video::VideoOut>,
    /// Durée d'un rendu d'image (`frame`) : monte vite au plus grand récent, redescend lentement. `render_now` en tient compte.
    render_cost: std::cell::Cell<Duration>,
    /// Durées des rendus (`frame` ne prend que `&self`), reportées dans `stats`.
    render_times: std::cell::RefCell<LatencyHistogram>,
    /// Branchement du son de la session sur l'enregistrement vidéo.
    audio_tap: crate::audio::AudioTap,
    /// Écriture des captures périodiques hors du fil du processeur.
    shot_writer: ShotWriter,
    /// Captures périodiques (`--shot-every`) : base du nom (sans `.png`),
    /// période, prochaine échéance.
    shots: Option<(String, Duration, Instant)>,
    /// Dernier rafraîchissement de l'écran du terminal.
    last_render: Option<Instant>,
    /// Pas à pas en cours : pas d'interruption injectée entre deux pas.
    stepping: bool,
    /// Dernier coup d'œil à la mémoire résidente partagée, et sa valeur après le dernier allègement
    /// des pages du bus ouvert (`Backend::trim_open_bus`).
    last_trim: Instant,
    trim_shared: u64,
    interp: bool,
    /// Traducteur dynamique (`--jit`), créé au premier usage.
    jit: Option<crate::jit::Jit>,
    jit_policy: crate::jit::policy::Policy,
    /// Sorties sur 3C5h à laisser passer sans traducteur, après une rafale
    /// qui n'a rien pu exécuter (mode non éligible : code 16 bits…).
    jit_backoff: u32,
    trace_int: bool,
    /// `--trace-int` : l'appel en cours est un AX=4F01h (VBE), dont on montre le bloc rendu.
    trace_vbe_info: Option<()>,
    /// Services non gérés déjà signalés (vecteur, AH).
    unhandled: BTreeSet<(u8, u8)>,
    /// Opcodes invalides (INT 06h) servis d'affilée sans autre service : l'invité rejoue la même faute sans fin.
    /// Remis à zéro dès qu'un autre vecteur est servi.
    ud_streak: u32,
    /// État de la porte A20 appliqué aux slots mémoire.
    a20: Option<bool>,
    /// Scrutation du clavier à vide (INT 16h AH=01h/11h sans touche) : début
    /// de la série et dernier appel.
    idle_polls: Option<(Instant, Instant)>,
    /// Échantillons de CS:IP de l'invité au battement (`BARE86_PROFILE_IP=1`), par bloc de 16 octets.
    ip_profile: Option<BTreeMap<u32, u32>>,
    /// Mesures du profil prises interruptions interdites (IF = 0) : un `cli` long retarde l'IRQ 0.
    ip_profile_if_off: u32,
    /// Scrutation du compteur du PIT : début de la série et dernière lecture.
    pit_polls: Option<(Instant, Instant, u16)>,
    pit_yield: bool,
    key_hold: Duration,
    xms_on: bool,
    /// Scrutation du registre d'état VGA sans autre écriture sur un port :
    /// début de la série et dernière lecture.
    vga_polls: Option<(Instant, Instant)>,
    kbd_polls: Option<KbdPolls>,
    /// Sondes d'attente active encore permises après un échec (`spin_check`).
    spin_retries: u32,
    /// Début du report d'une IRQ pendant un passage au mode protégé inachevé (`Pc::cs_in_transition`).
    cs_deferred_since: Option<Instant>,
    /// CS (sélecteur, base) resté différent de son descripteur au-delà de `CS_TRANSITION_MAX` : pas un
    /// passage, plus de report pour lui.
    cs_stale_kept: Option<(u16, u32)>,
    /// Échéance pour laquelle le réveil ponctuel est armé (`Heartbeat::wake_in`).
    wake_armed: Option<Instant>,
    /// IRQ 13 demandée par FERR# (erreur x87 en mode PC, CR0.NE = 0), jusqu'à l'écriture du port F0h.
    ferr: bool,
    /// Dernier examen de FERR# (`FERR_CHECK`).
    ferr_checked: Instant,
    /// La sortie précédente permet le chemin court (`resume`), et dernier
    /// tour complet du haut de la boucle.
    fast_next: bool,
    last_full: Instant,
    /// `BARE86_WATCH=lin` (diagnostic) : mot de 4 octets surveillé à chaque sortie ; un changement est signalé avec
    /// la sortie précédente (une écriture de l'hôte, invisible des points d'arrêt matériels de l'invité).
    watch: Option<(u32, Option<u32>, String, Option<usize>)>,
    /// Souris PS/2 de l'interface du BIOS (vrai DOS).
    ps2: crate::mouse::Ps2,
    /// DOS fourni par l'hôte ; faux après un démarrage sur image disque.
    dos_hle: bool,
    /// Lecteur de démarrage (redémarrages à chaud).
    boot_drive: u8,
    /// Tailles de la mémoire (octets) et de l'EMS (Ko), pour un redémarrage.
    mem_size: usize,
    ems_kb: usize,
    /// Synthétiseur General MIDI sur OPL3 (derrière la MPU-401).
    midi: Option<crate::midisynth::SharedSynth>,
    /// Disque compact et lecture de ses pistes audio.
    cd: Option<(crate::cdrom::SharedDisc, crate::cdrom::SharedPlayer)>,
    /// Canal IDE secondaire et son lecteur de CD.
    ide: Option<Rc<RefCell<crate::ide::Ide>>>,
    /// Carte réseau et lien avec le thread réseau.
    nic: Option<(Rc<RefCell<crate::ne2000::Ne2000>>, crate::net::NetLink)>,
}

impl Pc<KvmVm> {
    pub fn new(cfg: &Config, host: Host) -> Result<Self> {
        let size = 0x10_0000 + cfg.extended_kb * 1024;
        let r = |start, end, readonly| Region { start, end, readonly };
        let layout = [
            r(0, VGA_WINDOW.start, false),
            r(VGA_WINDOW.end, ROM.start, false),
            r(ROM.start, ROM.end, true),
            // La HMA a son propre slot (porte A20, `Backend::set_a20`).
            r(crate::kvm::HMA.end, size, false),
        ];
        let vm = KvmVm::with_layout(size, &layout)?;
        if let Some(mhz) = cfg.tsc_mhz {
            vm.set_tsc_mhz(mhz)?;
        }
        Self::with_backend(vm, cfg, host)
    }
}

impl<B: Backend> Pc<B> {
    pub fn with_backend(vm: B, cfg: &Config, mut host: Host) -> Result<Self> {
        let audio_tap = crate::audio::AudioTap::default();
        let sink = crate::audio::TeeSink { inner: std::mem::replace(&mut host.audio, Box::new(crate::host::NullAudio::default())), tap: audio_tap.clone() };
        let mixer = crate::audio::Mixer::new(Box::new(sink), cfg.opl);
        let vga = Rc::new(RefCell::new(Vga::new()?));
        let mut bios = Bios::new(cfg.extended_kb, vga.clone());
        bios.vbe2 = cfg.vbe2;
        bios.vbe3 = cfg.vbe3 && cfg.vbe2;
        bios.vram = usize::from(cfg.vram_mb) << 20;
        bios.truecolor32 = cfg.truecolor32;
        bios.no_vbe32 = cfg.no_vbe32;
        bios.disks = crate::disk::Disks::open(&cfg.disks)?;
        // Sans XMS (comme un DOS sans HIMEM), INT 15h AH=88h annonce la mémoire étendue.
        bios.host_memory = cfg.xms;
        bios.install(vm.mem());
        let mut dos = dos::Dos::new();
        dos.sb_pro = cfg.sb_pro || cfg.sb_ess;
        dos.no_blaster = cfg.gus && !cfg.also_sb;
        dos.set_ems(cfg.ems_kb > 0);
        if cfg.ems_kb == 0 {
            // Sans EMS, vecteur INT 67h nul, comme sous un DOS sans EMM386 (quiet, Scenest 95, n'accepte que cela).
            vm.mem().write_u32(0x67 * 4, 0);
        }
        dos.env = cfg.env.clone();
        if cfg.gus {
            // Avant celles de `--set`, qui peuvent les remplacer.
            dos.env.insert(0, ("ULTRADIR".into(), "C:\\ULTRASND".into()));
            dos.env.insert(0, ("ULTRASND".into(), crate::gus::ultrasnd(cfg.gus_base)));
        }
        dos.boot(vm.mem());
        // Compteur refusé par le noyau : pleine vitesse, avec l'explication.
        let throttle = match cfg.mips.map(Throttle::new).transpose() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{}", crate::throttle::explain(&e));
                None
            }
        };
        let mut io = IoBus::default();
        io.trace = cfg.trace_io;
        // Port de diagnostic POST, utilisé aussi comme temporisation.
        io.map(0x80..=0x80, Box::new(crate::io::Sink));
        let cd = match &cfg.cdrom {
            Some(path) => {
                let disc = std::sync::Arc::new(crate::cdrom::Disc::open(path)?);
                let player = crate::cdrom::Player::new(Some(disc.clone())).shared();
                Some((disc, player))
            }
            None => None,
        };
        let ide = match &cd {
            Some((disc, player)) => {
                let ide = crate::ide::Ide::new(crate::cdrom::Drive::new(Some(disc.clone()), player.clone())).shared();
                io.map(crate::ide::BASE..=crate::ide::BASE + 7, Box::new(crate::ide::IdePorts(ide.clone())));
                io.map(crate::ide::CONTROL..=crate::ide::CONTROL, Box::new(crate::ide::IdePorts(ide.clone())));
                Some(ide)
            }
            None => None,
        };
        for base in [0x1F0u16, 0x170, 0x1E8, 0x168] {
            if !(ide.is_some() && base == crate::ide::BASE) {
                io.map(base..=base + 7, Box::new(crate::io::NoIde));
            }
        }
        let pic = Pic::new().shared();
        io.map(0x20..=0x21, Box::new(PicPorts(pic.clone())));
        io.map(0xA0..=0xA1, Box::new(PicPorts(pic.clone())));
        let pit = Pit::new().shared();
        io.map(0x40..=0x43, Box::new(PitPorts(pit.clone())));
        io.map(0x61..=0x61, Box::new(PitPorts(pit.clone())));
        // Avant les minuteurs : ce thread est celui du vCPU.
        if cfg.realtime {
            crate::realtime::enable();
        }
        let heartbeat = Heartbeat::new(heartbeat_period(pit.borrow().irq0_period()))?;
        let rtc = Rc::new(RefCell::new(crate::rtc::Rtc::new(cfg.extended_kb)));
        io.map(0x70..=0x71, Box::new(crate::rtc::RtcPorts(rtc.clone())));
        bios.clock = Some((pic.clone(), rtc.clone()));
        io.map(0x3B4..=0x3BA, Box::new(VgaPorts(vga.clone())));
        io.map(0x3C0..=0x3DF, Box::new(VgaPorts(vga.clone())));
        // Interface VBE 2.0 en mode protégé (code de la ROM).
        io.map(crate::vga::VBE_PM_WINDOW..=crate::vga::VBE_PM_START_HI + 1, Box::new(VgaPorts(vga.clone())));
        let kbc = Kbc::new().shared();
        io.map(0x60..=0x60, Box::new(KbcPorts(kbc.clone())));
        io.map(0x64..=0x64, Box::new(KbcPorts(kbc.clone())));
        io.map(0x92..=0x92, Box::new(KbcPorts(kbc.clone())));
        let gameport = Rc::new(RefCell::new(crate::gameport::Gameport::new()));
        io.map(0x201..=0x201, Box::new(crate::gameport::GameportPorts(gameport.clone())));
        let dma = crate::dma::Dma::new().shared();
        io.map(0x00..=0x0F, Box::new(crate::dma::DmaPorts(dma.clone())));
        io.map(0x81..=0x8F, Box::new(crate::dma::DmaPorts(dma.clone())));
        io.map(0xC0..=0xDF, Box::new(crate::dma::DmaPorts(dma.clone())));
        let sb = Rc::new(RefCell::new(crate::sb16::Sb16::new()));
        sb.borrow_mut().pro = cfg.sb_pro || cfg.sb_ess;
        sb.borrow_mut().ess = cfg.sb_ess;
        // Interface MIDI MPU-401 (UART), comme sur la SB16.
        // Sorties : synthétiseur General MIDI sur OPL3, enregistrement.
        let mut sinks: Vec<Box<dyn crate::mpu401::MidiSink>> = Vec::new();
        let midi = match cfg.midi_bank {
            Some(bank) => {
                let synth = crate::midisynth::Synth::new(crate::audio::RATE, bank)?.shared();
                sinks.push(Box::new(crate::midisynth::SynthSink(synth.clone())));
                Some(synth)
            }
            None => None,
        };
        if let Some(p) = &cfg.midi_out {
            sinks.push(Box::new(crate::mpu401::MidiFile::create(p).map_err(|e| format!("{} : {e}", p.display()))?));
        }
        let mpu = crate::mpu401::Mpu401::new(sinks).shared();
        io.map(crate::mpu401::BASE..=crate::mpu401::BASE + 1, Box::new(crate::mpu401::MpuPorts(mpu)));
        // La GUS est mappée avant la SB16 et la FM : à 220h (`--gus-base 220`) elle prend les ports en commun (la première
        // correspondance gagne ; 220h, 226h, 228h–22Bh).
        let gus = cfg.gus.then(|| {
            let mut gus = crate::gus::Gus::new();
            gus.base = cfg.gus_base;
            let g = Rc::new(RefCell::new(gus));
            let b = cfg.gus_base;
            for ports in [b..=b, b + 6..=b + 6, b + 8..=b + 0x0B, b + 0x102..=b + 0x107] {
                io.map(ports, Box::new(crate::gus::GusPorts(g.clone())));
            }
            // Registres des voix et mémoire de la carte (chargement des
            // échantillons octet par octet par 3x7 : des centaines de
            // milliers d'accès) servis en rafale par l'interpréteur.
            io.burst_on(b + 0x102..=b + 0x107, true);
            // Port de base : sa lecture sert d'attente aux lecteurs (mindphas : douze par voix). Hors rafale,
            // chacune sortait de la VM, et le gestionnaire dépassait sa période.
            io.burst_on(b..=b, false);
            g
        });
        // DSP et mixeur ; 228h–229h reviennent à la FM.
        // Une seule carte son : avec `--gus`, la Sound Blaster (DSP, mixeur, FM) n'existe pas, sauf `--also-sb`.
        let sb_on = !cfg.gus || cfg.also_sb;
        if sb_on {
            io.map(crate::sb16::BASE + 4..=crate::sb16::BASE + 7, Box::new(crate::sb16::Sb16Ports(sb.clone())));
            io.map(crate::sb16::BASE + 0x0A..=crate::sb16::BASE + 0x0F, Box::new(crate::sb16::Sb16Ports(sb.clone())));
            // Servis pendant une rafale (sans en déclencher) : les boucles de
            // détection qui scrutent le DSP restent dans l'interpréteur.
            io.burst_on(crate::sb16::BASE + 4..=crate::sb16::BASE + 7, false);
            io.burst_on(crate::sb16::BASE + 0x0A..=crate::sb16::BASE + 0x0F, false);
        }
        let opl = Rc::new(RefCell::new(crate::opl::Opl::new()));
        opl.borrow_mut().model = cfg.opl;
        let fm_ports: &[std::ops::RangeInclusive<u16>] = if sb_on { &[0x388..=0x38B, crate::sb16::BASE..=crate::sb16::BASE + 3, crate::sb16::BASE + 8..=crate::sb16::BASE + 9] } else { &[] };
        for ports in fm_ports.iter().cloned() {
            io.map(ports.clone(), Box::new(crate::opl::OplPorts(opl.clone())));
            // Les pilotes FM attendent après chaque écriture en relisant
            // l'état (≈ 35 lectures, temporisation AdLib) : une sortie de VM
            // chacune allongeait le gestionnaire de la musique au-delà de la
            // période de l'IRQ 0 (Doom : musique 1,3 % trop lente). Servis
            // en rafale par l'interpréteur.
            io.burst_on(ports, true);
        }
        let nic = match &cfg.net {
            Some(forwards) => {
                let nic = crate::ne2000::Ne2000::new().shared();
                let base = crate::ne2000::BASE;
                io.map(base..=base + 0x1F, Box::new(crate::ne2000::Ne2000Ports(nic.clone())));
                // Le pilote enchaîne les accès aux registres, entrecoupés de
                // lectures de 61h (temporisation du bus ISA).
                io.burst_on(base..=base + 0x1F, true);
                io.burst_on(0x61..=0x61, false);
                // Masque et fin d'interruption de son gestionnaire d'IRQ.
                io.burst_on(0x20..=0x21, false);
                io.burst_on(0xA0..=0xA1, false);
                Some((nic, crate::net::NetLink::start(forwards).map_err(|e| format!("network: {e}"))?))
            }
            None => None,
        };
        let mut pc = Self {
            midi,
            cd,
            ide,
            nic,
            vm,
            io,
            host,
            stats: Stats::default(),
            bios,
            dos,
            vga,
            window: WindowState::default(),
            throttle,
            pic,
            pit,
            heartbeat,
            kbc,
            xms: crate::xms::Xms::new(0x10_0000 + cfg.extended_kb * 1024),
            dma,
            gameport,
            sb,
            gus,
            rtc,
            opl,
            mixer,
            ems: crate::ems::Ems::new(cfg.ems_kb),
            keys: VecDeque::new(),
            last_scancode: None,
            last_made: None,
            keys_down: Vec::new(),
            key_e0: false,
            waiting_key: false,
            drained_at: None,
            polled_after_drain: false,
            last_render: None,
            font: None,
            glide: std::cell::RefCell::new(None),
            opengl: std::cell::RefCell::new(None),
            swap_waits: Vec::new(),
            vcodec: std::cell::RefCell::new(Default::default()),
            started: Instant::now(),
            limit: cfg.limit,
            last_frame: None,
            text_shadow: None,
            text_ui: false,
            video: None,
            render_cost: std::cell::Cell::new(Duration::from_micros(300)),
            render_times: Default::default(),
            audio_tap,
            shot_writer: ShotWriter::default(),
            shots: None,
            input_paused_until: None,
            until_text: None,
            stepping: false,
            last_trim: Instant::now(),
            trim_shared: shared_resident().unwrap_or(0),
            stop_at_breakpoint: false,
            restart_wine_ddraw: false,
            trace_int: cfg.trace_int,
            trace_vbe_info: None,
            interp: cfg.interp,
            jit: None,
            // BARE86_JIT (diagnostics) force le traducteur.
            jit_policy: crate::jit::policy::Policy::new(
                if std::env::var_os("BARE86_JIT").is_some() { crate::jit::policy::Mode::On } else { cfg.jit },
                Instant::now(),
            ),
            jit_backoff: 0,
            unhandled: BTreeSet::new(),
            ud_streak: 0,
            a20: None,
            idle_polls: None,
            ip_profile: std::env::var_os("BARE86_PROFILE_IP").map(|_| BTreeMap::new()),
            ip_profile_if_off: 0,
            pit_polls: None,
            pit_yield: cfg.pit_yield,
            key_hold: cfg.key_hold,
            xms_on: cfg.xms,
            vga_polls: None,
            kbd_polls: None,
            spin_retries: 0,
            cs_deferred_since: None,
            cs_stale_kept: None,
            wake_armed: None,
            ferr: false,
            ferr_checked: Instant::now(),
            fast_next: false,
            last_full: Instant::now(),
            watch: std::env::var("BARE86_WATCH").ok().and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()).map(|a| (a, None, String::new(), None)),
            ps2: Default::default(),
            dos_hle: true,
            boot_drive: 0,
            mem_size: 0x10_0000 + cfg.extended_kb * 1024,
            ems_kb: cfg.ems_kb,
        };
        pc.sync_a20()?;
        let fb = pc.vga.borrow().fb_host_addr();
        pc.vm.map_lfb(fb, crate::vga::FB_SIZE)?;
        Ok(pc)
    }

    /// Monte un répertoire hôte comme lecteur (0 = A:).
    pub fn mount(&mut self, drive: u8, root: std::path::PathBuf) {
        self.dos.mount(drive, root);
    }

    /// Disquette ou CD choisi dans le menu.
    fn media_event(&mut self, e: InputEvent) {
        match e {
            InputEvent::InsertFloppy(path) => {
                if let Err(e) = self.bios.disks.insert_floppy(&path) {
                    eprintln!("[disk] {e}");
                }
            }
            InputEvent::Record(settings) => {
                self.video = None;
                if let Some(s) = settings
                    && let Err(e) = self.record_video(&s)
                {
                    eprintln!("{e}");
                }
            }
            InputEvent::InsertCd(path) => {
                if let Err(e) = self.change_cd(path.as_deref()) {
                    eprintln!("[cd] {e}");
                }
            }
            _ => {}
        }
    }

    /// Change le disque du lecteur (ou l'éjecte) : lecteur ATAPI, musique,
    /// et D: du DOS intégré s'il est monté. Le programme l'apprend comme sur
    /// un vrai lecteur (UNIT ATTENTION, MSCDEX IOCTL 9).
    pub fn change_cd(&mut self, image: Option<&std::path::Path>) -> Result<()> {
        let Some((_, player)) = &self.cd else { return Err("no CD drive (--cdrom option at startup)".into()) };
        let disc = image.map(crate::cdrom::Disc::open).transpose()?.map(std::sync::Arc::new);
        let player = player.clone();
        {
            let mut p = player.borrow_mut();
            p.stop();
            p.disc = disc.clone();
        }
        if let Some(ide) = &self.ide {
            ide.borrow_mut().drive_mut().insert(disc.clone());
        }
        self.dos.change_cd(disc.clone())?;
        if let (Some(d), Some(cd)) = (disc, self.cd.as_mut()) {
            cd.0 = d;
        }
        match image {
            Some(p) => eprintln!("[cd] {}", p.display()),
            None => eprintln!("[cd] disc ejected"),
        }
        Ok(())
    }

    /// Monte une image ISO comme lecteur de CD du DOS intégré (MSCDEX).
    pub fn mount_cd(&mut self, drive: u8) -> Result<()> {
        let (disc, player) = self.cd.clone().ok_or("no CD image (--cdrom)")?;
        self.dos.mount_cd(self.vm.mem(), drive, disc, player).map_err(Into::into)
    }

    /// Charge un programme en mémoire sous le nom DOS `path` (sans disque).
    #[cfg(test)]
    pub fn load_image(&mut self, image: &[u8], path: &[u8], tail: &[u8]) -> Result<()> {
        let cpu = self.dos.start_image(self.vm.mem(), image, path, tail)?;
        self.vm.set_state(&cpu)
    }

    #[cfg(test)]
    pub fn load_com(&mut self, image: &[u8]) -> Result<()> {
        self.load_image(image, b"C:\\PROGRAM.COM", b"")
    }

    /// Chemin DOS d'un fichier hôte situé sous un lecteur monté.
    pub fn dos_path_of(&self, host: &std::path::Path) -> Option<Vec<u8>> {
        self.dos.dos_path_of(host)
    }

    /// Répertoire courant du DOS intégré.
    pub fn chdir(&mut self, path: &[u8]) -> std::result::Result<(), u16> {
        self.dos.chdir(path)
    }

    /// Hôte DPMI de HX (`HDPMI32 -r`) chargé en résident, comme un
    /// `AUTOEXEC.BAT` le ferait : pour les programmes qui exigent un hôte
    /// DPMI 32 bits (`--dpmi`). HX est monté en Z: (téléchargé au besoin).
    pub fn load_dpmi_host(&mut self) -> Result<()> {
        let dir = crate::runtime::hx_dir_or_install()?;
        self.dos.mount(crate::dos::HX_DRIVE, dir);
        self.load_program(b"Z:\\BIN\\HDPMI32.EXE", b" -r")?;
        // Resté résident (INT 21h AH=31h, code de sortie 1).
        self.run()?;
        Ok(())
    }

    /// Charge un programme d'un lecteur monté (« C:\\JEU.EXE »).
    pub fn load_program(&mut self, path: &[u8], tail: &[u8]) -> Result<()> {
        let cpu = self.dos.start(self.vm.mem(), path, tail)?;
        self.vm.set_state(&cpu)
    }

    /// Démarre sur l'image du lecteur `drive` (00h = A:, 80h = C:) comme un
    /// BIOS : secteur d'amorce en 0000:7C00, DL = lecteur. Le DOS de l'hôte
    /// s'efface ; XMS, EMS, souris, VBE et son restent servis par l'hôte.
    pub fn boot_disk(&mut self, drive: u8) -> Result<()> {
        let sector = self.bios.disks.boot_sector(drive)?;
        self.dos_hle = false;
        self.boot_drive = drive;
        // XMS et EMS de l'hôte retirées : le noyau d'un vrai DOS ne renvoie
        // pas l'INT 2Fh au BIOS, et JEMMEX refuse une EMS déjà présente.
        self.bios.host_memory = false;
        let mem = self.vm.mem();
        mem.write_u16(0x67 * 4, 0x67 * 16);
        mem.write_u16(0x67 * 4 + 2, ROM_SEG);
        // Souris PS/2 annoncée (bit 2 du mot d'équipement) : INT 15h AH=C2h.
        mem.write_u16(bios::bda::EQUIPMENT, mem.read_u16(bios::bda::EQUIPMENT) | 4);
        mem.fill(0x500, 0xA_0000 - 0x500, 0);
        mem.write(0x7C00, &sector);
        let mut cpu = crate::interp::Cpu::real_mode(0, 0x7C00, 0x7C00);
        cpu.set_lo(crate::hle::DX, drive);
        self.vm.set_state(&cpu)
    }

    /// Redémarrage (INT 19h, saut en FFFF:0000, 8042, port 92h, triple
    /// faute) : machine remise à neuf, puis amorçage sur le même lecteur.
    /// Sous le DOS de l'hôte, la session s'arrête.
    fn reboot(&mut self) -> Result<Option<u8>> {
        self.kbc.borrow_mut().reset = false;
        if self.dos_hle {
            return Ok(Some(0));
        }
        eprintln!("[boot] reboot");
        self.vm.reset_cpu()?;
        let mem = self.vm.mem();
        mem.fill(0, 0xA_0000, 0);
        self.bios.install(mem);
        self.xms = crate::xms::Xms::new(self.mem_size);
        self.ems = crate::ems::Ems::new(self.ems_kb);
        *self.pic.borrow_mut() = Pic::new();
        *self.pit.borrow_mut() = Pit::new();
        self.rtc.borrow_mut().reset();
        self.ps2 = Default::default();
        self.kbc.borrow_mut().set_a20(false);
        self.sync_a20()?;
        self.boot_disk(self.boot_drive)?;
        Ok(None)
    }

    /// Shell interne : invite, commandes, programmes lancés tour à tour.
    /// Rend la main sur EXIT ou quand l'entrée clavier est épuisée.
    pub fn shell(&mut self) -> Result<u8> {
        let mem = self.vm.mem();
        self.dos.welcome(mem, &mut self.host);
        self.shell_loop(false)
    }

    /// Exécute le fichier de commandes `path` (chemin DOS) comme le ferait COMMAND.COM, puis
    /// rend la main (sans invite) ; code de sortie : celui du dernier programme lancé.
    pub fn run_batch(&mut self, path: &[u8], tail: &[u8]) -> Result<u8> {
        if !self.dos.start_batch(path, tail) {
            return Err(format!("{}: batch file not readable", String::from_utf8_lossy(path)).into());
        }
        self.shell_loop(true)
    }

    fn shell_loop(&mut self, batch_only: bool) -> Result<u8> {
        let mut code = 0;
        loop {
            let mem = self.vm.mem();
            // Rafraîchit l'affichage (terminal, fenêtre) avant chaque attente ; refait à chaque usage
            // pour ne pas garder `self` emprunté.
            macro_rules! redraw {
                () => {{
                    let (vga, font, started, shots, video) = (&self.vga, &self.font, self.started, &mut self.shots, &mut self.video);
                    move |mem: &crate::mem::GuestMem, host: &mut Host| {
                        if let Some(t) = &mut host.term {
                            t.render(mem);
                        }
                        shell_shot(shots, &vga.borrow(), mem, font.as_ref(), started);
                        shell_video(video, &vga.borrow(), mem, font.as_ref(), started);
                        if host.wants_frames
                            && let Some(image) = frame_of(&vga.borrow(), mem, font.as_ref(), started)
                        {
                            let graphics = crate::render::is_graphics(&vga.borrow(), mem);
                            host.display.present(crate::host::Frame { image, graphics });
                        }
                    }
                }};
            }
            // Captures périodiques aussi pendant un fichier de commandes (intros en ECHO : batchtro).
            shell_shot(&mut self.shots, &self.vga.borrow(), mem, self.font.as_ref(), self.started);
            let line = if let Some((line, show)) = self.dos.batch_next(mem) {
                // Écho de la ligne du fichier de commandes, comme à l'invite.
                if show {
                    self.dos.prompt(mem, &mut self.host);
                    crate::dos::echo_line(mem, &mut self.host, &line);
                }
                line
            } else if batch_only || self.host.quit {
                return Ok(code);
            } else {
                self.dos.prompt(mem, &mut self.host);
                let Some(line) = self.dos.shell_read(mem, &mut self.host, &mut redraw!()) else { return Ok(code) };
                line
            };
            for e in std::mem::take(&mut self.dos.pending_media) {
                self.media_event(e);
            }
            let mem = self.vm.mem();
            let (xt, xf, xl) = self.xms.report_kb();
            let (et, ef) = self.ems.report_kb();
            self.dos.meminfo = dos::MemInfo { xms_total: xt, xms_free: xf, xms_largest: xl, ems_total: et, ems_free: ef };
            match self.dos.shell_command(mem, &mut self.host, &line)? {
                dos::Action::Continue => {}
                dos::Action::Exit => return Ok(code),
                dos::Action::Pause => {
                    crate::dos::echo_line(mem, &mut self.host, b"");
                    crate::dos::echo_line(mem, &mut self.host, b"Press any key to continue . . .");
                    if !self.dos.shell_wait_key(mem, &mut self.host, &mut redraw!()) {
                        return Ok(code);
                    }
                    crate::dos::echo_line(mem, &mut self.host, b"");
                }
                dos::Action::Choice { keys, timeout, .. } => {
                    let mut paused = self.input_paused_until;
                    let n = self.dos.shell_choice(mem, &mut self.host, &keys, timeout, &mut paused, &mut redraw!());
                    self.input_paused_until = paused;
                    crate::dos::echo_line(mem, &mut self.host, b"");
                    match n {
                        Some(n) => self.dos.errorlevel = n,
                        None => return Ok(code),
                    }
                }
                dos::Action::Run(path, tail) => match self.load_program(&path, &tail) {
                    Ok(()) => {
                        code = self.run()?;
                        self.dos.errorlevel = code;
                    }
                    // Comme COMMAND.COM : le programme trop gros est signalé et la suite du fichier de commandes
                    // s'exécute (robyn : 6.EXE, 730 Ko, entre deux autres parties).
                    Err(e) if e.to_string().ends_with("DOS error 08h") => {
                        let mem = self.vm.mem();
                        crate::dos::echo_line(mem, &mut self.host, b"Program too big to fit in memory");
                    }
                    Err(e) => return Err(e),
                },
            }
        }
    }

    /// Reporte dans `stats` les durées des rendus, avant leur affichage.
    pub fn collect_render_times(&mut self) {
        self.stats.render_time = self.render_times.borrow().clone();
    }

    /// Exécute jusqu'à la fin du programme.
    pub fn run(&mut self) -> Result<u8> {
        loop {
            if let Event::Exit(code) = self.resume()? {
                return Ok(code);
            }
        }
    }

    pub fn set_single_step(&mut self, on: bool) -> Result<()> {
        self.stepping = on;
        self.vm.request_irq_window(false);
        self.vm.set_single_step(on)
    }

    /// Applique aux slots mémoire l'état de la porte A20 tenu par le 8042.
    fn sync_a20(&mut self) -> Result<()> {
        let open = self.kbc.borrow().a20();
        if self.a20 != Some(open) {
            self.vm.set_a20(open)?;
            self.a20 = Some(open);
        }
        Ok(())
    }

    /// Mappe, remappe ou démappe la fenêtre A0000 selon la configuration VGA.
    fn update_window(&mut self) -> Result<()> {
        let mut vga = self.vga.borrow_mut();
        let w = &mut self.window;
        let access = vga.access();
        if vga.epoch != w.epoch {
            w.epoch = vga.epoch;
            // D'un plan à l'autre, les accès s'additionnent : un flux de
            // colonnes (un plan chacune) finit par être mappé.
            let plane = matches!(access, Access::Plane(_) | Access::PlaneRead(_));
            if !(plane && w.plane_streak) {
                w.emulated_in_epoch = 0;
            }
            w.plane_streak = plane;
            w.reads_in_epoch = 0;
        }
        if matches!(access, Access::PlaneRead(_)) {
            w.writes_since_read = 0;
        }
        let want = match access {
            Access::Emulated => None,
            Access::Linear | Access::Bank(_) => Some(access),
            // Lectures vues alors qu'elles viseraient un autre plan que celui mappé.
            Access::Plane(p) if p != vga.read_plane() && w.reads_in_epoch > 0 => None,
            Access::Plane(_) | Access::PlaneRead(_) if w.mapped || w.emulated_in_epoch >= MAP_THRESHOLD => Some(access),
            Access::Plane(_) | Access::PlaneRead(_) => None,
        };
        match want {
            Some(a) => {
                vga.point_window(a)?;
                // Lecture seule pour un plan de lecture, gardée tant que peu
                // d'écritures suivent (elles sortent et sont émulées). Une
                // bascule recrée le slot : KVM ne change pas ce drapeau en place.
                let readonly = match a {
                    Access::PlaneRead(_) => true,
                    Access::Plane(_) => w.mapped && w.readonly && w.writes_since_read < RO_WRITE_LIMIT,
                    _ => false,
                };
                if w.mapped && w.readonly != readonly {
                    self.vm.map_vga(None, false)?;
                    w.mapped = false;
                }
                if !w.mapped {
                    self.vm.map_vga(Some(vga.window_host_addr()), readonly)?;
                    w.mapped = true;
                    w.readonly = readonly;
                    self.stats.vram_maps += 1;
                }
            }
            None if w.mapped => {
                self.vm.map_vga(None, false)?;
                w.mapped = false;
                self.stats.vram_unmaps += 1;
            }
            None => {}
        }
        Ok(())
    }

    /// Minuterie : IRQ 0 échue, cadence du battement.
    fn service_timers(&mut self) -> Result<()> {
        let now = Instant::now();
        raise_due_irq0(&self.pit, &self.pic, now);
        let pit = self.pit.borrow();
        // FERR# : le processeur virtuel ne sort pas pendant la boucle de #MF ; l'erreur est vue au battement.
        if !self.ferr && now.duration_since(self.ferr_checked) >= FERR_CHECK {
            self.ferr_checked = now;
            if self.vm.fpu_error_pending()? {
                self.ferr = true;
                self.pic.borrow_mut().raise(FPU_IRQ);
            }
        }
        let mut rtc = self.rtc.borrow_mut();
        if rtc.take_irq(now) {
            self.pic.borrow_mut().raise(crate::rtc::IRQ);
        }
        // Battement : assez serré pour la plus rapide des deux horloges.
        let mut period = rtc.periodic().map_or(pit.irq0_period(), |p| p.min(pit.irq0_period()));
        drop(rtc);
        if let Some(g) = &self.gus {
            let mut g = g.borrow_mut();
            g.tick(now);
            if let Some(p) = g.timer_period() {
                period = period.min(p);
            }
            g.service_dma(&mut self.dma.borrow_mut(), self.vm.mem());
        }
        self.heartbeat.set_period(heartbeat_period(period))?;
        let speaker = pit.speaker();
        drop(pit);
        // Réveil à l'échéance exacte de la prochaine IRQ de minuterie.
        let next = self.next_timer_irq();
        if next != self.wake_armed {
            if let Some(t) = next {
                self.heartbeat.wake_in(t.saturating_duration_since(now))?;
            }
            self.wake_armed = next;
        }
        // Transfert court (détection d'IRQ) : achevé après quelques
        // instructions de l'invité (voir `Sb16::short_transfer_end`),
        // exécutées par l'interpréteur. Le pas à pas du processeur (TF) s'y
        // prêtait mal : un `pushf` de l'invité empilait TF, rétabli plus tard
        // par un `popf` → exception de débogage (DOS/4GW : « exception 01h »,
        // Doom sur SB Pro, 4 à 6 démarrages sur 8).
        if self.sb.borrow().short_transfer_end().is_some() && !self.stepping {
            self.short_transfer_burst()?;
        }
        let mut sb = self.sb.borrow_mut();
        let mut gus = self.gus.as_ref().map(|g| g.borrow_mut());
        if self.mixer.due(now) {
            let mut cd = self.cd.as_ref().map(|(_, p)| p.borrow_mut());
            let mut midi = self.midi.as_ref().map(|m| m.borrow_mut());
            let mut sources: Vec<&mut dyn crate::audio::AudioSource> = Vec::new();
            if let Some(c) = cd.as_deref_mut() {
                sources.push(c);
            }
            if let Some(m) = midi.as_deref_mut() {
                sources.push(m);
            }
            if let Some(g) = gus.as_deref_mut() {
                sources.push(g);
            }
            let t = Instant::now();
            self.mixer.advance(now, &mut sb, &mut self.opl.borrow_mut(), &mut self.dma.borrow_mut(), self.vm.mem(), speaker, &mut sources);
            self.stats.mix_time.add(t.elapsed());
        }
        // IRQ de la carte : un front par événement, demande retirée si la
        // ligne retombe avant d'être servie.
        if let Some(g) = gus.as_deref_mut() {
            let edge = g.take_edge();
            if !g.irq_line() {
                self.pic.borrow_mut().lower(g.irq1);
            } else if edge {
                self.pic.borrow_mut().raise(g.irq1);
            }
        }
        drop(gus);
        if sb.take_irq() {
            self.pic.borrow_mut().raise(crate::sb16::IRQ);
        }
        drop(sb);
        self.service_net();
        if let Some(ide) = &self.ide
            && ide.borrow_mut().take_irq()
        {
            self.pic.borrow_mut().raise(crate::ide::IRQ);
        }
        Ok(())
    }

    /// Trames émises par la carte vers le thread réseau, et inversement.
    fn service_net(&mut self) {
        let Some((nic, link)) = &self.nic else { return };
        let mut nic = nic.borrow_mut();
        for frame in nic.outbox.drain(..) {
            link.send(frame);
        }
        link.receive(|frame| nic.deliver(frame));
        if nic.take_irq() {
            self.pic.borrow_mut().raise(crate::ne2000::IRQ);
        }
    }

    /// Fin d'un transfert Sound Blaster court : `SHORT_TRANSFER_STEPS`
    /// instructions de l'invité dans l'interpréteur (sans TF), puis le
    /// transfert est lu et son IRQ levée. Une instruction que l'interpréteur
    /// ne sert pas arrête la rafale plus tôt.
    fn short_transfer_burst(&mut self) -> Result<()> {
        if self.interp {
            let mut vga = self.vga.borrow_mut();
            let mut bus = MmioBus { vga: &mut vga, accesses: 0, reads: 0, io: Some(&mut self.io), port_accesses: 0, plane_read: false, probe: false, plane_outs: 0, timers: None };
            let burst = interp::continue_in_host(&mut self.vm, &mut bus, u64::MAX, u64::from(SHORT_TRANSFER_STEPS))?;
            self.stats.interpreted += burst.instructions;
        }
        self.sb.borrow_mut().complete_short(&mut self.dma.borrow_mut(), self.vm.mem());
        Ok(())
    }

    /// Entrées de l'hôte → scancodes → 8042 → IRQ 1. Une frappe à la fois :
    /// un octet par intervalle, le tampon du 8042 vide, et l'appui sur une
    /// touche (hors modificateurs) attend que le programme ait lu la
    /// précédente dans la BDA, sauf s'il a détourné l'INT 09h. Les boucles
    /// d'événements (DFlat) gardent ainsi l'ordre des raccourcis et du texte,
    /// et lisent l'état des modificateurs de la frappe (AH=02h).
    fn service_input(&mut self) {
        let mut paused = self.input_paused_until.is_some_and(|t| Instant::now() < t);
        if let Some((text, last)) = &mut self.until_text {
            // L'écran est examiné toutes les 50 ms au plus.
            if last.elapsed() >= Duration::from_millis(50) {
                *last = Instant::now();
                if bios::screen_text(self.vm.mem()).iter().any(|l| l.contains(text.as_str())) {
                    self.until_text = None;
                }
            }
            paused |= self.until_text.is_some();
        }
        while self.keys.is_empty() && !self.host.quit && !paused {
            match self.host.input.poll() {
                Some(InputEvent::Wait(ms)) => {
                    self.input_paused_until = Some(Instant::now() + Duration::from_millis(u64::from(ms)));
                    break;
                }
                Some(InputEvent::Quit) => self.host.quit = true,
                // Le compteur d'instructions est lié au thread du vCPU : le
                // bridage est recréé ici.
                Some(InputEvent::JoyPresent(n)) => self.gameport.borrow_mut().set_present(n),
                Some(InputEvent::JoyAxis(i, v)) => self.gameport.borrow_mut().set_axis(usize::from(i), v),
                Some(InputEvent::JoyButton(i, down)) => self.gameport.borrow_mut().set_button(usize::from(i), down),
                Some(InputEvent::Speed(mips)) => match mips.map(Throttle::new).transpose() {
                    Ok(t) => self.throttle = t,
                    Err(e) => eprintln!("{}", crate::throttle::explain(&e)),
                },
                Some(InputEvent::NextDisk) => self.bios.disks.next_floppy(),
                Some(e @ (InputEvent::InsertFloppy(_) | InputEvent::InsertCd(_) | InputEvent::Record(_))) => self.media_event(e),
                Some(InputEvent::Until(text)) => {
                    self.until_text = Some((text, Instant::now() - Duration::from_secs(1)));
                    break;
                }
                Some(InputEvent::Key(code)) => self.key_in(code),
                Some(InputEvent::Text(c)) => self.keys.extend(keyboard::text_scancodes(c)),
                Some(InputEvent::Mouse { dx, dy, buttons }) if !self.dos_hle => self.ps2.event(dx, dy, buttons),
                Some(InputEvent::Mouse { dx, dy, buttons }) => self.bios.mouse.event(self.vm.mem(), dx, dy, buttons),
                None => break,
            }
        }
        if self.ps2.take_irq() {
            self.pic.borrow_mut().raise(12);
        }
        // Gestionnaire de l'INT 33h : IRQ 12 démasquée comme par un pilote
        // souris PS/2, dès qu'un programme a installé sa routine.
        if self.dos_hle && self.bios.mouse.take_irq() {
            let mut pic = self.pic.borrow_mut();
            pic.unmask(12);
            pic.raise(12);
        }
        let now = Instant::now();
        // Une touche reste enfoncée `key_hold` avant son relâchement : les jeux
        // qui lisent l'état du clavier à chaque image (Wolfenstein 3D) la voient.
        let gap = match (self.keys.front(), self.last_made) {
            (Some(&b), Some(m)) if b == m | 0x80 => self.key_hold,
            _ => KEY_SPACING,
        };
        let spaced = self.last_scancode.is_none_or(|t| now.duration_since(t) >= gap);
        // Octet suivant seulement après la fin de l'IRQ 1 précédente (EOI) :
        // un gestionnaire qui lit le port 60h puis enchaîne sur l'INT 09h du
        // BIOS (HX) le relit, et lirait sinon l'octet suivant s'il était déjà
        // livré (IRQ 12 de la souris intercalée : préfixes E0h et
        // relâchements perdus, touches collées dans Kingpin). Au-delà de
        // KEY_IRQ_WAIT, livré quand même (gestionnaire sans EOI).
        let irq_done = !self.pic.borrow().busy(1) || self.last_scancode.is_none_or(|t| now.duration_since(t) >= KEY_IRQ_WAIT);
        if let Some(&b) = self.keys.front()
            && spaced
            && irq_done
            && self.kbc.borrow().is_empty()
        {
            let mem = self.vm.mem();
            let key_press = b & 0x80 == 0 && b != 0xE0 && keyboard::modifier(b).is_none();
            if !key_press
                || int09_hooked(mem)
                || bios::peek_key(mem).is_none()
                || self.last_scancode.is_none_or(|t| now.duration_since(t) >= KEY_BIOS_WAIT)
            {
                if keyboard::keylog() {
                    eprintln!("[key] 8042 {b:02X} (queue {})", self.keys.len() - 1);
                }
                self.kbc.borrow_mut().feed(b);
                self.keys.pop_front();
                self.last_scancode = Some(now);
                self.last_made = (b & 0x80 == 0 && b != 0xE0).then_some(b);
            }
        }
        if self.kbc.borrow_mut().take_irq() {
            self.pic.borrow_mut().raise(1);
        }
    }

    /// Scancode venu de l'hôte, mis en file pour le 8042. Sous HX (programme
    /// Win32 lancé), les appuis répétés d'une touche déjà enfoncée (répétition
    /// automatique) sont écartés : la file clavier de DKRNL32 (32 événements,
    /// sans contrôle de débordement) déborde quand USER32 tarde à la vider
    /// (messages de la souris), et des relâchements se perdent (touches
    /// collées dans Kingpin après un appui de quelques secondes). Les jeux
    /// Win32 suivent l'état des touches ; les programmes DOS gardent la
    /// répétition.
    fn key_in(&mut self, code: u8) {
        if code == 0xE0 {
            self.key_e0 = true;
            return;
        }
        let e0 = std::mem::take(&mut self.key_e0);
        let key = u16::from(code & 0x7F) | if e0 { 0x100 } else { 0 };
        if code & 0x80 != 0 {
            self.keys_down.retain(|&k| k != key);
        } else if self.keys_down.contains(&key) {
            if self.dos.win32_started {
                return;
            }
        } else {
            self.keys_down.push(key);
        }
        if e0 {
            self.keys.push_back(0xE0);
        }
        self.keys.push_back(code);
    }

    /// Écran du terminal (`--term`), une trentaine de fois par seconde.
    pub fn render_term(&mut self, now: bool) {
        let due = now || self.last_render.is_none_or(|t| t.elapsed() >= TERM_FRAME);
        if let Some(term) = &mut self.host.term
            && due
        {
            term.render(self.vm.mem());
            self.last_render = Some(Instant::now());
        }
    }

    /// Fin de session après la fin de l'entrée (script épuisé, tube vidé),
    /// une fois tout ce qui a été tapé lu : tout de suite si le programme
    /// attend une touche ; après un délai de grâce s'il scrute le clavier ou
    /// a détourné l'INT 09h (boucles d'événements qui traitent la dernière
    /// touche au tour suivant). Un programme qui ne lit pas le clavier va
    /// jusqu'à sa fin.
    fn input_finished(&mut self) -> bool {
        let mem = self.vm.mem();
        let drained = self.host.quit && self.keys.is_empty() && self.kbc.borrow().is_empty() && bios::peek_key(mem).is_none();
        if !drained {
            self.drained_at = None;
            self.polled_after_drain = false;
            return false;
        }
        let since = *self.drained_at.get_or_insert_with(Instant::now);
        let reads_keys = self.polled_after_drain || int09_hooked(mem);
        self.waiting_key || (reads_keys && since.elapsed() >= QUIT_GRACE)
    }

    /// Injecte l'interruption en attente au PIC, ou demande une fenêtre.
    fn deliver_irq(&mut self) -> Result<()> {
        if self.stepping {
            return Ok(());
        }
        let pending = self.pic.borrow().pending().is_some();
        // Ni entre la sélection d'un registre de la GUS et sa valeur (`Gus::holds_irq`) : servie
        // à la sortie suivante, l'accès à la valeur.
        if pending && self.gus.as_ref().is_some_and(|g| g.borrow().holds_irq(Instant::now())) {
            self.vm.request_irq_window(false);
            return Ok(());
        }
        if pending && self.vm.can_inject() && self.cs_in_transition()? {
            // Borné : un programme qui retouche le descripteur de son CS sans le recharger ne doit
            // pas perdre ses IRQ.
            let since = *self.cs_deferred_since.get_or_insert_with(Instant::now);
            if since.elapsed() < CS_TRANSITION_MAX {
                self.heartbeat.probe_in(CS_TRANSITION_RETRY)?;
                self.vm.request_irq_window(false);
                return Ok(());
            }
            let cs = self.vm.state()?.seg[1];
            self.cs_stale_kept = Some((cs.selector, cs.base));
        }
        self.cs_deferred_since = None;
        if pending && self.vm.can_inject() {
            let ack = self.pic.borrow_mut().acknowledge();
            if let Some(vector) = ack {
                if vector == self.pic.borrow().irq0_vector() {
                    let mut pit = self.pit.borrow_mut();
                    pit.irq0_acknowledged();
                    if let Some(due) = pit.take_raised_due() {
                        self.stats.irq0_latency.add(Instant::now().saturating_duration_since(due));
                        crate::vga::irq0_delivered(due);
                    }
                }
                if vector == self.pic.borrow().irq8_vector() {
                    self.rtc.borrow_mut().delivered(Instant::now());
                }
                self.vm.inject(vector)?;
                self.stats.irqs += 1;
            }
            self.vm.request_irq_window(false);
        } else {
            self.vm.request_irq_window(pending);
        }
        Ok(())
    }

    /// Passage au mode protégé pas encore achevé : PE levé, mais CS garde le descripteur du mode réel
    /// (base ≠ celle du descripteur que désigne son sélecteur dans la GDT), jusqu'au saut lointain qui le
    /// recharge. Une IRQ prise là empile ce sélecteur de mode réel, que l'IRET du gestionnaire refuse
    /// (#GP). L'extendeur de wanda5 (pmode de robymus) rend IF par `popfd` juste avant ce saut : sur un
    /// vrai PC, une IRQ ne tombe presque jamais dans la section `cli` qui précède (quelques centaines de
    /// ns) ; ici, l'écriture de CR0 et `lidt` passent par l'hôte et le vCPU peut y être préempté, et une
    /// IRQ en attente y était livrée une fois sur quinze sous charge. Elle attend quelques µs.
    fn cs_in_transition(&self) -> Result<bool> {
        let cpu = self.vm.state()?;
        let sel = cpu.seg[1].selector;
        if cpu.cr0 & 1 == 0 || cpu.flags & (1 << 17) != 0 || self.cs_stale_kept == Some((sel, cpu.seg[1].base)) {
            return Ok(false);
        }
        // Un segment de mode réel dont le bit 2 est levé se lit comme un sélecteur de LDT.
        let Some((base, limit)) = self.vm.descriptor_table(sel & 4 != 0)? else {
            return Ok(true);
        };
        let index = u32::from(sel & !7);
        if (sel & 4 == 0 && index == 0) || index + 7 > limit {
            return Ok(true);
        }
        let mut d = [0u8; 8];
        if !crate::interp::read_linear(&cpu, self.vm.mem(), base.wrapping_add(index), &mut d) {
            return Ok(false);
        }
        let desc_base = u32::from(d[2]) | u32::from(d[3]) << 8 | u32::from(d[4]) << 16 | u32::from(d[7]) << 24;
        Ok(desc_base != cpu.seg[1].base)
    }

    /// Prochaine interruption d'horloge : IRQ 0 du PIT ou IRQ 8 périodique
    /// de la RTC.
    fn next_timer_irq(&self) -> Option<Instant> {
        next_timer_irq(&self.pit, &self.rtc, self.gus.as_ref())
    }

    /// HLT : attend la prochaine interruption (IF doit être levé).
    fn halt(&mut self) -> Result<()> {
        if self.pic.borrow().pending().is_some() {
            return Ok(());
        }
        if self.vm.state()?.flags & (1 << 9) == 0 {
            return Err("HLT with interrupts disabled (IF = 0)".into());
        }
        let now = Instant::now();
        let mut until = self.next_timer_irq().unwrap_or(now + HALT_MAX).min(now + HALT_MAX);
        if let Some(d) = self.bios.delay_until.or(self.bios.mode_set_until) {
            until = until.min(d);
        }
        self.wait_until(until);
        Ok(())
    }

    /// Attente active sans sortie de VM (Keen relit son compteur de tics
    /// jusqu'à l'image suivante : un cœur entier). Au battement, une sonde à
    /// blanc dans l'interpréteur vérifie que l'invité tourne dans une boucle
    /// qui se répète à l'identique (`interp::probe_spin`) : seule une
    /// interruption peut l'en sortir, et le vCPU dort jusqu'à la prochaine
    /// IRQ 0, au plus `SPIN_SLEEP_MAX`. Dormir revient à exécuter l'invité
    /// plus lentement : la sonde évite seulement de ralentir un calcul. Une sonde ponctuelle suit le réveil de
    /// `SPIN_REPROBE`, pour rattraper la boucle au retour du gestionnaire
    /// d'interruption sans attendre le battement suivant.
    fn spin_check(&mut self) -> Result<()> {
        if !self.interp || self.stepping || self.pic.borrow().pending().is_some() || self.vm.holds_injection() {
            return Ok(());
        }
        let cpu = self.vm.state()?;
        if cpu.flags & (1 << 9) == 0 || !interp::probe_spin(&cpu, self.vm.mem(), &mut SpinBus, SPIN_PROBE_MAX) {
            // Juste après le réveil, l'invité peut être encore dans le
            // gestionnaire d'interruption (Doom y mixe le son, DOS/4GW y
            // passe par le mode réel) : nouvelles tentatives, de plus en plus
            // espacées (≈ 6 ms en tout), tant que la boucle a été vue.
            if self.spin_retries > 0 {
                self.spin_retries -= 1;
                self.heartbeat.probe_in(SPIN_REPROBE * (1 << (SPIN_RETRIES - self.spin_retries)))?;
            }
            return Ok(());
        }
        self.spin_retries = SPIN_RETRIES;
        self.stats.spin_sleeps += 1;
        let now = Instant::now();
        let until = self.next_timer_irq().unwrap_or(now + SPIN_SLEEP_MAX).min(now + SPIN_SLEEP_MAX);
        self.wait_until(until);
        self.heartbeat.probe_in(SPIN_REPROBE)?;
        Ok(())
    }

    /// Sommeil du vCPU jusqu'à `until`, écourté par l'arrivée d'une trame.
    fn wait_until(&mut self, until: Instant) {
        let now = Instant::now();
        if until > now {
            match &self.nic {
                // Attente écourtée par l'arrivée d'une trame.
                Some((_, link)) => {
                    let mut pfd = libc::pollfd { fd: link.event_fd(), events: libc::POLLIN, revents: 0 };
                    let d = until - now;
                    let ts = libc::timespec { tv_sec: d.as_secs() as _, tv_nsec: d.subsec_nanos() as _ };
                    // SAFETY: un pollfd et un délai locaux ; EINTR (battement)
                    // écourte l'attente, comme un réveil.
                    unsafe { libc::ppoll(&mut pfd, 1, &ts, std::ptr::null()) };
                    link.clear_event();
                }
                None => crate::timer::sleep_until(until),
            }
        }
    }

    /// Exécute jusqu'au prochain événement (fin du programme ou fin de pas).
    pub fn resume(&mut self) -> Result<Event> {
        loop {
            if let Some((lin, last, desc, ph)) = &mut self.watch {
                let cpu = self.vm.state()?;
                // Adresse physique retenue à la première traduction : relue aussi pendant le mode réel et juste
                // après le retour de l'invité, pour distinguer une écriture de l'invité (par un autre alias) de l'hôte.
                // Mode protégé sans pagination (PMODE/W, DOS/32A…) : adresse linéaire = physique.
                if ph.is_none() && cpu.cr0 & 0x8000_0001 == 1 {
                    *ph = Some(*lin as usize);
                    *last = Some(self.vm.mem().read_u32(*lin as usize));
                    eprintln!("[watch] phys {lin:08X} (sans pagination) : {:08X}", last.unwrap());
                }
                if ph.is_none() && cpu.cr0 & 0x8000_0000 != 0 {
                    *ph = crate::debug::phys(&cpu, self.vm.mem(), *lin).map(|p| p as usize);
                    if let Some(p) = *ph {
                        let al: Vec<String> = crate::debug::aliases(&cpu, self.vm.mem(), p as u32).iter().map(|a| format!("{a:08X}")).collect();
                        eprintln!("[watch] phys {p:08X}, pages linéaires : {}", al.join(" "));
                    }
                }
                if let (Some(p), Some(l)) = (*ph, *last) {
                    let v = self.vm.mem().read_u32(p);
                    if v != l {
                        eprintln!("[watch] phys {p:08X}: {l:08X} -> {v:08X} during HOST handling of {} (EIP={:08X})", desc.rsplit(" | ").nth(1).unwrap_or(""), cpu.ip);
                        if cpu.cr0 & 0x8000_0000 == 0 {
                            *last = Some(v);
                        }
                    }
                }
                // Sans pagination (mode réel de l'hôte DPMI), l'adresse désigne une autre mémoire : pas de lecture.
                let b = if cpu.cr0 & 0x8000_0000 != 0 { crate::debug::read_linear(&cpu, self.vm.mem(), *lin, 4) } else { vec![None] };
                let now = (b.iter().all(Option::is_some)).then(|| u32::from_le_bytes([b[0].unwrap(), b[1].unwrap(), b[2].unwrap(), b[3].unwrap()]));
                // Hors pagination (mode réel), l'adresse ne se traduit pas : seule une valeur lue compte.
                if now.is_some() && now != *last {
                    let p = crate::debug::phys(&cpu, self.vm.mem(), *lin);
                    if let Some(p) = p {
                        let al: Vec<String> = crate::debug::aliases(&cpu, self.vm.mem(), p).iter().map(|a| format!("{a:08X}")).collect();
                        eprintln!("[watch] pages linéaires de {p:08X} : {}", al.join(" "));
                    }
                    eprintln!("[watch] {lin:08X} (phys {p:08X?}): {last:08X?} -> {now:08X?} after {desc} (EIP={:08X})", cpu.ip);
                    *last = now;
                }
                if now.is_some() {
                    desc.clear();
                }

            }
            // Chemin court après une écriture sur un registre de plans (Doom
            // en fait une par colonne de mur, 8 millions par timedemo) : la
            // fenêtre et les IRQ seulement. Le reste (minuteries, son,
            // entrées, affichage) passe au plus tard `FAST_PATH_MAX` après le
            // dernier tour complet ; le battement interrompt de toute façon
            // l'invité à l'échéance de l'IRQ 0.
            let now = Instant::now();
            if std::mem::take(&mut self.fast_next) && now - self.last_full < FAST_PATH_MAX {
                self.update_window()?;
                self.deliver_irq()?;
                self.stats.fast_exits += 1;
            } else {
                self.last_full = now;
                self.loop_top(now)?;
            }
            self.stats.exits += 1;
            let mut host_call = false;
            let mut glide_call = false;
            let mut opengl_call = false;
            let mut vcodec_call = false;
            let mut win32_notice = None;
            let mut ignne = false;
            let mut mmio = false;
            // Sortie sur un port de périphérique très sollicité (carte réseau) :
            // les accès suivants sont servis en rafale par l'interpréteur.
            let mut port_burst = false;
            // Choix d'un plan de lecture, fenêtre mappée en écriture : la
            // suite passe par l'interpréteur jusqu'à la sortie de cet état.
            let mut plane_read = false;
            let mut probe_burst = false;
            let (io, ports) = (&mut self.io, &mut self.stats.io_ports);
            let mut posted = |port: u16, data: &[u8]| {
                ports.add(port);
                io.write(port, data.len() as u8, data);
            };
            // Diagnostic (BARE86_WATCH) : la sortie emprunte la VM ; la mémoire invitée reste lisible par ce pointeur.
            let mem_ptr: *const crate::mem::GuestMem = self.vm.mem();
            let exit = self.vm.run(&mut posted)?;
            if let Some((_, last, desc, ph)) = &mut self.watch {
                if let (Some(p), Some(l)) = (*ph, *last) {
                    // SAFETY: la mémoire invitée vit aussi longtemps que la VM ; lecture seule.
                    let v = unsafe { &*mem_ptr }.read_u32(p);
                    if v != l {
                        eprintln!("[watch] phys {p:08X}: {l:08X} -> {v:08X} during GUEST run, last exits: {}", &desc[desc.len().saturating_sub(700)..]);
                        *last = Some(v);
                    }
                }
                let d = match &exit {
                    Exit::IoOut { port, size, data, .. } => format!("out {port:X}h ({size}, {} bytes)", data.len()),
                    Exit::IoIn { port, size, data, .. } => format!("in {port:X}h ({size}, {} bytes)", data.len()),
                    Exit::MmioRead { addr, .. } => format!("mmio read {addr:X}"),
                    Exit::MmioWrite { addr, .. } => format!("mmio write {addr:X}"),
                    Exit::Hlt => "hlt".into(),
                    Exit::IrqWindow => "irq window".into(),
                    Exit::Interrupted => "interrupted".into(),
                    Exit::Step => "step".into(),
                    Exit::Breakpoint => "breakpoint".into(),
                    Exit::Shutdown => "shutdown".into(),
                    Exit::Other(s) => s.clone(),
                };
                // Appel à l'hôte : fonction demandée (AX) et registres utiles.
                desc.push_str(&d);
                desc.push_str(" | ");
                if desc.len() > 60000 {
                    let cut = desc.len() - 60000;
                    desc.drain(..cut);
                }
            }
            match exit {
                Exit::IoOut { port: HOST_CALL_PORT, .. } => host_call = true,
                Exit::IoOut { port: crate::glide::proto::PORT, .. } => glide_call = true,
                Exit::IoOut { port: crate::opengl::PORT, .. } => opengl_call = true,
                Exit::IoOut { port: crate::vcodec::PORT, .. } => vcodec_call = true,
                Exit::IoOut { port: crate::dos::win32::NOTICE_PORT, data, .. } => win32_notice = data.first().copied(),
                // Port F0h : fin de l'état occupé du coprocesseur et IGNNE# (gestionnaire INT 75h du BIOS).
                Exit::IoOut { port: FPU_CLEAR_BUSY, .. } => ignne = true,
                Exit::IoOut { port: HOST_KBD_PORT, data, .. } => {
                    let code = data[0];
                    self.bios.scancode(self.vm.mem(), code);
                }
                Exit::IoOut { port, size, data, if_on } => {
                    self.stats.io_ports.add(port);
                    // Sauf l'acquittement des interruptions (PIC).
                    if !matches!(port, 0x20 | 0x21 | 0xA0 | 0xA1) {
                        self.vga_polls = None;
                    }
                    if !if_on && size == 1 && data.len() == 1 && pit_ch0_latch_cmd(port, data[0].into()) {
                        pit_read_with_interrupts_off(&self.pit, &self.pic);
                    }
                    self.io.write(port, size, data);
                    // Palette : 768 écritures de suite (Quake en charge une à
                    // presque chaque image), servies en rafale.
                    port_burst = data.len() == usize::from(size) && (self.io.starts_burst(port) || vga_dac_port(port));
                    // Verrouillage du compteur interruptions coupées : les deux lectures qui suivent, en rafale.
                    port_burst |= !if_on && size == 1 && data.len() == 1 && pit_latch_cmd(port, data[0].into());
                    if vga_plane_port(port) {
                        self.stats.plane_exits += 1;
                    }
                    // Traducteur engagé : la suite d'un changement de plan
                    // passe par lui (Doom : un par colonne).
                    if port == 0x3C5 && data.len() == usize::from(size) && (self.jit_wanted() || probe_on()) {
                        probe_burst = true;
                        port_burst = true;
                    }
                    if matches!(port, 0x60 | 0x64 | 0x92) {
                        self.sync_a20()?;
                        if self.kbc.borrow().reset
                            && let Some(code) = self.reboot()?
                        {
                            return Ok(Event::Exit(code));
                        }
                    }
                    if matches!(port, 0x3D4 | 0x3D5) {
                        self.stats.page_flips = self.vga.borrow().start_writes;
                    }
                    // Registre de plans : la sortie suivante peut prendre le
                    // chemin court (sauf rafale, lancée plus bas).
                    self.fast_next = vga_plane_port(port);
                    // Doom copie sa barre d'état plan par plan : « plan lu =
                    // p » puis aussitôt « plan écrit = p », sans accès entre
                    // les deux. Traversé ici, l'état intermédiaire n'impose
                    // ni lecture seule ni remappage (deux changements de slot).
                    if vga_plane_port(port)
                        && self.window.mapped
                        && !self.window.readonly
                        && matches!(self.vga.borrow().access(), Access::PlaneRead(_))
                    {
                        plane_read = true;
                        port_burst = true;
                    }
                }
                Exit::IoIn { port, size, data, if_on } => {
                    self.stats.io_ports.add(port);
                    // Interruptions coupées : lecture critique (chronomètre sous `cli`), jamais de pause.
                    if self.pit_yield && matches!(port, 0x40..=0x42) && if_on && Self::pit_poll(&mut self.pit_polls, port) {
                        self.stats.pit_yields += 1;
                    }
                    if matches!(port, 0x3BA | 0x3DA)
                        && Self::vga_poll(&mut self.vga_polls, &self.vga.borrow(), || next_timer_irq(&self.pit, &self.rtc, self.gus.as_ref()), port)
                    {
                        self.stats.vga_yields += 1;
                    }
                    if !if_on && port == 0x40 {
                        pit_read_with_interrupts_off(&self.pit, &self.pic);
                    }
                    // Avant la lecture : l'octet n'est pas encore servi.
                    let kbd_idle = port == 0x60 && self.keys.is_empty() && self.kbc.borrow().is_empty();
                    self.io.read(port, size, data);
                    port_burst = data.len() == usize::from(size) && self.io.starts_burst(port);
                    if port == 0x60
                        && Self::kbd_poll(
                            &mut self.kbd_polls,
                            kbd_idle,
                            || self.vm.state().ok().map(|c| spin_regs(&c)),
                            || next_timer_irq(&self.pit, &self.rtc, self.gus.as_ref()),
                        )
                    {
                        self.stats.kbd_yields += 1;
                    }
                }
                Exit::MmioRead { addr, data } => {
                    let mut vga = self.vga.borrow_mut();
                    let mut bus = MmioBus { vga: &mut vga, accesses: 0, reads: 0, io: None, port_accesses: 0, plane_read: false, probe: false, plane_outs: 0, timers: None };
                    for (i, b) in data.iter_mut().enumerate() {
                        let a = addr as u32 + i as u32;
                        *b = if bus.claims(a, false) { bus.read8(a) } else { 0xFF };
                    }
                    self.window.emulated_in_epoch += bus.accesses;
                    self.window.reads_in_epoch += bus.reads;
                    self.window.writes_since_read += bus.accesses - bus.reads;
                    self.stats.vram_emulated += bus.accesses;
                    mmio = true;
                }
                Exit::MmioWrite { addr, data } => {
                    let mut vga = self.vga.borrow_mut();
                    let mut bus = MmioBus { vga: &mut vga, accesses: 0, reads: 0, io: None, port_accesses: 0, plane_read: false, probe: false, plane_outs: 0, timers: None };
                    for (i, &b) in data.iter().enumerate() {
                        bus.write8(addr as u32 + i as u32, b);
                    }
                    self.window.emulated_in_epoch += bus.accesses;
                    self.window.reads_in_epoch += bus.reads;
                    self.window.writes_since_read += bus.accesses - bus.reads;
                    self.stats.vram_emulated += bus.accesses;
                    // Écriture en ROM : ignorée, pas de rafale.
                    mmio = VGA_WINDOW.contains(&(addr as usize));
                }
                // Signal (battement, débordement du compteur) : le bridage
                // est servi en tête de boucle.
                Exit::Interrupted => {
                    let sleeps = self.stats.spin_sleeps;
                    self.spin_check()?;
                    // Profil : seuls comptent les battements où le vCPU n'a pas dormi
                    // (une attente endormie ne coûte pas de CPU) ; rapport intermédiaire
                    // toutes les 5000 mesures, puis remise à zéro (la sortie par Ctrl+C
                    // ne passe pas par le rapport final).
                    if self.ip_profile.is_some()
                        && self.stats.spin_sleeps == sleeps
                        && let Ok(cpu) = self.vm.state()
                    {
                        let at = cpu.linear(1, cpu.ip);
                        if cpu.flags & (1 << 9) == 0 {
                            self.ip_profile_if_off += 1;
                        }
                        let p = self.ip_profile.as_mut().unwrap();
                        *p.entry(at >> 4).or_default() += 1;
                        if p.values().sum::<u32>() >= 5000 {
                            self.profile_report();
                            self.ip_profile.as_mut().unwrap().clear();
                            self.ip_profile_if_off = 0;
                        }
                    }
                }
                Exit::IrqWindow => {}
                Exit::Step => return Ok(Event::Step),
                // Sous le débogueur (`g`), le point d'arrêt rend la main ; sinon, rapport et suite.
                Exit::Breakpoint if self.stop_at_breakpoint => return Ok(Event::Breakpoint),
                Exit::Breakpoint => self.report_breakpoint()?,
                Exit::Hlt => self.halt()?,
                Exit::Shutdown if !self.dos_hle => {
                    self.vm.reset_cpu()?;
                    self.reboot()?;
                }
                Exit::Shutdown => {
                    self.vm.ring_dump();
                    return Err("processor shutdown (triple fault?)".into());
                }
                Exit::Other(e) => {
                    let e = e.clone();
                    let cpu = self.vm.state()?;
                    let code = crate::debug::disassemble(self.vm.mem(), cpu.seg[1].selector, cpu.ip as u16, 4);
                    return Err(format!("unexpected VM exit: {e}\n{}\n{}", crate::debug::format_regs(&cpu), code.join("\n")).into());
                }
            }
            if mmio {
                self.stats.mmio_exits += 1;
            }
            if (mmio || port_burst) && self.interp {
                // Toute rafale passe au traducteur quand il est engagé.
                let use_jit = self.jit_ready();
                let mut vga = self.vga.borrow_mut();
                let mut bus = MmioBus { vga: &mut vga, accesses: 0, reads: 0, io: Some(&mut self.io), port_accesses: 0, plane_read, probe: probe_burst, plane_outs: 0, timers: Some((&self.pit, &self.pic)) };
                let idle = if probe_burst { 1_000_000 } else { IDLE_LIMIT };
                bus.probe |= use_jit;
                let burst_start = Instant::now();
                let burst = if use_jit {
                    if self.jit.is_none() {
                        let mut j = crate::jit::Jit::new(self.vm.mem())?;
                        j.count_fallbacks = std::env::var("BARE86_JIT").is_ok_and(|v| v == "count");
                        self.jit = Some(j);
                    }
                    let jit = self.jit.as_mut().unwrap();
                    // Bridé : rafales d'une tranche (sinon jusqu'à 10 M
                    // d'instructions d'affilée, puis une longue attente).
                    let budget = self.throttle.as_ref().map_or(JIT_BUDGET, |t| t.slice().min(JIT_BUDGET));
                    let b = crate::jit::continue_in_host(jit, &mut self.vm, &mut bus, budget, JIT_IDLE, BURST_BUDGET)?;
                    self.stats.jit_bursts += 1;
                    if b.interpreted {
                        self.stats.interpreted += b.instructions;
                        self.stats.jit_interpreted += b.instructions;
                    } else {
                        self.stats.jit_instructions += b.instructions;
                    }
                    self.stats.jit_fallbacks = jit.stats.interp_steps;
                    if b.instructions == 0 && b.reason == interp::StopReason::Unsupported {
                        self.jit_backoff = 256;
                    }
                    if jit.count_fallbacks {
                        *JIT_REPORT.lock().unwrap() = Some({
                            let mut v: Vec<_> = jit.stats.fallbacks.iter().collect();
                            v.sort_by(|a, b| b.1.cmp(a.1));
                            let top: Vec<String> = v.iter().take(40).map(|(k, n)| format!("\n[jit]   {n:>9} {k}")).collect();
                            let mut st = jit.stats.clone();
                            st.fallbacks.clear();
                            format!("{st:?}{}", top.concat())
                        });
                    }
                    b
                } else {
                    interp::continue_in_host(&mut self.vm, &mut bus, idle, BURST_BUDGET)?
                };
                if probe_burst && probe_on() && !use_jit {
                    let outs = bus.plane_outs;
                    let why = match burst.reason {
                        interp::StopReason::Unsupported => {
                            let cpu = self.vm.state()?;
                            format!("unsupported {}", interp::describe_at(&cpu, self.vm.mem()))
                        }
                        ref r => format!("{r:?}"),
                    };
                    static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
                    if burst.reason == interp::StopReason::Budget && !SHOWN.swap(true, std::sync::atomic::Ordering::Relaxed) {
                        let cpu = self.vm.state()?;
                        eprintln!("[jitprobe] cr0 {:08X} cr3 {:08X} cr4 {:08X} flags {:08X}\n{}", cpu.cr0, cpu.cr3, cpu.cr4, cpu.flags, crate::debug::format_regs(&cpu));
                        for (n, sg) in ["es", "cs", "ss", "ds", "fs", "gs"].iter().zip(cpu.seg.iter()) {
                            eprintln!("[jitprobe] {n} {:04X} base {:08X} limit {:08X} db {} typ {:X}", sg.selector, sg.base, sg.limit, sg.db, sg.typ);
                        }
                    }
                    let mut g = PROBE.lock().unwrap();
                    let p = g.get_or_insert_with(ProbeStats::default);
                    p.bursts += 1;
                    p.instructions += burst.instructions;
                    p.outs += outs;
                    p.by_outs[match outs { 0 => 0, 1 => 1, 2..=9 => 2, 10..=99 => 3, _ => 4 }] += 1;
                    *p.reasons.entry(why).or_default() += 1;
                }
                if crate::jit::why::on() {
                    let cpu = self.vm.state()?;
                    crate::jit::why::burst(&cpu, self.vm.mem(), use_jit, burst.interpreted, burst.instructions, &burst.reason, burst_start.elapsed(), bus.port_accesses, bus.accesses);
                }
                self.vm.ring_note(&|| format!("burst jit={use_jit} interpreted={} n={} reason={:?} shadow={}", burst.interpreted, burst.instructions, burst.reason, burst.shadow));
                if burst.interpreted {
                    self.stats.interp_ns += burst_start.elapsed().as_nanos() as u64;
                }
                self.stats.burst_ports += bus.port_accesses;
                self.window.emulated_in_epoch += bus.accesses;
                self.window.reads_in_epoch += bus.reads;
                self.window.writes_since_read += bus.accesses - bus.reads;
                self.stats.vram_emulated += bus.accesses;
                if !use_jit {
                    self.stats.interpreted += burst.instructions;
                }
                if let Some(t) = &mut self.throttle {
                    t.credit(burst.instructions);
                }
            }
            if glide_call {
                self.glide_call()?;
            }
            if opengl_call {
                self.opengl_call()?;
            }
            if vcodec_call {
                self.vcodec_call()?;
            }
            if win32_notice == Some(crate::dos::win32::NOTICE_INTERFACE_REFUSED) {
                let cpu = self.vm.state()?;
                let mut iid = [0u8; 16];
                let lin = cpu.seg[3].base.wrapping_add(cpu.gpr[6]);
                if crate::interp::read_linear(&cpu, self.vm.mem(), lin, &mut iid) && crate::dos::win32::d3d_refused(&iid) {
                    self.restart_wine_ddraw = true;
                    return Ok(Event::Exit(0));
                }
            }
            if ignne {
                self.ferr = false;
                self.vm.fpu_ignore_error()?;
            }
            if host_call {
                if let Some((_, _, desc, _)) = &mut self.watch {
                    let c = self.vm.state()?;
                    let g = c.gpr;
                    desc.push_str(&format!("[host ax={:08X} bx={:08X} cx={:08X} dx={:08X} si={:08X} di={:08X} ds={:04X} es={:04X}] ", g[0], g[3], g[1], g[2], g[6], g[7], c.seg[3].selector, c.seg[0].selector));
                }
                self.vm.ring_note(&|| "host call".into());
                self.check_text_ui();
                let r = self.host_call()?;
                self.refresh_text_shadow();
                if let Some(code) = r {
                    return Ok(Event::Exit(code));
                }
            }
        }
    }

    /// Point d'arrêt de `BARE86_HWBP` : registres et haut de la pile sur la
    /// sortie d'erreur, puis l'exécution continue (diagnostic).
    fn report_breakpoint(&mut self) -> Result<()> {
        let cpu = self.vm.state()?;
        let eip = cpu.seg[1].base.wrapping_add(cpu.ip);
        let esp = cpu.seg[2].base.wrapping_add(if cpu.stack32 { cpu.gpr[4] } else { cpu.gpr[4] & 0xFFFF });
        let mut stack = [0u8; 256];
        let words = if crate::interp::read_linear(&cpu, self.vm.mem(), esp, &mut stack) {
            stack.as_chunks::<4>().0.iter().map(|w| format!("{:08X}", u32::from_le_bytes(*w))).collect::<Vec<_>>().join(" ")
        } else {
            "(not mapped)".into()
        };
        eprintln!("[hwbp] {eip:08X}\n{}\nstack {esp:08X}: {words}", crate::debug::format_regs(&cpu));
        Ok(())
    }

    /// Le traducteur prend-il la prochaine rafale ? (Engagé, et pas en
    /// retrait après une rafale qui n'a rien pu exécuter.)
    fn jit_ready(&mut self) -> bool {
        if !self.jit_policy.engaged() {
            return false;
        }
        self.jit_backoff = self.jit_backoff.saturating_sub(1);
        self.jit_backoff == 0
    }

    /// Même question, sans décompter le retrait.
    fn jit_wanted(&self) -> bool {
        self.jit_policy.engaged() && self.jit_backoff <= 1
    }

    /// Tour complet du haut de la boucle : limite de temps, minuteries,
    /// fenêtre, entrées, affichage, bridage, IRQ. `now` : l'heure lue en tête de tour, pour la
    /// tenue de l'hôte (allègement, limite, respiration, politique du traducteur) ; les minuteries
    /// et les entrées relisent l'horloge.
    fn loop_top(&mut self, now: Instant) -> Result<()> {
        if now.saturating_duration_since(self.last_trim) >= Duration::from_secs(1) {
            self.last_trim = now;
            // Seulement si la mémoire partagée a grossi : l'allègement arrête le vCPU 0,6 à 0,9 ms (KVM
            // invalide ses tables de pages), assez pour qu'une IRQ 0 manque la synchronisation verticale
            // de SPRINGFX, qui ne s'en remet pas.
            let now = shared_resident();
            if now.is_none_or(|n| n >= self.trim_shared + TRIM_GROWTH) {
                self.vm.trim_open_bus();
                self.trim_shared = shared_resident().unwrap_or(0);
            }
        }
        if self.limit.is_some_and(|l| now.saturating_duration_since(self.started) >= l) {
            let cpu = self.vm.state()?;
            // Code protégé : adresse linéaire et taille du segment (CS:IP tronqué à 16 bits
            // désassemblerait ailleurs).
            let code = if cpu.cr0 & 1 != 0 {
                let bits = if cpu.seg[1].db { 32 } else { 16 };
                crate::debug::disassemble_linear(&cpu, self.vm.mem(), cpu.linear(1, cpu.ip), bits, 14)
            } else {
                crate::debug::disassemble(self.vm.mem(), cpu.seg[1].selector, cpu.ip as u16, 4)
            };
            let screen = bios::screen_text(self.vm.mem()).join("\n");
            let dump = std::env::var("BARE86_DUMP").map(|s| crate::debug::dump_spec(&cpu, self.vm.mem(), &s)).unwrap_or_default();
            return Err(format!(
                "time limit reached\n{}\n{}\n{dump}{:?}\nscreen:\n{}",
                crate::debug::format_regs(&cpu),
                code.join("\n"),
                self.stats,
                screen.trim_end()
            )
            .into());
        }
        self.service_timers()?;
        crate::realtime::breathe(now);
        self.update_window()?;
        self.jit_policy.tick(
            now,
            crate::jit::policy::Sample {
                vga_exits: self.stats.plane_exits + self.stats.mmio_exits,
                interpreted: self.stats.interpreted,
                // Rafales interprétées comprises : elles ne sont pas « vides ».
                jit_instructions: self.stats.jit_instructions + self.stats.jit_interpreted,
                jit_fallbacks: self.stats.jit_fallbacks,
                jit_bursts: self.stats.jit_bursts,
            },
        );
        self.stats.jit_engagements = self.jit_policy.engagements;
        self.stats.jit_retreats = self.jit_policy.retreats;
        self.service_input();
        self.render_term(false);
        if self.host.wants_frames {
            self.present_frame();
        }
        // Image de la vidéo : rendue, comme celle de l'affichage, au moment
        // choisi par `render_now`. Rendue n'importe quand, elle retardait
        // l'IRQ 0 que Verses règle 0,25 ms avant le blanc vertical :
        // impulsion de synchronisation manquée, trame perdue, et la démo
        // enregistrée tournait au quart de sa vitesse (15 IRQ par seconde au
        // lieu de 60).
        let now = if self.video.is_some() || self.shots.is_some() { Instant::now() } else { now };
        if self.video.as_ref().is_some_and(|v| v.due(now) && self.render_now(now, v.late(now))) {
            let frame = self.image();
            if let Some(v) = &mut self.video {
                v.push(frame, Instant::now());
            }
        }
        // Captures périodiques, rendues au même moment sûr que la vidéo.
        if let Some((_, every, next)) = &self.shots
            && now >= *next
            && self.render_now(now, now - *next)
        {
            let (every, next) = (*every, *next);
            let secs = next.saturating_duration_since(self.started).as_secs();
            if let (Some(image), Some((base, ..))) = (self.image(), &self.shots) {
                let path = format!("{base}-{secs:04}.png");
                self.shot_writer.push(path, image);
            }
            if let Some(s) = &mut self.shots {
                s.2 = next + every;
            }
        }
        if self.input_finished() {
            return Err("end of input: session stopped".into());
        }
        if self.throttle.as_ref().is_some_and(|t| t.take_overflow()) {
            // Sans dormir au-delà de la prochaine interruption d'horloge : servie à l'heure,
            // le reste de l'avance sera dormi au bridage suivant.
            let wake = self.next_timer_irq();
            if let Some(t) = &mut self.throttle {
                t.pace(wake)?;
            }
            self.service_timers()?;
        }
        self.deliver_irq()?;
        Ok(())
    }

    /// Sortie sur le port d'appel hôte. Vrai appel seulement depuis un stub
    /// de la ROM ; sinon le programme a simplement écrit sur le port E0h.
    /// Appel de la `glide2x.dll` (`glide::proto`) ou de l'`opengl32.dll`
    /// (`opengl`) de Bare86 : EBX = tampon de commandes (dans DS), ECX = sa
    /// longueur ; EAX = valeur rendue.
    fn glide_call(&mut self) -> Result<()> {
        self.gl_call(false)
    }

    /// Appel du décodeur vidéo de l'hôte (`vcodec`) : EBX = tampon dans DS,
    /// ECX = sa longueur ; EAX = valeur rendue.
    fn vcodec_call(&mut self) -> Result<()> {
        let mut cpu = self.vm.state()?;
        let ds = cpu.seg[3].base;
        let len = (cpu.gpr[1] as usize).min(1 << 12) & !3;
        let mut bytes = vec![0u8; len];
        let mem = self.vm.mem();
        let ret = if interp::read_linear(&cpu, mem, ds.wrapping_add(cpu.gpr[3]), &mut bytes) {
            let words: Vec<u32> = bytes.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            let mut read = |at: u32, buf: &mut [u8]| {
                interp::read_linear(&cpu, mem, ds.wrapping_add(at), buf);
            };
            let mut write = |at: u32, data: &[u8]| {
                interp::write_linear(&cpu, mem, ds.wrapping_add(at), data);
            };
            self.vcodec.borrow_mut().execute(&words, &mut read, &mut write)
        } else {
            0
        };
        cpu.gpr[0] = ret;
        self.vm.set_state(&cpu)?;
        Ok(())
    }

    fn opengl_call(&mut self) -> Result<()> {
        self.gl_call(true)
    }

    fn gl_call(&mut self, opengl: bool) -> Result<()> {
        let mut cpu = self.vm.state()?;
        let key = (opengl, cpu.seg[2].selector, cpu.gpr[4], cpu.gpr[3]);
        // Attente abandonnée (programme arrêté entre-temps) : oubliée, pas prise pour un nouvel échange.
        self.swap_waits.retain(|w| w.due.elapsed() < Duration::from_secs(1));
        if let Some(i) = self.swap_waits.iter().position(|w| w.key == key) {
            return if Instant::now() < self.swap_waits[i].due { self.swap_wait(i) } else { self.swap_end(i) };
        }
        let ds = cpu.seg[3].base;
        let len = (cpu.gpr[1] as usize).min(16 << 20) & !3;
        let mut bytes = vec![0u8; len];
        let mem = self.vm.mem();
        let ret = if interp::read_linear(&cpu, mem, ds.wrapping_add(cpu.gpr[3]), &mut bytes) {
            let words: Vec<u32> = bytes.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            let mut read = |at: u32, buf: &mut [u8]| {
                interp::read_linear(&cpu, mem, ds.wrapping_add(at), buf);
            };
            let mut write = |at: u32, data: &[u8]| {
                interp::write_linear(&cpu, mem, ds.wrapping_add(at), data);
            };
            if opengl {
                // Taille du FBO : celle du mode vidéo choisi par le programme.
                let screen = self.vga.borrow().vbe.map_or((640, 480), |v| (v.width, v.height));
                let mut gl = self.opengl.borrow_mut();
                let gl = gl.get_or_insert_with(|| Box::new(crate::opengl::OpenGl::new()));
                let ret = gl.execute(&words, screen, &mut read, &mut write);
                self.stats.opengl_swaps = gl.swaps;
                ret
            } else {
                let mut glide = self.glide.borrow_mut();
                let g = glide.get_or_insert_with(|| Box::new(crate::glide::Glide::new()));
                let dos = &self.dos;
                let mut file = |name: &[u8]| dos.read_file(name);
                let ret = g.execute(&words, &mut read, &mut write, &mut file);
                self.stats.glide_swaps = g.swaps;
                ret
            }
        } else {
            0
        };
        let due = if opengl {
            self.opengl.borrow_mut().as_mut().and_then(|g| g.take_swap_due())
        } else {
            self.glide.borrow_mut().as_mut().and_then(|g| g.take_swap_due())
        };
        if let Some(due) = due {
            self.swap_waits.push(SwapWait { key, due, ret });
            return self.swap_wait(self.swap_waits.len() - 1);
        }
        cpu.gpr[0] = ret;
        self.vm.set_state(&cpu)?;
        Ok(())
    }

    /// Attente du balayage après un échange d'image : le programme réexécute son `out` jusqu'à l'échéance, et le
    /// processeur émulé sert entre-temps ses interruptions et ses autres fils. Dormir ici jusqu'au bout perdait plus
    /// de la moitié des IRQ 8 : les minuteries de HX ralentissaient, et BASS remplissait trop tard son tampon (ast-beta).
    fn swap_wait(&mut self, i: usize) -> Result<()> {
        let (gl, due) = (self.swap_waits[i].key.0, self.swap_waits[i].due);
        self.vm.complete_pending(&mut |_, _, _| {})?;
        let mut cpu = self.vm.state()?;
        let mut code = [0u8; 2];
        let at = cpu.ip.wrapping_sub(2);
        let port = if gl { crate::opengl::PORT } else { crate::glide::proto::PORT };
        if !interp::read_linear(&cpu, self.vm.mem(), cpu.seg[1].base.wrapping_add(at), &mut code) || code != [0xE6, port as u8] {
            // Pas la forme `out imm8, al` de nos DLL : attente sur place.
            crate::timer::sleep_until(due);
            return self.swap_end(i);
        }
        cpu.ip = at;
        self.vm.set_state(&cpu)?;
        let now = Instant::now();
        let wake = self.next_timer_irq().map_or(due, |t| t.min(due)).min(now + Duration::from_millis(1));
        // Une interruption attend déjà : l'invité la sert tout de suite.
        if wake > now && self.pic.borrow().pending().is_none() {
            crate::timer::sleep_until(wake);
        }
        Ok(())
    }

    /// Balayage arrivé : l'appel d'échange numéro `i` rend la main au programme.
    fn swap_end(&mut self, i: usize) -> Result<()> {
        let w = self.swap_waits.swap_remove(i);
        if w.key.0 {
            if let Some(g) = self.opengl.borrow_mut().as_mut() {
                g.finish_swap();
            }
        } else if let Some(g) = self.glide.borrow_mut().as_mut() {
            g.finish_swap();
        }
        let mut cpu = self.vm.state()?;
        cpu.gpr[0] = w.ret;
        self.vm.set_state(&cpu)
    }

    fn host_call(&mut self) -> Result<Option<u8>> {
        let mut cpu = self.vm.state()?;
        let xms_entry = (u32::from(bios::XMS_ENTRY)..u32::from(bios::XMS_ENTRY) + 16).contains(&cpu.ip);
        let ps2_fetch = (u32::from(bios::PS2_FETCH)..u32::from(bios::PS2_FETCH) + 3).contains(&cpu.ip);
        let mouse33_fetch = (u32::from(bios::MOUSE33_FETCH)..u32::from(bios::MOUSE33_FETCH) + 3).contains(&cpu.ip);
        if cpu.seg[1].selector != ROM_SEG || (cpu.ip >= 0x1000 && !xms_entry && !ps2_fetch && !mouse33_fetch) {
            return Ok(None);
        }
        if mouse33_fetch {
            let mut cpu = cpu;
            match self.bios.mouse.user_event() {
                Some(([ax, bx, cx, dx, si, di], (off, seg))) => {
                    let at = bios::ROM.start + usize::from(bios::MOUSE33_HANDLER);
                    self.vm.mem().write_u16(at, off);
                    self.vm.mem().write_u16(at + 2, seg);
                    cpu.set_w(AX, ax);
                    cpu.set_w(crate::hle::BX, bx);
                    cpu.set_w(crate::hle::CX, cx);
                    cpu.set_w(crate::hle::DX, dx);
                    cpu.set_w(crate::hle::SI, si);
                    cpu.set_w(crate::hle::DI, di);
                }
                None => cpu.set_w(AX, 0),
            }
            self.vm.set_state(&cpu)?;
            return Ok(None);
        }
        if ps2_fetch {
            let mut cpu = cpu;
            let (ax, (bx, cx, dx)) = match self.ps2.packet() {
                Some(p) => (1, p),
                None => (0, (0, 0, 0)),
            };
            cpu.set_w(AX, ax);
            cpu.set_w(crate::hle::BX, bx);
            cpu.set_w(crate::hle::CX, cx);
            cpu.set_w(crate::hle::DX, dx);
            self.vm.set_state(&cpu)?;
            return Ok(None);
        }
        if xms_entry {
            self.stats.host_calls += 1;
            let mut cpu = cpu;
            let mut a20 = self.kbc.borrow().a20();
            // AH=0Bh : la source ou la destination peut être en mémoire vidéo.
            let video = (cpu.gpr[0] >> 8 & 0xFF == 0x0B).then(|| crate::xms::move_ends(&cpu, self.vm.mem()));
            if let Some((len, Some(src), _)) = video {
                video_to_ram(&self.vga, self.vm.mem(), video_part(src, len));
            }
            self.xms.call(&mut cpu, self.vm.mem(), &mut a20);
            if let Some((len, _, Some(dst))) = video
                && cpu.gpr[0] as u16 == 1
            {
                ram_to_video(&self.vga, self.vm.mem(), video_part(dst, len));
            }
            self.kbc.borrow_mut().set_a20(a20);
            self.sync_a20()?;
            self.vm.set_state(&cpu)?;
            return Ok(None);
        }
        self.stats.host_calls += 1;
        let vector = ((cpu.ip & 0xFFF) >> 4) as u8;
        // Un `INT 06h` écrit par le programme (`CD 06` avant l'adresse de retour) n'est pas une faute : « phakedx »
        // l'appelle dans une boucle d'attente.
        let software = vector == 0x06 && {
            let mem = self.vm.mem();
            let sp = cpu.linear(2, cpu.gpr[4] & 0xFFFF) as usize;
            let at = (usize::from(mem.read_u16(sp + 2)) << 4) + usize::from(mem.read_u16(sp));
            at >= 2 && mem.read_u16(at - 2) == 0x06CD
        };
        if vector == 0x06 && !software {
            self.ud_streak += 1;
            if self.ud_streak >= UD_LOOP_LIMIT {
                return Err(format!(
                    "the program is stuck on an invalid instruction (INT 06h served {UD_LOOP_LIMIT} times in a row; see --trace-int)"
                )
                .into());
            }
        } else {
            self.ud_streak = 0;
        }
        if vector == 0x19 {
            return self.reboot();
        }
        if self.trace_int {
            let mem = self.vm.mem();
            let sp = cpu.linear(2, cpu.gpr[4] & 0xFFFF) as usize;
            let (ip, cs) = (mem.read_u16(sp), mem.read_u16(sp + 2));
            eprintln!(
                "[int] {vector:02X}h AX={:04X} BX={:04X} CX={:04X} DX={:04X} DS={:04X} ES={:04X} DI={:04X} from {cs:04X}:{ip:04X}",
                cpu.gpr[0] & 0xFFFF,
                cpu.gpr[3] & 0xFFFF,
                cpu.gpr[1] & 0xFFFF,
                cpu.gpr[2] & 0xFFFF,
                cpu.seg[3].selector,
                cpu.seg[0].selector,
                cpu.gpr[7] & 0xFFFF
            );
            if vector == 0x21 && matches!((cpu.gpr[0] >> 8) & 0xFF, 0x3C | 0x3D | 0x41 | 0x43 | 0x4B | 0x4E | 0x56) {
                // Nom de fichier (ASCIZ en DS:DX) des appels DOS qui en prennent un.
                let at = (cpu.seg[3].base as usize).wrapping_add((cpu.gpr[2] & 0xFFFF) as usize);
                let name: String = (0..80).map(|i| mem.read_u8(at + i)).take_while(|&b| b != 0).map(|b| if (32..127).contains(&b) { b as char } else { '?' }).collect();
                eprintln!("      file: {name}");
            }
            self.trace_vbe_info = (vector == 0x10 && (cpu.gpr[0] & 0xFFFF) == 0x4F01).then_some(());
            if vector == 0x06 {
                // Opcode invalide : les octets de l'instruction fautive.
                let at = (usize::from(cs) << 4) + usize::from(ip);
                let b: Vec<String> = (0..8).map(|i| format!("{:02X}", mem.read_u8(at + i))).collect();
                eprintln!("      opcode: {}", b.join(" "));
            }
            // Nom de fichier en DS:DX des fonctions DOS qui en prennent un.
            let ah = (cpu.gpr[0] >> 8) as u8;
            // Noms longs (71xxh) : mêmes registres, DS:SI pour 716Ch.
            let lfn = ah == 0x71 && matches!(cpu.gpr[0] as u8, 0x39..=0x3B | 0x41 | 0x43 | 0x4E | 0x56 | 0x6C);
            let al = if lfn { cpu.gpr[0] as u8 } else { ah };
            if vector == 0x21 && (lfn || matches!(ah, 0x39..=0x3D | 0x41 | 0x43 | 0x4B | 0x4E | 0x56 | 0x5A | 0x5B | 0x6C)) {
                let mem = self.vm.mem();
                let at = cpu.linear(3, if al == 0x6C { cpu.gpr[6] } else { cpu.gpr[2] } & 0xFFFF) as usize;
                let name: Vec<u8> = (0..128).map(|i| mem.read_u8(at + i)).take_while(|&b| b != 0).collect();
                eprintln!("      « {} »", String::from_utf8_lossy(&name));
                if ah == 0x4B {
                    // Ligne de commande : bloc de paramètres en ES:BX, pointeur en +2.
                    let block = cpu.linear(0, cpu.gpr[3] & 0xFFFF) as usize;
                    let tail = (usize::from(mem.read_u16(block + 4)) << 4) + usize::from(mem.read_u16(block + 2));
                    let len = usize::from(mem.read_u8(tail)).min(126);
                    let t: Vec<u8> = (0..len).map(|i| mem.read_u8(tail + 1 + i)).collect();
                    eprintln!("      line \"{}\"", String::from_utf8_lossy(&t));
                }
            }
        }
        let entry = cpu.clone();
        self.waiting_key = false;
        let ah = (cpu.gpr[0] >> 8) as u8;
        match (vector, ah) {
            (0x16, 0x01 | 0x11) => self.idle_poll(true),
            // Lecture de l'heure en boucle serrée (IMS, Statix) : même attente.
            (0x21, 0x2C | 0x2A) => self.idle_poll(false),
            // Compteur de tics du BIOS (INT 1Ah AH=00h) en boucle : la 4K madman4k l'appelle 19 000 fois par seconde. Même attente.
            (0x1A, 0x00) => self.idle_poll(false),
            // Lecture de la souris en boucle (Dune) : même attente.
            (0x33, 0x00) if cpu.gpr[0] as u8 == 3 => self.idle_poll(false),
            // « Libérer la tranche de temps » (INT 2Fh AX=1680h) : le programme dit qu'il n'a rien à faire. La boucle d'attente
            // de HX (boîte de message, écran d'erreur) l'appelle sans cesse, en alternance avec la lecture des attributs de
            // la console (INT 21h AH=44h) : même attente que ci-dessus.
            (0x2F, 0x16) => self.idle_poll(false),
            // Touche disponible ? (INT 21h AH=0Bh, AH=06h DL=FFh) en boucle (hannu_k, XTC_AQUA et FANTASY_DRAGON du CD 33 avec
            // AH=2Ch), et attributs de l'entrée standard (AX=4400h/4406h, BX=0) seuls en boucle : la console de HX qui attend
            // une touche sans « libérer la tranche de temps » (prune_flower). Mêmes attentes que INT 16h AH=01h.
            (0x21, 0x0B) => self.idle_poll(true),
            (0x21, 0x06) if cpu.gpr[2] as u8 == 0xFF => self.idle_poll(true),
            (0x21, 0x44) if matches!(cpu.gpr[0] as u8, 0x00 | 0x06) && cpu.gpr[3] as u16 == 0 => self.idle_poll(true),
            // Compatibles avec une boucle d'attente : curseur, horloge, veille, attributs d'un autre périphérique (IOCTL).
            (0x10, 0x02 | 0x03) | (0x28, _) | (0x21, 0x44) => {}
            // Autre travail (disque, texte…) : ce n'est pas une attente. Le
            // noyau FreeDOS scrute le clavier (Ctrl-C) à chaque appel DOS.
            _ => self.idle_polls = None,
        }
        let mem = self.vm.mem();
        if self.drained_at.is_some() && matches!((vector, ah), (0x16, 0x01 | 0x11) | (0x21, 0x06 | 0x0B)) {
            self.polled_after_drain = true;
        }
        let driver = match vector {
            0x2F if self.dos_hle => match self.xms_on.then(|| self.xms.int2f(&mut cpu, (ROM_SEG, bios::XMS_ENTRY))).flatten() {
                Some(f) => Some(f),
                None => self.dos.int2f(&mut cpu, mem),
            },
            0x67 if self.dos_hle => Some(self.ems.int67(&mut cpu, mem)),
            // Pas à pas sans débogueur dans l'invité (TF resté empilé après
            // notre propre pas à pas) : TF effacé au retour.
            0x01 => {
                set_ret_flag(&cpu, mem, 1 << 8, false);
                Some(Flow::Continue)
            }
            // Joystick du BIOS : boutons (DX=0) ou positions (DX=1).
            0x15 if ah == 0x84 => {
                let g = self.gameport.borrow();
                match cpu.w(crate::hle::DX) {
                    0 => cpu.set_lo(AX, g.bios_buttons()),
                    _ => {
                        let [a, b, c, d] = g.bios_positions();
                        cpu.set_w(AX, a);
                        cpu.set_w(crate::hle::BX, b);
                        cpu.set_w(crate::hle::CX, c);
                        cpu.set_w(crate::hle::DX, d);
                    }
                }
                set_ret_flag(&cpu, mem, CF, false);
                Some(Flow::Continue)
            }
            // Souris PS/2 du BIOS (sous un vrai DOS ; le DOS de l'hôte a son INT 33h).
            0x15 if ah == 0xC2 && !self.dos_hle => {
                let r = ps2_bios(&mut self.ps2, &self.pic, &mut cpu, mem);
                cpu.set_hi(AX, r);
                set_ret_flag(&cpu, mem, CF, r != 0);
                Some(Flow::Continue)
            }
            0x15 if ah == 0x24 && cpu.lo(AX) <= 2 => {
                let mut kbc = self.kbc.borrow_mut();
                match cpu.lo(AX) {
                    2 => cpu.set_lo(AX, u8::from(kbc.a20())),
                    al => kbc.set_a20(al == 1),
                }
                cpu.set_hi(AX, 0);
                set_ret_flag(&cpu, mem, CF, false);
                Some(Flow::Continue)
            }
            _ => None,
        };
        // Lecture ou écriture de fichier dont le tampon est en mémoire vidéo (INT 21h AH=3Fh, 40h).
        let video = (self.dos_hle && vector == 0x21 && matches!(ah, 0x3F | 0x40)).then(|| {
            let at = (usize::from(cpu.sreg(crate::hle::DS)) << 4) + usize::from(cpu.w(crate::hle::DX));
            (ah, video_part(at, usize::from(cpu.w(crate::hle::CX))))
        });
        if let Some((0x40, part)) = &video {
            video_to_ram(&self.vga, mem, part.clone());
        }
        let flow = match driver {
            Some(flow) => flow,
            None => match if self.dos_hle { self.dos.call(vector, &mut cpu, mem, &mut self.host)? } else { None } {
                Some(flow) => flow,
                None => self.bios.call(vector, &mut cpu, mem, &mut self.host)?,
            },
        };
        if let Some((0x3F, mut part)) = video {
            // AX : octets lus (rien à recopier en cas d'erreur, CF posé).
            let at = (usize::from(cpu.sreg(crate::hle::DS)) << 4) + usize::from(cpu.w(crate::hle::DX));
            part.end = part.end.min(at + usize::from(cpu.w(AX))).max(part.start);
            if !crate::hle::ret_flag(&cpu, mem, CF) {
                ram_to_video(&self.vga, mem, part);
            }
        }
        match flow {
            Flow::Exit(code) => return Ok(Some(code)),
            // Le service a pu poser un code d'erreur (AH, CF) : on le transmet.
            Flow::Unhandled(ah) => {
                if self.unhandled.insert((vector, ah)) {
                    eprintln!("[int] INT {vector:02X}h AH={ah:02X}h not handled");
                }
            }
            Flow::Continue => {}
            // Reprise après HLT : registres d'entrée, IP sur le tremplin du vecteur.
            Flow::Wait => {
                cpu = entry;
                cpu.ip = u32::from(match vector {
                    0x16 => bios::WAIT16,
                    0x15 => bios::WAIT15,
                    0x10 => bios::WAIT10,
                    _ => bios::WAIT21,
                });
                if cpu.flags & (1 << 17) != 0 {
                    // Mode virtuel 8086 : HLT y est privilégié, et certains noyaux ne l'émulent pas (« Higher Desire » :
                    // « Exception F4 »). On entre au `jmp` final du tremplin (après sti, hlt, cli), interruptions
                    // permises. Pas sur le stub lui-même : IP inchangé, KVM tient l'`out` pour achevé et l'appel
                    // revient sans touche (menus de la même démo lus à 0).
                    cpu.ip += 3;
                    cpu.flags |= 0x200;
                    std::thread::sleep(Duration::from_millis(1));
                }
                // INT 15h et 10h : attente d'une durée, pas d'une touche.
                self.waiting_key = !matches!(vector, 0x15 | 0x10);
                self.vm.set_state(&cpu)?;
                return Ok(None);
            }
        }
        if self.trace_int {
            let mem = self.vm.mem();
            let flags = mem.read_u16(cpu.linear(2, (cpu.gpr[4] + 4) & 0xFFFF) as usize);
            eprintln!(
                "      → AX={:04X} BX={:04X} CX={:04X} DX={:04X} ES={:04X} CF={}",
                cpu.gpr[0] & 0xFFFF,
                cpu.gpr[3] & 0xFFFF,
                cpu.gpr[1] & 0xFFFF,
                cpu.gpr[2] & 0xFFFF,
                cpu.seg[0].selector,
                flags & 1
            );
            // VBE : bloc d'information de mode rendu par AX=4F01h (ES:DI).
            if vector == 0x10 && (cpu.gpr[0] & 0xFFFF) == 0x004F && self.trace_vbe_info.take().is_some() {
                let at = ((cpu.seg[0].selector as usize) << 4) + (cpu.gpr[7] & 0xFFFF) as usize;
                let b: Vec<String> = (0..0x32).map(|i| format!("{:02X}", mem.read_u8(at + i))).collect();
                eprintln!("      mode info: {}", b.join(" "));
            }
        }
        self.sync_a20()?;
        self.vm.set_state(&cpu)?;
        Ok(None)
    }

    /// Attente active sur le compteur du PIT (Quake entre deux images, à
    /// 72 i/s : ≈ 70 000 lectures par seconde, trois sorties chacune) : au-delà
    /// de `PIT_POLL_AFTER` de lectures rapprochées, chaque lecture cède
    /// `PIT_POLL_SLEEP` à l'hôte. Le compteur suit le temps réel : le
    /// programme voit simplement le temps passer. Les temporisations courtes
    /// (pilotes, détection AdLib) ne sont pas touchées. Une attente relit
    /// toujours le même canal : un changement de canal recommence la série
    /// (Verses tire ses nombres aléatoires des canaux 0, 1 et 2 à la suite,
    /// des milliers de fois par image ; cédé à chaque lecture, son fondu en
    /// étoile durait quatre fois trop).
    ///
    /// Jamais interruptions coupées : la pause entre les deux octets d'une
    /// lecture verrouillée la portait de 20 à 230 µs (`asm/tests/pitread.S`).
    fn pit_poll(polls: &mut Option<(Instant, Instant, u16)>, port: u16) -> bool {
        let now = Instant::now();
        let start = match *polls {
            Some((start, last, p)) if now - last < PIT_POLL_GAP && p == port => start,
            _ => now,
        };
        let yields = now - start > PIT_POLL_AFTER;
        if yields {
            std::thread::sleep(PIT_POLL_SLEEP);
        }
        *polls = Some((start, Instant::now(), port));
        yields
    }

    /// Attente du blanc vertical par scrutation de 3DAh (Keen, Wolfenstein :
    /// la routine d'id suit le bit 0 ligne à ligne, ≈ 47 000 lectures par
    /// seconde). Au-delà de `VGA_POLL_AFTER` de lectures rapprochées sans
    /// écriture sur un autre port que le PIC (un effet de raster écrirait la
    /// palette ou un registre entre deux attentes), le vCPU dort jusqu'à
    /// `VBLANK_MARGIN` avant le prochain blanc vertical, sans dépasser la
    /// prochaine interruption d'horloge (`next_irq`) : le programme voit des
    /// échantillons plus espacés d'un signal exact. `next_irq` n'est évalué qu'avant un sommeil.
    fn vga_poll(polls: &mut Option<(Instant, Instant)>, vga: &Vga, next_irq: impl FnOnce() -> Option<Instant>, port: u16) -> bool {
        let now = Instant::now();
        if !vga.is_status_port(port) {
            return false;
        }
        let start = match *polls {
            Some((start, last)) if now - last < PIT_POLL_GAP => start,
            _ => now,
        };
        let mut slept = false;
        if now - start > VGA_POLL_AFTER {
            let mut d = vga.until_vblank().saturating_sub(VBLANK_MARGIN);
            if let Some(irq) = next_irq() {
                d = d.min(irq.saturating_duration_since(now));
            }
            if d >= PIT_POLL_SLEEP {
                crate::timer::sleep_until(now + d);
                slept = true;
            }
        }
        // Heure relue seulement après un sommeil : sinon quelques dizaines de ns après `now`.
        *polls = Some((start, if slept { Instant::now() } else { now }));
        slept
    }

    /// Lecture du port clavier (60h) en boucle sans octet en attente : attente d'une touche par le matériel, la démo tournant
    /// dans ses interruptions (TMDC2 AD_BAD : Échap guetté ainsi, un cœur entier). Au-delà de 20 ms de lectures rapprochées
    /// (moins de 1 ms entre deux), chaque lecture cède jusqu'à 1 ms à l'hôte, sans dépasser la prochaine IRQ d'horloge. Un jeu
    /// qui lit 60h une fois par image, ou dans son gestionnaire d'IRQ 1, n'est pas concerné.
    ///
    /// Seulement si la boucle ne progresse pas (`regs` identiques d'une lecture à la suivante) : « eXPoSuRe » (BaCTeRia)
    /// temporise une seconde par 589 824 `in al,60h` comptées dans ECX, qui duraient dix minutes à 1 ms pièce.
    /// `regs` n'est lu qu'au-delà des 20 ms.
    fn kbd_poll(
        polls: &mut Option<KbdPolls>,
        idle: bool,
        regs: impl FnOnce() -> Option<SpinRegs>,
        next_irq: impl FnOnce() -> Option<Instant>,
    ) -> bool {
        let now = Instant::now();
        if !idle {
            *polls = None;
            return false;
        }
        let (start, previous) = match *polls {
            Some(p) if now - p.last < Duration::from_millis(1) => (p.start, p.regs),
            _ => (now, None),
        };
        let mut slept = false;
        let mut current = None;
        if now - start > Duration::from_millis(20) {
            current = regs();
            let mut until = now + Duration::from_millis(1);
            if let Some(irq) = next_irq() {
                until = until.min(irq);
            }
            if current.is_some() && current == previous && until >= now + PIT_POLL_SLEEP {
                crate::timer::sleep_until(until);
                slept = true;
            }
        }
        *polls = Some(KbdPolls { start, last: Instant::now(), regs: current });
        slept
    }

    /// Boucle d'attente d'une touche par scrutation (FreeCOM à l'invite) :
    /// au-delà de 20 ms d'appels rapprochés (moins de 1 ms entre deux) sans
    /// touche ni autre service entre eux, chaque appel cède 1 ms à l'hôte au
    /// lieu d'occuper un cœur. Un jeu qui scrute une fois par image n'est pas
    /// concerné.
    ///
    /// `keyed` : l'appel scrute le clavier (une touche en attente interrompt l'attente) ; sinon
    /// il lit l'horloge (INT 21h AH=2Ch/2Ah), dont la résolution (10 ms) rend le sommeil sans effet.
    fn idle_poll(&mut self, keyed: bool) {
        let now = Instant::now();
        if keyed && (!self.keys.is_empty() || bios::peek_key(self.vm.mem()).is_some()) {
            self.idle_polls = None;
            return;
        }
        let start = match self.idle_polls {
            // 1 ms : une boucle servie par un extendeur (changement de mode, IRQ de la GUS entre deux appels : FANTASY_DRAGON)
            // n'est pas coupée ; un jeu qui lit l'heure une fois par image en reste loin.
            Some((start, last)) if now - last < Duration::from_millis(1) => start,
            _ => now,
        };
        // Sans dépasser la prochaine IRQ d'horloge : un sommeil fixe de 1 ms retardait l'IRQ 0 que le
        // lecteur MIDAS arme 0,5 ms avant la synchronisation verticale (Singularity, qui teste le
        // clavier à chaque image) ; trame perdue 4 fois par seconde, musique 5 % trop lente.
        if now - start > Duration::from_millis(20) {
            let mut until = now + Duration::from_millis(1);
            if let Some(irq) = self.next_timer_irq() {
                until = until.min(irq);
            }
            if until >= now + PIT_POLL_SLEEP {
                crate::timer::sleep_until(until);
            }
        }
        self.idle_polls = Some((start, Instant::now()));
    }

    /// Rapport de `BARE86_PROFILE_IP` : blocs de 16 octets où l'invité était le plus souvent
    /// au battement (adresse linéaire), pour trouver une boucle d'attente active.
    pub fn profile_report(&self) {
        let Some(p) = &self.ip_profile else { return };
        let total: u32 = p.values().sum();
        let mut v: Vec<_> = p.iter().collect();
        v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
        eprintln!("profile: {total} samples, IF=0 in {:.1} %", f64::from(self.ip_profile_if_off) * 100.0 / f64::from(total.max(1)));
        for (blk, n) in v.into_iter().take(15) {
            eprintln!("  {:08X}  {:5.1} %  ({n})", blk << 4, f64::from(*n) * 100.0 / f64::from(total.max(1)));
        }
        // Désassemblage des trois blocs les plus chauds (code 16 ou 32 bits selon le CS courant).
        if let Ok(cpu) = self.vm.state() {
            let bitness = if cpu.seg[1].db { 32 } else { 16 };
            let mut v: Vec<_> = p.iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            for (blk, _) in v.into_iter().take(3) {
                eprintln!("  -- {:08X} ({bitness} bits)", blk << 4);
                for l in crate::debug::disassemble_linear(&cpu, self.vm.mem(), blk << 4, bitness, 8) {
                    eprintln!("     {l}");
                }
            }
        }
    }

    /// Services non gérés rencontrés (vecteur, AH).
    #[cfg(test)]
    pub fn unhandled(&self) -> &BTreeSet<(u8, u8)> {
        &self.unhandled
    }

    /// Image de l'écran : mode graphique, ou texte si une police est chargée.
    pub fn frame(&self) -> Option<(usize, usize, Vec<u32>)> {
        self.image()?.into_pixels()
    }

    /// Image de l'écran, rendue par le fil qui s'en sert : le processeur émulé n'attend que la copie de la mémoire vidéo
    /// (`render_time` des statistiques) ou la relecture d'OpenGL et de Glide.
    fn image(&self) -> Option<Image> {
        let t0 = Instant::now();
        let f = self.image_inner();
        let (took, cost) = (t0.elapsed(), self.render_cost.get());
        self.render_times.borrow_mut().add(took);
        self.render_cost.set(if took > cost { took } else { cost - (cost - took) / 16 });
        f
    }

    fn image_inner(&self) -> Option<Image> {
        // Contexte OpenGL courant : son image remplace celle de la VGA.
        if let Some(g) = self.opengl.borrow_mut().as_mut()
            && let Some((w, h, px)) = g.frame()
        {
            return Some(Image::Pixels(w, h, px));
        }
        // Glide ouvert : son image remplace celle de la VGA (relais de la Voodoo).
        if let Some(g) = self.glide.borrow_mut().as_mut()
            && let Some((w, h, px)) = g.frame()
        {
            return Some(Image::Pixels(w, h, px));
        }
        frame_of(&self.vga.borrow(), self.vm.mem(), self.font.as_ref(), self.started)
    }

    /// L'écran montre un mode graphique : VGA ou VESA graphique, ou image
    /// de Glide ou d'OpenGL.
    fn graphics_shown(&self) -> bool {
        self.opengl.borrow().as_ref().is_some_and(|g| g.active)
            || self.glide.borrow().as_ref().is_some_and(|g| g.active)
            || crate::render::is_graphics(&self.vga.borrow(), self.vm.mem())
    }

    /// Police du mode texte (rendu en image : fenêtre, captures).
    /// Captures toutes les `every` (`--shot-every`), nommées `base-SSSS.png`
    /// d'après le temps écoulé depuis le début de la session.
    pub fn shot_every(&mut self, base: &str, every: Duration) {
        self.shots = Some((base.to_string(), every, self.started + every));
    }

    /// Enregistre la session en vidéo (`--video`).
    pub fn record_video(&mut self, settings: &crate::video::Settings) -> std::result::Result<(), String> {
        self.video = Some(crate::video::VideoOut::start(settings, &self.audio_tap)?);
        Ok(())
    }

    pub fn set_font(&mut self, font: crate::font::Font) {
        self.font = Some(font.into());
    }

    /// Moment propice au rendu d'une image (dans ce thread ; mesuré le
    /// 2026-11-20 : ≈ 50 µs en 320×200 à 256 couleurs, ≈ 110 µs en 320×400,
    /// en EGA ou en VBE, ≈ 0,4 ms en mode texte) en retard de `late` sur son échéance : pendant la partie
    /// visible de la trame, loin du blanc vertical, et loin de la prochaine
    /// interruption d'horloge. Les programmes qui règlent l'IRQ 0 juste
    /// avant le blanc vertical pour l'attendre (Second Reality) le
    /// manquaient, et perdaient une trame ; Unreal relance le PIT en mode 0
    /// à chaque synchronisation verticale et compte ses trames dans
    /// l'interruption : une IRQ retardée par le rendu lui faisait perdre
    /// ≈ 4 s à sa transition de 70 s. Sans plus attendre au-delà de deux
    /// périodes.
    fn render_now(&self, now: Instant, late: Duration) -> bool {
        if late >= 2 * FRAME_PERIOD {
            return true;
        }
        if !(PRESENT_AFTER..=PRESENT_BEFORE).contains(&self.vga.borrow().until_vblank()) {
            return false;
        }
        // Passé FRAME_PERIOD / 4 de retard, plus de marge de 2 ms (horloge trop rapide pour la laisser), mais toujours
        // celle du rendu lui-même : Sunflower en 640×480 met 0,25 ms en médiane, jusqu'à 1,2 ms, et un rendu forcé à
        // quelques dizaines de µs d'une IRQ 0 la retardait de plus de 500 µs (une fois sur 20 environ, 2026-12-13).
        // Au-delà d'une période de retard, le rendu a lieu quoi qu'il en soit.
        // Une IRQ déjà levée et pas encore injectée (le programme a IF à 0, ou une fenêtre d'injection est demandée) n'est plus la
        // « prochaine » : le rendu qui commence alors la retarde de toute sa durée (mesuré le 2026-12-13 : les 100 retards d'IRQ 0
        // de 40 s de Sunflower en enregistrement avaient leur échéance avant le début d'un rendu ; 3 à 7 après ce correctif).
        if late < FRAME_PERIOD && self.pic.borrow().pending().is_some() {
            return false;
        }
        let clear = if late >= FRAME_PERIOD { Duration::ZERO } else if late >= FRAME_PERIOD / 4 { self.render_cost.get() * 3 / 2 + Duration::from_micros(50) } else { RENDER_CLEAR };
        self.next_timer_irq().is_none_or(|t| t.saturating_duration_since(now) >= clear)
    }

    /// Image envoyée à l'affichage de l'hôte, à 70 Hz.
    fn present_frame(&mut self) {
        let since = self.last_frame.map(|t| t.elapsed());
        if since.is_some_and(|d| d < FRAME_PERIOD) {
            return;
        }
        if let Some(d) = since
            && !self.render_now(Instant::now(), d - FRAME_PERIOD)
        {
            return;
        }
        self.last_frame = Some(Instant::now());
        self.check_text_ui();
        if let Some(image) = self.image() {
            let graphics = self.text_ui || self.graphics_shown();
            self.host.display.present(crate::host::Frame { image, graphics });
        }
    }

    /// Page texte active (mode texte couleur seulement) : adresse et taille.
    fn text_page(&self) -> Option<std::ops::Range<usize>> {
        let mem = self.vm.mem();
        if !matches!(mem.read_u8(0x449), 0..=3) || crate::render::is_graphics(&self.vga.borrow(), mem) {
            return None;
        }
        let cols = usize::from(mem.read_u16(0x44A)).clamp(40, 132);
        let rows = (usize::from(mem.read_u8(0x484)) + 1).clamp(25, 60);
        let start = 0xB8000 + usize::from(mem.read_u16(0x44E)).min(0x7000);
        Some(start..(start + cols * rows * 2).min(0xC0000))
    }

    /// Écran texte écrit par le programme lui-même depuis le dernier
    /// service de l'hôte : `text_ui` levé (seulement quand une fenêtre
    /// reçoit les images, c'est-à-dire pour `--window-auto`).
    fn check_text_ui(&mut self) {
        if self.text_ui || !self.host.wants_frames {
            return;
        }
        let (Some(shadow), Some(page)) = (&self.text_shadow, self.text_page()) else { return };
        let mem = self.vm.mem();
        let mut buf = [0u8; 512];
        let changed = shadow.len() != page.len()
            || shadow.chunks(buf.len()).enumerate().any(|(i, old)| {
                let now = &mut buf[..old.len()];
                mem.read(page.start + i * 512, now);
                now != old
            });
        if changed && shadow.len() == page.len() {
            self.text_ui = true;
            self.text_shadow = None;
        }
    }

    fn refresh_text_shadow(&mut self) {
        if self.text_ui || !self.host.wants_frames {
            return;
        }
        let Some(page) = self.text_page() else {
            self.text_shadow = None;
            return;
        };
        let mem = self.vm.mem();
        let shadow = self.text_shadow.get_or_insert_with(Vec::new);
        shadow.resize(page.len(), 0);
        mem.read(page.start, shadow);
    }

    /// Texte de la page active de l'écran.
    pub fn screen_text(&self) -> Vec<String> {
        bios::screen_text(self.vm.mem())
    }

    /// Framebuffer SVGA : (octets non nuls, position du premier), pour `--stats`.
    pub fn fb_nonzero(&self) -> (usize, Option<usize>) {
        let v = self.vga.borrow();
        let fb = v.fb();
        (fb.iter().filter(|&&b| b != 0).count(), fb.iter().position(|&b| b != 0))
    }

    /// Octet de la fenêtre graphique : tampon linéaire en chain4, plan 0 sinon (tests).
    #[cfg(test)]
    pub fn vga_byte(&self, off: usize) -> u8 {
        let v = self.vga.borrow();
        if v.chain4() { v.linear_byte(off) } else { v.plane_byte(0, off) }
    }

    #[cfg(test)]
    pub fn vga(&self) -> std::cell::Ref<'_, Vga> {
        self.vga.borrow()
    }
}

impl From<Error> for String {
    fn from(e: Error) -> Self {
        e.0
    }
}

/// INT 15h AH=C2h (souris PS/2) : AL = fonction ; rend le statut (AH).
fn ps2_bios(ps2: &mut crate::mouse::Ps2, pic: &RefCell<Pic>, cpu: &mut crate::interp::Cpu, mem: &crate::mem::GuestMem) -> u8 {
    use crate::hle::{BX, CX, DX, ES};
    match cpu.lo(AX) {
        // Activation (BH=1) ou arrêt : il faut une routine.
        0x00 => {
            let on = cpu.hi(BX) == 1;
            if on && !ps2.handler {
                return 0x05;
            }
            ps2.enabled = on;
            if on {
                pic.borrow_mut().unmask(12);
            }
            0
        }
        // Réinitialisation : identifiant 00h, arrêtée.
        0x01 => {
            ps2.enabled = false;
            cpu.set_w(BX, 0x00AA);
            0
        }
        // Fréquence, résolution, échelle : acceptées.
        0x02 | 0x03 => 0,
        0x04 => {
            cpu.set_hi(BX, 0);
            0
        }
        // Initialisation (BH = taille du paquet) : 3 octets seulement.
        0x05 => {
            ps2.enabled = false;
            if cpu.hi(BX) == 3 { 0 } else { 0x02 }
        }
        0x06 => {
            if cpu.hi(BX) == 0 {
                // État : activée, résolution 4 points/mm, 100 échantillons/s.
                cpu.set_lo(BX, if ps2.enabled { 0x20 } else { 0 });
                cpu.set_lo(CX, 2);
                cpu.set_lo(DX, 100);
            }
            0
        }
        // Routine du pilote en ES:BX (0:0 : retirée).
        0x07 => {
            let (seg, off) = (cpu.sreg(ES), cpu.w(BX));
            mem.write_u16(bios::PS2_HANDLER, off);
            mem.write_u16(bios::PS2_HANDLER + 2, seg);
            ps2.handler = seg != 0 || off != 0;
            if !ps2.handler {
                ps2.enabled = false;
            }
            0
        }
        _ => 0x01,
    }
}

#[cfg(test)]
mod kbd_poll_tests {
    use super::*;

    /// Une lecture après 50 ms de scrutation : vrai si elle dort.
    fn read(polls: &mut Option<KbdPolls>, ecx: u32) -> bool {
        polls.as_mut().unwrap().last = Instant::now();
        Pc::<crate::kvm::KvmVm>::kbd_poll(polls, true, || Some([0, 0, ecx, 0, 0, 0, 0, 0, 0]), || None)
    }

    #[test]
    fn only_a_loop_that_does_not_progress_yields() {
        let start = Instant::now() - Duration::from_millis(50);
        let mut polls = Some(KbdPolls { start, last: Instant::now(), regs: None });
        // Temporisation comptée dans ECX : jamais de sommeil.
        for ecx in (0..5).rev() {
            assert!(!read(&mut polls, ecx));
        }
        // Attente d'une touche : les registres ne bougent plus.
        assert!(read(&mut polls, 0));
    }
}

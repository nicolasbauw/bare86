// SPDX-License-Identifier: GPL-3.0-or-later
//! Interpréteur x86 côté hôte pour les rafales d'accès à la mémoire vidéo.
//!
//! Après une sortie MMIO, l'hôte exécute lui-même les instructions suivantes
//! tant qu'elles touchent la VRAM, puis rend la main à la VM. Une rafale de
//! milliers d'accès ne coûte ainsi qu'une sortie de VM.
//!
//! Mode réel uniquement pour l'instant. Toute instruction non gérée, ou qui
//! fauterait, termine la rafale : la VM l'exécute alors nativement.

mod alu;
#[cfg(test)]
pub(crate) mod difftest;
mod exec;

use iced_x86::{Decoder, DecoderOptions, Instruction};
use kvm_bindings::{kvm_regs, kvm_segment, kvm_sregs};

use crate::backend::Backend;
use crate::mem::GuestMem;
use exec::{Bail, Exec, Fast};

/// Accès à la mémoire non mappée (fenêtre VGA) depuis l'interpréteur.
pub trait Mmio {
    /// Vrai si cet accès à l'adresse linéaire est géré ici plutôt qu'en RAM
    /// (fenêtre VGA ; écritures dans la ROM, ignorées).
    fn claims(&self, addr: u32, write: bool) -> bool;
    fn read8(&mut self, addr: u32) -> u8;
    fn write8(&mut self, addr: u32, v: u8);
    /// Vrai si les IN/OUT sur ce port sont servis pendant la rafale (sinon
    /// la rafale s'arrête et le processeur exécute l'instruction).
    fn port_claims(&self, _port: u16) -> bool {
        false
    }
    /// Interruption en attente au PIC : la rafale s'arrête dès que l'invité lève IF (hors ombre
    /// d'interruption), où le processeur servirait l'interruption. Sinon elle attendait la fin de la
    /// rafale : après `popf`, « Meep » lisait alors son cumul de battements avant l'IRQ 0.
    fn irq_waiting(&self) -> bool {
        false
    }
    /// Accès à un port servi interruptions coupées, juste avant lui (`out` : valeur écrite).
    fn port_if_off(&mut self, _port: u16, _out: Option<u32>) {}
    /// Ports servis pendant la rafale seulement interruptions coupées (`out` : valeur écrite) : lecture
    /// verrouillée du PIT. En trois sorties de VM (14 µs en tout), une IRQ 0 échue entre-temps était
    /// livrée dès `popf`, entre la lecture du compteur et celle du cumul des battements : l'heure lue
    /// faisait un bond, puis reculait (« Meep »). En rafale, elle l'est à la fin de la rafale.
    /// Interruptions ouvertes, l'accès revient à la boucle, qui cède l'hôte pendant une attente.
    fn port_claims_if_off(&self, _port: u16, _out: Option<u32>) -> bool {
        false
    }
    fn port_in(&mut self, _port: u16, _size: u8) -> u32 {
        u32::MAX
    }
    fn port_out(&mut self, _port: u16, _size: u8, _v: u32) {}
    /// Adresse hôte du plan lu pour les lectures simples de la fenêtre
    /// (traducteur dynamique) ; nulle sinon.
    fn direct_read_window(&mut self) -> u64 {
        0
    }
    /// Lecture faite directement à ce décalage de la fenêtre : la carte en
    /// chargera ses latches avant leur prochain usage.
    fn direct_read_at(&mut self, _off: u32) {}
    /// Compteur d'activité de la carte (accès émulés, ports servis) : le
    /// traducteur rend la main quand il cesse d'avancer.
    fn activity(&self) -> u64 {
        0
    }
    /// Adresse hôte où les écritures simples dans la fenêtre A0000 peuvent
    /// se faire directement (traducteur dynamique) ; nulle sinon.
    fn direct_write_window(&mut self) -> u64 {
        0
    }
    /// memfd de la VRAM, adresse hôte de son mappage complet et nombre de
    /// régions de 64 Ko (plans) que les fenêtres directes peuvent viser :
    /// le traducteur en fait des vues (`jit::fastmem::VgaViews`).
    fn vram_mapping(&self) -> Option<(i32, u64, usize)> {
        None
    }
    /// Écriture du masque de plans servie par le code traduit
    /// (`Vga::plane_mask_fast`) ; `None` si ce bus ne sert pas 3C5h.
    fn plane_mask_fast(&mut self) -> Option<crate::vga::PlaneMaskFast> {
        None
    }
    /// Vrai si la rafale doit s'arrêter après l'instruction courante.
    fn stop(&self) -> bool {
        false
    }
}

/// Registre de segment avec son descripteur en cache (comme le processeur).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seg {
    pub selector: u16,
    pub base: u32,
    /// Limite en octets (granularité déjà appliquée).
    pub limit: u32,
    /// Type du descripteur (4 bits) : code = bit 3 ; données : E = bit 2, W = bit 1 ;
    /// code : R = bit 1.
    pub typ: u8,
    /// Descripteur de code ou de données (S = 1).
    pub s: bool,
    pub dpl: u8,
    pub present: bool,
    /// D/B : code ou pile 32 bits.
    pub db: bool,
    pub g: bool,
    pub unusable: bool,
}

impl Seg {
    /// Segment de données lecture-écriture du mode réel.
    pub fn real(selector: u16) -> Self {
        Self {
            selector,
            base: u32::from(selector) << 4,
            limit: 0xFFFF,
            typ: 3,
            s: true,
            dpl: 0,
            present: true,
            db: false,
            g: false,
            unusable: false,
        }
    }
}

/// État du CPU invité pendant une rafale.
#[derive(Clone, Debug)]
pub struct Cpu {
    /// AX, CX, DX, BX, SP, BP, SI, DI (ordre de l'encodage x86).
    pub gpr: [u32; 8],
    pub ip: u32,
    pub flags: u32,
    /// ES, CS, SS, DS, FS, GS.
    pub seg: [Seg; 6],
    /// SS.B : pile 32 bits.
    pub stack32: bool,
    pub idt_base: u32,
    pub cr0: u32,
    /// Adresse du dernier défaut de page (CR2) : conservée après la fin du programme.
    pub cr2: u32,
    /// Répertoire de pages (CR3) et CR4 (PSE : pages de 4 Mo).
    pub cr3: u32,
    pub cr4: u32,
    /// TSS (base linéaire, limite) : bitmap des ports en mode protégé et V86.
    pub tr_base: u32,
    pub tr_limit: u32,
    /// Limite de l'IDT ; GDT (base linéaire, limite) : lues par l'exécution à
    /// blanc des portes d'interruption et des chargements de segment en mode protégé.
    pub idt_limit: u16,
    pub gdt_base: u32,
    pub gdt_limit: u16,
    pub(crate) seg_dirty: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StopReason {
    /// Trop d'instructions de suite sans accès VRAM ni port servi : la VM
    /// reprend la main.
    Idle,
    /// Plafond d'instructions par rafale atteint (interruptions, bridage).
    Budget,
    /// Instruction non gérée ou fautive : la VM l'exécutera nativement.
    Unsupported,
    /// Arrêt demandé par le bus (`Mmio::stop`).
    Stopped,
}

#[derive(Debug)]
#[allow(dead_code)] // mmio_accesses et reason : pour le réglage des rafales
pub struct Burst {
    pub instructions: u64,
    pub mmio_accesses: u64,
    pub reason: StopReason,
    /// Rafale servie par l'interpréteur (et non par le traducteur).
    pub interpreted: bool,
    /// Dernière instruction exécutée : `mov ss`/`pop ss` (1) ou `sti` qui lève IF (2), qui masquent les
    /// interruptions jusqu'à la fin de l'instruction suivante (`Backend::set_interrupt_shadow`).
    pub shadow: u8,
}

/// Ombre d'interruption ouverte par `ins` (voir `Burst::shadow`), IF valant `flags` avant elle.
fn opens_shadow(ins: &Instruction, flags: u32) -> u8 {
    use iced_x86::{Code, Mnemonic, OpKind, Register};
    let to_ss = ins.mnemonic() == Mnemonic::Mov && ins.op_kind(0) == OpKind::Register && ins.op_register(0) == Register::SS;
    if to_ss || matches!(ins.code(), Code::Popw_SS | Code::Popd_SS) {
        1
    } else if ins.mnemonic() == Mnemonic::Sti && flags & alu::IF == 0 {
        2
    } else {
        0
    }
}

impl Cpu {
    pub fn from_kvm(r: &kvm_regs, s: &kvm_sregs) -> Self {
        let seg = |x: &kvm_segment| Seg {
            selector: x.selector,
            base: x.base as u32,
            limit: x.limit,
            typ: x.type_,
            s: x.s != 0,
            dpl: x.dpl,
            present: x.present != 0,
            db: x.db != 0,
            g: x.g != 0,
            unusable: x.unusable != 0,
        };
        Self {
            gpr: [r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi].map(|v| v as u32),
            ip: r.rip as u32,
            flags: r.rflags as u32,
            seg: [seg(&s.es), seg(&s.cs), seg(&s.ss), seg(&s.ds), seg(&s.fs), seg(&s.gs)],
            stack32: s.ss.db != 0,
            idt_base: s.idt.base as u32,
            cr0: s.cr0 as u32,
            cr2: s.cr2 as u32,
            cr3: s.cr3 as u32,
            cr4: s.cr4 as u32,
            tr_base: s.tr.base as u32,
            tr_limit: s.tr.limit,
            idt_limit: s.idt.limit,
            gdt_base: s.gdt.base as u32,
            gdt_limit: s.gdt.limit,
            seg_dirty: false,
        }
    }

    /// Mode réel, tous les segments à `seg`, IF levé.
    pub fn real_mode(seg: u16, ip: u16, sp: u16) -> Self {
        let mut gpr = [0; 8];
        gpr[4] = sp.into();
        let s = Seg::real(seg);
        Self { gpr, ip: ip.into(), flags: 0x202, seg: [s; 6], stack32: false, idt_base: 0, cr0: 0, cr2: 0, cr3: 0, cr4: 0, tr_base: 0, tr_limit: 0, idt_limit: 0x3FF, gdt_base: 0, gdt_limit: 0, seg_dirty: true }
    }

    /// Mode protégé (CR0.PE).
    pub fn protected(&self) -> bool {
        self.cr0 & 1 != 0
    }

    /// Mode virtuel 8086 (EFLAGS.VM) : adressage du mode réel, CPL 3, sous
    /// un superviseur (JEMMEX, EMM386).
    pub fn v86(&self) -> bool {
        self.flags & (1 << 17) != 0
    }

    /// Mode protégé avec descripteurs (pas V86).
    pub fn pm(&self) -> bool {
        self.protected() && !self.v86()
    }

    /// Code 32 bits : CS.D, hors V86. En mode réel aussi : un programme revenu du mode protégé sans
    /// recharger un segment 16 bits y exécute toujours du code 32 bits (« Ændemption », MWB, 1996).
    pub fn code32(&self) -> bool {
        !self.v86() && self.seg[1].db
    }

    /// Niveau de privilège courant (DPL de SS, comme le fait SVM ; 3 en V86).
    pub fn cpl(&self) -> u8 {
        if self.v86() {
            3
        } else if self.protected() {
            self.seg[2].dpl
        } else {
            0
        }
    }

    pub fn linear(&self, seg: usize, off: u32) -> u32 {
        self.seg[seg].base.wrapping_add(off)
    }

    /// Recopie l'état ; renvoie vrai si les registres de segment ont changé.
    pub fn to_kvm(&self, r: &mut kvm_regs, s: &mut kvm_sregs) -> bool {
        let g = self.gpr.map(u64::from);
        (r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi) = (g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7]);
        r.rip = self.ip.into();
        r.rflags = self.flags.into();
        if self.seg_dirty {
            for (dst, src) in [&mut s.es, &mut s.cs, &mut s.ss, &mut s.ds, &mut s.fs, &mut s.gs].into_iter().zip(self.seg) {
                dst.selector = src.selector;
                dst.base = src.base.into();
                dst.limit = src.limit;
            }
        }
        self.seg_dirty
    }
}

/// Lit `buf.len()` octets à l'adresse linéaire `lin` de l'invité, page par
/// page à travers sa pagination ; `false` si une page est absente.
pub fn read_linear(cpu: &Cpu, mem: &GuestMem, lin: u32, buf: &mut [u8]) -> bool {
    let mut done = 0;
    while done < buf.len() {
        let at = lin.wrapping_add(done as u32);
        let n = (0x1000 - (at & 0xFFF) as usize).min(buf.len() - done);
        match exec::translate(cpu, mem, at, false, false) {
            Some(p) if p as usize + n <= mem.size() => mem.read(p as usize, &mut buf[done..done + n]),
            _ => return false,
        }
        done += n;
    }
    true
}

/// Écrit `data` à l'adresse linéaire `lin` de l'invité (pagination, bits A
/// et D posés comme par le processeur) ; `false` si une page est absente.
pub fn write_linear(cpu: &Cpu, mem: &GuestMem, lin: u32, data: &[u8]) -> bool {
    let mut done = 0;
    while done < data.len() {
        let at = lin.wrapping_add(done as u32);
        let n = (0x1000 - (at & 0xFFF) as usize).min(data.len() - done);
        match exec::translate(cpu, mem, at, true, true) {
            Some(p) if p as usize + n <= mem.size() => mem.write(p as usize, &data[done..done + n]),
            _ => return false,
        }
        done += n;
    }
    true
}

/// Instruction décodée à CS:IP, avec l'indicateur d'adressage 32 bits
/// (taille par défaut du segment de code, inversée par 67h).
fn fetch(cpu: &Cpu, mem: &GuestMem) -> Option<(Instruction, bool, Fast)> {
    DECODED.with(|c| fetch_with(cpu, mem, &mut c.borrow_mut()).map(|e| (e.ins, e.addr32, e.fast)))
}

/// `fetch` avec le cache de décodage déjà emprunté (une fois par rafale).
///
/// Cache (le décodeur coûtait ≈ 15 % du temps de l'interpréteur dans les
/// scènes en 16 bits de Second Reality) : entrée valable si l'adresse
/// physique, l'IP (les cibles de saut en dépendent), la taille du code et
/// les octets mêmes de l'instruction sont identiques (le code modifié est
/// donc redécodé). Les octets sont lus d'un bloc de 16 et comparés sous
/// masque : la consultation coûtait autant que l'exécution. Rend l'entrée
/// elle-même (la dernière case, hors cache, pour une lecture lente).
fn fetch_with<'c>(cpu: &Cpu, mem: &GuestMem, cache: &'c mut [Decoded]) -> Option<&'c Decoded> {
    let code32 = cpu.code32();
    let ip = if code32 { cpu.ip } else { cpu.ip & 0xFFFF };
    let at = cpu.seg[1].base.wrapping_add(ip);
    let phys = exec::translate(cpu, mem, at, false, false)?;
    // 16 octets d'un tenant en mémoire physique : sans pagination, ou sans
    // franchir la page.
    let contiguous = cpu.cr0 & (1 << 31) == 0 || at & 0xFFF <= 0x1000 - 16;
    if !contiguous || phys as usize + 16 > mem.size() {
        let (ins, addr32, fast) = fetch_slow(cpu, mem, at, ip, code32)?;
        let e = &mut cache[DECODE_CACHE];
        *e = Decoded { valid: false, ins, addr32, fast, ..Decoded::default() };
        return Some(e);
    }
    let raw = mem.read_u128(phys as usize);
    let slot = (phys as usize ^ (phys as usize >> 12)) & (DECODE_CACHE - 1);
    if {
        let e = &cache[slot];
        e.valid && e.phys == phys && e.ip == ip && e.code32 == code32 && raw & e.mask == e.key
    } {
        return Some(&cache[slot]);
    }
    let bytes = raw.to_le_bytes();
    let (ins, addr32, fast) = decode(&bytes[..15], ip, code32)?;
    let mask = if ins.len() >= 16 { u128::MAX } else { (1u128 << (8 * ins.len())) - 1 };
    cache[slot] = Decoded { valid: true, phys, ip, code32, mask, key: raw & mask, ins, addr32, fast };
    Some(&cache[slot])
}

/// Lecture page par page (instruction à cheval sur deux pages paginées, ou
/// en fin de mémoire), sans cache : on s'arrête à la première page absente ;
/// le décodage échoue si l'instruction la franchit.
fn fetch_slow(cpu: &Cpu, mem: &GuestMem, at: u32, ip: u32, code32: bool) -> Option<(Instruction, bool, Fast)> {
    let mut bytes = [0u8; 15];
    let mut n = 0;
    while n < bytes.len() {
        let lin = at.wrapping_add(n as u32);
        let Some(p) = exec::translate(cpu, mem, lin, false, false) else { break };
        let p = p as usize;
        let len = (bytes.len() - n).min(0x1000 - (lin as usize & 0xFFF)).min(mem.size().saturating_sub(p));
        if len == 0 {
            break;
        }
        mem.read(p, &mut bytes[n..n + len]);
        n += len;
    }
    decode(&bytes[..n], ip, code32)
}

fn decode(bytes: &[u8], ip: u32, code32: bool) -> Option<(Instruction, bool, Fast)> {
    let bitness = if code32 { 32 } else { 16 };
    let ins = Decoder::with_ip(bitness, bytes, u64::from(ip), DecoderOptions::NONE).decode();
    if ins.is_invalid() {
        return None;
    }
    let prefix67 = bytes[..ins.len()]
        .iter()
        .take_while(|b| matches!(b, 0x26 | 0x2E | 0x36 | 0x3E | 0x64 | 0x65 | 0x66 | 0x67 | 0xF0 | 0xF2 | 0xF3))
        .any(|&b| b == 0x67);
    Some((ins, code32 != prefix67, exec::classify(&ins)))
}

/// Entrées du cache de décodage (puissance de 2), plus une case pour les
/// lectures lentes.
const DECODE_CACHE: usize = 4096;

#[derive(Clone, Copy, Default)]
struct Decoded {
    valid: bool,
    phys: u32,
    ip: u32,
    code32: bool,
    /// Octets de l'instruction (sous `mask`, sa longueur).
    mask: u128,
    key: u128,
    ins: Instruction,
    addr32: bool,
    fast: Fast,
}

thread_local! {
    static DECODED: std::cell::RefCell<Box<[Decoded]>> = std::cell::RefCell::new(vec![Decoded::default(); DECODE_CACHE + 1].into_boxed_slice());
}

/// États que l'interpréteur laisse entièrement au processeur : pas à pas.
fn unsupported_mode(cpu: &Cpu) -> bool {
    cpu.flags & alu::TF != 0
}

/// Résultat d'un pas isolé (tests différentiels).
#[cfg(test)]
pub(crate) struct Stepped {
    pub ins: Instruction,
    pub flags_push: Option<u32>,
}

/// Exécute une instruction (une seule itération de REP, comme le pas à pas
/// du processeur). `None` : l'interpréteur renonce, état inchangé.
#[cfg(test)]
pub(crate) fn step_once<M: Mmio>(cpu: &mut Cpu, mem: &GuestMem, mmio: &mut M) -> Option<Stepped> {
    if unsupported_mode(cpu) {
        return None;
    }
    let (ins, addr32, fast) = fetch(cpu, mem)?;
    let mut ex = Exec { cpu, mem, mmio, mmio_hits: 0, rep_budget: 1, flags_push: None, addr32, dry: None };
    ex.run(&ins, fast).ok()?;
    Some(Stepped { ins, flags_push: ex.flags_push })
}

/// Instruction à CS:EIP (sonde BARE86_JITPROBE).
pub fn describe_at(cpu: &Cpu, mem: &GuestMem) -> String {
    match fetch(cpu, mem) {
        Some((ins, ..)) => format!("{:08X} {ins}", cpu.seg[1].base.wrapping_add(cpu.ip)),
        None => format!("{:08X} (fetch failed, mode?)", cpu.seg[1].base.wrapping_add(cpu.ip)),
    }
}

/// Itérations d'un `rep` entre deux consultations de l'arrêt (`Mmio::stop`) : ≈ 20 à 50 µs.
const REP_SLICE: u64 = 1024;

/// Exécute une rafale à partir de l'état courant.
/// `idle_limit` : instructions de suite sans MMIO avant de rendre la main ;
/// `budget` : plafond d'instructions (et d'itérations de REP) de la rafale.
pub fn run_burst<M: Mmio>(cpu: &mut Cpu, mem: &GuestMem, mmio: &mut M, idle_limit: u64, budget: u64) -> Burst {
    DECODED.with(|c| run_burst_with(cpu, mem, mmio, idle_limit, budget, &mut c.borrow_mut()))
}

fn run_burst_with<M: Mmio>(cpu: &mut Cpu, mem: &GuestMem, mmio: &mut M, idle_limit: u64, budget: u64, cache: &mut [Decoded]) -> Burst {
    let mut instructions = 0;
    let mut steps = 0u32;
    let mut mmio_accesses = 0;
    let mut idle = 0;
    let mut shadow = 0;
    // IF levé par une instruction de la rafale (`popf`, `sti`, `iret`…), une interruption en attente.
    let mut if_opened = false;
    let reason = loop {
        if if_opened && shadow == 0 {
            break StopReason::Stopped;
        }
        // Jamais entre `mov ss` et l'instruction suivante (`mov sp`, en général) : une IRQ injectée là
        // empilerait sur la nouvelle pile avec l'ancien pointeur.
        if instructions >= budget && shadow == 0 {
            break StopReason::Budget;
        }
        if idle >= idle_limit && shadow == 0 {
            break StopReason::Idle;
        }
        // Pas à pas : laissé au processeur.
        if unsupported_mode(cpu) {
            break StopReason::Unsupported;
        }
        let Some(e) = fetch_with(cpu, mem, cache) else { break StopReason::Unsupported };
        // Un `rep` est découpé en tranches de `REP_SLICE` itérations (il reprend là où il s'est arrêté) :
        // d'un bloc, une copie de 64 000 octets vers la VRAM des plans tenait l'interpréteur 1 à 2 ms
        // sans consulter le battement, et l'IRQ 0 attendait d'autant (countup, Abort99).
        let rep_budget = budget.saturating_sub(instructions).clamp(1, REP_SLICE);
        let opens = opens_shadow(&e.ins, cpu.flags);
        let if_before = cpu.flags & alu::IF;
        let mut ex = Exec { cpu: &mut *cpu, mem, mmio: &mut *mmio, mmio_hits: 0, rep_budget, flags_push: None, addr32: e.addr32, dry: None };
        let result = ex.run(&e.ins, e.fast);
        let (hits, used) = (ex.mmio_hits, rep_budget - ex.rep_budget);
        mmio_accesses += hits;
        // Une par itération d'un `rep` (au moins une : ECX = 0, ou
        // instruction simple).
        instructions += used.max(1);
        idle = if hits == 0 { idle + 1 } else { 0 };
        if let Err(Bail) = result {
            break StopReason::Unsupported;
        }
        shadow = opens;
        if_opened |= if_before == 0 && cpu.flags & alu::IF != 0 && mmio.irq_waiting();
        // Arrêt demandé par le bus (battement, changement de configuration
        // de la carte) : une affaire de politique, pas d'exactitude ;
        // consulté toutes les 16 instructions (il évalue la configuration VGA).
        steps = steps.wrapping_add(1);
        if shadow == 0 && (steps & 15 == 0 || used >= REP_SLICE) && mmio.stop() {
            break StopReason::Stopped;
        }
    };
    Burst { instructions, mmio_accesses, reason, interpreted: true, shadow }
}

/// Attente active pure à partir de `start` ? L'interpréteur exécute à blanc
/// (écritures dans une mémoire superposée, état de l'invité intact) au plus
/// `max` instructions. Vrai si, après un premier tour qui peut écrire
/// (pile, variables recopiées), un tour complet ramène exactement au même
/// état : mêmes registres au point de départ, même mémoire superposée (un
/// emplacement de pile peut changer au cours du tour, deux appels y laissant
/// des adresses de retour différentes), ni port ni accès claimé par `mmio`.
/// La boucle est alors un point fixe : sans interruption, l'invité ne
/// progresse plus.
pub fn probe_spin<M: Mmio>(start: &Cpu, mem: &GuestMem, mmio: &mut M, max: u64) -> bool {
    if unsupported_mode(start) {
        return false;
    }
    let same = |a: &Cpu, b: &Cpu| a.gpr == b.gpr && a.flags == b.flags && a.seg == b.seg;
    let mut cpu = start.clone();
    let mut overlay = exec::Overlay::default();
    // État au début du tour en cours (après le premier passage au départ).
    let mut lap: Option<(Cpu, exec::OverlayBytes)> = None;
    let mut laps = 0;
    for _ in 0..max {
        let Some((ins, addr32, _)) = fetch(&cpu, mem) else { return false };
        let mut ex = Exec { cpu: &mut cpu, mem, mmio: &mut *mmio, mmio_hits: 0, rep_budget: 1, flags_push: None, addr32, dry: Some(&mut overlay) };
        if ex.step(&ins).is_err() || ex.mmio_hits > 0 {
            return false;
        }
        if cpu.ip == start.ip && cpu.seg[1] == start.seg[1] {
            if let Some((c, bytes)) = &lap
                && same(&cpu, c)
                && overlay.bytes == *bytes
            {
                return true;
            }
            laps += 1;
            if laps > 2 {
                return false;
            }
            lap = Some((cpu.clone(), overlay.bytes.clone()));
        }
    }
    false
}

/// Après une sortie MMIO déjà servie : termine l'instruction en cours sans
/// relancer l'invité, puis exécute une rafale côté hôte et recopie l'état.
pub fn continue_in_host<B: Backend, M: Mmio>(
    vm: &mut B,
    mmio: &mut M,
    idle_limit: u64,
    budget: u64,
) -> crate::backend::Result<Burst> {
    vm.complete_pending(&mut |addr, data, write| {
        for (i, b) in data.iter_mut().enumerate() {
            let a = addr as u32 + i as u32;
            if write {
                mmio.write8(a, *b);
            } else {
                *b = if mmio.claims(a, false) { mmio.read8(a) } else { 0xFF };
            }
        }
    })?;
    let mut cpu = vm.state()?;
    let burst = run_burst(&mut cpu, vm.mem(), mmio, idle_limit, budget);
    vm.set_state(&cpu)?;
    if burst.shadow != 0 {
        vm.set_interrupt_shadow(burst.shadow)?;
    }
    Ok(burst)
}

#[cfg(test)]
mod spin_tests {
    use super::*;

    struct NoMmio;
    impl Mmio for NoMmio {
        fn claims(&self, _: u32, _: bool) -> bool {
            false
        }
        fn read8(&mut self, _: u32) -> u8 {
            0xFF
        }
        fn write8(&mut self, _: u32, _: u8) {}
    }

    /// Code en 1000:0000, pile en 2000:0100, IF levé.
    fn probe(code: &[u8], cx: u32) -> bool {
        let mem = GuestMem::new(0x40000).unwrap();
        mem.write(0x10000, code);
        let mut seg = [Seg::real(0); 6];
        seg[1] = Seg::real(0x1000);
        seg[1].typ = 0xB;
        seg[2] = Seg::real(0x2000);
        let mut gpr = [0u32; 8];
        gpr[1] = cx;
        gpr[4] = 0x100;
        let cpu = Cpu {
            gpr,
            ip: 0,
            flags: 0x202,
            seg,
            stack32: false,
            idt_base: 0,
            cr0: 0,
            cr2: 0,
            cr3: 0,
            cr4: 0,
            tr_base: 0,
            tr_limit: 0,
            idt_limit: 0x3FF,
            gdt_base: 0,
            gdt_limit: 0,
            seg_dirty: false,
        };
        let before = mem.read_u32(0x20000 + 0xFC);
        let spin = probe_spin(&cpu, &mem, &mut NoMmio, 1024);
        // À blanc : la pile de l'invité n'a pas été écrite.
        assert_eq!(mem.read_u32(0x20000 + 0xFC), before);
        spin
    }

    /// Mode réel avec CS.D = 1 (« big real mode ») : immédiats et adresses de 32 bits.
    #[test]
    fn real_mode_code_follows_cs_size() {
        let mem = GuestMem::new(0x40000).unwrap();
        // mov esi, 00012345h (sans préfixe 66h) ; mov ecx, 300h ; hlt
        mem.write(0x10000, &[0xBE, 0x45, 0x23, 0x01, 0x00, 0xB9, 0x00, 0x03, 0x00, 0x00, 0xF4]);
        let mut cpu = Cpu::real_mode(0x1000, 0, 0x100);
        cpu.seg[1].db = true;
        cpu.seg[1].typ = 0xB;
        let burst = run_burst(&mut cpu, &mem, &mut NoMmio, u64::MAX, 2);
        assert_eq!(burst.instructions, 2);
        assert_eq!((cpu.gpr[6], cpu.gpr[1], cpu.ip), (0x12345, 0x300, 10));
    }

    #[test]
    fn memory_wait_is_a_spin() {
        // l: mov ax,[0500h] ; cmp ax,1 ; jne l
        assert!(probe(&[0xA1, 0x00, 0x05, 0x3D, 0x01, 0x00, 0x75, 0xF8], 0));
    }

    #[test]
    fn calls_from_two_sites_reach_a_fixed_point() {
        // 0: call 9 ; 3: call 9 ; 6: jmp 0 ; 8: nop ; 9: ret
        // (le même mot de pile reçoit 0003h puis 0006h à chaque tour)
        assert!(probe(&[0xE8, 0x06, 0x00, 0xE8, 0x03, 0x00, 0xEB, 0xF8, 0x90, 0xC3], 0));
    }

    #[test]
    fn progress_is_not_a_spin() {
        // l: inc word [0500h] ; jmp l
        assert!(!probe(&[0xFF, 0x06, 0x00, 0x05, 0xEB, 0xFA], 0));
        // l: dec cx ; jnz l (boucle de temporisation)
        assert!(!probe(&[0x49, 0x75, 0xFD], 0x100));
        // l: in al,dx ; test al,8 ; jz l (scrutation d'un port)
        assert!(!probe(&[0xEC, 0xA8, 0x08, 0x74, 0xFB], 0));
    }

    /// Mode protégé 32 bits, à la manière de l'extendeur EOS (sulfur) : la boucle
    /// `l: mov ah,21h / int 61h / sub eax,[700h] / cmp eax,1 / jle l` en 0008:00010000 ; la porte 61h
    /// (attributs `gate`) mène à `handler`, en 0018:00000000 (base 5000h), qui trouve en cs:[40h] le
    /// sélecteur 0020h (descriptor haut `data_hi`). Pile en 0010:00030000. `cpl3` : code et pile de
    /// niveau 3 (0028h, 0030h). `paging` : identité par une table de pages aux bits A et D nuls.
    /// Vérifie que la mémoire de l'invité (pile, GDT, IDT, tables de pages) est intacte.
    fn pm_probe(handler: &[u8], gate: u32, data_hi: u32, cpl3: bool, paging: bool) -> bool {
        const SIZE: usize = 0x40000;
        let mem = GuestMem::new(SIZE).unwrap();
        let gdt: [(u32, u32); 7] = [
            (0, 0),
            (0x0000_FFFF, 0x00CF_9B00),
            (0x0000_FFFF, 0x00CF_9300),
            (0x5000_FFFF, 0x00CF_9B00),
            (0x0000_FFFF, data_hi),
            (0x0000_FFFF, 0x00CF_FB00),
            (0x0000_FFFF, 0x00CF_F300),
        ];
        for (i, (lo, hi)) in gdt.iter().enumerate() {
            mem.write_u32(0x1000 + 8 * i, *lo);
            mem.write_u32(0x1004 + 8 * i, *hi);
        }
        mem.write_u32(0x2000 + 8 * 0x61, 0x0018_0000);
        mem.write_u32(0x2004 + 8 * 0x61, gate);
        mem.write(0x5000, handler);
        mem.write(0x5040, &[0x20, 0x00]);
        // mov ah,21h ; int 61h ; sub eax,[700h] ; cmp eax,1 ; jle l
        mem.write(0x10000, &[0xB4, 0x21, 0xCD, 0x61, 0x2B, 0x05, 0x00, 0x07, 0x00, 0x00, 0x83, 0xF8, 0x01, 0x7E, 0xF1]);
        if paging {
            mem.write_u32(0x3000, 0x4000 | 7);
            for i in 0..(SIZE >> 12) {
                mem.write_u32(0x4000 + 4 * i, ((i as u32) << 12) | 7);
            }
        }
        let flat = |selector: u16, typ: u8, dpl: u8| Seg { selector, base: 0, limit: u32::MAX, typ, s: true, dpl, present: true, db: true, g: true, unusable: false };
        let (code, data) = if cpl3 { (flat(0x2B, 0xB, 3), flat(0x33, 3, 3)) } else { (flat(0x08, 0xB, 0), flat(0x10, 3, 0)) };
        let mut gpr = [0u32; 8];
        gpr[4] = 0x30000;
        let cpu = Cpu {
            gpr,
            ip: 0x10000,
            flags: 0x202,
            seg: [data, code, data, data, data, data],
            stack32: true,
            idt_base: 0x2000,
            cr0: if paging { 0x8000_0011 } else { 0x11 },
            cr2: 0,
            cr3: 0x3000,
            cr4: 0,
            tr_base: 0,
            tr_limit: 0,
            idt_limit: 0x7FF,
            gdt_base: 0x1000,
            gdt_limit: 0x37,
            seg_dirty: false,
        };
        let mut before = vec![0u8; SIZE];
        mem.read(0, &mut before);
        let spin = probe_spin(&cpu, &mem, &mut NoMmio, 1024);
        let mut after = vec![0u8; SIZE];
        mem.read(0, &mut after);
        assert!(before == after, "exécution à blanc : mémoire de l'invité modifiée");
        spin
    }

    /// push ds ; mov ds,cs:[40h] ; `body` ; mov eax,[600h] ; pop ds ; iretd
    fn handler(body: &[u8]) -> Vec<u8> {
        let mut h = vec![0x1E, 0x2E, 0x8E, 0x1D, 0x40, 0x00, 0x00, 0x00];
        h.extend_from_slice(body);
        h.extend_from_slice(&[0xA1, 0x00, 0x06, 0x00, 0x00, 0x1F, 0xCF]);
        h
    }

    const INT_GATE: u32 = 0x0000_8E00;
    const DATA: u32 = 0x00CF_9300;

    #[test]
    fn pm_wait_through_an_extender_service_is_a_spin() {
        assert!(pm_probe(&handler(&[]), INT_GATE, DATA, false, false));
        // Porte de trappe, et sous pagination (bits A et D des tables laissés à zéro).
        assert!(pm_probe(&handler(&[]), 0x0000_8F00, DATA, false, false));
        assert!(pm_probe(&handler(&[]), INT_GATE, DATA, false, true));
    }

    #[test]
    fn pm_service_with_side_effects_is_not_a_spin() {
        // inc dword [600h] : le service fait progresser l'état.
        assert!(!pm_probe(&handler(&[0xFF, 0x05, 0x00, 0x06, 0x00, 0x00]), INT_GATE, DATA, false, false));
        // in al,40h : le service lit un port.
        assert!(!pm_probe(&handler(&[0xE4, 0x40]), INT_GATE, DATA, false, true));
    }

    #[test]
    fn pm_int_refuses_other_gates_and_privilege_changes() {
        let h = handler(&[]);
        // Porte de tâche, porte 16 bits, porte absente.
        for gate in [0x0000_8500, 0x0000_8600, 0x0000_0E00] {
            assert!(!pm_probe(&h, gate, DATA, false, false), "porte {gate:08X}");
        }
        // Niveau 3 : porte de DPL 0 (#GP), puis porte de DPL 3 vers un code de niveau 0 (changement de pile).
        assert!(!pm_probe(&h, INT_GATE, DATA, true, false));
        assert!(!pm_probe(&h, 0x0000_EE00, DATA, true, false));
    }

    #[test]
    fn pm_segment_load_that_would_set_the_accessed_bit_is_refused() {
        assert!(!pm_probe(&handler(&[]), INT_GATE, 0x00CF_9200, false, false));
    }
}

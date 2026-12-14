// SPDX-License-Identifier: GPL-3.0-or-later
//! Diagnostic `BARE86_JIT_WHY=1` : pourquoi le travail des rafales revient à
//! l'interpréteur (chemin lent) plutôt qu'au traducteur. Sans la variable,
//! un seul test d'un booléen par rafale.
//!
//! Rapport en fin de programme (`report`) :
//! - rafales et instructions par cause : traducteur non engagé (politique),
//!   mode non éligible (mode réel, V86, pagination, code ou pile 16 bits,
//!   segment de limite < 4 Go, bases différentes), ou traducteur ;
//! - pas d'interpréteur du traducteur par première instruction refusée
//!   (`Code` d'iced) : ce qu'il faudrait ajouter à la liste blanche ;
//! - blocs traduits par motif de fin (saut, limite de taille, instruction
//!   refusée) ;
//! - ports servis pendant les rafales, instruction qui a arrêté les rafales
//!   (`Unsupported`), et sites de fin de rafale pondérés par les instructions
//!   interprétées, avec le code qui suit les trois premiers (la boucle qui
//!   tourne dans l'interpréteur).
//!
//! Relevé du 2026-12-14 (docs/A-FAIRE.md) : `BARE86_JIT_WHY=1 bare86 --stats …`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use crate::interp::{Cpu, StopReason};

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("BARE86_JIT_WHY").is_some())
}

#[derive(Default)]
struct Why {
    /// Cause → [rafales, instructions, ns, ports, accès VRAM émulés].
    bursts: HashMap<String, [u64; 5]>,
    /// Arrêts de rafale par motif.
    stops: HashMap<String, u64>,
    /// Pas d'interpréteur dans le traducteur, par instruction refusée.
    refused: HashMap<String, u64>,
    /// Blocs traduits par motif de fin.
    ends: HashMap<String, u64>,
    /// Instruction refusée par l'interpréteur en fin de rafale
    /// (`Unsupported`), par cause.
    unsupported: HashMap<String, u64>,
    /// Instructions interprétées par adresse de fin de rafale (CS:EIP,
    /// instruction) : l'endroit du code qui tourne dans l'interpréteur.
    sites: HashMap<String, u64>,
    /// Ports servis pendant les rafales.
    ports: HashMap<u16, u64>,
    /// Code qui suit chaque site (relevé au premier passage).
    code: HashMap<String, Vec<String>>,
}

static WHY: Mutex<Option<Why>> = Mutex::new(None);

fn with(f: impl FnOnce(&mut Why)) {
    f(WHY.lock().unwrap().get_or_insert_with(Why::default));
}

/// Première condition d'éligibilité qui manque (miroir de `common_base`).
pub fn ineligible(cpu: &Cpu) -> Option<&'static str> {
    let four_gb = |i: usize| cpu.seg[i].limit == 0xFFFF_FFFF && !cpu.seg[i].unusable;
    Some(if cpu.cr0 & 1 == 0 {
        "real mode"
    } else if cpu.flags & 0x0002_0000 != 0 {
        "v86"
    } else if cpu.cr0 & 0x8000_0000 != 0 {
        "paging"
    } else if cpu.flags & 0x100 != 0 {
        "trap flag"
    } else if !cpu.code32() {
        "16-bit code"
    } else if !cpu.stack32 {
        "16-bit stack"
    } else if !four_gb(1) {
        "CS limit < 4 GB"
    } else if !four_gb(2) {
        "SS limit < 4 GB"
    } else if !four_gb(3) {
        "DS limit < 4 GB"
    } else if !four_gb(0) {
        "ES limit < 4 GB"
    } else if cpu.seg[2].base != cpu.seg[1].base || cpu.seg[3].base != cpu.seg[1].base {
        "SS/DS base != CS base"
    } else {
        return None;
    })
}

/// Rafale servie (`jit` : confiée au traducteur ; `interpreted` : faite
/// entièrement par l'interpréteur). `cpu` : état après la rafale.
#[allow(clippy::too_many_arguments)]
pub fn burst(cpu: &Cpu, mem: &crate::mem::GuestMem, jit: bool, interpreted: bool, instructions: u64, stop: &StopReason, t: Duration, ports: u64, vram: u64) {
    let mode = ineligible(cpu).unwrap_or("eligible");
    let cause = match (jit, interpreted) {
        (false, _) => format!("jit not engaged, {mode}"),
        (true, true) => format!("ineligible: {mode}"),
        (true, false) => "jit".to_string(),
    };
    with(|w| {
        let e = w.bursts.entry(cause.clone()).or_default();
        e[0] += 1;
        e[1] += instructions;
        e[2] += t.as_nanos() as u64;
        e[3] += ports;
        e[4] += vram;
        *w.stops.entry(format!("{cause}: {stop:?}")).or_default() += 1;
        if interpreted || !jit {
            let d = crate::interp::describe_at(cpu, mem);
            let key = format!("{:04X}:{:08X} {}", cpu.seg[1].selector, cpu.ip, d.split_once(' ').map_or("", |(_, i)| i));
            *w.sites.entry(key.clone()).or_default() += instructions;
            w.code.entry(key).or_insert_with(|| {
                if cpu.cr0 & 1 == 0 || cpu.flags & (1 << 17) != 0 {
                    crate::debug::disassemble(mem, cpu.seg[1].selector, cpu.ip as u16, 120)
                } else {
                    crate::debug::disassemble_linear(cpu, mem, cpu.linear(1, cpu.ip), if cpu.code32() { 32 } else { 16 }, 40)
                }
            });
        }
        if *stop == StopReason::Unsupported {
            let d = crate::interp::describe_at(cpu, mem);
            let ins = d.split_once(' ').map_or(d.as_str(), |(_, i)| i);
            *w.unsupported.entry(format!("{cause}: {ins}")).or_default() += 1;
        }
    });
}

/// Port servi pendant une rafale.
pub fn port(port: u16) {
    with(|w| *w.ports.entry(port).or_default() += 1);
}

/// Pas d'interpréteur dans une rafale du traducteur (instruction refusée).
pub fn refused(what: String) {
    with(|w| *w.refused.entry(what).or_default() += 1);
}

/// Bloc traduit, par motif de fin.
pub fn block_end(what: String) {
    with(|w| *w.ends.entry(what).or_default() += 1);
}

fn top<K: std::fmt::Display>(v: impl Iterator<Item = (K, u64)>, n: usize) -> Vec<(K, u64)> {
    let mut v: Vec<_> = v.collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.1));
    v.truncate(n);
    v
}

pub fn report() {
    let g = WHY.lock().unwrap();
    let Some(w) = g.as_ref() else { return };
    eprintln!("[why] bursts by cause (bursts, instructions, host ms, ns/instruction, ports, emulated VRAM accesses):");
    let mut b: Vec<_> = w.bursts.iter().collect();
    b.sort_by(|x, y| y.1[1].cmp(&x.1[1]));
    for (k, [n, i, ns, p, v]) in b {
        eprintln!("[why]   {n:>9} {i:>12} {:>8} {:>7.1} {p:>10} {v:>10}  {k}", ns / 1_000_000, *ns as f64 / (*i).max(1) as f64);
    }
    let ports = top(w.ports.iter().map(|(p, n)| (format!("{p:03X}h"), *n)), 12);
    eprintln!("[why] ports served in bursts: {}", ports.iter().map(|(p, n)| format!("{p}={n}")).collect::<Vec<_>>().join(" "));
    eprintln!("[why] burst stops:");
    for (k, n) in top(w.stops.iter().map(|(k, n)| (k, *n)), 20) {
        eprintln!("[why]   {n:>9} {k}");
    }
    eprintln!("[why] instructions that ended bursts (Unsupported):");
    for (k, n) in top(w.unsupported.iter().map(|(k, n)| (k, *n)), 20) {
        eprintln!("[why]   {n:>9} {k}");
    }
    eprintln!("[why] interpreted instructions by burst end site:");
    let sites = top(w.sites.iter().map(|(k, n)| (k, *n)), 12);
    for (k, n) in &sites {
        eprintln!("[why]   {n:>12} {k}");
    }
    for (k, _) in sites.iter().take(3) {
        eprintln!("[why] code after {k}:");
        for l in w.code.get(*k).into_iter().flatten() {
            eprintln!("[why]     {l}");
        }
    }
    let total: u64 = w.refused.values().sum();
    eprintln!("[why] interpreter steps inside jit bursts: {total} (first refused instruction):");
    for (k, n) in top(w.refused.iter().map(|(k, n)| (k, *n)), 40) {
        eprintln!("[why]   {n:>9} {:5.1} %  {k}", 100.0 * n as f64 / total.max(1) as f64);
    }
    eprintln!("[why] translated blocks by end:");
    for (k, n) in top(w.ends.iter().map(|(k, n)| (k, *n)), 25) {
        eprintln!("[why]   {n:>9} {k}");
    }
}

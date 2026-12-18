// SPDX-License-Identifier: GPL-3.0-or-later
//! Détecteur de son rejoué (diagnostic de balayage, `BARE86_AUDIOCHECK=1`).
//!
//! Les défauts de synchronisation entre un programme et une carte son (DMA servi trop tôt, tampon relu avant d'être
//! réécrit) font jouer deux fois les mêmes données : un son qui crachote ou « mitraille », sans plantage ni écran
//! noir, que seule l'oreille attrapait (GUS de copycat, FMOD de Vpitrod : 2026-12-18). Un son réel ne se répète pas
//! octet pour octet ; une séquence de 32 octets variés qui revient identique à quelques Ko près est donc un bloc rejoué.
//!
//! Le détecteur lit le flux que le contrôleur DMA remet à la carte (`Dma::read_mem`), canal par canal. Il ne change
//! rien au comportement de la machine ; il écrit `[audio-repeat] ch=N lag=L total=K` quand le compte de fenêtres
//! répétées franchit 1000, 10000, 100000… (`audio_repeat` de tools/survey.py ; `lag` est l'écart le plus fréquent,
//! en octets : la taille du tampon ou du bloc rejoué).

use std::collections::{HashMap, VecDeque};

const WIN: usize = 32;
/// Écart maximal cherché, en octets (un tampon DMA fait au plus quelques dizaines de Ko).
const SPAN: u64 = 1 << 17;
/// Écart minimal : en dessous, ce serait la période d'un son synthétique, pas un bloc rejoué.
const MIN_LAG: u64 = 256;
/// Nombre minimal d'octets différents dans la fenêtre (écarte le silence et les valeurs constantes).
const MIN_DISTINCT: u16 = 8;
const BASE: u64 = 0x100_0000_01B3;

pub struct StreamCheck {
    ch: usize,
    ring: [u8; WIN],
    pos: u64,
    hash: u64,
    /// BASE^WIN, pour retirer l'octet qui sort de la fenêtre.
    out_factor: u64,
    counts: [u16; 256],
    distinct: u16,
    last: HashMap<u64, u64>,
    order: VecDeque<(u64, u64)>,
    pub repeats: u64,
    lags: HashMap<u64, u64>,
    next_report: u64,
}

impl StreamCheck {
    pub fn new(ch: usize) -> Self {
        let mut f = 1u64;
        for _ in 0..WIN {
            f = f.wrapping_mul(BASE);
        }
        Self {
            ch,
            ring: [0; WIN],
            pos: 0,
            hash: 0,
            out_factor: f,
            counts: [0; 256],
            distinct: 0,
            last: HashMap::new(),
            order: VecDeque::new(),
            repeats: 0,
            lags: HashMap::new(),
            next_report: 1000,
        }
    }

    /// Écart le plus fréquent entre un bloc et sa répétition.
    pub fn top_lag(&self) -> u64 {
        self.lags.iter().max_by_key(|&(lag, n)| (*n, *lag)).map_or(0, |(lag, _)| *lag)
    }

    pub fn feed(&mut self, data: &[u8]) {
        for &b in data {
            let i = (self.pos % WIN as u64) as usize;
            let old = self.ring[i];
            self.ring[i] = b;
            self.hash = self.hash.wrapping_mul(BASE).wrapping_add(u64::from(b));
            if self.pos >= WIN as u64 {
                // BASE^WIN : poids de l'octet sorti, après la multiplication qui le décale d'un cran de plus.
                self.hash = self.hash.wrapping_sub(u64::from(old).wrapping_mul(self.out_factor));
                self.counts[usize::from(old)] -= 1;
                if self.counts[usize::from(old)] == 0 {
                    self.distinct -= 1;
                }
            }
            if self.counts[usize::from(b)] == 0 {
                self.distinct += 1;
            }
            self.counts[usize::from(b)] += 1;
            self.pos += 1;
            // Une position sur deux : un échantillon de 16 bits tient sur deux octets.
            if self.pos >= WIN as u64 && self.pos % 2 == 0 && self.distinct >= MIN_DISTINCT {
                self.window();
            }
        }
    }

    fn window(&mut self) {
        let (h, pos) = (self.hash, self.pos);
        if let Some(&p) = self.last.get(&h) {
            let lag = pos - p;
            if (MIN_LAG..=SPAN).contains(&lag) {
                self.repeats += 1;
                if self.lags.len() < 64 || self.lags.contains_key(&lag) {
                    *self.lags.entry(lag).or_insert(0) += 1;
                }
                if self.repeats >= self.next_report {
                    eprintln!("[audio-repeat] ch={} lag={} total={}", self.ch, self.top_lag(), self.repeats);
                    self.next_report *= 10;
                }
            }
        }
        self.last.insert(h, pos);
        self.order.push_back((h, pos));
        while let Some(&(oh, op)) = self.order.front() {
            if op + SPAN >= pos {
                break;
            }
            self.order.pop_front();
            if self.last.get(&oh) == Some(&op) {
                self.last.remove(&oh);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(n: usize, seed: u64) -> Vec<u8> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (s >> 33) as u8
            })
            .collect()
    }

    #[test]
    fn fresh_data_is_not_a_repeat() {
        let mut c = StreamCheck::new(1);
        c.feed(&noise(100_000, 1));
        assert_eq!(c.repeats, 0);
    }

    #[test]
    fn a_replayed_block_is_found_at_its_lag() {
        let mut c = StreamCheck::new(1);
        let a = noise(16_384, 2);
        let b = noise(2_000, 3);
        c.feed(&a);
        c.feed(&b);
        c.feed(&a[..560 * 4]); // 560 trames de 4 octets rejouées, 16 384 + 2 000 octets plus tard
        assert!(c.repeats > 1000, "repeats {}", c.repeats);
        assert_eq!(c.top_lag(), 16_384 + 2_000);
    }

    #[test]
    fn silence_and_short_periods_are_ignored() {
        let mut c = StreamCheck::new(1);
        c.feed(&vec![0u8; 50_000]);
        let tone: Vec<u8> = (0..50_000).map(|i| (i % 64) as u8 * 3).collect();
        c.feed(&tone);
        assert_eq!(c.repeats, 0);
    }
}

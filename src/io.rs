// SPDX-License-Identifier: GPL-3.0-or-later
//! Bus des ports d'E/S : chaque périphérique émulé déclare ses ports.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

pub trait IoDevice {
    /// `size` : 1, 2 ou 4 octets.
    fn read(&mut self, port: u16, size: u8) -> u32;
    fn write(&mut self, port: u16, size: u8, value: u32);
}

#[derive(Default)]
pub struct IoBus {
    devices: Vec<(RangeInclusive<u16>, Box<dyn IoDevice>)>,
    /// Ports sans périphérique déjà signalés.
    unmapped: BTreeSet<u16>,
    pub trace: bool,
    /// Ports servis par l'interpréteur pendant une rafale (sans effet sur
    /// la boucle de la machine) ; vrai : une sortie sur ce port en lance une.
    burst: Vec<(RangeInclusive<u16>, bool)>,
}

impl IoBus {
    pub fn map(&mut self, ports: RangeInclusive<u16>, dev: Box<dyn IoDevice>) {
        self.devices.push((ports, dev));
    }

    pub fn burst_on(&mut self, ports: RangeInclusive<u16>, starts: bool) {
        self.burst.push((ports, starts));
    }

    pub fn serves_in_burst(&self, port: u16) -> bool {
        self.burst.iter().any(|(r, _)| r.contains(&port))
    }

    pub fn starts_burst(&self, port: u16) -> bool {
        self.burst.iter().any(|(r, s)| *s && r.contains(&port))
    }

    fn find(&mut self, port: u16) -> Option<&mut Box<dyn IoDevice>> {
        self.devices.iter_mut().find(|(r, _)| r.contains(&port)).map(|(_, d)| d)
    }

    fn note_unmapped(&mut self, port: u16, what: &str) {
        if self.trace && self.unmapped.insert(port) {
            eprintln!("[io] {what} port {port:04X}h with no device");
        }
    }

    /// `data` : un ou plusieurs accès de `size` octets (instruction de chaîne).
    pub fn read(&mut self, port: u16, size: u8, data: &mut [u8]) {
        let size = size.clamp(1, 4);
        crate::vga::port_access(port);
        for chunk in data.chunks_mut(usize::from(size)) {
            let v = match self.find(port) {
                Some(d) => d.read(port, size),
                None => {
                    self.note_unmapped(port, "IN");
                    u32::MAX
                }
            };
            let n = chunk.len();
            chunk.copy_from_slice(&v.to_le_bytes()[..n]);
        }
    }

    pub fn write(&mut self, port: u16, size: u8, data: &[u8]) {
        let size = size.clamp(1, 4);
        crate::vga::port_access(port);
        for chunk in data.chunks(usize::from(size)) {
            let mut b = [0u8; 4];
            b[..chunk.len()].copy_from_slice(chunk);
            let v = u32::from_le_bytes(b);
            match self.find(port) {
                Some(d) => d.write(port, size, v),
                None => self.note_unmapped(port, "OUT"),
            }
        }
    }
}

/// Canal IDE sans disque : registres à 0 (ni BSY ni DRDY), comme un
/// contrôleur dont le bus est tiré à la masse. Un bus flottant (FFh) a BSY
/// levé : les pilotes de CD-ROM attendaient leur délai maximal sur chaque canal.
pub struct NoIde;

impl IoDevice for NoIde {
    fn read(&mut self, _: u16, _: u8) -> u32 {
        0
    }
    fn write(&mut self, _: u16, _: u8, _: u32) {}
}

/// Port sans effet : écritures ignorées, lectures à FFh.
pub struct Sink;

impl IoDevice for Sink {
    fn read(&mut self, _: u16, _: u8) -> u32 {
        u32::MAX
    }
    fn write(&mut self, _: u16, _: u8, _: u32) {}
}


// SPDX-License-Identifier: GPL-3.0-or-later
//! Processus : PSP, environnement, chargeurs .COM et MZ (relocations).

use crate::interp::Cpu;
use crate::mem::GuestMem;

use super::memory;

pub const ERR_BAD_FORMAT: u16 = 0x0B;

/// Taille de la JFT du PSP (handles 0 à 19).
pub const JFT_SIZE: usize = 20;

/// Champs du PSP.
pub mod psp {
    pub const MEM_TOP: usize = 0x02;
    pub const INT22: usize = 0x0A;
    pub const PARENT: usize = 0x16;
    pub const JFT: usize = 0x18;
    pub const ENV: usize = 0x2C;
    pub const SAVED_SS_SP: usize = 0x2E;
    pub const JFT_COUNT: usize = 0x32;
    pub const JFT_PTR: usize = 0x34;
    pub const VERSION: usize = 0x40;
    pub const FCB1: usize = 0x5C;
    pub const FCB2: usize = 0x6C;
    pub const TAIL: usize = 0x80;
}

pub fn psp_addr(seg: u16, field: usize) -> usize {
    (usize::from(seg) << 4) + field
}

/// Un programme en cours ; le premier de la pile est le shell racine.
pub struct Process {
    pub psp: u16,
    /// État du parent au moment de son INT 21h AH=4Bh, rétabli à la fin.
    /// `None` : lancé par l'hôte, sa fin termine la session.
    pub parent_cpu: Option<Cpu>,
    /// Drapeaux de son cadre d'IRET à ce moment, réécrits avec l'adresse de retour.
    pub parent_flags: u16,
}

/// Programme analysé, prêt à être chargé.
pub struct Exe<'a> {
    pub com: bool,
    /// Module chargé en mémoire (sans l'en-tête MZ).
    pub data: &'a [u8],
    relocs: Vec<(u16, u16)>,
    /// Taille du module pour l'allocation (MZ) : pages entières moins l'en-tête,
    /// sans tenir compte des octets de la dernière page, comme MS-DOS
    /// (`exec_res_len_para` de EXEC.ASM) ; des programmes empaquetés en dépendent.
    alloc_paras: u32,
    /// Paragraphes après le module : minimum et maximum (MZ).
    min_extra: u16,
    max_extra: u16,
    cs: u16,
    ip: u16,
    ss: u16,
    sp: u16,
}

fn word(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

pub fn parse(image: &[u8]) -> Result<Exe<'_>, u16> {
    let mz = image.len() >= 0x1C && matches!(&image[..2], b"MZ" | b"ZM");
    if !mz {
        if image.len() > 0xFF00 {
            return Err(ERR_BAD_FORMAT);
        }
        return Ok(Exe {
            com: true,
            data: image,
            alloc_paras: 0,
            relocs: Vec::new(),
            min_extra: 0,
            max_extra: 0xFFFF,
            cs: 0,
            ip: 0x100,
            ss: 0,
            sp: 0,
        });
    }
    let (last, pages) = (usize::from(word(image, 2)), usize::from(word(image, 4)));
    let hdr = usize::from(word(image, 8)) * 16;
    let mut end = pages * 512;
    if last != 0 {
        end = end.saturating_sub(512 - last);
    }
    // Fichiers dont l'en-tête annonce plus que leur taille : on charge ce qui existe.
    let end = end.min(image.len());
    if hdr > end {
        return Err(ERR_BAD_FORMAT);
    }
    let (count, table) = (usize::from(word(image, 6)), usize::from(word(image, 0x18)));
    if table + count * 4 > image.len() {
        return Err(ERR_BAD_FORMAT);
    }
    let relocs = (0..count).map(|i| (word(image, table + i * 4 + 2), word(image, table + i * 4))).collect();
    Ok(Exe {
        com: false,
        data: &image[hdr..end],
        alloc_paras: (pages as u32 * 32).saturating_sub(hdr as u32 / 16).max((end - hdr).div_ceil(16) as u32),
        relocs,
        min_extra: word(image, 0x0A),
        max_extra: word(image, 0x0C),
        ss: word(image, 0x0E),
        sp: word(image, 0x10),
        ip: word(image, 0x14),
        cs: word(image, 0x16),
    })
}

impl Exe<'_> {
    fn image_paras(&self) -> u32 {
        if self.com { (self.data.len() as u32).div_ceil(16) } else { self.alloc_paras }
    }

    /// Paragraphes nécessaires (PSP compris) : minimum et souhaités.
    pub fn paras(&self) -> (u32, u32) {
        if self.com {
            // PSP + image + au moins 256 octets de pile ; tout le reste souhaité.
            let min = (0x100 + self.data.len() as u32 + 0x100).div_ceil(16);
            return (min, 0xFFFF);
        }
        let base = 0x10 + self.image_paras();
        // « Chargé en haut » : MS-DOS donne au programme tout le plus grand bloc (GUST.EXE de Camorra, qui
        // s'arrêtait faute de place sous son module).
        if self.min_extra == 0 && self.max_extra == 0 {
            return (base, 0xFFFF);
        }
        (base + u32::from(self.min_extra), (base + u32::from(self.max_extra)).min(0xFFFF))
    }

    /// Copie le module à `seg` et applique les relocations (facteur `reloc`).
    pub fn place(&self, mem: &GuestMem, seg: u16, reloc: u16) {
        let at = usize::from(seg) << 4;
        mem.write(at, self.data);
        for &(s, o) in &self.relocs {
            let a = at + (usize::from(s) << 4) + usize::from(o);
            if a + 2 <= mem.size() {
                mem.write_u16(a, mem.read_u16(a).wrapping_add(reloc));
            }
        }
    }

    /// Charge dans le bloc `psp` de `paras` paragraphes ; état initial du CPU.
    pub fn load(&self, mem: &GuestMem, psp: u16, paras: u16) -> Cpu {
        let mut cpu = self.load_real(mem, psp, paras);
        if UNREAL.load(std::sync::atomic::Ordering::Relaxed) {
            // ES, SS, DS, FS, GS : le chargement d'un segment en mode réel garde la limite.
            for i in [0, 2, 3, 4, 5] {
                cpu.seg[i].limit = 0xFFFF_FFFF;
                cpu.seg[i].g = true;
            }
            cpu.seg_dirty = true;
        }
        cpu
    }

    fn load_real(&self, mem: &GuestMem, psp: u16, paras: u16) -> Cpu {
        if self.com {
            let at = (usize::from(psp) << 4) + 0x100;
            mem.write(at, self.data);
            let top = (u32::from(paras) * 16).min(0x1_0000) - 2;
            // Mot nul en sommet de pile : un RET final saute en PSP:0 (INT 20h).
            mem.write_u16((usize::from(psp) << 4) + top as usize, 0);
            // Registres au départ comme sous MS-DOS (et FreeDOS) : les intros
            // de 256 octets à 4 Ko s'en servent comme constantes gratuites
            // (Mesha : son décompacteur part de ces valeurs). AX (validité
            // des lecteurs des FCB) est posé par l'appelant.
            let mut cpu = Cpu::real_mode(psp, 0x100, top as u16);
            cpu.gpr[1] = 0x00FF; // CX
            cpu.gpr[2] = psp.into(); // DX
            cpu.gpr[5] = 0x091C; // BP
            cpu.gpr[6] = 0x0100; // SI
            cpu.gpr[7] = top; // DI = SP
            return cpu;
        }
        // Programme « chargé en haut » (min = max = 0) : module en fin de bloc.
        let high = self.min_extra == 0 && self.max_extra == 0;
        let start = if high { psp + paras - self.image_paras() as u16 } else { psp + 0x10 };
        self.place(mem, start, start);
        let mut cpu = Cpu::real_mode(psp, self.ip, self.sp);
        let real = crate::interp::Seg::real;
        cpu.seg[1] = real(start.wrapping_add(self.cs));
        cpu.seg[2] = real(start.wrapping_add(self.ss));
        cpu
    }
}

/// `--unreal` : les programmes démarrent avec des segments de données de 4 Go (« unreal mode »), pour ceux qui
/// écrivent au-delà de 64 Ko en mode réel sans l'activer eux-mêmes.
static UNREAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_unreal(on: bool) {
    UNREAL.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Bloc d'environnement avec la variable `name=value` en plus, sauf si elle y
/// est déjà (la casse du nom ne compte pas).
pub fn with_default_var(env: &[u8], name: &[u8], value: &[u8]) -> Vec<u8> {
    // Variables, puis la fin : « \0 » (liste vide : « \0\0 »), mot 1 et chemin du programme.
    let mut at = 0;
    while at < env.len() && env[at] != 0 {
        let end = at + env[at..].iter().position(|&c| c == 0).unwrap_or(env.len() - at);
        let var = &env[at..end];
        if var.len() > name.len() && var[name.len()] == b'=' && var[..name.len()].eq_ignore_ascii_case(name) {
            return env.to_vec();
        }
        at = end + 1;
    }
    let skip = usize::from(at == 0 && env.get(1) == Some(&0));
    [&env[..at], name, b"=", value, b"\0", &env[at + skip..]].concat()
}

/// Environnement : variables du parent (ou `default`), puis le chemin du
/// programme après le mot 0001h.
pub fn env_block(mem: &GuestMem, parent_env: u16, default: &[u8], path: &[u8]) -> Vec<u8> {
    let mut vars = Vec::new();
    if parent_env != 0 {
        let at = usize::from(parent_env) << 4;
        let mut i = 0;
        while i < 0x8000 {
            let c = mem.read_u8(at + i);
            if c == 0 && (vars.is_empty() || vars.last() == Some(&0)) {
                break;
            }
            vars.push(c);
            i += 1;
        }
    } else {
        vars.extend_from_slice(default);
    }
    if vars.last() != Some(&0) && !vars.is_empty() {
        vars.push(0);
    }
    vars.push(0);
    vars.extend_from_slice(&[1, 0]);
    vars.extend_from_slice(path);
    vars.push(0);
    vars
}

pub struct PspInit<'a> {
    pub parent: u16,
    pub env: u16,
    /// Fin du bloc du programme (segment).
    pub top: u16,
    pub jft: [u8; JFT_SIZE],
    /// Ligne de commande (sans la longueur ni le CR final).
    pub tail: &'a [u8],
    pub fcb1: [u8; 16],
    pub fcb2: [u8; 16],
}

/// Écrit un PSP complet à `seg`.
pub fn build_psp(mem: &GuestMem, seg: u16, p: &PspInit<'_>) {
    let a = |f| psp_addr(seg, f);
    mem.fill(a(0), 0x100, 0);
    mem.write(a(0), &[0xCD, 0x20]);
    mem.write_u16(a(psp::MEM_TOP), p.top);
    // Appel CP/M en PSP:0005 (FAR CALL vers le DOS) : réduit à un RETF.
    mem.write_u8(a(0x05), 0xCB);
    // Vecteurs 22h, 23h, 24h du moment, rétablis à la fin du programme.
    let mut v = [0u8; 12];
    mem.read(0x22 * 4, &mut v);
    mem.write(a(psp::INT22), &v);
    mem.write_u16(a(psp::PARENT), p.parent);
    mem.write(a(psp::JFT), &p.jft);
    mem.write_u16(a(psp::ENV), p.env);
    mem.write_u16(a(psp::JFT_COUNT), JFT_SIZE as u16);
    mem.write_u16(a(psp::JFT_PTR), psp::JFT as u16);
    mem.write_u16(a(psp::JFT_PTR + 2), seg);
    mem.write_u32(a(0x38), 0xFFFF_FFFF);
    mem.write(a(psp::VERSION), &[5, 0]);
    // PSP:0050 : INT 21h ; RETF (appel du DOS par CALL FAR PSP:0050).
    mem.write(a(0x50), &[0xCD, 0x21, 0xCB]);
    mem.write(a(psp::FCB1), &p.fcb1);
    mem.write(a(psp::FCB2), &p.fcb2);
    let tail = &p.tail[..p.tail.len().min(126)];
    mem.write_u8(a(psp::TAIL), tail.len() as u8);
    mem.write(a(psp::TAIL + 1), tail);
    mem.write_u8(a(psp::TAIL + 1 + tail.len()), 0x0D);
}

/// FCB vide : lecteur courant, nom en blancs.
pub const BLANK_FCB: [u8; 16] = [0, b' ', b' ', b' ', b' ', b' ', b' ', b' ', b' ', b' ', b' ', b' ', 0, 0, 0, 0];

/// Nom de base du programme pour son MCB (« C:\JEUX\DOOM.EXE » → « DOOM »).
pub fn mcb_name(path: &[u8]) -> &[u8] {
    let base = path.rsplit(|&c| c == b'\\' || c == b':').next().unwrap_or(path);
    base.split(|&c| c == b'.').next().unwrap_or(base)
}

/// Réserve le bloc d'un programme : `Ok((segment, paragraphes))`.
pub fn alloc_program(mem: &GuestMem, exe: &Exe<'_>, strategy: u16) -> Result<(u16, u16), u16> {
    let (min, want) = exe.paras();
    if min > 0xFFFF {
        return Err(memory::ERR_NO_MEMORY);
    }
    let largest = memory::largest(mem)?;
    if u32::from(largest) < min {
        return Err(memory::ERR_NO_MEMORY);
    }
    let paras = want.min(u32::from(largest)) as u16;
    let seg = memory::alloc(mem, paras, 0xFFFF, strategy).map_err(|(e, _)| e)?;
    memory::set_owner(mem, seg, seg);
    Ok((seg, paras))
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_variable_is_added_once() {
        let env = b"PATH=C:\\\0\0\x01\0C:\\A.EXE\0";
        let out = super::with_default_var(env, b"DOS4GPATH", b"C:\\DOS4GW.EXE");
        assert_eq!(out, b"PATH=C:\\\0DOS4GPATH=C:\\DOS4GW.EXE\0\0\x01\0C:\\A.EXE\0");
        assert_eq!(super::with_default_var(&out, b"dos4gpath", b"X"), out);
        assert_eq!(super::with_default_var(b"\0\0\x01\0A\0", b"N", b"v"), b"N=v\0\0\x01\0A\0");
    }

    use super::*;

    /// En-tête MZ : `pages` de 512 octets (dernière page de `last` octets),
    /// en-tête de `hdr` paragraphes, `extra` paragraphes demandés (min = max).
    fn mz(pages: u16, last: u16, hdr: u16, extra: u16) -> Vec<u8> {
        let mut v = vec![0u8; usize::from(pages) * 512];
        v[..2].copy_from_slice(b"MZ");
        v[2..4].copy_from_slice(&last.to_le_bytes());
        v[4..6].copy_from_slice(&pages.to_le_bytes());
        v[8..10].copy_from_slice(&hdr.to_le_bytes());
        v[0x0A..0x0C].copy_from_slice(&extra.to_le_bytes());
        v[0x0C..0x0E].copy_from_slice(&extra.to_le_bytes());
        v[0x18..0x1A].copy_from_slice(&0x1Cu16.to_le_bytes());
        v
    }

    #[test]
    fn allocation_counts_whole_pages_like_ms_dos() {
        // LOW97INV : 36 pages, dernière de 40 octets, en-tête de 8 paragraphes,
        // 0D1Fh paragraphes en plus. Le module chargé fait 17 832 octets, mais
        // MS-DOS alloue sur les pages entières : 36 × 32 − 8 = 0478h paragraphes.
        let image = mz(36, 40, 8, 0x0D1F);
        let exe = parse(&image).unwrap();
        assert_eq!(exe.data.len(), 35 * 512 + 40 - 8 * 16);
        assert_eq!(exe.paras(), (0x10 + 0x478 + 0x0D1F, 0x10 + 0x478 + 0x0D1F));
    }

    #[test]
    fn a_high_loaded_program_gets_the_largest_block() {
        // min = max = 0 : le bloc entier est demandé, l'image ira à sa fin.
        let image = mz(4, 0, 2, 0);
        let exe = parse(&image).unwrap();
        assert_eq!(exe.paras(), (0x10 + 4 * 32 - 2, 0xFFFF));
    }
}

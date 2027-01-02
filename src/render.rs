// SPDX-License-Identifier: GPL-3.0-or-later
//! Rendu des modes graphiques en image RVB (0x00RRGGBB) : 256 couleurs
//! (chain4 et non chaîné), planaires 16 couleurs, CGA 4 et 2 couleurs. La
//! géométrie vient du CRTC (largeur, fin d'affichage, répétition des lignes,
//! pas de ligne, adresse de départ). Le mode texte demande une police
//! (question ouverte) : il est rendu par le terminal en attendant.
//!
//! Décalage fin au pixel (registre d'attributs 13h) et écran partagé
//! (comparaison de ligne du CRTC) gérés pour les modes palettisés. Non gérés
//! : modes 200 lignes CGA hors 4, 5 et 6.

use crate::mem::GuestMem;
use crate::vga::Vga;

/// Couleur 0x00RRGGBB d'une entrée du DAC (composantes sur 6 bits).
fn dac_rgb(vga: &Vga, i: u8) -> u32 {
    let [r, g, b] = vga.dac[usize::from(i & vga.dac_mask)];
    let x = |c: u8| u32::from(c & 0x3F) * 255 / 63;
    (x(r) << 16) | (x(g) << 8) | x(b)
}

/// Index du DAC d'une couleur 4 bits, par la palette du contrôleur d'attributs.
fn attr_color(vga: &Vga, c: u8) -> u8 {
    let c = c & vga.attr[0x12] & 0x0F;
    let pal = vga.attr[usize::from(c)];
    let sel = vga.attr[0x14];
    if vga.attr[0x10] & 0x80 != 0 {
        (pal & 0x0F) | ((sel & 0x0F) << 4)
    } else {
        (pal & 0x3F) | ((sel & 0x0C) << 4)
    }
}

pub struct Geometry {
    pub width: usize,
    pub height: usize,
    /// Lignes de balayage par ligne affichée (doublement), pour le rapport d'aspect.
    #[allow(dead_code)] // fenêtre SDL : point 4 de l'étape 5
    pub repeat: usize,
    /// Octets par ligne (dans la mémoire du mode).
    pitch: usize,
    start: usize,
    /// Ligne de balayage de comparaison (écran partagé) : au-delà,
    /// l'adresse repart de 0.
    line_compare: usize,
    /// Décalage fin annulé sous l'écran partagé (attributs 10h, bit 5).
    split_unpanned: bool,
}

impl Geometry {
    /// Adresse (en unités du CRTC) du début de la ligne affichée `y`, et si
    /// le décalage fin s'y applique.
    fn row(&self, y: usize) -> (usize, bool) {
        let scan = y * self.repeat;
        if scan > self.line_compare {
            ((scan - self.line_compare - 1) / self.repeat * self.pitch, !self.split_unpanned)
        } else {
            (self.start + y * self.pitch, true)
        }
    }
}

fn geometry(vga: &Vga, pixels_per_char: usize) -> Geometry {
    let c = &vga.crtc;
    let chars = usize::from(c[1]) + 1;
    // Le demi-débit de points (`seq[1]` bit 3, mode 0Dh) double la durée
    // de chaque pixel à l'écran, pas leur nombre par caractère : 40
    // caractères de 8 points font 320 pixels (et non 160).
    let width = chars * pixels_per_char;
    let vde = usize::from(c[0x12]) | (usize::from(c[7] & 0x02) << 7) | (usize::from(c[7] & 0x40) << 3);
    let mut repeat = usize::from(c[9] & 0x1F) + 1;
    if c[9] & 0x80 != 0 {
        repeat *= 2;
    }
    let height = (vde + 1) / repeat;
    let start = (usize::from(c[0x0C]) << 8) | usize::from(c[0x0D]);
    let line_compare = usize::from(c[0x18]) | (usize::from(c[7] & 0x10) << 4) | (usize::from(c[9] & 0x40) << 3);
    let split_unpanned = vga.attr[0x10] & 0x20 != 0;
    Geometry { width, height, repeat, pitch: usize::from(c[0x13]) * 2, start, line_compare, split_unpanned }
}

/// Mode graphique (et non texte) : mêmes conditions que `render`.
pub fn is_graphics(vga: &Vga, mem: &GuestMem) -> bool {
    vga.vbe.is_some() || matches!(mem.read_u8(0x449), 4..=6) || vga.gc[6] & 1 != 0
}

/// Rend l'image du mode graphique courant dans `out` ; `None` en mode texte.
pub fn render(vga: &Vga, mem: &GuestMem, out: &mut Vec<u32>) -> Option<(usize, usize)> {
    if let Some(v) = &vga.vbe {
        return Some(render_vbe(vga, v, out));
    }
    let bios_mode = mem.read_u8(0x449);
    if matches!(bios_mode, 4..=6) {
        return Some(render_cga(vga, mem, bios_mode, out));
    }
    if vga.gc[6] & 1 == 0 {
        return None;
    }
    if vga.gc[5] & 0x40 != 0 {
        // 256 couleurs : 4 pixels par caractère d'horloge (8 points / 2).
        // Palette convertie une fois par image, plans lus directement
        // (le rendu se fait dans le thread du vCPU : ≈ 1 ms → ≈ 0,1 ms).
        let g = geometry(vga, 4);
        let lut: [u32; 256] = std::array::from_fn(|i| dac_rgb(vga, i as u8));
        // Décalage fin : 0, 2, 4, 6 → 0 à 3 pixels (deux points par pixel).
        let pan = usize::from(vga.attr[0x13] & 7) / 2;
        out.clear();
        out.reserve(g.width * g.height);
        if vga.chain4() {
            // Adressage en doubles mots : 4 octets par adresse du CRTC.
            let lin = vga.region(crate::vga::LINEAR);
            for y in 0..g.height {
                let (row, panned) = g.row(y);
                let base = row * 4 + if panned { pan } else { 0 };
                out.extend((0..g.width).map(|x| lut[usize::from(lin[(base + x) & 0xFFFF])]));
            }
        } else {
            let planes = [vga.region(0), vga.region(1), vga.region(2), vga.region(3)];
            for y in 0..g.height {
                let (row, panned) = g.row(y);
                let p = if panned { pan } else { 0 };
                out.extend((0..g.width).map(|x| {
                    let x = x + p;
                    lut[usize::from(planes[x & 3][(row + x / 4) & 0xFFFF])]
                }));
            }
        }
        return Some((g.width, g.height));
    }
    // Planaire 16 couleurs : 8 pixels par octet de plan.
    let g = geometry(vga, 8);
    let lut: [u32; 16] = std::array::from_fn(|c| dac_rgb(vga, attr_color(vga, c as u8)));
    let planes = [vga.region(0), vga.region(1), vga.region(2), vga.region(3)];
    out.clear();
    out.reserve(g.width * g.height);
    let pan = usize::from(vga.attr[0x13] & 7);
    // Huit pixels à la fois : point par point, 640×480 prenait 1 à 2 ms, processeur émulé arrêté (générique de mindphas).
    let mut line_px = Vec::with_capacity(g.width + 16);
    for y in 0..g.height {
        let (line, panned) = g.row(y);
        let p = if panned { pan } else { 0 };
        line_px.clear();
        for i in 0..(g.width + p).div_ceil(8) {
            let off = (line + i) & 0xFFFF;
            let c = (0..4).fold(0u64, |acc, p| acc | SPREAD[usize::from(planes[p][off])] << p);
            line_px.extend(c.to_le_bytes().map(|c| lut[usize::from(c & 15)]));
        }
        out.extend_from_slice(&line_px[p..p + g.width]);
    }
    Some((g.width, g.height))
}

/// Les 8 points d'un octet de plan, un par octet (0 ou 1), le premier à l'écran (bit 7) dans l'octet de poids faible.
static SPREAD: [u64; 256] = {
    let mut t = [0u64; 256];
    let mut b = 0;
    while b < 256 {
        let mut i = 0;
        while i < 8 {
            t[b] |= ((b as u64 >> (7 - i)) & 1) << (8 * i);
            i += 1;
        }
        b += 1;
    }
    t
};

/// Mode VBE : 8 bits par la palette, 15, 16 ou 24 bits en couleurs
/// directes ; depuis le début de l'affichage, ligne logique de `pitch` octets.
fn render_vbe(vga: &Vga, v: &crate::vga::Vbe, out: &mut Vec<u32>) -> (usize, usize) {
    let fb = vga.fb();
    let bytes = v.bpp.div_ceil(8);
    out.clear();
    out.reserve(v.width * v.height);
    // Ce rendu arrête le processeur émulé (captures, vidéo, fenêtre) : palette convertie une fois par image et lecture
    // par lignes. Pixel par pixel, 640×480 prenait 1 ms, plus que la période d'un lecteur à 1024 Hz (mindphas).
    let lut: [u32; 256] = if v.bpp == 8 { std::array::from_fn(|i| dac_rgb(vga, i as u8)) } else { [0; 256] };
    // Égaux à x * 255 / 31 et x * 255 / 63 (vérifié par les tests), sans division : plusieurs pixels à la fois.
    let c5 = |x: u32| ((x & 31) * 1053) >> 7;
    let c6 = |x: u32| ((x & 63) * 4145) >> 10;
    let mut edge = Vec::new();
    for y in 0..v.height {
        let line = v.start + y * v.pitch;
        let len = v.width * bytes;
        let row = match fb.get(line..line + len) {
            Some(r) => r,
            // Ligne qui dépasse la mémoire vidéo : zéros au-delà.
            None => {
                edge.clear();
                edge.extend_from_slice(fb.get(line..).unwrap_or(&[]));
                edge.resize(len, 0);
                &edge
            }
        };
        let w16 = |p: &[u8; 2]| u32::from(u16::from_le_bytes(*p));
        match v.bpp {
            8 => out.extend(row.iter().map(|&c| lut[usize::from(c)])),
            15 => out.extend(row.as_chunks::<2>().0.iter().map(|p| {
                let w = w16(p);
                (c5(w >> 10) << 16) | (c5(w >> 5) << 8) | c5(w)
            })),
            16 => out.extend(row.as_chunks::<2>().0.iter().map(|p| {
                let w = w16(p);
                (c5(w >> 11) << 16) | (c6(w >> 5) << 8) | c5(w)
            })),
            _ => out.extend(row.chunks_exact(bytes).map(|p| (u32::from(p[2]) << 16) | (u32::from(p[1]) << 8) | u32::from(p[0]))),
        }
    }
    (v.width, v.height)
}

/// Mode texte avec la police `font` : attributs par la palette du
/// contrôleur d'attributs puis le DAC, clignotement (bit 7 si activé),
/// curseur selon sa forme dans la BDA. `blink_on` : phase visible.
pub fn render_text(vga: &Vga, mem: &GuestMem, font: &crate::font::Font, blink_on: bool, out: &mut Vec<u32>) -> Option<(usize, usize)> {
    if let Some(r) = render_text_hw(vga, mem, font, blink_on, out) {
        return Some(r);
    }
    let snap = crate::bios::text_snapshot(mem)?;
    // Hauteur de cellule du BIOS (INT 10h AX=1112 : 8 points, 80×50) ; la police 8×16 est
    // alors remplacée par la police de cette hauteur (`Font::cell_row`).
    let fw = font.width;
    let fh = match usize::from(mem.read_u8(0x485)) {
        h @ 1..=31 if h < font.height => h,
        _ => font.height,
    };
    let (w, h) = (snap.cols * fw, snap.rows * fh);
    out.clear();
    out.resize(w * h, 0);
    let blink = vga.attr[0x10] & 0x08 != 0;
    for row in 0..snap.rows {
        for col in 0..snap.cols {
            let (ch, a) = snap.cells[row * snap.cols + col];
            let (mut fg, bg) = if blink { (a & 0x0F, a >> 4 & 7) } else { (a & 0x0F, a >> 4) };
            let hidden = blink && a & 0x80 != 0 && !blink_on;
            let bg_rgb = dac_rgb(vga, attr_color(vga, bg));
            if hidden {
                fg = bg;
            }
            let fg_rgb = dac_rgb(vga, attr_color(vga, fg));
            for y in 0..fh {
                let bits = font.cell_row(ch, y, fh);
                let line = &mut out[(row * fh + y) * w + col * fw..][..fw];
                for (x, px) in line.iter_mut().enumerate() {
                    *px = if bits >> (7 - x) & 1 != 0 { fg_rgb } else { bg_rgb };
                }
            }
        }
    }
    if let Some((r, c)) = snap.cursor
        && blink_on
    {
        // Forme du curseur en lignes de la cellule (BDA 0460h fin, 0461h début).
        let start = usize::from(mem.read_u8(0x461) & 0x1F);
        let end = usize::from(mem.read_u8(0x460) & 0x1F);
        let a = snap.cells[r * snap.cols + c].1;
        let fg = dac_rgb(vga, attr_color(vga, a & 0x0F));
        // Formes du BIOS exprimées pour 8 lignes (06h–07h) : mises à l'échelle.
        let scale = if end < 8 && fh > 8 { fh / 8 } else { 1 };
        for y in (start * scale)..((end + 1) * scale).min(fh) {
            let line = &mut out[(r * fh + y) * w + c * fw..][..fw];
            line.fill(fg);
        }
    }
    Some((w, h))
}

/// Texte piloté par les registres, pour les programmes qui s'en servent : texte placé dans les plans 0
/// (caractères) et 1 (attributs) de la VGA, vus par la fenêtre A0000h (carte mémoire de GC 06h), avec
/// adresse de début, largeur logique (registre de décalage), hauteur de cellule et défilement fin du
/// CRTC, polices chargées dans le plan 2 et choisies par le registre de sélection de table de caractères
/// (WIPE_N64 : « écran » de 160 colonnes défilé point par point, polices redéfinies). Les polices du plan 2
/// restées vides (celles de la ROM, que le BIOS de l'hôte ne charge pas) retombent sur la police `font`.
/// `None` : le texte ordinaire, rendu d'après la mémoire B8000h et le BDA.
fn render_text_hw(vga: &Vga, mem: &GuestMem, font: &crate::font::Font, blink_on: bool, out: &mut Vec<u32>) -> Option<(usize, usize)> {
    if vga.gc[6] & 1 != 0 || vga.vbe.is_some() || matches!(mem.read_u8(0x449), 4..=6) {
        return None;
    }
    let map = vga.gc[6] >> 2 & 3;
    let planes = map < 2;
    let font_plane = vga.region(2);
    let user_font = font_plane.iter().any(|&b| b != 0);
    if !planes && !user_font {
        return None;
    }
    let c = &vga.crtc;
    let cols = usize::from(c[1]) + 1;
    let fh = usize::from(c[9] & 0x1F) + 1;
    let vde = usize::from(c[0x12]) | (usize::from(c[7] & 0x02) << 7) | (usize::from(c[7] & 0x40) << 3);
    let lines = vde + 1;
    let rows = lines.div_ceil(fh);
    let word = c[0x17] & 0x40 == 0;
    let logical = usize::from(c[0x13]) * if word { 2 } else { 1 };
    let start = (usize::from(c[0x0C]) << 8) | usize::from(c[0x0D]);
    let (width9, nine) = (vga.seq[1] & 1 == 0, vga.seq[1] & 1 == 0);
    let fw = if width9 { 9 } else { 8 };
    let (w, h) = (cols * fw, lines);
    if cols == 0 || cols > 200 || h == 0 || h > 1024 || logical == 0 {
        return None;
    }
    // Cellules : plans 0 et 1 (A0000h), ou la mémoire de texte ordinaire.
    let (mut ram, cells_plane) = (Vec::new(), planes);
    if !planes {
        let base = if map == 2 { 0xB_0000 } else { 0xB_8000 };
        ram = vec![0u8; 0x8000];
        mem.read(base, &mut ram);
    }
    let cell = |addr: usize| -> (u8, u8) {
        if cells_plane {
            (vga.region(0)[addr & 0xFFFF], vga.region(1)[addr & 0xFFFF])
        } else {
            let a = (addr * 2) & 0x7FFF;
            (ram[a], ram[a + 1])
        }
    };
    // Tables de caractères A (attribut bit 3 à 1) et B : numéro 0–7 → base dans le plan 2.
    let sel = vga.seq[3];
    let base = |n: u8| usize::from(n & 3) * 0x4000 + usize::from(n >> 2 & 1) * 0x2000;
    let map_a = base((sel & 3) | (sel >> 4 & 1) << 2);
    let map_b = base((sel >> 2 & 3) | (sel >> 5 & 1) << 2);
    let region_used = |b: usize| font_plane[b..(b + 0x2000).min(font_plane.len())].iter().any(|&x| x != 0);
    let (a_used, b_used) = (region_used(map_a), region_used(map_b));
    let blink = vga.attr[0x10] & 0x08 != 0;
    let preset = usize::from(c[8] & 0x1F);
    let pan = usize::from(vga.attr[0x13] & 0x0F);
    let pan = if nine { if pan == 8 { 0 } else { pan + 1 } } else { pan & 7 };
    let line_compare = usize::from(c[0x18]) | (usize::from(c[7] & 0x10) << 4) | (usize::from(c[9] & 0x40) << 3);
    out.clear();
    out.resize(w * h, 0);
    for y in 0..h {
        // Après la comparaison de ligne, l'écran repart de l'adresse 0 sans défilement.
        let (s_y, origin) = if y > line_compare { (y - line_compare - 1, 0) } else { (y + preset, start) };
        let (row, sub) = (s_y / fh, s_y % fh);
        let line = &mut out[y * w..][..w];
        for col in 0..cols + 1 {
            let (ch, a) = cell(origin + row * logical + col);
            let (fg, bg) = if blink { (a & 0x0F, a >> 4 & 7) } else { (a & 0x0F, a >> 4) };
            let hidden = blink && a & 0x80 != 0 && !blink_on;
            let bg_rgb = dac_rgb(vga, attr_color(vga, bg));
            let fg_rgb = dac_rgb(vga, attr_color(vga, if hidden { bg } else { fg }));
            let (used, mbase) = if a & 0x08 != 0 { (a_used, map_a) } else { (b_used, map_b) };
            let bits = if used { font_plane[(mbase + usize::from(ch) * 32 + sub) & 0xFFFF] } else { font.cell_row(ch, sub, fh) };
            for x in 0..fw {
                let px = col * fw + x;
                if px < pan || px - pan >= w {
                    continue;
                }
                let on = if x < 8 { bits >> (7 - x) & 1 != 0 } else { vga.attr[0x10] & 0x04 != 0 && (0xC0..=0xDF).contains(&ch) && bits & 1 != 0 };
                line[px - pan] = if on { fg_rgb } else { bg_rgb };
            }
        }
    }
    // Curseur matériel.
    let cur = (usize::from(c[0x0E]) << 8) | usize::from(c[0x0F]);
    if blink_on && c[0x0A] & 0x20 == 0 {
        let rel = cur.wrapping_sub(start) & 0xFFFF;
        let (r, k) = (rel / logical, rel % logical);
        if r < rows && k < cols {
            let (_, a) = cell(cur);
            let fg = dac_rgb(vga, attr_color(vga, a & 0x0F));
            for sy in usize::from(c[0x0A] & 0x1F)..=usize::from(c[0x0B] & 0x1F).min(fh - 1) {
                let y = r * fh + sy;
                if y < h {
                    let _ = width9;
                    out[y * w + k * fw..][..fw].fill(fg);
                }
            }
        }
    }
    Some((w, h))
}

/// CGA 320 × 200 × 4 (modes 4, 5) et 640 × 200 × 2 (mode 6), en RAM
/// B8000 : lignes paires à B8000, impaires à BA000.
fn render_cga(vga: &Vga, mem: &GuestMem, mode: u8, out: &mut Vec<u32>) -> (usize, usize) {
    const CGA: [u32; 16] = [
        0x000000, 0x0000AA, 0x00AA00, 0x00AAAA, 0xAA0000, 0xAA00AA, 0xAA5500, 0xAAAAAA, 0x555555, 0x5555FF, 0x55FF55,
        0x55FFFF, 0xFF5555, 0xFF55FF, 0xFFFF55, 0xFFFFFF,
    ];
    let color = vga.cga_color();
    let w = if mode == 6 { 640 } else { 320 };
    out.clear();
    for y in 0..200 {
        let line = 0xB_8000 + (y & 1) * 0x2000 + (y / 2) * 80;
        for x in 0..w {
            let px = if mode == 6 {
                let b = mem.read_u8(line + x / 8);
                if b >> (7 - (x & 7)) & 1 != 0 { CGA[usize::from(color & 15)] } else { 0 }
            } else {
                let b = mem.read_u8(line + x / 4);
                let v = (b >> (6 - 2 * (x & 3))) & 3;
                if v == 0 {
                    CGA[usize::from(color & 15)]
                } else {
                    // Palette 1 (cyan, magenta, blanc) ou 0 (vert, rouge, brun), intensité bit 4.
                    let pal1 = color & 0x20 != 0 || mode == 5;
                    let base: [usize; 3] = if pal1 { [3, 5, 7] } else { [2, 4, 6] };
                    CGA[base[usize::from(v - 1)] + if color & 0x10 != 0 { 8 } else { 0 }]
                }
            };
            out.push(px);
        }
    }
    (w, 200)
}

/// Image en PNG (RVB, sans compression : blocs « stored » de deflate).
pub fn png(width: usize, height: usize, pixels: &[u32]) -> Vec<u8> {
    fn crc32(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for &b in data {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    let mut raw = Vec::with_capacity(height * (1 + width * 3));
    for row in pixels.chunks(width).take(height) {
        raw.push(0);
        for &p in row {
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
    }
    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(0xFFFF).peekable();
    while let Some(b) = blocks.next() {
        z.push(u8::from(blocks.peek().is_none()));
        z.extend_from_slice(&(b.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(b.len() as u16)).to_le_bytes());
        z.extend_from_slice(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

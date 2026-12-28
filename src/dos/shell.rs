// SPDX-License-Identifier: GPL-3.0-or-later
//! Shell interne, côté hôte : invite, commandes internes, lancement des
//! programmes. Il joue le rôle de COMMAND.COM (le PSP racine est le sien).

use crate::backend::Result;
use crate::host::{Host, InputEvent};
use crate::keyboard;
use crate::mem::GuestMem;

use super::fs::{self, Target};
use super::vfs;
use super::{Dos, con_out, process::psp, psp_addr};

/// Suite à donner à une ligne de commande.
pub enum Action {
    Continue,
    /// Programme à lancer : chemin DOS, ligne de commande.
    Run(Vec<u8>, Vec<u8>),
    /// `PAUSE` : message, puis attente d'une touche.
    Pause,
    /// `CHOICE` : touches permises (majuscules), touche par défaut et délai en secondes (`/T`).
    Choice { keys: Vec<u8>, timeout: Option<(u8, u32)>, tail: Vec<u8> },
    Exit,
}

const BAD_COMMAND: &[u8] = b"Bad command or file name\r\n";

fn eq(a: &[u8], b: &str) -> bool {
    a.eq_ignore_ascii_case(b.as_bytes())
}

impl Dos {
    /// `REN source nouveau-nom` : le nouveau nom reste dans le répertoire de la source. Jokers
    /// compris (« REN *.dat *.exe » du lanceur de GIGAZONE). Faux si rien n'a été renommé, ou si un nom
    /// d'arrivée est déjà pris.
    fn rename_command(&mut self, from: &[u8], to: &[u8]) -> bool {
        let cut = from.iter().rposition(|&c| c == b'\\' || c == b':').map_or(0, |i| i + 1);
        let (dir, name) = from.split_at(cut);
        if !name.iter().any(|&c| c == b'*' || c == b'?') {
            let Ok(Target::Path { host: h, exists: true, .. }) = self.drives.resolve(from) else { return false };
            let dest = h.with_file_name(String::from_utf8_lossy(to).to_ascii_uppercase());
            return !vfs::exists(&dest) && vfs::rename(&h, &dest).is_ok();
        }
        // Le répertoire, sans sa barre finale (sauf la racine).
        let dir = match dir {
            [] => b".".to_vec(),
            [.., a, b'\\'] if *a != b':' => dir[..dir.len() - 1].to_vec(),
            _ => dir.to_vec(),
        };
        let Ok(Target::Path { host: h, exists: true, .. }) = self.drives.resolve(&dir) else { return false };
        let (pattern, target) = (fs::fcb_pattern(name), fs::fcb_pattern(&to.to_ascii_uppercase()));
        let mut done = false;
        let mut all = true;
        for e in fs::list(&h) {
            if e.meta.is_dir() || !fs::fcb_matches(&pattern, &e.short) {
                continue;
            }
            let new = String::from_utf8_lossy(&wildcard_rename(&e.short, &target)).into_owned();
            let dest = e.host.with_file_name(new);
            if !vfs::exists(&dest) && vfs::rename(&e.host, &dest).is_ok() {
                done = true;
            } else {
                all = false;
            }
        }
        done && all
    }

    /// Commande MEM, à la manière de MS-DOS 6 : mémoire conventionnelle (chaîne des MCB), étendue, paginée.
    fn mem_report(&mut self, mem: &GuestMem, host: &mut Host) {
        let kb = |paras: usize| paras * 16 / 1024;
        let total = super::memory::MEM_TOP as usize - super::memory::FIRST_MCB as usize + 16;
        let (free, largest) = match super::memory::chain(mem) {
            Ok(c) => (
                c.iter().filter(|m| m.owner == super::memory::OWNER_FREE).map(|m| m.size as usize).sum::<usize>(),
                c.iter().filter(|m| m.owner == super::memory::OWNER_FREE).map(|m| m.size as usize).max().unwrap_or(0),
            ),
            Err(_) => (0, 0),
        };
        let (total_k, free_k, largest_k) = (kb(total) + 4, kb(free), kb(largest));
        let used_k = total_k.saturating_sub(free_k);
        let mi = self.meminfo;
        let line = |label: &str, t: usize, u: usize, f: usize| format!("{label:<18}{:>7}K{:>9}K{:>9}K\r\n", t, u, f);
        let mut s = String::from("\r\nMemory Type        Total       Used       Free\r\n");
        s += "----------------  --------   --------   --------\r\n";
        s += &line("Conventional", total_k, used_k, free_k);
        s += &line("Upper", 0, 0, 0);
        s += &line("Extended (XMS)", mi.xms_total, mi.xms_total.saturating_sub(mi.xms_free), mi.xms_free);
        s += "----------------  --------   --------   --------\r\n";
        s += &line("Total memory", total_k + mi.xms_total, used_k + mi.xms_total.saturating_sub(mi.xms_free), free_k + mi.xms_free);
        s += "\r\n";
        s += &line("Total under 1 MB", total_k, used_k, free_k);
        if mi.ems_total > 0 {
            s += &format!("\r\nTotal Expanded (EMS){:>20}K ({} bytes)\r\n", mi.ems_total, mi.ems_total * 1024);
            s += &format!("Free Expanded (EMS){:>22}K ({} bytes)\r\n", mi.ems_free, mi.ems_free * 1024);
        }
        s += &format!("\r\nLargest executable program size{:>9}K ({} bytes)\r\n", largest_k, largest * 16);
        s += &format!("Largest free upper memory block{:>9}K (0 bytes)\r\n", 0);
        s += &format!("Largest free extended block{:>13}K ({} bytes)\r\n\r\n", mi.xms_largest, mi.xms_largest * 1024);
        con_out(mem, host, s.as_bytes());
    }

    /// Bannière d'accueil du shell interactif, à la manière de DOSBox.
    pub fn welcome(&mut self, mem: &GuestMem, host: &mut Host) {
        let v = env!("CARGO_PKG_VERSION");
        let rows = [
            format!("Welcome to Bare86 {v}"),
            String::new(),
            "DOS programs at native speed on Linux, through KVM.".to_string(),
            String::new(),
            "Ctrl+Alt+M (in the window) opens the interface: settings, launcher.".to_string(),
            "Type EXIT to quit.".to_string(),
            "https://github.com/nicolasbauw/bare86/wiki".to_string(),
        ];
        const W: usize = 70;
        let mut s: Vec<u8> = Vec::new();
        s.extend_from_slice(b"\r\n\xC9");
        s.extend(std::iter::repeat_n(0xCD, W + 2));
        s.extend_from_slice(b"\xBB\r\n");
        for r in &rows {
            s.extend_from_slice(b"\xBA ");
            s.extend_from_slice(r.as_bytes());
            s.extend(std::iter::repeat_n(b' ', W - r.len()));
            s.extend_from_slice(b" \xBA\r\n");
        }
        s.push(0xC8);
        s.extend(std::iter::repeat_n(0xCD, W + 2));
        s.extend_from_slice(b"\xBC\r\n\r\n");
        con_out(mem, host, &s);
    }

    /// Invite « C:\REP> ».
    pub fn prompt(&mut self, mem: &GuestMem, host: &mut Host) {
        let d = self.drives.current;
        let mut p = fs::canonical(d, &[]);
        p.extend_from_slice(self.drives.cwd(d));
        p.push(b'>');
        con_out(mem, host, &p);
    }

    /// Lit une ligne au clavier ; `None` quand l'entrée est épuisée. Le shell
    /// tourne côté hôte, sans programme invité pour servir l'IRQ 1 : il lit
    /// donc l'entrée de l'hôte directement.
    /// `redraw` rafraîchit l'affichage (terminal, fenêtre) avant chaque attente.
    pub fn shell_read(
        &mut self,
        mem: &GuestMem,
        host: &mut Host,
        redraw: &mut dyn FnMut(&GuestMem, &mut Host),
    ) -> Option<Vec<u8>> {
        let mut line = Vec::new();
        let mut kbd = keyboard::KeyState::default();
        loop {
            redraw(mem, host);
            let ascii = match host.input.wait()? {
                InputEvent::Text(c) => keyboard::char_word(c).map(|w| w as u8),
                InputEvent::Key(code) => kbd.key(code),
                InputEvent::Quit => {
                    host.quit = true;
                    return None;
                }
                // Disque changé à l'invite : appliqué par la machine avant la commande.
                e @ (InputEvent::InsertFloppy(_) | InputEvent::InsertCd(_) | InputEvent::Record(_)) => {
                    self.pending_media.push(e);
                    None
                }
                // Vitesse : sans objet au shell (aucun programme ne tourne).
                InputEvent::Mouse { .. }
                | InputEvent::Speed(_)
                | InputEvent::NextDisk
                | InputEvent::Until(_)
                | InputEvent::JoyPresent(_)
                | InputEvent::JoyAxis(..)
                | InputEvent::JoyButton(..) => None,
                InputEvent::Wait(ms) => {
                    std::thread::sleep(std::time::Duration::from_millis(u64::from(ms)));
                    None
                }
            };
            match ascii {
                Some(b'\r') => {
                    con_out(mem, host, b"\r\n");
                    return Some(line);
                }
                Some(0x08 | 0x7F) => {
                    if line.pop().is_some() {
                        con_out(mem, host, b"\x08 \x08");
                    }
                }
                Some(c) if c >= b' ' && line.len() < 127 => {
                    line.push(c);
                    con_out(mem, host, &[c]);
                }
                _ => {}
            }
        }
    }

    /// Attend une touche (`PAUSE`) ; faux quand l'entrée est épuisée.
    pub fn shell_wait_key(&mut self, mem: &GuestMem, host: &mut Host, redraw: &mut dyn FnMut(&GuestMem, &mut Host)) -> bool {
        loop {
            redraw(mem, host);
            match host.input.wait() {
                None => return false,
                Some(InputEvent::Text(_)) => return true,
                Some(InputEvent::Key(code)) => {
                    if code & 0x80 == 0 && keyboard::modifier(code & 0x7F).is_none() {
                        return true;
                    }
                }
                Some(InputEvent::Quit) => {
                    host.quit = true;
                    return false;
                }
                Some(InputEvent::Wait(ms)) => std::thread::sleep(std::time::Duration::from_millis(u64::from(ms))),
                Some(e @ (InputEvent::InsertFloppy(_) | InputEvent::InsertCd(_))) => self.pending_media.push(e),
                Some(_) => {}
            }
        }
    }

    /// Attend une touche de `keys` (`CHOICE`) ; rend son rang (1, 2…), le rang de la touche par défaut au bout du
    /// délai, ou `None` quand l'entrée est épuisée. `paused` : attente du script (`{wait:}`) en cours, reportée
    /// sur le programme suivant si le délai tombe avant sa fin.
    pub fn shell_choice(
        &mut self,
        mem: &GuestMem,
        host: &mut Host,
        keys: &[u8],
        timeout: Option<(u8, u32)>,
        paused: &mut Option<std::time::Instant>,
        redraw: &mut dyn FnMut(&GuestMem, &mut Host),
    ) -> Option<u8> {
        use std::time::{Duration, Instant};
        let rank = |c: u8| keys.iter().position(|&k| k == c.to_ascii_uppercase()).map(|i| i as u8 + 1);
        let deadline = timeout.map(|(_, s)| Instant::now() + Duration::from_secs(u64::from(s)));
        let fallback = || timeout.map(|(c, _)| rank(c).unwrap_or(1));
        let mut kbd = keyboard::KeyState::default();
        loop {
            redraw(mem, host);
            let now = Instant::now();
            if deadline.is_some_and(|d| now >= d) {
                return fallback();
            }
            if let Some(until) = *paused {
                if now < until {
                    let end = deadline.map_or(until, |d| d.min(until));
                    std::thread::sleep((end - now).min(Duration::from_millis(20)));
                    continue;
                }
                *paused = None;
            }
            let ev = if deadline.is_some() { host.input.poll() } else { host.input.wait() };
            let ascii = match ev {
                None if deadline.is_some() => {
                    std::thread::sleep(Duration::from_millis(10));
                    None
                }
                None => return None,
                Some(InputEvent::Text(c)) => keyboard::char_word(c).map(|w| w as u8),
                Some(InputEvent::Key(code)) => kbd.key(code),
                Some(InputEvent::Wait(ms)) => {
                    *paused = Some(Instant::now() + Duration::from_millis(u64::from(ms)));
                    None
                }
                // Script fini : le délai joue encore ; sans délai, fin de session.
                Some(InputEvent::Quit) if deadline.is_some() => {
                    std::thread::sleep(Duration::from_millis(10));
                    None
                }
                Some(InputEvent::Quit) => {
                    host.quit = true;
                    return None;
                }
                Some(e @ (InputEvent::InsertFloppy(_) | InputEvent::InsertCd(_))) => {
                    self.pending_media.push(e);
                    None
                }
                Some(_) => None,
            };
            if let Some(n) = ascii.and_then(rank) {
                con_out(mem, host, &[keys[usize::from(n - 1)]]);
                return Some(n);
            }
        }
    }

    pub fn shell_command(&mut self, mem: &GuestMem, host: &mut Host, line: &[u8]) -> Result<Action> {
        let line = line.trim_ascii();
        if line.is_empty() {
            return Ok(Action::Continue);
        }
        // « C:\CHOICE.COM /C:12 » : le programme virtuel, appelé par son chemin, est la commande interne.
        let choice = choice_by_path(line);
        let line = choice.as_deref().unwrap_or(line);
        // « CD.. », « DIR/W » : la commande s'arrête aussi sur « . », « / », « \ ».
        let split = line.iter().position(|&c| c == b' ' || c == b'/' || c == b'\\' || c == b'.').unwrap_or(line.len());
        let (cmd, rest) = line.split_at(split);
        let arg = rest.trim_ascii();
        let mut out = |s: &[u8]| con_out(mem, host, s);
        match cmd {
            [d, b':'] if d.is_ascii_alphabetic() && arg.is_empty() => {
                let n = d.to_ascii_uppercase() - b'A';
                if self.drives.is_mounted(n) {
                    self.drives.current = n;
                } else {
                    out(b"Invalid drive specification\r\n");
                }
            }
            _ if eq(cmd, "EXIT") => return Ok(Action::Exit),
            _ if eq(cmd, "CLS") => {
                crate::bios::clear_screen(mem);
                host.text.clear();
            }
            _ if eq(cmd, "MEM") => self.mem_report(mem, host),
            _ if eq(cmd, "VER") => out(b"\r\nMS-DOS version 5.00 (HLE DOS under KVM)\r\n\r\n"),
            _ if eq(cmd, "ECHO") => {
                if arg.eq_ignore_ascii_case(b"off") {
                    self.echo = false;
                } else if arg.eq_ignore_ascii_case(b"on") {
                    self.echo = true;
                } else if arg.is_empty() {
                    out(if self.echo { b"ECHO is on\r\n" } else { b"ECHO is off\r\n" });
                } else {
                    // « ECHO. » et « ECHO texte » ; « > fichier » écrit le texte dans le fichier.
                    let text = rest.strip_prefix(b" ").or_else(|| rest.strip_prefix(b".")).unwrap_or(rest);
                    let (text, target) = match text.iter().position(|&c| c == b'>') {
                        Some(i) => (&text[..i], Some(&text[i..])),
                        None => (text, None),
                    };
                    match target {
                        None => {
                            out(text);
                            out(b"\r\n");
                        }
                        Some(t) => {
                            let append = t.starts_with(b">>");
                            let name = t.iter().position(|&c| c != b'>').map_or(&t[t.len()..], |i| &t[i..]).trim_ascii();
                            if !name.eq_ignore_ascii_case(b"nul")
                                && let Ok(Target::Path { host: h, .. }) = self.drives.resolve(name)
                            {
                                let mut data = if append { vfs::read(&h).unwrap_or_default() } else { Vec::new() };
                                data.extend_from_slice(text.trim_ascii_end());
                                data.extend_from_slice(b"\r\n");
                                if !vfs::is_virtual(&h) {
                                    let _ = std::fs::write(&h, &data);
                                }
                            }
                        }
                    }
                }
            }
            _ if eq(cmd, "REM") || eq(cmd, "BREAK") || eq(cmd, "VERIFY") || eq(cmd, "PROMPT") || eq(cmd, "MODE") || eq(cmd, "CTTY") => {}
            _ if eq(cmd, "PAUSE") => return Ok(Action::Pause),
            _ if eq(cmd, "CHOICE") => {
                let (keys, timeout, prompt) = parse_choice(&strip_redirections(rest));
                if let Some(p) = prompt {
                    out(&p);
                }
                return Ok(Action::Choice { keys, timeout, tail: rest.to_vec() });
            }
            _ if eq(cmd, "GOTO") => self.batch_goto(mem, host, arg),
            _ if eq(cmd, "CALL") => return self.batch_call(mem, host, arg),
            _ if eq(cmd, "SHIFT") => self.batch_shift(),
            _ if eq(cmd, "IF") => return self.batch_if(mem, host, arg),
            _ if eq(cmd, "FOR") => self.batch_for(mem, host, arg),
            // Chargement en mémoire haute : sans objet, le programme est lancé tel quel.
            _ if eq(cmd, "LH") || eq(cmd, "LOADHIGH") => return self.shell_command(mem, host, arg),
            _ if eq(cmd, "PATH") => {
                let line = if arg.is_empty() { b"PATH".to_vec() } else { [&b"SET PATH="[..], arg.strip_prefix(b"=").unwrap_or(arg)].concat() };
                if !arg.is_empty() {
                    return self.shell_command(mem, host, &line);
                }
            }
            _ if eq(cmd, "SET") && arg.is_empty() => {
                for var in self.master_vars(mem) {
                    out(&var);
                    out(b"\r\n");
                }
            }
            // SET NOM=VALEUR : nom en majuscules, valeur telle quelle ; une
            // valeur vide retire la variable.
            _ if eq(cmd, "SET") => match arg.iter().position(|&c| c == b'=') {
                Some(i) if i > 0 => {
                    let name = arg[..i].trim_ascii().to_ascii_uppercase();
                    let value = &arg[i + 1..];
                    let mut vars: Vec<Vec<u8>> =
                        self.master_vars(mem).into_iter().filter(|v| !v.starts_with(&[&name[..], b"="].concat())).collect();
                    if !value.is_empty() {
                        vars.push([&name[..], b"=", value].concat());
                    }
                    if !self.write_master_vars(mem, &vars) {
                        out(b"Out of environment space\r\n");
                    }
                }
                _ => out(b"Syntax error\r\n"),
            },
            // SUBST X: CHEMIN, SUBST X: /D, SUBST (liste).
            _ if eq(cmd, "SUBST") => {
                let words: Vec<&[u8]> = arg.split(|&c| c == b' ' || c == b'\t').filter(|w| !w.is_empty()).collect();
                let drive = |w: &[u8]| match w {
                    [d, b':'] if d.is_ascii_alphabetic() => Some(d.to_ascii_uppercase() - b'A'),
                    _ => None,
                };
                match words[..] {
                    [] => {
                        let list: Vec<(u8, Vec<u8>)> = self.drives.substs().map(|(d, p)| (d, p.to_vec())).collect();
                        for (d, p) in list {
                            out(&[b'A' + d, b':', b'\\', b':', b' ', b'=', b'>', b' ']);
                            out(&p);
                            out(b"\r\n");
                        }
                    }
                    [w, opt] if opt.eq_ignore_ascii_case(b"/D") && drive(w).is_some() => {
                        if self.drives.unsubst(drive(w).unwrap_or(0)).is_err() {
                            out(b"Invalid parameter\r\n");
                        }
                    }
                    [w, path] if drive(w).is_some() => {
                        if self.drives.subst(drive(w).unwrap_or(0), path).is_err() {
                            out(b"Invalid parameter\r\n");
                        }
                    }
                    _ => out(b"Invalid parameter\r\n"),
                }
            }
            _ if eq(cmd, "CD") || eq(cmd, "CHDIR") => {
                if arg.is_empty() {
                    let d = self.drives.current;
                    let mut p = fs::canonical(d, &[]);
                    p.extend_from_slice(self.drives.cwd(d));
                    out(&p);
                    out(b"\r\n");
                } else if self.drives.chdir(arg).is_err() {
                    out(b"Invalid directory\r\n");
                }
            }
            _ if eq(cmd, "MD") || eq(cmd, "MKDIR") => match self.drives.resolve(arg) {
                Ok(Target::Path { host: h, exists: false, .. }) if vfs::create_dir(&h).is_ok() => {}
                _ => out(b"Unable to create directory\r\n"),
            },
            _ if eq(cmd, "RD") || eq(cmd, "RMDIR") => match self.drives.resolve(arg) {
                Ok(Target::Path { host: h, exists: true, .. }) if vfs::remove_dir(&h).is_ok() => {}
                _ => out(b"Invalid path, not directory,\r\nor directory not empty\r\n"),
            },
            _ if eq(cmd, "DEL") || eq(cmd, "ERASE") => match self.drives.resolve(arg) {
                Ok(Target::Path { host: h, exists: true, .. }) if vfs::is_file(&h) && vfs::remove_file(&h).is_ok() => {}
                _ => out(b"File not found\r\n"),
            },
            // REN source nouveau-nom : le nouveau nom reste dans le répertoire de la source.
            _ if eq(cmd, "REN") || eq(cmd, "RENAME") => {
                let mut words = arg.split(|&c| c == b' ').filter(|w| !w.is_empty());
                let renamed = match (words.next(), words.next()) {
                    (Some(from), Some(to)) => self.rename_command(from, to),
                    _ => false,
                };
                if !renamed {
                    out(b"Duplicate file name or file not found\r\n");
                }
            }
            _ if eq(cmd, "TYPE") => match self.drives.resolve(arg) {
                Ok(Target::Path { host: h, exists: true, .. }) if vfs::is_file(&h) => {
                    let data = vfs::read(&h).unwrap_or_default();
                    // Le texte s'arrête au premier Ctrl-Z, comme sous DOS.
                    let end = data.iter().position(|&c| c == 0x1A).unwrap_or(data.len());
                    out(&data[..end]);
                }
                _ => out(b"File not found\r\n"),
            },
            _ if eq(cmd, "COPY") => self.copy(mem, host, arg),
            _ if eq(cmd, "DIR") => self.dir(mem, host, arg),
            _ => {
                // Programme : tout le premier mot, chemin compris (« C:\JEU\X.EXE »).
                // Les redirections (« >nul », « >> f », « < f ») ne font pas partie de la ligne de commande du programme.
                let line = strip_redirections(line);
                let line = &line[..];
                let end = line.iter().position(|&c| c == b' ' || c == b'\t').unwrap_or(line.len());
                let (word, args) = line.split_at(end);
                return Ok(match self.find_program(word, mem) {
                    Some(path) if path.rsplit(|&b| b == b'.').next().is_some_and(|e| eq(e, "BAT")) => {
                        if !self.start_batch(&path, args) {
                            out(BAD_COMMAND);
                        }
                        Action::Continue
                    }
                    Some(path) => Action::Run(path, args.to_vec()),
                    None => {
                        out(BAD_COMMAND);
                        Action::Continue
                    }
                });
            }
        }
        Ok(Action::Continue)
    }

    /// Variables de l'environnement maître (celui du shell, hérité par les
    /// programmes qu'il lance).
    pub(super) fn master_vars(&self, mem: &GuestMem) -> Vec<Vec<u8>> {
        let Some(root) = self.procs.first() else { return Vec::new() };
        let env = mem.read_u16(psp_addr(root.psp, psp::ENV));
        let mut at = usize::from(env) << 4;
        let mut vars = Vec::new();
        loop {
            let var = super::read_asciiz(mem, at);
            if var.is_empty() {
                break;
            }
            at += var.len() + 1;
            vars.push(var);
        }
        vars
    }

    /// Réécrit l'environnement maître ; faux s'il ne tient pas dans son bloc.
    fn write_master_vars(&self, mem: &GuestMem, vars: &[Vec<u8>]) -> bool {
        let mut block: Vec<u8> = vars.iter().flat_map(|v| v.iter().copied().chain([0])).collect();
        block.push(0);
        if block.len() > usize::from(super::MASTER_ENV_PARAS) * 16 {
            return false;
        }
        let env = mem.read_u16(psp_addr(self.procs[0].psp, psp::ENV));
        let at = usize::from(env) << 4;
        mem.fill(at, usize::from(super::MASTER_ENV_PARAS) * 16, 0);
        mem.write(at, &block);
        true
    }

    /// Programme à lancer : dans le répertoire courant, puis dans les
    /// répertoires du PATH maître ; extensions .COM puis .EXE.
    pub(super) fn find_program(&self, name: &[u8], mem: &GuestMem) -> Option<Vec<u8>> {
        let has_ext = name.iter().rposition(|&c| c == b'.').is_some_and(|i| !name[i..].contains(&b'\\'));
        let candidates: Vec<Vec<u8>> = if has_ext {
            vec![name.to_vec()]
        } else {
            [&b".COM"[..], b".EXE", b".BAT"].iter().map(|e| [name, e].concat()).collect()
        };
        let path = self.master_vars(mem).into_iter().find_map(|v| v.strip_prefix(b"PATH=").map(<[u8]>::to_vec)).unwrap_or_default();
        let mut dirs: Vec<Vec<u8>> = vec![Vec::new()];
        for d in path.split(|&c| c == b';').map(<[u8]>::trim_ascii).filter(|d| !d.is_empty()) {
            dirs.push(if d.ends_with(b"\\") { d.to_vec() } else { [d, b"\\"].concat() });
        }
        for dir in &dirs {
            if !dir.is_empty() && name.contains(&b'\\') {
                break;
            }
            for c in &candidates {
                let path = [&dir[..], c].concat();
                if let Ok(Target::Path { exists: true, host, dos }) = self.drives.resolve(&path)
                    && vfs::is_file(&host)
                {
                    let ext = dos.rsplit(|&b| b == b'.').next().unwrap_or(b"");
                    if eq(ext, "COM") || eq(ext, "EXE") || eq(ext, "BAT") {
                        return Some(dos);
                    }
                }
            }
        }
        None
    }

    /// `COPY source[+source…] [destination]` : motifs `*` et `?`, destination fichier ou répertoire,
    /// concaténation par `+` ; les options (`/Y`, `/B`…) sont ignorées.
    fn copy(&mut self, mem: &GuestMem, host: &mut Host, arg: &[u8]) {
        let mut out = |s: &[u8]| con_out(mem, host, s);
        let text = String::from_utf8_lossy(arg).replace(" + ", "+").replace("+ ", "+").replace(" +", "+");
        let tokens: Vec<&str> = text.split_whitespace().filter(|t| !t.starts_with('/')).collect();
        let Some(first) = tokens.first() else {
            out(b"The syntax of the command is incorrect.\r\n");
            return;
        };
        let specs: Vec<&str> = first.split('+').filter(|s| !s.is_empty()).collect();
        let concat = specs.len() > 1;
        // Sources : (chemin hôte, nom DOS du fichier).
        let mut sources: Vec<(std::path::PathBuf, Vec<u8>)> = Vec::new();
        for spec in &specs {
            let b = spec.as_bytes();
            if b.contains(&b'*') || b.contains(&b'?') {
                if let Ok((dir, pat)) = self.drives.search(b) {
                    for e in fs::list(&dir).into_iter().filter(|e| fs::fcb_matches(&pat, &e.short) && !e.meta.is_dir()) {
                        sources.push((e.host, e.short));
                    }
                }
            } else if let Ok(Target::Path { host: h, exists: true, dos }) = self.drives.resolve(b)
                && vfs::is_file(&h)
            {
                let name = dos.rsplit(|&c| c == b'\\').next().unwrap_or(&dos).to_vec();
                sources.push((h, name));
            }
        }
        if sources.is_empty() {
            out(b"File not found\r\n");
            return;
        }
        // Destination : un répertoire (existant, ou motif « ...\*.* »), un fichier, ou le répertoire courant.
        let dest = tokens.get(1).map(|d| d.as_bytes());
        let (dest_dir, dest_file): (Option<std::path::PathBuf>, Option<std::path::PathBuf>) = match dest {
            None => match self.drives.resolve(b".") {
                Ok(Target::Path { host: h, .. }) => (Some(h), None),
                _ => (None, None),
            },
            Some(d) if d.contains(&b'*') || d.contains(&b'?') => match self.drives.search(d) {
                Ok((dir, _)) => (Some(dir), None),
                Err(_) => (None, None),
            },
            Some(d) => match self.drives.resolve(d) {
                Ok(Target::Path { host: h, exists: true, .. }) if vfs::is_dir(&h) => (Some(h), None),
                Ok(Target::Path { host: h, .. }) => (None, Some(h)),
                _ => (None, None),
            },
        };
        if dest_dir.is_none() && dest_file.is_none() {
            out(b"Invalid path\r\n");
            return;
        }
        let write = |to: &std::path::Path, data: &[u8]| !vfs::is_virtual(to) && std::fs::write(to, data).is_ok();
        let mut copied = 0u32;
        if concat || (dest_file.is_some() && sources.len() == 1) {
            let to = match (&dest_file, &dest_dir) {
                (Some(f), _) => f.clone(),
                (None, Some(d)) => d.join(String::from_utf8_lossy(&sources[0].1).into_owned()),
                _ => return,
            };
            let mut data = Vec::new();
            for (h, _) in &sources {
                if *h == to {
                    out(b"File cannot be copied onto itself\r\n");
                    return;
                }
                data.extend(vfs::read(h).unwrap_or_default());
            }
            if write(&to, &data) {
                copied = 1;
            } else {
                out(b"Access denied\r\n");
            }
        } else if let Some(dir) = dest_dir {
            for (h, name) in &sources {
                let to = dir.join(String::from_utf8_lossy(name).into_owned());
                if *h == to {
                    out(b"File cannot be copied onto itself\r\n");
                    return;
                }
                if write(&to, &vfs::read(h).unwrap_or_default()) {
                    copied += 1;
                } else {
                    out(b"Access denied\r\n");
                }
            }
        } else {
            out(b"Content of destination lost before copy\r\n");
            return;
        }
        out(format!("{copied:>9} file(s) copied\r\n").as_bytes());
    }

    fn dir(&mut self, mem: &GuestMem, host: &mut Host, arg: &[u8]) {
        let mut out = |s: &[u8]| con_out(mem, host, s);
        let pattern: Vec<u8> = {
            // Un répertoire seul : son contenu.
            let a = arg.split(|&c| c == b'/').next().unwrap_or(b"").trim_ascii();
            match self.drives.resolve(a) {
                Ok(Target::Path { host: h, exists: true, .. }) if vfs::is_dir(&h) && !a.is_empty() => {
                    [a, b"\\*.*"].concat()
                }
                _ if a.is_empty() => b"*.*".to_vec(),
                _ => a.to_vec(),
            }
        };
        let Ok((dir, pat)) = self.drives.search(&pattern) else {
            out(b"Invalid path\r\n");
            return;
        };
        let shown = match self.drives.split(&pattern) {
            Ok((d, mut comps)) => {
                comps.pop();
                fs::canonical(d, &comps)
            }
            Err(_) => b"?".to_vec(),
        };
        out(b"\r\n Volume in drive ");
        out(&shown[..1]);
        match self.volume_label(shown[0].wrapping_sub(b'A')) {
            Some(label) => {
                out(b" is ");
                out(label.as_bytes());
                out(b"\r\n Directory of ");
            }
            None => out(b" has no label\r\n Directory of "),
        }
        out(&shown);
        out(b"\r\n\r\n");
        let (mut files, mut bytes) = (0u32, 0u64);
        for e in fs::list(&dir).into_iter().filter(|e| fs::fcb_matches(&pat, &e.short)) {
            let p = fs::fcb_pattern(&e.short);
            let (time, date) = fs::dos_time(e.meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH));
            let size = if e.meta.is_dir() {
                "<DIR>    ".to_string()
            } else {
                files += 1;
                bytes += e.meta.len();
                format!("{:>9}", e.meta.len())
            };
            let line = format!(
                "{} {} {} {:02}/{:02}/{:02}  {:2}:{:02}\r\n",
                String::from_utf8_lossy(&p[..8]),
                String::from_utf8_lossy(&p[8..]),
                size,
                (date >> 5) & 15,
                date & 31,
                ((date >> 9) + 80) % 100,
                time >> 11,
                (time >> 5) & 63
            );
            out(line.as_bytes());
        }
        out(format!("{files:>9} file(s) {bytes:>12} bytes\r\n\r\n").as_bytes());
    }
}

/// Arguments de `CHOICE` (MS-DOS 6) : `/C[:]touches` (défaut YN), `/N` (sans la liste), `/S`, `/T[:]c,nn`
/// (touche c au bout de nn secondes), puis le texte. Rend les touches, le délai et l'invite à afficher.
fn parse_choice(args: &[u8]) -> (Vec<u8>, Option<(u8, u32)>, Option<Vec<u8>>) {
    let (mut keys, mut timeout, mut list) = (b"YN".to_vec(), None, true);
    let mut text = Vec::new();
    let mut rest = args.trim_ascii();
    while let Some(r) = rest.strip_prefix(b"/") {
        let end = r.iter().position(|&c| c == b' ' || c == b'/').unwrap_or(r.len());
        let (opt, after) = r.split_at(end);
        let val = opt.get(1..).unwrap_or_default();
        let val = val.strip_prefix(b":").unwrap_or(val);
        match opt.first().map(u8::to_ascii_uppercase) {
            Some(b'C') => keys = val.to_ascii_uppercase(),
            Some(b'N') => list = false,
            Some(b'T') => {
                let mut it = val.split(|&c| c == b',');
                if let (Some([c]), Some(n)) = (it.next(), it.next()) {
                    let secs = std::str::from_utf8(n).ok().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
                    timeout = Some((c.to_ascii_uppercase(), secs));
                }
            }
            _ => {}
        }
        rest = after.trim_ascii();
    }
    if keys.is_empty() {
        keys = b"YN".to_vec();
    }
    // Texte : guillemets retirés.
    text.extend(rest.iter().copied().filter(|&c| c != b'"'));
    if list {
        if !text.is_empty() && !text.ends_with(b" ") {
            text.push(b' ');
        }
        text.push(b'[');
        for (i, &k) in keys.iter().enumerate() {
            if i > 0 {
                text.push(b',');
            }
            text.push(k);
        }
        text.extend_from_slice(b"]?");
    }
    (keys, timeout, (!text.is_empty()).then_some(text))
}

/// `REN` avec jokers : le nom que `from` prend d'après le motif `to` (« ? » du motif : le caractère
/// d'origine).
fn wildcard_rename(from: &[u8], to: &[u8; 11]) -> Vec<u8> {
    let old = fs::fcb_pattern(from);
    let new: Vec<u8> = to.iter().zip(old).map(|(&t, o)| if t == b'?' { o } else { t }).collect();
    let (base, ext) = (new[..8].trim_ascii_end(), new[8..].trim_ascii_end());
    if ext.is_empty() { base.to_vec() } else { [base, b".", ext].concat() }
}

/// Ligne appelant `[chemin]CHOICE.COM` récrite en commande `CHOICE`.
fn choice_by_path(line: &[u8]) -> Option<Vec<u8>> {
    let end = line.iter().position(|&c| c == b' ' || c == b'/').unwrap_or(line.len());
    let name = line[..end].rsplit(|&c| c == b'\\' || c == b':').next()?;
    name.eq_ignore_ascii_case(b"CHOICE.COM").then(|| [b"CHOICE", &line[end..]].concat())
}

/// `CHOICE` attendu par un programme relais (`CHOICE_STUB`).
pub struct PendingChoice {
    keys: Vec<u8>,
    /// Rang à rendre et échéance (`/T`).
    timeout: Option<(u8, std::time::Instant)>,
}

impl Dos {
    /// INT 21h AX=BA87h, BH=0 : lit la queue de commande du relais et affiche l'invite.
    pub(super) fn choice_start(&mut self, mem: &GuestMem, host: &mut Host) {
        let at = psp_addr(self.current_psp, 0x80);
        let mut tail = vec![0u8; usize::from(mem.read_u8(at)).min(126)];
        mem.read(at + 1, &mut tail);
        let (keys, timeout, prompt) = parse_choice(&strip_redirections(&tail));
        if let Some(p) = prompt {
            con_out(mem, host, &p);
        }
        let timeout = timeout.map(|(c, secs)| {
            let rank = keys.iter().position(|&k| k == c).map_or(1, |i| i as u8 + 1);
            (rank, std::time::Instant::now() + std::time::Duration::from_secs(u64::from(secs)))
        });
        self.choice = Some(PendingChoice { keys, timeout });
    }

    /// INT 21h AX=BA87h, BH=1 : `key` est la touche lue (0 : aucune). Rend le rang choisi (0 après
    /// Ctrl+C), ou `None` tant qu'il faut attendre.
    pub(super) fn choice_key(&mut self, mem: &GuestMem, host: &mut Host, key: u8) -> Option<u8> {
        let Some(c) = &self.choice else { return Some(255) };
        let upper = key.to_ascii_uppercase();
        let rank = c.keys.iter().position(|&k| key != 0 && k == upper).map(|i| i as u8 + 1);
        let rank = match rank {
            Some(n) => n,
            None if key == 3 => 0,
            None => c.timeout.filter(|&(_, at)| std::time::Instant::now() >= at)?.0,
        };
        if let Some(&k) = usize::from(rank).checked_sub(1).and_then(|i| c.keys.get(i)) {
            con_out(mem, host, &[k]);
        }
        con_out(mem, host, b"\r\n");
        self.choice = None;
        Some(rank)
    }
}

/// Ligne de commande sans ses redirections `>`, `>>` et `<` (opérateur et nom de fichier). La sortie
/// n'est pas détournée : seul ce que le programme verrait dans sa queue de commande change (GO.BAT de
/// démos : « demovt … /sh:maindemo.exe>nul » passait « maindemo.exe>nul » comme nom de programme).
fn strip_redirections(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(line.len());
    let mut i = 0;
    while i < line.len() {
        if line[i] == b'>' || line[i] == b'<' {
            i += 1;
            if i < line.len() && line[i] == b'>' {
                i += 1;
            }
            while i < line.len() && line[i] == b' ' {
                i += 1;
            }
            while i < line.len() && !matches!(line[i], b' ' | b'\t' | b'>' | b'<') {
                i += 1;
            }
        } else {
            out.push(line[i]);
            i += 1;
        }
    }
    while out.last() == Some(&b' ') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod choice_tests {
    use super::parse_choice;

    #[test]
    fn choice_arguments() {
        assert_eq!(parse_choice(b"/n /c:12 \" What ? \""), (b"12".to_vec(), None, Some(b" What ? ".to_vec())));
        assert_eq!(parse_choice(b"/c:() /n /t:(,05"), (b"()".to_vec(), Some((b'(', 5)), None));
        assert_eq!(parse_choice(b"Go"), (b"YN".to_vec(), None, Some(b"Go [Y,N]?".to_vec())));
        assert_eq!(parse_choice(b"/c: /n /t:*,01"), (b"YN".to_vec(), Some((b'*', 1)), None));
    }
}

#[cfg(test)]
mod redirection_tests {
    use super::strip_redirections;

    #[test]
    fn redirections_are_removed() {
        assert_eq!(strip_redirections(b"demovt a.s3m /sh:maindemo.exe>nul"), b"demovt a.s3m /sh:maindemo.exe");
        assert_eq!(strip_redirections(b"prog x >> log.txt"), b"prog x");
        assert_eq!(strip_redirections(b"prog < in.txt y"), b"prog  y");
        assert_eq!(strip_redirections(b"prog a b"), b"prog a b");
    }
}

#[cfg(test)]
mod rename_tests {
    use super::*;

    #[test]
    fn wildcard_names() {
        let to = |p: &[u8]| fs::fcb_pattern(p);
        assert_eq!(wildcard_rename(b"DATA1.DAT", &to(b"*.EXE")), b"DATA1.EXE");
        assert_eq!(wildcard_rename(b"DATA1.DAT", &to(b"X*.*")), b"XATA1.DAT");
        assert_eq!(wildcard_rename(b"A.DAT", &to(b"*")), b"A");
    }
}

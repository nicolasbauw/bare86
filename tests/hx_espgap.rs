// SPDX-License-Identifier: GPL-3.0-or-later
//! Test d'intégration : la préemption des fils de DKRNL32 (fork de HX de Bare86) n'écrit pas juste sous ESP.
//!
//! `c/tests/win32/espgap.exe` : des témoins placés sous un ESP remonté de 256 octets (ftol fautif de l'intro hjb2001)
//! restent intacts pendant qu'un second fil tourne. Ignoré sans KVM ni HX.

use std::path::{Path, PathBuf};
use std::process::Command;

fn hx_installed() -> bool {
    let base = match std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()) {
        Some(d) => PathBuf::from(d).join("bare86"),
        None => match std::env::var_os("HOME") {
            Some(h) => PathBuf::from(h).join(".local/share/bare86"),
            None => return false,
        },
    };
    base.join("HX/BIN/DPMILD32.EXE").is_file()
}

#[test]
fn thread_preemption_leaves_the_stack_below_esp() {
    if !Path::new("/dev/kvm").exists() {
        eprintln!("skipped: no /dev/kvm");
        return;
    }
    if !hx_installed() {
        eprintln!("skipped: HX is not installed (run any Windows program with Bare86 once)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("bare86-hx-espgap-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("c/tests/win32/espgap.exe"), dir.join("espgap.exe")).unwrap();
    let _ = Command::new(env!("CARGO_BIN_EXE_bare86"))
        .current_dir(&dir)
        .args(["--no-realtime", "--limit", "30", "--keys", "{wait:900000}", "espgap.exe"])
        .stdin(std::process::Stdio::null())
        .output()
        .expect("bare86");
    let text = std::fs::read_to_string(dir.join("ESPGAP.TXT")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let mut words = text.split_whitespace();
    assert_eq!((words.next(), words.nth(1)), (Some("0"), Some("enough")), "témoins sous ESP écrasés : {text}");
}

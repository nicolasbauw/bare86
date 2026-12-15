// SPDX-License-Identifier: GPL-3.0-or-later
//! Bridage : compteur d'instructions de l'invité qui interrompt `KVM_RUN`
//! toutes les `period` instructions (signal → EINTR).

use std::io;
use std::os::raw::c_int;

use perf_event_open_sys as sys;

// Absents de la crate libc pour x86_64 glibc.
const F_SETSIG: c_int = 10;
const F_SETOWN_EX: c_int = 15;
const F_OWNER_TID: c_int = 0;

#[repr(C)]
struct FOwnerEx {
    type_: c_int,
    pid: libc::pid_t,
}

/// Débordement signalé et pas encore traité. Le signal peut arriver hors
/// de KVM_RUN (pendant le service d'une sortie de VM) : il n'interrompt
/// alors rien, et sans ce drapeau le compteur ne serait jamais réarmé.
static OVERFLOWED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

extern "C" fn on_signal(_: c_int) {
    OVERFLOWED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub struct InstrCounter {
    fd: c_int,
}

impl InstrCounter {
    /// Compteur des instructions exécutées en mode invité par le thread courant.
    pub fn new(period: u64) -> io::Result<Self> {
        let sig = libc::SIGRTMIN();
        // SAFETY: gestionnaire vide, sans SA_RESTART pour que KVM_RUN rende EINTR.
        unsafe {
            let mut sa: libc::sigaction = std::mem::zeroed();
            sa.sa_sigaction = on_signal as *const () as usize;
            libc::sigemptyset(&mut sa.sa_mask);
            if libc::sigaction(sig, &sa, std::ptr::null_mut()) != 0 {
                return Err(io::Error::last_os_error());
            }
        }

        let mut attr = sys::bindings::perf_event_attr {
            type_: sys::bindings::PERF_TYPE_HARDWARE,
            size: std::mem::size_of::<sys::bindings::perf_event_attr>() as u32,
            config: sys::bindings::PERF_COUNT_HW_INSTRUCTIONS as u64,
            ..Default::default()
        };
        attr.__bindgen_anon_1.sample_period = period;
        attr.set_disabled(1);
        // Invité seulement ; le code DOS en mode réel est en CPL 0 : ne pas exclure le noyau.
        attr.set_exclude_host(1);
        attr.__bindgen_anon_2.wakeup_events = 1;

        // SAFETY: attr initialisé ; pid 0 = thread courant, tous CPU.
        let fd = unsafe {
            sys::perf_event_open(&mut attr, 0, -1, -1, sys::bindings::PERF_FLAG_FD_CLOEXEC as _)
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let counter = Self { fd };
        // SAFETY: fd valide ; signal envoyé à ce thread à chaque débordement.
        unsafe {
            let owner = FOwnerEx { type_: F_OWNER_TID, pid: libc::gettid() };
            if libc::fcntl(fd, libc::F_SETFL, libc::O_ASYNC | libc::O_NONBLOCK) != 0
                || libc::fcntl(fd, F_SETSIG, sig) != 0
                || libc::fcntl(fd, F_SETOWN_EX, &owner) != 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        counter.arm()?;
        Ok(counter)
    }

    /// (Ré)arme le compteur pour un débordement.
    pub fn arm(&self) -> io::Result<()> {
        // SAFETY: fd valide.
        if unsafe { sys::ioctls::REFRESH(self.fd, 1) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Instructions invitées comptées depuis la création.
    pub fn read(&self) -> io::Result<u64> {
        let mut v = 0u64;
        // SAFETY: lecture de 8 octets dans v.
        let n = unsafe { libc::read(self.fd, (&raw mut v).cast(), 8) };
        if n != 8 {
            return Err(io::Error::last_os_error());
        }
        Ok(v)
    }
}

impl Drop for InstrCounter {
    fn drop(&mut self) {
        // SAFETY: fd possédé.
        unsafe { libc::close(self.fd) };
    }
}

/// Bridage d'une machine : interruption toutes les `SLICE` d'exécution
/// prévue, puis attente jusqu'à l'échéance correspondant au débit visé.
pub struct Throttle {
    counter: InstrCounter,
    rate: f64,
    start: std::time::Instant,
    /// Instructions exécutées hors VM (interpréteur, traducteur), à décompter aussi.
    credited: u64,
    /// Instructions d'une tranche (période du compteur).
    period: u64,
    /// `credited` au dernier `pace` : le compteur matériel ne voit pas les
    /// rafales hors VM, qui doivent déclencher le bridage elles-mêmes.
    credited_at_pace: u64,
}

/// Message pour un compteur d'instructions refusé : le bridage compte aussi
/// l'anneau 0 de l'invité (le code DOS en mode réel est en CPL 0), ce que
/// `kernel.perf_event_paranoid` ≥ 2 (valeur par défaut des noyaux récents)
/// interdit à un utilisateur ordinaire.
pub fn explain(e: &io::Error) -> String {
    if e.raw_os_error() == Some(libc::EACCES) {
        "speed limit unavailable: counting guest instructions needs \
         kernel.perf_event_paranoid at 1 or less (sudo sysctl kernel.perf_event_paranoid=1; \
         to keep it, a line \"kernel.perf_event_paranoid = 1\" in /etc/sysctl.d/); running at full speed"
            .to_string()
    } else {
        format!("speed limit unavailable ({e}); running at full speed")
    }
}

/// Tranche de bridage : l'avance prise en une tranche est dormie d'un bloc, et une ISR coupée par ce
/// sommeil reprogramme le PIT d'autant plus tard. À 1 ms, le lecteur MIDAS de Singularity (marge de
/// 0,5 ms avant la synchronisation verticale) perdait 4 trames par seconde, musique 6 % trop lente ;
/// à 125 µs, une toutes les dix secondes.
const SLICE: std::time::Duration = std::time::Duration::from_micros(125);

/// Retard sur l'échéance des instructions exécutées au-delà duquel le temps perdu n'est plus rattrapé (voir `Throttle::pace`) :
/// de quoi absorber la gigue de l'hôte (sommeils, préemption), pas une attente de l'invité.
const MAX_LAG: std::time::Duration = std::time::Duration::from_millis(20);

impl Throttle {
    /// À créer dans le thread qui exécute la VM (le signal lui est destiné).
    pub fn new(mips: f64) -> io::Result<Self> {
        let rate = mips * 1e6;
        let period = ((rate * SLICE.as_secs_f64()) as u64).max(1000);
        Ok(Self { counter: InstrCounter::new(period)?, rate, start: std::time::Instant::now(), credited: 0, period, credited_at_pace: 0 })
    }

    /// Plafond d'une rafale hors VM : une tranche, pour que l'attente qui
    /// suit reste de l'ordre de la milliseconde.
    pub fn slice(&self) -> u64 {
        self.period
    }

    pub fn credit(&mut self, instructions: u64) {
        self.credited += instructions;
    }

    /// Bridage à servir (`pace`) : débordement du compteur, ou une tranche
    /// d'instructions créditées depuis le dernier ; remet le drapeau à zéro.
    pub fn take_overflow(&self) -> bool {
        OVERFLOWED.swap(false, std::sync::atomic::Ordering::Relaxed)
            | (self.credited - self.credited_at_pace >= self.period)
    }

    /// Appelé après un débordement du compteur (`take_overflow`) : attente jusqu'à l'échéance
    /// des instructions exécutées, sans dépasser `wake` (prochaine interruption d'horloge).
    /// Dormir jusqu'au bout retardait l'IRQ 0 de près d'une tranche : à 40 MIPS, le lecteur
    /// MIDAS de coredump, qui l'arme 0,5 ms avant le retour vertical, perdait des trames et sa
    /// musique jouait 40 % trop lentement.
    pub fn pace(&mut self, wake: Option<std::time::Instant>) -> io::Result<()> {
        self.credited_at_pace = self.credited;
        let executed = self.counter.read()? + self.credited;
        let mut due = self.start + std::time::Duration::from_secs_f64(executed as f64 / self.rate);
        // Le temps où l'invité n'exécute rien (HLT, écran d'accueil, chargements, sommeil de l'hôte) n'est pas une avance à
        // dépenser : sans borne, ce retard s'accumulait (13 s mesurées dans MINDSIEGE après son écran d'accueil, 3,5 s au
        // tétraèdre) et la démo repartait sans bridage jusqu'à l'avoir rattrapé : effets « à fond la caisse » qui ralentissent
        // quelques secondes plus tard. Un vrai processeur ne rattrape rien : l'échéance est ramenée à `MAX_LAG` du présent.
        if let Some(late) = std::time::Instant::now().checked_duration_since(due)
            && late > MAX_LAG
        {
            self.start += late - MAX_LAG;
            due += late - MAX_LAG;
        }
        crate::timer::sleep_until(wake.map_or(due, |w| w.min(due)));
        self.counter.arm()
    }
}

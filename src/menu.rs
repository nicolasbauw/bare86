// SPDX-License-Identifier: GPL-3.0-or-later
//! Ce qu'échangent la fenêtre (`sdl.rs`) et l'interface (`ui.rs`) : l'état montré (`State`) et les actions
//! rendues (`Action`) que la fenêtre exécute.

use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    Close,
    Speed(Option<f64>),
    Fullscreen,
    Screenshot,
    /// Démarrer l'enregistrement vidéo (réglages) ou l'arrêter.
    Record(Option<crate::video::Settings>),
    Floppy(PathBuf),
    /// Nouveau disque (ou éjection).
    Cd(Option<PathBuf>),
    Quit,
    /// Relancer Bare86 avec ces arguments (interface : « Appliquer »).
    Relaunch(Vec<String>),
}

/// Ce que montre le menu ; tenu à jour par la fenêtre.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub floppy: Option<PathBuf>,
    /// Lecteur de CD présent (`--cdrom` au lancement), et son disque.
    pub cd_drive: bool,
    pub cd: Option<PathBuf>,
    pub speed: Option<f64>,
    pub fullscreen: bool,
    /// Fichier de l'enregistrement vidéo en cours.
    pub recording: Option<String>,
    /// Images de A: données au lancement (`--fda` répété, Ctrl+Alt+D).
    pub floppies: Vec<PathBuf>,
    /// Lettre du raccourci du menu (Ctrl+Alt+lettre).
    pub menu_letter: char,
    /// Message affiché en bas du menu (erreur d'ouverture d'une image…).
    pub message: Option<String>,
}

//! Klänge für Öffnen, Schließen und Umschalten sowie Tipp und Ansage (Swift: `Feedback.swift`, `AttentionTracker`).
//! Der Zustand merkt die Klänge nur vor (`queue_sound`), gespielt wird in der Oberfläche (`Shell::refresh_tray`),
//! weil `kadrell_tray::play` auf Windows wirklich piept und Tests still bleiben müssen.

use kadrell_claude::attention::TipText;
use kadrell_core::Settings;
use kadrell_core::hotkeys::HotkeyAction;
use kadrell_i18n::trd;
use kadrell_tray::Sound;

use super::AppState;
use crate::ui::ext::keys::{binding, label};

impl AppState {
    /// Merkt einen Klang für die Oberfläche (neue Session, Session entfernt, AUTO/SYNC/GRP umgeschaltet).
    pub fn queue_sound(&mut self, sound: Sound) {
        self.pending_sounds.push(sound);
    }

    /// Die Klänge seit dem letzten Abruf, in der Reihenfolge, in der sie anfielen.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.pending_sounds)
    }

    /// Der Tipp, der in der Leiste steht (Kürzel in der Schreibweise des Systems).
    pub fn tip_text(&self) -> Option<String> {
        self.attention.tip.as_ref().map(|tip| tip_text(tip, &self.settings, cfg!(target_os = "macos")))
    }

    /// Klick auf den Tipp: weg damit.
    pub fn dismiss_tip(&mut self) {
        self.attention.clear_tip(None);
    }
}

/// Text eines Tipps. Das Kürzel ist die aktuelle Belegung von „Nächste wartende Session“, ohne eine fällt der Satz weg.
pub fn tip_text(tip: &TipText, settings: &Settings, mac: bool) -> String {
    match tip {
        TipText::WaitingMeansYellow => {
            let head = trd!("Gelb heißt: Claude wartet auf dich.");
            match binding(settings, HotkeyAction::NextWaiting, mac) {
                Some(key) => format!("{head} {}", trd!("%@ springt zur nächsten wartenden Session.", label(&key, mac))),
                None => head,
            }
        }
        TipText::Other(text) => text.clone(),
    }
}

/// Ansage für Bildschirmleser: „<Titel> wartet“ bzw. „<Titel> fertig“.
pub fn announcement(title: &str, waiting: bool) -> String {
    if waiting { trd!("%@ wartet", title) } else { trd!("%@ fertig", title) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kadrell_core::hotkeys::{self, Hotkey, mods};

    #[test]
    fn announcements_name_the_session_and_the_state() {
        assert_eq!(announcement("Alpha", true), "Alpha wartet");
        assert_eq!(announcement("Alpha", false), "Alpha fertig");
    }

    #[test]
    fn the_waiting_tip_names_the_binding_of_next_waiting() {
        let tip = |settings: &Settings, mac| tip_text(&TipText::WaitingMeansYellow, settings, mac);
        let head = "Gelb heißt: Claude wartet auf dich.";
        let mut settings = Settings::default();
        assert_eq!(tip(&settings, false), format!("{head} Strg+Alt+W springt zur nächsten wartenden Session."));
        assert_eq!(tip(&settings, true), format!("{head} ⌥W springt zur nächsten wartenden Session."));
        let mut map = hotkeys::current(&settings);
        map.insert(HotkeyAction::NextWaiting, Hotkey::new(mods::COMMAND, "y"));
        hotkeys::store(&mut settings, &map);
        assert_eq!(tip(&settings, true), format!("{head} ⌘Y springt zur nächsten wartenden Session."));
        map.remove(&HotkeyAction::NextWaiting);
        hotkeys::store(&mut settings, &map);
        assert_eq!(tip(&settings, false), head);
        assert_eq!(tip_text(&TipText::Other("x".into()), &settings, false), "x");
    }
}

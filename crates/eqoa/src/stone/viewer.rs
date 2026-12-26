//! The Stone UI: what it adds to `viewer.rs`, kept out of the official file.

use super::*;

impl App {
    /// The pointer moved before the world: the login's form lights what is under it.
    pub(super) fn host_hover(&mut self) {
        if let (Some(h), Some(g)) = (self.host.as_mut(), self.gfx.as_ref()) {
            h.pre.hover(render::ui::frame_from_window((g.config.width, g.config.height), [self.cursor.0 as f32, self.cursor.1 as f32]));
        }
    }

    /// The keyboard in a window of the PC interface, before the windows' own
    /// keys: W, A, S and D are the arrows (each lets go as what it was pressed
    /// as, wherever the window went meanwhile), and in the start menu Home, End,
    /// Page Up and Page Down go through its entries and 1 to 0 open the first
    /// ten. None when the start menu took it.
    pub(super) fn menu_key(&mut self, event: KeyIn) -> Option<KeyIn> {
        use crate::startmenu::keys as K;
        let name = held_name(&event.logical_key);
        if event.state != ElementState::Pressed {
            let Some(i) = self.menu_held.iter().position(|(n, _)| Some(n) == name.as_ref()) else { return Some(event) };
            let (_, to) = self.menu_held.remove(i);
            return Some(KeyIn { logical_key: crate::binds::key_of(to), text: None, ..event });
        }
        if self.mods.0 || self.mods.1 {
            return Some(event);
        }
        let Some(p) = self.play.as_mut() else { return Some(event) };
        if !p.menu_keys() {
            return Some(event);
        }
        if p.in_start_menu() {
            let k = match &event.logical_key {
                Key::Named(NamedKey::Home) => Some(K::HOME),
                Key::Named(NamedKey::End) => Some(K::END),
                Key::Named(NamedKey::PageUp) => Some(crate::pointer::key::L1),
                Key::Named(NamedKey::PageDown) => Some(crate::pointer::key::R1),
                Key::Character(c) => c.parse::<i32>().ok().filter(|n| (0..=9).contains(n)).map(|n| K::PICK + (n + 9) % 10),
                _ => None,
            };
            if let Some(k) = k {
                if !event.repeat {
                    p.start_key(k, true);
                }
                return None;
            }
        }
        let to = match name.as_deref() {
            Some("w") => "up",
            Some("s") => "down",
            Some("a") => "left",
            Some("d") => "right",
            _ => return Some(event),
        };
        if !event.repeat {
            self.menu_held.push((name.unwrap_or_default(), to));
        }
        Some(KeyIn { logical_key: crate::binds::key_of(to), text: None, ..event })
    }
}

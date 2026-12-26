//! The Stone UI: what it adds to `spellbook.rs`, kept out of the official file.

use super::*;

/// A word of the game's written in capitals, as a word in a line is; a short name with a
/// number in it (1HS) as it stands.
fn eased(s: &str) -> String {
    let s = s.trim_end_matches('\0').trim();
    s.split(' ')
        .map(|w| {
            if w.contains(|c: char| c.is_ascii_digit()) {
                return w.to_string();
            }
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whom an ability is used on (`AddScope`).
pub(crate) fn target_word(vui: &Vui, a: &Ability) -> String {
    TARGET_WORDS.iter().rev().find(|t| t.1 == a.scope).map_or_else(|| a.scope.to_string(), |t| eased(vui.words.get(t.0, vui.language)))
}

/// The weapons one of which an ability needs in the hand (`AddEquipReq`): none where it
/// needs none.
pub(crate) fn weapon_words(vui: &Vui, a: &Ability) -> Option<String> {
    if a.equip_req == 0 {
        return None;
    }
    if a.equip_req & 0xFF == 255 {
        return Some("Any weapon".into());
    }
    let v: Vec<String> = (0..8).filter(|i| (a.equip_req >> i) & 1 != 0).filter_map(|i| WEAPON_WORDS.iter().rev().find(|w| w.1 == i)).map(|w| eased(vui.words.get(w.0, vui.language))).collect();
    (!v.is_empty()).then(|| v.join(", "))
}

impl SpellBook {
    /// The search's words changed: its list from the top.
    pub fn searched(&mut self) {
        (self.sel, self.top, self.pc_last_sel) = (0, 0, -1);
    }

    /// The PC page's search can be typed in: its list has the keys.
    pub fn searchable(&self) -> bool {
        self.visible && self.pc_skin && self.mode == 0 && !self.popup.visible && !self.inspect.visible
    }

    /// Whether the last draw used the modern PC ability page (`skin`).
    pub fn pc_skinned(&self) -> bool {
        self.pc_skin
    }

    /// The pointer over the window (frame points), or gone: the PC ability
    /// page (`skin`) selects the spell row under it on the next draw.
    pub fn hover(&mut self, p: Option<[f32; 2]>) {
        self.pointer = p;
    }

    pub(crate) fn slot_count_for(&self, bars: i32) -> i32 {
        self.slot_count(bars)
    }

    /// Opens the ability's whole description in the game's inspect window
    /// (the stock draw's □ and the PC page's click on a cut-off description).
    pub(crate) fn open_whole(&mut self, vui: &Vui, r: &mut dyn Raster) {
        self.inspect.set(1, -1, &self.whole);
        self.inspect.visible = true;
        self.inspect.focus(vui, r);
        self.x44 = false;
    }
}

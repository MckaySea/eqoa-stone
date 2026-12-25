//! The Stone UI: what it adds to `spellbook.rs`, kept out of the official file.

use super::*;

/// An ability's name and its figures, a line each (`AddScope`, `AddEquipReq`,
/// `AddRecords`).
pub(crate) fn stats_text(vui: &Vui, a: &Ability) -> String {
    let word = |id: i32| vui.words.get(id, vui.language).to_string();
    let mut s = format!("{}\n", a.name);
    // AddScope
    let scope = TARGET_WORDS.iter().rev().find(|t| t.1 == a.scope).map_or_else(|| a.scope.to_string(), |t| word(t.0));
    s += &format!("{}: {scope} ", word(465));
    s += &format!("{}: {} ", word(463), a.cast_time);
    s += "\n";
    s += &format!("{}: {} ", word(464), a.cooldown);
    s += &format!("{}: {} ", word(466), a.power_cost);
    s += "\n";
    // AddEquipReq
    s += &format!("{}: ", word(467));
    if a.equip_req == 0 {
        s += &format!("{} ", word(302));
    } else if a.equip_req & 0xFF == 255 {
        s += &format!("{} ", word(471));
    } else {
        for i in 0..8 {
            if (a.equip_req >> i) & 1 != 0
                && let Some(w) = WEAPON_WORDS.iter().rev().find(|w| w.1 == i)
            {
                s += &format!("{} ", word(w.0));
            }
        }
    }
    s += "\n";
    s += &format!("{}: {} ", word(503), a.level);
    s += &format!("{}: {:.1}", word(457), a.range);
    s += "\n";
    // AddRecords
    if !a.parts.is_empty() {
        s += &format!("{}: ", word(468));
        s += &a.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
    }
    s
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

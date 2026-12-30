//! The Stone UI: what it adds to `hudmenu.rs`, kept out of the official file.

use super::*;

/// Not a bar: the windows' own keys (`binds`' win_slot rows, `play::SHORTCUTS`).
pub const WINDOWS_BAR: usize = 20;

/// The ground of a slot's name over the bars, `half` as wide as its text either
/// side of (`x`, `y`), in the modern PC skin.
pub(super) fn tip(r: &mut dyn Raster, half: i32, x: i32, y: i32) {
    let h = r.point_size();
    r.skin(vi::ui::Skin::Tip, [x - half - 7, y - h / 2], [2 * half + 14, h], 1.0);
}

/// How long a slot come ready is lit.
pub(super) const READY_MS: i64 = 520;

impl Cooldowns {
    /// The abilities still locked out.
    pub fn locked(&self) -> Vec<i64> {
        self.on.iter().filter(|&(_, &(at, total))| total - (self.now - at) > 0).map(|(&id, _)| id).collect()
    }
}

impl HudMenus {
    /// The abilities whose lockout ended since the last frame noted, for their
    /// slots' flash (Spell Slot Cues).
    pub(super) fn came_ready(&mut self) {
        let now = self.cooldowns.now;
        self.ready.retain(|_, &mut t| (0..READY_MS).contains(&(now - t)));
        let locked: Vec<i64> = self.cooldowns.locked();
        if crate::settings::client().spell_cues {
            for id in self.was_locked.iter().filter(|id| !locked.contains(id)) {
                self.ready.insert(*id, now);
            }
        }
        self.was_locked = locked;
    }

    /// The item quick slot at frame point `p` (the bars' own place): the game's
    /// four from 0, the second bar's after them.
    pub fn item_slot_at(&self, p: [f32; 2]) -> Option<i32> {
        match self.utility_at(p)? {
            (ITEMS, n) => Some(n),
            (SECOND_ITEMS, n) => Some(crate::itemquickbar::SLOTS as i32 + n),
            _ => None,
        }
    }

    /// The weapon set at frame point `p` (the Equipment Switch's own place); the one
    /// after them is bare hands.
    pub fn set_at(&self, p: [f32; 2]) -> Option<usize> {
        let (x, y) = (p[0] as i32, p[1] as i32);
        let (_, n, _) = self.equipment_hits.iter().find(|(_, _, c)| (c[0]..c[2]).contains(&x) && (c[1]..c[3]).contains(&y))?;
        usize::try_from(*n).ok()
    }
}

//! The Stone UI: what it adds to `spellgems.rs`, kept out of the official file.

use super::*;

impl Play {
    /// The slot under the mouse that has an ability to say something of
    /// (`floats/bartip.rs`), pressed or not; none while a gem is carried.
    pub(in super::super) fn bar_ability(&self, size: (u32, u32)) -> Option<i64> {
        if !self.spell_gems_active() || self.touched || self.carried_gem().is_some() || self.macro_gems.held.is_some() {
            return None;
        }
        let slot = self.pc_gem_at(self.pc_gems.cursor?, size)?;
        self.gem_in_slot(slot).map(|_| slot)
    }

    /// The mouse's button is down on the bars.
    pub(in super::super) fn bar_pressed(&self) -> bool {
        self.pc_gems.left.is_some()
    }

    /// An ability on a bar already, dragged out of the abilities' window
    /// (`floats`) onto `slot`: as its gem picked up and put there would be, and what
    /// was there onto the slot it left.
    pub(in super::super) fn move_gem_to(&mut self, id: i64, slot: i64) {
        let Some(from) = self.abilities.get(&id).filter(|a| a.valid != 0).map(|a| a.slot) else { return };
        if self.pc_gems.change.is_some() || self.pc_gems.carried.is_some() || from == slot {
            return;
        }
        self.pc_gems.carried = Some(Carried::new(id, from));
        self.pc_gems.swap = Some(from);
        self.finish_gem(Some(slot));
    }
}

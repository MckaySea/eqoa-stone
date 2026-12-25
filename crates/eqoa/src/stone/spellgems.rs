//! The Stone UI: what it adds to `spellgems.rs`, kept out of the official file.

use super::*;

impl Play {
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

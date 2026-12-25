//! The Stone UI: what it adds to `autoplay.rs`, kept out of the official file.

use super::*;

impl Play {
    /// The effects on the game's own strip (channel 0x43).
    pub(super) fn strip_names(&self) -> Vec<String> {
        (0..self.effects.count.clamp(0, 8) as usize).map(|i| String::from_utf16_lossy(&self.effects.name[i])).collect()
    }

    /// The player's offence and defence modifiers (`extras::mods`): the masteries',
    /// and those of what is on the player, by its words in the player's own book, else
    /// in EQOA-Data's.
    pub(in super::super) fn combat_mods(&self) -> crate::extras::mods::Mods {
        let set = self.session.buffs_on().then(|| self.session.buffs_left(self.session.now()));
        let words = |name: &str| {
            let mine = self.abilities.values().filter(|a| a.name.eq_ignore_ascii_case(name)).map(|a| crate::extras::mods::said(&a.desc)).find(|m| *m != [0; 2]);
            mine.or_else(|| crate::extras::database::get().spells.iter().filter(|s| s.name.eq_ignore_ascii_case(name)).map(|s| crate::extras::mods::said(s.desc)).find(|m| *m != [0; 2])).unwrap_or_default()
        };
        let on = effect_names(self.strip_names(), set.as_deref());
        crate::extras::mods::Mods::new(&self.cm.m.stats, on.into_iter().map(|n| { let m = words(&n); (n, m) }))
    }
}

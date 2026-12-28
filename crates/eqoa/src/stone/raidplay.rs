//! The Stone UI: what it adds to `raidplay.rs`, kept out of the official file. The loot
//! rolls and the ready check in the skin on the PC interface, and an item's own card
//! beside the roll the mouse is on.

use super::*;
use crate::floats::Tip;
use crate::floats::loot::{Keep, about, keep};
use crate::hudlayout::{Beyond, Piece, frame_point, local_point};
use crate::inventory::{can_use, item_icon, pack_cap};
use crate::rollwnd::Said;
use crate::skin::paint::GOLD;
use crate::ui::UiRaster;
use net::dump::NetItem;

impl Play {
    /// The mouse in the prompts' own points, with nothing over them.
    fn on_prompts(&self) -> Option<[f32; 2]> {
        let f = self.extras.pointer?;
        let free = !self.floats.covers(f) && !self.links.covers(f) && !self.extras_over() && self.floats.carry.is_none() && self.floats.hold.is_none() && !self.hud_moving();
        free.then(|| local_point(Piece::RaidPrompts, f, Beyond::of(self.hud_size)))
    }

    /// `run_rolls` in the skin. False where the game's own strips are drawn.
    pub(in crate::play) fn draw_rolls(&mut self, r: &mut UiRaster) -> bool {
        if !crate::settings::pc_mode() || crate::skin::paint::fonts(r).is_none() {
            self.raid.rolls.plain();
            self.raid.ready.plain();
            return false;
        }
        let now = self.session.now() as i64;
        self.raid.rolls.expire(now);
        self.raid.ready.expire(now);
        self.raid.rolls.skip = self.raid.ready.is_open() as usize;
        let p = self.on_prompts();
        if matches!(self.mode, 0 | 33 | 38) && self.raid.ready.is_open() {
            self.raid.ready.draw_card(r, now, p);
        }
        if self.rolls_shown() {
            let mut rolls = std::mem::take(&mut self.raid.rolls);
            rolls.draw_cards(r, now, p, &Said { icon: &|i| item_icon(i, net::session::EXPANSION_FLAGS), word: &|i| self.roll_word(i) });
            self.raid.rolls = rolls;
        }
        true
    }

    /// What a roll's item is, or what would keep the player from it.
    fn roll_word(&self, it: &NetItem) -> (String, bool) {
        let pl = &self.dump.player;
        match keep(&self.dump.inventory, pack_cap(), it) {
            Keep::Have => ("You already have one".into(), true),
            Keep::Stack => ("Your stack is full".into(), true),
            Keep::Full => ("No room in your bags".into(), true),
            Keep::Free => (about(it), it.item.wear_slot >= 0 && (it.item.level_req > pl.level || !can_use(it, pl.class, pl.race, pl.level))),
        }
    }

    /// The card of the item whose roll the mouse or the keys are on.
    pub(in crate::play) fn draw_roll_tip(&mut self, vui: &vi::ui::Vui, r: &mut UiRaster) {
        if !crate::settings::pc_mode() || !self.rolls_shown() || self.search.open || self.map.open || crate::hideui::hidden() {
            return;
        }
        let Some((it, at)) = self.raid.rolls.told(self.on_prompts()) else { return };
        // (it is on nobody yet)
        let it = NetItem { equip_slot: -1, ..it.clone() };
        let b = Beyond::of(self.hud_size);
        let [a, z] = [[at[0], at[1]], [at[2], at[3]]].map(|p| frame_point(Piece::RaidPrompts, p.map(|v| v as f32), b));
        let t = Tip { icon: item_icon(&it, net::session::EXPANSION_FLAGS), title: it.item.name.clone(), ink: GOLD, lines: self.lines_of(vui, &it), foot: "" };
        crate::play::floatsplay::tip_beside(r, &t, [a[0], a[1], z[0], z[1]], b.screen());
    }
}

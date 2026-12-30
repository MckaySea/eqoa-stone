//! `Play`'s half of Prepare (`floats::prepare`): the weapon put on where it is not, then
//! the set asked for (0x0021), as the full page's Prepare does. The server makes a set of
//! what is in the hands, so it is asked once the weapon is in them.

use super::Play;
use crate::floats::prepare::{Do, Making, Prepare};
use crate::gear::{SETS, preparable};
use crate::itemmenu::ItemOut;
use crate::sound::Cue;
use web_time::{Duration, Instant};

const RED: [f32; 4] = [1.0, 0.25, 0.25, 1.0];
/// A weapon not in hand by then is not going to be; a set not answered by then is as it was.
const WAIT: Duration = Duration::from_millis(3500);

impl Play {
    /// Whether the item menu offers it for the item there.
    pub(super) fn may_prepare(&self, i: usize) -> bool {
        self.gear.on && self.dump.inventory.items.get(i).is_some_and(|it| preparable(it.item.wear_slot) && (it.equip_slot != -1 || self.may_use(i)))
    }

    fn prepare_no(&mut self, s: String) {
        self.add_chat(s, RED);
        self.cues.push(Cue::Ui(9));
    }

    /// Which slot, and what it is called.
    pub(super) fn ask_prepare(&mut self, i: usize, slot: Option<usize>) {
        if !self.may_prepare(i) {
            return;
        }
        let it = &self.dump.inventory.items[i];
        let q = Prepare::new(it, crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS), &self.gear, slot);
        self.floats.type_in(None);
        (self.floats.menu, self.floats.picker) = (None, None);
        self.floats.prepare = Some(q);
        self.cues.push(Cue::Ui(13));
    }

    /// The item there let go of at frame point `f`: true on the Equipment Switch.
    pub(super) fn dropped_on_sets(&mut self, i: usize, f: [f32; 2], size: (u32, u32)) -> bool {
        use crate::hudlayout::{Beyond, Piece, local_point};
        let Some(k) = self.hud_menus.set_at(local_point(Piece::EquipmentBar, f, Beyond::of(size))) else { return false };
        let Some(it) = self.dump.inventory.items.get(i) else { return true };
        let name = it.item.name.clone();
        if k >= SETS {
            self.prepare_no("That one is for bare hands.".into());
        } else if !preparable(it.item.wear_slot) {
            self.prepare_no(format!("{name} does not go in that slot."));
        } else if !self.may_prepare(i) {
            self.prepare_no(format!("You cannot wear {name}."));
        } else {
            self.ask_prepare(i, Some(k));
        }
        true
    }

    pub(super) fn prepare_act(&mut self, d: Do) {
        let Some(q) = self.floats.prepare.as_mut() else { return };
        match d {
            Do::Slot(k) => {
                q.choose(k, &self.gear);
                self.cues.push(Cue::Ui(11));
            }
            Do::Yes => self.prepare_done(true),
            Do::No => self.prepare_done(false),
        }
    }

    pub(super) fn prepare_wheel(&mut self, lines: f32) -> bool {
        let Some(q) = self.floats.prepare.as_mut() else { return false };
        q.turn(if lines > 0.0 { -1 } else { 1 }, &self.gear);
        true
    }

    /// A key while it is asked: it has the keyboard.
    pub(crate) fn prepare_key(&mut self, k: &crate::extras::field::Typed) -> bool {
        let Some(q) = self.floats.prepare.as_mut() else { return false };
        if let Some(yes) = q.key(k, &self.gear) {
            self.prepare_done(yes);
        }
        true
    }

    fn prepare_done(&mut self, yes: bool) {
        let Some(q) = self.floats.prepare.take() else { return };
        if !yes {
            return self.cues.push(Cue::Ui(8));
        }
        let Some(name) = q.called() else {
            self.floats.prepare = Some(q);
            return self.cues.push(Cue::Ui(9));
        };
        let Some(i) = self.item_by_id(q.item) else { return };
        self.cues.push(Cue::Ui(13));
        if self.dump.inventory.items[i].equip_slot == -1 {
            self.item_outs(vec![ItemOut::UseItem(i as i32, 0)]);
        }
        self.floats.making = Some(Making { item: q.item, slot: q.slot, name, since: Instant::now(), was: None });
        self.step_prepare();
    }

    /// Each frame: the set asked for once the weapon is in hand, and what came of it said.
    pub(super) fn step_prepare(&mut self) {
        if self.floats.prepare.as_ref().is_some_and(|q| !self.floats_live() || self.item_by_id(q.item).is_none()) {
            self.floats.prepare = None;
        }
        let Some(m) = self.floats.making.clone() else { return };
        let late = m.since.elapsed() > WAIT;
        let Some(was) = m.was else {
            let Some(it) = self.item_by_id(m.item).map(|i| &self.dump.inventory.items[i]) else {
                self.floats.making = None;
                return;
            };
            if it.equip_slot != -1 {
                let was = self.gear.sets[m.slot].clone();
                self.item_outs(vec![ItemOut::GearSet(m.slot as i32, m.name.clone())]);
                self.floats.making = Some(Making { since: Instant::now(), was: Some(was), ..m });
            } else if late {
                let s = format!("{} is not in your hands, so it was not prepared.", it.item.name);
                self.floats.making = None;
                self.prepare_no(s);
            }
            return;
        };
        let now = &self.gear.sets[m.slot];
        if *now == was && !late {
            return;
        }
        let made = now.main != -1 && now.name.trim() == m.name;
        self.floats.making = None;
        if made {
            self.add_chat(format!("{} is ready in slot {} of the Equipment Switch.", m.name, m.slot + 1), [1.0; 4]);
        } else {
            self.prepare_no(format!("{} could not be prepared.", m.name));
        }
    }
}

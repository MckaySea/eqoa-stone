//! `Play`'s half of the loot window (`floats::loot`): a corpse opened, taken from,
//! left. What goes to the server is what the full page sends.

use super::Play;
use crate::floats::loot::{Do, Keep, keep};
use crate::floats::{Answer, Ask, Win};
use crate::loot::LootOut;
use crate::sound::Cue;

const RED: [f32; 4] = [1.0, 0.25, 0.25, 1.0];
/// Taking all at once waits this long in a raid: whose corpse it is to share out comes
/// just after what is on it.
const BEAT: i64 = 300;
/// A corpse taken from in one go shows its window only if something is left on it, or
/// nothing is heard for so long.
const HUSH: i64 = 1_200;

impl Play {
    /// The corpse `id` is about to be asked for: any other left first. False where it
    /// is the one already open.
    pub(super) fn before_loot(&mut self, id: u32) -> bool {
        if self.floats.loot.on {
            if self.floats.loot.who == Some(id) && self.floats.is_open(Win::Loot) {
                self.floats.raise(Win::Loot);
                // the same press again: all of it (a master looter's is shared out)
                if !self.npcw.loot.ml.on() {
                    self.loot_act(Do::All);
                }
                return false;
            }
            self.leave_loot();
        }
        self.floats.loot.asked = id;
        self.floats.loot.want = self.shift && self.floats_on();
        true
    }

    /// A corpse has come (0x0018), play going on: its window up at the mouse.
    pub(super) fn adopt_loot(&mut self) {
        self.npcw.loot_open = false;
        let now = self.session.now() as i64;
        let n = self.npcw.corpse.as_ref().map_or(0, |c| c.items.len());
        let id = self.floats.loot.asked;
        // the same one sent again (what a master looter gave away): where it is
        if self.floats.loot.on && self.floats.loot.who == Some(id) {
            self.floats.loot.all = None;
            return;
        }
        let (who, name) = self.talking_to(Some(id));
        let at = crate::settings::client().loot_at_mouse.then(|| self.floats.pointer.or(self.extras.pointer)).flatten();
        let here = self.floats.here;
        let l = &mut self.floats.loot;
        (l.who, l.name, l.from) = (who, name, here);
        l.open(n, at, now);
        if l.want {
            // all of it, no window unless something stays
            self.floats.close(Win::Loot);
        } else {
            self.cues.push(Cue::Ui(13));
        }
    }

    /// Before each frame: what was answered, what is left, whether the player still
    /// stands by it.
    pub(super) fn step_loot(&mut self) {
        if !self.floats.loot.on {
            return;
        }
        let now = self.session.now() as i64;
        let Some(corpse) = self.npcw.corpse.as_ref() else { return self.loot_gone() };
        self.floats.loot.settle(corpse, now);
        let (empty, had, since) = (corpse.items.is_empty(), self.floats.loot.had, self.floats.loot.since);
        if empty {
            if !had {
                self.add_chat("There is nothing on it.".to_string(), [1.0; 4]);
            }
            return self.leave_loot();
        }
        if self.walked_away(self.floats.loot.who, self.floats.loot.from) {
            return self.leave_loot();
        }
        if self.floats.loot.want {
            if self.npcw.loot.ml.on() {
                // whose it is to share out: nothing taken unasked
                self.floats.loot.want = false;
            } else if self.floats.loot.all.is_none() && now - since >= if self.group.raid.is_empty() { 0 } else { BEAT } && now - since < HUSH {
                self.floats.loot.all = Some(now);
                self.loot_do(LootOut::All);
            }
            if now - since >= HUSH || !self.floats.loot.want {
                self.floats.loot.want = false;
                self.floats.loot.all = None;
                self.floats.raise(Win::Loot);
            }
        }
    }

    /// The corpse left: the server told, its window away.
    pub(super) fn leave_loot(&mut self) {
        if self.npcw.corpse.is_some() {
            self.session.send_opcode(0x0016);
        }
        self.loot_gone();
    }

    /// Its window away, the server knowing already.
    pub(super) fn loot_gone(&mut self) {
        (self.floats.loot.on, self.floats.loot.want, self.floats.loot.who) = (false, false, None);
        self.npcw.loot_done();
        self.floats.close(Win::Loot);
    }

    pub(super) fn loot_act(&mut self, d: Do) {
        let now = self.session.now() as i64;
        let Some(corpse) = self.npcw.corpse.as_ref() else { return };
        let master = self.npcw.loot.ml.on();
        match d {
            Do::Take(key) => {
                let Some(it) = corpse.items.iter().find(|i| i.inv_index == key) else { return };
                if self.floats.loot.waiting(key) {
                    return;
                }
                // a master looter picks it first, and takes it with a second click
                if master && self.floats.loot.picked != Some(key) {
                    self.floats.loot.picked = Some(key);
                    return self.cues.push(Cue::Ui(11));
                }
                let (name, n) = (it.item.name.clone(), it.quantity as i32);
                let why = match keep(&self.dump.inventory, crate::inventory::pack_cap(), it) {
                    Keep::Free => None,
                    Keep::Full => Some(format!("Your bags have no room for {name}.")),
                    Keep::Have => Some(format!("You can only carry one {name}.")),
                    Keep::Stack => Some(format!("Your stack of {name} is full.")),
                };
                if let Some(why) = why {
                    self.add_chat(why, RED);
                    return self.cues.push(Cue::Ui(9));
                }
                self.floats.loot.taking.push((key, now));
                // the keys go on to the next
                if self.floats.loot.picked == Some(key) {
                    self.floats.loot.picked = None;
                }
                self.cues.push(Cue::Ui(13));
                self.loot_do(LootOut::One(key as i32, n));
            }
            Do::All => {
                if self.floats.loot.all.is_some() || corpse.items.is_empty() {
                    return;
                }
                self.floats.loot.all = Some(now);
                self.cues.push(Cue::Ui(13));
                self.loot_do(LootOut::All);
            }
            Do::Give(id) => {
                let Some(it) = self.floats.loot.picked.and_then(|k| corpse.items.iter().find(|i| i.inv_index == k)) else { return };
                let Some((_, who)) = self.npcw.loot.ml.members().iter().find(|m| m.0 == id) else { return };
                let words = format!("Give {} to {who}?", it.item.name);
                self.floats.ask = Some(Ask { words, answers: vec![("Give It".into(), Answer::Assign(it.inv_index, id)), ("Never Mind".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(15));
            }
            Do::Abandon => {
                let words = "Let anyone loot this corpse? You will no longer be the one who shares it out.".to_string();
                self.floats.ask = Some(Ask { words, answers: vec![("Abandon It".into(), Answer::AbandonLoot), ("Never Mind".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(15));
            }
        }
    }

    /// A key while the window is up: E takes all, or the one the arrows are on.
    pub(super) fn loot_key(&mut self, name: &str) -> bool {
        if !self.floats.is_open(Win::Loot) {
            return false;
        }
        match name {
            "e" => match self.floats.loot.picked {
                Some(k) => self.loot_act(Do::Take(k)),
                None => self.loot_act(Do::All),
            },
            // (they may be what walks the player: only over it, or it clicked last)
            "up" | "down" if self.floats.keyed == Some(Win::Loot) || self.floats.pointer.and_then(|p| self.floats.at(p)) == Some(Win::Loot) => {
                if let Some(c) = &self.npcw.corpse {
                    self.floats.loot.step(c, if name == "up" { -1 } else { 1 });
                    self.cues.push(Cue::Ui(11));
                }
            }
            _ => return false,
        }
        true
    }
}

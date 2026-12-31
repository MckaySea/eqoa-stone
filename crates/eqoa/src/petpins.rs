//! Pinned pets: other players' pets kept as cards under the group's, for whoever heals
//! them. No server says whose a pet is, so the player picks them: with one targeted, the
//! button under the group's cards or `/pinpet` pins it; a right click on its card, or the
//! button or the words again, lets it go.
//!
//! A card is a group member's (`hud::MemberState`), so a click targets the pet (or makes
//! it the ally, `allyplay`), and heals and mouseover treat it as one of the player's side
//! (`own_side`). All it shows is what the server sends of any creature in view.
//!
//! A pet out of view has no health to show and comes back with another id: it is found
//! again by its name, unless more of that name are there than were lost.

use super::Play;
use crate::hud::MemberState;
use web_time::{Duration, Instant};

/// The most pinned: a full group's pets, and a charmed or a merc's one each.
pub const MOST: usize = 6;
/// How long one out of view is kept.
const KEEP: Duration = Duration::from_secs(600);
const WORDS: [f32; 4] = [0.55, 0.90, 0.60, 1.0];
/// What stands for the id of one out of view, on its card: no entity's.
const AWAY: u32 = 0xFFFF_FF00;

#[derive(Clone, Debug, PartialEq)]
struct Pin {
    id: u32,
    name: String,
    /// since when it has not been seen
    lost: Option<Instant>,
}

#[derive(Default)]
pub struct Pins {
    list: Vec<Pin>,
    told: bool,
}

/// Which of `there` (id and name, nearest first) the lost ones are, by name: none of a
/// name with more there than lost, for one of them is a stranger's.
fn found(lost: &[&str], there: &[(u32, String)]) -> Vec<Option<u32>> {
    let mut used = Vec::new();
    lost.iter()
        .map(|name| {
            let same: Vec<u32> = there.iter().filter(|(_, n)| n == name).map(|(id, _)| *id).collect();
            if same.len() > lost.iter().filter(|n| *n == name).count() {
                return None;
            }
            let id = same.into_iter().find(|id| !used.contains(id))?;
            used.push(id);
            Some(id)
        })
        .collect()
}

impl Play {
    /// The name of creature `id` where it may be pinned: a living pet in view, not the
    /// player's own (it has its bar) nor one with a card already (a merc in the group).
    fn pinnable(&self, id: u32) -> Option<String> {
        if matches!(id, 0 | u32::MAX) || id == self.pet_id || self.group_member(id) || self.is_dueling(id) {
            return None;
        }
        let e = self.entities.slots.iter().flatten().find(|e| e.id == id)?;
        let c = e.creature.as_ref().filter(|c| c.p256 == 3)?;
        // a merc's plate says pet too
        let merc = self.session.mercs.as_ref().is_some_and(|m| m.owner(&c.name).is_some());
        let name = c.name.trim_end_matches('\0').trim();
        (!merc && e.p18 & 2 == 0 && e.p19 != 0 && !name.is_empty()).then(|| name.to_string())
    }

    pub(super) fn pinned(&self, id: u32) -> bool {
        self.pins.list.iter().any(|p| p.id == id && p.lost.is_none())
    }

    /// Those in view, in their order: what the group's target key goes on to.
    pub(super) fn pins_in_view(&self) -> Vec<u32> {
        self.pins.list.iter().filter(|p| p.lost.is_none()).map(|p| p.id).collect()
    }

    /// The target pinned, or let go of when it is.
    pub(super) fn pin_target(&mut self) {
        let id = self.target;
        if let Some(k) = self.pins.list.iter().position(|p| p.id == id && p.lost.is_none()) {
            self.unpin(k);
            return;
        }
        let line = match self.pinnable(id) {
            None if id == self.pet_id && id != u32::MAX => "Your own pet has its bar already.".to_string(),
            None => "Target another player's pet first, then pin it.".to_string(),
            Some(_) if self.pins.list.len() >= MOST => format!("{MOST} pets are pinned already. Right-click one's card to let it go."),
            Some(name) => {
                let line = if std::mem::replace(&mut self.pins.told, true) {
                    format!("Pinned: {name}.")
                } else {
                    format!("Pinned: {name}. Click its card to target it, right-click it to unpin it.")
                };
                self.pins.list.push(Pin { id, name, lost: None });
                line
            }
        };
        self.add_chat(line, WORDS);
    }

    fn unpin(&mut self, k: usize) {
        let p = self.pins.list.remove(k);
        self.add_chat(format!("Unpinned: {}.", p.name), WORDS);
    }

    /// A right click on the card of `id`: true when it was a pin's.
    pub(super) fn unpin_card(&mut self, id: u32) -> bool {
        let k = self.pins.list.iter().enumerate().position(|(k, p)| if p.lost.is_some() { id == AWAY + k as u32 } else { id == p.id });
        if let Some(k) = k {
            self.unpin(k);
        }
        k.is_some()
    }

    /// `/pinpet`: the target; `/pinpet clear`: all of them let go.
    pub(super) fn pinpet_command(&mut self, arg: &str) {
        match arg.trim() {
            "clear" => {
                self.pins.list.clear();
                self.add_chat("No pets are pinned now.".into(), WORDS);
            }
            _ => self.pin_target(),
        }
    }

    /// Each frame: those out of view looked for, and let go of after a while.
    pub(super) fn step_pins(&mut self) {
        if self.pins.list.is_empty() {
            return;
        }
        let now = Instant::now();
        let mut list = std::mem::take(&mut self.pins.list);
        for p in &mut list {
            let here = self.entities.slots.iter().flatten().any(|e| e.id == p.id && e.creature.as_ref().is_some_and(|c| c.p256 == 3 && c.name.trim_end_matches('\0').trim() == p.name));
            if p.lost.is_none() && !here {
                p.lost = Some(now);
            }
        }
        if list.iter().any(|p| p.lost.is_some()) {
            let me = self.self_id32();
            let at = self.entities.slots.iter().flatten().find(|e| Some(e.id) == me).map_or([0.0; 3], |e| e.actor_pos);
            let mut there: Vec<(f32, u32, String)> = self.entities.slots.iter().flatten()
                .filter(|e| !list.iter().any(|p| p.lost.is_none() && p.id == e.id))
                .filter_map(|e| Some(((0..3).map(|i| (e.actor_pos[i] - at[i]).powi(2)).sum(), e.id, self.pinnable(e.id)?)))
                .collect();
            there.sort_by(|a, b| a.0.total_cmp(&b.0));
            let there: Vec<(u32, String)> = there.into_iter().map(|(_, id, n)| (id, n)).collect();
            let names: Vec<&str> = list.iter().filter(|p| p.lost.is_some()).map(|p| p.name.as_str()).collect();
            let ids = found(&names, &there);
            for (p, id) in list.iter_mut().filter(|p| p.lost.is_some()).zip(ids) {
                if let Some(id) = id {
                    (p.id, p.lost) = (id, None);
                }
            }
        }
        list.retain(|p| p.lost.is_none_or(|t| now.duration_since(t) < KEEP));
        self.pins.list = list;
    }

    /// Their cards, for under the group's.
    pub(super) fn pin_cards(&self) -> Vec<MemberState> {
        self.pins.list.iter().enumerate().map(|(k, p)| {
            let e = self.entities.slots.iter().flatten().find(|e| e.id == p.id && p.lost.is_none());
            MemberState {
                id: if e.is_some() { p.id } else { AWAY + k as u32 },
                name: p.name.clone(),
                is_target: e.is_some() && p.id == self.target,
                hp: e.map(|e| { let f = e.creature.as_ref().map_or(0, |c| c.flags262); (e.p19, f & 4 != 0, f & 8 != 0) }),
                power: e.and_then(|_| self.session.power_of(p.id)),
                pin: true,
                ..Default::default()
            }
        }).collect()
    }

    /// What the button under the cards would pin.
    pub(super) fn pin_offer(&self) -> Option<String> {
        (self.pins.list.len() < MOST && !self.pinned(self.target)).then(|| self.pinnable(self.target)).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::autoplay::tests::creature;

    const ME: u32 = 0x100;

    fn play(me: u32) -> Play {
        let mut p = super::super::liveplay::tests::play();
        p.session.self_id = Some(me as u64);
        p.entities.slots[0] = Some(creature(me, 2, [0.0; 3]));
        p
    }

    fn pet(id: u32, name: &str, x: f32) -> Option<net::entity::Entity> {
        let mut e = creature(id, 3, [x, 0.0, 0.0]);
        e.p19 = 200;
        e.creature.as_mut().unwrap().name = name.into();
        Some(e)
    }

    fn cards(p: &Play) -> Vec<(u32, Option<u8>, bool)> {
        p.pin_cards().iter().map(|c| (c.id, c.hp.map(|h| h.0), c.is_target)).collect()
    }

    /// Pinned by the target, shown with its health, let go by the target again or its card.
    #[test]
    fn a_pet_is_pinned_and_let_go() {
        let mut p = play(ME);
        p.entities.slots[1] = pet(0x200, "Ghilan Noble", 5.0);
        p.entities.slots[2] = pet(0x201, "Ghilan Noble", 9.0);
        p.entities.slots[3] = Some(creature(0x300, 0, [3.0; 3]));
        p.entities.slots[4] = pet(0x400, "Mine", 1.0);
        p.pet_id = 0x400;
        for id in [0x300, 0x400, ME, u32::MAX] {
            p.target = id;
            assert_eq!(p.pin_offer(), None, "{id:x}");
            p.pin_target();
        }
        assert!(cards(&p).is_empty());
        p.target = 0x201;
        assert_eq!(p.pin_offer().as_deref(), Some("Ghilan Noble"));
        p.pinpet_command("");
        assert_eq!((cards(&p), p.pin_offer()), (vec![(0x201, Some(200), true)], None));
        assert!(p.pinned(0x201) && !p.pinned(0x200));
        p.target = 0x200;
        p.pin_target();
        p.entities.slots[1].as_mut().unwrap().p19 = 40;
        p.step_pins();
        assert_eq!(cards(&p), [(0x201, Some(200), false), (0x200, Some(40), true)]);
        p.pin_target();
        assert!(!p.unpin_card(0x200) && p.unpin_card(0x201));
        assert!(cards(&p).is_empty());
    }

    /// From one pinned pet's card to another's the target goes, so the heal does; with an
    /// enemy targeted the enemy stays, and the pet is the ally.
    #[test]
    fn a_card_clicked_has_the_heal() {
        crate::settings::testing::reset(true);
        crate::settings::set_client(crate::settings::ClientOptions { pc_mode: true, ..crate::settings::client() }.stone_with(|s| s.ally_target = true));
        let mut p = play(ME);
        p.entities.slots[1] = pet(0x200, "Efreeti Lord", 5.0);
        p.entities.slots[2] = pet(0x201, "Storm of Blades", 9.0);
        let mut foe = creature(0x300, 0, [3.0; 3]);
        foe.p19 = 200;
        p.entities.slots[3] = Some(foe);
        for id in [0x200, 0x201] {
            p.target = id;
            p.pin_target();
        }
        for id in [0x200, 0x201, 0x200] {
            if !p.pick_ally(id) {
                p.target_id(id);
            }
            assert_eq!((p.target, p.ally_id()), (id, None));
        }
        p.target_id(0x300);
        assert!(p.pick_ally(0x201));
        assert_eq!((p.target, p.ally_id()), (0x300, Some(0x201)));
        crate::settings::testing::reset(false);
    }

    /// Out of view it keeps its card without a health, and is found by its name with its
    /// new id; not when a stranger's of the same name makes it a guess.
    #[test]
    fn one_out_of_view_is_found_again() {
        let mut p = play(ME);
        p.entities.slots[1] = pet(0x200, "Swarming Death", 5.0);
        p.target = 0x200;
        p.pin_target();
        p.entities.slots[1] = None;
        p.step_pins();
        assert_eq!(cards(&p), [(AWAY, None, false)]);
        assert!(!p.pinned(0x200) && p.pins_in_view().is_empty());
        p.entities.slots[1] = pet(0x210, "Swarming Death", 5.0);
        p.entities.slots[2] = pet(0x211, "Swarming Death", 2.0);
        p.step_pins();
        assert_eq!(cards(&p), [(AWAY, None, false)], "either could be it");
        p.entities.slots[2] = None;
        p.step_pins();
        assert_eq!(cards(&p), [(0x210, Some(200), false)]);
        // its id another creature's now
        p.entities.slots[1] = Some(creature(0x210, 0, [5.0; 3]));
        p.step_pins();
        assert!(!p.pinned(0x210));
        assert!(p.unpin_card(AWAY));
    }

    #[test]
    fn two_of_a_name_are_both_found() {
        let there = [(1, "A".to_string()), (2, "A".to_string()), (3, "B".to_string())];
        assert_eq!(found(&["A", "A", "C"], &there), [Some(1), Some(2), None]);
        assert_eq!(found(&["A", "B"], &there), [None, Some(3)]);
    }
}

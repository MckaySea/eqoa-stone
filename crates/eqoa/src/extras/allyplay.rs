//! Ally Target (the PC interface's, Options > Combat > Casting & Targeting): a
//! second target for what helps. With an enemy targeted, a teammate clicked (on
//! their card or in the world), cycled to (`) or picked by a key becomes the ally:
//! heals, buffs, cures and a resurrection go to them, and the enemy stays the
//! target, the auto-attack with it. The same one again lets them go, as the player's
//! own frame or key (Y) and a click on the ally's card do: what helps is the
//! player's own then (`self_cast`). With no enemy targeted a teammate is targeted as
//! ever, and Target on their menu always does.
//!
//! Nothing is pressed for the player and nothing new is sent: 0x0032 names whom an
//! ability is cast at, as it does for Mouseover Casting (`mouseover_target`) and
//! Self Cast (`self_cast`), whose rule for what helps this has.

use super::Play;
use crate::extras::canvas::Canvas;
use crate::skin::paint::{DIM, FRIEND, WHITE};
use crate::skin::shape::Shape;
use crate::sound::Cue;

/// The ally, by id and name (one who goes out of view comes back with another id).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ally {
    pub id: u32,
    name: String,
}

#[derive(Default)]
pub struct Allies {
    pub now: Option<Ally>,
    /// said once what it does
    told: bool,
    /// its card, as drawn (x0 y0 x1 y1)
    card: Option<[f32; 4]>,
    /// where the target's frame was last, for while there is none
    under: Option<[f32; 4]>,
}

impl Play {
    /// Whether `id` is on the player's side: the player, the pet, one of the group
    /// or the raid, one of their mercs.
    fn on_my_side(&self, id: u32) -> bool {
        if matches!(id, 0 | u32::MAX) {
            return false;
        }
        Some(id) == self.self_id32()
            || id == self.pet_id
            || self.group_member(id)
            || self.group.raid.iter().any(|m| m.id == id)
            || self.entities.slots.iter().flatten().any(|e| e.id == id && self.own_side(e))
    }

    /// What `id` is called.
    fn side_name(&self, id: u32) -> Option<String> {
        if Some(id) == self.self_id32() {
            return Some(self.dump.player.name.clone()).filter(|n| !n.is_empty()).or(Some("You".into()));
        }
        let roster = self.group.members[..self.group.count()].iter().find(|m| m.id == id).map(|m| m.name.clone());
        roster
            .or_else(|| self.group.raid.iter().find(|m| m.id == id).map(|m| m.name.clone()))
            .or_else(|| (id == self.pet_id && !self.pet_name.is_empty()).then(|| self.pet_name.clone()))
            .or_else(|| self.entities.slots.iter().flatten().find(|e| e.id == id).and_then(|e| e.creature.as_ref()).map(|c| c.name.trim().to_string()))
            .filter(|n| !n.is_empty())
    }

    /// A teammate picked now is the ally, not the target: the option on, a living
    /// enemy the target.
    fn ally_up(&self) -> bool {
        // (another player's pet is a friend: from one to the next the target goes)
        crate::settings::ally_target() && self.hostile(self.target) && !self.helps_target()
    }

    /// `id` picked: made the ally in place of the target, or let go of when it is
    /// the ally. False where it is to be targeted as ever.
    pub(super) fn pick_ally(&mut self, id: u32) -> bool {
        if !self.ally_up() || !self.on_my_side(id) {
            return false;
        }
        // the player: what helps is the player's own with no ally
        let me = Some(id) == self.self_id32() && crate::settings::self_cast();
        if me || self.allies.now.as_ref().is_some_and(|a| a.id == id) {
            if self.allies.now.take().is_some() {
                self.cues.push(Cue::Ui(8));
            }
            return true;
        }
        let Some(name) = self.side_name(id) else { return false };
        if !std::mem::replace(&mut self.allies.told, true) {
            let key = super::row_key("target_self").map_or_else(String::new, |k| format!(", or press {k},"));
            let line = format!("Your heals and buffs go to {name} now, and your target and attack stay as they are. Click yourself{key} to have them back on you.");
            self.add_chat(line, [0.55, 0.90, 0.60, 1.0]);
        }
        self.allies.now = Some(Ally { id, name });
        self.cues.push(Cue::Ui(11));
        true
    }

    /// The next of `side` after the ally (after the player with none).
    pub(super) fn next_ally(&mut self, side: &[u32]) -> bool {
        if !self.ally_up() || side.is_empty() {
            return false;
        }
        // (nobody picked is the player)
        let from = self.ally_id().or(self.self_id32());
        let at = side.iter().position(|&id| Some(id) == from);
        let next = side[at.map_or(0, |k| (k + 1) % side.len())];
        // the only one there is: kept
        self.ally_id() == Some(next) || self.pick_ally(next)
    }

    /// The target is `id` now, by the player: a teammate targeted is whom the heals
    /// go to, and the ally is done with.
    pub(super) fn targeted(&mut self, id: u32) {
        if self.allies.now.is_some() && self.on_my_side(id) {
            self.allies.now = None;
        }
    }

    /// Whom ability `a` is cast at in place of the target: the ally, for what helps,
    /// unless the target is one to help (`helps_target`).
    pub(super) fn ally_for(&self, a: &net::dump::Ability) -> Option<u32> {
        let ally = self.allies.now.as_ref()?;
        (crate::settings::ally_target() && !self.helps_target() && crate::autocast::for_an_ally(a)).then_some(ally.id)
    }

    /// The ally's id, while one is up: marked on their card and in the world.
    pub fn ally_id(&self) -> Option<u32> {
        self.allies.now.as_ref().map(|a| a.id)
    }

    /// Each frame: one who has another id now (out of view and back) followed by
    /// name, one who has left the side let go.
    pub(super) fn step_ally(&mut self) {
        let Some(a) = self.allies.now.clone() else { return };
        if !crate::settings::ally_target() {
            self.allies.now = None;
            return;
        }
        if self.on_my_side(a.id) {
            return;
        }
        let mut same = self.group.members[..self.group.count()].iter().filter(|m| m.name == a.name && !matches!(m.id, 0 | u32::MAX)).map(|m| m.id);
        self.allies.now = match (same.next(), same.next()) {
            (Some(id), None) => Some(Ally { id, ..a }),
            _ => None,
        };
    }

    /// Their health, of 1.
    fn ally_health(&self, id: u32) -> Option<f32> {
        if Some(id) == self.self_id32() && self.stats.stat[8] > 0 {
            return Some((self.stats.stat[7] as f32 / self.stats.stat[8] as f32).clamp(0.0, 1.0));
        }
        let seen = self.entities.slots.iter().flatten().find(|e| e.id == id).map(|e| e.p19);
        let told = || self.group.members[..self.group.count()].iter().find(|m| m.id == id && m.hp_known != 0).map(|m| m.hp);
        let raid = || self.group.raid.iter().find(|m| m.id == id).map(|m| m.hp);
        seen.or_else(told).or_else(raid).map(|hp| f32::from(hp) / 255.0)
    }

    /// Where the ally is, where that can be told and is not the player's own place.
    pub(super) fn ally_place(&self) -> Option<[f32; 3]> {
        let id = self.ally_id().filter(|&id| Some(id) != self.self_id32())?;
        self.entities.slots.iter().flatten().find(|e| e.id == id).map(|e| e.pos)
    }

    /// The ally's card under the target's: who, and how they are. A click on it lets
    /// them go.
    pub(super) fn draw_ally(&mut self, r: &mut crate::ui::UiRaster) {
        self.allies.card = None;
        use crate::hudlayout::{Piece, drawn};
        // (under the target's own target too, where that bar is under it)
        let (drawn, theirs) = (drawn(Piece::Target), drawn(Piece::TargetOfTarget));
        if drawn.is_some() {
            self.allies.under = drawn;
        }
        let Some(a) = self.allies.now.clone() else { return };
        if !matches!(self.mode, 0 | 33 | 38) || self.search.open || crate::hideui::hidden() || self.is_dead() || self.hud_moving() {
            return;
        }
        let health = self.ally_health(a.id);
        let Some(under) = self.allies.under else { return };
        let Some(mut c) = Canvas::new(r) else { return };
        let [x0, y0, x1, y1] = c.screen();
        let (w, h) = (150.0, 24.0);
        let x = ((under[0] + under[2] - w) / 2.0).clamp(x0 + 2.0, x1 - 2.0 - w);
        // over it where the screen ends under it
        let below = theirs.filter(|t| t[0] < x + w && t[2] > x && t[1] < under[3] + 3.0 + h && t[3] > under[3]).map_or(under[3], |t| t[3]);
        let y = if below + 3.0 + h > y1 - 2.0 { (under[1] - 3.0 - h).max(y0 + 2.0) } else { below + 3.0 };
        c.shape(Shape::Round, [x, y, w, h], 5.0, [0.050, 0.060, 0.088, 0.97]);
        c.shape(Shape::Ring, [x, y, w, h], 5.0, [FRIEND[0], FRIEND[1], FRIEND[2], 0.9]);
        // a healer's cross
        let (cx, cy) = (x + 12.0, y + 9.4);
        c.rect([cx - 1.3, cy - 4.0, 2.6, 8.0], FRIEND);
        c.rect([cx - 4.0, cy - 1.3, 8.0, 2.6], FRIEND);
        let pct = health.map(|f| format!("{}%", (f * 100.0).ceil() as i32));
        let pw = pct.as_deref().map_or(0.0, |s| c.width(0.56, s) + 5.0) + 11.0;
        let name = c.fit(0.66, &a.name, w - 30.0 - pw);
        c.text(x + 20.0, y + 1.6, 0.66, WHITE, &name);
        if let Some(s) = &pct {
            c.right(x + w - 19.0, y + 2.6, 0.56, DIM, s);
        }
        c.right(x + w - 8.0, y + 1.4, 0.66, DIM, "x");
        c.rect([x + 7.0, y + 17.2, w - 14.0, 3.4], [0.0, 0.0, 0.0, 0.75]);
        if let Some(f) = health {
            let ink = if f < 0.35 { [0.90, 0.30, 0.22, 1.0] } else { FRIEND };
            c.rect([x + 7.0, y + 17.2, (w - 14.0) * f, 3.4], ink);
        }
        self.allies.card = Some([x, y, x + w, y + h]);
    }

    /// The ally's card as drawn, for a look (tests).
    #[cfg(test)]
    pub(super) fn ally_card(&self) -> Option<[f32; 4]> {
        self.allies.card
    }

    /// A click at frame point `f` on the ally's card: let go.
    pub(super) fn ally_point(&mut self, f: [f32; 2]) -> bool {
        if !self.allies.card.is_some_and(|c| crate::extras::canvas::inside(c, f)) {
            return false;
        }
        self.allies.now = None;
        self.allies.card = None;
        self.cues.push(Cue::Ui(8));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::liveplay::tests::play;
    use super::*;
    use net::entity::{Creature, Entity, TYPE_CREATURE};

    const ME: u32 = 0x100;
    const FOE: u32 = 0x500;
    const MATE: u32 = 0x300;
    const PET: u32 = 0x400;

    fn someone(id: u32, name: &str, p256: u8) -> Entity {
        Entity { id, kind: TYPE_CREATURE, p19: 128, creature: Some(Creature { name: name.into(), p256, ..Default::default() }), ..Default::default() }
    }

    fn fight() -> Play {
        crate::settings::testing::reset(false);
        crate::settings::set_client(crate::settings::ClientOptions { pc_mode: true, ..crate::settings::client() });
        let mut p = play();
        p.dump.player.name = "Tarin".into();
        p.entities.slots[1] = Some(someone(FOE, "a gnoll", 0));
        p.entities.slots[2] = Some(someone(MATE, "Vaelstor", 2));
        p.entities.slots[3] = Some(someone(PET, "Fang", 3));
        p.pet_id = PET;
        p.group.in_group = true;
        p.group.members = vec![
            crate::group::Member { id: ME, name: "Tarin".into(), ..Default::default() },
            crate::group::Member { id: MATE, name: "Vaelstor".into(), ..Default::default() },
        ];
        p.target_id(FOE);
        p.auto_attack = true;
        p.session.record = Some(Vec::new());
        for (id, name, desc) in [
            (1, "Minor Healing", "Heals the target for 50 hit points"),
            (2, "Fire Bolt", "Target, decrease hitpoints by 40 (fire damage)"),
            (3, "Shield of Thorns", "Damages those who strike the target."),
            (4, "Renew", "Target, Resurrect Player: restore 35% experience debt"),
            (5, "Grasping Roots", "Roots the target for 2 min"),
        ] {
            p.abilities.insert(id, net::dump::Ability { id, slot: id, valid: 1, scope: 1, name: name.into(), desc: desc.into(), ..Default::default() });
        }
        p
    }

    /// Whom the last cast named.
    fn cast(p: &mut Play, id: i64) -> u32 {
        p.session.record = Some(Vec::new());
        p.send_0032(id);
        let sent = p.session.record.take().unwrap();
        let m = &sent.iter().find(|m| m.1.starts_with(&[0x32, 0])).expect("cast").1;
        u32::from_le_bytes(m[7..11].try_into().unwrap())
    }

    /// The enemy stays the target and the attack goes on; what helps is the
    /// teammate's and what harms the enemy's; the same one again lets them go, and
    /// what helps is the player's own again.
    #[test]
    fn a_teammate_is_healed_with_the_enemy_still_the_target() {
        let mut p = fight();
        p.click(Some(MATE), false);
        assert_eq!((p.target, p.auto_attack, p.ally_id()), (FOE, true, Some(MATE)));
        assert!(p.session.record.as_ref().unwrap().is_empty(), "no target sent");
        assert_eq!([1, 2, 3, 4, 5].map(|id| cast(&mut p, id)), [MATE, FOE, MATE, MATE, FOE]);
        assert!(p.auto_attack);
        // the player's own key, then the cycle
        p.select_target(1);
        assert_eq!((p.target, p.auto_attack, p.ally_id()), (FOE, true, None), "the player's own again");
        assert_eq!(cast(&mut p, 1), ME);
        p.select_target(1);
        assert_eq!((p.target, p.auto_attack, p.ally_id()), (FOE, true, None), "and stays so");
        let round = [MATE, PET, ME, MATE].map(|_| {
            assert!(p.next_ally(&[ME, MATE, PET]));
            p.ally_id()
        });
        assert_eq!(round, [Some(MATE), Some(PET), None, Some(MATE)]);
        p.click(Some(MATE), false);
        assert_eq!((p.ally_id(), p.target, p.auto_attack), (None, FOE, true));
        assert_eq!(cast(&mut p, 1), ME, "nobody picked: the player's own");
        crate::settings::testing::reset(false);
    }

    /// With no enemy targeted, with the option off and in the Controller interface
    /// a teammate is targeted as ever; one targeted outright ends the ally.
    #[test]
    fn a_teammate_is_targeted_as_ever_out_of_a_fight() {
        let mut p = fight();
        p.click(Some(MATE), false);
        p.target_id(MATE);
        assert_eq!((p.target, p.ally_id()), (MATE, None));
        p.click(Some(PET), false);
        assert_eq!((p.target, p.ally_id()), (PET, None), "a friend the target: no fight");
        for (pc, on) in [(true, false), (false, true)] {
            let mut p = fight();
            crate::settings::set_client(crate::settings::ClientOptions { pc_mode: pc, ..crate::settings::client() }.stone_with(|s| s.ally_target = on));
            p.click(Some(MATE), false);
            assert_eq!((p.target, p.ally_id()), (MATE, None), "{pc} {on}");
        }
        // a stranger is no ally
        let mut p = fight();
        p.entities.slots[4] = Some(someone(0x600, "Stranger", 2));
        p.click(Some(0x600), false);
        assert_eq!((p.target, p.ally_id()), (0x600, None));
        crate::settings::testing::reset(false);
    }

    /// The enemy dead or another taken, the ally stays; a friend targeted has the
    /// heal; out of view and back with another id they are followed by name; out of
    /// the group they are let go.
    #[test]
    fn an_ally_is_followed_and_let_go() {
        let mut p = fight();
        p.click(Some(MATE), false);
        p.entities.slots[1].as_mut().unwrap().p19 = 0;
        p.step_ally();
        assert_eq!(cast(&mut p, 1), MATE, "the enemy dead");
        p.clear_target();
        assert_eq!(cast(&mut p, 1), MATE, "nobody targeted");
        p.entities.slots[4] = Some(someone(0x501, "a gnoll", 0));
        p.target_id(0x501);
        p.step_ally();
        assert_eq!((cast(&mut p, 1), cast(&mut p, 2)), (MATE, 0x501), "the next enemy");
        p.entities.slots[5] = Some(someone(0x600, "Stranger", 2));
        p.target_id(0x600);
        assert_eq!(cast(&mut p, 1), 0x600, "a friend targeted has it");
        p.target_id(0x501);
        p.entities.slots[2] = None;
        p.group.members[1].id = 0x301;
        p.step_ally();
        assert_eq!(p.ally_id(), Some(0x301));
        p.group.members.pop();
        p.step_ally();
        assert_eq!(p.ally_id(), None);
        crate::settings::testing::reset(false);
    }
}

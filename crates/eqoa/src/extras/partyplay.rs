//! `Play`'s half of the party's classes (`extras::party`): where each is told.

use super::Play;
use crate::extras::party::{self, Known};

impl Play {
    /// Each frame: the class of everyone in the group. Seen, it is on them; else as the
    /// raid's roster, the server's list of mercenaries, the guild's or the friends' has it.
    pub(super) fn step_party(&self) {
        let me = self.self_id32();
        let members = self.group.members[..self.group.count()].iter().filter(|m| Some(m.id) != me && m.active);
        party::seen(members.map(|m| {
            let seen = self.entities.slots.iter().flatten().find(|e| e.id == m.id);
            let level = seen.and_then(|e| e.creature.as_ref()).map_or(0, |c| i32::from(c.level));
            let class = seen.filter(|e| super::a_player(e)).and_then(|e| e.creature.as_ref()).map(|c| (c.class, level));
            let found = class
                .or_else(|| self.group.raid.iter().find(|r| r.id == m.id).map(|r| (r.class, r.level as i32)))
                .or_else(|| self.merc_class(&m.name).map(|c| (c, level)))
                .or_else(|| self.guild.members.values().find(|g| g.name == m.name).and_then(|g| Some((u8::try_from(g.class).ok()?, g.level))))
                .or_else(|| self.buddies.map.values().find(|b| b.name == m.name).and_then(|b| Some((u8::try_from(b.class).ok()?, b.level))));
            (m.id, found.and_then(|(class, level)| Known::new(&m.name, class, level)))
        }));
    }

    fn merc_class(&self, name: &str) -> Option<u8> {
        self.session.mercs.as_ref().and_then(|m| m.class(name)).map(|c| c.0)
    }

    /// The class's word of a player in the world, or of a mercenary: the hover card's.
    pub(crate) fn class_shown(&self, e: &net::entity::Entity) -> Option<String> {
        let c = e.creature.as_ref()?;
        let name = c.name.trim();
        if super::a_player(e) { party::word(name, c.class) } else { party::word(name, self.merc_class(name)?) }
    }
}

//! Whether a creature attacks who comes near, as the server tells it: the face the
//! game's own target box shows (0x0010's disposition: `Hud::draw_target`'s red, white and
//! blue). A server tells it of the target alone, so what a target showed is kept for the
//! others of its name and level, until the player's level changes what they make of them.

use crate::skin::paint::{FOE, FRIEND, WHITE};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temper {
    /// the red face: it attacks on sight
    Aggressive,
    /// the red face on one far below the player (a green con), which leaves them alone
    Low,
    Neutral,
    Friendly,
}

/// The con of a creature worth nothing to the player (`mobwnd::con_word`: green).
const GREEN: u8 = 5;

impl Temper {
    pub fn of(face: u8, con: Option<u8>) -> Self {
        match face {
            0 | 1 if con == Some(GREEN) => Temper::Low,
            0 | 1 => Temper::Aggressive,
            2 | 3 => Temper::Neutral,
            _ => Temper::Friendly,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Temper::Aggressive | Temper::Low => "Aggressive",
            Temper::Neutral => "Neutral",
            Temper::Friendly => "Friendly",
        }
    }

    /// What that means for the player.
    pub fn note(self) -> &'static str {
        match self {
            Temper::Aggressive => "attacks on sight",
            Temper::Low => "leaves you alone",
            Temper::Neutral => "won't attack first",
            Temper::Friendly => "",
        }
    }

    pub fn color(self) -> [f32; 4] {
        match self {
            Temper::Aggressive => FOE,
            Temper::Low => [0.86, 0.56, 0.50, 1.0],
            Temper::Neutral => WHITE,
            Temper::Friendly => FRIEND,
        }
    }

    /// A name over a head: brighter, being small and against the world.
    pub fn plate(self) -> [f32; 4] {
        match self {
            Temper::Aggressive => [1.0, 0.33, 0.28, 1.0],
            c => c.color(),
        }
    }
}

/// The tempers seen, by name, level and world.
#[derive(Default)]
pub struct Known {
    /// the player's level they were seen at
    level: i64,
    seen: HashMap<(String, u8, i64), Temper>,
}

impl Known {
    /// The player's level now: another one, and what was seen no longer holds.
    pub fn at_level(&mut self, level: i64) {
        if self.level != level {
            self.level = level;
            self.seen.clear();
        }
    }

    pub fn saw(&mut self, name: &str, level: u8, world: i64, t: Temper) {
        if self.get(name, level, world) != Some(t) {
            self.seen.insert((name.to_string(), level, world), t);
        }
    }

    pub fn get(&self, name: &str, level: u8, world: i64) -> Option<Temper> {
        if self.seen.is_empty() { None } else { self.seen.get(&(name.to_string(), level, world)).copied() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's faces: 0 and 1 the red, 2 and 3 the white, 4 to 6 the blue.
    #[test]
    fn a_temper_is_the_games_face() {
        let of = |f| Temper::of(f, Some(0));
        assert_eq!([0, 1, 2, 3, 4, 5, 6].map(of), [Temper::Aggressive, Temper::Aggressive, Temper::Neutral, Temper::Neutral, Temper::Friendly, Temper::Friendly, Temper::Friendly]);
        assert_eq!(Temper::of(0, Some(5)), Temper::Low, "a green one leaves the player alone");
        assert_eq!(Temper::of(0, Some(4)), Temper::Aggressive);
        assert_eq!(Temper::of(0, None), Temper::Aggressive);
        assert_eq!(Temper::of(2, Some(5)), Temper::Neutral);
    }

    /// One of a kind seen is the kind's, at its level and in its world, until the
    /// player's level changes.
    #[test]
    fn a_kind_is_known_by_one_of_it() {
        let mut k = Known::default();
        k.at_level(20);
        assert_eq!(k.get("a gnoll", 18, 0), None);
        k.saw("a gnoll", 18, 0, Temper::Aggressive);
        assert_eq!(k.get("a gnoll", 18, 0), Some(Temper::Aggressive));
        assert_eq!((k.get("a gnoll", 12, 0), k.get("a gnoll", 18, 1), k.get("a bear", 18, 0)), (None, None, None));
        k.saw("a gnoll", 18, 0, Temper::Neutral);
        assert_eq!(k.get("a gnoll", 18, 0), Some(Temper::Neutral), "the last seen");
        k.at_level(20);
        assert!(k.get("a gnoll", 18, 0).is_some());
        k.at_level(21);
        assert_eq!(k.get("a gnoll", 18, 0), None);
    }
}

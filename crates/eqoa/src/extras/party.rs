//! Whose class is what, for the party's cards (`skin::unit::group`): the emblem on each,
//! and what is said of who is under the mouse. `Play::step_party` finds it out, as each is
//! seen; once known it is kept, for one who has walked off out of sight.

use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    pub class: u8,
    /// 0: not known
    pub level: i32,
    /// the class's word: the server's own, for a class of its own (`classlabel`)
    pub word: String,
}

impl Known {
    pub fn new(name: &str, class: u8, level: i32) -> Option<Known> {
        Some(Known { class, level, word: word(name, class)? })
    }

    /// "Level 52 Cleric"
    pub fn said(&self) -> String {
        if self.level > 0 { format!("Level {} {}", self.level, self.word) } else { self.word.clone() }
    }
}

/// The word for the class of who is called `name`.
pub fn word(name: &str, class: u8) -> Option<String> {
    crate::classlabel::long(name).or_else(|| crate::minimapcolor::class_name(class).map(String::from))
}

thread_local! {
    static PARTY: RefCell<BTreeMap<u32, Known>> = RefCell::default();
}

pub fn of(id: u32) -> Option<Known> {
    PARTY.with_borrow(|p| p.get(&id).cloned())
}

/// The party as it is now, by their ids, and what is found of each this frame: nothing
/// found leaves what was known, and one no longer in it is forgotten.
pub fn seen(now: impl IntoIterator<Item = (u32, Option<Known>)>) {
    PARTY.with_borrow_mut(|p| {
        let old = std::mem::take(p);
        for (id, k) in now {
            let was = old.get(&id);
            let k = match (k, was) {
                (Some(k), Some(w)) if k.level == 0 && k.class == w.class => Some(Known { level: w.level, ..k }),
                (k, w) => k.or_else(|| w.cloned()),
            };
            if let Some(k) = k {
                p.insert(id, k);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Known once, it stays known out of sight; a level not told is the one it had; gone
    /// from the party, forgotten.
    #[test]
    fn a_class_is_kept_while_they_are_in_the_party() {
        let k = |c, l| Known::new("Ann", c, l);
        seen([(1, k(9, 52)), (2, None), (3, k(255, 10))]);
        assert_eq!(of(1).unwrap().said(), "Level 52 Cleric");
        assert_eq!((of(2), of(3)), (None, None));
        seen([(1, None), (2, k(0, 0))]);
        assert_eq!((of(1).unwrap().said(), of(2).unwrap().said()), ("Level 52 Cleric".into(), "Warrior".into()));
        seen([(1, k(9, 0))]);
        assert_eq!((of(1).unwrap().level, of(2)), (52, None));
        seen([]);
        assert_eq!(of(1), None);
    }
}

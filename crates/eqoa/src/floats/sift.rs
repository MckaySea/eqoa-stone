//! What a creature's drops are narrowed by (`drops`): a name to type, who can use a
//! thing, where it is worn, how often it is had and its level, each chosen from a list
//! that says how many there are of it, and the order they are in.

use super::Act;
use super::drops::{Band, Do as Drop};
use super::find::CLASSES;
use super::pane::{Choice, LINE, MUTED, Pane};
use crate::extras::database;
use crate::extras::field::Field;
use crate::skin::paint::{DIM, GOLD, WHITE};

/// What is chosen from a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Class,
    Race,
    Slot,
    Band,
    Sort,
}

pub const PICKS: [Pick; 5] = [Pick::Class, Pick::Race, Pick::Slot, Pick::Band, Pick::Sort];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a list down, or up again; one of it chosen (none: any)
    Open(Pick),
    Choose(Pick, i32),
    /// the least level (0) or the most typed, or a step on
    Level(usize),
    Step(usize, i32),
    Reset,
}

/// Not narrowed by it.
pub const ANY: i32 = -1;

const RACES: [&str; 10] = ["Human", "Elf", "Dark Elf", "Gnome", "Dwarf", "Troll", "Barbarian", "Halfling", "Erudite", "Ogre"];
const SLOTS: [(&str, &[i64]); 17] = [
    ("Head", &[1]),
    ("Ear", &[3]),
    ("Neck", &[4]),
    ("Chest", &[5]),
    ("Robe", &[2]),
    ("Forearm", &[6, 7]),
    ("Hands", &[19]),
    ("Ring", &[8]),
    ("Waist", &[9]),
    ("Legs", &[10]),
    ("Feet", &[11]),
    ("One-hand weapon", &[12, 14]),
    ("Two-hand weapon", &[15]),
    ("Shield", &[13]),
    ("Ranged", &[16, 17]),
    ("Held", &[18]),
    ("Not worn", &[-1, 20, 21, 22, 23, 24, 25, 26, 27]),
];
const BANDS: [Band; 5] = [Band::Always, Band::Common, Band::Uncommon, Band::Rare, Band::Quest];
const SORTS: [&str; 3] = ["By chance", "By level", "By name"];
/// No level is over this.
const MOST: i64 = 99;

/// What is known of a thing that it may be narrowed by.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// its kind and its slot, in small letters
    pub what: String,
    pub wear: i64,
    pub level: i64,
    pub classes: i64,
    pub races: i64,
}

impl Facts {
    /// Of a thing by its name, where anything is known.
    pub fn named(name: &str) -> Option<Facts> {
        let i = database::record(name)?.item;
        Some(Facts { what: said(database::what(i.wear_slot, i.attack_type, ""), "", i.wear_slot), wear: i.wear_slot, level: i.level_req, classes: i.class_mask, races: i.race_mask })
    }

    pub fn of(t: &database::Thing) -> Facts {
        Facts { what: said(t.what(), t.kind, t.wear), wear: t.wear, level: t.level, classes: t.classes, races: t.races }
    }
}

fn said(what: &str, kind: &str, wear: i64) -> String {
    format!("{what} {kind} {}", super::loot::place(wear).unwrap_or_default()).to_lowercase()
}

/// A thing there is to choose from: what it is called, how often it is had, and what is
/// known of it.
pub struct One {
    pub name: String,
    pub band: Band,
    pub facts: Option<Facts>,
}

#[derive(Clone, Debug)]
pub struct Sift {
    pub field: Field,
    /// a level being typed
    pub num: Field,
    pub typing: Option<usize>,
    /// by `Pick`; `ANY`
    pub picked: [i32; 5],
    pub levels: [Option<i64>; 2],
    /// the list that is down, and the one of it the keys are on
    pub open: Option<Pick>,
    pub at: Option<usize>,
    /// where the lists hang from, as drawn
    under: [[f32; 4]; 5],
}

impl Default for Sift {
    fn default() -> Self {
        Sift { field: Field::default(), num: Field::default(), typing: None, picked: [ANY, ANY, ANY, ANY, 0], levels: [None; 2], open: None, at: None, under: [[0.0; 4]; 5] }
    }
}

/// The player, for the class and the race that are theirs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mine {
    pub class: i32,
    pub race: i32,
}

impl Sift {
    /// Another creature: what it was narrowed by holds, but for a name.
    pub fn next(&mut self) {
        self.settle();
        self.field = Field::default();
        (self.open, self.at) = (None, None);
    }

    pub fn reset(&mut self) {
        *self = Sift { under: self.under, ..Default::default() };
    }

    pub fn picked(&self, w: Pick) -> i32 {
        self.picked[w as usize]
    }

    /// The levels as they are now, one half typed among them.
    pub fn limits(&self) -> [Option<i64>; 2] {
        std::array::from_fn(|w| if self.typing == Some(w) { self.num.text.parse().ok() } else { self.levels[w] })
    }

    /// Whether anything is left out.
    pub fn any(&self) -> bool {
        self.field.on() || self.picked[..4] != [ANY; 4] || self.limits() != [None; 2]
    }

    /// Whether there is anything to put back.
    pub fn touched(&self) -> bool {
        self.any() || self.picked(Pick::Sort) != 0
    }

    /// The choices of a list, by their numbers.
    pub fn ids(w: Pick) -> Vec<i32> {
        let n = match w {
            Pick::Class => CLASSES.len(),
            Pick::Race => RACES.len(),
            Pick::Slot => SLOTS.len(),
            Pick::Band => BANDS.len(),
            Pick::Sort => return (0..SORTS.len() as i32).collect(),
        } as i32;
        (ANY..n).collect()
    }

    pub fn word(w: Pick, id: i32) -> &'static str {
        let i = id.max(0) as usize;
        match (w, id) {
            (Pick::Class, ANY) => "Any class",
            (Pick::Race, ANY) => "Any race",
            (Pick::Slot, ANY) => "Any slot",
            (Pick::Band, ANY) => "Any chance",
            (Pick::Class, _) => CLASSES[i],
            (Pick::Race, _) => RACES[i],
            (Pick::Slot, _) => SLOTS[i].0,
            (Pick::Band, _) => BANDS[i].word().0,
            (Pick::Sort, _) => SORTS[i],
        }
    }

    // ---- what is done ---------------------------------------------------------

    pub fn toggle(&mut self, w: Pick) {
        self.settle();
        self.field.active = false;
        self.open = (self.open != Some(w)).then_some(w);
        self.at = None;
    }

    pub fn choose(&mut self, w: Pick, id: i32) {
        self.settle();
        self.picked[w as usize] = id;
        (self.open, self.at) = (None, None);
    }

    /// The keys a choice down (1) or up the list that is down.
    pub fn step(&mut self, d: i32) {
        let Some(w) = self.open else { return };
        let ids = Self::ids(w);
        let at = self.at.or_else(|| ids.iter().position(|&i| i == self.picked(w))).unwrap_or(0) as i32;
        self.at = Some((at + d).rem_euclid(ids.len() as i32) as usize);
    }

    /// Enter: the one the keys are on.
    pub fn take(&mut self) -> bool {
        let (Some(w), Some(at)) = (self.open, self.at) else { return false };
        self.choose(w, Self::ids(w)[at]);
        true
    }

    /// A level a step on, from the creature's own where there is none yet.
    pub fn level(&mut self, w: usize, d: i32, from: i64) {
        self.settle();
        let to = self.levels[w].map_or(from.clamp(1, MOST), |l| (l + i64::from(d)).clamp(1, MOST));
        self.set(w, Some(to));
    }

    pub fn set(&mut self, w: usize, to: Option<i64>) {
        self.levels[w] = to;
        // the other goes with it, not past it
        if let [Some(a), Some(b)] = self.levels && a > b {
            self.levels[1 - w] = to;
        }
    }

    /// A level's box taken up to type in.
    pub fn type_level(&mut self, w: usize) {
        self.settle();
        self.field.active = false;
        self.open = None;
        self.typing = Some(w);
        self.num = Field { active: true, ..Default::default() };
    }

    /// Tab: from the name to the least level, to the most, and round.
    pub fn tab(&mut self) {
        match self.typing {
            Some(0) => self.type_level(1),
            Some(_) => {
                self.settle();
                self.field.active = true;
            }
            None => self.type_level(0),
        }
    }

    /// What was typed taken: nothing is no limit.
    pub fn settle(&mut self) {
        self.num.active = false;
        self.settled();
    }

    fn settled(&mut self) {
        if self.num.active {
            return;
        }
        if let Some(w) = self.typing.take() {
            let to = std::mem::take(&mut self.num.text).parse::<i64>().ok().filter(|n| *n > 0);
            self.set(w, to);
        }
    }

    // ---- what is left ---------------------------------------------------------

    /// Whether a thing is kept; `as_if`: with that chosen in place of what is.
    pub fn keeps(&self, o: &One, as_if: Option<(Pick, i32)>) -> bool {
        let at = |w: Pick| match as_if {
            Some((v, id)) if v == w => id,
            _ => self.picked(w),
        };
        let band = at(Pick::Band);
        if band != ANY && BANDS[band as usize] != o.band {
            return false;
        }
        if self.field.on() {
            let low = o.name.to_lowercase();
            let what = o.facts.as_ref().map_or("", |f| f.what.as_str());
            let word = |w: &str| low.contains(w) || what.split(|c: char| !c.is_alphanumeric()).any(|x| x.starts_with(w));
            if !self.field.text.to_lowercase().split_whitespace().all(word) {
                return false;
            }
        }
        let (class, race, slot, levels) = (at(Pick::Class), at(Pick::Race), at(Pick::Slot), self.limits());
        if (class, race, slot, levels) == (ANY, ANY, ANY, [None; 2]) {
            return true;
        }
        // (one nothing is known of is not said to fit)
        let Some(f) = &o.facts else { return false };
        // what is only loot is no class's and no race's
        let theirs = |mask: i64, id: i32, of: usize| id == ANY || (mask & (1 << id) != 0 && (f.wear > 0 || (0..of).any(|b| mask & (1 << b) == 0)));
        theirs(f.classes, class, CLASSES.len())
            && theirs(f.races, race, RACES.len())
            && (slot == ANY || SLOTS[slot as usize].1.contains(&f.wear))
            && levels[0].is_none_or(|l| f.level >= l)
            && levels[1].is_none_or(|l| f.level <= l && (f.level > 0 || f.wear > 0))
    }

    // ---- drawn ----------------------------------------------------------------

    /// How high it is.
    pub const HIGH: f32 = 3.0 * (LINE + 3.0);

    /// The three rows of it from `y`: what is typed, who and where, how strong and how
    /// often.
    pub fn draw(&mut self, p: &mut Pane, y: f32, now: i64) {
        if self.typing.is_some() {
            self.num.text.retain(|c| c.is_ascii_digit());
            self.num.text.truncate(2);
            self.settled();
        }
        let w = p.w;
        const APART: f32 = 4.0;
        p.field(&mut self.field, [0.0, y, w, LINE], "Search by name", now);
        let act = |d: Do| Act::Drops(Drop::Sift(d));
        let y = y + LINE + 3.0;
        let third = (w - 2.0 * APART) / 3.0;
        for (i, k) in [Pick::Class, Pick::Race, Pick::Slot].into_iter().enumerate() {
            self.under[k as usize] = [i as f32 * (third + APART), y, third, LINE];
        }
        let y = y + LINE + 3.0;
        // the levels to the middle, then how often and in what order
        const LABEL: f32 = 29.0;
        const TO: f32 = 13.0;
        const STEP: f32 = 11.0;
        let half = w * 0.50 - APART;
        let bw = (half - LABEL - TO) / 2.0;
        let set = self.limits() != [None; 2];
        p.text(1.0, y + 1.2, 0.54, if set { GOLD } else { DIM }, "Level");
        for i in 0..2 {
            let at = [LABEL + i as f32 * (bw + TO), y, bw, LINE];
            let less = [at[0], y, STEP, LINE];
            let more = [at[0] + bw - STEP, y, STEP, LINE];
            let mid = [at[0] + STEP + 0.8, y, bw - 2.0 * STEP - 1.6, LINE];
            let typing = self.typing == Some(i);
            let lit = p.on(mid);
            p.stepper(less, false, act(Do::Step(i, -1)));
            p.stepper(more, true, act(Do::Step(i, 1)));
            p.hollow(mid, lit, typing);
            if typing {
                let tw = p.width(0.56, &self.num.text);
                p.middle(mid, 0.56, WHITE, &self.num.text);
                if now.rem_euclid(1000) < 560 {
                    p.rect([mid[0] + (mid[2] + tw) / 2.0 + 0.8, y + 2.6, 0.9, LINE - 5.2], GOLD);
                }
            } else {
                match self.levels[i] {
                    Some(l) => p.middle(mid, 0.56, if lit { WHITE } else { GOLD }, &l.to_string()),
                    None => p.middle(mid, 0.50, if lit { GOLD } else { MUTED }, ["Min", "Max"][i]),
                }
            }
            p.hit(mid, act(Do::Level(i)));
        }
        p.middle([LABEL + bw, y, TO, LINE], 0.50, DIM, "to");
        let x = half + APART;
        // (its words are the longer)
        let often = (w - x - APART) * 0.53;
        self.under[Pick::Band as usize] = [x, y, often, LINE];
        self.under[Pick::Sort as usize] = [x + often + APART, y, w - x - often - APART, LINE];
        for k in PICKS {
            let id = self.picked(k);
            let off = if k == Pick::Sort { 0 } else { ANY };
            let clear = (k != Pick::Sort).then_some(act(Do::Choose(k, ANY)));
            p.choose(self.under[k as usize], Self::word(k, id), id != off, self.open == Some(k), act(Do::Open(k)), clear);
        }
    }

    /// The list that is down, over all the rest: how many of `all` there would be with
    /// each.
    pub fn draw_list(&self, p: &mut Pane, all: &[One], me: Mine) {
        let Some(w) = self.open else { return };
        let choices: Vec<Choice> = Self::ids(w).into_iter().map(|id| {
            let n = all.iter().filter(|o| self.keeps(o, Some((w, id)))).count();
            let own = (w == Pick::Class && id == me.class) || (w == Pick::Race && id == me.race);
            Choice {
                word: Self::word(w, id).to_string(),
                note: if own { "you".into() } else { String::new() },
                tag: if w == Pick::Sort { String::new() } else { n.to_string() },
                ink: (w == Pick::Band && id != ANY).then(|| BANDS[id as usize].word().2),
                none: w != Pick::Sort && n == 0,
                chosen: self.picked(w) == id,
                act: Act::Drops(Drop::Sift(Do::Choose(w, id))),
            }
        }).collect();
        p.choices(self.under[w as usize], &choices, self.at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(name: &str, wear: i64, level: i64, classes: i64, races: i64) -> One {
        One { name: name.into(), band: Band::Rare, facts: Some(Facts { what: super::said("", "", wear), wear, level, classes, races }) }
    }

    /// Each narrows by what it is, and together by all of them; what is only loot is no
    /// class's, what nothing is known of fits nothing but its name.
    #[test]
    fn each_leaves_what_fits() {
        let ring = one("Band of Frost", 8, 30, 1 << 13, -1);
        let helm = one("Iron Helm", 1, 12, -1, 1 << 5);
        let chips = one("Bone Chips", -1, 0, -1, -1);
        let scroll = one("Fire Bolt", -1, 4, 1 << 13, -1);
        let odd = One { name: "Odd Thing".into(), band: Band::Common, facts: None };
        let all = [ring, helm, chips, scroll, odd];
        let left = |s: &Sift| all.iter().filter(|o| s.keeps(o, None)).map(|o| o.name.as_str()).collect::<Vec<_>>();
        let mut s = Sift::default();
        assert!(!s.any() && left(&s).len() == 5);
        s.choose(Pick::Class, 13);
        assert_eq!(left(&s), ["Band of Frost", "Iron Helm", "Fire Bolt"]);
        s.choose(Pick::Race, 0);
        assert_eq!(left(&s), ["Band of Frost"], "a wizard's by their class, a human's by their race");
        s.choose(Pick::Race, ANY);
        s.set(0, Some(10));
        assert_eq!(left(&s), ["Band of Frost", "Iron Helm"]);
        s.set(1, Some(20));
        assert_eq!(left(&s), ["Iron Helm"]);
        s.reset();
        s.choose(Pick::Slot, 7);
        assert_eq!((left(&s), Sift::word(Pick::Slot, 7)), (vec!["Band of Frost"], "Ring"));
        assert!(s.keeps(&all[2], Some((Pick::Slot, 16))), "as if what is not worn were chosen");
        s.reset();
        s.choose(Pick::Band, 1);
        assert_eq!(left(&s), ["Odd Thing"]);
        s.reset();
        s.field.text = "ear frost".into();
        assert!(left(&s).is_empty());
        s.field.text = "frost ring".into();
        assert_eq!(left(&s), ["Band of Frost"], "its slot's word too");
    }

    /// The levels keep their order, are typed or stepped, and nothing typed is no limit.
    #[test]
    fn the_levels_are_typed_and_stepped() {
        let mut s = Sift::default();
        s.level(0, 1, 14);
        assert_eq!(s.levels, [Some(14), None], "from the creature's own");
        s.level(0, 5, 14);
        s.level(1, -1, 14);
        assert_eq!(s.levels, [Some(14), Some(14)], "the least goes down with the most");
        s.type_level(1);
        s.num.text = "3".into();
        assert_eq!(s.limits(), [Some(14), Some(3)], "as it is typed");
        s.num.text = "30".into();
        s.settle();
        assert_eq!((s.levels, s.typing), ([Some(14), Some(30)], None));
        s.tab();
        assert_eq!(s.typing, Some(0));
        s.settle();
        assert_eq!(s.levels, [None, Some(30)]);
        // another creature: they hold, the name does not
        s.choose(Pick::Class, 3);
        s.field.text = "helm".into();
        s.next();
        assert!(s.levels == [None, Some(30)] && s.picked(Pick::Class) == 3 && !s.field.on());
        // the keys go round a list and choose from it
        s.toggle(Pick::Sort);
        s.step(-1);
        assert_eq!(s.at, Some(2));
        assert!(s.take() && s.picked(Pick::Sort) == 2 && s.open.is_none() && s.touched());
        s.reset();
        assert!(!s.touched());
    }
}

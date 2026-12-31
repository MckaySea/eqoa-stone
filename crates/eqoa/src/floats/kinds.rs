//! What kind of thing each thing in the bags and the bank is, the row of stones that
//! narrows either of them to one kind, the orders they may lie in, and the shelves they
//! lie on: in one piece, or a part for each kind under its name.

use super::Act;
use super::bags::{Things, thing};
use super::pane::{Choice, LINE, MUTED, Pane};
use crate::extras::strokes::{self, Icon};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::skin::stone::{self, Slab};
use net::dump::{ItemList, NetItem};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    #[default]
    All,
    Weapons,
    Armor,
    Jewelry,
    Scrolls,
    Usable,
    Crafting,
    Quest,
    Misc,
}

pub const KINDS: [Kind; 9] = [Kind::All, Kind::Weapons, Kind::Armor, Kind::Jewelry, Kind::Scrolls, Kind::Usable, Kind::Crafting, Kind::Quest, Kind::Misc];

/// The picture on every scroll of a spell (ITEMICON.ESF).
const SCROLL: i32 = -607649328;
const EVERYONE: i64 = 0x7FFF;

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::All => "All",
            Kind::Weapons => "Weapons",
            Kind::Armor => "Armor",
            Kind::Jewelry => "Jewelry",
            Kind::Scrolls => "Scrolls",
            Kind::Usable => "Usable",
            Kind::Crafting => "Crafting",
            Kind::Quest => "Quest",
            Kind::Misc => "Misc",
        }
    }

    /// What is in it, for who points at its picture alone.
    pub fn about(self) -> &'static str {
        match self {
            Kind::All => "Everything",
            Kind::Weapons => "Weapons, bows and what is held",
            Kind::Armor => "Armor and shields",
            Kind::Jewelry => "Rings, earrings and necklaces",
            Kind::Scrolls => "Scrolls to scribe",
            Kind::Usable => "Food, drink, potions and anything else to use",
            Kind::Crafting => "Materials, gems and tools",
            Kind::Quest => "Things for quests, and what cannot be traded",
            Kind::Misc => "Everything else",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Kind::All => strokes::ALL,
            Kind::Weapons => strokes::ATTACK,
            Kind::Armor => strokes::DEFENSIVE,
            Kind::Jewelry => strokes::RING,
            Kind::Scrolls => strokes::SCROLL,
            Kind::Usable => strokes::FLASK,
            Kind::Crafting => strokes::HAMMER,
            Kind::Quest => strokes::QUEST,
            Kind::Misc => strokes::SACK,
        }
    }

    /// Of what kind `it` is, by its record: each thing is of one.
    pub fn of(it: &NetItem) -> Kind {
        thread_local! {
            static KNOWN: RefCell<HashMap<u64, Kind>> = RefCell::default();
        }
        let i = &it.item;
        let mut h = std::hash::DefaultHasher::new();
        (&i.name, i.wear_slot, i.p4c, i.p54, i.no_trade, i.class_mask, i.icon).hash(&mut h);
        let key = h.finish();
        KNOWN.with_borrow_mut(|k| {
            if k.len() > 4000 {
                k.clear();
            }
            *k.entry(key).or_insert_with(|| Kind::read(it))
        })
    }

    fn read(it: &NetItem) -> Kind {
        let i = &it.item;
        match i.wear_slot {
            12 | 14..=18 => return Kind::Weapons,
            0 | 3 | 4 | 8 => return Kind::Jewelry,
            20..=27 => return Kind::Crafting,
            -1 => {}
            _ => return Kind::Armor,
        }
        let asked = || crate::questguide::asks_for(&i.name);
        if crate::infotext::is_usable(it) {
            // a scroll is for a class or a few, or says that it is to be scribed
            let some = i.class_mask & EVERYONE != EVERYONE && i.class_mask & EVERYONE != 0;
            let scribed = i.icon as i32 == SCROLL && i.desc.to_lowercase().contains("scribe");
            return match i.p4c {
                2 if i.icon as i32 == SCROLL && some || scribed => Kind::Scrolls,
                _ if i.no_trade != 0 && asked() => Kind::Quest,
                _ => Kind::Usable,
            };
        }
        if i.no_trade != 0 {
            // (an ore a quest asks for is that quest's)
            return if i.p54 != 0 && !asked() { Kind::Crafting } else { Kind::Quest };
        }
        if i.p54 != 0 || crate::bags::is_gem(&i.name) {
            Kind::Crafting
        } else if asked() {
            Kind::Quest
        } else {
            Kind::Misc
        }
    }
}

/// How one of the two is narrowed, and whether its orders are down to choose from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sorting {
    pub kind: Kind,
    pub open: bool,
}

/// The bags' orders and the bank's, as they are chosen from.
pub const BAGS: [(crate::bags::Sort, &str); 4] = {
    use crate::bags::Sort;
    [(Sort::Pack, "Pack Order"), (Sort::Type, "By Kind"), (Sort::Slot, "By Slot"), (Sort::Name, "By Name")]
};
pub const BANK: [(crate::bank::Sort, &str); 5] = {
    use crate::bank::Sort;
    [(Sort::Bank, "Bank Order"), (Sort::Type, "By Kind"), (Sort::Class, "By Class"), (Sort::AZ, "A to Z"), (Sort::ZA, "Z to A")]
};

/// `list` by kind; in each, what is worn from head to foot, then by name.
pub fn by_kind(inv: &ItemList, list: &mut [usize]) {
    list.sort_by_cached_key(|&i| {
        let it = &inv.items[i];
        let place = crate::bank::SLOT_ORDER.iter().position(|&s| s == it.item.wear_slot).unwrap_or(99);
        (Kind::of(it), place, it.item.name.trim().to_lowercase(), i)
    });
}

// ---- the row of stones ------------------------------------------------------

/// How tall the row is in a window `w` wide: with their names under the pictures where
/// there is room for them.
pub fn tall(w: f32) -> f32 {
    if w >= NAMED { 26.0 } else { 17.0 }
}

const NAMED: f32 = 284.0;
/// Between it and what is under it.
pub const UNDER: f32 = 4.0;

/// A stone to press at `at`: bronze while it `is` on, dark with `none` of what it is for.
pub fn block(p: &mut Pane, at: [f32; 4], is: bool, on: bool, none: bool) {
    let [x, y, w, h] = at;
    if stone::on() {
        let tint = match (is, on) {
            (true, true) => [1.46, 1.08, 0.58, 1.0],
            (true, false) => [1.16, 0.85, 0.45, 1.0],
            (false, true) => [1.10, 0.98, 0.78, 1.0],
            _ if none => [0.46, 0.45, 0.43, 1.0],
            _ => [0.72, 0.70, 0.67, 1.0],
        };
        p.shape(Shape::Block(if is { Slab::Light } else { Slab::Mid }), at, 0.0, tint);
        p.shape(Shape::Up, [x + 0.7, y + h * 0.42, w - 1.4, h * 0.58 - 0.7], 0.0, [0.0, 0.0, 0.0, 0.36]);
    } else {
        let ground = match (is, on) {
            (true, true) => [0.40, 0.32, 0.16, 1.0],
            (true, false) => [0.31, 0.25, 0.125, 1.0],
            (false, true) => [0.17, 0.20, 0.29, 1.0],
            _ if none => [0.060, 0.070, 0.100, 1.0],
            _ => [0.10, 0.12, 0.17, 1.0],
        };
        p.shape(Shape::Round, at, 3.0, ground);
        p.shape(Shape::Ring, at, 3.0, if is || on { [GOLD[0], GOLD[1], GOLD[2], 0.7] } else { [0.36, 0.41, 0.52, 0.5] });
    }
}

/// The row at `y`: a stone for each kind, the one chosen in bronze, one with nothing of
/// it dark. `n`: how many there are of each.
pub fn row(p: &mut Pane, y: f32, n: &[usize; KINDS.len()], up: Kind) {
    const GAP: f32 = 2.0;
    let h = tall(p.w);
    let named = p.w >= NAMED;
    let w = (p.w - GAP * (KINDS.len() - 1) as f32) / KINDS.len() as f32;
    let longest = KINDS.iter().map(|k| p.width(0.42, k.name())).fold(1.0, f32::max);
    let scale = 0.42 * ((w - 3.0) / longest).min(1.0);
    for (k, kind) in KINDS.into_iter().enumerate() {
        let at = [k as f32 * (w + GAP), y, w, h];
        let (is, on, none) = (kind == up, p.on(at), n[k] == 0 && kind != Kind::All);
        let [x, y, w, h] = at;
        block(p, at, is, on, none);
        let ink = if is { WHITE } else if on { GOLD } else if none { [0.44, 0.43, 0.41, 1.0] } else { [0.93, 0.76, 0.42, 1.0] };
        let side = if named { 12.0 } else { 11.4 };
        let pic = [x + (w - side) / 2.0, if named { y + 2.4 } else { y + (h - side) / 2.0 }, side, side];
        for q in strokes::quads(kind.icon(), pic, 3.4) {
            p.poly(q, ink);
        }
        if named {
            // all of them as large as the longest of them fits
            let word = kind.name();
            let ink = if is { WHITE } else if on { GOLD } else if none { [0.44, 0.43, 0.41, 1.0] } else { DIM };
            p.center(x + w / 2.0 + 0.4, y + 15.4, scale, [0.0, 0.0, 0.0, 0.8], word);
            p.center(x + w / 2.0, y + 14.9, scale, ink, word);
        }
        p.hit(at, Act::Kind(kind));
    }
}

/// How many there are of each kind in `list`, all of them first.
pub fn count(inv: &ItemList, list: &[usize]) -> [usize; KINDS.len()] {
    let mut n = [0; KINDS.len()];
    n[0] = list.len();
    for &i in list {
        n[Kind::of(&inv.items[i]) as usize] += 1;
    }
    n
}

/// The box that says the order, at the right side of the search's line; how wide it is.
pub fn order_box(p: &mut Pane, words: &[&str], up: usize, open: bool) -> f32 {
    let w = words.iter().map(|w| p.width(0.54, w)).fold(0.0, f32::max) + 24.0;
    let w = w.min(p.w * 0.46);
    p.choose([p.w - w, 0.0, w, LINE], words[up], false, open, Act::Sort, None);
    w
}

/// Its list, over all the rest.
pub fn order_list(p: &mut Pane, words: &[&str], up: usize, w: f32) {
    let all: Vec<Choice> = words.iter().enumerate().map(|(i, w)| Choice { word: w.to_string(), note: String::new(), tag: String::new(), ink: None, none: false, chosen: i == up, act: Act::Order(i) }).collect();
    p.choices([p.w - w, 0.0, w, LINE], &all, None);
}

// ---- the shelves ------------------------------------------------------------

/// A line of what is shown: a kind's name and how many there are, or a row of things and
/// (`None`) free places.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Head(Kind, usize),
    Row(Vec<Option<usize>>),
}

/// `list` in rows of `cols`: a part for each kind (it is in their order), or in one piece
/// with `free` places after it.
pub fn lines(inv: &ItemList, list: &[usize], parts: bool, free: usize, cols: usize) -> Vec<Line> {
    let mut out = Vec::new();
    if parts {
        for part in list.chunk_by(|&a, &b| Kind::of(&inv.items[a]) == Kind::of(&inv.items[b])) {
            out.push(Line::Head(Kind::of(&inv.items[part[0]]), part.len()));
            out.extend(part.chunks(cols).map(|r| Line::Row(r.iter().map(|&i| Some(i)).collect())));
        }
        return out;
    }
    let all: Vec<Option<usize>> = list.iter().map(|&i| Some(i)).chain(std::iter::repeat_n(None, free)).collect();
    out.extend(all.chunks(cols).map(|r| Line::Row(r.to_vec())));
    out
}

const GAP: f32 = 2.5;
const HEADING: f32 = 14.0;

/// Whether a room `h` high has space for a name and a row under it.
pub fn parted(ch: f32, h: f32) -> bool {
    h + 0.01 >= HEADING + ch
}

/// How far down a list of these lines goes in a room `h` high.
fn furthest(lines: &[Line], ch: f32, h: f32) -> usize {
    let mut left = h + GAP + 0.01;
    let fit = lines.iter().rev().take_while(|l| { left -= high(l, ch); left >= 0.0 }).count();
    lines.len() - fit.max(1).min(lines.len())
}

fn high(l: &Line, ch: f32) -> f32 {
    match l {
        Line::Head(..) => HEADING,
        Line::Row(_) => ch + GAP,
    }
}

/// The lines from `top` in the room between `y` and `y + h`; what may be gone down to.
#[allow(clippy::too_many_arguments)]
pub fn shelves(p: &mut Pane, t: &Things, lines: &[Line], top: &mut i32, [y, h]: [f32; 2], [cw, ch]: [f32; 2], act: fn(usize) -> Act) -> i32 {
    let most = furthest(lines, ch, h) as i32;
    *top = (*top).clamp(0, most);
    let mut at = y;
    for l in &lines[*top as usize..] {
        // (no name at the foot with nothing under it)
        let room = high(l, ch) + if matches!(l, Line::Head(..)) { ch + GAP } else { 0.0 };
        if at + room > y + h + GAP + 0.01 {
            break;
        }
        match l {
            Line::Head(k, n) => {
                let s = n.to_string();
                let nw = p.width(0.48, &s) + 5.0;
                let w = p.w - 7.0;
                p.section(1.0, at - 0.6, w - nw, k.name());
                p.right(w, at + 0.2, 0.48, MUTED, &s);
            }
            Line::Row(r) => {
                for (c, i) in r.iter().enumerate() {
                    let cell = [c as f32 * (cw + GAP), at, cw, ch];
                    let on = p.on(cell);
                    p.slot(cell, on);
                    match *i {
                        Some(i) => {
                            thing(p, cell, &t.inv.items[i], t);
                            p.hit(cell, act(i));
                        }
                        None => p.hit(cell, Act::Cell),
                    }
                }
            }
        }
        at += high(l, ch);
    }
    p.scroll(p.w - 4.0, y, h, lines.len() as i32 - most, lines.len() as i32, *top);
    most
}

/// Said where there is nothing to show.
pub fn nothing(p: &mut Pane, y: f32, searched: bool, kind: Kind, else_: &str) {
    let s = match kind {
        _ if searched => "Nothing by that name".to_string(),
        Kind::All => else_.to_string(),
        Kind::Quest => "Nothing for quests here".into(),
        Kind::Misc => "Nothing else here".into(),
        Kind::Usable => "Nothing to use here".into(),
        Kind::Crafting => "Nothing for crafting here".into(),
        k => format!("No {} here", k.name().to_lowercase()),
    };
    p.center(p.w / 2.0, y + 14.0, 0.60, MUTED, &s);
}

/// What the search's line says while it is empty.
pub fn hint(kind: Kind, whole: &'static str) -> String {
    match kind {
        Kind::All => whole.to_string(),
        Kind::Quest => "Search quest things".into(),
        Kind::Misc => "Search the rest".into(),
        Kind::Usable => "Search things to use".into(),
        Kind::Crafting => "Search crafting things".into(),
        k => format!("Search {}", k.name().to_lowercase()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use net::dump::Item;

    pub(crate) fn it(name: &str, wear: i64, p4c: i64) -> NetItem {
        NetItem { equip_slot: -1, quick_slot: -1, quantity: 1, item: Item { name: name.into(), wear_slot: wear, p4c, class_mask: EVERYONE, race_mask: -1, max_stack: 1, ..Default::default() }, ..Default::default() }
    }

    fn with(mut i: NetItem, f: impl FnOnce(&mut Item)) -> NetItem {
        f(&mut i.item);
        i
    }

    /// Each is of the kind a player would look for it under.
    #[test]
    fn things_are_of_the_kind_they_are_looked_for_under() {
        for (wear, k) in [(12, Kind::Weapons), (14, Kind::Weapons), (15, Kind::Weapons), (16, Kind::Weapons), (17, Kind::Weapons), (18, Kind::Weapons), (13, Kind::Armor), (1, Kind::Armor), (2, Kind::Armor), (5, Kind::Armor), (9, Kind::Armor), (19, Kind::Armor), (crate::cape::WEAR_SLOT, Kind::Armor), (3, Kind::Jewelry), (4, Kind::Jewelry), (8, Kind::Jewelry), (20, Kind::Crafting), (21, Kind::Crafting), (23, Kind::Crafting)] {
            assert_eq!(Kind::of(&it("Thing", wear, 0)), k, "worn at {wear}");
        }
        // a spell's scroll is one class's; bread and a potion are everyone's, with the same mark
        let scroll = with(it("Wasting Mist", -1, 2), |i| (i.icon, i.class_mask) = (i64::from(SCROLL), 1 << 10));
        assert_eq!(Kind::of(&scroll), Kind::Scrolls);
        let any = with(it("Illusion: Clay Golem", -1, 2), |i| (i.icon, i.desc) = (i64::from(SCROLL), "This scroll will allow you to scribe it.".into()));
        assert_eq!(Kind::of(&any), Kind::Scrolls);
        assert_eq!(Kind::of(&with(it("cipher", -1, 2), |i| i.icon = i64::from(SCROLL))), Kind::Usable, "its picture alone is not enough");
        for p4c in [2, 5, 7, 8] {
            assert_eq!(Kind::of(&it("raisin bread", -1, p4c)), Kind::Usable, "{p4c}");
        }
        assert_eq!(Kind::of(&with(it("Bronze Bar", -1, 0), |i| i.p54 = 1)), Kind::Crafting);
        assert_eq!(Kind::of(&it("Fire Emerald", -1, 0)), Kind::Crafting);
        assert_eq!(Kind::of(&with(it("Bag of Gems", -1, 0), |i| i.no_trade = 1)), Kind::Quest, "gems by name, a quest's by what it is");
        assert_eq!(Kind::of(&with(it("Klick Key", -1, 0), |i| i.no_trade = 1)), Kind::Quest);
        assert_eq!(Kind::of(&with(it("Grave Ore of Nowhere", -1, 0), |i| (i.no_trade, i.p54) = (1, 1))), Kind::Crafting);
        assert_eq!(Kind::of(&it("Pristine Dwarf Ear Nobody Wants", -1, 0)), Kind::Misc);
    }

    /// By kind each has its part, under its name, in the tabs' order; nothing is lost and
    /// nothing is twice; in one piece the free places come after.
    #[test]
    fn a_part_for_each_kind() {
        let inv = ItemList { items: vec![it("Dwarf Ear Nobody Wants", -1, 0), it("Dagger", 12, 0), it("Boots", 11, 0), it("Helm", 1, 0), it("Axe", 12, 0), it("Bread", -1, 2), it("Ring", 8, 0), it("Cap", 1, 0)], ..Default::default() };
        let mut list: Vec<usize> = (0..inv.items.len()).collect();
        let n = count(&inv, &list);
        assert_eq!(n, [8, 2, 3, 1, 0, 1, 0, 0, 1]);
        by_kind(&inv, &mut list);
        assert_eq!(list, [4, 1, 7, 3, 2, 6, 5, 0], "weapons by name, armor head to foot, ring, bread, the rest");
        let l = lines(&inv, &list, true, 9, 2);
        assert_eq!(l[..4], [Line::Head(Kind::Weapons, 2), Line::Row(vec![Some(4), Some(1)]), Line::Head(Kind::Armor, 3), Line::Row(vec![Some(7), Some(3)])]);
        assert_eq!(l.iter().map(|l| if let Line::Row(r) = l { r.len() } else { 0 }).sum::<usize>(), 8);
        let l = lines(&inv, &list, false, 3, 4);
        assert_eq!((l.len(), l[2].clone()), (3, Line::Row(vec![None, None, None])));
        // to the foot and no further, its last line whole
        for h in [30.0, 60.0, 90.0, 400.0] {
            let l = lines(&inv, &list, true, 0, 2);
            let m = furthest(&l, 22.0, h);
            let tall = |k: usize| l[k..].iter().map(|x| high(x, 22.0)).sum::<f32>() - GAP;
            assert!(tall(m) <= h + 0.02 || m == l.len() - 1, "{h}");
            assert!(m == 0 || tall(m - 1) > h, "{h}: one more would fit");
        }
        assert_eq!(furthest(&[], 22.0, 50.0), 0);
    }
}

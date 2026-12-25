//! What a corpse holds, in a small window that comes up under the mouse with its
//! first thing beneath the pointer: a click takes one and the next slides into its
//! place, a key takes all there is. Each says what it is for, and what would keep it
//! from being taken. What is sent is the full page's (`loot::LootOut`).

use super::pane::{BRONZE, FOOT, FOOT_BUTTON, MUTED, Pane};
use super::{Act, EDGE, TITLE};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::{ItemList, NetItem};

const RED: [f32; 4] = [1.0, 0.45, 0.38, 1.0];
const AMBER: [f32; 4] = [0.98, 0.68, 0.34, 1.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// the thing with this key taken
    Take(u32),
    All,
    /// a raid's master looter: the thing picked to this player, the corpse let go to
    /// anyone
    Give(u32),
    Abandon,
}

/// Why something cannot be taken now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Free,
    /// no room for it
    Full,
    /// one of a kind, and one is carried
    Have,
    /// the one stack of it there may be is full
    Stack,
}

/// How long an answer to a take is waited for before it may be asked for again.
const WAIT: i64 = 2_500;

#[derive(Default)]
pub struct Loot {
    /// a corpse is open, whether its window is up yet or not
    pub on: bool,
    /// the window's corner while it comes up at the mouse; else it has a place
    pub at: Option<[f32; 2]>,
    pub name: String,
    pub who: Option<u32>,
    /// where the player stood as it came up
    pub from: [f32; 3],
    /// the corpse last asked for, and whether all of it was wanted at once
    pub asked: u32,
    pub want: bool,
    pub top: i32,
    pub most: i32,
    /// as many rows as it opened with: what is taken leaves its foot where it is
    pub rows: i32,
    /// what has been asked for, and when
    pub taking: Vec<(u32, i64)>,
    /// all of it asked for, and when
    pub all: Option<i64>,
    /// opened, for what waits a beat after it
    pub since: i64,
    /// the one the keys are on
    pub picked: Option<u32>,
    pub members_top: i32,
    /// something has been in it
    pub had: bool,
}

pub struct Said<'a> {
    pub corpse: &'a ItemList,
    pub icon: &'a dyn Fn(&NetItem) -> i64,
    pub can_use: &'a dyn Fn(&NetItem) -> bool,
    pub keep: &'a dyn Fn(&NetItem) -> Keep,
    pub level: i64,
    /// how full the bags are, of how many
    pub bags: (usize, usize),
    /// whom a master looter may give to
    pub members: Option<&'a [(u32, String)]>,
}

const ROW: f32 = 27.0;
const GAP: f32 = 2.0;
/// No more rows than this before it scrolls.
const MOST: i32 = 7;
const WIDE: f32 = 206.0;
const SIDE: f32 = 124.0;
const NAME: f32 = 14.0;

/// Whether `inv` takes `it`, as the game has it (`inventory::add_item`): one stack of a
/// thing and no more, one of what is one of a kind, else a free place.
pub fn keep(inv: &ItemList, cap: usize, it: &NetItem) -> Keep {
    let same = inv.items.iter().find(|h| h.item.id == it.item.id);
    match same {
        Some(_) if it.item.lore != 0 => Keep::Have,
        Some(h) if it.item.max_stack >= 2 => if h.quantity < it.item.max_stack { Keep::Free } else { Keep::Stack },
        _ if inv.items.len() < cap => Keep::Free,
        _ => Keep::Full,
    }
}

/// Where a thing of that wear slot goes, as the character's window has it.
pub(super) fn place(wear: i64) -> Option<&'static str> {
    super::doll::PLACES.iter().find(|p| p.equip.iter().any(|&s| crate::inventory::can_wear_in(wear, s))).map(|p| p.name)
}

/// What it is, in a few words: where it is worn and from what level.
pub(super) fn about(it: &NetItem) -> String {
    let i = &it.item;
    match place(i.wear_slot) {
        Some(p) if i.level_req > 1 => format!("{p}, level {}", i.level_req),
        Some(p) => p.to_string(),
        None if crate::infotext::is_usable(it) => "Can be used".into(),
        None if it.quantity > 1 => format!("Stack of {}", it.quantity),
        None => "Item".into(),
    }
}

impl Loot {
    /// A corpse with `n` things in it opened, the window's corner put so that the
    /// first is under the mouse at `p`.
    pub fn open(&mut self, n: usize, p: Option<[f32; 2]>, now: i64) {
        self.rows = (n as i32).clamp(1, MOST);
        self.at = p.map(|p| [p[0] - EDGE - 70.0, p[1] - TITLE - GAP - ROW / 2.0]);
        (self.on, self.had, self.since) = (true, n > 0, now);
        (self.top, self.members_top, self.picked, self.all) = (0, 0, None, None);
        self.taking.clear();
    }

    /// Its room: the list, its foot, and whom to give to beside it.
    pub fn room(&self, master: bool) -> [f32; 2] {
        [WIDE + if master { SIDE + 10.0 } else { 0.0 }, self.rows.max(if master { 5 } else { 1 }) as f32 * (ROW + GAP) + GAP + 6.0 + FOOT]
    }

    pub fn waiting(&self, key: u32) -> bool {
        self.all.is_some() || self.taking.iter().any(|t| t.0 == key)
    }

    /// What has been answered, or never was, is waited for no longer.
    pub fn settle(&mut self, corpse: &ItemList, now: i64) {
        let there = |k: u32| corpse.items.iter().any(|i| i.inv_index == k);
        self.taking.retain(|t| there(t.0) && now - t.1 < WAIT);
        self.all = self.all.filter(|&at| now - at < WAIT);
        self.picked = self.picked.filter(|&k| there(k));
        self.had |= !corpse.items.is_empty();
    }

    /// The keys go a row down (1) or up.
    pub fn step(&mut self, corpse: &ItemList, d: i32) {
        let n = corpse.items.len() as i32;
        if n == 0 {
            return;
        }
        let at = self.picked.and_then(|k| corpse.items.iter().position(|i| i.inv_index == k));
        let to = match at {
            Some(i) => (i as i32 + d).rem_euclid(n),
            None if d > 0 => 0,
            None => n - 1,
        };
        self.picked = Some(corpse.items[to as usize].inv_index);
        self.top = self.top.clamp((to - self.rows + 1).max(0), to);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        let foot = p.h - FOOT_BUTTON;
        let list = [0.0, 0.0, WIDE, foot - 10.0];
        p.well(list);
        let rows = ((list[3] - GAP) / (ROW + GAP)) as i32;
        let n = s.corpse.items.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let w = WIDE - 2.0 * GAP - if self.most > 0 { 7.0 } else { 0.0 };
        for (k, it) in s.corpse.items.iter().skip(self.top as usize).take(rows.max(0) as usize).enumerate() {
            let at = [GAP, GAP + k as f32 * (ROW + GAP), w, ROW];
            let [x, y, _, _] = at;
            let key = it.inv_index;
            let (on, picked, asked) = (p.on(at), self.picked == Some(key), self.waiting(key));
            if picked {
                p.shape(Shape::Right, at, 0.0, [0.66, 0.47, 0.18, 0.62]);
                p.rect([x, y, 1.7, ROW], GOLD);
            }
            if on && !asked {
                p.rect(at, [BRONZE[0], BRONZE[1], BRONZE[2], 0.36]);
            }
            let hole = [x + 2.0, y + 2.3, 46.0, 22.4];
            p.slot(hole, (on || picked) && !asked);
            p.item((s.icon)(it), [hole[0] + 2.5, hole[1] + 3.3, 41.0, 15.8], if asked { 0.35 } else { 1.0 });
            let usable = it.item.wear_slot < 0 || (s.can_use)(it);
            if !usable {
                p.rect([hole[0] + 1.0, hole[1] + 1.0, hole[2] - 2.0, hole[3] - 2.0], [0.75, 0.08, 0.05, 0.30]);
            }
            if it.quantity > 1 {
                let q = it.quantity.to_string();
                let qw = p.width(0.50, &q);
                p.rect([hole[0] + hole[2] - qw - 5.4, hole[1] + hole[3] - 11.8, qw + 3.4, 9.6], [0.0, 0.0, 0.0, 0.72]);
                p.right(hole[0] + hole[2] - 3.8, hole[1] + hole[3] - 12.8, 0.50, GOLD, &q);
            }
            let tx = x + 53.0;
            let name = p.fit(0.58, &it.item.name, w - 57.0);
            p.text(tx, y + 1.0, 0.58, if asked { MUTED } else if on || picked { GOLD } else { WHITE }, &name);
            // what stops it, else what it is
            let what = about(it);
            let (word, ink) = match (s.keep)(it) {
                Keep::Full => ("No room in your bags".to_string(), RED),
                Keep::Have => ("You already have one".to_string(), RED),
                Keep::Stack => ("Your stack is full".to_string(), RED),
                Keep::Free if !usable || (it.item.wear_slot >= 0 && it.item.level_req > s.level) => (what, RED),
                Keep::Free => (what, DIM),
            };
            let tag = if it.item.no_trade != 0 { "No Trade" } else { "" };
            let gw = if tag.is_empty() { 0.0 } else { p.width(0.48, tag) + 6.0 };
            let word = p.fit(0.50, &word, w - 57.0 - gw);
            p.text(tx, y + 13.4, 0.50, if asked { MUTED } else { ink }, &word);
            if !tag.is_empty() {
                p.right(x + w - 3.0, y + 13.8, 0.48, if asked { MUTED } else { AMBER }, tag);
            }
            p.hit(at, Act::Loot(Do::Take(key)));
        }
        if n == 0 {
            p.middle(list, 0.58, MUTED, "Nothing left");
        }
        p.scroll(WIDE - 5.5, 2.0, list[3] - 4.0, rows, n, self.top);
        if let Some(members) = s.members {
            self.draw_members(p, [WIDE + 10.0, 0.0, p.w - WIDE - 10.0, foot - 10.0], members);
        }
        p.rule(0.0, foot - 4.0, p.w);
        // all of it, its key on it; the one the arrows are on takes the key
        let bw = 118.0;
        let r = [0.0, foot, bw, FOOT_BUTTON];
        if n == 0 || self.all.is_some() {
            p.idle(r, if n == 0 { "Take All" } else { "Taking..." });
        } else {
            let one = self.picked.is_some();
            let word = if one { "Take This" } else { "Take All" };
            p.button(r, "", true, if let Some(k) = self.picked { Act::Loot(Do::Take(k)) } else { Act::Loot(Do::All) });
            p.middle([r[0], r[1], bw - 16.0, r[3]], 0.57, [1.0, 0.95, 0.80, 1.0], word);
            let cap = [bw - 19.0, foot + 2.6, 13.0, FOOT_BUTTON - 5.2];
            p.shape(Shape::Round, cap, 2.0, [0.10, 0.085, 0.06, 1.0]);
            p.shape(Shape::Ring, cap, 2.0, [0.86, 0.67, 0.36, 0.9]);
            p.middle(cap, 0.50, WHITE, "E");
        }
        let (have, cap) = s.bags;
        let full = have >= cap;
        let count = format!("{have} / {cap}");
        if s.members.is_some() {
            p.button([p.w - 74.0, foot, 66.0, FOOT_BUTTON], "Abandon", false, Act::Loot(Do::Abandon));
        }
        let right = if s.members.is_some() { WIDE - 2.0 } else { p.w - 9.0 };
        p.right(right, foot + 2.8, 0.52, if full { RED } else { DIM }, &count);
        let cw = p.width(0.52, &count);
        p.right(right - cw - 4.0, foot + 2.8, 0.52, MUTED, "Bags");
    }

    /// Whom the thing picked may go to.
    fn draw_members(&mut self, p: &mut Pane, [x, y, w, h]: [f32; 4], members: &[(u32, String)]) {
        p.section(x, y, w, "Give it to");
        let list = [x, y + 15.5, w, h - 15.5];
        p.well(list);
        if self.picked.is_none() {
            for (i, l) in p.wrap(0.52, "Click something, then who it goes to.", w - 14.0).iter().enumerate() {
                p.text(x + 7.0, list[1] + 6.0 + i as f32 * 12.0, 0.52, MUTED, l);
            }
            return;
        }
        let rows = ((list[3] - 2.0) / NAME) as i32;
        let n = members.len() as i32;
        self.members_top = self.members_top.clamp(0, (n - rows).max(0));
        for (k, (id, name)) in members.iter().skip(self.members_top as usize).take(rows as usize).enumerate() {
            let at = [x + 1.0, list[1] + 1.0 + k as f32 * NAME, w - if n > rows { 8.0 } else { 2.0 }, NAME];
            let on = p.row(at, k, false);
            let s = p.fit(0.54, name, at[2] - 12.0);
            p.text(at[0] + 6.0, at[1] + 0.8, 0.54, if on { GOLD } else { WHITE }, &s);
            p.hit(at, Act::Loot(Do::Give(*id)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use net::dump::Item;

    fn it(key: u32, id: i64, n: i64, stack: i64, lore: i64) -> NetItem {
        NetItem { inv_index: key, quantity: n, equip_slot: -1, item: Item { id, name: format!("Thing {id}"), max_stack: stack, lore, wear_slot: -1, ..Default::default() }, ..Default::default() }
    }

    /// Room is a free place or a stack of the same with some left in it; one of a kind
    /// is not taken twice.
    #[test]
    fn what_cannot_be_taken_says_why() {
        let inv = ItemList { p04: 0, items: vec![it(1, 7, 18, 20, 0), it(2, 8, 1, 0, 1)] };
        assert_eq!(keep(&inv, 40, &it(3, 9, 1, 0, 0)), Keep::Free);
        assert_eq!(keep(&inv, 2, &it(3, 9, 1, 0, 0)), Keep::Full);
        assert_eq!(keep(&inv, 2, &it(3, 7, 4, 20, 0)), Keep::Free, "onto the stack");
        let full = ItemList { p04: 0, items: vec![it(1, 7, 20, 20, 0)] };
        assert_eq!(keep(&full, 40, &it(3, 7, 4, 20, 0)), Keep::Stack, "one stack is all there may be");
        assert_eq!(keep(&inv, 40, &it(3, 8, 1, 0, 1)), Keep::Have);
    }

    /// The first thing comes up under the pointer; the arrows go round the list and
    /// what is taken is let go of; an answer that never comes is asked for again.
    #[test]
    fn it_comes_up_under_the_mouse_and_keeps_its_place() {
        let mut l = Loot::default();
        let mut c = ItemList { p04: 0, items: (1..=9).map(|k| it(k, i64::from(k), 1, 0, 0)).collect() };
        l.open(c.items.len(), Some([300.0, 200.0]), 1000);
        let at = l.at.unwrap();
        let row = [at[1] + TITLE + GAP, at[1] + TITLE + GAP + ROW];
        assert!(at[0] + EDGE < 300.0 && row[0] < 200.0 && row[1] > 200.0, "{at:?}");
        assert_eq!(l.rows, MOST);
        l.step(&c, -1);
        assert_eq!((l.picked, l.top), (Some(9), 2));
        l.step(&c, 1);
        assert_eq!((l.picked, l.top), (Some(1), 0));
        l.taking.push((1, 1000));
        l.taking.push((2, 1000));
        c.items.remove(0);
        l.settle(&c, 1500);
        assert_eq!((l.picked, l.waiting(1), l.waiting(2)), (None, false, true));
        l.settle(&c, 1000 + WAIT);
        assert!(!l.waiting(2));
        assert_eq!(l.rows, MOST, "its foot stays where it was");
        l.open(0, None, 0);
        assert!(l.at.is_none() && !l.had);
    }
}

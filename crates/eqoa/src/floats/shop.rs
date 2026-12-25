//! A merchant's goods, beside the player's bags: each its picture, its name and what
//! it costs. What is carried is sold out of the bags (`Play::hand_over`).

use super::pane::{BRONZE, FOOT, FOOT_BUTTON, LINE, Pane};
use super::Act;
use crate::extras::field::Field;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::{ItemList, NetItem};

const RED: [f32; 4] = [1.0, 0.42, 0.34, 1.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// everything marked junk sold
    Junk,
    /// the bank's: tunar in and out, its page turned, something put up for auction
    Deposit,
    Withdraw,
    Page(i32),
    Auction,
}

#[derive(Default)]
pub struct Shop {
    pub field: Field,
    pub top: i32,
    pub most: i32,
    /// who it is, their greeting, and where they stand
    pub name: String,
    pub greeting: String,
    pub who: Option<u32>,
    /// where the player stood as it came up
    pub from: [f32; 3],
    /// when the last thing was asked of them
    pub asked: i64,
}

pub struct Said<'a> {
    pub wares: &'a ItemList,
    pub price: &'a dyn Fn(&NetItem) -> i64,
    pub icon: &'a dyn Fn(&NetItem) -> i64,
    pub can_use: &'a dyn Fn(&NetItem) -> bool,
    pub tunar: i64,
    pub busy: bool,
    /// Sell Junk under way: how many of how many
    pub selling: Option<(usize, usize)>,
    /// how much is marked junk, and what it fetches
    pub junk: (usize, i64),
    pub held: Option<usize>,
    pub now: i64,
}

const TILE: f32 = 27.0;
const GAP: f32 = 3.0;
/// A tile at least this wide.
const WIDE: f32 = 146.0;

/// So many tunar from `x`, the coin before them; where they end.
pub fn price(p: &mut Pane, x: f32, y: f32, scale: f32, n: i64, ink: [f32; 4]) -> f32 {
    let s = crate::extras::shelf::thousands(n);
    let cy = y + 11.4 * scale - 3.3;
    p.shape(Shape::Round, [x, cy, 6.6, 6.6], 3.3, [0.48, 0.33, 0.10, 1.0]);
    p.shape(Shape::Round, [x + 0.7, cy + 0.7, 5.2, 5.2], 2.6, [0.98, 0.78, 0.34, 1.0]);
    p.shape(Shape::Ring, [x + 1.6, cy + 1.6, 3.4, 3.4], 1.7, [0.62, 0.43, 0.13, 1.0]);
    p.text(x + 9.0, y, scale, ink, &s);
    x + 9.0 + p.width(scale, &s)
}

impl Shop {
    /// The wares as they are listed: what the search keeps, by their place.
    pub fn list(&self, wares: &ItemList) -> Vec<usize> {
        (0..wares.items.len()).filter(|&i| self.field.keeps(&wares.items[i].item.name)).collect()
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        let mut y = 0.0;
        // what they say, two lines of it at most
        let mut said = p.wrap(0.54, self.greeting.trim(), p.w - 6.0);
        said.retain(|l| !l.trim().is_empty());
        if said.len() > 2 {
            said.truncate(2);
            said[1].push_str("..");
        }
        for l in &said {
            p.text(2.0, y - 1.0, 0.54, DIM, l);
            y += 12.0;
        }
        if y > 0.0 {
            y += 3.0;
        }
        p.field(&mut self.field, [0.0, y, p.w, LINE], "Search these goods", s.now);
        y += LINE + 5.0;
        let list = self.list(s.wares);
        let h = p.h - FOOT - y;
        let w = p.w - 7.0;
        let cols = (((w + GAP) / (WIDE + GAP)) as i32).max(1);
        let rows = (((h + GAP) / (TILE + GAP)) as i32).max(1);
        let tw = (w - GAP * (cols - 1) as f32) / cols as f32;
        let all = (list.len() as i32 + cols - 1) / cols;
        self.most = (all - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        for (n, &i) in list.iter().enumerate().skip((self.top * cols) as usize).take((rows * cols) as usize) {
            let n = n as i32 - self.top * cols;
            let at = [(n % cols) as f32 * (tw + GAP), y + (n / cols) as f32 * (TILE + GAP), tw, TILE];
            let it = &s.wares.items[i];
            let on = p.on(at);
            p.rect(at, [0.0, 0.0, 0.0, 0.34]);
            p.rect([at[0], at[1] + TILE - 0.7, tw, 0.7], [0.80, 0.77, 0.68, 0.16]);
            if on {
                p.rect(at, [BRONZE[0], BRONZE[1], BRONZE[2], 0.27]);
            }
            let hole = [at[0] + 2.0, at[1] + 2.3, 46.0, 22.4];
            p.slot(hole, on);
            p.item((s.icon)(it), [hole[0] + 2.5, hole[1] + 3.3, 41.0, 15.8], if s.held == Some(i) { 0.35 } else { 1.0 });
            let usable = it.item.wear_slot < 0 || (s.can_use)(it);
            if !usable {
                p.rect([hole[0] + 1.0, hole[1] + 1.0, hole[2] - 2.0, hole[3] - 2.0], [0.75, 0.08, 0.05, 0.30]);
            }
            let x = at[0] + 53.0;
            let name = p.fit(0.55, &it.item.name, tw - 56.0);
            p.text(x, at[1] + 1.2, 0.55, if on { GOLD } else if usable { WHITE } else { RED }, &name);
            let cost = (s.price)(it);
            price(p, x, at[1] + 13.0, 0.54, cost, if cost > s.tunar { RED } else { GOLD });
            p.hit(at, Act::Ware(i));
        }
        if list.is_empty() {
            p.empty([0.0, y, p.w, h], if self.field.on() { "Nothing by that name" } else { "Nothing for sale. They will still buy from you." });
        }
        p.scroll(p.w - 4.0, y, rows as f32 * (TILE + GAP) - GAP, rows, all, self.top);
        let foot = p.h - FOOT_BUTTON;
        p.rule(0.0, foot - 4.0, p.w);
        let (word, may) = match (s.selling, s.junk.0) {
            (Some((n, of)), _) => (format!("Selling {n} of {of}"), false),
            (None, 0) => ("Sell Junk".to_string(), false),
            (None, n) => (format!("Sell Junk ({n})"), !s.busy),
        };
        let bw = p.width(0.55, &word) + 18.0;
        if may {
            p.button([0.0, foot, bw, FOOT_BUTTON], &word, true, Act::Shop(Do::Junk));
        } else {
            p.idle([0.0, foot, bw, FOOT_BUTTON], &word);
        }
        // what they have to spend
        let s1 = crate::extras::shelf::thousands(s.tunar);
        let tail = p.width(0.52, "tunar") + 4.0;
        let right = p.w - 9.0;
        p.right(right, foot + 2.6, 0.52, DIM, "tunar");
        let left = p.coins(right - tail, foot + 1.8, 0.60, s.tunar);
        let _ = s1;
        if s.junk.0 > 0 && s.selling.is_none() {
            let e = crate::extras::shelf::thousands(s.junk.1);
            if bw + 8.0 + 9.0 + p.width(0.54, &e) + 10.0 < left {
                price(p, bw + 7.0, foot + 2.2, 0.54, s.junk.1, DIM);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_keeps_the_wares_own_places() {
        let it = |n: &str| NetItem { item: net::dump::Item { name: n.into(), ..Default::default() }, ..Default::default() };
        let w = ItemList { p04: 0, items: vec![it("Bread"), it("Water Flask"), it("Brown Bread")] };
        let mut s = Shop::default();
        assert_eq!(s.list(&w), [0, 1, 2]);
        s.field.text = "bread".into();
        assert_eq!(s.list(&w), [0, 2]);
    }
}

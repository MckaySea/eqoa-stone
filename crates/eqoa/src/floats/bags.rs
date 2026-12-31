//! The bags: a cell for each thing carried, as many as the pack holds, with what
//! is worn left to the character window. The search narrows it as it is typed, the row
//! of stones under it to one kind of thing (`kinds`), and its orders are beside it
//! (`crate::bags::Sort`).

use super::kinds::{self, Kind, Sorting};
use super::pane::{LINE, Pane};
use super::Act;
use crate::bags::Sort;
use crate::extras::field::Field;
use crate::extras::marks::{self, Mark};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::{ItemList, NetItem};

#[derive(Default)]
pub struct Bags {
    pub field: Field,
    pub sorting: Sorting,
    /// the first line shown, and how far it goes
    pub top: i32,
    pub most: i32,
}

/// What the player's things are drawn from.
pub struct Things<'a> {
    pub inv: &'a ItemList,
    /// `inventory::item_icon`'s
    pub flags: u32,
    pub class: i64,
    pub race: i64,
    pub level: i64,
    /// the item in the hand, by its inventory id
    pub held: Option<u32>,
    /// what is in a trade, the same way
    pub lent: &'a [u32],
    pub now: i64,
}

const GAP: f32 = 2.5;
/// A cell's width at least, and its height for its width: an item's picture is
/// 114 by 44.
const CELL: f32 = 44.0;
const TALL: f32 = 0.50;
const FOOT: f32 = 20.0;

/// What is over the cells in a window `w` wide: the search's line, the kinds.
pub fn head(w: f32) -> f32 {
    LINE + 4.0 + kinds::tall(w) + kinds::UNDER
}

/// The columns, the rows shown and a cell's size in a room of `w` by `h`.
pub fn grid(w: f32, h: f32) -> (i32, i32, [f32; 2]) {
    let head = head(w);
    let w = w - 7.0;
    let cols = (((w + GAP) / (CELL + GAP)).floor() as i32).max(2);
    let cw = (w - GAP * (cols - 1) as f32) / cols as f32;
    let ch = cw * TALL;
    let rows = (((h - head - FOOT + GAP) / (ch + GAP)).floor() as i32).max(1);
    (cols, rows, [cw, ch])
}

/// The pack's things that are not worn, in the order the bags lay them.
pub fn carried(inv: &ItemList, sort: Sort, field: &Field) -> Vec<usize> {
    let mut list: Vec<usize> = crate::bags::order(inv, sort).into_iter().filter(|&i| inv.items[i].equip_slot == -1 && field.keeps(&inv.items[i].item.name)).collect();
    if sort == Sort::Type {
        kinds::by_kind(inv, &mut list);
    }
    list
}

/// Something worn or carried in its hollow: its picture, how many, its mark; red
/// over it where this character may not use it.
pub fn thing(p: &mut Pane, at: [f32; 4], it: &NetItem, t: &Things) {
    let [x, y, w, h] = at;
    let held = t.held == Some(it.inv_index) || t.lent.contains(&it.inv_index);
    let a = if held { 0.35 } else { 1.0 };
    // as large as it goes with its own shape
    let iw = (w - 5.0).min((h - 5.0) * 114.0 / 44.0);
    let ih = iw * 44.0 / 114.0;
    let id = crate::inventory::item_icon(it, t.flags);
    p.item(id, [x + (w - iw) / 2.0, y + (h - ih) / 2.0, iw, ih], a);
    if it.item.wear_slot >= 0 && !crate::inventory::can_use(it, t.class, t.race, t.level) {
        p.rect([x + 1.0, y + 1.0, w - 2.0, h - 2.0], [0.75, 0.08, 0.05, 0.30]);
    }
    if it.item.max_hp > 0 && (it.cur_hp as f32 / it.item.max_hp as f32) < 0.25 {
        // nearly broken
        p.rect([x + 3.0, y + h - 4.2, w - 6.0, 1.3], [0.95, 0.42, 0.14, 0.95]);
    }
    if it.quantity > 1 {
        let s = it.quantity.to_string();
        let sw = p.width(0.50, &s);
        p.rect([x + w - sw - 5.8, y + h - 12.2, sw + 3.4, 9.6], [0.0, 0.0, 0.0, 0.70]);
        p.right(x + w - 4.1, y + h - 13.2, 0.50, GOLD, &s);
    }
    match marks::of(&it.item.name) {
        Some(Mark::Junk) => p.shape(Shape::Round, [x + 3.4, y + 3.4, 4.6, 4.6], 2.3, [0.93, 0.50, 0.26, 1.0]),
        Some(Mark::Locked) => {
            p.shape(Shape::Ring, [x + 4.2, y + 2.8, 3.6, 4.4], 1.8, [0.55, 0.80, 1.0, 1.0]);
            p.rect([x + 3.4, y + 5.2, 5.2, 3.6], [0.55, 0.80, 1.0, 1.0]);
        }
        None => {}
    }
}

/// As tall as what is in them and what is free, until they are sized.
pub fn room(inv: &ItemList) -> [f32; 2] {
    let w = 306.0;
    let (cols, _, [_, ch]) = grid(w, 200.0);
    let worn = inv.items.iter().filter(|i| i.equip_slot != -1).count() as i32;
    let cells = (crate::inventory::pack_cap() as i32).max(inv.items.len() as i32) - worn;
    let rows = ((cells + cols - 1) / cols).clamp(3, 9);
    [w, head(w) + rows as f32 * (ch + GAP) - GAP + FOOT + 1.0]
}

/// The line at the foot of what holds things, `h` down: how full it is, `n` of `cap`,
/// and the tunar in it.
pub fn foot(p: &mut Pane, h: f32, n: usize, cap: usize, tunar: i64) {
    let y = h - 13.0;
    p.rule(0.0, h - 16.5, p.w);
    // how full they are, and red when there is little room left
    let full = n as f32 / cap.max(1) as f32;
    let count = format!("{n} / {cap}");
    // the money, clear of the corner; the word and then the gauge give way in a small one
    let s = crate::extras::shelf::thousands(tunar);
    let (room, cw, mw, tw) = (p.w - 9.0, p.width(0.54, &count), p.width(0.60, &s) + 11.0, p.width(0.52, "tunar") + 4.0);
    let word = cw + mw + tw + 9.0 <= room;
    let gauge = 65.0 + cw + mw + if word { tw } else { 0.0 } + 8.0 <= room;
    let bar = [1.0, y + 3.8, 58.0, 5.0];
    if gauge {
        p.rect([bar[0] - 0.7, bar[1] - 0.7, bar[2] + 1.4, bar[3] + 1.4], [0.0, 0.0, 0.0, 0.9]);
        let ink = if full >= 0.9 { [0.90, 0.28, 0.22, 1.0] } else { [0.82, 0.60, 0.20, 1.0] };
        p.rect([bar[0], bar[1], bar[2] * full.min(1.0), bar[3]], ink);
        p.rect([bar[0], bar[1], bar[2] * full.min(1.0), 1.6], [1.0, 1.0, 1.0, 0.22]);
    }
    let ink = if full >= 0.9 { [0.95, 0.42, 0.34, 1.0] } else { DIM };
    p.text(if gauge { bar[0] + bar[2] + 6.0 } else { 1.0 }, y, 0.54, ink, &count);
    let mut right = p.w - 9.0;
    if word {
        p.right(right, y + 0.3, 0.52, DIM, "tunar");
        right -= tw;
    }
    p.right(right, y - 0.6, 0.60, if tunar > 0 { GOLD } else { WHITE }, &s);
    let cx = right - mw;
    p.shape(Shape::Round, [cx, y + 2.4, 7.4, 7.4], 3.7, [0.48, 0.33, 0.10, 1.0]);
    p.shape(Shape::Round, [cx + 0.7, y + 3.1, 6.0, 6.0], 3.0, [0.98, 0.78, 0.34, 1.0]);
    p.shape(Shape::Ring, [cx + 1.8, y + 4.2, 3.8, 3.8], 1.9, [0.62, 0.43, 0.13, 1.0]);
}

impl Bags {
    pub fn draw(&mut self, p: &mut Pane, t: &Things, tunar: i64) {
        let sort = crate::settings::bag_sort();
        let words = kinds::BAGS.map(|b| b.1);
        let up = kinds::BAGS.iter().position(|b| b.0 == sort).unwrap_or(0);
        let kind = self.sorting.kind;
        let (cols, _, cell) = grid(p.w, p.h);
        let mut list = carried(t.inv, sort, &self.field);
        let n = kinds::count(t.inv, &list);
        list.retain(|&i| kind == Kind::All || Kind::of(&t.inv.items[i]) == kind);
        // free places only where the whole of it is shown in one piece
        let whole = kind == Kind::All && !self.field.on();
        let room = p.h - head(p.w) - FOOT;
        let parts = sort == Sort::Type && kind == Kind::All && kinds::parted(cell[1], room);
        let free = if whole && !parts { crate::inventory::pack_cap().saturating_sub(t.inv.items.len()) } else { 0 };
        let lines = kinds::lines(t.inv, &list, parts, free, cols as usize);
        let sw = kinds::order_box(p, &words, up, self.sorting.open);
        p.field(&mut self.field, [0.0, 0.0, p.w - sw - LINE - 6.0, LINE], &kinds::hint(kind, "Search your bags"), t.now);
        super::worth::button(p, p.w - sw - LINE - 3.0);
        kinds::row(p, LINE + 4.0, &n, kind);
        let head = head(p.w);
        if lines.is_empty() {
            kinds::nothing(p, head, self.field.on(), kind, "Nothing carried");
        }
        self.most = kinds::shelves(p, t, &lines, &mut self.top, [head, room], cell, Act::Item);
        foot(p, p.h, t.inv.items.len(), crate::inventory::pack_cap(), tunar);
        if self.sorting.open {
            kinds::order_list(p, &words, up, sw);
        }
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The room is filled across, whatever it is, and none of it runs off.
    #[test]
    fn the_grid_fills_its_room() {
        for (w, h) in [(306.0, 218.0), (146.0, 92.0), (520.0, 400.0), (201.0, 133.0)] {
            let (cols, rows, [cw, ch]) = grid(w, h);
            assert!(cols >= 2 && rows >= 1);
            assert!((cols as f32 * (cw + GAP) - GAP - (w - 7.0)).abs() < 0.01, "{w}");
            assert!(head(w) + rows as f32 * (ch + GAP) - GAP + FOOT <= h + 0.01, "{h}: {rows} of {ch}");
        }
        assert_eq!(grid(306.0, 218.0).0, 6);
    }

    /// What is worn is not in the bags; a search narrows them.
    #[test]
    fn worn_things_are_not_in_the_bags() {
        let it = |name: &str, equip: i64| NetItem { equip_slot: equip, item: net::dump::Item { name: name.into(), wear_slot: 1, ..Default::default() }, ..Default::default() };
        let inv = ItemList { items: vec![it("Iron Helm", 0), it("Bone Chips", -1), it("Iron Ring", -1)], ..Default::default() };
        let mut f = Field::default();
        assert_eq!(carried(&inv, Sort::Pack, &f), [1, 2]);
        assert_eq!(carried(&inv, Sort::Name, &f), [1, 2]);
        f.text = "iron".into();
        assert_eq!(carried(&inv, Sort::Pack, &f), [2]);
    }
}

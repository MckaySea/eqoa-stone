//! Class Mastery as a pop-up (the game's own page is `classmastery`, whose part and
//! rules this has): the points and the share of experience that goes to them, the
//! categories as tabs, their masteries in one list, and beside it all there is to
//! say of the one chosen: what it does, what it needs, what it costs.

use super::pane::{FOOT_BUTTON, Pane, TAB};
use super::Act;
use crate::classmastery::{MASTER_CLASS, Node, Part, STAT_NAMES, buy_all_plan, chain, same_chain};
use crate::skin::paint::{DIM, GOLD, WHITE};
use vi::ui::wide;

const GOOD: [f32; 4] = [0.50, 0.90, 0.55, 1.0];
const BAD: [f32; 4] = [0.95, 0.45, 0.40, 1.0];
const ROW: f32 = 15.5;
const LINE: f32 = 12.4;
/// The points' course over the tabs.
const TOP: f32 = 24.0;

/// A line of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    Head(&'static str),
    /// a mastery, by its id, and whether it is owned, to be had or locked
    One(i32, Kind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Owned,
    Open,
    Locked,
}

#[derive(Default)]
pub struct Mastery {
    pub tab: usize,
    pub top: i32,
    pub most: i32,
    /// what is said of the one chosen, as far down as it is read
    pub down: i32,
    pub deep: i32,
    pub chosen: Option<i32>,
    /// the one last asked about, so that one with no answer is not asked for ever
    asked: Option<i32>,
    /// the share as turned, until it is sent
    pub share: Option<i32>,
    /// it is to go as soon as nothing else is being waited for
    pub setting: bool,
    /// what was waited for a frame ago
    was: i32,
    /// as drawn
    pub list: Vec<Entry>,
}

/// What it says besides.
pub struct Said<'a> {
    pub tabs: &'a [String],
    pub level: i32,
    /// a run of purchases is under way
    pub running: bool,
}

/// A line of what is said of one.
enum Line {
    Words(String, [f32; 4]),
    Section(&'static str),
    Pair(String, String, [f32; 4]),
    Gap,
}

/// Category `tab`'s masteries: of each chain of ranks the highest owned, then the
/// lowest to be had, those locked last (`ClassMastery::select_category`).
pub fn list(part: &Part, tab: usize) -> Vec<Entry> {
    let sk = &part.skills;
    let mut lists = [Vec::new(), Vec::new()];
    let here = |known: bool, on: bool| (0..sk.len()).filter(move |&i| usize::from(sk[i].category) == tab && sk[i].on == on && (on || part.is_known(sk[i].id) == known)).collect::<Vec<_>>();
    lists[0] = here(true, true);
    lists[1] = [here(true, false), here(false, false)].concat();
    let mut owned = Vec::new();
    while let Some(c) = chain(sk, &mut lists[0]) {
        owned.push(Entry::One(sk[*c.last().unwrap()].id, Kind::Owned));
    }
    let (mut open, mut locked) = (Vec::new(), Vec::new());
    while let Some(c) = chain(sk, &mut lists[1]) {
        let id = sk[c[0]].id;
        if part.is_known(id) { open.push(Entry::One(id, Kind::Open)) } else { locked.push(Entry::One(id, Kind::Locked)) }
    }
    let mut out = Vec::new();
    for (head, v) in [("Available", open), ("Owned", owned), ("Locked", locked)] {
        if !v.is_empty() {
            out.push(Entry::Head(head));
            out.extend(v);
        }
    }
    out
}

fn text(w: &[u16]) -> String {
    String::from_utf16_lossy(w).trim().to_string()
}

impl Mastery {
    pub fn open(&mut self) {
        *self = Mastery { tab: self.tab, ..Default::default() };
    }

    fn kind(&self, id: i32) -> Option<Kind> {
        self.list.iter().find_map(|e| match e {
            Entry::One(i, k) if *i == id => Some(*k),
            _ => None,
        })
    }

    pub fn choose(&mut self, id: i32) {
        if self.chosen != Some(id) {
            (self.chosen, self.asked, self.down) = (Some(id), None, 0);
        }
    }

    pub fn go(&mut self, tab: usize) {
        *self = Mastery { tab, share: self.share, was: self.was, ..Default::default() };
    }

    /// The next one of the list chosen, `d` on.
    pub fn step(&mut self, d: i32) {
        let ids: Vec<(usize, i32)> = self.list.iter().enumerate().filter_map(|(i, e)| if let Entry::One(id, _) = e { Some((i, *id)) } else { None }).collect();
        if ids.is_empty() {
            return;
        }
        let at = ids.iter().position(|(_, id)| Some(*id) == self.chosen).map_or(if d > 0 { -1 } else { ids.len() as i32 }, |i| i as i32);
        let (row, id) = ids[(at + d).clamp(0, ids.len() as i32 - 1) as usize];
        self.choose(id);
        let rows = self.list.len() as i32 - self.most;
        // the heading over the first of them with it
        let from = if row > 0 && matches!(self.list[row - 1], Entry::Head(_)) { row - 1 } else { row };
        self.top = self.top.clamp((row as i32 - rows + 1).max(0), from as i32).clamp(0, self.most);
    }

    /// The list as it is now, and the one chosen kept through a purchase: its next
    /// rank where it has gone up one. What is to be asked of the server about it.
    pub fn settle(&mut self, part: &Part, running: bool) -> Option<i32> {
        self.list = list(part, self.tab);
        let done = self.was != 0 && part.pending == 0;
        let changed = done && matches!(self.was, 2 | 3 | 4);
        let bought = done && self.was == 2;
        self.was = if running { 2 } else { part.pending };
        if done && self.was == 0 {
            if changed {
                self.asked = None;
            }
            // a rank just bought gives way to the next one, where there is one to buy
            if let Some(id) = self.chosen.filter(|&id| self.kind(id).is_none_or(|k| bought && k == Kind::Owned)) {
                let of = |open: bool| self.list.iter().find_map(|e| match e {
                    Entry::One(i, k) if (!open || *k == Kind::Open) && same_chain(&part.skills, *i, id) => Some(*i),
                    _ => None,
                });
                self.chosen = of(true).or_else(|| of(false));
                self.down = 0;
            }
        }
        if self.chosen.is_none() {
            self.chosen = self.list.iter().find_map(|e| if let Entry::One(id, _) = e { Some(*id) } else { None });
        }
        let id = self.chosen.filter(|_| part.pending == 0 && !running)?;
        if self.asked == Some(id) {
            return None;
        }
        self.asked = Some(id);
        Some(id)
    }

    /// The node of the one chosen, once it is here.
    pub fn node<'a>(&self, part: &'a Part) -> Option<&'a Node> {
        part.node.as_ref().filter(|n| Some(n.x08) == self.chosen)
    }

    /// What may be done with it: bought, with every rank after it that the points
    /// pay for, or taken off.
    pub fn may(&self, part: &Part) -> [bool; 3] {
        let (Some(id), Some(n)) = (self.chosen, self.node(part)) else { return [false; 3] };
        let Some(s) = part.find(id).map(|k| &part.skills[k]) else { return [false; 3] };
        if part.pending != 0 {
            return [false; 3];
        }
        let buy = !s.on && part.is_known(id) && i64::from(s.cost) <= part.m.x0c;
        [buy, buy && n.x10 != MASTER_CLASS && buy_all_plan(&part.skills, id, part.m.x0c).len() > 1, s.on]
    }

    fn lines(&self, p: &Pane, w: f32, part: &Part, level: i32) -> Vec<Line> {
        let Some(n) = self.node(part) else { return Vec::new() };
        let mut out = Vec::new();
        let words = |out: &mut Vec<Line>, s: &str, c: [f32; 4]| out.extend(p.wrap(0.54, s, w).into_iter().map(|l| Line::Words(l, c)));
        let known = part.is_known(n.x08);
        let body = text(&n.text);
        if !body.is_empty() && known {
            words(&mut out, &body, WHITE);
            out.push(Line::Gap);
        }
        // what it needs, met or not
        let mut need = Vec::new();
        let check = |ok: bool| if ok { GOOD } else { BAD };
        if n.x11 > 1 {
            need.push(Line::Pair("Level".into(), n.x11.to_string(), check(level >= i32::from(n.x11))));
        }
        if n.x18 > 0 {
            need.push(Line::Pair("Points spent".into(), n.x18.to_string(), check(part.m.x10 >= i64::from(n.x18))));
        }
        for (i, &v) in n.mins.iter().enumerate().filter(|(_, v)| **v != 0) {
            need.push(Line::Pair(STAT_NAMES[i].into(), v.to_string(), check(i64::from(part.base[i]) + part.m.stats[i] >= i64::from(v))));
        }
        for l in &n.lines {
            need.push(Line::Words(text(l), DIM));
        }
        let locked = !known && part.find(n.x08).is_some_and(|k| !part.skills[k].on);
        if locked && !need.is_empty() {
            out.push(Line::Section("Requires"));
            out.append(&mut need);
            out.push(Line::Gap);
        }
        if !n.reqs.is_empty() && known {
            out.push(Line::Section("Changes"));
            for &(stat, v) in &n.reqs {
                let Some(name) = STAT_NAMES.get(usize::from(stat)) else { continue };
                out.push(Line::Pair((*name).into(), format!("{v:+}"), if v < 0 { BAD } else { GOOD }));
            }
            out.push(Line::Gap);
        }
        for (head, adds) in [("Adds", true), ("Takes away", false)] {
            let v: Vec<_> = n.entries.iter().filter(|e| (e.1 == 1) == adds).collect();
            if !v.is_empty() && (known || !adds) {
                out.push(Line::Section(head));
                for (t, _) in v {
                    words(&mut out, &text(t), if adds { GOLD } else { BAD });
                }
                out.push(Line::Gap);
            }
        }
        if !need.is_empty() {
            out.push(Line::Section("Requires"));
            out.append(&mut need);
        }
        while matches!(out.last(), Some(Line::Gap)) {
            out.pop();
        }
        out
    }

    pub fn draw(&mut self, p: &mut Pane, part: &Part, s: &Said) {
        // the points
        let n = part.m.x0c;
        let big = n.to_string();
        p.bold(1.0, -1.6, 0.86, GOLD, &big);
        let x = p.bold_width(0.86, &big) + 6.0;
        let free = if n == 1 { "point to spend" } else { "points to spend" };
        p.text(x, 2.6, 0.54, WHITE, free);
        p.text(x + p.width(0.54, free) + 8.0, 3.0, 0.50, DIM, &format!("{} spent", part.m.x10));
        // the share of experience that goes to them
        let now = part.m.x08 as i32;
        let share = self.share.unwrap_or(now);
        let set = share != now;
        let mut x = p.w - if set { 32.0 } else { 0.0 };
        if set {
            p.button([x + 4.0, 0.0, 28.0, 15.0], "Set", true, Act::SetShare);
        }
        x -= 13.0;
        p.button([x, 0.0, 13.0, 15.0], "+", false, Act::Share(5));
        x -= 31.0;
        p.hollow([x, 0.0, 30.0, 15.0], set, false);
        p.middle([x, 0.0, 30.0, 15.0], 0.56, if set { GOLD } else { WHITE }, &format!("{share}%"));
        x -= 14.0;
        p.button([x, 0.0, 13.0, 15.0], "-", false, Act::Share(-5));
        p.right(x - 5.0, 1.8, 0.50, DIM, "Experience to mastery");
        // the categories
        let foot = p.h - FOOT_BUTTON;
        let y = TOP + TAB;
        let h = foot - 6.0 - y;
        let lw = (p.w * 0.46).floor();
        let (left, right) = ([0.0, y, lw, h], [lw + 5.0, y, p.w - lw - 5.0, h]);
        p.well(left);
        p.well(right);
        p.tabs(TOP, p.w, s.tabs, self.tab);
        // the list
        let (y0, room) = (y + 1.4, h - 2.8);
        let rows = (room / ROW).floor().max(1.0) as i32;
        let n = self.list.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let w = lw - 3.0 - if self.most > 0 { 6.0 } else { 0.0 };
        for (r, (i, e)) in self.list.iter().enumerate().skip(self.top as usize).take(rows as usize).enumerate() {
            let ry = y0 + r as f32 * ROW;
            match *e {
                Entry::Head(word) => p.section(6.0, ry + 1.2, w - 9.0, word),
                Entry::One(id, kind) => {
                    let Some(k) = part.find(id) else { continue };
                    let at = [1.5, ry, w, ROW];
                    let chosen = self.chosen == Some(id);
                    let on = p.row(at, i, chosen);
                    let (name, side, ink) = match kind {
                        Kind::Owned => (text(&part.skills[k].name), String::new(), GOOD),
                        Kind::Open => (text(&part.skills[k].name), part.skills[k].cost.to_string(), if i64::from(part.skills[k].cost) <= part.m.x0c { GOLD } else { BAD }),
                        Kind::Locked => ("???".to_string(), "Locked".to_string(), [0.50, 0.49, 0.46, 1.0]),
                    };
                    let sw = if kind == Kind::Owned { 10.0 } else { p.width(0.52, &side) };
                    let c = if on || chosen { GOLD } else if kind == Kind::Locked { [0.56, 0.55, 0.52, 1.0] } else { WHITE };
                    let s = p.fit(0.56, &name, w - sw - 18.0);
                    p.text(8.0, ry + 1.4, 0.56, c, &s);
                    if kind == Kind::Owned {
                        let t = |u: f32, v: f32| [w - 12.0 + 8.0 * u, ry + 3.8 + 8.0 * v];
                        p.poly([t(0.10, 0.50), t(0.24, 0.36), t(0.46, 0.64), t(0.40, 0.88)], GOOD);
                        p.poly([t(0.40, 0.88), t(0.38, 0.62), t(0.84, 0.06), t(0.98, 0.20)], GOOD);
                    } else {
                        p.right(w - 4.0, ry + 1.8, 0.52, ink, &side);
                    }
                    p.hit(at, Act::Skill(id));
                }
            }
        }
        if self.list.is_empty() {
            p.empty(left, if part.pending == 4 { "Asking the masters..." } else { "Nothing of this kind." });
        }
        p.scroll(lw - 5.5, y0, room, rows, n, self.top);
        // the one chosen
        let kind = self.chosen.and_then(|id| self.kind(id));
        match (self.node(part), kind) {
            (Some(node), Some(kind)) => {
                let title = if kind == Kind::Locked { "Not Yet Yours".to_string() } else { text(&node.title) };
                let title = if title.is_empty() { text(&node.name) } else { title };
                let (x, w) = (right[0] + 7.0, right[2] - 14.0);
                let t = p.fit_bold(0.66, &title, w);
                p.bold(x, y + 2.6, 0.66, GOLD, &t);
                let (word, ink) = match kind {
                    Kind::Owned => ("Yours".to_string(), GOOD),
                    Kind::Open => {
                        let cost = self.chosen.and_then(|id| part.find(id)).map_or(0, |k| part.skills[k].cost);
                        (if cost == 1 { "Costs 1 point".to_string() } else { format!("Costs {cost} points") }, if i64::from(cost) <= part.m.x0c { DIM } else { BAD })
                    }
                    Kind::Locked => ("Meet what it requires to see what it is".to_string(), DIM),
                };
                let said = p.fit(0.50, &word, w);
                p.text(x, y + 17.0, 0.50, ink, &said);
                p.rule(x, y + 30.5, w);
                let lines = self.lines(p, w - 6.0, part, s.level);
                let top = y + 34.0;
                let fits = ((y + h - 4.0 - top) / LINE).floor().max(1.0) as i32;
                self.deep = (lines.len() as i32 - fits).max(0);
                self.down = self.down.clamp(0, self.deep);
                for (r, l) in lines.iter().skip(self.down as usize).take(fits as usize).enumerate() {
                    let ly = top + r as f32 * LINE;
                    match l {
                        Line::Words(s, c) => p.text(x, ly, 0.54, *c, s),
                        Line::Section(word) => p.section(x, ly, w - 6.0, word),
                        Line::Pair(a, b, c) => {
                            p.text(x, ly, 0.52, DIM, a);
                            p.right(x + w * 0.72, ly, 0.54, *c, b);
                        }
                        Line::Gap => {}
                    }
                }
                if self.deep > 0 {
                    // read on with the wheel
                    let t = self.down as f32 / self.deep as f32;
                    let (sx, sy, sh) = (right[0] + right[2] - 5.0, top, fits as f32 * LINE);
                    let thumb = (sh * fits as f32 / lines.len() as f32).max(12.0);
                    p.rect([sx, sy, 3.0, sh], [0.0, 0.0, 0.0, 0.5]);
                    p.rect([sx, sy + (sh - thumb) * t, 3.0, thumb], [0.66, 0.58, 0.42, 1.0]);
                }
            }
            (None, Some(_)) => p.empty(right, "..."),
            _ => {}
        }
        // what may be done with it
        let [buy, all, off] = self.may(part);
        let mut v = Vec::new();
        if kind == Some(Kind::Owned) {
            v.push(("Remove".to_string(), false, off.then_some(Act::Unlearn)));
        } else {
            if all {
                v.push(("Buy All Ranks".to_string(), false, Some(Act::BuyAll)));
            }
            v.push(("Buy".to_string(), buy, buy.then_some(Act::Buy)));
        }
        p.buttons(foot, &[], &v);
        let said = match (s.running, part.pending) {
            (true, _) | (_, 2) => "Buying...",
            (_, 1) => "Setting the share...",
            (_, 3) => "Removing...",
            _ => "",
        };
        p.text(1.0, foot + 2.0, 0.54, GOLD, said);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn read(&mut self, d: i32) {
        self.down = (self.down + d).clamp(0, self.deep);
    }
}


/// Whether `s` is nothing but room, for the tabs a server leaves unnamed.
pub fn named(s: &str, n: usize) -> String {
    const NAMES: [&str; 5] = ["General", "Combat", "Magic", "Class", "Master Class"];
    if s.trim().is_empty() || wide(s).is_empty() { NAMES[n.min(4)].to_string() } else { s.trim().to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classmastery::Skill;

    fn skill(id: i32, parent: i32, on: bool, known: i32, cost: i32) -> Skill {
        Skill { x00: id, on, known, id, parent, category: 0, cost, name: wide(&format!("Rank {id}")) }
    }

    fn node(id: i32) -> Node {
        Node { x08: id, title: wide("A rank"), ..Default::default() }
    }

    /// Of each chain the highest rank owned and the lowest to be had, the locked
    /// ones last; a rank bought is followed to the next.
    #[test]
    fn a_rank_bought_is_followed_to_the_next() {
        let mut part = Part { skills: vec![skill(1, 0, true, 1, 1), skill(2, 1, false, 1, 2), skill(3, 2, false, 0, 3), skill(9, 0, false, 0, 1)], ..Default::default() };
        part.m.x0c = 5;
        let mut m = Mastery::default();
        assert_eq!(m.settle(&part, false), Some(2), "the first of the list is asked about");
        assert_eq!(m.list, [Entry::Head("Available"), Entry::One(2, Kind::Open), Entry::Head("Owned"), Entry::One(1, Kind::Owned), Entry::Head("Locked"), Entry::One(9, Kind::Locked)]);
        assert_eq!(m.settle(&part, false), None, "once");
        assert_eq!(m.may(&part), [false; 3], "nothing before its answer");
        part.node = Some(node(2));
        assert_eq!(m.may(&part), [true, true, false], "it and the one after it");
        // bought: the next rank is known now, and is the one chosen
        part.pending = 2;
        assert_eq!(m.settle(&part, false), None);
        part.pending = 0;
        (part.skills[1].on, part.skills[2].known, part.m.x0c) = (true, 1, 3);
        assert_eq!(m.settle(&part, false), Some(3));
        assert_eq!(m.chosen, Some(3));
        part.node = Some(node(3));
        assert_eq!(m.may(&part), [true, false, false]);
        part.m.x0c = 2;
        assert_eq!(m.may(&part), [false; 3], "too dear");
        m.step(1);
        assert_eq!(m.settle(&part, false), Some(2), "the one owned");
        part.node = Some(node(2));
        assert_eq!(m.may(&part), [false, false, true]);
        m.step(1);
        assert_eq!(m.chosen, Some(9));
        m.step(1);
        assert_eq!(m.chosen, Some(9), "no further than the last");
    }
}

//! The windows of people: friends, the ignored, the guild, who is about and who a
//! group search found (`group`). A row
//! each, sorted by the heading clicked, narrowed as the search is typed; what may
//! be done with the one chosen along the foot. A right click has the player's menu
//! (`extras::actions`), a double click a message to them.

use super::pane::{BRONZE, FOOT_BUTTON, HEAD, LINE, Pane};
use super::{Act, Win};
use crate::extras::field::Field;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

/// What a button does to the one chosen, or to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Message,
    Invite,
    Befriend,
    Remove,
    Promote,
    Demote,
    Add,
    Recruit,
    Refresh,
    /// Find a Guild, and on it who has applied to the player's own (`guilds`)
    Find,
    Applicants,
    /// the Group Finder, on a server that has one (`grouper`)
    Finder,
}

impl Deed {
    fn word(self, w: Win) -> &'static str {
        match self {
            Deed::Message => "Message",
            Deed::Invite => "Invite",
            Deed::Befriend => "Add Friend",
            Deed::Remove if w == Win::Guild => "Kick",
            Deed::Remove => "Remove",
            Deed::Promote => "Promote",
            Deed::Demote => "Demote",
            Deed::Add if w == Win::Ignore => "Ignore Someone",
            Deed::Add => "Add a Friend",
            Deed::Recruit => "Recruit",
            Deed::Refresh => "Refresh",
            Deed::Find => crate::guildfinder::TITLE,
            Deed::Applicants => "Applicants",
            Deed::Finder => crate::groupfinder::TITLE,
        }
    }

    /// Done to a row, not to the list.
    pub fn needs_one(self) -> bool {
        !matches!(self, Deed::Add | Deed::Recruit | Deed::Refresh | Deed::Find | Deed::Applicants | Deed::Finder)
    }
}

/// A window's buttons, left to right.
pub fn deeds(w: Win) -> &'static [Deed] {
    match w {
        Win::Friends => &[Deed::Message, Deed::Invite, Deed::Remove, Deed::Add],
        Win::Ignore => &[Deed::Remove, Deed::Add],
        Win::Guild => &[Deed::Message, Deed::Invite, Deed::Promote, Deed::Demote, Deed::Remove, Deed::Recruit, Deed::Find],
        Win::Who => &[Deed::Message, Deed::Invite, Deed::Befriend, Deed::Refresh],
        Win::Group => &[Deed::Message, Deed::Invite, Deed::Befriend, Deed::Finder],
        _ => &[],
    }
}

/// A cell: its word and what it sorts by.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell(pub String, pub i64);

/// Someone.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub id: u32,
    pub name: String,
    pub here: bool,
    pub cells: Vec<Cell>,
    /// which of the window's deeds may be done to them
    pub may: Vec<Deed>,
}

/// The headings after the name, and how wide each is for its share of the room.
pub fn heads(w: Win) -> &'static [(&'static str, f32)] {
    match w {
        Win::Friends => &[("Lv", 0.11), ("Class", 0.26), ("Guild", 0.30)],
        Win::Guild => &[("Lv", 0.11), ("Class", 0.27), ("Rank", 0.26)],
        Win::Who | Win::Group => &[("Lv", 0.12), ("Class", 0.28), ("Race", 0.26)],
        _ => &[],
    }
}

pub struct Roster {
    pub field: Field,
    pub top: i32,
    pub most: i32,
    /// the heading sorted by (0 the name), and largest first
    pub sort: usize,
    pub down: bool,
    pub chosen: Option<String>,
    /// as drawn
    pub lines: Vec<Line>,
    /// buttons there is no use for now: not drawn
    pub without: Vec<Deed>,
    /// an officer's way to who has applied to the guild, how many where that is known: a
    /// button beside the search, as the foot is full
    pub applied: Option<usize>,
}

impl Default for Roster {
    fn default() -> Self {
        Roster { field: Field::default(), top: 0, most: 0, sort: 0, down: false, chosen: None, lines: Vec::new(), without: Vec::new(), applied: None }
    }
}

const ROW: f32 = 15.5;

impl Roster {
    /// Those kept, in order: the ones here first, then by the heading.
    fn sorted(&self, mut v: Vec<Line>) -> Vec<Line> {
        v.retain(|l| self.field.keeps(&l.name));
        v.sort_by(|a, b| {
            let by = match self.sort {
                0 => std::cmp::Ordering::Equal,
                n => {
                    let key = |l: &Line| l.cells.get(n - 1).map(|c| (c.1, c.0.to_lowercase()));
                    key(a).cmp(&key(b))
                }
            };
            let name = a.name.to_lowercase().cmp(&b.name.to_lowercase());
            let by = by.then(name);
            b.here.cmp(&a.here).then(if self.down { by.reverse() } else { by })
        });
        v
    }

    /// Heading `n` clicked: sorted by it, or the other way round.
    pub fn sort_by(&mut self, n: usize) {
        if self.sort == n {
            self.down = !self.down;
        } else {
            // a level's largest first
            (self.sort, self.down) = (n, n == 1);
        }
        self.top = 0;
    }

    pub fn one(&self) -> Option<&Line> {
        self.lines.iter().find(|l| Some(&l.name) == self.chosen.as_ref())
    }

    /// `empty`: what is said where there is no one; `above`: over the list (the
    /// guild's message of the day).
    pub fn draw(&mut self, p: &mut Pane, w: Win, all: Vec<Line>, empty: &str, above: &str, now: i64) {
        self.lines = self.sorted(all);
        if self.one().is_none() {
            self.chosen = None;
        }
        let mut y = 0.0;
        // what the group search finds is narrowed by what is asked for
        if w != Win::Group {
            let mut room = p.w;
            if let Some(n) = self.applied {
                let word = if n > 0 { format!("Applicants ({n})") } else { Deed::Applicants.word(w).to_string() };
                let bw = p.width(0.55, &word) + 16.0;
                room -= bw + 4.0;
                p.button([room + 4.0, 0.0, bw, LINE], &word, n > 0, Act::Deed(Deed::Applicants));
            }
            p.field(&mut self.field, [0.0, 0.0, room, LINE], "Search by name", now);
            y = LINE + 4.0;
        }
        if !above.is_empty() {
            let r = [0.0, y, p.w, 16.0];
            p.rect(r, [0.0, 0.0, 0.0, 0.28]);
            p.rect([0.0, y, 1.6, 16.0], BRONZE);
            let s = p.fit(0.54, above, p.w - 12.0);
            p.text(7.0, y + 1.8, 0.54, [0.92, 0.82, 0.58, 1.0], &s);
            y += 20.0;
        }
        let foot = p.h - FOOT_BUTTON;
        let well = [0.0, y + HEAD, p.w, foot - 6.0 - y - HEAD];
        p.well(well);
        let (y0, list_h) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (list_h / ROW).floor().max(1.0) as i32;
        let n = self.lines.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let room = p.w - 3.0 - if self.most > 0 { 6.0 } else { 0.0 };
        // the headings
        let heads = heads(w);
        let first = 1.0 - heads.iter().map(|h| h.1).sum::<f32>();
        let mut at = vec![("Name", 0.0, first * p.w)];
        for &(word, part) in heads {
            let x = at.last().map_or(0.0, |c| c.1 + c.2);
            at.push((word, x, part * p.w));
        }
        p.heads([0.0, y, p.w, HEAD], &at, self.sort, self.down);
        for (r, (i, l)) in self.lines.iter().enumerate().skip(self.top as usize).take(rows as usize).enumerate() {
            let ry = y0 + r as f32 * ROW;
            let rect = [1.5, ry, room, ROW];
            let chosen = Some(&l.name) == self.chosen.as_ref();
            let on = p.row(rect, i, chosen);
            let ink = match (l.here, on || chosen) {
                (_, true) => GOLD,
                (true, _) => WHITE,
                _ => [0.50, 0.50, 0.49, 1.0],
            };
            let dot = matches!(w, Win::Friends | Win::Guild);
            if dot {
                p.shape(Shape::Round, [6.0, ry + 5.2, 5.0, 5.0], 2.5, [0.0, 0.0, 0.0, 0.8]);
                p.shape(Shape::Round, [6.7, ry + 5.9, 3.6, 3.6], 1.8, if l.here { [0.35, 0.85, 0.40, 1.0] } else { [0.34, 0.34, 0.33, 1.0] });
            }
            let nx = if dot { 14.0 } else { 6.5 };
            let s = p.fit(0.58, &l.name, at[0].2 - nx - 4.0);
            p.text(nx, ry + 1.2, 0.58, ink, &s);
            for (c, &(_, x, cw)) in l.cells.iter().zip(&at[1..]) {
                let s = p.fit(0.54, &c.0, (cw - 8.0).min(room - x - 4.0));
                p.text(x + 5.0, ry + 1.6, 0.54, if l.here { DIM } else { [0.44, 0.44, 0.43, 1.0] }, &s);
            }
            p.hit(rect, Act::Person(i));
        }
        if self.lines.is_empty() {
            p.empty(well, if self.field.on() { "No one by that name." } else { empty });
        }
        p.scroll(p.w - 5.5, y0, list_h, rows, n, self.top);
        // what may be done, and what is done to the list at the right
        let may = |d: Deed| !d.needs_one() || self.one().is_some_and(|l| l.may.contains(&d));
        let of = |one: bool| deeds(w).iter().filter(|d| d.needs_one() == one && !self.without.contains(d)).map(|&d| (d.word(w).to_string(), false, may(d).then_some(Act::Deed(d)))).collect::<Vec<_>>();
        p.buttons(foot, &of(true), &of(false));
    }

    /// The next one chosen, `d` on.
    pub fn step(&mut self, d: i32) {
        let n = self.lines.len() as i32;
        if n == 0 {
            return;
        }
        let at = self.lines.iter().position(|l| Some(&l.name) == self.chosen.as_ref()).map_or(if d > 0 { -1 } else { n }, |i| i as i32);
        let to = (at + d).clamp(0, n - 1);
        self.chosen = Some(self.lines[to as usize].name.clone());
        let rows = n - self.most;
        self.top = self.top.clamp((to - rows + 1).max(0), to).min(self.most);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str, here: bool, level: i64) -> Line {
        Line { id: 0, name: name.into(), here, cells: vec![Cell(level.to_string(), level)], may: Vec::new() }
    }

    fn names(v: &[Line]) -> Vec<&str> {
        v.iter().map(|l| l.name.as_str()).collect()
    }

    /// Who is here comes first whatever the order; a level's largest first, the
    /// same heading again the other way.
    #[test]
    fn the_ones_here_come_first() {
        let all = || vec![line("Bo", false, 60), line("ann", true, 9), line("Cid", true, 40), line("Abe", false, 2)];
        let mut r = Roster::default();
        assert_eq!(names(&r.sorted(all())), ["ann", "Cid", "Abe", "Bo"]);
        r.sort_by(1);
        assert_eq!(names(&r.sorted(all())), ["Cid", "ann", "Bo", "Abe"]);
        r.sort_by(1);
        assert_eq!(names(&r.sorted(all())), ["ann", "Cid", "Abe", "Bo"]);
        r.field.text = "b".into();
        assert_eq!(names(&r.sorted(all())), ["Abe", "Bo"]);
    }
}

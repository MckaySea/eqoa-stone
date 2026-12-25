//! The factions as a pop-up (the game's own page is `faction`, ten at a time): all
//! of them in one list, found by name, in order of their names or of how they
//! stand, each a bar from its middle and the word the game has for it. One may be
//! followed on the HUD (`factiontrack`).

use super::pane::{FOOT_BUTTON, HEAD, LINE, Pane};
use super::Act;
use crate::extras::field::Field;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Default)]
pub struct Standings {
    pub field: Field,
    /// as read, in the server's order
    pub all: Vec<(String, i32)>,
    /// the pages read, and how many there are
    pub read: i32,
    pub pages: i32,
    pub top: i32,
    pub most: i32,
    /// by name (0) or by standing (1), the other way about
    pub sort: usize,
    pub down: bool,
    pub chosen: Option<String>,
    /// as drawn
    pub shown: Vec<(String, i32)>,
}

/// More pages than this are not asked for.
const MOST_PAGES: i32 = 60;
const ROW: f32 = 16.5;

/// The word for a standing, and its colour: the target box's own seven
/// (WORDS.TXT 440 to 446) at the faction window's own edges.
pub fn word(v: i32) -> (&'static str, [f32; 4]) {
    match v {
        ..=-701 => ("Aggressive", [1.0, 0.32, 0.27, 1.0]),
        -700..=-350 => ("Dubious", [1.0, 0.50, 0.36, 1.0]),
        -349..=-151 => ("Cautious", [0.96, 0.74, 0.44, 1.0]),
        -150..=150 => ("Neutral", [0.86, 0.84, 0.76, 1.0]),
        151..=349 => ("Friendly", [0.62, 0.82, 1.0, 1.0]),
        350..=699 => ("Warm", [0.46, 0.74, 1.0, 1.0]),
        _ => ("Allied", [0.48, 0.92, 0.58, 1.0]),
    }
}

impl Standings {
    /// A page the server sent taken in: the next one to ask for, while there is one.
    pub fn take(&mut self, page: i32, pages: i32, list: &[(Vec<u16>, i32)]) -> Option<i32> {
        if page == 0 {
            self.all.clear();
            self.read = 0;
        }
        if page != self.read {
            return None;
        }
        self.all.extend(list.iter().map(|(n, v)| (String::from_utf16_lossy(n).trim().to_string(), *v)));
        (self.read, self.pages) = (page + 1, pages.clamp(0, MOST_PAGES));
        (self.read < self.pages).then_some(self.read)
    }

    /// Asked for afresh.
    pub fn begin(&mut self) {
        *self = Standings { sort: self.sort, down: self.down, pages: -1, ..Default::default() };
    }

    fn sorted(&self) -> Vec<(String, i32)> {
        let mut v: Vec<_> = self.all.iter().filter(|(n, _)| self.field.keeps(n)).cloned().collect();
        v.sort_by(|a, b| {
            let name = a.0.to_lowercase().cmp(&b.0.to_lowercase());
            let by = if self.sort == 1 { b.1.cmp(&a.1).then(name) } else { name };
            if self.down { by.reverse() } else { by }
        });
        v
    }

    pub fn sort_by(&mut self, n: usize) {
        (self.sort, self.down) = (n, self.sort == n && !self.down);
        self.top = 0;
    }

    /// The next one chosen, `d` on.
    pub fn step(&mut self, d: i32) {
        let n = self.shown.len() as i32;
        if n == 0 {
            return;
        }
        let at = self.shown.iter().position(|(n, _)| Some(n) == self.chosen.as_ref()).map_or(if d > 0 { -1 } else { n }, |i| i as i32);
        let to = (at + d).clamp(0, n - 1);
        self.chosen = Some(self.shown[to as usize].0.clone());
        let rows = n - self.most;
        self.top = self.top.clamp((to - rows + 1).max(0), to).min(self.most);
    }

    /// `followed`: the one on the HUD, if any.
    pub fn draw(&mut self, p: &mut Pane, followed: &str, now: i64) {
        p.field(&mut self.field, [0.0, 0.0, p.w, LINE], "Search factions", now);
        self.shown = self.sorted();
        let y = LINE + 4.0;
        let foot = p.h - FOOT_BUTTON;
        let well = [0.0, y + HEAD, p.w, foot - 6.0 - y - HEAD];
        p.well(well);
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / ROW).floor().max(1.0) as i32;
        let n = self.shown.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let name_w = p.w * 0.48;
        p.heads([0.0, y, p.w, HEAD], &[("Faction", 0.0, name_w), ("Standing", name_w, p.w - name_w)], self.sort, self.down != (self.sort == 1));
        let side = if self.most > 0 { 7.0 } else { 1.0 };
        let word_w = 88.0;
        for (r, (i, (name, v))) in self.shown.iter().enumerate().skip(self.top as usize).take(rows as usize).enumerate() {
            let ry = y0 + r as f32 * ROW;
            let at = [1.5, ry, p.w - 2.0 - side, ROW];
            let chosen = Some(name) == self.chosen.as_ref();
            let on = p.row(at, i, chosen);
            let mine = !followed.is_empty() && name.eq_ignore_ascii_case(followed.trim());
            let mut x = 6.5;
            if mine {
                // the one on the HUD
                p.shape(Shape::Round, [x, ry + 5.6, 5.0, 5.0], 2.5, GOLD);
                x += 8.0;
            }
            let s = p.fit(0.56, name, name_w - x - 4.0);
            p.text(x, ry + 1.8, 0.56, if on || chosen || mine { GOLD } else { WHITE }, &s);
            // from the middle: against to the left, for to the right
            let (gx, gw) = (name_w + 5.0, p.w - name_w - word_w - side - 8.0);
            let (gy, gh) = (ry + 4.8, 6.8);
            p.rect([gx - 0.7, gy - 0.7, gw + 1.4, gh + 1.4], [0.0, 0.0, 0.0, 0.9]);
            p.rect([gx, gy, gw, gh], [0.10, 0.095, 0.085, 1.0]);
            let half = gw / 2.0;
            let len = (v.unsigned_abs().min(2000) as f32 / 2000.0).sqrt() * half;
            if *v != 0 {
                let c = if *v < 0 { [0.88, 0.29, 0.29, 1.0] } else { [0.24, 0.47, 0.93, 1.0] };
                p.gem_bar([if *v < 0 { gx + half - len } else { gx + half }, gy, len.max(1.5), gh], c);
            }
            p.rect([gx + half - 0.5, gy - 1.6, 1.0, gh + 3.2], [0.88, 0.84, 0.72, 0.9]);
            let (word, ink) = word(*v);
            p.text(gx + gw + 6.0, ry + 1.9, 0.53, ink, word);
            p.right(p.w - side - 5.0, ry + 2.1, 0.50, DIM, &v.to_string());
            p.hit(at, Act::Faction(i));
        }
        let reading = self.pages < 0 || self.read < self.pages;
        if self.shown.is_empty() {
            p.empty(well, if self.field.on() { "No faction by that name." } else if reading { "Asking how you stand..." } else { "No one has an opinion of you yet." });
        }
        p.scroll(p.w - 5.5, y0, room, rows, n, self.top);
        let one = self.chosen.as_ref();
        let follows = one.is_some_and(|n| n.eq_ignore_ascii_case(followed.trim()));
        let word = if follows { "Take Off Screen" } else { "Show on Screen" };
        p.buttons(foot, &[], &[(word.to_string(), false, one.map(|_| Act::Follow))]);
        let said = if reading && self.pages > 0 { format!("Reading {} of {}...", self.read + 1, self.pages) } else { format!("{} factions", self.all.len()) };
        let s = p.fit(0.54, &said, p.w - 110.0);
        p.text(1.0, foot + 2.0, 0.54, DIM, &s);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(names: &[(&str, i32)]) -> Vec<(Vec<u16>, i32)> {
        names.iter().map(|(n, v)| (n.encode_utf16().collect(), *v)).collect()
    }

    /// The pages are read one after the other into one list, a page twice only once,
    /// and the list is by name or by standing.
    #[test]
    fn the_pages_are_one_list() {
        let mut s = Standings::default();
        s.begin();
        assert_eq!(s.take(0, 2, &page(&[("Militia", -900), ("Guards", 40)])), Some(1));
        assert_eq!(s.take(0, 2, &page(&[("Militia", -900), ("Guards", 40)])), Some(1), "asked again: from the start");
        assert_eq!(s.take(1, 2, &page(&[("Bards", 800)])), None);
        assert_eq!(s.take(1, 2, &page(&[("Bards", 800)])), None);
        let names = |s: &Standings| s.sorted().into_iter().map(|f| f.0).collect::<Vec<_>>();
        assert_eq!(names(&s), ["Bards", "Guards", "Militia"]);
        s.sort_by(1);
        assert_eq!(names(&s), ["Bards", "Guards", "Militia"], "the best first");
        s.sort_by(1);
        assert_eq!(names(&s), ["Militia", "Guards", "Bards"]);
        s.field.text = "gu".into();
        assert_eq!(names(&s), ["Guards"]);
        assert_eq!([-2000, -700, -350, -349, 0, 150, 151, 350, 700].map(|v| word(v).0), ["Aggressive", "Dubious", "Dubious", "Cautious", "Neutral", "Neutral", "Friendly", "Warm", "Allied"]);
    }
}

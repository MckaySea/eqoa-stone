//! The game's menu as Escape brings it up: its own categories down the left, all of
//! the one chosen laid open on the right with nothing behind another menu, a line
//! that searches every one of them. What is in it is the start menu's own tree
//! (`startmenu::StartData`), whatever this server put there, and what an entry does
//! is what it did there (`Play::start_actions`).

use super::pane::{FOOT_BUTTON, LINE, MUTED, Pane};
use super::Act;
use crate::extras::field::{Field, keeps};
use crate::skin::paint::{DIM, GOLD, WHITE};

/// One thing to press: its words, its key where it has one, what it sends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub text: String,
    pub dim: bool,
    pub key: Option<String>,
    pub msg: u32,
    pub id: i32,
}

/// The entries of one menu, under the names of the menus it was in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub title: String,
    pub entries: Vec<Entry>,
}

/// A row of the left side: a category, or something done at once.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Category(String, Vec<Section>),
    Now(Entry),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Category(usize),
    Send(u32, i32),
    Options,
    Quit,
    Back,
}

/// The menu's messages that stand at the window's foot instead of in its list.
pub const OPTIONS: u32 = 0x0B0D_0002;
pub const QUIT: u32 = 0x0A01_0000;

const SIDE: f32 = 116.0;
const ROW: f32 = 17.0;
const TILE: f32 = 16.0;
const GAP: f32 = 3.0;
const HEAD: f32 = 15.5;
/// A column of sections at least this wide.
const COLUMN: f32 = 158.0;

#[derive(Default)]
pub struct Escape {
    pub field: Field,
    /// the category laid open
    pub at: usize,
    /// how far the right side is scrolled (points), and how far it goes
    pub top: i32,
    pub most: i32,
    /// where the player is, in words
    pub place: String,
    pub rows: Vec<Row>,
}

/// Who is said over the list.
pub struct Said<'a> {
    pub name: &'a str,
    pub what: &'a str,
    pub now: i64,
}

/// `sections` in columns, each put where there is least yet: the column, how far
/// down it, and the section; and how tall they all are.
fn columns(sections: &[Section], cols: usize) -> (Vec<(usize, f32, usize)>, f32) {
    let mut down = vec![0.0f32; cols.max(1)];
    let mut out = Vec::new();
    for (i, s) in sections.iter().enumerate() {
        let c = (0..down.len()).fold(0, |a, b| if down[b] < down[a] - 0.5 { b } else { a });
        out.push((c, down[c], i));
        down[c] += HEAD + s.entries.len().div_ceil(2) as f32 * (TILE + GAP) + 5.0;
    }
    (out, down.into_iter().fold(0.0, f32::max) - 5.0)
}

impl Escape {
    /// The tree as it is now.
    pub fn set(&mut self, rows: Vec<Row>) {
        self.rows = rows;
        let is = |r: &Row| matches!(r, Row::Category(..));
        if !self.rows.get(self.at).is_some_and(is) {
            self.at = self.rows.iter().position(is).unwrap_or(0);
        }
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d * 19).clamp(0, self.most);
    }

    pub fn choose(&mut self, n: usize) {
        (self.at, self.top) = (n, 0);
        self.field.clear();
    }

    /// The next category (`d` 1) or the one before.
    pub fn step(&mut self, d: i32) {
        let all: Vec<usize> = (0..self.rows.len()).filter(|&i| matches!(self.rows[i], Row::Category(..))).collect();
        let Some(k) = all.iter().position(|&i| i == self.at) else { return };
        self.choose(all[(k as i32 + d).rem_euclid(all.len() as i32) as usize]);
    }

    /// What the right side shows: the category chosen, or all that has the words
    /// searched for (in its own or in where it is).
    pub fn shown(&self) -> Vec<Section> {
        if !self.field.on() {
            return match self.rows.get(self.at) {
                Some(Row::Category(_, s)) => s.clone(),
                _ => Vec::new(),
            };
        }
        let mut out = Vec::new();
        for r in &self.rows {
            match r {
                Row::Now(e) if keeps(&self.field.text, &e.text) => out.push(Section { title: e.text.clone(), entries: vec![e.clone()] }),
                Row::Now(_) => {}
                Row::Category(name, sections) => {
                    for s in sections {
                        let title = if s.title == *name { name.clone() } else { format!("{name} \u{203a} {}", s.title) };
                        let entries: Vec<Entry> = s.entries.iter().filter(|e| keeps(&self.field.text, &format!("{title} {}", e.text))).cloned().collect();
                        if !entries.is_empty() {
                            out.push(Section { title, entries });
                        }
                    }
                }
            }
        }
        out
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        let foot = p.h - FOOT_BUTTON;
        // who and where, over the categories
        let name = p.fit_bold(0.70, s.name, SIDE);
        p.bold(0.0, -1.5, 0.70, GOLD, &name);
        let what = p.fit(0.52, s.what, SIDE);
        p.text(0.0, 13.0, 0.52, WHITE, &what);
        let place = p.fit(0.50, &self.place, SIDE);
        p.text(0.0, 24.0, 0.50, DIM, &place);
        let (y0, h) = (39.0, foot - 8.0 - 39.0);
        p.well([0.0, y0, SIDE, h]);
        let searching = self.field.on();
        for (i, r) in self.rows.iter().enumerate() {
            let at = [1.0, y0 + 2.0 + i as f32 * ROW, SIDE - 2.0, ROW];
            if at[1] + ROW > y0 + h {
                break;
            }
            match r {
                Row::Category(word, _) => {
                    let up = i == self.at && !searching;
                    let on = p.row(at, i, up);
                    let ink = if up { GOLD } else { WHITE };
                    let s = p.fit(0.58, word, SIDE - 24.0);
                    p.text(8.0, at[1] + 1.9, 0.58, ink, &s);
                    // there is more to the right of it
                    let (x, y, c) = (SIDE - 11.0, at[1] + ROW / 2.0, if up || on { GOLD } else { MUTED });
                    p.poly([[x, y - 2.7], [x + 3.2, y], [x, y + 2.7], [x, y + 2.7]], c);
                    p.hit(at, Act::Escape(Do::Category(i)));
                }
                Row::Now(e) => {
                    p.row(at, i, false);
                    let key = e.key.clone().unwrap_or_default();
                    let kw = p.width(0.50, &key);
                    let s = p.fit(0.58, &e.text, SIDE - 20.0 - kw);
                    p.text(8.0, at[1] + 1.9, 0.58, if e.dim { MUTED } else { WHITE }, &s);
                    p.right(SIDE - 8.0, at[1] + 2.9, 0.50, MUTED, &key);
                    if !e.dim {
                        p.hit(at, Act::Escape(Do::Send(e.msg, e.id)));
                    }
                }
            }
        }
        // what is in it
        let (x, w) = (SIDE + 10.0, p.w - SIDE - 10.0);
        p.field(&mut self.field, [x, 0.0, w, LINE], "Search the whole menu", s.now);
        let view = foot - 8.0 - 21.0;
        let sections = self.shown();
        let cols = (((w - 6.0 + 10.0) / (COLUMN + 10.0)) as usize).clamp(1, 4);
        let cw = (w - 6.0 - 10.0 * (cols - 1) as f32) / cols as f32;
        let (laid, tall) = columns(&sections, cols);
        self.most = (tall - view).ceil().max(0.0) as i32;
        self.top = self.top.clamp(0, self.most);
        if sections.is_empty() {
            p.empty([x, 21.0, w, view], if searching { "Nothing in the menu by that name" } else { "Nothing here" });
        }
        {
            let mut q = p.part([x, 21.0, w, view]);
            let up = self.top as f32;
            for (c, y, i) in laid {
                let (sx, sy, sec) = (c as f32 * (cw + 10.0), y - up, &sections[i]);
                let fits = |y: f32, h: f32| y > -0.5 && y + h < view + 0.5;
                if fits(sy, HEAD) {
                    q.section(sx, sy, cw, &sec.title);
                }
                let tw = (cw - GAP) / 2.0;
                for (n, e) in sec.entries.iter().enumerate() {
                    let (tx, ty) = (sx + (n % 2) as f32 * (tw + GAP), sy + HEAD + (n / 2) as f32 * (TILE + GAP));
                    if !fits(ty, TILE) {
                        continue;
                    }
                    if e.dim {
                        q.idle([tx, ty, tw, TILE], &e.text);
                    } else {
                        q.button([tx, ty, tw, TILE], &e.text, false, Act::Escape(Do::Send(e.msg, e.id)));
                    }
                }
            }
        }
        p.scroll(p.w - 4.0, 21.0, view, view as i32, view as i32 + self.most, self.top);
        p.rule(0.0, foot - 4.0, p.w);
        let b = |w: &str, first: bool, d: Do| (w.to_string(), first, Some(Act::Escape(d)));
        p.buttons(foot, &[b("Quit Game", false, Do::Quit), b("Settings", false, Do::Options)], &[b("Back to Game", true, Do::Back)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> Escape {
        let e = |t: &str, msg| Entry { text: t.into(), msg, ..Default::default() };
        let s = |t: &str, v: Vec<Entry>| Section { title: t.into(), entries: v };
        let mut m = Escape::default();
        m.set(vec![
            Row::Now(e("Inventory", 1)),
            Row::Category("Community".into(), vec![s("Community", vec![e("Who", 2), e("Trade", 3)]), s("Guild", vec![e("Invite", 4), e("Leave", 5)]), s("Group", vec![e("Invite", 6)])]),
            Row::Category("Pet".into(), vec![s("Pet", vec![e("Attack", 7)])]),
        ]);
        m
    }

    #[test]
    fn a_category_is_laid_open_and_a_search_goes_through_all_of_them() {
        let mut m = menu();
        assert_eq!(m.at, 1, "the first with something in it");
        assert_eq!(m.shown().iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Community", "Guild", "Group"]);
        m.step(1);
        assert_eq!((m.at, m.shown().len()), (2, 1));
        m.step(1);
        assert_eq!(m.at, 1, "round again");
        m.field.text = "invite".into();
        let got: Vec<_> = m.shown().into_iter().map(|s| (s.title, s.entries.len())).collect();
        assert_eq!(got, [("Community \u{203a} Guild".to_string(), 1), ("Community \u{203a} Group".to_string(), 1)]);
        m.field.text = "guild".into();
        assert_eq!(m.shown()[0].entries.len(), 2, "all that is in a menu of that name");
        m.field.text = "inven".into();
        assert_eq!(m.shown()[0].entries[0].msg, 1);
        m.choose(2);
        assert!(!m.field.on());
    }

    #[test]
    fn sections_fill_the_shorter_column_and_lose_none() {
        let m = menu();
        let (laid, tall) = columns(&m.shown(), 2);
        assert_eq!(laid.iter().map(|l| (l.0, l.2)).collect::<Vec<_>>(), [(0, 0), (1, 1), (0, 2)]);
        assert!(laid[2].1 > 0.0 && tall > laid[2].1);
        assert_eq!(columns(&m.shown(), 1).0.len(), 3);
    }
}

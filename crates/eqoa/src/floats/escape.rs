//! The game's menu, the settings window's other tab: its own categories down the left,
//! all of the one chosen laid open on the right with nothing behind another menu. What
//! is in it is the start menu's own tree (`startmenu::StartData`), whatever this server
//! put there, and what an entry does is what it did there (`Play::start_actions`).

use super::pane::{MUTED, Pane};
use super::Act;
use crate::extras::field::keeps;
use crate::skin::paint::{GOLD, WHITE};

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

impl Row {
    pub fn category(&self) -> bool {
        matches!(self, Row::Category(..))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Category(usize),
    Send(u32, i32),
    Quit,
}

/// The menu's messages that the settings have a place of their own for.
pub const OPTIONS: u32 = 0x0B0D_0002;
pub const QUIT: u32 = 0x0A01_0000;
/// Quick Actions' row, ours: the game's own menu has no message for it.
pub const QUICK: u32 = 0xAA00_0F01;

const TILE: f32 = 16.0;
const GAP: f32 = 3.0;
const HEAD: f32 = 15.5;
/// A column of sections at least this wide, and what is between two.
const COLUMN: f32 = 158.0;
const APART: f32 = 10.0;

/// What the right side shows: category `at`, or all that has the words searched for
/// (in its own or in where it is).
pub fn shown(rows: &[Row], at: usize, words: Option<&str>) -> Vec<Section> {
    let Some(words) = words else {
        return match rows.get(at) {
            Some(Row::Category(_, s)) => s.clone(),
            _ => Vec::new(),
        };
    };
    let mut out = Vec::new();
    for r in rows {
        match r {
            Row::Now(e) if keeps(words, &e.text) => out.push(Section { title: e.text.clone(), entries: vec![e.clone()] }),
            Row::Now(_) => {}
            Row::Category(name, sections) => {
                for s in sections {
                    let title = if s.title == *name { name.clone() } else { format!("{name} \u{203a} {}", s.title) };
                    let entries: Vec<Entry> = s.entries.iter().filter(|e| keeps(words, &format!("{title} {}", e.text))).cloned().collect();
                    if !entries.is_empty() {
                        out.push(Section { title, entries });
                    }
                }
            }
        }
    }
    out
}

/// The left side's rows in `p`, `step` apart; `up` the category laid open, if one is.
pub fn side(p: &mut Pane, w: f32, step: f32, rows: &[Row], up: Option<usize>) {
    for (i, r) in rows.iter().enumerate() {
        let at = [1.0, 2.0 + i as f32 * step, w - 2.0, step];
        let ty = at[1] + step / 2.0 - 6.6;
        match r {
            Row::Category(word, _) => {
                let up = up == Some(i);
                let on = p.row(at, i, up);
                let s = p.fit(0.57, word, w - 24.0);
                p.text(8.0, ty, 0.57, if up { GOLD } else { WHITE }, &s);
                // there is more to the right of it
                let (x, y) = (w - 11.0, at[1] + step / 2.0);
                p.poly([[x, y - 2.7], [x + 3.2, y], [x, y + 2.7], [x, y + 2.7]], if up || on { GOLD } else { MUTED });
                p.hit(at, Act::Escape(Do::Category(i)));
            }
            Row::Now(e) => {
                p.row(at, i, false);
                let key = e.key.clone().unwrap_or_default();
                let kw = p.width(0.50, &key);
                let s = p.fit(0.57, &e.text, w - 20.0 - kw);
                p.text(8.0, ty, 0.57, if e.dim { MUTED } else { WHITE }, &s);
                p.right(w - 8.0, ty + 0.9, 0.50, MUTED, &key);
                if !e.dim {
                    p.hit(at, Act::Escape(Do::Send(e.msg, e.id)));
                }
            }
        }
    }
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

fn across(w: f32) -> usize {
    (((w + APART) / (COLUMN + APART)) as usize).clamp(1, 4)
}

/// How tall they all are in a page `w` wide.
pub fn tall(sections: &[Section], w: f32) -> f32 {
    columns(sections, across(w)).1
}

/// Them in `at`, scrolled down by `top`.
pub fn draw(p: &mut Pane, at: [f32; 4], sections: &[Section], top: f32) {
    let [_, _, w, view] = at;
    let cols = across(w);
    let cw = (w - APART * (cols - 1) as f32) / cols as f32;
    let mut q = p.part(at);
    for (c, y, i) in columns(sections, cols).0 {
        let (sx, sy, sec) = (c as f32 * (cw + APART), y - top, &sections[i]);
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
            let word = e.key.as_ref().map_or_else(|| e.text.clone(), |k| format!("{} ({k})", e.text));
            if e.dim {
                q.idle([tx, ty, tw, TILE], &word);
            } else {
                q.button([tx, ty, tw, TILE], &word, false, Act::Escape(Do::Send(e.msg, e.id)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> Vec<Row> {
        let e = |t: &str, msg| Entry { text: t.into(), msg, ..Default::default() };
        let s = |t: &str, v: Vec<Entry>| Section { title: t.into(), entries: v };
        vec![
            Row::Now(e("Inventory", 1)),
            Row::Category("Community".into(), vec![s("Community", vec![e("Who", 2), e("Trade", 3)]), s("Guild", vec![e("Invite", 4), e("Leave", 5)]), s("Group", vec![e("Invite", 6)])]),
            Row::Category("Pet".into(), vec![s("Pet", vec![e("Attack", 7)])]),
        ]
    }

    #[test]
    fn a_category_is_laid_open_and_a_search_goes_through_all_of_them() {
        let m = menu();
        assert_eq!(shown(&m, 1, None).iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Community", "Guild", "Group"]);
        assert_eq!(shown(&m, 2, None).len(), 1);
        let got: Vec<_> = shown(&m, 2, Some("invite")).into_iter().map(|s| (s.title, s.entries.len())).collect();
        assert_eq!(got, [("Community \u{203a} Guild".to_string(), 1), ("Community \u{203a} Group".to_string(), 1)]);
        assert_eq!(shown(&m, 2, Some("guild"))[0].entries.len(), 2, "all that is in a menu of that name");
        assert_eq!(shown(&m, 2, Some("inven"))[0].entries[0].msg, 1);
        assert!(shown(&m, 1, Some("nothing of it")).is_empty());
    }

    #[test]
    fn sections_fill_the_shorter_column_and_lose_none() {
        let m = shown(&menu(), 1, None);
        let (laid, tall) = columns(&m, 2);
        assert_eq!(laid.iter().map(|l| (l.0, l.2)).collect::<Vec<_>>(), [(0, 0), (1, 1), (0, 2)]);
        assert!(laid[2].1 > 0.0 && tall > laid[2].1);
        assert_eq!(columns(&m, 1).0.len(), 3);
    }
}

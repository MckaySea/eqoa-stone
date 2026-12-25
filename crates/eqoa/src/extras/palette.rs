//! Quick Search (Ctrl+Space): a line to type in and what it finds, the start
//! menu's entries wherever they are in it, the windows' own keys, the commands
//! and every row of the options; Enter or a click goes there.

use super::canvas::{Canvas, inside};
use super::field::Typed;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

/// Where an entry goes (`extrasplay`).
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// the start menu's entry: its message and id
    Start(u32, i32),
    /// `play::SHORTCUTS`' window
    Window(usize),
    /// a chat command
    Command(&'static str),
    /// the options' window
    Options,
    /// an Extended row: its page and its item
    Row(usize, i32),
    /// Find a Place or Nearby (`finder`)
    Find(super::finder::Which),
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub label: String,
    /// where it is ("Community", "Options > HUD")
    pub place: String,
    /// other words it is known by
    pub also: &'static str,
    pub key: String,
    pub to: To,
}

pub(super) const MOST: usize = 9;
const W: f32 = 320.0;
const ROW: f32 = 25.0;
const TOP: f32 = 78.0;

#[derive(Default)]
pub struct Palette {
    pub open: bool,
    text: String,
    entries: Vec<Entry>,
    found: Vec<usize>,
    sel: usize,
    card: [f32; 4],
    hits: Vec<[f32; 4]>,
    since: i64,
}

/// How well `e` answers the words: lower is better, none for one that lacks any.
fn score(e: &Entry, words: &[String]) -> Option<(u8, usize)> {
    let label = e.label.to_lowercase();
    let hay = format!("{label} {} {}", e.place.to_lowercase(), e.also);
    if !words.iter().all(|w| hay.contains(w.as_str())) {
        return None;
    }
    let first = words.first().map_or("", |w| w.as_str());
    let whole = words.join(" ");
    let rank = if label == whole {
        0
    } else if label.starts_with(&whole) {
        1
    } else if label.split_whitespace().any(|w| w.starts_with(first)) && words.iter().all(|w| label.contains(w.as_str())) {
        2
    } else if words.iter().all(|w| label.contains(w.as_str())) {
        3
    } else if e.also.split_whitespace().any(|w| w.starts_with(first)) {
        4
    } else {
        5
    };
    // the windows, then what does a thing, then the options' rows
    let kind = match e.to {
        To::Window(_) | To::Options | To::Find(_) => 0,
        To::Row(..) => 2,
        _ => 1,
    };
    let rank = rank * 3 + kind;
    Some((rank, label.len()))
}

impl Palette {
    pub fn show(&mut self, entries: Vec<Entry>, now: i64) {
        *self = Palette { open: true, entries, since: now, ..Default::default() };
        self.find();
    }

    pub fn hide(&mut self) {
        *self = Palette::default();
    }

    fn find(&mut self) {
        let words: Vec<String> = self.text.to_lowercase().split_whitespace().map(str::to_string).collect();
        self.sel = 0;
        if words.is_empty() {
            // the windows, before anything is typed
            self.found = (0..self.entries.len()).filter(|&i| matches!(self.entries[i].to, To::Window(_) | To::Options | To::Find(_))).take(MOST).collect();
            return;
        }
        let mut v: Vec<((u8, usize), usize)> = self.entries.iter().enumerate().filter_map(|(i, e)| Some((score(e, &words)?, i))).collect();
        v.sort();
        self.found = v.into_iter().map(|(_, i)| i).take(MOST).collect();
    }

    /// `Some(Some(..))` goes there, `Some(None)` puts the search away.
    pub fn key(&mut self, k: &Typed) -> Option<Option<To>> {
        match k {
            Typed::Text(t) => {
                for c in t.chars().filter(|c| !c.is_control()) {
                    if self.text.chars().count() < 40 {
                        self.text.push(c);
                    }
                }
                self.find();
            }
            Typed::Backspace => {
                self.text.pop();
                self.find();
            }
            Typed::Up if !self.found.is_empty() => self.sel = (self.sel + self.found.len() - 1) % self.found.len(),
            Typed::Down if !self.found.is_empty() => self.sel = (self.sel + 1) % self.found.len(),
            Typed::Enter => return self.found.get(self.sel).map(|&i| Some(self.entries[i].to.clone())),
            Typed::Escape => return Some(None),
            _ => {}
        }
        None
    }

    pub fn hover(&mut self, p: Option<[f32; 2]>) {
        if let Some(i) = p.and_then(|p| self.hits.iter().position(|&r| inside(r, p))) {
            self.sel = i;
        }
    }

    /// As `key`; `None` for the card itself.
    pub fn click(&mut self, p: [f32; 2]) -> Option<Option<To>> {
        if !inside(self.card, p) {
            return Some(None);
        }
        let i = self.hits.iter().position(|&r| inside(r, p))?;
        self.found.get(i).map(|&i| Some(self.entries[i].to.clone()))
    }

    #[cfg(test)]
    pub fn labels(&self) -> Vec<&str> {
        self.found.iter().map(|&i| self.entries[i].label.as_str()).collect()
    }

    pub fn draw(&mut self, c: &mut Canvas, now: i64) {
        if !self.open {
            return;
        }
        let lines: Vec<Line> = self
            .found
            .iter()
            .map(|&i| &self.entries[i])
            .map(|e| Line { label: e.label.clone(), tail: if e.key.is_empty() { e.place.clone() } else { e.key.clone() }, ink: WHITE })
            .collect();
        let sheet = Sheet { text: &self.text, hint: "Where to?", none: "Nothing by that name", foot: "Up and Down to choose,  Enter to go,  Esc to close", chip: None, lines: &lines, sel: self.sel, since: self.since, now };
        let drawn = sheet.draw(c);
        (self.card, self.hits) = (drawn.card, drawn.hits);
    }
}

/// A line of what was found: its name, and at the right what or where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub label: String,
    pub tail: String,
    pub ink: [f32; 4],
}

/// A line to type in and what it finds, as Quick Search and the `finder`'s two
/// are drawn.
pub struct Sheet<'a> {
    pub text: &'a str,
    /// Said while nothing is typed, and where nothing is found.
    pub hint: &'a str,
    pub none: &'a str,
    pub foot: &'a str,
    /// A word at the right of the line typed in.
    pub chip: Option<&'a str>,
    pub lines: &'a [Line],
    pub sel: usize,
    pub since: i64,
    pub now: i64,
}

/// Where a sheet was drawn: its card, its lines and its chip (x0 y0 x1 y1).
#[derive(Default)]
pub struct Drawn {
    pub card: [f32; 4],
    pub hits: Vec<[f32; 4]>,
    pub chip: [f32; 4],
}

impl Sheet<'_> {
    pub fn draw(&self, c: &mut Canvas) -> Drawn {
        let mut out = Drawn::default();
        let come = ((self.now - self.since) as f32 / 140.0).clamp(0.0, 1.0);
        let come = 1.0 - (1.0 - come).powi(3);
        let [x0, y0, x1, y1] = c.screen();
        c.alpha = come;
        c.rect([x0 - 1.0, y0 - 1.0, x1 - x0 + 2.0, y1 - y0 + 2.0], [0.010, 0.014, 0.026, 0.45]);
        let rows = self.lines.len().max(1) as f32;
        let h = 42.0 + rows * ROW + 24.0;
        let (x, y) = (320.0 - W / 2.0, TOP - (1.0 - come) * 10.0);
        out.card = [x, y, x + W, y + h];
        c.card([x, y, W, h], 9.0);
        // the line typed in
        c.shape(Shape::Ring, [x + 14.0, y + 13.0, 10.5, 10.5], 5.2, GOLD);
        c.poly([[x + 22.0, y + 22.8], [x + 23.4, y + 21.4], [x + 27.6, y + 25.6], [x + 26.2, y + 27.0]], GOLD);
        let tx = x + 36.0;
        if self.text.is_empty() {
            c.text(tx, y + 11.0, 0.84, [0.46, 0.50, 0.58, 1.0], self.hint);
        } else {
            c.text(tx, y + 11.0, 0.84, WHITE, self.text);
        }
        if (self.now - self.since).rem_euclid(1000) < 560 {
            let w = c.width(0.84, self.text);
            c.rect([tx + w + 1.0, y + 12.0, 1.2, 16.0], GOLD);
        }
        if let Some(s) = self.chip {
            let w = c.width(0.58, s) + 14.0;
            let r = [x + W - 12.0 - w, y + 12.0, w, 16.0];
            c.shape(Shape::Round, r, 5.0, [0.10, 0.12, 0.17, 0.96]);
            c.shape(Shape::Ring, r, 5.0, [GOLD[0], GOLD[1], GOLD[2], 0.55]);
            c.text(r[0] + 7.0, r[1] + 1.4, 0.58, WHITE, s);
            out.chip = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
        }
        c.rect([x + 10.0, y + 37.0, W - 20.0, 0.8], [1.0, 1.0, 1.0, 0.09]);
        if self.lines.is_empty() {
            c.text(x + 16.0, y + 46.0, 0.68, DIM, self.none);
        }
        for (i, e) in self.lines.iter().enumerate() {
            let r = [x + 6.0, y + 41.0 + i as f32 * ROW, W - 12.0, ROW - 1.5];
            let lit = i == self.sel;
            if lit {
                c.lit_row(r);
                c.shape(Shape::Right, [r[0] + 2.0, r[1] + 1.0, r[2] * 0.6, r[3] - 2.0], 0.0, [1.0, 0.78, 0.36, 0.15]);
                c.shape(Shape::Round, [r[0] + 2.2, r[1] + 5.0, 2.4, r[3] - 10.0], 1.2, GOLD);
            }
            let right = r[0] + r[2] - 9.0;
            let tail = c.fit(0.56, &e.tail, 150.0);
            let tw = c.width(0.56, &tail);
            c.text(right - tw, r[1] + 5.8, 0.56, [0.52, 0.56, 0.64, 1.0], &tail);
            let s = c.fit(0.74, &e.label, right - tw - 8.0 - r[0] - 11.0);
            c.text(r[0] + 11.0, r[1] + 3.8, 0.74, if lit { GOLD } else { e.ink }, &s);
            out.hits.push([r[0], r[1], r[0] + r[2], r[1] + r[3]]);
        }
        c.text(x + 14.0, y + h - 18.0, 0.50, [0.46, 0.50, 0.58, 1.0], self.foot);
        c.alpha = 1.0;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(label: &str, place: &str, also: &'static str, to: To) -> Entry {
        Entry { label: label.into(), place: place.into(), also, key: String::new(), to }
    }

    /// The nearest name first, a window before an option's row, a word it is
    /// known by found too; Enter goes to the lit one.
    #[test]
    fn quick_search_finds_the_nearest_first() {
        let mut p = Palette::default();
        p.show(vec![
            e("Create", "Community > Mail", "", To::Start(1, 0)),
            e("Mail", "Community", "letters", To::Start(2, 0)),
            e("Guild", "Windows", "", To::Window(4)),
            e("Guild", "Options > Chat Tabs", "", To::Row(3, 9)),
            e("Move HUD", "Commands", "layout", To::Command("/hud")),
        ], 0);
        assert!(p.open);
        assert_eq!(p.labels(), ["Guild"], "the windows first");
        for c in ["m", "a"] {
            assert_eq!(p.key(&Typed::Text(c.into())), None);
        }
        assert_eq!(p.labels()[..2], ["Mail", "Create"], "a place or a kind after a name");
        assert_eq!(p.key(&Typed::Enter), Some(Some(To::Start(2, 0))));
        assert_eq!(p.key(&Typed::Down), None);
        assert_eq!(p.key(&Typed::Enter), Some(Some(To::Start(1, 0))));
        for _ in 0..3 {
            p.key(&Typed::Backspace);
        }
        p.key(&Typed::Text("guild".into()));
        assert_eq!(p.key(&Typed::Enter), Some(Some(To::Window(4))));
        for _ in 0..5 {
            p.key(&Typed::Backspace);
        }
        p.key(&Typed::Text("layout".into()));
        assert_eq!(p.labels(), ["Move HUD"]);
        p.key(&Typed::Text("zz".into()));
        assert!(p.labels().is_empty());
        assert_eq!(p.key(&Typed::Enter), None, "nothing to go to");
        assert_eq!(p.key(&Typed::Escape), Some(None));
        p.card = [0.0, 0.0, 10.0, 10.0];
        assert_eq!(p.click([5.0, 5.0]), None);
        assert_eq!(p.click([50.0, 5.0]), Some(None));
    }
}

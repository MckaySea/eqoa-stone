//! Find a Place (Ctrl+F) and Nearby (Ctrl+T), drawn as Quick Search is. The
//! first looks a town, a zone, a camp, a creature or a merchant up in the client's own
//! lists (`floats::find`, whose window is the one in play; this is the map's) and puts the map's waypoint there, as a click on the map
//! does; the player walks there. The second lists the creatures and players the
//! client has in view, nearest first, and targets the one picked, as a click on
//! it does.
//!
//! The state is a thread's, as the HUD's layout is (`hudlayout`): the map draws
//! Find a Place over itself (`over_map`).

use super::canvas::{Canvas, inside};
use super::field::Typed;
use super::palette::{self, Line};
use crate::floats::find;
use crate::skin::paint::WHITE;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Places,
    Nearby,
}

/// What a creature in view is, for Nearby's filter and its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Npc,
    Player,
    Pet,
    Corpse,
}

const FILTERS: [(Option<Kind>, &str); 5] = [
    (None, "All"),
    (Some(Kind::Npc), "NPCs"),
    (Some(Kind::Player), "Players"),
    (Some(Kind::Pet), "Pets"),
    (Some(Kind::Corpse), "Corpses"),
];

/// A creature in view.
#[derive(Clone, Debug, PartialEq)]
pub struct Near {
    pub id: u32,
    pub name: String,
    pub level: u8,
    pub dist: f32,
    pub kind: Kind,
    pub target: bool,
}

/// What was picked.
#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Place { world: i32, at: [f32; 2], name: &'static str },
    Target(u32),
}

const MOST: usize = palette::MOST;
/// As many places as are listed, of which `MOST` are seen at once.
const PLACES: usize = 200;

#[derive(Default)]
struct State {
    up: Option<Which>,
    text: String,
    sel: usize,
    /// Nearby: the one the keys or the mouse chose, kept as the list moves.
    chosen: Option<u32>,
    filter: usize,
    near: Vec<Near>,
    /// Where the player stands: the world and the place in it.
    here: (i32, [f32; 2]),
    found: Vec<Go>,
    lines: Vec<Line>,
    /// the first of them seen
    top: usize,
    card: [f32; 4],
    hits: Vec<[f32; 4]>,
    /// The filter's word, for a click.
    chip: [f32; 4],
    since: i64,
    now: i64,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

pub fn up() -> Option<Which> {
    with(|s| s.up)
}

pub fn show(which: Which, now: i64) {
    with(|s| {
        *s = State { up: Some(which), since: now, now, here: s.here, ..Default::default() };
        s.find();
    });
}

pub fn hide() {
    with(|s| *s = State { here: s.here, now: s.now, ..Default::default() });
}

/// Each frame it is up: the clock, where the player stands, and for Nearby what
/// is in view.
pub fn step(now: i64, world: i32, at: [f32; 2], near: Vec<Near>) {
    with(|s| {
        (s.now, s.here) = (now, (world, at));
        if s.up == Some(Which::Nearby) {
            s.near = near;
            s.find();
        }
    });
}

/// How well `name` answers `q` (both small letters): the whole name, its
/// start, a word's start, anywhere in it.
fn score(name: &str, q: &str) -> Option<u8> {
    if name == q {
        Some(0)
    } else if name.starts_with(q) {
        Some(1)
    } else if name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(q)) {
        Some(2)
    } else if name.contains(q) {
        Some(3)
    } else {
        None
    }
}

/// The creatures `filter` takes whose names answer `query`, the best and then
/// the nearest first.
fn nearby(near: &[Near], filter: Option<Kind>, query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    let mut hits: Vec<(u8, f32, usize)> = near
        .iter()
        .enumerate()
        .filter(|(_, c)| filter.is_none_or(|k| k == c.kind))
        .filter_map(|(i, c)| Some((if q.is_empty() { 0 } else { score(&c.name.to_lowercase(), &q)? }, c.dist, i)))
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    hits.truncate(MOST);
    hits.into_iter().map(|h| h.2).collect()
}

fn ink(k: Kind) -> [f32; 4] {
    match k {
        Kind::Npc => WHITE,
        Kind::Player => [0.52, 0.76, 1.0, 1.0],
        Kind::Pet => [0.5, 0.9, 0.82, 1.0],
        Kind::Corpse => [0.6, 0.62, 0.68, 1.0],
    }
}

impl State {
    fn find(&mut self) {
        (self.found, self.lines) = match self.up {
            None => (Vec::new(), Vec::new()),
            Some(Which::Places) => find::placed(&self.text, &find::Me { at: self.here, ..Default::default() }, PLACES)
                .into_iter()
                .map(|(i, at, far)| {
                    let e = &find::index().all[i];
                    (Go::Place { world: at.0, at: at.1, name: &e.name }, Line { label: e.name.clone(), tail: format!("{}   {}", find::said_of(e.to), find::how_far(at, far)), ink: WHITE })
                })
                .unzip(),
            Some(Which::Nearby) => nearby(&self.near, FILTERS[self.filter].0, &self.text)
                .into_iter()
                .map(|i| {
                    let c = &self.near[i];
                    let what = match c.kind {
                        Kind::Npc => "NPC",
                        Kind::Player => "Player",
                        Kind::Pet => "Pet",
                        Kind::Corpse => "Corpse",
                    };
                    let what = if c.target { "Target" } else { what };
                    let level = if c.level > 0 { format!("   Lv {}", c.level) } else { String::new() };
                    (Go::Target(c.id), Line { label: c.name.clone(), tail: format!("{what}{level}   {:.0}m", c.dist), ink: ink(c.kind) })
                })
                .unzip(),
        };
        // the one chosen stays chosen where it goes in the list
        if let Some(at) = self.chosen.and_then(|id| self.found.iter().position(|g| *g == Go::Target(id))) {
            self.sel = at;
        } else if self.up == Some(Which::Nearby) {
            (self.chosen, self.sel) = (None, 0);
        }
        self.sel = self.sel.min(self.found.len().saturating_sub(1));
        self.top = self.top.clamp((self.sel + 1).saturating_sub(MOST), self.sel);
    }

    fn again(&mut self) {
        (self.sel, self.top, self.chosen) = (0, 0, None);
        self.find();
    }

    fn choose(&mut self, i: usize) {
        self.sel = i;
        self.top = self.top.clamp((i + 1).saturating_sub(MOST), i);
        if let Some(Go::Target(id)) = self.found.get(i) {
            self.chosen = Some(*id);
        }
    }

    fn next_filter(&mut self) {
        if self.up == Some(Which::Nearby) {
            self.filter = (self.filter + 1) % FILTERS.len();
            self.again();
        }
    }

    fn draw(&mut self, c: &mut Canvas) {
        let Some(which) = self.up else { return };
        let chip = (which == Which::Nearby).then(|| FILTERS[self.filter].1);
        let (hint, none, foot) = match which {
            Which::Places => ("Find a town, a camp, a creature, a merchant", "No place by that name", "Enter puts a waypoint on your map,  Esc to close"),
            Which::Nearby => ("Who is nearby?", if self.near.is_empty() { "Nobody is in view" } else { "Nobody by that name is in view" }, "Enter to target,  Tab for what to list,  Esc to close"),
        };
        let sheet = palette::Sheet { text: &self.text, hint, none, foot, chip, lines: &self.lines[self.top.min(self.lines.len())..(self.top + MOST).min(self.lines.len())], sel: self.sel - self.top.min(self.sel), since: self.since, now: self.now };
        let drawn = sheet.draw(c);
        (self.card, self.hits, self.chip) = (drawn.card, drawn.hits, drawn.chip);
    }
}

/// `Some(Some(..))` goes there, `Some(None)` puts it away.
pub fn key(k: &Typed) -> Option<Option<Go>> {
    with(|s| {
        match k {
            Typed::Text(t) => {
                for c in t.chars().filter(|c| !c.is_control()) {
                    if s.text.chars().count() < 40 && !(s.text.is_empty() && c == ' ') {
                        s.text.push(c);
                    }
                }
                s.again();
            }
            Typed::Backspace => {
                s.text.pop();
                s.again();
            }
            Typed::Up if !s.found.is_empty() => s.choose((s.sel + s.found.len() - 1) % s.found.len()),
            Typed::Down if !s.found.is_empty() => s.choose((s.sel + 1) % s.found.len()),
            Typed::Tab => s.next_filter(),
            Typed::Enter => return s.found.get(s.sel).cloned().map(Some),
            Typed::Escape => return Some(None),
            _ => {}
        }
        None
    })
}

pub fn hover(p: Option<[f32; 2]>) {
    with(|s| {
        if let Some(i) = p.and_then(|p| s.hits.iter().position(|&r| inside(r, p))) {
            s.choose(s.top + i);
        }
    });
}

/// As `key`; `None` for the card itself.
pub fn click(p: [f32; 2]) -> Option<Option<Go>> {
    with(|s| {
        if !inside(s.card, p) {
            return Some(None);
        }
        if inside(s.chip, p) {
            s.next_filter();
            return None;
        }
        let i = s.top + s.hits.iter().position(|&r| inside(r, p))?;
        s.found.get(i).cloned().map(Some)
    })
}

pub fn draw(c: &mut Canvas) {
    with(|s| s.draw(c));
}

/// Find a Place while the map is up, in the map's own layer.
pub fn over_map(r: &mut crate::ui::UiRaster) {
    if up().is_some() && let Some(mut c) = Canvas::new(r) {
        draw(&mut c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(id: u32, name: &str, kind: Kind, dist: f32) -> Near {
        Near { id, name: name.into(), level: 10, dist, kind, target: false }
    }

    /// The box by hand: letters narrow it, Tab the kind, the one chosen stays
    /// chosen as the list moves, Enter and a click give it, Escape nothing.
    #[test]
    fn nearby_keeps_the_one_chosen_as_the_list_moves() {
        show(Which::Nearby, 0);
        assert_eq!(up(), Some(Which::Nearby));
        let merchant = |d| near(8, "Merchant Vela", Kind::Npc, d);
        step(10, 0, [0.0; 2], vec![merchant(5.0), near(9, "Barman", Kind::Npc, 10.0), near(7, "Bob", Kind::Player, 20.0)]);
        assert_eq!(key(&Typed::Enter), Some(Some(Go::Target(8))), "the nearest");
        assert_eq!(key(&Typed::Down), None);
        assert_eq!(key(&Typed::Enter), Some(Some(Go::Target(9))));
        step(20, 0, [0.0; 2], vec![near(9, "Barman", Kind::Npc, 2.0), merchant(5.0), near(7, "Bob", Kind::Player, 20.0)]);
        assert_eq!(key(&Typed::Enter), Some(Some(Go::Target(9))), "still the barman, first now");
        key(&Typed::Text("bo".into()));
        assert_eq!(key(&Typed::Enter), Some(Some(Go::Target(7))));
        key(&Typed::Tab);
        assert_eq!(key(&Typed::Enter), None, "Bob is no NPC");
        key(&Typed::Tab);
        assert_eq!(key(&Typed::Enter), Some(Some(Go::Target(7))));
        with(|s| (s.card, s.hits, s.chip) = ([0.0, 0.0, 100.0, 100.0], vec![[0.0, 50.0, 100.0, 60.0]], [80.0, 0.0, 100.0, 20.0]));
        assert_eq!(click([50.0, 55.0]), Some(Some(Go::Target(7))));
        assert_eq!(click([90.0, 10.0]), None, "the filter's word: the next kind");
        assert_eq!(key(&Typed::Enter), None);
        assert_eq!(click([150.0, 10.0]), Some(None), "off it");
        assert_eq!(key(&Typed::Escape), Some(None));
        hide();
        assert_eq!(up(), None);
    }

    #[test]
    fn a_place_picked_is_its_spot() {
        step(0, 0, [25269.0, 15715.0], Vec::new());
        show(Which::Places, 0);
        key(&Typed::Text("Freeport".into()));
        let Some(Some(Go::Place { world, at, name })) = key(&Typed::Enter) else { panic!("a place") };
        assert_eq!((world, name), (0, "Freeport"));
        assert!((at[0] - 25269.8).abs() < 1.0 && (at[1] - 15715.1).abs() < 1.0, "{at:?}");
        assert_eq!(key(&Typed::Tab), None, "Tab is Nearby's");
        hide();
    }
}

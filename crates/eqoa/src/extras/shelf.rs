//! The page a merchant and the bank share in the PC interface: what is theirs at
//! the left, the player's pack at the right, and between them the item under the
//! pointer (or chosen) with what may be done with it. A press chooses, a double
//! click (or a right click, the button, or Enter) buys, sells or moves it, and so
//! does dragging it across. The filter's tabs and the search narrow both sides.
//!
//! The page only shows and points: what is asked of the server goes out through
//! the window that has it (`merchant::Merchant`, `bank::Bank`), with its own
//! questions and its picker for a stack.

use super::canvas::inside;
use super::field::Field;
use super::marks::{self, Mark};
use crate::bags::Filter;
use crate::skin::menus;
use crate::skin::paint::{DIM, FOE, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::startmenu::KeyFlash;
use crate::ui::Layout;
use net::dump::NetItem;
use web_time::{Duration, Instant};

/// Keys of the page's own, past every code of the game's.
pub mod keys {
    pub const USE: i32 = 1200;
    pub const JUNK: i32 = 1201;
    pub const LOCK: i32 = 1202;
    pub const SELL_JUNK: i32 = 1203;
    pub const FILTER: i32 = 1204;
    /// the page's own buttons (`View::buttons`), by number
    pub const BUTTON: i32 = 1210;
}

/// The other side's things (a merchant's wares, the bank) and the pack.
pub const THEIRS: usize = 0;
pub const PACK: usize = 1;

const CARDS: [[f32; 4]; 2] = [[8.0, 48.0, 218.0, 414.0], [422.0, 48.0, 632.0, 414.0]];
const MID: [f32; 4] = [226.0, 48.0, 414.0, 414.0];
const ROW_Y: f32 = 72.0;
const ROW_H: f32 = 31.0;
const STEP: f32 = 33.0;
pub const ROWS: i32 = 10;
/// How far the pointer goes with an item held before it is carried.
const CARRY: f32 = 8.0;
/// How soon a second click on a thing is a double one.
const DOUBLE: Duration = Duration::from_millis(500);

/// One thing on a side.
pub struct Thing<'a> {
    pub it: &'a NetItem,
    pub icon: i32,
    pub price: Option<i32>,
    pub usable: bool,
}

pub struct Side<'a> {
    pub title: &'a str,
    pub things: Vec<Thing<'a>>,
    /// how many it holds, past its title
    pub room: Option<usize>,
}

/// What the middle says of the item shown.
#[derive(Clone, Debug, Default)]
pub struct Detail {
    pub body: String,
    /// lines of their own colour (what a stat would become)
    pub lines: Vec<(String, [f32; 4])>,
}

pub struct View<'a> {
    pub title: &'a str,
    pub summary: &'a str,
    pub sides: [Side<'a>; 2],
    /// what a side's thing's button says ("Buy", "Sell")
    pub verbs: [&'a str; 2],
    /// said in the middle with nothing shown
    pub greeting: &'a str,
    /// a request is with the server
    pub busy: bool,
    /// Sell Junk: how many and what for
    pub junk: Option<(usize, i64)>,
    pub buttons: &'a [&'a str],
    pub detail: &'a dyn Fn(usize, usize) -> Detail,
}

/// What a key asks of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    None,
    Close,
    /// the side's thing, by its place in its list
    Use(usize, usize),
    SellJunk,
    Button(usize),
}

#[derive(Clone, Copy, Debug)]
struct Grab {
    side: usize,
    index: usize,
    from: [f32; 2],
    moved: bool,
    /// the second press of a double click
    again: bool,
}

/// What the left button went down on, until it is let go.
#[derive(Clone, Copy, Debug)]
enum Hold {
    Thing(Grab),
    /// a tab, a button, the search, or nothing of the page's
    Spot([f32; 2]),
    /// a side's scroll bar
    Bar(usize),
}

/// What a click at a point is on, besides a thing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Search,
    Tab(usize),
    Button(i32),
}

#[derive(Default)]
pub struct Shelf {
    pub side: usize,
    /// the row chosen on each side, and the first shown
    sel: [i32; 2],
    top: [i32; 2],
    pub filter: Filter,
    pub field: Field,
    /// each side's things as shown: their places in their lists
    order: [Vec<usize>; 2],
    flash: KeyFlash,
    pointer: Option<[f32; 2]>,
    /// where the pointer was as the keys took over: nothing is under it till it
    /// moves
    keyed: Option<[f32; 2]>,
    /// the thing under the pointer
    hover: Option<(usize, i32)>,
    rows: Vec<([f32; 4], usize, i32)>,
    tabs: Vec<[f32; 4]>,
    buttons: Vec<([f32; 4], i32)>,
    hold: Option<Hold>,
    /// the last thing clicked, and when
    clicked: Option<(Instant, (usize, usize))>,
    /// the middle's lines scrolled by the wheel, and of which item
    scroll: i32,
    scroll_max: i32,
    of: Option<(usize, usize)>,
}

impl Shelf {
    /// From the top, nothing searched for; `side` in use.
    pub fn open(&mut self, side: usize) {
        *self = Shelf { side, ..Default::default() };
    }

    /// The thing chosen on the side in use, by its place in its list.
    pub fn chosen(&self) -> Option<(usize, usize)> {
        let s = self.side;
        self.order[s].get(usize::try_from(self.sel[s]).ok()?).map(|&i| (s, i))
    }

    /// The thing the middle shows: the one under the pointer, else the chosen.
    fn shown(&self) -> Option<(usize, usize)> {
        if let Some(g) = self.carried() {
            return Some((g.side, g.index));
        }
        self.hover.and_then(|(s, i)| self.order[s].get(i as usize).map(|&k| (s, k))).or_else(|| self.chosen())
    }

    pub fn item_at(&self, p: [f32; 2]) -> Option<(usize, usize)> {
        let &(_, s, i) = self.rows.iter().find(|r| inside(r.0, p))?;
        self.order[s].get(i as usize).map(|&k| (s, k))
    }

    #[cfg(test)]
    pub fn testing_hover(&self) -> Option<(usize, usize)> {
        self.hover.and_then(|(s, i)| self.order[s].get(i as usize).map(|&k| (s, k)))
    }

    pub fn hover(&mut self, p: Option<[f32; 2]>) {
        self.pointer = p;
        self.look();
    }

    /// The thing under the pointer as the rows are now: told again with every
    /// frame, as they scroll and change under a pointer that keeps still.
    fn look(&mut self) {
        if self.pointer != self.keyed {
            self.keyed = None;
        }
        let p = self.pointer.filter(|_| self.keyed.is_none() && self.carried().is_none());
        self.hover = p.and_then(|p| self.rows.iter().find(|r| inside(r.0, p))).map(|r| (r.1, r.2));
    }

    /// The keys took over from the pointer.
    fn by_keys(&mut self) {
        self.keyed = self.pointer;
        self.hover = None;
    }

    fn carried(&self) -> Option<Grab> {
        match self.hold {
            Some(Hold::Thing(g)) if g.moved => Some(g),
            _ => None,
        }
    }

    /// The wheel's `lines` (up positive) at the pointer: the side under it, or
    /// the middle's words.
    pub fn wheel(&mut self, lines: i32) {
        let p = self.pointer.unwrap_or([0.0, 0.0]);
        if inside(MID, p) {
            self.scroll = (self.scroll - lines).clamp(0, self.scroll_max);
            return;
        }
        let s = if inside(CARDS[THEIRS], p) { THEIRS } else if inside(CARDS[PACK], p) { PACK } else { self.side };
        self.top[s] = (self.top[s] - lines).clamp(0, (self.order[s].len() as i32 - ROWS).max(0));
    }

    /// The side whose scroll bar is at `p`, when it has more than it shows.
    fn bar_at(&self, p: [f32; 2]) -> Option<usize> {
        (0..2).find(|&s| {
            let c = CARDS[s];
            self.order[s].len() as i32 > ROWS && inside([c[2] - 12.0, ROW_Y - 4.0, c[2] + 4.0, ROW_Y + ROWS as f32 * STEP + 4.0], p)
        })
    }

    /// Side `s` scrolled to have the pointer at `y` on its bar.
    fn bar_to(&mut self, s: usize, y: f32) {
        let n = self.order[s].len() as f32;
        let at = (y - ROW_Y) / (ROWS as f32 * STEP) * n - ROWS as f32 / 2.0;
        self.top[s] = (at.round() as i32).clamp(0, (n as i32 - ROWS).max(0));
    }

    fn spot(&self, p: [f32; 2]) -> Option<Spot> {
        if inside(self.field.at, p) {
            return Some(Spot::Search);
        }
        if let Some(i) = self.tabs.iter().position(|&r| inside(r, p)) {
            return Some(Spot::Tab(i));
        }
        self.buttons.iter().find(|b| inside(b.0, p)).map(|b| Spot::Button(b.1))
    }

    /// The left button down at `p`: a thing chosen and held (carried once the
    /// pointer goes with it), a scroll bar taken, or a tab or a button to click.
    /// True when it was on the page.
    pub fn press(&mut self, p: [f32; 2]) -> bool {
        (self.pointer, self.keyed) = (Some(p), None);
        self.hold = None;
        if let Some(spot) = self.spot(p) {
            // the search takes the keys as it is pressed
            if spot == Spot::Search {
                self.field.press(p);
            }
            self.hold = Some(Hold::Spot(p));
        } else if let Some(s) = self.bar_at(p) {
            self.bar_to(s, p[1]);
            self.hold = Some(Hold::Bar(s));
        } else if let Some((side, index)) = self.item_at(p) {
            self.field.press(p);
            let again = self.clicked.take().is_some_and(|(at, what)| what == (side, index) && at.elapsed() < DOUBLE);
            self.choose(side, index);
            self.hold = Some(Hold::Thing(Grab { side, index, from: p, moved: false, again }));
        } else if CARDS.iter().chain([&MID]).any(|&c| inside(c, p)) {
            self.hold = Some(Hold::Spot(p));
        }
        self.look();
        self.hold.is_some()
    }

    /// The pointer moved with the button down: true while something is held.
    pub fn drag(&mut self, p: [f32; 2]) -> bool {
        match self.hold.as_mut() {
            None => return false,
            Some(Hold::Thing(g)) => g.moved |= (p[0] - g.from[0]).hypot(p[1] - g.from[1]) > CARRY,
            Some(Hold::Bar(s)) => {
                let s = *s;
                self.bar_to(s, p[1]);
            }
            Some(Hold::Spot(_)) => {}
        }
        self.pointer = Some(p);
        true
    }

    pub fn holding(&self) -> bool {
        self.hold.is_some()
    }

    /// The button let go: the keys it presses. A thing dropped on the other side
    /// goes there; one let go on its own, however unsteadily, was clicked.
    pub fn release(&mut self) -> Vec<i32> {
        let Some(hold) = self.hold.take() else { return Vec::new() };
        let p = self.pointer;
        self.look();
        match hold {
            Hold::Thing(g) => {
                let at = p.unwrap_or(g.from);
                if g.moved && inside(CARDS[1 - g.side], at) {
                    self.choose(g.side, g.index);
                    return vec![keys::USE];
                }
                if g.moved && !inside(CARDS[g.side], at) {
                    return Vec::new();
                }
                if g.again {
                    return vec![keys::USE];
                }
                self.clicked = Some((Instant::now(), (g.side, g.index)));
                vec![crate::pointer::MOVED]
            }
            Hold::Spot(from) => match self.spot(from) {
                // the search was taken up by the press, or cleared by it
                Some(Spot::Search) => vec![crate::pointer::MOVED],
                on if on.is_some() && on == p.and_then(|p| self.spot(p)) => self.point(from),
                _ => {
                    self.field.press(from);
                    Vec::new()
                }
            },
            Hold::Bar(_) => Vec::new(),
        }
    }

    /// The right button at `p`: a thing bought, sold or moved at once. None off
    /// the page's cards, where it closes the window as in any other.
    pub fn right(&mut self, p: [f32; 2]) -> Option<Vec<i32>> {
        (self.pointer, self.keyed) = (Some(p), None);
        if let Some((side, index)) = self.item_at(p) {
            self.choose(side, index);
            return Some(vec![keys::USE]);
        }
        CARDS.iter().chain([&MID]).any(|&c| inside(c, p)).then(Vec::new)
    }

    fn choose(&mut self, side: usize, index: usize) {
        if let Some(i) = self.order[side].iter().position(|&k| k == index) {
            self.side = side;
            self.sel[side] = i as i32;
        }
    }

    /// A tap at `p` (a finger's, or a click's on a tab or a button): the keys to
    /// press. A second on the thing chosen uses it.
    pub fn point(&mut self, p: [f32; 2]) -> Vec<i32> {
        if self.field.press(p) {
            return vec![crate::pointer::MOVED];
        }
        if let Some(i) = self.tabs.iter().position(|&r| inside(r, p)) {
            self.filter = Filter::ALL[i.min(Filter::ALL.len() - 1)];
            self.top = [0; 2];
            self.sel = [0; 2];
            return vec![crate::pointer::MOVED];
        }
        if let Some(&(_, k)) = self.buttons.iter().find(|b| inside(b.0, p)) {
            return vec![k];
        }
        if let Some(&(_, s, i)) = self.rows.iter().find(|r| inside(r.0, p)) {
            if self.side == s && self.sel[s] == i {
                return vec![keys::USE];
            }
            (self.side, self.sel[s]) = (s, i);
            return vec![crate::pointer::MOVED];
        }
        Vec::new()
    }

    /// A key down; `pack` the pack's names by place (for a mark).
    pub fn key(&mut self, key: i32, down: bool, name: &dyn Fn(usize, usize) -> String, cues: &mut Vec<i32>) -> Act {
        if !down {
            if matches!(key, 19 | 20 | 138 | 139) {
                self.flash.release(if matches!(key, 19 | 138) { 138 } else { 139 });
            }
            return Act::None;
        }
        match key {
            27 | 132 => {
                if self.field.on() || self.field.active {
                    self.field.clear();
                    cues.push(8);
                    return Act::None;
                }
                cues.push(8);
                return Act::Close;
            }
            17 | 136 | 18 | 137 => {
                let to = if matches!(key, 17 | 136) { THEIRS } else { PACK };
                cues.push(if to == self.side { 9 } else { 11 });
                self.side = to;
                self.by_keys();
            }
            19 | 138 => self.flash.press(138),
            20 | 139 => self.flash.press(139),
            140 | 142 | keys::FILTER => {
                self.filter = self.filter.step(if key == 140 { -1 } else { 1 });
                (self.top, self.sel) = ([0; 2], [0; 2]);
                cues.push(11);
            }
            13 | 134 | keys::USE => {
                // Enter is for the thing the middle shows, the pointer's own
                if key != keys::USE && let Some((s, i)) = self.shown() {
                    self.choose(s, i);
                }
                if let Some((s, i)) = self.chosen() {
                    return Act::Use(s, i);
                }
                cues.push(9);
            }
            keys::JUNK | keys::LOCK => {
                // the one shown, when it is the player's
                let at = self.shown().filter(|a| a.0 == PACK);
                match at {
                    Some((s, i)) => {
                        marks::toggle(&name(s, i), if key == keys::JUNK { Mark::Junk } else { Mark::Locked });
                        cues.push(11);
                    }
                    None => cues.push(9),
                }
            }
            keys::SELL_JUNK => return Act::SellJunk,
            k if k >= keys::BUTTON && k < keys::BUTTON + 10 => return Act::Button((k - keys::BUTTON) as usize),
            _ => {}
        }
        Act::None
    }

    /// The things kept by the filter and the search, and the rows in range.
    fn lay(&mut self, v: &View, cues: &mut Vec<i32>) {
        for s in 0..2 {
            let kept = self.chosen_on(s);
            let things = &v.sides[s].things;
            self.order[s] = (0..things.len()).filter(|&i| self.filter.keeps(things[i].it) && self.field.keeps(&things[i].it.item.name)).collect();
            let n = self.order[s].len() as i32;
            // the one chosen stays chosen as things come and go round it
            if let Some(i) = kept.and_then(|k| self.order[s].iter().position(|&x| x == k)) {
                self.sel[s] = i as i32;
            }
            self.sel[s] = self.sel[s].clamp(0, (n - 1).max(0));
            self.top[s] = self.top[s].clamp(0, (n - ROWS).max(0));
        }
        let s = self.side;
        let n = self.order[s].len() as i32;
        for (k, d) in [(138, -1), (139, 1)] {
            if self.flash.pulse(k) {
                let to = (self.sel[s] + d).clamp(0, (n - 1).max(0));
                cues.push(if to == self.sel[s] { 9 } else { 11 });
                self.sel[s] = to;
                self.by_keys();
                self.top[s] = self.top[s].min(to).max(to - ROWS + 1);
            }
        }
    }

    fn chosen_on(&self, s: usize) -> Option<usize> {
        self.order[s].get(usize::try_from(self.sel[s]).ok()?).copied()
    }

    pub fn draw(&mut self, r: &mut dyn Layout, v: &View, now: i64, cues: &mut Vec<i32>) {
        self.lay(v, cues);
        r.anchor(render::ui::Anchor::Middle);
        // the pages' middle is a window on the character; here it is the item's
        menus::rect(r, MID[0] - 8.0, MID[1] - 2.0, MID[2] - MID[0] + 16.0, MID[3] - MID[1] + 4.0, menus::BACK);
        let tabs: Vec<String> = Filter::ALL.iter().map(|f| f.name().to_string()).collect();
        let on = Filter::ALL.iter().position(|&f| f == self.filter);
        self.tabs = menus::top_bar(r, v.title, &tabs, on, self.pointer, v.summary);
        self.rows.clear();
        self.buttons.clear();
        let carried = self.carried();
        for s in 0..2 {
            self.draw_side(r, v, s, carried);
        }
        // the search over the pack's title line, and theirs shares it
        let w = if crate::skin::stone::on() { 82.0 } else { 94.0 };
        let at = [CARDS[PACK][2] - 8.0 - w, 52.5, w, 16.0];
        self.field.draw(r, at, now);
        self.look();
        self.draw_middle(r, v);
        let verb = v.verbs[self.shown().map_or(self.side, |(s, _)| s)];
        let hints: &[(&str, &str)] = if v.junk.is_some() {
            &[("R-Click", verb), ("Drag", "Across"), ("J", "Junk"), ("L", "Lock"), ("X", "Sell Junk"), ("/", "Search"), ("Esc", "Leave")]
        } else {
            &[("Enter", verb), ("R-Click", verb), ("Drag", "Across"), ("J", "Junk"), ("L", "Lock"), ("/", "Search"), ("Esc", "Back")]
        };
        menus::footer(r, hints);
        // the one carried, at the pointer
        if let (Some(g), Some(p)) = (carried, self.pointer)
            && let Some(t) = v.sides[g.side].things.get(g.index)
        {
            let (x, y) = (p[0] - 30.0, p[1] - 13.0);
            r.shape(Shape::Soft, [x - 8.0, y - 4.0, 78.0, 40.0], 12.0, [0.0, 0.0, 0.0, 0.7]);
            r.shape(Shape::Round, [x - 2.0, y - 2.0, 66.0, 28.0], 4.5, [0.13, 0.16, 0.24, 0.96]);
            icon(r, t.icon, [x, y, 62.0, 24.0], 1.0);
            r.shape(Shape::Ring, [x - 2.0, y - 2.0, 66.0, 28.0], 4.5, GOLD);
        }
    }

    fn draw_side(&mut self, r: &mut dyn Layout, v: &View, s: usize, carried: Option<Grab>) {
        let c = CARDS[s];
        let side = &v.sides[s];
        menus::card(r, c);
        let n = self.order[s].len();
        let count = match side.room {
            Some(room) => format!("{} / {room}", side.things.len()),
            None => side.things.len().to_string(),
        };
        menus::heading(r, c[0] + 10.0, 54.5, side.title);
        let tx = c[0] + 16.0 + menus::heading_w(r, side.title);
        menus::text(r, tx, 54.5, 0.56, menus::MUTED, &count);
        // where a thing carried would go
        if let Some(g) = carried
            && g.side != s
        {
            let over = self.pointer.is_some_and(|p| inside(c, p));
            r.shape(Shape::Round, [c[0], c[1], c[2] - c[0], c[3] - c[1]], 8.0, [1.0, 0.80, 0.38, if over { 0.10 } else { 0.035 }]);
            r.shape(Shape::Ring, [c[0], c[1], c[2] - c[0], c[3] - c[1]], 8.0, [GOLD[0], GOLD[1], GOLD[2], if over { 0.95 } else { 0.45 }]);
        }
        if n == 0 {
            let words = if side.things.is_empty() { "Nothing here" } else { "Nothing matches" };
            menus::text_center(r, (c[0] + c[2]) / 2.0, 220.0, 0.70, DIM, words);
        }
        let x = c[0] + 6.0;
        let w = c[2] - c[0] - 18.0;
        for k in 0..ROWS {
            let i = self.top[s] + k;
            let Some(&at) = self.order[s].get(i as usize) else { break };
            let t = &side.things[at];
            let y = ROW_Y + k as f32 * STEP;
            let rr = [x, y, x + w, y + ROW_H];
            let chosen = self.side == s && self.sel[s] == i;
            let hovered = self.hover == Some((s, i));
            if hovered && !chosen {
                menus::row_hover(r, rr);
            } else {
                menus::row_ground(r, rr, chosen);
            }
            let gone = carried.is_some_and(|g| (g.side, g.index) == (s, at));
            let dim = if gone { 0.35 } else if t.usable { 1.0 } else { 0.55 };
            icon(r, t.icon, [x + 6.0, y + 3.5, 62.0, 24.0], dim);
            let mark = marks::of(&t.it.item.name);
            let badge = if mark.is_some() { 14.0 } else { 0.0 };
            let name = menus::fit(r, 0.64, &t.it.item.name, w - 78.0 - badge);
            let color = if !t.usable { FOE } else if chosen { GOLD } else { WHITE };
            menus::text(r, x + 73.0, y + 3.0, 0.64, color, &name);
            if let Some(m) = mark {
                draw_mark(r, m, x + w - 13.0, y + 5.0);
            }
            if let Some(p) = t.price {
                menus::text(r, x + 73.0, y + 16.6, 0.54, menus::MUTED, &format!("{} tunar", thousands(p as i64)));
            } else if t.it.item.wear_slot != -1 {
                menus::text(r, x + 73.0, y + 16.6, 0.54, menus::MUTED, "Gear");
            }
            let mut end = x + w - 6.0;
            if t.it.quantity > 1 {
                menus::text_right(r, end, y + 16.2, 0.58, GOLD, &format!("x{}", t.it.quantity));
                end -= 30.0;
            }
            if s == PACK && t.it.equip_slot != -1 {
                menus::text_right(r, end, y + 16.8, 0.50, menus::MUTED, "worn");
            }
            // to the next row and the card's edge: no gap the pointer falls in
            self.rows.push(([c[0], y - 1.0, c[2] - 12.0, y + STEP - 1.0], s, i));
        }
        menus::scrollbar(r, c[2] - 6.0, ROW_Y, ROWS as f32 * STEP - 2.0, ROWS, n as i32, self.top[s], self.hover.is_some_and(|h| h.0 == s));
    }

    fn draw_middle(&mut self, r: &mut dyn Layout, v: &View) {
        let c = MID;
        menus::card(r, c);
        let (x, w) = (c[0] + 11.0, c[2] - c[0] - 22.0);
        let shown = self.shown().filter(|&(s, i)| i < v.sides[s].things.len());
        if shown != self.of {
            (self.of, self.scroll) = (shown, 0);
        }
        // the buttons, from the foot up
        let mut foot = c[3] - 10.0;
        let put = |r: &mut dyn Layout, me: &mut Shelf, label: &str, key: i32, on: bool, first: bool, x: f32, y: f32, w: f32| {
            let rr = [x, y, x + w, y + 23.0];
            let lit = on && me.pointer.is_some_and(|p| inside(rr, p)) && me.carried().is_none();
            let down = lit && matches!(me.hold, Some(Hold::Spot(p)) if inside(rr, p));
            let ground = match (on, first, lit) {
                (false, ..) => [0.045, 0.054, 0.080, 0.9],
                _ if down => [0.075, 0.090, 0.130, 1.0],
                (_, true, true) => [0.36, 0.292, 0.145, 1.0],
                (_, true, _) => [0.29, 0.235, 0.115, 1.0],
                (_, _, true) => [0.17, 0.20, 0.29, 1.0],
                _ => [0.10, 0.12, 0.17, 1.0],
            };
            r.shape(Shape::Round, [x, y, w, 23.0], 4.5, ground);
            if first && on {
                r.shape(Shape::Down, [x + 4.0, y + 0.6, w - 8.0, 15.0], 0.0, [1.0, 0.85, 0.5, if lit { 0.30 } else { 0.15 }]);
            }
            let edge = if !on { menus::FAINT } else if first || lit { GOLD } else { menus::CHIP_EDGE };
            r.shape(Shape::Ring, [x, y, w, 23.0], 4.5, edge);
            let s = menus::fit(r, 0.68, label, w - 10.0);
            menus::text_center(r, x + w / 2.0, y + 3.6, 0.68, if !on { menus::MUTED } else if first { GOLD } else { WHITE }, &s);
            if on {
                me.buttons.push((rr, key));
            }
        };
        if let Some((n, worth)) = v.junk {
            foot -= 23.0;
            let label = if n == 0 { "No junk marked".to_string() } else { format!("Sell Junk ({n})  {}", thousands(worth)) };
            put(r, self, &label, keys::SELL_JUNK, n > 0 && !v.busy, false, x, foot, w);
            foot -= 6.0;
        }
        if !v.buttons.is_empty() {
            // two to a row, an odd one across its own
            let gap = 5.0;
            foot -= v.buttons.len().div_ceil(2) as f32 * 28.0 - gap;
            for (row, pair) in v.buttons.chunks(2).enumerate() {
                let bw = (w - gap * (pair.len() - 1) as f32) / pair.len() as f32;
                for (k, label) in pair.iter().enumerate() {
                    put(r, self, label, keys::BUTTON + (row * 2 + k) as i32, !v.busy, false, x + k as f32 * (bw + gap), foot + row as f32 * 28.0, bw);
                }
            }
            foot -= 6.0;
        }
        let Some((s, i)) = shown else {
            let mut y = 62.0;
            for line in menus::wrap(r, 0.68, v.greeting, w).iter().take(14) {
                menus::text(r, x, y, 0.68, DIM, line);
                y += 15.0;
            }
            return;
        };
        let t = &v.sides[s].things[i];
        let mark = marks::of(&t.it.item.name);
        // what it is marked, the player's own
        if s == PACK {
            foot -= 23.0;
            let bw = (w - 5.0) / 2.0;
            put(r, self, if mark == Some(Mark::Junk) { "Not Junk" } else { "Junk" }, keys::JUNK, true, false, x, foot, bw);
            put(r, self, if mark == Some(Mark::Locked) { "Unlock" } else { "Lock" }, keys::LOCK, true, false, x + bw + 5.0, foot, bw);
            foot -= 5.0;
        }
        foot -= 23.0;
        let verb = v.verbs[s];
        let label = match t.price {
            Some(p) if s == PACK && t.it.quantity > 1 => format!("{verb} for {} each", thousands(p as i64)),
            Some(p) => format!("{verb} for {}", thousands(p as i64)),
            None => verb.to_string(),
        };
        // (with the pointer on it, no other thing is under the pointer: it is the
        // chosen one's)
        let on = !v.busy;
        put(r, self, &label, keys::USE, on, true, x, foot, w);
        foot -= 8.0;
        // its icon, its name, what it says
        let iw = 91.0;
        r.shape(Shape::Round, [c[0] + (c[2] - c[0] - iw) / 2.0 - 4.0, 57.0, iw + 8.0, 43.0], 5.0, [0.022, 0.027, 0.042, 0.9]);
        icon(r, t.icon, [c[0] + (c[2] - c[0] - iw) / 2.0, 61.0, iw, 35.0], 1.0);
        let mut y = 105.0;
        for line in menus::wrap(r, 0.80, &t.it.item.name, w - 6.0).iter().take(2) {
            let lw = r.bold_width(&vi::ui::wide(line)) as f32 * 0.80;
            menus::bold(r, (c[0] + c[2] - lw) / 2.0, y, 0.80, if t.usable { GOLD } else { FOE }, line);
            y += 18.0;
        }
        if let Some(m) = mark {
            let words = if m == Mark::Junk { "Marked as junk" } else { "Locked" };
            menus::text_center(r, (c[0] + c[2]) / 2.0, y - 1.0, 0.54, if m == Mark::Junk { [0.86, 0.55, 0.34, 1.0] } else { [0.55, 0.78, 0.98, 1.0] }, words);
            y += 12.0;
        }
        menus::divider(r, x, y + 1.0, w);
        y += 7.0;
        let d = (v.detail)(s, i);
        // the name is said already
        let body = d.body.strip_prefix(t.it.item.name.as_str()).unwrap_or(&d.body).trim_start_matches(['\n', ' ']);
        let mut lines: Vec<(String, [f32; 4])> = menus::wrap(r, 0.62, body, w - 6.0).into_iter().map(|l| (l, WHITE)).collect();
        if !d.lines.is_empty() {
            lines.push((String::new(), WHITE));
            for (l, color) in d.lines {
                lines.extend(menus::wrap(r, 0.62, &l, w - 6.0).into_iter().map(|l| (l, color)));
            }
        }
        let step = 13.6;
        let fits = ((foot - y) / step).floor().max(1.0) as i32;
        self.scroll_max = (lines.len() as i32 - fits).max(0);
        self.scroll = self.scroll.clamp(0, self.scroll_max);
        for (k, (l, color)) in lines.iter().skip(self.scroll as usize).take(fits as usize).enumerate() {
            menus::text(r, x, y + k as f32 * step, 0.62, *color, l);
        }
        menus::scrollbar(r, c[2] - 6.0, y, foot - y - 3.0, fits, lines.len() as i32, self.scroll, false);
    }
}

/// The list's icon (114 by 44 of its surface) over `at`, or the "?" of one not
/// here.
fn icon(r: &mut dyn Layout, id: i32, [x, y, w, h]: [f32; 4], alpha: f32) {
    if id != 0 && id != -1 && r.has(id as u32) {
        r.stretch_blit(id as u32, 0, [x.round() as i32, y.round() as i32], [w.round() as i32, h.round() as i32], [0, 0], [114, 44], 3, alpha);
    } else {
        r.shape(Shape::Round, [x, y, w, h], 4.0, [0.12, 0.14, 0.18, 0.9 * alpha]);
        menus::text_center(r, x + w / 2.0, y + h / 2.0 - 8.0, 0.76, menus::MUTED, "?");
    }
}

/// A mark's little sign at (x, y), ten points square: a padlock, or a coin for
/// what is to be sold.
pub fn draw_mark(r: &mut dyn Layout, m: Mark, x: f32, y: f32) {
    match m {
        Mark::Locked => {
            let c = [0.55, 0.78, 0.98, 1.0];
            r.shape(Shape::Ring, [x + 1.8, y - 0.4, 5.4, 7.0], 2.7, c);
            r.shape(Shape::Round, [x + 0.4, y + 3.4, 8.2, 6.0], 1.4, c);
        }
        Mark::Junk => {
            let c = [0.86, 0.55, 0.34, 1.0];
            r.shape(Shape::Round, [x, y, 9.4, 9.4], 4.7, [c[0], c[1], c[2], 0.30]);
            r.shape(Shape::Ring, [x, y, 9.4, 9.4], 4.7, c);
            r.shape(Shape::Round, [x + 2.6, y + 4.0, 4.2, 1.5], 0.7, c);
        }
    }
}

/// "12,345".
pub fn thousands(v: i64) -> String {
    let s = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;
    use net::dump::Item;

    fn it(name: &str, wear: i64) -> NetItem {
        NetItem { quantity: 1, equip_slot: -1, quick_slot: -1, item: Item { name: name.into(), wear_slot: wear, ..Default::default() }, ..Default::default() }
    }

    fn lay(s: &mut Shelf, a: &[NetItem], b: &[NetItem]) {
        fn side(v: &[NetItem]) -> Side<'_> {
            Side { title: "", things: v.iter().map(|it| Thing { it, icon: -1, price: None, usable: true }).collect(), room: None }
        }
        // (a borrow each: the view lives for the call)
        let v = View { title: "", summary: "", sides: [side(a), side(b)], verbs: ["Buy", "Sell"], greeting: "", busy: false, junk: None, buttons: &[], detail: &|_, _| Detail::default() };
        s.lay(&v, &mut Vec::new());
        s.rows.clear();
        for k in 0..2 {
            for i in 0..(s.order[k].len() as i32 - s.top[k]).min(ROWS) {
                let y = ROW_Y + i as f32 * STEP;
                s.rows.push(([CARDS[k][0], y - 1.0, CARDS[k][2] - 12.0, y + STEP - 1.0], k, s.top[k] + i));
            }
        }
    }

    const NAME: &dyn Fn(usize, usize) -> String = &|_, i| format!("thing {i}");

    fn on(s: &Shelf, side: usize, row: i32) -> [f32; 2] {
        let r = s.rows.iter().find(|r| r.1 == side && r.2 == row).unwrap().0;
        [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]
    }

    /// A click chooses, a second one uses; the arrows change sides; the search
    /// and the filter narrow both, and what is used is still the list's own
    /// place.
    #[test]
    fn a_click_chooses_and_a_second_uses_the_same_thing() {
        let (wares, pack) = (vec![it("Ale", -1), it("Iron Sword", 14), it("Bread", -1)], vec![it("Cap", 1), it("Bat Wing", -1), it("Sword Hilt", -1)]);
        let mut s = Shelf::default();
        s.open(THEIRS);
        lay(&mut s, &wares, &pack);
        let mut c = Vec::new();
        assert_eq!(s.key(13, true, NAME, &mut c), Act::Use(THEIRS, 0));
        let p = on(&s, THEIRS, 1);
        assert_eq!(s.point(p), [crate::pointer::MOVED]);
        assert_eq!(s.chosen(), Some((THEIRS, 1)));
        assert_eq!(s.point(p), [keys::USE]);
        assert_eq!(s.key(keys::USE, true, NAME, &mut c), Act::Use(THEIRS, 1));
        assert_eq!(s.key(18, true, NAME, &mut c), Act::None);
        assert_eq!(s.chosen(), Some((PACK, 0)));
        s.field.text = "sword".into();
        lay(&mut s, &wares, &pack);
        assert_eq!((s.order[0].clone(), s.order[1].clone()), (vec![1], vec![2]));
        assert_eq!(s.key(13, true, NAME, &mut c), Act::Use(PACK, 2), "the pack's third thing, first shown");
        assert_eq!(s.key(27, true, NAME, &mut c), Act::None, "the search first");
        assert!(!s.field.on());
        assert_eq!(s.key(27, true, NAME, &mut c), Act::Close);
        s.filter = Filter::Equipment;
        lay(&mut s, &wares, &pack);
        assert_eq!((s.order[0].clone(), s.order[1].clone()), (vec![1], vec![0]));
        s.field.text = "zzz".into();
        lay(&mut s, &wares, &pack);
        assert_eq!((s.chosen(), s.key(13, true, NAME, &mut c)), (None, Act::None), "nothing to use");
    }

    /// Dragged onto the other side it is used; let go between them it is not; a
    /// press chooses at once, and one let go on its own side, moved or not, was a
    /// click. Two soon after each other use it, two apart do not.
    #[test]
    fn dragging_across_uses_and_letting_go_short_does_not() {
        let (wares, pack) = (vec![it("Ale", -1), it("Bread", -1)], vec![it("Cap", 1), it("Bat Wing", -1)]);
        let mut s = Shelf::default();
        s.open(THEIRS);
        lay(&mut s, &wares, &pack);
        let (a, b) = (on(&s, PACK, 1), on(&s, THEIRS, 0));
        assert!(s.press(a) && s.holding());
        assert_eq!(s.release(), [crate::pointer::MOVED], "a click");
        assert_eq!(s.chosen(), Some((PACK, 1)));
        assert!(s.press(on(&s, PACK, 0)));
        assert_eq!(s.chosen(), Some((PACK, 0)), "as the button goes down");
        assert!(s.drag([320.0, 200.0]));
        assert_eq!(s.release(), Vec::<i32>::new(), "let go in the middle");
        // an unsteady click, a double one, and two apart
        let p = on(&s, PACK, 0);
        assert!(s.press(p) && s.drag([p[0] + 14.0, p[1] + 3.0]));
        assert_eq!(s.release(), [crate::pointer::MOVED]);
        assert!(s.press(p));
        assert_eq!(s.release(), [keys::USE], "a double click");
        assert!(s.press(p));
        assert_eq!(s.release(), [crate::pointer::MOVED], "a third is a first again");
        s.clicked = Some((Instant::now() - DOUBLE, (PACK, 0)));
        assert!(s.press(p));
        assert_eq!(s.release(), [crate::pointer::MOVED], "two apart only choose");
        // the right button uses it at once, and closes nothing between the rows
        assert_eq!(s.right(on(&s, PACK, 1)), Some(vec![keys::USE]));
        assert_eq!((s.chosen(), s.right([320.0, 200.0]), s.right([320.0, 440.0])), (Some((PACK, 1)), Some(Vec::new()), None));
        s.clicked = None;
        assert!(s.press(on(&s, PACK, 0)) && s.drag(b));
        assert_eq!(s.release(), [keys::USE]);
        assert_eq!(s.key(keys::USE, true, NAME, &mut Vec::new()), Act::Use(PACK, 0));
        assert!(!s.press([320.0, 440.0]) && !s.drag(b), "off the page");
    }

    /// The wheel scrolls the side under the pointer, inside its rows, and the
    /// one chosen stays the same thing as others come and go.
    #[test]
    fn the_wheel_scrolls_its_side_and_the_chosen_thing_stays() {
        let pack: Vec<NetItem> = (0..25).map(|k| it(&format!("thing {k}"), -1)).collect();
        let mut s = Shelf::default();
        s.open(PACK);
        lay(&mut s, &[], &pack);
        s.hover(Some([500.0, 200.0]));
        s.wheel(-4);
        assert_eq!(s.top, [0, 4]);
        s.wheel(-90);
        assert_eq!(s.top, [0, 25 - ROWS]);
        s.wheel(90);
        assert_eq!(s.top, [0, 0]);
        // a wheel that does not turn (one a frame) leaves what is under the
        // pointer, and the rows for its next click
        assert!(s.hover.is_some());
        s.wheel(0);
        assert!(s.hover.is_some() && s.item_at([500.0, 200.0]).is_some());
        // every point down the list is on a row: none falls between two
        assert!((0..(ROWS as f32 * STEP) as i32 - 2).all(|k| s.item_at([500.0, ROW_Y + k as f32]).is_some()));
        // scrolled under a still pointer, another thing is under it
        let before = s.shown();
        s.wheel(-3);
        lay(&mut s, &[], &pack);
        s.look();
        assert_ne!(s.shown(), before);
        // the bar, taken and pulled to its foot
        let bar = [CARDS[PACK][2] - 5.0, ROW_Y + 10.0];
        assert!(s.press(bar) && s.top[PACK] == 0);
        assert!(s.drag([bar[0], ROW_Y + ROWS as f32 * STEP]));
        assert_eq!((s.top[PACK], s.release()), (25 - ROWS, Vec::new()));
        s.top = [0; 2];
        // the arrows take over from a pointer that keeps still, till it moves
        lay(&mut s, &[], &pack);
        s.hover(Some([500.0, 200.0]));
        s.by_keys();
        s.look();
        assert!(s.hover.is_none());
        s.hover(Some([500.0, 203.0]));
        assert!(s.hover.is_some());
        // Enter is for the one shown, under the pointer, not another chosen before
        let shown = s.shown().unwrap();
        assert_ne!(s.chosen(), Some(shown));
        assert_eq!(s.key(13, true, NAME, &mut Vec::new()), Act::Use(shown.0, shown.1));
        s.hover(None);
        s.sel[PACK] = 6;
        s.filter = Filter::Equipment;
        lay(&mut s, &[], &pack);
        assert_eq!(s.chosen(), None);
        assert_eq!((thousands(1234567), thousands(-999), thousands(1000)), ("1,234,567".into(), "-999".into(), "1,000".into()));
    }
}

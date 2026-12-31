//! The pet's orders beside its card (the PC interface's; Settings, HUD, Group & Raid,
//! Pet Buttons), a piece of the HUD of its own, that goes with the card until it is put
//! somewhere else: attack and back off, and the four ways it may stand, the one it is in lit.
//! Each does what the start menu's Pet entry does.
//!
//! No server tells how a pet stands but in words, after it is told to: what was asked is
//! lit at once, and put back where the server says that this pet cannot. A pet called
//! starts as the server has it start: defensive, a familiar passive.

use super::strokes::{self, Icon};
use crate::hud::Hud;
use crate::skin::paint::{self, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::skin::stone::{self, Slab};
use crate::ui::UiRaster;
use std::cell::RefCell;

pub struct Order {
    pub name: &'static str,
    pub icon: Icon,
    /// `quickchat::COMMANDS`' number, and what is said of it
    pub command: i32,
    pub about: &'static str,
}

const fn order(name: &'static str, icon: Icon, command: i32, about: &'static str) -> Order {
    Order { name, icon, command, about }
}

pub const ORDERS: [Order; 6] = [
    order("Attack", strokes::ATTACK, 30, "Sends your pet at your target."),
    order("Back Off", strokes::BACK_OFF, 29, "Calls your pet off."),
    order("Passive", strokes::PASSIVE, 24, "It fights only when you tell it to."),
    order("Defensive", strokes::DEFENSIVE, 25, "It fights what attacks you or it."),
    order("Neutral", strokes::NEUTRAL, 27, "It fights what attacks it."),
    order("Aggressive", strokes::AGGRESSIVE, 26, "It fights what you fight, and what attacks your group."),
];
/// The first of the ways it may stand.
pub const STANCES: usize = 2;
const PASSIVE: usize = 2;
const DEFENSIVE: usize = 3;

/// This long without one, and the next is another pet: across a loading screen it is the
/// same one still.
const GONE_MS: i64 = 2500;

#[derive(Default)]
struct Bar {
    /// how it stands, and stood before it was last told to
    stance: Option<usize>,
    was: Option<usize>,
    /// since when there is none
    gone: Option<i64>,
    /// the buttons as drawn (x0 y0 x1 y1, the frame's own points)
    hits: Vec<[f32; 4]>,
    /// how wide its card is (`card_is`)
    card: f32,
}

thread_local! {
    static BAR: RefCell<Bar> = RefCell::default();
}

fn with<T>(f: impl FnOnce(&mut Bar) -> T) -> T {
    BAR.with(|b| f(&mut b.borrow_mut()))
}

/// How the pet stands: its place in `ORDERS`.
pub fn stance() -> Option<usize> {
    with(|b| b.stance)
}

/// The pet asked to by `DoAction`'s message `msg`.
pub fn asked(msg: u32) {
    let of = |o: &Order| crate::quickchat::COMMANDS[o.command as usize].0 == msg;
    if let Some(n) = ORDERS.iter().position(of).filter(|&n| n >= STANCES) {
        with(|b| {
            b.was = b.stance;
            b.stance = Some(n);
        });
    }
}

/// A line of the server's: how the pet stands now, or that it cannot stand so.
pub fn heard(line: &str) {
    let Some(rest) = line.strip_prefix("Your pet ") else { return };
    let find = |s: &str| ORDERS[STANCES..].iter().position(|o| s.strip_prefix(o.name.to_lowercase().as_str()).is_some_and(|r| r.starts_with([':', '.']))).map(|n| n + STANCES);
    if let Some(n) = rest.strip_prefix("is ").and_then(find) {
        with(|b| b.stance = Some(n));
    } else if let Some(n) = rest.strip_prefix("cannot be ").and_then(find) {
        with(|b| {
            if b.stance == Some(n) {
                b.stance = b.was.filter(|&w| w != n);
            }
        });
    }
}

/// Each frame: the pet there is, by its name; `loading` while a loading screen is up.
pub fn step(pet: Option<&str>, loading: bool, now: i64) {
    with(|b| match pet {
        None if loading => b.gone = b.gone.map(|_| now),
        None => {
            let since = *b.gone.get_or_insert(now);
            if (now - since).abs() >= GONE_MS {
                (b.stance, b.was) = (None, None);
            }
        }
        Some(name) => {
            b.gone = None;
            if b.stance.is_none() && b.was.is_none() && !name.is_empty() {
                b.stance = Some(if name.to_lowercase().contains("familiar") { PASSIVE } else { DEFENSIVE });
            }
        }
    });
}

/// Not drawn this frame.
pub fn away() {
    with(|b| b.hits.clear());
}

/// The button at frame point `p`: its place in `ORDERS`.
pub fn at(p: [f32; 2]) -> Option<usize> {
    with(|b| b.hits.iter().position(|&r| crate::floats::has(r, p)))
}

const SIDE: f32 = 18.0;
const GAP: f32 = 1.6;
const EDGE: f32 = 4.0;
const SPLIT: f32 = 5.0;

/// How long the strip is.
pub const WIDTH: f32 = 2.0 * EDGE + ORDERS.len() as f32 * SIDE + (ORDERS.len() - 1) as f32 * GAP + SPLIT;

/// The pet's card as wide as it was drawn: no less than `CARD`, more for a long name.
pub fn card_is(w: f32) {
    with(|b| b.card = w);
}

pub const CARD: f32 = 126.0;

/// Where the pet's drawing has the strip's left end (`hud::PET_AT`, the card, a gap).
pub fn beside() -> f32 {
    20.0 + with(|b| b.card).max(CARD) + 3.0
}

/// The buttons in a strip `h` high from `x`, `y`: the pet's card's height, beside it.
pub fn draw(hud: &mut Hud, r: &mut UiRaster, white: usize, [x, y]: [f32; 2], h: f32) {
    paint::panel(r, white, x, y, WIDTH, h);
    let lit = stance();
    let mut hits = Vec::new();
    let mut cx = x + EDGE;
    for (i, o) in ORDERS.iter().enumerate() {
        if i == STANCES {
            paint::rect(r, white, cx + SPLIT / 2.0 - GAP / 2.0 - 0.5, y + 6.0, 1.0, h - 12.0, [0.55, 0.52, 0.44, 0.8]);
            cx += SPLIT;
        }
        let cell = [cx, y + (h - SIDE) / 2.0, SIDE, SIDE];
        let (a, z) = (r.ui.placed([cell[0], cell[1]]), r.ui.placed([cell[0] + SIDE, cell[1] + SIDE]));
        let rect = [a[0].min(z[0]), a[1].min(z[1]), a[0].max(z[0]), a[1].max(z[1])];
        let over = hud.fx_point.is_some_and(|p| crate::floats::has(rect, p));
        let on = lit == Some(i);
        face(r, white, cell, on, over);
        for q in strokes::quads(o.icon, [cell[0] + 2.4, cell[1] + 2.4, SIDE - 4.8, SIDE - 4.8], 3.4) {
            r.ui.push(render::ui::Quad { tex: white, blend: 3, pos: q, uv: [[0.5; 2]; 4], color: if on { WHITE } else { GOLD }, clip: None });
        }
        if over {
            let said = if on { format!("{} (now): {}", o.name, o.about) } else { format!("{}: {}", o.name, o.about) };
            hud.fx_named = Some((crate::hudlayout::Piece::PetBar, cell, said, net::buffs::NO_END));
        }
        hits.push(rect);
        cx += SIDE + GAP;
    }
    with(|b| b.hits = hits);
}

/// A button's stone, bronze where it is `on`; as the windows' buttons are.
fn face(r: &mut UiRaster, white: usize, at: [f32; 4], on: bool, over: bool) {
    if stone::on() {
        let tint = match (on, over) {
            (true, true) => [1.46, 1.08, 0.58, 1.0],
            (true, false) => [1.16, 0.85, 0.45, 1.0],
            (false, true) => [1.10, 0.98, 0.78, 1.0],
            _ => [0.78, 0.76, 0.72, 1.0],
        };
        paint::shape(r, white, Shape::Block(Slab::Light), at, 0.0, tint);
        paint::shape(r, white, Shape::Up, [at[0] + 0.7, at[1] + at[3] * 0.42, at[2] - 1.4, at[3] * 0.58 - 0.7], 0.0, [0.0, 0.0, 0.0, 0.30]);
    } else {
        let ground = match (on, over) {
            (true, true) => [0.40, 0.32, 0.16, 1.0],
            (true, false) => [0.31, 0.25, 0.125, 1.0],
            (false, true) => [0.17, 0.20, 0.29, 1.0],
            _ => [0.10, 0.12, 0.17, 1.0],
        };
        paint::shape(r, white, Shape::Round, at, 3.5, ground);
        paint::shape(r, white, Shape::Ring, at, 3.5, if on || over { [GOLD[0], GOLD[1], GOLD[2], 0.7] } else { [0.36, 0.41, 0.52, 0.5] });
    }
}

#[cfg(test)]
pub fn testing_reset() {
    with(|b| *b = Bar::default());
}

#[cfg(test)]
pub fn testing_hits() -> Vec<[f32; 4]> {
    with(|b| b.hits.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(name: &str) {
        asked(crate::quickchat::COMMANDS[ORDERS.iter().find(|o| o.name == name).unwrap().command as usize].0);
    }

    /// Each button gives the order it is named for.
    #[test]
    fn each_button_is_its_own_order() {
        let msgs = ORDERS.map(|o| crate::quickchat::COMMANDS[o.command as usize].0);
        assert_eq!(msgs, [0x050F_1000, 0x050F_0000, 0x050A_0000, 0x050B_0000, 0x050C_0000, 0x050D_0000]);
    }

    /// The one it is told to is lit at once, put back where this pet cannot, and is what
    /// the server says; an attack changes none; another player's words neither.
    #[test]
    fn what_is_lit_is_how_it_stands() {
        testing_reset();
        assert_eq!(stance(), None);
        step(Some("Feral Spirit"), false, 0);
        assert_eq!(stance(), Some(DEFENSIVE));
        told("Aggressive");
        assert_eq!(stance(), Some(5));
        heard("Your pet cannot be aggressive.");
        assert_eq!(stance(), Some(DEFENSIVE));
        told("Attack");
        assert_eq!(stance(), Some(DEFENSIVE));
        heard("Your pet is passive: it fights only when told to.");
        assert_eq!(stance(), Some(PASSIVE));
        for s in ["Bob: Your pet is neutral: hah", "Your pet is passively fighting", "Your pet attacks a gnoll."] {
            heard(s);
            assert_eq!(stance(), Some(PASSIVE), "{s}");
        }
        // over a loading screen it is the same pet, called again it is not
        step(None, true, 1000);
        step(None, true, 9000);
        step(Some("Feral Spirit"), false, 9500);
        assert_eq!(stance(), Some(PASSIVE));
        step(None, false, 10_000);
        step(None, false, 13_000);
        step(Some("Lesser Familiar"), false, 14_000);
        assert_eq!(stance(), Some(PASSIVE), "a familiar's own");
        step(None, false, 20_000);
        step(None, false, 23_000);
        step(Some("Feral Spirit"), false, 24_000);
        assert_eq!(stance(), Some(DEFENSIVE));
        testing_reset();
    }
}

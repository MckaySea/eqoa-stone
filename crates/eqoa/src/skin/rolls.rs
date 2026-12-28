//! The cards of a raid's prompts in the skin: what the loot rolls (`rollwnd`) and the
//! ready check (`readywnd`) are both made of, so that they are one stack. Each has its
//! own drawing in `stone/rollwnd.rs` and `stone/readywnd.rs`; the game's own strips are
//! drawn where the skin is not.

use super::paint::{self, DIM, FOE, GOLD, WHITE, shape};
use super::shape::Shape;
use super::stone::{self, Slab};
use crate::ui::UiRaster;

/// A card's size and the room between two, and the first one's corner: under the target's
/// frame, clear of the bars with all three up and of the quests at the right.
pub const W: i32 = 210;
pub const H: i32 = 64;
pub const GAP: i32 = 4;
pub const AT: [i32; 2] = [373, 143];
/// From a card's side to what is on it.
pub const PAD: i32 = 7;
/// Where the buttons are on a card, and how tall.
const ROW: i32 = 33;
const TALL: i32 = 17;

const CREAM: [f32; 4] = [1.0, 0.95, 0.80, 1.0];
const OFF: [f32; 4] = [0.46, 0.45, 0.42, 1.0];
pub const RED: [f32; 4] = [1.0, 0.45, 0.38, 1.0];

/// How a button stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// the first of them, in bronze
    pub first: bool,
    /// it cannot be pressed
    pub off: bool,
    /// the mouse or the keys on it
    pub lit: bool,
    /// it says something is nearly over
    pub red: bool,
}

/// The corner of place `n` of the stack.
pub fn corner(n: usize) -> [i32; 2] {
    [AT[0], AT[1] + n as i32 * (H + GAP)]
}

/// Button `k` of `n` on the card at `x`, `y`: x0 y0 x1 y1.
pub fn place([x, y]: [i32; 2], k: usize, n: usize) -> [i32; 4] {
    let (k, n) = (k as i32, n as i32);
    let w = (W - 2 * PAD - (n - 1) * 2) / n;
    let x0 = x + PAD + k * (w + 2);
    [x0, y + ROW, x0 + w, y + ROW + TALL]
}

pub fn has(r: [i32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] as f32 && p[0] < r[2] as f32 && p[1] >= r[1] as f32 && p[1] < r[3] as f32
}

/// A card's ground; `lit` while the keys are on it.
pub fn card(r: &mut UiRaster, white: usize, [x, y]: [i32; 2], lit: bool) {
    let [x, y, w, h] = [x, y, W, H].map(|v| v as f32);
    paint::panel(r, white, x, y, w, h);
    if lit {
        shape(r, white, Shape::Ring, [x, y, w, h], 4.0, GOLD);
    }
}

pub fn button(r: &mut UiRaster, at: [i32; 4], word: &str, l: Look) {
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let [x, y] = [at[0] as f32, at[1] as f32];
    let (w, h) = ((at[2] - at[0]) as f32, (at[3] - at[1]) as f32);
    let at = [x, y, w, h];
    if l.off {
        // the hollow it would lie in
        shape(r, white, Shape::Round, at, 3.0, [0.0, 0.0, 0.0, 0.42]);
        shape(r, white, Shape::Ring, at, 3.0, [0.5, 0.48, 0.42, 0.25]);
    } else if stone::on() {
        let tint = match (l.first, l.lit) {
            (true, true) => [1.46, 1.08, 0.58, 1.0],
            (true, false) => [1.16, 0.85, 0.45, 1.0],
            (false, true) => [1.10, 0.98, 0.78, 1.0],
            _ => [0.78, 0.76, 0.72, 1.0],
        };
        shape(r, white, Shape::Block(Slab::Light), at, 0.0, tint);
        // worn darker toward the foot
        shape(r, white, Shape::Up, [x + 0.7, y + h * 0.42, w - 1.4, h * 0.58 - 0.7], 0.0, [0.0, 0.0, 0.0, 0.36]);
    } else {
        let ground = match (l.first, l.lit) {
            (true, true) => [0.40, 0.32, 0.16, 1.0],
            (true, false) => [0.31, 0.25, 0.125, 1.0],
            (false, true) => [0.17, 0.20, 0.29, 1.0],
            _ => [0.10, 0.12, 0.17, 1.0],
        };
        shape(r, white, Shape::Round, at, 3.5, ground);
        shape(r, white, Shape::Ring, at, 3.5, if l.first { [GOLD[0], GOLD[1], GOLD[2], 0.7] } else { [0.36, 0.41, 0.52, 0.5] });
    }
    if l.lit && !l.off {
        shape(r, white, Shape::Ring, [x + 0.5, y + 0.5, w - 1.0, h - 1.0], 2.6, GOLD);
    }
    let ink = if l.off { OFF } else if l.red { RED } else if l.first { CREAM } else if l.lit { GOLD } else { WHITE };
    let k = 0.58;
    let word = paint::fit(&r.ui, font, k, word, w - 6.0);
    let (tx, ty) = (x + (w - paint::width(&r.ui, font, k, &word)) / 2.0, y + h / 2.0 - 11.4 * k);
    if !l.off {
        paint::text(r, font, tx + 0.6, ty + 0.7, k, [0.0, 0.0, 0.0, 0.8], &word);
    }
    paint::text(r, font, tx, ty, k, ink, &word);
}

/// `s` as a clock has it.
pub fn clock(s: i64) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

/// The time left along a card's foot, `left` seconds of it and `part` of the whole; red
/// where it is `short`.
pub fn time(r: &mut UiRaster, [x, y]: [i32; 2], left: i64, part: f32, short: bool, ink: [f32; 4]) {
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let (x, foot, w) = ((x + PAD) as f32, (y + H) as f32, (W - 2 * PAD) as f32);
    paint::bar(r, white, x, foot - 10.2, w - 26.0, 5.2, part, if short { FOE } else { ink });
    paint::text_right(r, font, x + w, foot - 13.2, 0.50, if short { RED } else { DIM }, &clock(left));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The buttons are side by side on their card and none over another.
    #[test]
    fn the_buttons_fill_their_row() {
        for n in 2..=3 {
            let at = corner(1);
            let all: Vec<_> = (0..n).map(|k| place(at, k, n)).collect();
            assert_eq!(all[0][0], at[0] + PAD);
            assert!(all.windows(2).all(|w| w[1][0] == w[0][2] + 2), "{all:?}");
            assert!((at[0] + W - PAD - all[n - 1][2]).abs() <= 1, "{all:?}");
            assert!(all.iter().all(|b| b[1] > at[1] && b[3] < at[1] + H - 10));
        }
        assert_eq!([clock(120), clock(61), clock(9), clock(0)], ["2:00", "1:01", "0:09", "0:00"]);
    }
}

//! The Stone UI: what it adds to `rollwnd.rs`, kept out of the official file. The loot
//! rolls as cards in the skin: the item in its socket, its name, what it is or why it is
//! of no use, the three answers and the time left. What is offered, the keys, the wheel
//! and what is sent are the official file's.

use super::*;
use crate::skin::paint::{self, DIM, GOLD, WHITE, shape};
use crate::skin::rolls::{self, AT as PLACE, GAP as ROOM, H as TALL, Look, PAD, RED, W as WIDE};
use crate::skin::shape::Shape;
use crate::ui::UiRaster;

/// What the player's side has to say of an item.
pub struct Said<'a> {
    pub icon: &'a dyn Fn(&NetItem) -> i64,
    /// what it is, or what is against it (true: in red)
    pub word: &'a dyn Fn(&NetItem) -> (String, bool),
}

/// The buttons under the cards that turn to the rolls not shown.
const FOOT: i32 = 15;

impl Rolls {
    /// The game's own strips are what is drawn.
    pub fn plain(&mut self) {
        self.area = None;
    }

    /// The cards at `now` (the session's clock), the mouse at `p` of the piece's own
    /// points. False without the skin's shapes.
    pub fn draw_cards(&mut self, r: &mut UiRaster, now: i64, p: Option<[f32; 2]>, said: &Said) -> bool {
        let Some((font, white, _)) = paint::fonts(r) else { return false };
        self.hits.clear();
        self.count_hits.clear();
        self.settle();
        let (shown, first, skip) = (self.shown(), self.first(), self.skip.min(SHOWN - 1));
        for (n, o) in self.open.iter().skip(first).take(shown).enumerate() {
            let k = first + n;
            let keys = self.focused && k == self.sel;
            let at = rolls::corner(skip + n);
            rolls::card(r, white, at, keys);
            let [x, y] = at.map(|v| v as f32);
            item(r, white, font, [x + PAD as f32, y + 6.0, 52.0, 24.0], &o.item, (said.icon)(&o.item), o.may_need);
            // its name, and under it what it is
            let (tx, right) = (x + PAD as f32 + 58.0, x + (WIDE - PAD) as f32);
            let face = paint::name_face(r, font);
            // (a long one a little smaller before it is cut)
            let size = (0.62 * (right - tx) / paint::width(&r.ui, face, 0.62, &o.item.item.name).max(1.0)).clamp(0.52, 0.62);
            let name = paint::fit(&r.ui, face, size, &o.item.item.name, right - tx + 0.5);
            let ny = y + 3.6 + (0.62 - size) * 14.0;
            if crate::skin::stone::on() { paint::name(r, tx, ny, size, GOLD, &name) } else { paint::text(r, font, tx, ny, size, GOLD, &name) }
            let (word, against) = (said.word)(&o.item);
            let tag = if o.item.item.no_trade != 0 { "No Trade" } else { "" };
            let gone = if tag.is_empty() { 0.0 } else { paint::width(&r.ui, font, 0.48, tag) + 6.0 };
            let word = paint::fit(&r.ui, font, 0.50, &word, right - tx - gone);
            paint::text(r, font, tx, y + 17.6, 0.50, if against { RED } else { DIM }, &word);
            paint::text_right(r, font, right, y + 17.9, 0.48, [0.98, 0.68, 0.34, 1.0], tag);
            for (c, (label, _)) in CHOICES.iter().enumerate() {
                let b = rolls::place(at, c, 3);
                let may = o.may(c);
                let lit = (keys && c == self.choice) || p.is_some_and(|p| rolls::has(b, p));
                rolls::button(r, b, label, Look { first: c == 0, off: !may, lit, red: false });
                if may {
                    self.hits.push((b, k, c));
                }
            }
            let left = (o.ends - now).clamp(0, o.length);
            let secs = o.seconds(now);
            rolls::time(r, at, secs, left as f32 / o.length.max(1) as f32, secs <= RED_SECONDS, paint::XP);
        }
        // those not shown: how many there are each way, a click to turn to them
        let foot = PLACE[1] + (skip + shown) as i32 * (TALL + ROOM);
        let mut tall = 0;
        let below = (first + shown).min(self.open.len());
        for (side, dir, hidden, word) in [(0, -1, 0..first, "above"), (1, 1, below..self.open.len(), "more")] {
            if hidden.is_empty() {
                continue;
            }
            let red = self.open[hidden.clone()].iter().any(|o| o.seconds(now) <= RED_SECONDS);
            let half = (WIDE - 2) / 2;
            let x = PLACE[0] + side * (half + 2);
            let b = [x, foot, x + half, foot + FOOT];
            let lit = p.is_some_and(|p| rolls::has(b, p));
            rolls::button(r, b, &format!("{} {word}", hidden.len()), Look { lit, red, ..Default::default() });
            self.count_hits.push((b, dir));
            tall = FOOT;
        }
        let top = rolls::corner(skip);
        self.area = Some([top[0], top[1], top[0] + WIDE, foot - ROOM + if tall > 0 { ROOM + tall } else { 0 }]);
        true
    }

    /// The item to tell of beside the cards, and where its card is in the piece's own
    /// points: what the mouse at `p` is on, else what the keys are on.
    pub fn told(&self, p: Option<[f32; 2]>) -> Option<(&NetItem, [i32; 4])> {
        self.area?;
        let (first, skip) = (self.first(), self.skip.min(SHOWN - 1));
        let at = |n: usize| {
            let [x, y] = rolls::corner(skip + n);
            [x, y, x + WIDE, y + TALL]
        };
        let mouse = p.and_then(|p| (0..self.shown()).find(|&n| rolls::has(at(n), p)));
        let n = mouse.or_else(|| self.focused().then(|| self.sel.checked_sub(first)).flatten().filter(|&n| n < self.shown()))?;
        Some((&self.open.get(first + n)?.item, at(n)))
    }
}

/// An item in its socket, how many of it at the corner; washed red where it is of no
/// `use_` to the player.
fn item(r: &mut UiRaster, white: usize, font: usize, at: [f32; 4], it: &NetItem, icon: i64, use_: bool) {
    let [x, y, w, h] = at;
    if crate::skin::stone::on() {
        shape(r, white, Shape::Socket, at, 0.0, [1.0; 4]);
    } else {
        shape(r, white, Shape::Round, at, 3.0, [0.018, 0.022, 0.034, 0.95]);
        shape(r, white, Shape::Ring, at, 3.0, [0.36, 0.41, 0.52, 0.45]);
    }
    match r.assets.surface(icon as u32).filter(|_| icon > 0 || icon < -1) {
        Some(tex) => {
            let (tw, th) = r.ui.texture_size(tex);
            let (u, v) = ((114.0 / tw as f32).min(1.0), (44.0 / th as f32).min(1.0));
            let iw = w - 5.0;
            let ih = iw * 44.0 / 114.0;
            let (ix, iy) = (x + 2.5, y + (h - ih) / 2.0);
            r.ui.push(render::ui::Quad { tex, blend: 3, pos: [[ix, iy], [ix + iw, iy], [ix + iw, iy + ih], [ix, iy + ih]], uv: [[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]], color: [1.0; 4], clip: None });
        }
        None => paint::bar_text(r, font, x, y, w, h, 0.66, [0.52, 0.56, 0.64, 1.0], "?"),
    }
    if !use_ {
        paint::rect(r, white, x + 1.0, y + 1.0, w - 2.0, h - 2.0, [0.75, 0.08, 0.05, 0.30]);
    }
    if it.quantity > 1 {
        let q = it.quantity.to_string();
        let qw = paint::width(&r.ui, font, 0.50, &q);
        paint::rect(r, white, x + w - qw - 5.4, y + h - 11.8, qw + 3.4, 9.6, [0.0, 0.0, 0.0, 0.72]);
        paint::text_right(r, font, x + w - 3.8, y + h - 12.8, 0.50, WHITE, &q);
    }
}

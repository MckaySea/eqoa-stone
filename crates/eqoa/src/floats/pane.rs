//! A window's insides to draw on: `extras::canvas` in the window's own points,
//! which are the frame's scaled and moved, and what of it the pointer finds. The
//! pieces every window is made of are here, so that they are one set: the frame
//! and its title, a list's well and its rows, headings, tabs, buttons, boxes to
//! tick and lines to type in.

use super::{Act, EDGE, Hit, Shown, TITLE, Win, has};
use crate::extras::canvas::Canvas;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::skin::stone::{self, Slab};

pub const MUTED: [f32; 4] = [0.52, 0.56, 0.64, 1.0];
/// The trim let into a window's stone, and what is lit.
pub const BRONZE: [f32; 4] = [0.62, 0.46, 0.21, 1.0];
/// A word on a bronze button.
const CREAM: [f32; 4] = [1.0, 0.95, 0.80, 1.0];
const RED: [f32; 4] = [1.0, 0.45, 0.38, 1.0];
/// What cannot be pressed.
const OFF: [f32; 4] = [0.42, 0.42, 0.40, 1.0];

/// How a list's rows are kept: a row's height, and its headings'.
pub const HEAD: f32 = 14.0;

pub struct Pane<'a, 'b> {
    pub c: &'a mut Canvas<'b>,
    hits: &'a mut Vec<Hit>,
    win: Option<Win>,
    o: [f32; 2],
    pub k: f32,
    /// The room there is.
    pub w: f32,
    pub h: f32,
    /// The pointer here, while this window is the one under it.
    pub p: Option<[f32; 2]>,
}

/// Lines round the inside of `at`, `t` wide: `hi` along the top and the left, `lo`
/// along the foot and the right.
fn lines(c: &mut Canvas, [x, y, w, h]: [f32; 4], t: f32, hi: [f32; 4], lo: [f32; 4]) {
    c.rect([x, y, w, t], hi);
    c.rect([x, y + t, t, h - 2.0 * t], hi);
    c.rect([x, y + h - t, w, t], lo);
    c.rect([x + w - t, y + t, t, h - 2.0 * t], lo);
}

fn a(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// A card over the windows (a menu, a question, what is said of a thing), with the
/// windows' trim.
pub fn card(c: &mut Canvas, at: [f32; 4], round: f32) {
    c.card(at, round);
    if stone::on() {
        // the stone frame's width (`stone::drawn`)
        let t = if round >= 7.5 { 5.0 } else { 3.5 };
        lines(c, [at[0] + t, at[1] + t, at[2] - 2.0 * t, at[3] - 2.0 * t], 0.7, a(BRONZE, 0.75), a(BRONZE, 0.45));
    }
}

/// The X that closes a window or a card, on a block of its own over `close` (its
/// corners): red under the pointer.
pub fn cross(c: &mut Canvas, close: [f32; 4], k: f32, lit: bool) {
    let side = close[2] - close[0];
    c.shape(Shape::Round, [close[0], close[1], side, side], 2.5, if lit { [0.42, 0.13, 0.10, 1.0] } else { [0.10, 0.12, 0.17, 1.0] });
    if lit {
        lines(c, [close[0], close[1], side, side], 0.7, [1.0, 0.55, 0.45, 0.8], [0.0, 0.0, 0.0, 0.8]);
    }
    let (cx, cy, d1) = ((close[0] + close[2]) / 2.0, (close[1] + close[3]) / 2.0, 2.5 * k);
    let ink = if lit { CREAM } else { [0.80, 0.77, 0.69, 1.0] };
    for d in [1.0, -1.0] {
        let (dx, dy, t) = (d1, d1 * d, 0.75 * k);
        c.poly([[cx - dx - t * d * 0.7, cy - dy + t * 0.7], [cx - dx + t * d * 0.7, cy - dy - t * 0.7], [cx + dx + t * d * 0.7, cy + dy - t * 0.7], [cx + dx - t * d * 0.7, cy + dy + t * 0.7]], ink);
    }
}

/// A line that fades out to both sides, a small cut stone in its middle where
/// `stud`.
pub fn flourish(c: &mut Canvas, x0: f32, x1: f32, y: f32, k: f32, ink: [f32; 4], left: bool) {
    let w = x1 - x0;
    if w < 10.0 * k {
        return;
    }
    let at = [x0, y - 0.4 * k, w, 0.8 * k];
    if left {
        c.mirror(at, ink);
    } else {
        c.fade(at, ink);
    }
    let (cx, d) = (if left { x1 } else { x0 }, 2.0 * k);
    c.poly([[cx - d, y], [cx, y - d], [cx + d, y], [cx, y + d]], ink);
}

impl<'a, 'b> Pane<'a, 'b> {
    /// Over every window, in the frame's own points.
    pub fn over(c: &'a mut Canvas<'b>, hits: &'a mut Vec<Hit>, p: Option<[f32; 2]>) -> Self {
        Pane { c, hits, win: None, o: [0.0; 2], k: 1.0, w: 640.0, h: 448.0, p }
    }

    /// `s`'s insides, its frame drawn: the stone it is cut of with its bronze trim,
    /// its title in the middle of the lintel, the X, and at its corner what sizes it.
    pub fn window(c: &'a mut Canvas<'b>, hits: &'a mut Vec<Hit>, s: Shown, title: &str, note: &str, front: bool, p: Option<[f32; 2]>) -> Self {
        let [x0, y0, x1, y1] = s.rect;
        let k = s.k;
        let (w, h) = (x1 - x0, y1 - y0);
        let mut push = |rect: [f32; 4], act: Act| hits.push(Hit { win: Some(s.win), rect, act });
        c.shape(Shape::Soft, [x0 - 14.0, y0 - 8.0, w + 28.0, h + 28.0], 20.0, [0.0, 0.0, 0.0, if front { 0.66 } else { 0.46 }]);
        c.shape(Shape::Round, [x0, y0, w, h], 8.0, [0.050, 0.060, 0.088, 0.985]);
        c.shape(Shape::Ring, [x0, y0, w, h], 8.0, [0.36, 0.41, 0.52, 0.75]);
        // the frame's stone is 5 wide whatever the window's scale
        let f = if stone::on() { 5.0 } else { 1.5 };
        let foot = y0 + (TITLE - 3.5) * k;
        let band = [x0 + f, y0 + f, w - 2.0 * f, foot - y0 - f];
        if stone::on() {
            let t = if front { [0.86, 0.83, 0.77, 1.0] } else { [0.62, 0.61, 0.59, 1.0] };
            c.shape(Shape::Slab(Slab::Mid), band, 0.0, t);
            // lit from over it, and in the shade of its own foot
            c.shape(Shape::Down, [band[0], band[1], band[2], band[3] * 0.55], 0.0, [0.0, 0.0, 0.0, 0.42]);
            c.shape(Shape::Up, [band[0], foot - band[3] * 0.5, band[2], band[3] * 0.5], 0.0, [0.0, 0.0, 0.0, 0.40]);
        } else {
            c.shape(Shape::Round, band, 6.0, if front { [0.115, 0.140, 0.205, 1.0] } else { [0.080, 0.094, 0.134, 1.0] });
        }
        let trim = if front { a(BRONZE, 0.95) } else { a(BRONZE, 0.42) };
        c.rect([band[0], foot, band[2], 0.8], [0.0, 0.0, 0.0, 0.9]);
        c.rect([band[0], foot + 0.8, band[2], 0.8], trim);
        if stone::on() {
            lines(c, [x0 + f, y0 + f, w - 2.0 * f, h - 2.0 * f], 0.8, trim, a(trim, trim[3] * 0.6));
        }
        push([x0, y0, x1, y0 + TITLE * k], Act::Move);
        // the X, on a block of its own
        let side = 11.5 * k;
        let mid = (y0 + f + foot) / 2.0;
        let close = [x1 - f - 4.0 * k - side, mid - side / 2.0, x1 - f - 4.0 * k, mid + side / 2.0];
        let lit = p.is_some_and(|p| has(close, p));
        cross(c, close, k, lit);
        push(close, Act::Close);
        // the title, clear of the X on both sides alike, between two flourishes
        let ts = 0.78 * k;
        let clear = x1 - close[0] + 5.0 * k;
        let t = c.fit_bold(ts, title, w - 2.0 * clear);
        let tw = c.bold_width(ts, &t);
        let (tx, ty) = (x0 + (w - tw) / 2.0, mid - 10.6 * ts);
        c.bold(tx + 0.7 * k, ty + 0.8 * k, ts, [0.0, 0.0, 0.0, 0.75], &t);
        c.bold(tx, ty, ts, if front { GOLD } else { DIM }, &t);
        let nw = if note.is_empty() { 0.0 } else { c.width(0.50 * k, note) };
        let noted = nw > 0.0 && tx + tw + 12.0 * k < close[0] - nw - 6.0 * k;
        if noted {
            c.right(close[0] - 5.0 * k, mid - 5.6 * k, 0.50 * k, [0.70, 0.67, 0.58, 1.0], note);
        }
        let reach = if noted { (close[0] - nw - 11.0 * k - tx - tw).min(tx - x0 - f - 8.0 * k) } else { tx - x0 - clear };
        let reach = reach.min(64.0 * k);
        let ink = if front { a(BRONZE, 0.95) } else { a(BRONZE, 0.45) };
        flourish(c, tx - reach, tx - 7.0 * k, mid, k, ink, true);
        flourish(c, tx + tw + 7.0 * k, tx + tw + reach, mid, k, ink, false);
        let grip = [x1 - 14.0 * k, y1 - 14.0 * k, x1, y1];
        push(grip, Act::Size);
        let lit = p.is_some_and(|p| has(grip, p));
        let ink = if lit { GOLD } else { [0.60, 0.57, 0.48, 0.75] };
        for n in [3.4, 6.2, 9.0] {
            let (x, y, t) = (x1 - f - 1.4 * k, y1 - f - 1.4 * k, 0.5 * k);
            c.poly([[x - n * k - t, y], [x, y - n * k - t], [x, y - n * k + t], [x - n * k + t, y]], ink);
        }
        let o = s.inner();
        Pane { c, hits, win: Some(s.win), o, k, w: w / k - 2.0 * EDGE, h: h / k - TITLE - EDGE, p: p.map(|p| [(p[0] - o[0]) / k, (p[1] - o[1]) / k]) }
    }

    /// The part `at` of it as one of its own.
    pub fn part<'s>(&'s mut self, at: [f32; 4]) -> Pane<'s, 'b> {
        let [x, y, w, h] = at;
        Pane { o: [self.o[0] + x * self.k, self.o[1] + y * self.k], k: self.k, w, h, p: self.p.map(|p| [p[0] - x, p[1] - y]), win: self.win, c: &mut *self.c, hits: &mut *self.hits }
    }

    fn m(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        [self.o[0] + x * self.k, self.o[1] + y * self.k, w * self.k, h * self.k]
    }

    /// `x0` and `x1` across, in the frame's own points.
    pub fn across(&self, x0: f32, x1: f32) -> [f32; 2] {
        [self.o[0] + x0 * self.k, self.o[0] + x1 * self.k]
    }

    pub fn on(&self, [x, y, w, h]: [f32; 4]) -> bool {
        self.p.is_some_and(|p| has([x, y, x + w, y + h], p))
    }

    pub fn hit(&mut self, at: [f32; 4], act: Act) {
        let [x, y, w, h] = self.m(at);
        self.hits.push(Hit { win: self.win, rect: [x, y, x + w, y + h], act });
    }

    // ---- shapes and words -----------------------------------------------------

    pub fn shape(&mut self, s: Shape, at: [f32; 4], round: f32, c: [f32; 4]) {
        let at = self.m(at);
        self.c.shape(s, at, round * self.k, c);
    }

    /// A shade full at its right side, gone at its left.
    pub fn mirror(&mut self, at: [f32; 4], c: [f32; 4]) {
        let at = self.m(at);
        self.c.mirror(at, c);
    }

    pub fn rect(&mut self, at: [f32; 4], c: [f32; 4]) {
        let at = self.m(at);
        self.c.rect(at, c);
    }

    pub fn poly(&mut self, pos: [[f32; 2]; 4], c: [f32; 4]) {
        let pos = pos.map(|p| {
            let [x, y, ..] = self.m([p[0], p[1], 0.0, 0.0]);
            [x, y]
        });
        self.c.poly(pos, c);
    }

    pub fn text(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let [x, y, ..] = self.m([x, y, 0.0, 0.0]);
        self.c.text(x, y, scale * self.k, c, s);
    }

    pub fn bold(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let [x, y, ..] = self.m([x, y, 0.0, 0.0]);
        self.c.bold(x, y, scale * self.k, c, s);
    }

    pub fn right(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let w = self.width(scale, s);
        self.text(x - w, y, scale, c, s);
    }

    pub fn center(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let w = self.width(scale, s);
        self.text(x - w / 2.0, y, scale, c, s);
    }

    /// `s` in the middle of `at`, both ways.
    pub fn middle(&mut self, at: [f32; 4], scale: f32, c: [f32; 4], s: &str) {
        self.center(at[0] + at[2] / 2.0, at[1] + at[3] / 2.0 - 11.4 * scale, scale, c, s);
    }

    pub fn bold_width(&self, scale: f32, s: &str) -> f32 {
        self.c.bold_width(scale, s)
    }

    pub fn fit_bold(&self, scale: f32, s: &str, max: f32) -> String {
        self.c.fit_bold(scale, s, max)
    }

    /// The whole of texture `tex` of the 2D layer over `at`.
    pub fn picture(&mut self, tex: usize, at: [f32; 4]) {
        let [x, y, w, h] = self.m(at);
        self.c.ui.push_whole(render::ui::Quad { tex, blend: 3, pos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], uv: [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], color: [1.0; 4], clip: None });
    }

    /// `at` in the frame's own points, corner to corner.
    pub fn placed(&self, at: [f32; 4]) -> [f32; 4] {
        let [x, y, w, h] = self.m(at);
        [x, y, x + w, y + h]
    }

    /// The first `uv` of texture `tex` over `at`, the frame's own points corner to corner.
    pub fn sheet(&mut self, tex: usize, [x0, y0, x1, y1]: [f32; 4], [u, v]: [f32; 2]) {
        self.c.ui.push_whole(render::ui::Quad { tex, blend: 3, pos: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]], uv: [[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]], color: [1.0; 4], clip: None });
    }

    pub fn width(&self, scale: f32, s: &str) -> f32 {
        self.c.width(scale, s)
    }

    pub fn fit(&self, scale: f32, s: &str, max: f32) -> String {
        self.c.fit(scale, s, max)
    }

    /// `s` in lines no wider than `max`.
    pub fn wrap(&self, scale: f32, s: &str, max: f32) -> Vec<String> {
        wrap(s, max, |s| self.width(scale, s))
    }

    /// An item's picture (114 by 44 of its surface), or a "?" where it is not here.
    pub fn item(&mut self, id: i64, at: [f32; 4], alpha: f32) {
        let m = self.m(at);
        let a = std::mem::replace(&mut self.c.alpha, alpha);
        if !self.c.icon(id as i32, m, [114.0, 44.0]) {
            self.middle(at, 0.66, MUTED, "?");
        }
        self.c.alpha = a;
    }

    /// The chess piece `q` (1 to 12, `chess::PIECES`' own order).
    pub fn man(&mut self, q: u8, at: [f32; 4], alpha: f32) {
        const CELL: f32 = 96.0;
        let Some(i) = q.checked_sub(1).filter(|i| *i < 12) else { return };
        let at = self.m(at);
        self.c.cut_out(crate::chess::PIECES, [f32::from(i % 6) * CELL, f32::from(i / 6) * CELL, CELL, CELL], at, alpha);
    }

    /// Lines round the inside of `at`, `t` wide: `hi` over it and at its left, `lo` under
    /// it and at its right.
    pub fn edge(&mut self, at: [f32; 4], t: f32, hi: [f32; 4], lo: [f32; 4]) {
        let m = self.m(at);
        lines(self.c, m, t * self.k, hi, lo);
    }

    /// A class's emblem in the middle of `at`.
    pub fn crest(&mut self, class: i32, at: [f32; 4]) {
        let at = self.m(at);
        self.c.crest(class, at);
    }

    /// The first of `ids` the disc has: what is cut in a gem, 22 of its texels square.
    pub fn glyph(&mut self, ids: &[u32], at: [f32; 4]) {
        let m = self.m(at);
        let _ = ids.iter().any(|&i| self.c.icon(i as i32, m, [22.0, 22.0]));
    }

    /// An ability's gem and what is cut in it.
    pub fn gem(&mut self, back: i64, front: i64, at: [f32; 4], alpha: f32) {
        let a = std::mem::replace(&mut self.c.alpha, alpha);
        let [x, y, w, h] = self.m(at);
        self.c.icon(back as i32, [x, y, w, h], [46.0, 34.0]);
        if front != 0 && front != -1 {
            self.c.icon(front as i32, [x + 13.0 * w / 46.0, y + 6.0 * h / 34.0, 22.0 * w / 46.0, 22.0 * h / 34.0], [22.0, 22.0]);
        }
        self.c.alpha = a;
    }

    // ---- the pieces ------------------------------------------------------------

    /// The hollow a thing lies in: the bars' own socket.
    pub fn slot(&mut self, at: [f32; 4], lit: bool) {
        if stone::on() {
            self.shape(Shape::Socket, at, 0.0, [1.0; 4]);
        } else {
            self.shape(Shape::Round, at, 3.0, [0.018, 0.022, 0.034, 0.95]);
            self.shape(Shape::Ring, at, 3.0, [0.36, 0.41, 0.52, 0.45]);
        }
        if lit {
            self.lit(at);
        }
    }

    /// Gold round a socket.
    pub fn lit(&mut self, [x, y, w, h]: [f32; 4]) {
        self.shape(Shape::Ring, [x + 0.6, y + 0.6, w - 1.2, h - 1.2], 3.0, GOLD);
    }

    /// A list's well, cut into the window's stone: what is in it lies under its rim.
    pub fn well(&mut self, at: [f32; 4]) {
        let [x, y, w, h] = at;
        if stone::on() {
            self.shape(Shape::Slab(Slab::Dark), at, 0.0, [0.50, 0.49, 0.47, 1.0]);
            self.shape(Shape::Down, [x, y, w, h.min(9.0)], 0.0, [0.0, 0.0, 0.0, 0.62]);
            self.shape(Shape::Right, [x, y, 5.0, h], 0.0, [0.0, 0.0, 0.0, 0.42]);
            let m = self.m(at);
            lines(self.c, m, 0.8, [0.0, 0.0, 0.0, 0.95], [0.78, 0.75, 0.66, 0.26]);
        } else {
            self.shape(Shape::Round, at, 4.0, [0.024, 0.029, 0.044, 0.95]);
            self.shape(Shape::Ring, at, 4.0, [0.36, 0.41, 0.52, 0.35]);
        }
    }

    /// Row `n` of a well's list: every other one a shade lighter, bronze under the
    /// pointer and gold at the side of the one chosen. True under the pointer.
    pub fn row(&mut self, at: [f32; 4], n: usize, chosen: bool) -> bool {
        let [x, y, w, h] = at;
        let on = self.on(at);
        if n % 2 == 1 && !chosen {
            self.rect(at, [1.0, 0.97, 0.90, 0.032]);
        }
        if chosen {
            self.rect(at, a(BRONZE, 0.30));
            self.shape(Shape::Right, [x, y, w * 0.8, h], 0.0, [0.66, 0.47, 0.18, 0.62]);
            self.rect([x, y, w, 0.6], a(GOLD, 0.34));
            self.rect([x, y + h - 0.6, w, 0.6], [0.0, 0.0, 0.0, 0.5]);
            self.rect([x, y, 1.7, h], GOLD);
        }
        if on {
            self.rect(at, a(BRONZE, if chosen { 0.14 } else { 0.27 }));
            if !chosen {
                self.rect([x, y, 1.1, h], a(GOLD, 0.65));
            }
        }
        on
    }

    /// A list's headings along one course of stone: each its word, where it starts
    /// and how wide; the one sorted by in gold, which way beside it. One that starts
    /// with a tab is a column of numbers, and stands to its right side as they do.
    pub fn heads(&mut self, at: [f32; 4], cols: &[(&str, f32, f32)], sort: usize, down: bool) {
        let [x, y, w, h] = at;
        self.shape(Shape::Round, at, 2.5, [0.085, 0.100, 0.142, 1.0]);
        for (n, &(word, cx, cw)) in cols.iter().enumerate() {
            let r = [x + cx, y, cw, h];
            let on = self.on(r);
            if on {
                self.rect([r[0] + 0.7, y + 0.8, cw - 1.4, h - 1.6], a(BRONZE, 0.25));
            }
            if n > 0 {
                self.rect([r[0], y + 1.0, 0.7, h - 2.0], [0.0, 0.0, 0.0, 0.75]);
                self.rect([r[0] + 0.7, y + 1.0, 0.7, h - 2.0], [0.8, 0.78, 0.7, 0.20]);
            }
            let ink = if sort == n { GOLD } else if on { WHITE } else { DIM };
            let s = self.fit(0.52, word.trim_start(), cw - if sort == n { 15.0 } else { 7.0 });
            let sw = self.width(0.52, &s);
            let side = word.starts_with('\t');
            let tx = if side { r[0] + cw - 5.0 - sw } else { r[0] + 5.0 };
            self.text(tx, y + h / 2.0 - 5.9, 0.52, ink, &s);
            if sort == n {
                let ax = if side { tx - 6.0 } else { tx + sw + 6.0 };
                self.wedge([ax, y + h / 2.0], 2.3, down);
            }
            self.hit([r[0], y, cw, h], Act::Head(n));
        }
        let _ = w;
    }

    /// A small wedge about `at`, `a` half as wide, pointing down or up.
    pub fn wedge(&mut self, at: [f32; 2], a: f32, down: bool) {
        let [x, y, ..] = self.m([at[0], at[1], 0.0, 0.0]);
        let (a, d) = (a * self.k, if down { 1.0 } else { -1.0 });
        self.c.poly([[x - a, y - 0.6 * a * d], [x + a, y - 0.6 * a * d], [x, y + 0.8 * a * d], [x, y + 0.8 * a * d]], GOLD);
    }

    /// A name over a part of a window, a line running out from it to `w`.
    pub fn section(&mut self, x: f32, y: f32, w: f32, word: &str) {
        let s = self.fit_bold(0.54, word, w);
        self.bold(x, y, 0.54, GOLD, &s);
        let tw = self.bold_width(0.54, &s) + 5.0;
        if w - tw > 8.0 {
            let at = self.m([x + tw, y + 6.4, w - tw, 0.8]);
            self.c.fade(at, a(BRONZE, 0.85));
        }
    }

    /// A gauge's gem, cut from the stone `color` is.
    pub fn gem_bar(&mut self, at: [f32; 4], color: [f32; 4]) {
        let at = self.m(at);
        self.c.gem_bar(at, color);
    }

    /// So many tunar, up to `right`, the coin before them; where they start.
    pub fn coins(&mut self, right: f32, y: f32, scale: f32, n: i64) -> f32 {
        let s = crate::extras::shelf::thousands(n);
        self.right(right, y, scale, if n > 0 { GOLD } else { WHITE }, &s);
        let x = right - self.width(scale, &s) - 10.5;
        let y = y + 11.4 * scale - 3.7;
        self.shape(Shape::Round, [x, y, 7.4, 7.4], 3.7, [0.48, 0.33, 0.10, 1.0]);
        self.shape(Shape::Round, [x + 0.7, y + 0.7, 6.0, 6.0], 3.0, [0.98, 0.78, 0.34, 1.0]);
        self.shape(Shape::Ring, [x + 1.8, y + 1.8, 3.8, 3.8], 1.9, [0.62, 0.43, 0.13, 1.0]);
        x
    }

    /// A card over a part of the window.
    pub fn over_card(&mut self, at: [f32; 4]) {
        let m = self.m(at);
        self.c.shape(Shape::Soft, [m[0] - 8.0, m[1] - 5.0, m[2] + 16.0, m[3] + 16.0], 12.0, [0.0, 0.0, 0.0, 0.6]);
        card(self.c, m, 5.0);
    }

    /// A line cut across the window.
    pub fn rule(&mut self, x: f32, y: f32, w: f32) {
        self.rect([x, y, w, 0.7], [0.0, 0.0, 0.0, 0.75]);
        self.rect([x, y + 0.7, w, 0.7], [0.80, 0.77, 0.68, 0.17]);
    }

    /// A button with its word; true under the pointer. `first`: the one the window
    /// is there for, or the one that is on.
    pub fn button(&mut self, at: [f32; 4], word: &str, first: bool, act: Act) -> bool {
        let on = self.on(at);
        let [x, y, w, h] = at;
        if stone::on() {
            let tint = match (first, on) {
                (true, true) => [1.46, 1.08, 0.58, 1.0],
                (true, false) => [1.16, 0.85, 0.45, 1.0],
                (false, true) => [1.10, 0.98, 0.78, 1.0],
                _ => [0.78, 0.76, 0.72, 1.0],
            };
            self.shape(Shape::Block(Slab::Light), at, 0.0, tint);
            // worn darker toward the foot
            self.shape(Shape::Up, [x + 0.7, y + h * 0.42, w - 1.4, h * 0.58 - 0.7], 0.0, [0.0, 0.0, 0.0, 0.36]);
        } else {
            let ground = match (first, on) {
                (true, true) => [0.40, 0.32, 0.16, 1.0],
                (true, false) => [0.31, 0.25, 0.125, 1.0],
                (false, true) => [0.17, 0.20, 0.29, 1.0],
                _ => [0.10, 0.12, 0.17, 1.0],
            };
            self.shape(Shape::Round, at, 3.5, ground);
            self.shape(Shape::Ring, at, 3.5, if on || first { a(GOLD, 0.7) } else { [0.36, 0.41, 0.52, 0.5] });
        }
        if on {
            let m = self.m([x + 0.7, y + 0.7, w - 1.4, h - 1.4]);
            lines(self.c, m, 0.7, a(GOLD, 0.85), a(GOLD, 0.45));
        }
        let s = self.fit(0.55, word, w - 6.0);
        let ink = if first { CREAM } else if on { GOLD } else { WHITE };
        self.middle([x + 0.6, y + 0.7, w, h], 0.55, [0.0, 0.0, 0.0, 0.8], &s);
        self.middle(at, 0.55, ink, &s);
        self.hit(at, act);
        on
    }

    /// A button that cannot be pressed now.
    pub fn idle(&mut self, at: [f32; 4], word: &str) {
        let [x, y, w, h] = at;
        self.rect(at, [0.0, 0.0, 0.0, 0.34]);
        let m = self.m([x, y, w, h]);
        lines(self.c, m, 0.7, [0.0, 0.0, 0.0, 0.7], [0.80, 0.77, 0.68, 0.13]);
        let s = self.fit(0.55, word, w - 6.0);
        self.middle(at, 0.55, OFF, &s);
    }

    /// Buttons along the foot at `y`: those of `left` from the left, of `right` to the
    /// right side, all of them narrower where the window is. Each its word, whether
    /// it is the first one, and what it does, if it may now.
    pub fn buttons(&mut self, y: f32, left: &[(String, bool, Option<Act>)], right: &[(String, bool, Option<Act>)]) {
        const GAP: f32 = 4.0;
        let wide = |p: &Self, b: &(String, bool, Option<Act>)| (p.width(0.55, &b.0) + 16.0).max(40.0);
        let all: f32 = left.iter().chain(right).map(|b| wide(self, b) + GAP).sum::<f32>() - GAP;
        // clear of the corner that sizes the window
        let room = self.w - 6.0;
        let k = (room / all.max(1.0)).min(1.0);
        let put = |p: &mut Self, x: f32, w: f32, b: &(String, bool, Option<Act>)| match b.2 {
            Some(act) => {
                p.button([x, y, w, FOOT_BUTTON], &b.0, b.1, act);
            }
            None => p.idle([x, y, w, FOOT_BUTTON], &b.0),
        };
        let mut x = 0.0;
        for b in left {
            let w = wide(self, b) * k;
            put(self, x, w, b);
            x += w + GAP * k;
        }
        let mut x = room;
        for b in right.iter().rev() {
            let w = wide(self, b) * k;
            x -= w;
            put(self, x, w, b);
            x -= GAP * k;
        }
    }

    /// Tabs standing on what is under them at `y + TAB`: the one that is up is of a
    /// piece with it. As wide as their words, or a share each of `w` where `w` is so
    /// little.
    pub fn tabs(&mut self, y: f32, w: f32, words: &[String], up: usize) -> f32 {
        let widths: Vec<f32> = words.iter().map(|s| self.width(0.54, s) + 16.0).collect();
        let all: f32 = widths.iter().sum::<f32>() + 2.0 * (words.len() as f32 - 1.0);
        let k = (w / all.max(1.0)).min(1.0);
        let mut x = 0.0;
        for (i, (word, tw)) in words.iter().zip(widths).enumerate() {
            let tw = tw * k;
            let is = i == up;
            let at = if is { [x, y, tw, TAB + 0.8] } else { [x, y + 1.6, tw, TAB - 1.6] };
            let on = self.on([x, y, tw, TAB]);
            if stone::on() {
                self.shape(Shape::Block(if is { Slab::Light } else { Slab::Mid }), at, 0.0, if is { [0.98, 0.80, 0.50, 1.0] } else if on { [1.05, 0.98, 0.84, 1.0] } else { [0.70, 0.69, 0.67, 1.0] });
                if is {
                    self.shape(Shape::Up, [x + 0.7, y + TAB * 0.4, tw - 1.4, TAB * 0.6], 0.0, [0.0, 0.0, 0.0, 0.34]);
                }
            } else {
                self.shape(Shape::Round, at, 3.0, if is { [0.29, 0.235, 0.115, 1.0] } else if on { [0.17, 0.20, 0.29, 1.0] } else { [0.085, 0.100, 0.142, 1.0] });
            }
            if is {
                self.rect([x, y, tw, 1.2], GOLD);
            }
            let s = self.fit(0.54, word, tw - 5.0);
            let ink = if is { CREAM } else if on { GOLD } else { DIM };
            self.middle([at[0] + 0.5, at[1] + 1.2, tw, at[3] - 1.0], 0.54, [0.0, 0.0, 0.0, 0.7], &s);
            self.middle([at[0], at[1] + 0.5, tw, at[3] - 1.0], 0.54, ink, &s);
            self.hit([x, y, tw, TAB], Act::Tab(i));
            x += tw + 2.0 * k;
        }
        x
    }

    /// A box to tick, `side` a side, and the tick in it.
    pub fn tick(&mut self, x: f32, y: f32, side: f32, on: bool, lit: bool) {
        let at = [x, y, side, side];
        self.rect(at, [0.03, 0.028, 0.024, 1.0]);
        let m = self.m(at);
        let rim = if lit { GOLD } else { [0.62, 0.58, 0.48, 0.85] };
        lines(self.c, m, 0.7, rim, rim);
        if on {
            let t = |u: f32, v: f32| [x + side * u, y + side * v];
            self.poly([t(0.18, 0.50), t(0.30, 0.38), t(0.46, 0.60), t(0.42, 0.80)], GOLD);
            self.poly([t(0.42, 0.80), t(0.40, 0.58), t(0.78, 0.14), t(0.90, 0.26)], GOLD);
        }
    }

    /// The bar of a list showing `rows` of `n` from `top`, down `at`'s height;
    /// nothing where all of it shows.
    pub fn scroll(&mut self, x: f32, y: f32, h: f32, rows: i32, n: i32, top: i32) {
        if n <= rows || h < 12.0 {
            return;
        }
        self.rect([x, y, 4.0, h], [0.0, 0.0, 0.0, 0.55]);
        let thumb = (h * rows as f32 / n as f32).max(14.0);
        let t = top as f32 / (n - rows) as f32;
        let on = self.on([x - 3.0, y, 10.0, h]);
        let at = [x, y + (h - thumb) * t, 4.0, thumb];
        if stone::on() {
            self.shape(Shape::Block(Slab::Light), at, 0.0, if on { [1.30, 1.0, 0.58, 1.0] } else { [0.95, 0.90, 0.80, 1.0] });
        } else {
            self.shape(Shape::Round, at, 1.7, if on { [0.62, 0.68, 0.80, 1.0] } else { [0.36, 0.40, 0.49, 1.0] });
        }
        let m = self.m([x, y + thumb / 2.0, 0.0, h - thumb]);
        self.hit([x - 3.0, y, 10.0, h], Act::Scroll([m[1], m[1] + m[3]], rows, n));
    }

    /// The hollow a line is typed in.
    pub fn hollow(&mut self, at: [f32; 4], lit: bool, active: bool) {
        self.rect(at, [0.045, 0.041, 0.035, 1.0]);
        self.shape(Shape::Down, [at[0], at[1], at[2], 4.0], 0.0, [0.0, 0.0, 0.0, 0.7]);
        let m = self.m(at);
        lines(self.c, m, 0.7, [0.0, 0.0, 0.0, 0.95], [0.80, 0.77, 0.68, 0.30]);
        if lit || active {
            let rim = if active { GOLD } else { a(BRONZE, 0.9) };
            lines(self.c, m, 0.7, rim, rim);
        }
    }

    /// What is typed in `at`, from `x`: its words or, with none, `hint`; its caret.
    pub fn typed(&mut self, f: &crate::extras::field::Field, at: [f32; 4], x: f32, hint: &str, now: i64) {
        let y = at[1] + at[3] / 2.0 - 11.4 * 0.55;
        if f.text.is_empty() && !f.active {
            // its first word alone where there is no room for all of it
            let whole = self.width(0.55, hint) <= at[0] + at[2] - x - 3.0;
            self.text(x, y, 0.55, MUTED, if whole { hint } else { hint.split(' ').next().unwrap_or(hint) });
            return;
        }
        let mut shown = f.text.as_str();
        // its end, where it is longer than the line
        while self.width(0.55, shown) > at[0] + at[2] - x - 13.0 {
            let Some((i, _)) = shown.char_indices().nth(1) else { break };
            shown = &shown[i..];
        }
        self.text(x, y, 0.55, WHITE, shown);
        if f.active && now.rem_euclid(1000) < 560 {
            let w = self.width(0.55, shown);
            self.rect([x + 0.8 + w, at[1] + 2.6, 0.9, at[3] - 5.2], GOLD);
        }
    }

    /// A search's line (`extras::field`), as drawn: the glass, its words, its caret,
    /// and the x that clears them.
    pub fn field(&mut self, f: &mut crate::extras::field::Field, at: [f32; 4], hint: &str, now: i64) {
        let lit = self.on(at);
        self.hollow(at, lit, f.active);
        let [x, y, w, h] = at;
        let ink = if f.active || f.on() { GOLD } else { MUTED };
        let (gx, gy) = (x + 8.6, y + h / 2.0 - 0.7);
        self.shape(Shape::Ring, [gx - 3.0, gy - 3.0, 6.0, 6.0], 3.0, ink);
        self.poly([[gx + 1.7, gy + 2.5], [gx + 2.5, gy + 1.7], [gx + 5.0, gy + 4.2], [gx + 4.2, gy + 5.0]], ink);
        self.typed(f, at, x + 16.0, hint, now);
        self.hit(at, Act::Field);
        if f.on() {
            let r = [x + w - 13.0, y, 13.0, h];
            let c = if self.on(r) { RED } else { DIM };
            self.middle(r, 0.55, c, "x");
            self.hit(r, Act::Clear);
        }
    }

    /// A sheet of parchment, or the flat theme's well.
    pub fn parchment(&mut self, at: [f32; 4]) {
        if stone::on() {
            let m = self.m(at);
            self.c.sheet(m);
        } else {
            self.well(at);
        }
    }

    /// A box with a list to choose from under it: what is chosen, in gold where it is not
    /// any, and at its end the arrow, or the x that puts it back to any (`clear`).
    pub fn choose(&mut self, at: [f32; 4], word: &str, set: bool, open: bool, act: Act, clear: Option<Act>) {
        let [x, y, w, h] = at;
        let lit = self.on(at);
        self.hollow(at, lit, open);
        if set {
            self.rect([x + 0.7, y + 0.7, w - 1.4, h - 1.4], a(BRONZE, 0.22));
        }
        // the end it is pressed by: a block of the stone
        let cap = [x + w - 12.6, y + 1.2, 11.4, h - 2.4];
        let hot = clear.is_some() && set && self.on(cap);
        if stone::on() {
            self.shape(Shape::Block(Slab::Mid), cap, 0.0, if hot { [0.95, 0.42, 0.36, 1.0] } else if lit || open { [1.05, 0.92, 0.70, 1.0] } else { [0.78, 0.76, 0.72, 1.0] });
        } else {
            self.shape(Shape::Round, cap, 2.0, if hot { [0.42, 0.13, 0.10, 1.0] } else if lit || open { [0.23, 0.26, 0.36, 1.0] } else { [0.13, 0.155, 0.22, 1.0] });
        }
        self.hit(at, act);
        match clear.filter(|_| set) {
            Some(c) => {
                self.middle(cap, 0.50, if hot { WHITE } else { CREAM }, "x");
                self.hit(cap, c);
            }
            None => self.wedge([cap[0] + cap[2] / 2.0, cap[1] + cap[3] / 2.0], 2.5, !open),
        }
        // where there is no room for "Any chance" it is "Chance"
        let room = w - 18.5;
        let short = word.strip_prefix("Any ").or_else(|| word.strip_prefix("By ")).filter(|_| self.width(0.54, word) > room).map(|s| s[..1].to_uppercase() + &s[1..]);
        let s = self.fit(0.54, short.as_deref().unwrap_or(word), room);
        self.text(x + 5.0, y + h / 2.0 - 11.4 * 0.54, 0.54, if set || open { GOLD } else if lit { WHITE } else { DIM }, &s);
    }

    /// A block that steps a number: down, or up (`more`).
    pub fn stepper(&mut self, at: [f32; 4], more: bool, act: Act) {
        let on = self.button(at, "", false, act);
        let (cx, cy) = (at[0] + at[2] / 2.0, at[1] + at[3] / 2.0);
        let ink = if on { GOLD } else { CREAM };
        for (dy, c) in [(0.7, [0.0, 0.0, 0.0, 0.7]), (0.0, ink)] {
            self.rect([cx - 2.6, cy - 0.6 + dy, 5.2, 1.2], c);
            if more {
                self.rect([cx - 0.6, cy - 2.6 + dy, 1.2, 5.2], c);
            }
        }
    }

    /// The list of a `choose` box at `under`, over all the rest: under it, or over it where
    /// there is no room. `keyed`: the one the keys are on.
    pub fn choices(&mut self, under: [f32; 4], all: &[Choice], keyed: Option<usize>) {
        const R: f32 = 13.6;
        let cols = if all.len() > 12 { 2 } else { 1 };
        let down = all.len().div_ceil(cols);
        let wide = all.iter().map(|c| {
            let note = if c.note.is_empty() { 0.0 } else { self.width(0.46, &c.note) + 9.0 };
            let tag = if c.tag.is_empty() { 0.0 } else { self.width(0.48, &c.tag) + 12.0 };
            self.width(0.54, &c.word) + note + tag + if c.ink.is_some() { 24.0 } else { 15.0 }
        }).fold(0.0, f32::max);
        let cw = wide.max((under[2] - 8.0) / cols as f32);
        let (w, h) = (cw * cols as f32 + 8.0, down as f32 * R + 8.0);
        let x = under[0].min(self.w - w).max(0.0);
        let below = under[1] + under[3] + 2.0;
        let y = if below + h <= self.h + 4.0 { below } else if under[1] - 2.0 - h >= -4.0 { under[1] - 2.0 - h } else { (self.h + 4.0 - h).max(-4.0) };
        self.over_card([x, y, w, h]);
        self.hit([x, y, w, h], Act::Ground);
        if cols == 2 {
            self.rect([x + 4.0 + cw - 0.4, y + 6.0, 0.7, h - 12.0], [0.0, 0.0, 0.0, 0.6]);
        }
        for (i, c) in all.iter().enumerate() {
            let r = [x + 4.0 + (i / down) as f32 * cw, y + 4.0 + (i % down) as f32 * R, cw - if cols == 2 { 1.0 } else { 0.0 }, R];
            let on = self.row(r, 0, c.chosen) || keyed == Some(i);
            if keyed == Some(i) {
                self.rect(r, a(BRONZE, 0.30));
                self.rect([r[0], r[1], 1.1, R], GOLD);
            }
            let mut tx = r[0] + 7.0;
            if let Some(ink) = c.ink {
                self.shape(Shape::Round, [tx, r[1] + 4.4, 5.0, 5.0], 2.5, ink);
                tx += 9.0;
            }
            // (nothing of it, but it may be chosen all the same)
            let ink = if on || c.chosen { GOLD } else if c.none { OFF } else { WHITE };
            self.text(tx, r[1] + 0.8, 0.54, ink, &c.word);
            if !c.note.is_empty() {
                let nx = tx + self.width(0.54, &c.word) + 5.0;
                self.text(nx, r[1] + 1.8, 0.46, [0.60, 0.80, 1.0, 1.0], &c.note);
            }
            self.right(r[0] + r[2] - 5.0, r[1] + 1.6, 0.48, if c.none { OFF } else { MUTED }, &c.tag);
            self.hit(r, c.act);
        }
    }

    /// Something said in the middle of an empty list.
    pub fn empty(&mut self, at: [f32; 4], s: &str) {
        let lines = self.wrap(0.58, s, at[2] - 24.0);
        let y = at[1] + (at[3] * 0.42 - lines.len() as f32 * 6.5).max(6.0);
        for (i, l) in lines.iter().enumerate() {
            self.center(at[0] + at[2] / 2.0, y + i as f32 * 13.0, 0.58, MUTED, l);
        }
    }
}

/// A foot's buttons' height, and what a foot takes of a window with the line over it.
/// One of a list to choose from (`Pane::choices`).
pub struct Choice {
    pub word: String,
    /// said small beside it, and at its end
    pub note: String,
    pub tag: String,
    /// a dot of this colour before it
    pub ink: Option<[f32; 4]>,
    /// there is nothing of it
    pub none: bool,
    pub chosen: bool,
    pub act: Act,
}

pub const FOOT_BUTTON: f32 = 16.0;
pub const FOOT: f32 = 24.0;
/// A tab's height, a search line's.
pub const TAB: f32 = 16.0;
pub const LINE: f32 = 15.0;

pub fn wrap(s: &str, max: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut out = Vec::new();
    for line in s.split('\n') {
        let mut at = String::new();
        for word in line.split(' ') {
            let with = if at.is_empty() { word.to_string() } else { format!("{at} {word}") };
            if at.is_empty() || width(&with) <= max {
                at = with;
            } else {
                out.push(std::mem::replace(&mut at, word.to_string()));
            }
        }
        out.push(at);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_break_between_words() {
        let w = |s: &str| s.len() as f32;
        assert_eq!(wrap("a road of stone\nand moss", 8.0, w), ["a road", "of stone", "and moss"]);
        assert_eq!(wrap("unbreakable", 4.0, w), ["unbreakable"]);
        assert_eq!(wrap("", 4.0, w), [""]);
    }
}

//! The modern PC skin for the start (Esc) menu and the inventory: a dark
//! navy window in the HUD skin's palette, Inter text, hover-highlighted rows,
//! item names beside their icons, an inspect pane on the right with its own
//! wheel scrolling, and context menus without the controller arrow.
//!
//! Every piece is drawn through `Layout` / `Raster` so the start menu and the
//! item menu keep their own input, window tree and hit notes; this module
//! only supplies the pixels and the shared geometry (`start_row_at`,
//! `inv_row_at`, `popup_pos`, `popup_hover`). Controller mode, the Bags grid
//! (`settings::inventory_bags`) and a frame without the dense font stay on
//! the stock PS2 art.

use super::paint::{DIM, FOE, GOLD, HP, MP, WHITE};
use super::shape::Shape;
use super::stone;
use crate::startmenu::Stats;
use crate::ui::Layout;
use render::ui::Anchor;
use vi::ui::{Raster, wide};

pub const FRAME_W: f32 = 640.0;
pub const FRAME_H: f32 = 448.0;
pub const TOP_H: f32 = 44.0;
pub const FOOTER_Y: f32 = 420.0;

/// The three columns under the top bar: the navigator or item list, the
/// transparent character preview, and the character or item pane.
pub const LEFT: [f32; 4] = [8.0, 48.0, 240.0, 414.0];
pub const PREVIEW: [f32; 4] = [248.0, 48.0, 412.0, 414.0];
pub const DETAIL: [f32; 4] = [420.0, 48.0, 632.0, 414.0];

/// Start-menu rows inside the left card.
pub const SROW_X: f32 = 16.0;
pub const SROW_W: f32 = 214.0;
pub const SROW_Y: f32 = 70.0;
pub const SROW_H: f32 = 26.0;
pub const SROW_STEP: f32 = 28.0;
/// Community whole, the longest of the game's menus (its Duel too).
pub const SROWS: i32 = 12;

/// Inventory rows inside the left card.
pub const IROW_X: f32 = 14.0;
pub const IROW_W: f32 = 220.0;
pub const IROW_Y: f32 = 68.0;
pub const IROW_H: f32 = 36.0;
pub const IROW_STEP: f32 = 38.0;
pub const IROWS: i32 = 9;

pub(crate) const BACK: [f32; 4] = [0.020, 0.025, 0.039, 1.0];
pub(crate) const CARD: [f32; 4] = [0.050, 0.060, 0.088, 0.94];
pub(crate) const ROW: [f32; 4] = [0.085, 0.100, 0.142, 0.62];
pub(crate) const ROW_OFF: [f32; 4] = [0.030, 0.036, 0.056, 0.75];
pub(crate) const ROW_SEL: [f32; 4] = [0.135, 0.165, 0.245, 1.0];
pub(crate) const CARD_EDGE: [f32; 4] = [0.36, 0.41, 0.52, 0.50];
pub(crate) const FAINT: [f32; 4] = [0.62, 0.70, 0.88, 0.10];
pub(crate) const MUTED: [f32; 4] = [0.46, 0.50, 0.58, 1.0];
pub(crate) const CHIP: [f32; 4] = [0.13, 0.15, 0.19, 1.0];
pub(crate) const CHIP_EDGE: [f32; 4] = [0.34, 0.36, 0.42, 0.95];
pub(crate) const GOLD_LINE: [f32; 4] = [0.58, 0.49, 0.30, 0.95];
const POPUP: [f32; 4] = [0.070, 0.084, 0.120, 1.0];
const HEAD: [f32; 4] = [0.60, 0.66, 0.78, 1.0];

/// The dense Inter font is loaded (its line box is 21 px; a frame without it
/// answers 0 or the bitmap font's 16).
pub fn ready(r: &dyn Raster) -> bool {
    r.point_size() >= 20
}

pub(crate) fn rect(r: &mut dyn Layout, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let (x0, y0, x1, y1) = (x.round() as i32, y.round() as i32, (x + w).round() as i32, (y + h).round() as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // the page's own ground is a wall of the stone
    if stone::on() && color == BACK {
        return r.shape(Shape::Slab(stone::Slab::Mid), [x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32], 0.0, WALL);
    }
    r.fill_blended(super::paint::tone(color), [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
}

/// How the stone of a page's ground is lit.
const WALL: [f32; 4] = [0.72, 0.70, 0.66, 1.0];

pub(crate) fn rim(r: &mut dyn Layout, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
    r.shape(Shape::Ring, [x, y, w, h], TILE_R, color);
}

/// The corners' radius of a tile (a row, a chip, a slot) and of a card.
const TILE_R: f32 = 4.5;
const CARD_R: f32 = 8.0;

/// A tile's ground, its corners `rim`'s.
pub(crate) fn tile(r: &mut dyn Layout, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
    r.shape(Shape::Round, [x, y, w, h], TILE_R, color);
}

/// A line in the heavier weight, for titles and names.
pub(crate) fn bold(r: &mut dyn Layout, x: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    if !s.is_empty() {
        r.draw_bold([x, y], color, &wide(s), scale);
    }
}

fn bold_w(r: &dyn Layout, scale: f32, s: &str) -> f32 {
    r.bold_width(&wide(s)).max(0) as f32 * scale
}

/// `s` cut to `max_w` in the heavier weight.
fn fit_bold(r: &dyn Layout, scale: f32, s: &str, max_w: f32) -> String {
    let mut out = s.to_string();
    if bold_w(r, scale, s) <= max_w {
        return out;
    }
    while !out.is_empty() && bold_w(r, scale, &out) + bold_w(r, scale, "..") > max_w {
        out.pop();
    }
    out.trim_end().to_string() + ".."
}

/// The Stone theme's headings' size.
const HEADING: f32 = 0.70;

/// How wide `heading` draws `s`.
pub(crate) fn heading_w(r: &dyn Layout, s: &str) -> f32 {
    if stone::on() { bold_w(r, HEADING, &titled(s)) } else { bold_w(r, 0.56, s) }
}

/// A small heading over a list or a group of figures.
pub(crate) fn heading(r: &mut dyn Layout, x: f32, y: f32, s: &str) {
    if stone::on() {
        // as a title is written, not in capitals
        let s = titled(s);
        return bold(r, x, y - 2.0, HEADING, GOLD, &s);
    }
    bold(r, x, y, 0.56, HEAD, s);
}

/// "MAGIC RESISTS" as "Magic Resists"; anything not all in capitals as it is.
fn titled(s: &str) -> String {
    if s.chars().any(|c| c.is_lowercase()) {
        return s.to_string();
    }
    let mut start = true;
    s.chars().map(|c| {
        let c = if start { c } else { c.to_ascii_lowercase() };
        start = !c.is_alphanumeric() && c != '\'';
        c
    }).collect()
}

fn tw(r: &dyn Raster, scale: f32, s: &str) -> f32 {
    r.full_width(&wide(s)) as f32 * scale
}

pub(crate) fn text(r: &mut dyn Layout, x: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    if s.is_empty() {
        return;
    }
    r.draw_string_scaled([x, y], super::paint::ink(color), &wide(s), scale);
}

pub(crate) fn text_right(r: &mut dyn Layout, right: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    let w = tw(r, scale, s);
    text(r, right - w, y, scale, color, s);
}

pub(crate) fn text_center(r: &mut dyn Layout, cx: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    let w = tw(r, scale, s);
    text(r, cx - w / 2.0, y, scale, color, s);
}

/// `s` cut to `max_w` with two dots where it had to be.
pub fn fit(r: &dyn Raster, scale: f32, s: &str, max_w: f32) -> String {
    if tw(r, scale, s) <= max_w {
        return s.to_string();
    }
    let dot = tw(r, scale, "..");
    let mut out = String::new();
    let mut w = 0.0;
    for ch in s.chars() {
        let mut one = [0u8; 4];
        let cw = tw(r, scale, ch.encode_utf8(&mut one));
        if w + cw + dot > max_w {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push_str("..");
    out
}

/// `s` broken into lines no wider than `max_w` at `scale`, its newlines kept
/// and a blank line between paragraphs. Words wider than the pane are cut.
pub fn wrap(r: &dyn Raster, scale: f32, s: &str, max_w: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in s.split('\n') {
        let raw = raw.trim_end();
        if raw.trim().is_empty() {
            if out.last().is_some_and(|l| !l.is_empty()) {
                out.push(String::new());
            }
            continue;
        }
        let mut line = String::new();
        for word in raw.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if tw(r, scale, &candidate) <= max_w {
                line = candidate;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            if tw(r, scale, word) <= max_w {
                line = word.to_string();
                continue;
            }
            let mut piece = String::new();
            for ch in word.chars() {
                let mut next = piece.clone();
                next.push(ch);
                if !piece.is_empty() && tw(r, scale, &next) > max_w {
                    out.push(std::mem::take(&mut piece));
                }
                piece.push(ch);
            }
            line = piece;
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out
}

pub(crate) fn card(r: &mut dyn Layout, area: [f32; 4]) {
    let (x, y, w, h) = (area[0], area[1], area[2] - area[0], area[3] - area[1]);
    r.shape(Shape::Soft, [x - 9.0, y - 5.0, w + 18.0, h + 18.0], 16.0, [0.0, 0.0, 0.0, 0.45]);
    r.shape(Shape::Round, [x, y, w, h], CARD_R, CARD);
    r.shape(Shape::Down, [x + CARD_R, y + 0.6, w - 2.0 * CARD_R, 90.0f32.min(h * 0.5)], 0.0, [0.45, 0.60, 1.0, 0.060]);
    r.shape(Shape::Ring, [x, y, w, h], CARD_R, CARD_EDGE);
}

/// The full-window backdrop of the start menu and the inventory: dark bars
/// and panels around a transparent preview hole, under `Anchor::Frame`.
pub fn draw_backdrop(r: &mut dyn Layout) {
    r.anchor(Anchor::Frame);
    let p = PREVIEW;
    let (pw, ph) = (p[2] - p[0], p[3] - p[1]);
    if !r.grounded() {
        rect(r, 0.0, 0.0, FRAME_W, p[1], BACK);
        rect(r, 0.0, p[1], p[0], ph, BACK);
        rect(r, p[2], p[1], FRAME_W - p[2], ph, BACK);
        rect(r, 0.0, p[3], FRAME_W, FRAME_H - p[3], BACK);
    }
    // the character's picture: the world through a round-cornered window, its
    // foot sinking into the page
    r.shape(Shape::Up, [p[0], p[3] - 96.0, pw, 96.0], 0.0, [BACK[0], BACK[1], BACK[2], 0.92]);
    r.shape(Shape::Down, [p[0], p[1], pw, 40.0], 0.0, [BACK[0], BACK[1], BACK[2], 0.35]);
    let c = CARD_R;
    for (k, x, y) in [(0, p[0], p[1]), (1, p[2] - c, p[1]), (2, p[2] - c, p[3] - c), (3, p[0], p[3] - c)] {
        r.shape(Shape::Corner(k), [x, y, c, c], 0.0, BACK);
    }
    r.shape(Shape::Frame, [p[0], p[1], pw, ph], if stone::on() { 5.0 } else { c }, if stone::on() { WHITE } else { CARD_EDGE });
}

/// The character's name and what it is, over the foot of its picture.
fn nameplate(r: &mut dyn Layout, name: &str, role: &str) {
    let cx = (PREVIEW[0] + PREVIEW[2]) / 2.0;
    let max = PREVIEW[2] - PREVIEW[0] - 16.0;
    let s = fit_bold(r, 0.98, name, max);
    let w = bold_w(r, 0.98, &s);
    bold(r, cx - w / 2.0, PREVIEW[3] - 47.0, 0.98, WHITE, &s);
    let s = fit(r, 0.66, role, max);
    text_center(r, cx, PREVIEW[3] - 25.0, 0.66, GOLD, &s);
}

pub(crate) fn divider(r: &mut dyn Layout, x: f32, y: f32, w: f32) {
    r.shape(Shape::Right, [x, y, w, 1.0], 0.0, [0.75, 0.62, 0.36, 0.75]);
}

/// The world dimmed behind the windows, drawn under their layer: `page` closes
/// a wide window's sides beside a full page (the start menu, the inventory, the
/// abilities), whose middle keeps its view of the character; every other window
/// has the whole picture a shade darker.
pub fn scrim(r: &mut crate::ui::UiRaster, page: bool) {
    let Some(tex) = r.assets.white else { return };
    let (side, top) = (r.ui.side(), r.ui.top());
    let mut fill = |x0: f32, y0: f32, x1: f32, y1: f32, color: [f32; 4]| {
        if x1 > x0 && y1 > y0 {
            r.ui.push_whole(render::ui::Quad { tex, blend: 3, pos: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]], uv: [[0.5; 2]; 4], color, clip: None });
        }
    };
    let (l, t, rr, b) = (-side - 1.0, -top - 1.0, FRAME_W + side + 1.0, FRAME_H + top + 1.0);
    if page && stone::on() {
        let p = PREVIEW;
        wall(r, tex, &[[l, t, rr, p[1]], [l, p[1], p[0], p[3]], [p[2], p[1], rr, p[3]], [l, p[3], rr, b]], [l, t, rr, b]);
        r.grounded = true;
        return;
    }
    if !page {
        fill(l, t, rr, b, [0.010, 0.014, 0.026, 0.50]);
        return;
    }
    // the whole target round the character's picture, one ground from side to
    // side
    let p = PREVIEW;
    fill(l, t, rr, p[1], BACK);
    fill(l, p[1], p[0], p[3], BACK);
    fill(p[2], p[1], rr, p[3], BACK);
    fill(l, p[3], rr, b, BACK);
    lights(r, tex, [l, t, rr, b]);
    r.grounded = true;
}

/// The same ground whole, no picture in it: a screen of its own before the world
/// (the server list, character select).
pub fn ground(r: &mut crate::ui::UiRaster) {
    let Some(tex) = r.assets.white else { return };
    let (side, top) = (r.ui.side(), r.ui.top());
    let (l, t, rr, b) = (-side - 1.0, -top - 1.0, FRAME_W + side + 1.0, FRAME_H + top + 1.0);
    if stone::on() {
        return wall(r, tex, &[[l, t, rr, b]], [l, t, rr, b]);
    }
    r.ui.push_whole(render::ui::Quad { tex, blend: 3, pos: [[l, t], [rr, t], [rr, b], [l, b]], uv: [[0.5; 2]; 4], color: BACK, clip: None });
    lights(r, tex, [l, t, rr, b]);
}

/// A page's ground in the Stone theme: the wall over each of `parts` (x0, y0,
/// x1, y1), darker toward the screen's top and foot.
fn wall(r: &mut crate::ui::UiRaster, tex: usize, parts: &[[f32; 4]], [_, t, _, b]: [f32; 4]) {
    let mut out = Vec::new();
    for &[x0, y0, x1, y1] in parts {
        stone::stone(&mut out, stone::Slab::Mid, [x0, y0, x1 - x0, y1 - y0], WALL);
        // the light falls off the way the whole wall does, part by part
        const BANDS: usize = 16;
        for k in 0..BANDS {
            let (a, z) = (y0 + (y1 - y0) * k as f32 / BANDS as f32, y0 + (y1 - y0) * (k + 1) as f32 / BANDS as f32);
            let at = ((a + z) / 2.0 - t) / (b - t).max(1.0);
            let dark = ((at - 0.42).abs() * 1.7 - 0.25).clamp(0.0, 1.0) * 0.62;
            out.push(([[x0, a], [x1, a], [x1, z], [x0, z]], [[0.5; 2]; 4], [0.0, 0.0, 0.0, dark]));
        }
    }
    for (pos, uv, color) in out {
        r.ui.push_whole(render::ui::Quad { tex, blend: 3, pos, uv, color, clip: None });
    }
}

/// A cool light over the ground's left and a warm one at its right foot.
fn lights(r: &mut crate::ui::UiRaster, tex: usize, [l, t, rr, b]: [f32; 4]) {
    for ([cx, cy, w, h], color) in [
        ([l + 40.0, t + 10.0, 760.0, 560.0], [0.20, 0.34, 0.78, 0.26]),
        ([rr - 30.0, b - 10.0, 700.0, 520.0], [0.62, 0.42, 0.16, 0.17]),
        ([rr - 60.0, t - 10.0, 520.0, 300.0], [0.30, 0.24, 0.62, 0.13]),
    ] {
        for (pos, uv) in super::shape::quads(Shape::Glow, [cx - w / 2.0, cy - h / 2.0, w, h], 0.0) {
            r.ui.push_whole(render::ui::Quad { tex, blend: 3, pos, uv, color, clip: None });
        }
    }
}

fn key_hint(r: &mut dyn Layout, x: f32, key: &str, label: &str) -> f32 {
    use crate::pointer::key as K;
    let y = FOOTER_Y + 6.5;
    let kw = tw(r, 0.58, key).max(14.0) + 10.0;
    tile(r, x, y, kw, 15.0, CHIP);
    rim(r, x, y, kw, 15.0, CHIP_EDGE);
    text_center(r, x + kw / 2.0, y + 1.0, 0.58, WHITE, key);
    let lx = x + kw + 6.0;
    text(r, lx, y + 0.6, 0.62, DIM, label);
    let end = lx + tw(r, 0.62, label);
    // the hint is its key's button for the pointer
    let k = match key {
        "Enter" => Some(K::CROSS),
        "Esc" => Some(K::TRIANGLE),
        "Q" => Some(K::SQUARE),
        _ => None,
    };
    if let Some(k) = k {
        r.note_key([x, y - 2.0, end + 4.0, y + 17.0], k);
    }
    end + 18.0
}

/// A list row's ground: flat, a shade off the card; the lit one brighter with
/// the gold bar down its left.
pub(crate) fn row_ground(r: &mut dyn Layout, rr: [f32; 4], active: bool) {
    let (w, h) = (rr[2] - rr[0], rr[3] - rr[1]);
    if active && stone::on() {
        r.shape(Shape::Block(stone::Slab::Light), [rr[0], rr[1], w, h], 0.0, [0.86, 0.67, 0.42, 1.0]);
        return rim(r, rr[0], rr[1], w, h, [0.85, 0.70, 0.40, 0.65]);
    }
    tile(r, rr[0], rr[1], w, h, if active { ROW_SEL } else { ROW });
    if active {
        r.shape(Shape::Right, [rr[0] + 2.0, rr[1] + 1.0, w * 0.75, h - 2.0], 0.0, [1.0, 0.78, 0.36, 0.17]);
        rim(r, rr[0], rr[1], w, h, [0.85, 0.70, 0.40, 0.42]);
        r.shape(Shape::Round, [rr[0] + 2.4, rr[1] + h * 0.22, 2.6, h * 0.56], 1.3, GOLD);
    }
}

/// The row under the pointer, not the one chosen.
pub(crate) fn row_hover(r: &mut dyn Layout, rr: [f32; 4]) {
    let (w, h) = (rr[2] - rr[0], rr[3] - rr[1]);
    if stone::on() {
        r.shape(Shape::Block(stone::Slab::Light), [rr[0], rr[1], w, h], 0.0, [0.66, 0.60, 0.50, 1.0]);
    } else {
        tile(r, rr[0], rr[1], w, h, ROW_SEL);
    }
    rim(r, rr[0], rr[1], w, h, [0.85, 0.70, 0.40, 0.40]);
}

pub(crate) fn footer(r: &mut dyn Layout, hints: &[(&str, &str)]) {
    let mut x = 16.0;
    for &(key, label) in hints {
        x = key_hint(r, x, key, label);
    }
}

fn stat_bar(r: &mut dyn Layout, x: f32, y: f32, w: f32, h: f32, frac: f32, color: [f32; 4]) {
    let round = h / 2.0;
    if stone::on() {
        return r.gauge([x, y, w, h], frac, color);
    }
    r.shape(Shape::Round, [x, y, w, h], round, [0.095, 0.112, 0.155, 1.0]);
    let f = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
    if f > 0.0 {
        let fw = (w * f).max(h);
        r.shape(Shape::Round, [x, y, fw, h], round, color);
        r.shape(Shape::Down, [x + round * 0.6, y + 0.4, fw - round * 1.2, h * 0.6], 0.0, [1.0, 1.0, 1.0, 0.26]);
    }
}

/// One row of the start menu list, prepared from its client menu entry.
pub struct StartRow {
    pub text: String,
    pub dim: bool,
    pub sub: bool,
    /// The key that opens it from play.
    pub key: Option<String>,
}

/// The start menu's list on the left, the character summary on the right.
pub struct StartView<'a> {
    /// The menus from the root down to the one shown, by name.
    pub crumbs: &'a [String],
    /// The rows shown, from `top`, of the menu's `count`.
    pub rows: &'a [StartRow],
    pub count: i32,
    pub sel: i32,
    pub top: i32,
    pub hover: Option<i32>,
    pub stats: &'a Stats,
    pub name: &'a str,
    pub role: &'a str,
    pub location: &'a str,
}

/// The row under frame point `p` in the modern start-menu list, if any.
pub fn start_row_at(p: [f32; 2], count: i32, top: i32) -> Option<i32> {
    if p[0] < SROW_X || p[0] > SROW_X + SROW_W || p[1] < SROW_Y {
        return None;
    }
    let rel = p[1] - SROW_Y;
    let i = (rel / SROW_STEP).floor() as i32;
    if !(0..SROWS).contains(&i) || rel - i as f32 * SROW_STEP > SROW_H {
        return None;
    }
    let row = top + i;
    (row >= 0 && row < count).then_some(row)
}

pub(crate) fn scrollbar(r: &mut dyn Layout, x: f32, y: f32, h: f32, shown: i32, count: i32, top: i32, active: bool) {
    if count <= shown {
        return;
    }
    r.shape(Shape::Round, [x + 0.5, y, 3.0, h], 1.5, [0.13, 0.15, 0.20, 0.9]);
    let track = h - 2.0;
    let thumb = (track * shown as f32 / count as f32).max(18.0);
    let t = top as f32 / (count - shown).max(1) as f32;
    let ty = y + 1.0 + (track - thumb) * t.clamp(0.0, 1.0);
    r.shape(Shape::Round, [x + 0.25, ty, 3.5, thumb], 1.75, if active { [0.62, 0.68, 0.80, 1.0] } else { [0.36, 0.40, 0.49, 1.0] });
}

/// Draw the modern start menu's top bar, left list, stats panel and footer.
/// The caller has already drawn the backdrop and leaves the anchor at
/// `Anchor::Middle`. The breadcrumbs above the menu shown, each with how many
/// menus back it is, for the pointer.
pub fn start_menu(r: &mut dyn Layout, v: &StartView) -> Vec<([f32; 4], i32)> {
    // Top bar: the menu's breadcrumb on the left, the character on the right.
    r.shape(Shape::Round, [14.0, 13.5, 3.0, 18.0], 1.5, GOLD);
    let mut bx = 25.0;
    let mut back = Vec::new();
    for (i, name) in v.crumbs.iter().enumerate() {
        let above = (v.crumbs.len() - 1 - i) as i32;
        let (s, w) = if above == 0 {
            let s = fit_bold(r, 1.0, name, 200.0);
            let w = bold_w(r, 1.0, &s);
            bold(r, bx, 11.5, 1.0, WHITE, &s);
            (s, w)
        } else {
            let s = fit(r, 0.76, name, 90.0);
            let w = tw(r, 0.76, &s);
            text(r, bx, 14.2, 0.76, DIM, &s);
            (s, w)
        };
        let _ = s;
        if above > 0 {
            back.push(([bx - 5.0, 6.0, bx + w + 5.0, 38.0], above));
            text(r, bx + w + 8.0, 14.2, 0.76, MUTED, "/");
            bx += w + 22.0;
        } else {
            bx += w;
        }
    }
    if !v.location.is_empty() {
        let max_w = (624.0 - bx - 16.0).max(40.0);
        let s = fit(r, 0.68, &v.location.replace('\n', " "), max_w);
        text_right(r, 626.0, 15.0, 0.68, DIM, &s);
        nameplate(r, v.name, v.role);
    }

    // Left card: the options.
    card(r, LEFT);
    let count = v.rows.len() as i32;
    let head = if v.crumbs.len() > 1 { v.crumbs[v.crumbs.len() - 1].to_uppercase() } else { "OPTIONS".to_string() };
    let head = fit_bold(r, 0.56, &head, 150.0);
    heading(r, 19.0, 54.5, &head);
    if count == 0 {
        text_center(r, (LEFT[0] + LEFT[2]) / 2.0, 160.0, 0.72, DIM, "No options");
    }
    let active_row = v.hover.unwrap_or(v.sel);
    for i in 0..SROWS.min(count) {
        let row = v.top + i;
        let Some(item) = v.rows.get(i as usize) else { break };
        let ry = SROW_Y + i as f32 * SROW_STEP;
        let active = row == active_row;
        let rr = [SROW_X, ry, SROW_X + SROW_W, ry + SROW_H];
        row_ground(r, rr, active);
        // the number key that picks it
        if row < 10 {
            text_center(r, rr[0] + 17.0, rr[1] + 7.0, 0.54, if active { GOLD } else { MUTED }, &((row + 1) % 10).to_string());
        }
        let color = if item.dim { MUTED } else if active { GOLD } else { WHITE };
        let max_w = SROW_W - 46.0 - if item.sub { 18.0 } else if item.key.is_some() { 34.0 } else { 0.0 };
        let label = fit(r, 0.74, &item.text, max_w);
        text(r, rr[0] + 30.0, rr[1] + 4.9, 0.74, color, &label);
        if let Some(k) = &item.key {
            text_right(r, rr[2] - 10.0, rr[1] + 7.0, 0.54, if active { GOLD } else { MUTED }, k);
        }
        if item.sub {
            text_right(r, rr[2] - 12.0, rr[1] + 4.9, 0.74, if active { GOLD } else { MUTED }, "\u{203a}");
        }
    }
    scrollbar(r, LEFT[2] - 6.0, SROW_Y, SROWS as f32 * SROW_STEP - 3.0, SROWS, v.count, v.top, true);

    // Right card: the character's figures.
    stats_card(r, v);
    let back_to = if v.crumbs.len() > 1 { "Back" } else { "Close" };
    footer(r, &[("Enter", "Select"), ("Esc", back_to), ("1-0", "Pick"), ("W S", "Move"), ("Ctrl Space", "Search everything")]);
    back
}

fn stats_card(r: &mut dyn Layout, v: &StartView) {
    let st = v.stats;
    card(r, DETAIL);
    let (x, right) = (DETAIL[0] + 12.0, DETAIL[2] - 12.0);
    let w = right - x;
    heading(r, x, 54.5, "CHARACTER");

    let hp = if st.max_hp > 0 { st.hp.clamp(0, st.max_hp) as f32 / st.max_hp as f32 } else { 0.0 };
    text(r, x, 73.0, 0.64, DIM, "Hit Points");
    text_right(r, right, 72.0, 0.70, WHITE, &format!("{}/{}", st.hp, st.max_hp));
    stat_bar(r, x, 89.0, w, 8.0, hp, stone::health(HP));

    let mp = if st.max_power > 0 { st.power.clamp(0, st.max_power) as f32 / st.max_power as f32 } else { 0.0 };
    text(r, x, 103.0, 0.64, DIM, "Power");
    text_right(r, right, 102.0, 0.70, WHITE, &format!("{}/{}", st.power, st.max_power));
    stat_bar(r, x, 119.0, w, 8.0, mp, MP);

    // Armor class and Tunar side by side.
    let cw = (w - 8.0) / 2.0;
    for (k, (label, value)) in [("Armor", st.ac.to_string()), ("Tunar", st.tunar.to_string())].into_iter().enumerate() {
        let cx = x + k as f32 * (cw + 8.0);
        tile(r, cx, 138.0, cw, 34.0, ROW_OFF);
        rim(r, cx, 138.0, cw, 34.0, FAINT);
        text(r, cx + 8.0, 141.0, 0.52, MUTED, label);
        bold(r, cx + 8.0, 153.6, 0.82, WHITE, &value);
    }

    // the effects, one to a line, as many as the card holds; under a few of
    // them the keys that open the windows from play
    let keys: Vec<_> = crate::play::SHORTCUTS.iter().enumerate().filter_map(|(n, &(_, name, _))| crate::play::window_key_name(n).map(|k| (name, k))).collect();
    const LINES: usize = 13;
    if !keys.is_empty() && st.effects.len() <= 4 {
        let top = DETAIL[3] - 14.0 - keys.len() as f32 * 14.5;
        rect(r, x, top - 23.0, w, 1.0, FAINT);
        heading(r, x, top - 16.0, "SHORTCUTS");
        for (i, (name, k)) in keys.iter().enumerate() {
            let y = top + i as f32 * 14.5;
            text(r, x, y, 0.60, DIM, name);
            text_right(r, right, y + 0.6, 0.56, MUTED, k);
        }
    }
    heading(r, x, 184.0, "EFFECTS");
    let effects: Vec<String> = st.effects.iter().map(|e| String::from_utf16_lossy(e)).filter(|e| !e.trim().is_empty()).collect();
    if effects.is_empty() {
        text(r, x, 200.0, 0.64, MUTED, "None");
        return;
    }
    text_right(r, right, 184.0, 0.58, MUTED, &effects.len().to_string());
    let shown = if effects.len() > LINES { LINES - 1 } else { effects.len() };
    for (i, name) in effects.iter().take(shown).enumerate() {
        let s = fit(r, 0.64, name.trim(), w);
        text(r, x, 200.0 + i as f32 * 15.5, 0.64, DIM, &s);
    }
    if effects.len() > shown {
        text(r, x, 200.0 + shown as f32 * 15.5, 0.64, MUTED, &format!("+{} more", effects.len() - shown));
    }
}

/// One item row's data for the modern inventory list.
pub struct InvRow<'a> {
    pub icon: i32,
    pub name: &'a str,
    pub qty: i64,
    pub badge: Option<&'a str>,
    /// what the player marked it (`extras::marks`)
    pub mark: Option<crate::extras::marks::Mark>,
}

/// The inventory list, its inspect pane and its tabs.
pub struct InvView<'a> {
    pub title: &'a str,
    pub tabs: &'a [String],
    pub active_tab: usize,
    pub summary: &'a str,
    pub rows: &'a [InvRow<'a>],
    pub sel: i32,
    pub top: i32,
    pub hover: Option<i32>,
    pub pointer: Option<[f32; 2]>,
    /// The hovered or selected item's name and inspect text (without the
    /// name line).
    pub detail: Option<(&'a str, &'a str)>,
    pub detail_hover: bool,
    /// The item being placed after the action menu's Move, shown in the
    /// left card's header while the list is in its move mode.
    pub moving: Option<&'a str>,
    /// the list is narrowed by the search
    pub searching: bool,
    /// the marks' keys are said at the foot (the player's own pack)
    pub marks: bool,
}

/// What the inventory draw recorded: each tab's hit box, each shown row's
/// hit box and row index, and how the inspect pane's lines fit.
#[derive(Default)]
pub struct InvLayout {
    pub tabs: Vec<[f32; 4]>,
    pub rows: Vec<([f32; 4], i32)>,
    pub detail_total: i32,
    pub detail_visible: i32,
    pub detail_max: i32,
}

pub(crate) fn top_bar(r: &mut dyn Layout, title: &str, tabs: &[String], active: Option<usize>, pointer: Option<[f32; 2]>, summary: &str) -> Vec<[f32; 4]> {
    r.shape(Shape::Round, [14.0, 13.5, 3.0, 18.0], 1.5, GOLD);
    let title = fit_bold(r, 1.0, title, 220.0);
    bold(r, 25.0, 11.5, 1.0, WHITE, &title);
    let mut x = 25.0 + bold_w(r, 1.0, &title) + 22.0;
    let mut hits = Vec::new();
    for (i, label) in tabs.iter().enumerate() {
        let label = fit(r, 0.72, label, 116.0);
        let w = tw(r, 0.72, &label) + 22.0;
        let rr = [x, 10.0, x + w, 36.0];
        let is_active = active == Some(i);
        let is_hover = pointer.is_some_and(|p| in_rect(rr, p));
        if is_active {
            tile(r, rr[0], rr[1], rr[2] - rr[0], 26.0, ROW_SEL);
            rim(r, rr[0], rr[1], rr[2] - rr[0], 26.0, GOLD_LINE);
            r.shape(Shape::Round, [(rr[0] + rr[2]) / 2.0 - 8.0, rr[3] - 3.2, 16.0, 2.0], 1.0, GOLD);
        } else if is_hover {
            tile(r, rr[0], rr[1], rr[2] - rr[0], 26.0, CHIP);
            rim(r, rr[0], rr[1], rr[2] - rr[0], 26.0, CHIP_EDGE);
        } else {
            tile(r, rr[0], rr[1], rr[2] - rr[0], 26.0, ROW_OFF);
            rim(r, rr[0], rr[1], rr[2] - rr[0], 26.0, FAINT);
        }
        text_center(r, (rr[0] + rr[2]) / 2.0, 13.4, 0.72, if is_active || is_hover { GOLD } else { DIM }, &label);
        hits.push(rr);
        x += w + 4.0;
    }
    if !summary.is_empty() {
        let max_w = (624.0 - x - 8.0).max(50.0);
        let s = fit(r, 0.66, summary, max_w);
        text_right(r, 624.0, 14.2, 0.66, DIM, &s);
    }
    hits
}

/// Whether frame point `p` is inside `r`.
pub fn in_rect(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3]
}

/// Inventory row `i` from the top of the visible list.
pub fn inv_row_rect(i: i32) -> [f32; 4] {
    let y = IROW_Y + i as f32 * IROW_STEP;
    [IROW_X, y, IROW_X + IROW_W, y + IROW_H]
}

/// The inventory row under frame point `p`, if one is shown.
pub fn inv_row_at(p: [f32; 2], count: i32, top: i32) -> Option<i32> {
    if p[0] < IROW_X || p[0] > IROW_X + IROW_W || p[1] < IROW_Y {
        return None;
    }
    let rel = p[1] - IROW_Y;
    let i = (rel / IROW_STEP).floor() as i32;
    if !(0..IROWS).contains(&i) || rel - i as f32 * IROW_STEP > IROW_H {
        return None;
    }
    let row = top + i;
    (row >= 0 && row < count).then_some(row)
}

fn icon_tile(r: &mut dyn Layout, icon: i32, x: f32, y: f32) {
    if r.has(icon as u32) {
        r.stretch_blit(icon as u32, 0, [x as i32, y as i32], [66, 26], [0, 0], [114, 44], 3, 1.0);
    } else {
        tile(r, x, y, 66.0, 26.0, [0.14, 0.155, 0.19, 0.95]);
        rim(r, x, y, 66.0, 26.0, [0.32, 0.34, 0.40, 0.9]);
        text_center(r, x + 33.0, y + 3.0, 0.84, MUTED, "?");
    }
}

/// Draw the modern inventory: tabs in the top bar, the item list on the
/// left, the inspect pane on the right, and the footer hints. `scroll` is
/// the inspect pane's first visible line, clamped in place.
pub fn inventory(r: &mut dyn Layout, v: &InvView, scroll: &mut i32) -> InvLayout {
    let mut out = InvLayout { tabs: top_bar(r, v.title, v.tabs, Some(v.active_tab), v.pointer, v.summary), ..Default::default() };
    let count = v.rows.len() as i32;

    // Left card: item rows.
    card(r, LEFT);
    heading(r, 19.0, 54.5, "ITEMS");
    if let Some(name) = v.moving {
        let s = fit(r, 0.56, &format!("Moving: {name}"), 142.0);
        text_right(r, LEFT[2] - 10.0, 55.0, 0.56, GOLD, &s);
    }
    if count == 0 {
        text_center(r, (LEFT[0] + LEFT[2]) / 2.0, 220.0, 0.72, DIM, if v.searching { "Nothing matches" } else { "No items" });
    }
    for i in 0..IROWS {
        let row = v.top + i;
        let rr = inv_row_rect(i);
        let w = rr[2] - rr[0];
        let h = rr[3] - rr[1];
        if row < 0 || row >= count {
            tile(r, rr[0], rr[1], w, h, ROW_OFF);
            continue;
        }
        let Some(item) = v.rows.get(row as usize) else { continue };
        let active = row == v.sel;
        let hovered_slot = v.hover == Some(row) || active;
        row_ground(r, rr, active);
        let slot = [rr[0] + 3.0, rr[1] + 2.0, rr[0] + 75.0, rr[3] - 2.0];
        rim(r, slot[0], slot[1], slot[2] - slot[0], slot[3] - slot[1], if hovered_slot { GOLD } else { FAINT });
        icon_tile(r, item.icon, rr[0] + 6.0, rr[1] + 5.0);
        let name = fit(r, 0.72, item.name, 108.0);
        text(r, rr[0] + 81.0, rr[1] + 7.0, 0.72, if active { GOLD } else { WHITE }, &name);
        if item.qty > 1 {
            text_right(r, rr[0] + 214.0, rr[1] + 8.0, 0.62, GOLD, &format!("x{}", item.qty));
        }
        if let Some(m) = item.mark {
            crate::extras::shelf::draw_mark(r, m, rr[0] + 82.0, rr[1] + 22.6);
        }
        if let Some(badge) = item.badge {
            let color = if badge == "unusable" { FOE } else { MUTED };
            text_right(r, rr[0] + 214.0, rr[1] + 21.0, 0.50, color, badge);
        }
        out.rows.push((rr, row));
    }
    scrollbar(r, LEFT[2] - 5.0, IROW_Y, IROWS as f32 * IROW_STEP - 2.0, IROWS, count, v.top, v.hover.is_some());

    // Right card: the item inspect pane.
    card(r, DETAIL);
    let x0 = DETAIL[0] + 12.0;
    let tw = 178.0;
    let right = DETAIL[2] - 12.0;
    if let Some((title, body)) = v.detail {
        let mut y = 56.0;
        let title_lines = wrap(r, 0.82, title, tw);
        for line in title_lines.iter().take(2) {
            bold(r, x0, y, 0.82, GOLD, line);
            y += 19.0;
        }
        y += 2.0;
        divider(r, x0, y, tw);
        y += 7.0;
        let body_lines = wrap(r, 0.68, body, tw);
        let line_h = 15.0;
        let avail = (DETAIL[3] - 12.0) - y;
        let visible = (avail / line_h).floor().max(1.0) as i32;
        let total = body_lines.len() as i32;
        let max_scroll = (total - visible).max(0);
        *scroll = (*scroll).clamp(0, max_scroll);
        for k in 0..visible {
            if let Some(line) = body_lines.get((*scroll + k) as usize).filter(|l| !l.is_empty()) {
                text(r, x0, y + k as f32 * line_h, 0.68, WHITE, line);
            }
        }
        if max_scroll > 0 {
            let sx = right - 8.0;
            let (sy, sh) = (y, (DETAIL[3] - 12.0) - 2.0 - y);
            r.shape(Shape::Round, [sx + 0.5, sy, 3.0, sh], 1.5, [0.13, 0.15, 0.20, 0.9]);
            let track = sh - 2.0;
            let thumb = (track * visible as f32 / total as f32).max(20.0);
            let t = *scroll as f32 / max_scroll as f32;
            r.shape(Shape::Round, [sx + 0.25, sy + 1.0 + (track - thumb) * t, 3.5, thumb], 1.75, if v.detail_hover { [0.62, 0.68, 0.80, 1.0] } else { [0.36, 0.40, 0.49, 1.0] });
        }
        out.detail_total = total;
        out.detail_visible = visible;
        out.detail_max = max_scroll;
    } else {
        text_center(r, (DETAIL[0] + DETAIL[2]) / 2.0, 214.0, 0.74, DIM, "Hover an item");
        text_center(r, (DETAIL[0] + DETAIL[2]) / 2.0, 233.0, 0.64, MUTED, "to inspect it");
    }
    if v.moving.is_some() {
        footer(r, &[("Click", "Place"), ("Enter", "Swap"), ("Esc", "Cancel")]);
    } else if v.marks {
        footer(r, &[("Click", "Select"), ("/", "Search"), ("J", "Junk"), ("L", "Lock"), ("Wheel", "Scroll"), ("Esc", "Back")]);
    } else {
        footer(r, &[("Click", "Select"), ("Wheel", "Scroll"), ("Esc", "Back")]);
    }
    out
}

/// Where an item's action menu opens: beside its row, clear of the item
/// list, clamped inside the picture.
pub fn popup_pos(row: i32, actions: i32) -> [i32; 2] {
    let row = row.clamp(0, IROWS - 1);
    let h = actions.max(1) as f32 * 26.0 + 12.0;
    let y = (IROW_Y + row as f32 * IROW_STEP).min(DETAIL[3] - h - 4.0).max(DETAIL[1] + 4.0);
    [252, y.round() as i32]
}

fn popup_size(r: &dyn Raster, labels: &[String]) -> (f32, f32) {
    let widest = labels.iter().map(|l| tw(r, 0.72, l)).fold(0.0_f32, f32::max);
    ((widest + 30.0).clamp(110.0, 236.0), labels.len() as f32 * 26.0 + 12.0)
}

/// The popup row under frame point `p` (for hover highlighting).
pub fn popup_hover(r: &dyn Raster, pos: [i32; 2], labels: &[String], p: [f32; 2]) -> Option<i32> {
    if labels.is_empty() {
        return None;
    }
    let (w, h) = popup_size(r, labels);
    let area = [pos[0] as f32, pos[1] as f32, pos[0] as f32 + w, pos[1] as f32 + h];
    if !in_rect(area, p) || p[0] < area[0] + 4.0 || p[0] > area[2] - 4.0 {
        return None;
    }
    let rel = p[1] - (area[1] + 6.0);
    if rel < 0.0 {
        return None;
    }
    let i = (rel / 26.0).floor() as i32;
    if i < 0 || i as usize >= labels.len() || rel - i as f32 * 26.0 > 24.0 {
        return None;
    }
    Some(i)
}

/// Draw an item's action menu with the controller arrow replaced by a
/// highlighted row. Returns the rows' hit boxes in order.
pub fn popup(r: &mut dyn Layout, pos: [i32; 2], labels: &[String], sel: i32) -> Vec<[f32; 4]> {
    if labels.is_empty() {
        return Vec::new();
    }
    let (w, h) = popup_size(r, labels);
    let (x, y) = (pos[0] as f32, pos[1] as f32);
    r.shape(Shape::Soft, [x - 14.0, y - 9.0, w + 28.0, h + 28.0], 20.0, [0.0, 0.0, 0.0, 0.70]);
    r.shape(Shape::Round, [x, y, w, h], CARD_R, POPUP);
    r.shape(Shape::Down, [x + CARD_R, y + 0.6, w - 2.0 * CARD_R, h * 0.5], 0.0, [0.45, 0.60, 1.0, 0.07]);
    r.shape(Shape::Ring, [x, y, w, h], CARD_R, [0.42, 0.48, 0.60, 0.8]);
    let mut hits = Vec::new();
    for (i, label) in labels.iter().enumerate() {
        let ry = y + 6.0 + i as f32 * 26.0;
        let rr = [x + 4.0, ry, x + w - 4.0, ry + 24.0];
        let active = i as i32 == sel;
        if active {
            row_ground(r, rr, true);
        }
        let s = fit(r, 0.72, label, w - 30.0);
        text(r, rr[0] + 10.0, ry + 4.0, 0.72, if active { GOLD } else { WHITE }, &s);
        hits.push(rr);
    }
    hits
}

/// One row of the quick-slot / weapon-set chooser.
pub struct PickRow {
    pub label: String,
    pub value: String,
    pub enabled: bool,
}

/// The quick-slot or weapon-set chooser shown after an item's Quick Slot or
/// Prepare action.
pub struct PickerView<'a> {
    pub title: &'a str,
    pub tabs: &'a [String],
    pub active_tab: usize,
    pub heading: &'a str,
    pub item: Option<&'a str>,
    pub note: &'a str,
    pub rows: &'a [PickRow],
    pub selected: i32,
}

#[derive(Default)]
pub struct PickerLayout {
    pub rows: Vec<([f32; 4], i32)>,
}

/// Draw the chooser's list in the right card, its instructions on the left.
pub fn picker(r: &mut dyn Layout, v: &PickerView) -> PickerLayout {
    let _ = top_bar(r, v.title, v.tabs, Some(v.active_tab), None, "");
    card(r, LEFT);
    bold(r, 20.0, 60.0, 0.86, GOLD, v.heading);
    let mut y = 92.0;
    if let Some(item) = v.item {
        for line in wrap(r, 0.78, item, LEFT[2] - LEFT[0] - 32.0).into_iter().take(3) {
            text(r, 20.0, y, 0.78, WHITE, &line);
            y += 18.0;
        }
        y += 8.0;
    }
    for line in wrap(r, 0.68, v.note, LEFT[2] - LEFT[0] - 32.0).into_iter().take(7) {
        text(r, 20.0, y, 0.68, DIM, &line);
        y += 15.0;
    }

    card(r, DETAIL);
    let (x0, x1) = (DETAIL[0] + 12.0, DETAIL[2] - 12.0);
    let mut out = PickerLayout::default();
    let w = x1 - x0;
    for (i, row) in v.rows.iter().enumerate() {
        let ry = 58.0 + i as f32 * 28.0;
        let active = i as i32 == v.selected;
        let rr = [x0, ry, x1, ry + 26.0];
        row_ground(r, rr, active);
        let lc = if !row.enabled { MUTED } else if active { GOLD } else { WHITE };
        let label = fit(r, 0.70, &row.label, w * 0.48);
        text(r, rr[0] + 11.0, ry + 4.4, 0.70, lc, &label);
        let vc = if !row.enabled { MUTED } else if active { WHITE } else { DIM };
        let value = fit(r, 0.64, &row.value, w * 0.46);
        text_right(r, rr[2] - 10.0, ry + 4.8, 0.64, vc, &value);
        out.rows.push((rr, i as i32));
    }
    footer(r, &[("Enter", "Choose"), ("Esc", "Back")]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The modern rows share their geometry with hit testing: a point in a
    /// row's box names that row, the gap and the frame around it none, and
    /// rows scrolled off the list are not there.
    #[test]
    fn modern_rows_hit_where_they_are_drawn() {
        let p = |x: f32, y: f32| [x, y];
        let at = |i: i32, dy: f32| p(90.0, SROW_Y + SROW_STEP * i as f32 + dy);
        assert_eq!(start_row_at(at(2, 10.0), 7, 0), Some(2));
        assert_eq!(start_row_at(at(6, 20.0), 14, 2), Some(8));
        assert_eq!(start_row_at(at(0, SROW_H + 0.5), 7, 0), None, "the gap between rows");
        assert_eq!(start_row_at(p(240.0, 80.0), 7, 0), None, "beside the list");
        assert_eq!(start_row_at(at(6, 10.0), 3, 0), None, "past the last entry");
        assert!(SROW_Y + SROW_STEP * SROWS as f32 <= LEFT[3] && IROW_Y + IROW_STEP * IROWS as f32 <= LEFT[3], "the rows end inside the card");
        assert_eq!(inv_row_at(p(100.0, 68.0 + 38.0 * 3.0 + 12.0), 4, 0), Some(3));
        assert_eq!(inv_row_at(p(100.0, 68.0 + 38.0 * 5.0 + 12.0), 2, 0), None);
        assert!(in_rect(DETAIL, [500.0, 200.0]));
        assert!(!in_rect(DETAIL, [410.0, 200.0]));
    }

    /// The action menu opens beside its item's row and stays inside the
    /// picture; its hover test meets the rows it drew, not the gaps.
    #[test]
    fn the_action_menu_positions_and_hovers_its_rows() {
        let pos = popup_pos(2, 5);
        assert_eq!(pos[0], 252);
        assert_eq!(pos[1], (68 + 2 * 38) as i32);
        let low = popup_pos(IROWS - 1, 5);
        assert!(low[1] + 5 * 26 + 12 <= DETAIL[3] as i32, "kept above the bottom of the card: {low:?}");
        let labels: Vec<String> = ["Use", "Inspect", "Quick Slot", "Move", "Destroy"].iter().map(|s| s.to_string()).collect();
        let r = crate::pointer::testing::NullRaster;
        assert_eq!(popup_hover(&r, pos, &labels, [pos[0] as f32 + 30.0, pos[1] as f32 + 30.0]), Some(0));
        assert_eq!(popup_hover(&r, pos, &labels, [pos[0] as f32 + 30.0, pos[1] as f32 + 6.0 + 26.0 + 10.0]), Some(1));
        assert_eq!(popup_hover(&r, pos, &labels, [pos[0] as f32 + 30.0, pos[1] as f32 + 6.0 + 25.0]), None, "between rows");
        assert_eq!(popup_hover(&r, pos, &labels, [pos[0] as f32 + 2.0, pos[1] as f32 + 30.0]), None, "the frame");
    }

    /// Text wraps at the pane's width, keeps paragraph breaks, and cuts a
    /// word too long for a line instead of running past it.
    #[test]
    fn inspect_text_wraps_inside_the_pane() {
        let r = crate::pointer::testing::NullRaster;
        let lines = wrap(&r, 1.0, "Rock of Freeport\n \nA mossy stone humming with old magic. Supercalifragilisticexpialidocious", 160.0);
        assert_eq!(lines[0], "Rock of Freeport");
        assert_eq!(lines[1], "", "the paragraph stays apart");
        for line in &lines {
            assert!(line.chars().count() * 8 <= 160, "too wide: {line:?}");
        }
        assert_eq!(lines.iter().filter(|l| l.starts_with("Super") || l.starts_with("expial")).count(), 2, "the long word was cut: {lines:?}");
        assert_eq!(wrap(&r, 1.0, "a\n\nb", 100.0), vec!["a", "", "b"]);
        assert_eq!(fit(&r, 1.0, "abcdefghij", 40.0), "abc..");
        assert_eq!(fit(&r, 1.0, "abc", 40.0), "abc");
    }
}

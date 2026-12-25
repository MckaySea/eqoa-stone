//! The modern HUD skin's paint primitives: flat panels, bars and text in the
//! HUD's own frame pixels. `rect`/`text` push through `Ui::push`, so a piece's
//! anchor, HUD scale and Move HUD shift apply; `raw` builds quads for what
//! floats over the world (cut only to the target).

use super::shape::{self, Shape};
use crate::ui::UiRaster;
use render::ui::{Quad, Ui, WHOLE};
use vi::ui::wide;

pub const PANEL: [f32; 4] = [0.040, 0.048, 0.070, 0.88];
pub const PANEL_SOLID: [f32; 4] = [0.040, 0.048, 0.070, 0.97];
/// A card's shadow's blue, black to the eye: what a HUD piece covers is counted
/// without it (`hudlayout::covered`).
pub const SHADE: f32 = 0.002;
pub const EDGE: [f32; 4] = [0.36, 0.41, 0.52, 0.75];
pub const TRACK: [f32; 4] = [0.095, 0.112, 0.155, 0.95];
pub const WHITE: [f32; 4] = [0.96, 0.95, 0.90, 1.0];
pub const DIM: [f32; 4] = [0.66, 0.69, 0.75, 1.0];
pub const GOLD: [f32; 4] = [1.0, 0.84, 0.45, 1.0];
pub const HP: [f32; 4] = [0.20, 0.66, 0.40, 1.0];
pub const MP: [f32; 4] = [0.24, 0.47, 0.93, 1.0];
pub const XP: [f32; 4] = [0.82, 0.60, 0.20, 1.0];
pub const FOE: [f32; 4] = [0.88, 0.29, 0.29, 1.0];
pub const FRIEND: [f32; 4] = [0.42, 0.80, 0.50, 1.0];
/// The corners' radius of a HUD panel.
const ROUND: f32 = 5.0;
pub const HOVER: [f32; 4] = [0.90, 0.95, 1.0, 1.0];

/// A line's colour in the theme (`stone::ink`).
pub fn ink(c: [f32; 4]) -> [f32; 4] {
    if super::stone::on() { super::stone::ink(c) } else { c }
}

/// The font index, the white texture index and the font's pixel height.
pub fn fonts(r: &UiRaster) -> Option<(usize, usize, f32)> {
    let (font, white) = (r.assets.font?, r.assets.white?);
    Some((font, white, r.ui.fonts[font].height.max(1) as f32))
}

pub fn width(ui: &Ui, font: usize, scale: f32, s: &str) -> f32 {
    ui.fonts[font].string_width(&wide(s)).max(0) as f32 * scale
}

/// `s` cut to `max_w`, two dots where it had to be.
pub fn fit(ui: &Ui, font: usize, scale: f32, s: &str, max_w: f32) -> String {
    if width(ui, font, scale, s) <= max_w {
        return s.to_string();
    }
    let dot = width(ui, font, scale, "..");
    let mut out = String::new();
    let mut w = 0.0;
    for ch in s.chars() {
        let mut one = [0u8; 4];
        let cw = width(ui, font, scale, ch.encode_utf8(&mut one));
        if w + cw + dot > max_w {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push_str("..");
    out
}

pub fn rect(r: &mut UiRaster, white: usize, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let color = tone(color);
    r.ui.push(Quad { tex: white, blend: 3, pos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], uv: [[0.5, 0.5]; 4], color, clip: None });
}

pub fn text(r: &mut UiRaster, font: usize, x: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    if s.is_empty() {
        return;
    }
    r.ui.text_scaled(font, x, y, scale, ink(color), &wide(s));
}

/// A name, in the theme's heavier face; its own height down the line from `text`'s.
pub fn name(r: &mut UiRaster, x: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    if s.is_empty() {
        return;
    }
    let (face, color) = r.assets.title(color);
    if let Some(f) = face {
        r.ui.text_scaled(f, x, y, scale, color, &wide(s));
    }
}

/// The face `name` draws in (for `width` and `fit`).
pub fn name_face(r: &UiRaster, font: usize) -> usize {
    if super::stone::on() { r.assets.bold.unwrap_or(font) } else { font }
}

pub fn text_right(r: &mut UiRaster, font: usize, right: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    let w = width(&r.ui, font, scale, s);
    text(r, font, right - w, y, scale, color, s);
}

/// A flat fill's colour in the theme (`stone::tone`).
pub fn tone(c: [f32; 4]) -> [f32; 4] {
    if super::stone::on() { super::stone::tone(c) } else { c }
}

/// One of the skin's shapes, placed as a rectangle is (`Ui::push`).
pub fn shape(r: &mut UiRaster, white: usize, s: Shape, at: [f32; 4], round: f32, color: [f32; 4]) {
    for (pos, uv, color) in shape::drawn(s, at, round, color) {
        r.ui.push(Quad { tex: white, blend: 3, pos, uv, color, clip: None });
    }
}

/// `s` centred in the bar rectangle `(x, y, w, h)`: the font's line box is
/// centred vertically in the bar and the text scaled down when it would run
/// wider than the bar. A dark shadow under the ink keeps the reading legible
/// over the bar's fill.
pub fn bar_text(r: &mut UiRaster, font: usize, x: f32, y: f32, w: f32, h: f32, scale: f32, color: [f32; 4], s: &str) {
    if s.is_empty() {
        return;
    }
    let wide_w = width(&r.ui, font, 1.0, s).max(1.0);
    let scale = scale.min((w - 6.0).max(1.0) / wide_w);
    let fh = r.ui.fonts[font].height as f32;
    let tw = width(&r.ui, font, scale, s);
    let (tx, ty) = (x + (w - tw) / 2.0, y + (h - fh * scale) / 2.0);
    text(r, font, tx + 0.55, ty + 0.55, scale, [0.0, 0.0, 0.0, 0.75], s);
    text(r, font, tx, ty, scale, color, s);
}

/// A panel's pieces from the back: its shadow, its ground, the light along its
/// top and its hairline.
fn panel_parts([x, y, w, h]: [f32; 4], ground: [f32; 4]) -> [(Shape, [f32; 4], f32, [f32; 4]); 4] {
    [
        (Shape::Soft, [x - 7.0, y - 5.0, w + 14.0, h + 15.0], 12.0, [0.0, 0.0, SHADE, 0.50]),
        (Shape::Round, [x, y, w, h], ROUND, ground),
        (Shape::Down, [x + ROUND, y + 0.6, (w - 2.0 * ROUND).max(0.0), (h * 0.5).min(16.0)], 0.0, [0.62, 0.74, 1.0, 0.055]),
        (Shape::Ring, [x, y, w, h], ROUND, EDGE),
    ]
}

/// A gauge's pieces: its track, its fill (a pill, never thinner than its own
/// ends), the light on the fill's upper half and the shade on the track's.
fn bar_parts([x, y, w, h]: [f32; 4], frac: f32, color: [f32; 4]) -> Vec<(Shape, [f32; 4], f32, [f32; 4])> {
    let round = (h / 2.0).min(3.4);
    let mut out = vec![(Shape::Round, [x, y, w, h], round, TRACK)];
    let f = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
    if f > 0.0 {
        let fw = (w * f).max((round * 2.0).min(w));
        out.push((Shape::Round, [x, y, fw, h], round, color));
        let inset = (round * 0.6).min(fw / 2.0);
        out.push((Shape::Down, [x + inset, y + h * 0.06, fw - 2.0 * inset, h * 0.62], 0.0, [1.0, 1.0, 1.0, 0.26]));
        out.push((Shape::Up, [x + inset, y + h * 0.5, fw - 2.0 * inset, h * 0.47], 0.0, [0.0, 0.0, 0.0, 0.20]));
    }
    out
}

/// A dark panel, softly raised off the world, with a hairline round it.
pub fn panel(r: &mut UiRaster, white: usize, x: f32, y: f32, w: f32, h: f32) {
    for (s, at, round, color) in panel_parts([x, y, w, h], PANEL) {
        shape(r, white, s, at, round, color);
    }
}

/// A hairline round a rectangle, its corners the panels' or, on a small tile,
/// a tile's.
pub fn rim(r: &mut UiRaster, white: usize, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
    shape(r, white, Shape::Ring, [x, y, w, h], if h < 18.0 { 2.5 } else { ROUND }, color);
}

/// The stripe down a card's left that carries its colour.
pub fn stripe(r: &mut UiRaster, white: usize, x: f32, y: f32, h: f32, color: [f32; 4]) {
    shape(r, white, Shape::Right, [x + 1.5, y + 2.0, 46.0, h - 4.0], 0.0, [color[0], color[1], color[2], 0.16]);
    shape(r, white, Shape::Round, [x + 2.2, y + 6.0, 2.4, h - 12.0], 1.2, color);
}

/// A gauge: a rounded track, its fill lit from above.
pub fn bar(r: &mut UiRaster, white: usize, x: f32, y: f32, w: f32, h: f32, frac: f32, color: [f32; 4]) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    if super::stone::on() {
        return gem_bar(r, white, [x, y, w, h], frac, frac, color);
    }
    for (s, at, round, color) in bar_parts([x, y, w, h], frac, color) {
        shape(r, white, s, at, round, color);
    }
}

/// `bar` with what it just lost still on it, out to `trail` (`extras::vitals`).
#[allow(clippy::too_many_arguments)]
pub fn bar_trail(r: &mut UiRaster, white: usize, x: f32, y: f32, w: f32, h: f32, frac: f32, trail: f32, color: [f32; 4]) {
    if super::stone::on() {
        return gem_bar(r, white, [x, y, w, h], frac, trail, color);
    }
    if trail <= frac + 0.001 {
        return bar(r, white, x, y, w, h, frac, color);
    }
    let round = (h / 2.0).min(3.4);
    let parts = bar_parts([x, y, w, h], frac, color);
    for (k, (s, at, rr, c)) in parts.into_iter().enumerate() {
        if k == 1 {
            shape(r, white, Shape::Round, [x, y, (w * trail.clamp(0.0, 1.0)).max((round * 2.0).min(w)), h], round, [0.98, 0.86, 0.62, 0.62]);
        }
        shape(r, white, s, at, rr, c);
    }
    if frac <= 0.0 {
        shape(r, white, Shape::Round, [x, y, (w * trail.clamp(0.0, 1.0)).max((round * 2.0).min(w)), h], round, [0.98, 0.86, 0.62, 0.62]);
    }
}

fn gem_bar(r: &mut UiRaster, white: usize, at: [f32; 4], frac: f32, trail: f32, color: [f32; 4]) {
    let mut out = Vec::new();
    super::stone::gauge(&mut out, at, frac, trail, color);
    for (pos, uv, color) in out {
        r.ui.push(Quad { tex: white, blend: 3, pos, uv, color, clip: None });
    }
}

pub fn inside(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3]
}

/// Quads that float over the world (frame pixels, cut only to the target).
pub mod raw {
    use super::*;

    pub fn rect(out: &mut Vec<Quad>, white: usize, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let color = tone(color);
        out.push(Quad { tex: white, blend: 3, pos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], uv: [[0.5, 0.5]; 4], color, clip: Some(WHOLE) });
    }

    pub fn shape(out: &mut Vec<Quad>, white: usize, s: Shape, at: [f32; 4], round: f32, color: [f32; 4]) {
        out.extend(super::shape::drawn(s, at, round, color).into_iter().map(|(pos, uv, color)| Quad { tex: white, blend: 3, pos, uv, color, clip: Some(WHOLE) }));
    }

    pub fn panel(out: &mut Vec<Quad>, white: usize, x: f32, y: f32, w: f32, h: f32) {
        for (s, at, round, color) in panel_parts([x, y, w, h], PANEL_SOLID) {
            shape(out, white, s, at, round, color);
        }
    }

    /// `stripe` for what floats over the world.
    pub fn stripe(out: &mut Vec<Quad>, white: usize, x: f32, y: f32, h: f32, color: [f32; 4]) {
        shape(out, white, Shape::Right, [x + 1.5, y + 2.0, 46.0, h - 4.0], 0.0, [color[0], color[1], color[2], 0.16]);
        shape(out, white, Shape::Round, [x + 2.2, y + 6.0, 2.4, h - 12.0], 1.2, color);
    }

    pub fn bar(out: &mut Vec<Quad>, white: usize, x: f32, y: f32, w: f32, h: f32, frac: f32, color: [f32; 4]) {
        if super::super::stone::on() {
            let mut g = Vec::new();
            super::super::stone::gauge(&mut g, [x, y, w, h], frac, frac, color);
            out.extend(g.into_iter().map(|(pos, uv, color)| Quad { tex: white, blend: 3, pos, uv, color, clip: Some(WHOLE) }));
            return;
        }
        shape(out, white, Shape::Round, [x - 0.8, y - 0.8, w + 1.6, h + 1.6], (h / 2.0).min(3.4) + 0.8, [0.0, 0.0, 0.0, 0.5]);
        for (s, at, round, color) in bar_parts([x, y, w, h], frac, color) {
            shape(out, white, s, at, round, color);
        }
    }

    pub fn brackets(out: &mut Vec<Quad>, white: usize, r: [f32; 4], arm: f32, t: f32, color: [f32; 4]) {
        rect(out, white, r[0], r[1], arm, t, color);
        rect(out, white, r[0], r[1], t, arm, color);
        rect(out, white, r[2] - arm, r[1], arm, t, color);
        rect(out, white, r[2] - t, r[1], t, arm, color);
        rect(out, white, r[0], r[3] - t, arm, t, color);
        rect(out, white, r[0], r[3] - arm, t, arm, color);
        rect(out, white, r[2] - arm, r[3] - t, arm, t, color);
        rect(out, white, r[2] - t, r[3] - arm, t, arm, color);
    }

    pub fn text(out: &mut Vec<Quad>, ui: &Ui, font: usize, x: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
        if s.is_empty() {
            return;
        }
        for mut q in ui.text_quads(font, x, y, scale, ink(color), &wide(s)) {
            q.clip = Some(WHOLE);
            out.push(q);
        }
    }

    pub fn text_right(out: &mut Vec<Quad>, ui: &Ui, font: usize, right: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
        let w = width(ui, font, scale, s);
        text(out, ui, font, right - w, y, scale, color, s);
    }

    /// `bar_text` for quads that float over the world.
    #[allow(clippy::too_many_arguments)]
    pub fn bar_text(out: &mut Vec<Quad>, ui: &Ui, font: usize, x: f32, y: f32, w: f32, h: f32, scale: f32, color: [f32; 4], s: &str) {
        if s.is_empty() {
            return;
        }
        let wide_w = width(ui, font, 1.0, s).max(1.0);
        let scale = scale.min((w - 6.0).max(1.0) / wide_w);
        let fh = ui.fonts[font].height as f32;
        let tw = width(ui, font, scale, s);
        let (tx, ty) = (x + (w - tw) / 2.0, y + (h - fh * scale) / 2.0);
        text(out, ui, font, tx + 0.55, ty + 0.55, scale, [0.0, 0.0, 0.0, 0.75], s);
        text(out, ui, font, tx, ty, scale, color, s);
    }
}

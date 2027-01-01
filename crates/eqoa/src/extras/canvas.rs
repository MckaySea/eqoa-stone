//! What floats over every window (`toast`, `actions`, `palette`): the skin's
//! shapes and lettering at frame points as they are on the screen, out to a wide
//! window's sides, cut to nothing but the target.

use crate::skin::shape::{self, Shape};
use crate::ui::{UiAssets, UiRaster};
use render::ui::{Quad, Ui, WHOLE};
use vi::ui::wide;

pub struct Canvas<'a> {
    pub ui: &'a mut Ui,
    assets: &'a UiAssets,
    font: usize,
    bold: usize,
    white: usize,
    /// Everything drawn is this much there (0..1).
    pub alpha: f32,
}

pub const CARD: [f32; 4] = [0.055, 0.066, 0.096, 0.97];
pub const EDGE: [f32; 4] = [0.36, 0.41, 0.52, 0.75];

impl<'a> Canvas<'a> {
    /// `None` without the font or the shapes (nothing floats then).
    pub fn new(r: &'a mut UiRaster) -> Option<Canvas<'a>> {
        let assets = r.assets;
        let (font, white) = (assets.font?, assets.white?);
        if r.ui.fonts[font].height < 20 {
            return None;
        }
        Some(Canvas { ui: r.ui, assets, font, bold: assets.bold.unwrap_or(font), white, alpha: 1.0 })
    }

    /// What of the target shows, in frame points: x0 y0 x1 y1.
    pub fn screen(&self) -> [f32; 4] {
        let (s, t) = (self.ui.side(), self.ui.top());
        [-s, -t, 640.0 + s, 448.0 + t]
    }

    pub fn shape(&mut self, s: Shape, at: [f32; 4], round: f32, c: [f32; 4]) {
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        for (pos, uv, color) in shape::drawn(s, at, round, color) {
            self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv, color, clip: Some(WHOLE) });
        }
    }

    pub fn rect(&mut self, [x, y, w, h]: [f32; 4], c: [f32; 4]) {
        let c = crate::skin::paint::tone(c);
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        self.ui.push_whole(Quad { tex: self.white, blend: 3, pos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], uv: [[0.5; 2]; 4], color, clip: Some(WHOLE) });
    }

    /// A flat four-cornered piece (fan order).
    pub fn poly(&mut self, pos: [[f32; 2]; 4], c: [f32; 4]) {
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv: [[0.5; 2]; 4], color, clip: Some(WHOLE) });
    }

    /// `Shape::Right` turned round: full at the right, gone at the left.
    pub fn mirror(&mut self, at: [f32; 4], c: [f32; 4]) {
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        for (pos, uv) in shape::quads(Shape::Right, at, 0.0) {
            let uv = [uv[1], uv[0], uv[3], uv[2]];
            self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv, color, clip: Some(WHOLE) });
        }
    }

    /// Full at the left and gone at the right, a line as well as a shade.
    pub fn fade(&mut self, at: [f32; 4], c: [f32; 4]) {
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        for (pos, uv) in shape::quads(Shape::Right, at, 0.0) {
            self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv, color, clip: Some(WHOLE) });
        }
    }

    /// A sheet of the Stone theme's parchment.
    pub fn sheet(&mut self, at: [f32; 4]) {
        let mut out = Vec::new();
        crate::skin::stone::sheet(&mut out, at, self.alpha);
        for (pos, uv, color) in out {
            self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv, color, clip: Some(WHOLE) });
        }
    }

    /// A gem `color` is cut from over `at`, or in the flat theme a bar of it.
    pub fn gem_bar(&mut self, at: [f32; 4], color: [f32; 4]) {
        if at[2] <= 0.0 {
            return;
        }
        if !crate::skin::stone::on() {
            return self.shape(Shape::Round, at, 1.5, color);
        }
        let mut out = Vec::new();
        crate::skin::stone::gem(&mut out, crate::skin::stone::gem_of(color), at, color[3] * self.alpha);
        for (pos, uv, color) in out {
            self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv, color, clip: Some(WHOLE) });
        }
    }

    /// A card raised off what is behind it.
    pub fn card(&mut self, at: [f32; 4], round: f32) {
        let [x, y, w, h] = at;
        self.shape(Shape::Soft, [x - 14.0, y - 9.0, w + 28.0, h + 28.0], 20.0, [0.0, 0.0, 0.0, 0.6]);
        self.shape(Shape::Round, at, round, CARD);
        self.shape(Shape::Down, [x + round, y + 0.6, (w - 2.0 * round).max(0.0), (h * 0.5).min(60.0)], 0.0, [0.45, 0.60, 1.0, 0.06]);
        self.shape(Shape::Ring, at, round, EDGE);
    }

    /// The ground of the row under the pointer or the keys.
    pub fn lit_row(&mut self, at: [f32; 4]) {
        if crate::skin::stone::on() {
            self.shape(Shape::Block(crate::skin::stone::Slab::Light), at, 0.0, [0.86, 0.67, 0.42, 1.0]);
        } else {
            self.shape(Shape::Round, at, 4.5, [0.135, 0.165, 0.245, 1.0]);
        }
    }

    /// A rounded piece of plain colour, whatever the theme makes such pieces of.
    pub fn raw_round(&mut self, at: [f32; 4], round: f32, c: [f32; 4]) {
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        for (pos, uv) in shape::quads(Shape::Round, at, round) {
            self.ui.push_whole(Quad { tex: self.white, blend: 3, pos, uv, color, clip: Some(WHOLE) });
        }
    }

    /// Words in this very colour, whatever the theme makes of the skin's.
    pub fn raw_text(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        self.put(self.font, x, y, scale, c, s);
    }

    /// A gauge as the HUD's are, `frac` of it full.
    pub fn gauge(&mut self, [x, y, w, h]: [f32; 4], frac: f32, c: [f32; 4]) {
        let mut out = Vec::new();
        crate::skin::paint::raw::bar(&mut out, self.white, x, y, w, h, frac, c);
        for mut q in out {
            q.color[3] *= self.alpha;
            self.ui.push_whole(q);
        }
    }

    fn put(&mut self, font: usize, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let color = [c[0], c[1], c[2], c[3] * self.alpha];
        for q in self.ui.text_quads(font, x, y, scale, color, &wide(s)) {
            self.ui.push_whole(q);
        }
    }

    pub fn text(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        self.put(self.font, x, y, scale, crate::skin::paint::ink(c), s);
    }

    pub fn bold(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let (face, c) = self.assets.title(c);
        self.put(face.unwrap_or(self.bold), x, y, scale, c, s);
    }

    pub fn right(&mut self, x: f32, y: f32, scale: f32, c: [f32; 4], s: &str) {
        let w = self.width(scale, s);
        self.text(x - w, y, scale, c, s);
    }

    pub fn width(&self, scale: f32, s: &str) -> f32 {
        self.ui.fonts[self.font].string_width(&wide(s)).max(0) as f32 * scale
    }

    pub fn bold_width(&self, scale: f32, s: &str) -> f32 {
        self.ui.fonts[self.bold].string_width(&wide(s)).max(0) as f32 * scale
    }

    /// `s` cut to `max` wide with two dots where it had to be.
    pub fn fit(&self, scale: f32, s: &str, max: f32) -> String {
        cut(s, max, |s| self.width(scale, s))
    }

    pub fn fit_bold(&self, scale: f32, s: &str, max: f32) -> String {
        cut(s, max, |s| self.bold_width(scale, s))
    }

    /// A class's emblem off the game's sheet, as large as fits in the middle of `at`.
    pub fn crest(&mut self, class: i32, [x, y, w, h]: [f32; 4]) {
        let Some((t, tex)) = crate::skin::class_emblem(class).zip(self.assets.surface(vi::ui::icon_id("sheet1"))) else { return };
        let k = (w / t[2]).min(h / t[3]);
        let (cw, ch) = (t[2] * k, t[3] * k);
        let (x, y) = (x + (w - cw) / 2.0, y + (h - ch) / 2.0);
        let [u0, v0, u1, v1] = [t[0], t[1], t[0] + t[2], t[1] + t[3]].map(|v| v / 512.0);
        self.ui.push_whole(Quad { tex, blend: 3, pos: [[x, y], [x + cw, y], [x + cw, y + ch], [x, y + ch]], uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], color: [1.0, 1.0, 1.0, self.alpha], clip: Some(WHOLE) });
    }

    /// The part `from` (its corner and size, in texels) of surface `id` over `at`.
    pub fn cut_out(&mut self, id: u32, from: [f32; 4], [x, y, w, h]: [f32; 4], alpha: f32) {
        let Some(tex) = self.assets.surface(id) else { return };
        let (tw, th) = self.ui.texture_size(tex);
        // (half a texel in, so that nothing of what is beside it shows)
        let [u0, u1] = [from[0] + 0.5, from[0] + from[2] - 0.5].map(|v| v / tw as f32);
        let [v0, v1] = [from[1] + 0.5, from[1] + from[3] - 0.5].map(|v| v / th as f32);
        self.ui.push_whole(Quad { tex, blend: 3, pos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], color: [1.0, 1.0, 1.0, alpha * self.alpha], clip: Some(WHOLE) });
    }

    /// Surface `id`'s first `texels` over `at`; false when it is not here.
    pub fn icon(&mut self, id: i32, at: [f32; 4], texels: [f32; 2]) -> bool {
        let Some(tex) = (id > 0 || id < -1).then(|| self.assets.surface(id as u32)).flatten() else { return false };
        let (w, h) = self.ui.texture_size(tex);
        let (u, v) = ((texels[0] / w as f32).min(1.0), (texels[1] / h as f32).min(1.0));
        let [x, y, cw, ch] = at;
        self.ui.push_whole(Quad { tex, blend: 3, pos: [[x, y], [x + cw, y], [x + cw, y + ch], [x, y + ch]], uv: [[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]], color: [1.0, 1.0, 1.0, self.alpha], clip: Some(WHOLE) });
        true
    }
}

fn cut(s: &str, max: f32, width: impl Fn(&str) -> f32) -> String {
    if width(s) <= max {
        return s.to_string();
    }
    let mut out = s.to_string();
    while out.pop().is_some() {
        let t = format!("{}..", out.trim_end());
        if width(&t) <= max {
            return t;
        }
    }
    String::new()
}

pub fn inside(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_too_wide_ends_in_two_dots() {
        let w = |s: &str| s.len() as f32 * 8.0;
        assert_eq!(cut("abc", 24.0, w), "abc");
        assert_eq!(cut("abcdef", 32.0, w), "ab..");
        assert_eq!(cut("abcdef", 4.0, w), "");
    }
}

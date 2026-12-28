//! The skin's font: Inter Regular (SIL OFL, `Inter-OFL.txt`), rasterized at
//! load into the UI's own glyph atlas. The disc's `ArialUI` is a 21-pixel
//! bitmap that the client magnifies into chunky pixels; this font keeps that
//! 21-pixel line so every existing layout still measures it the same, while
//! its glyphs are rasterized at 3 texels a frame pixel so the sharp and
//! smooth text filters both draw readable edges.
//!
//! It replaces the UI font everywhere the client adds one (`play.rs`,
//! `map/mod.rs`, `pregame/host.rs`), so the stock windows and the skin's own
//! frames share it. The disc font stays the fallback if the atlas cannot be
//! built.

use ab_glyph::{point, Font, FontRef, Glyph, PxScale, ScaleFont};
use std::collections::HashMap;

/// The line height in frame pixels, `ARIALUI.CSF`'s own: the stock windows'
/// layouts and `HudState`'s sizes are written against it.
pub const HEIGHT: u32 = 21;
/// Atlas texels to a frame pixel: enough for a 4K window without a blur.
pub const DENSITY: u32 = 3;
/// The atlas's width in texels; its rows are `HEIGHT * DENSITY` tall plus a
/// clear texel border round each glyph (the sharp filter mixes past edges).
const ATLAS_W: u32 = 2048;
const FONT: &[u8] = include_bytes!("Inter-Regular.ttf");
/// The headings' weight, of the same family and licence.
const BOLD: &[u8] = include_bytes!("Inter-SemiBold.ttf");
/// The Stone theme's (`stone`): Alegreya Sans Medium for what is read, Caudex
/// Bold for names and titles (both SIL OFL, `AlegreyaSans-OFL.txt` and
/// `Caudex-OFL.txt`; cut to the codes below, their figures the lining ones).
const STONE: &[u8] = include_bytes!("AlegreyaSans-Medium.ttf");
const STONE_BOLD: &[u8] = include_bytes!("Caudex-Bold.ttf");

pub(super) struct Raster {
    pub(super) atlas: Vec<u8>,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) glyphs: HashMap<u16, (u32, [f32; 4])>,
    /// Each code's own advance and its cell's start left of the pen, frame
    /// pixels (`render::ui::Ui::space_font`): the family's spacing, where whole
    /// pixels set the letters unevenly and too far apart.
    pub(super) spacing: HashMap<u16, (f32, f32)>,
}

/// Let out a hair past the family's spacing: most of the text is small.
const TRACKING: f32 = 0.18;

/// The codes the atlas holds: printable ASCII, Latin-1, and the punctuation
/// the client's own strings use. Anything else falls back to `?` in
/// `render::ui::Font::find`, as the disc font does.
fn charset() -> Vec<u16> {
    let mut codes: Vec<u16> = (32..=126).chain(160..=255).collect();
    codes.extend([0x2013, 0x2014, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2026, 0x203a]);
    codes
}

/// Builds the font's atlas: white ink with alpha coverage, glyphs packed in
/// rows with a clear texel border, each glyph's logical width (frame pixels)
/// and uv rectangle. None if the embedded font does not parse.
pub(super) fn raster() -> Option<Raster> {
    raster_of(FONT)
}

/// A glyph in its cell: `lw` frame pixels wide, `cw` texels, and its pen's step.
struct Raw {
    code: u16,
    lw: u32,
    cw: u32,
    alpha: Vec<u8>,
    step: (f32, f32),
}

/// How a glyph of the Stone theme's fonts is inked.
#[derive(Clone, Copy, PartialEq)]
enum Ink {
    Plain,
    /// spread by a little: what the words stand on
    Halo,
    /// the logo's own, orange at the top to yellow at the foot
    Gilt,
}

/// `ttf` with an em of `em` texels on the line `base` texels down the cell, as
/// the Stone theme has it: larger in the line than `raster_of` fits a font (one
/// glyph too tall for it, an accented capital, is drawn smaller), each cell with
/// room round its glyph for the halo.
fn carved(ttf: &[u8], em: f32, base: f32, ink: Ink) -> Option<Raster> {
    const PAD: i32 = 3;
    let font = FontRef::try_from_slice(ttf).ok()?;
    let cell_h = (HEIGHT * DENSITY) as i32;
    let px = em * font.height_unscaled() / font.units_per_em()?;
    let mut raws = Vec::new();
    for code in charset() {
        let Some(ch) = char::from_u32(code as u32) else { continue };
        let id = font.glyph_id(ch);
        if id.0 == 0 {
            continue;
        }
        let at = |px: f32| font.outline_glyph(Glyph { id, scale: PxScale::from(px), position: point(0.0, base) });
        let mut outline = at(px);
        if let Some(top) = outline.as_ref().map(|o| o.px_bounds().min.y).filter(|t| *t < PAD as f32) {
            outline = at(px * (base - PAD as f32) / (base - top));
        }
        let adv = font.as_scaled(PxScale::from(px)).h_advance(id);
        let b = outline.as_ref().map(|o| o.px_bounds());
        let shift = b.map_or(0, |b| (-b.min.x).ceil().max(0.0) as i32) + PAD;
        let right = b.map_or(0.0, |b| b.max.x).max(adv).ceil() as i32 + shift + PAD;
        let lw = (right.max(1) as u32).div_ceil(DENSITY);
        let cw = (lw * DENSITY) as i32;
        let mut alpha = vec![0u8; (cw * cell_h) as usize];
        if let (Some(o), Some(b)) = (outline, b) {
            o.draw(|dx, dy, cov| {
                let (x, y) = (b.min.x as i32 + dx as i32 + shift, b.min.y as i32 + dy as i32);
                if (0..cw).contains(&x) && (0..cell_h).contains(&y) {
                    let i = (y * cw + x) as usize;
                    alpha[i] = alpha[i].max((cov.clamp(0.0, 1.0) * 255.0).round() as u8);
                }
            });
        }
        if ink == Ink::Halo {
            alpha = spread(&alpha, cw, cell_h);
        }
        raws.push(Raw { code, lw, cw: cw as u32, alpha, step: (adv / DENSITY as f32 + 0.08, shift as f32 / DENSITY as f32) });
    }
    let gilt = |y: u32| {
        let t = ((y as f32 - (base - em * 0.70)) / (em * 0.74)).clamp(0.0, 1.0);
        [255, (158.0 + 74.0 * t) as u8, (38.0 + 74.0 * t) as u8]
    };
    Some(pack(raws, &|y| if ink == Ink::Gilt { gilt(y) } else { [255; 3] }))
}

/// Ink spread two texels round and a third down and right, thinning out.
fn spread(alpha: &[u8], w: i32, h: i32) -> Vec<u8> {
    let mut reach = Vec::new();
    for dy in -3i32..=3 {
        for dx in -3i32..=3 {
            let d = ((dx as f32 - 0.5).powi(2) + (dy as f32 - 0.6).powi(2)).sqrt();
            let k = ((3.1 - d) / 1.5).clamp(0.0, 1.0);
            if k > 0.0 {
                reach.push((dx, dy, k));
            }
        }
    }
    let mut out = vec![0u8; alpha.len()];
    for y in 0..h {
        for x in 0..w {
            let a = alpha[(y * w + x) as usize];
            if a == 0 {
                continue;
            }
            for &(dx, dy, k) in &reach {
                let (i, j) = (x + dx, y + dy);
                if (0..w).contains(&i) && (0..h).contains(&j) {
                    let o = &mut out[(j * w + i) as usize];
                    *o = (*o).max((a as f32 * k) as u8);
                }
            }
        }
    }
    out
}

fn raster_of(ttf: &[u8]) -> Option<Raster> {
    let font = FontRef::try_from_slice(ttf).ok()?;
    let codes = charset();
    let cell_h = HEIGHT * DENSITY;

    // The ink's top and bottom against the baseline at unit position, to fit
    // every glyph inside the line box and centre it vertically.
    let bounds = |scale: PxScale| -> Option<(f32, f32)> {
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for &code in &codes {
            let ch = char::from_u32(code as u32)?;
            let id = font.glyph_id(ch);
            if id.0 == 0 {
                continue;
            }
            if let Some(o) = font.outline_glyph(Glyph { id, scale, position: point(0.0, 0.0) }) {
                let b = o.px_bounds();
                lo = lo.min(b.min.y);
                hi = hi.max(b.max.y);
            }
        }
        (lo < hi).then_some((lo, hi))
    };
    let (top, bottom) = bounds(PxScale::from(cell_h as f32))?;
    let ink = bottom - top;
    let px = if ink > cell_h as f32 { cell_h as f32 * cell_h as f32 / ink } else { cell_h as f32 };
    let scale = PxScale::from(px);
    let (top, bottom) = if ink > cell_h as f32 { bounds(scale)? } else { (top, bottom) };
    let baseline = -top + (cell_h as f32 - (bottom - top)).max(0.0) * 0.5;

    let scaled = font.as_scaled(scale);
    let mut raws = Vec::with_capacity(codes.len());
    for &code in &codes {
        let Some(ch) = char::from_u32(code as u32) else { continue };
        let id = font.glyph_id(ch);
        if id.0 == 0 {
            continue;
        }
        let adv = scaled.h_advance(id);
        let mut lw = (adv / DENSITY as f32).round().max(1.0) as u32;
        let mut shift = 0i32;
        let outlined = font.outline_glyph(Glyph { id, scale, position: point(0.0, baseline) });
        // A glyph whose ink overhangs its advance gets the wider cell, so
        // nothing is clipped or squeezed; the ui adds one frame pixel
        // between glyphs, as it does for the disc font.
        if let Some(o) = outlined.as_ref() {
            let b = o.px_bounds();
            if b.min.x < 0.0 {
                shift = (-b.min.x).ceil() as i32;
            }
            let right = (b.max.x.ceil() as i32 + shift).max(0) as u32;
            lw = lw.max(right.div_ceil(DENSITY)).max(1);
        }
        let cw = lw * DENSITY;
        let mut alpha = vec![0u8; (cw * cell_h) as usize];
        if let Some(o) = outlined {
            let b = o.px_bounds();
            o.draw(|dx, dy, cov| {
                let x = b.min.x as i32 + dx as i32 + shift;
                let y = b.min.y as i32 + dy as i32;
                if x >= 0 && y >= 0 && (x as u32) < cw && (y as u32) < cell_h {
                    let i = (y as u32 * cw + x as u32) as usize;
                    alpha[i] = alpha[i].max((cov.clamp(0.0, 1.0) * 255.0).round() as u8);
                }
            });
        }
        raws.push(Raw { code, lw, cw, alpha, step: (adv / DENSITY as f32 + TRACKING, shift as f32 / DENSITY as f32) });
    }

    Some(pack(raws, &|_| [255; 3]))
}

/// The glyphs in rows, in the ink a texel row down the cell has.
fn pack(raws: Vec<Raw>, ink: &dyn Fn(u32) -> [u8; 3]) -> Raster {
    let cell_h = HEIGHT * DENSITY;
    let (mut x, mut row) = (1u32, 0u32);
    let mut places = Vec::with_capacity(raws.len());
    for g in &raws {
        if x + g.cw + 1 > ATLAS_W {
            x = 1;
            row += 1;
        }
        places.push((x, 1 + row * (cell_h + 2)));
        x += g.cw + 2;
    }
    let atlas_h = (row + 1) * (cell_h + 2);
    // White everywhere, so filtering a glyph's edge blends its colour without
    // a dark fringe, and clear (alpha 0) except where the glyphs put ink.
    let mut atlas = vec![255u8; (ATLAS_W * atlas_h * 4) as usize];
    for a in atlas.iter_mut().skip(3).step_by(4) {
        *a = 0;
    }
    let mut glyphs = HashMap::new();
    for (g, &(gx, gy)) in raws.iter().zip(&places) {
        for y in 0..cell_h {
            let src = (y * g.cw) as usize;
            let dst = (((gy + y) * ATLAS_W + gx) * 4 + 3) as usize;
            for xx in 0..g.cw as usize {
                atlas[dst + xx * 4] = g.alpha[src + xx];
                atlas[dst + xx * 4 - 3..dst + xx * 4].copy_from_slice(&ink(y));
            }
        }
        let uv = [
            gx as f32 / ATLAS_W as f32,
            gy as f32 / atlas_h as f32,
            (gx + g.cw) as f32 / ATLAS_W as f32,
            (gy + cell_h) as f32 / atlas_h as f32,
        ];
        glyphs.insert(g.code, (g.lw, uv));
    }
    let spacing = raws.iter().map(|g| (g.code, g.step)).collect();
    Raster { atlas, width: ATLAS_W, height: atlas_h, glyphs, spacing }
}

fn add_raster(ui: &mut render::ui::Ui, device: &render::wgpu::Device, queue: &render::wgpu::Queue, r: Raster) -> usize {
    let font = ui.add_font_dense(device, queue, r.width, r.height, &r.atlas, HEIGHT, r.glyphs);
    ui.space_font(font, r.spacing);
    font
}

/// A theme's faces on one layer.
#[derive(Clone, Copy, Debug)]
pub struct Faces {
    pub font: usize,
    /// The headings' weight.
    pub bold: Option<usize>,
    /// The Stone theme's gilded one, for a title in gold.
    pub gilt: Option<usize>,
}

/// The skin's faces added to `ui` for the theme (`stone`), in place of the
/// disc's bitmap font; `None` if an atlas cannot be built.
pub fn faces(ui: &mut render::ui::Ui, device: &render::wgpu::Device, queue: &render::wgpu::Queue, stone: bool) -> Option<Faces> {
    if !stone {
        let font = raster().map(|r| add_raster(ui, device, queue, r))?;
        let bold = raster_of(BOLD).map(|r| add_raster(ui, device, queue, r));
        return Some(Faces { font, bold, gilt: None });
    }
    let mut face = |ttf: &[u8], em: f32, base: f32, drop: f32, inks: &[Ink]| -> Option<Vec<usize>> {
        let halo = add_raster(ui, device, queue, carved(ttf, em, base, Ink::Halo)?);
        inks.iter().map(|&ink| {
            let f = add_raster(ui, device, queue, carved(ttf, em, base, ink)?);
            ui.halo_font(f, halo, drop);
            Some(f)
        }).collect()
    };
    let font = face(STONE, 62.0, 50.0, 0.9, &[Ink::Plain])?[0];
    let bold = face(STONE_BOLD, 55.0, 47.0, 1.3, &[Ink::Plain, Ink::Gilt])?;
    Some(Faces { font, bold: Some(bold[0]), gilt: Some(bold[1]) })
}

/// The disc's own font, where the skin's cannot be built.
pub fn disc(ui: &mut render::ui::Ui, device: &render::wgpu::Device, queue: &render::wgpu::Queue, font: &esf::font::Font) -> Faces {
    Faces { font: crate::language::add_font(ui, device, queue, font), bold: None, gilt: None }
}

/// The Stone theme's words, for its tests.
#[cfg(test)]
pub(super) fn carved_raster() -> Option<Raster> {
    carved(STONE, 62.0, 50.0, Ink::Plain)
}

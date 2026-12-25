//! The Stone UI: what it adds to `tracker.rs`, kept out of the official file.

use super::*;

/// The parchment's edge round the words in the Stone theme.
pub(super) const SHEET: [f32; 2] = [10.0, 7.0];

/// The words in ink on a sheet of parchment, its right edge the minimap's
/// (`skin::stone::sheet`).
pub(super) fn draw_sheet(ui: &mut UiRaster, font: usize, shown: &[Line], step: f32) -> Option<[i32; 4]> {
    if shown.is_empty() {
        return None;
    }
    let words: Vec<Vec<u16>> = shown.iter().map(|l| vi::ui::wide(&l.text)).collect();
    let w = shown.iter().zip(&words).map(|(l, s)| ui.ui.fonts[font].string_width(s) as f32 * SCALE + if l.indent { INDENT } else { 0.0 }).fold(60.0, f32::max);
    let at = [COLUMN[2] as f32 - w - 2.0 * SHEET[0], COLUMN[1] as f32, w + 2.0 * SHEET[0], shown.len() as f32 * step + 2.0 * SHEET[1]];
    let mut quads = Vec::new();
    crate::skin::stone::sheet(&mut quads, at, 1.0);
    if let Some(tex) = ui.assets.white {
        let soft = crate::skin::shape::drawn(crate::skin::shape::Shape::Soft, [at[0] - 4.0, at[1] - 2.0, at[2] + 9.0, at[3] + 9.0], 10.0, [0.0, 0.0, crate::skin::paint::SHADE, 0.5]);
        for (pos, uv, color) in soft.into_iter().chain(quads) {
            ui.ui.push(render::ui::Quad { tex, blend: 3, pos, uv, color, clip: None });
        }
    }
    let mut y = at[1] + SHEET[1] - 0.5;
    for (l, s) in shown.iter().zip(&words) {
        let ink = match l.color {
            c if c == NAME => [0.40, 0.085, 0.045, 1.0],
            c if c == DONE => [0.20, 0.12, 0.06, 0.55],
            c if c == GOAL || c == MORE => [0.17, 0.10, 0.045, 1.0],
            // an ability quest's green
            _ => [0.06, 0.26, 0.09, 1.0],
        };
        ui.ui.text_scaled(font, at[0] + SHEET[0] + if l.indent { INDENT } else { 0.0 }, y, SCALE, ink, s);
        y += step;
    }
    Some([at[0].floor() as i32, COLUMN[1], COLUMN[2], (at[1] + at[3]).ceil() as i32])
}

//! The Stone UI: what it adds to `bags.rs`, kept out of the official file.

use super::*;

/// `piece` over (x0, y0, x1, y1) in the PC interface's Stone theme; false where
/// that is not what is drawn (`skin::stone`).
pub fn carved(r: &mut dyn Raster, piece: vi::ui::Skin, [x0, y0, x1, y1]: [i32; 4], alpha: f32) -> bool {
    crate::skin::stone::on() && r.skin(piece, [x0, y0], [x1 - x0, y1 - y0], alpha)
}

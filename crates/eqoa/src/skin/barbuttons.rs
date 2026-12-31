//! The hotbars' own buttons, over and beside them: the lock, and the x that clears a row.
//! Stone (bronze where it is on) with a gold picture, as the pet's orders are
//! (`extras::petbar`), and Slate's as its buttons.

use super::paint::{self, GOLD, WHITE};
use super::shape::Shape;
use super::stone::{self, Slab};
use crate::extras::strokes::{self, Icon};
use crate::hudmenu::BarButton;
use crate::ui::UiRaster;

const BODY: [f32; 4] = [7.5, 14.5, 17.0, 13.0];
const SHUT: Icon = &[&[[11.0, 15.0], [11.0, 10.0], [11.7, 7.4], [13.4, 5.6], [16.0, 5.0], [18.6, 5.6], [20.3, 7.4], [21.0, 10.0], [21.0, 15.0]]];
const OPEN: Icon = &[&[[11.0, 15.0], [11.0, 8.0], [11.7, 5.4], [13.4, 3.6], [16.0, 3.0], [18.6, 3.6], [20.3, 5.4], [21.0, 8.0], [21.0, 9.5]]];
const CLEAR: Icon = &[&[[9.0, 9.0], [23.0, 23.0]], &[[23.0, 9.0], [9.0, 23.0]]];

/// `b` over `at`, the mouse on it or not.
pub fn draw(r: &mut UiRaster, white: usize, b: BarButton, over: bool, at: [f32; 4], alpha: f32) {
    let on = b == BarButton::Shut;
    let sure = b == BarButton::Sure;
    let faded = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * alpha];
    // a dark edge under it, as it lies over the world
    paint::shape(r, white, Shape::Round, [at[0] - 1.0, at[1] - 1.0, at[2] + 2.0, at[3] + 2.0], 3.4, faded([0.02, 0.02, 0.03, 0.62]));
    if stone::on() {
        let tint = match (sure, on, over) {
            (true, ..) => [1.50, 0.42, 0.34, 1.0],
            (_, true, true) => [1.46, 1.08, 0.58, 1.0],
            (_, true, false) => [1.16, 0.85, 0.45, 1.0],
            (_, false, true) => [1.10, 0.98, 0.78, 1.0],
            _ => [0.78, 0.76, 0.72, 1.0],
        };
        paint::shape(r, white, Shape::Block(Slab::Light), at, 0.0, faded(tint));
        paint::shape(r, white, Shape::Up, [at[0] + 0.7, at[1] + at[3] * 0.42, at[2] - 1.4, at[3] * 0.58 - 0.7], 0.0, faded([0.0, 0.0, 0.0, 0.30]));
    } else {
        let ground = match (sure, on, over) {
            (true, ..) => [0.50, 0.12, 0.10, 1.0],
            (_, true, true) => [0.40, 0.32, 0.16, 1.0],
            (_, true, false) => [0.31, 0.25, 0.125, 1.0],
            (_, false, true) => [0.17, 0.20, 0.29, 1.0],
            _ => [0.10, 0.12, 0.17, 1.0],
        };
        paint::shape(r, white, Shape::Round, at, 3.0, faded(ground));
        paint::shape(r, white, Shape::Ring, at, 3.0, faded(if on || over || sure { [GOLD[0], GOLD[1], GOLD[2], 0.7] } else { [0.36, 0.41, 0.52, 0.5] }));
    }
    let ink = if on || sure { WHITE } else { GOLD };
    let icon = match b {
        BarButton::Open => OPEN,
        BarButton::Shut => SHUT,
        BarButton::Clear | BarButton::Sure => CLEAR,
    };
    let inner = [at[0] + 0.8, at[1] + 0.8, at[2] - 1.6, at[3] - 1.6];
    // each a little under itself first, dark
    for (by, ink) in [(0.55, [0.0, 0.0, 0.0, 0.6]), (0.0, ink)] {
        let k = inner[2] / 32.0;
        for pos in strokes::quads(icon, [inner[0] + by, inner[1] + by, inner[2], inner[3]], 3.6) {
            r.ui.push(render::ui::Quad { tex: white, blend: 3, pos, uv: [[0.5; 2]; 4], color: faded(ink), clip: None });
        }
        if matches!(b, BarButton::Open | BarButton::Shut) {
            paint::shape(r, white, Shape::Round, [inner[0] + by + BODY[0] * k, inner[1] + by + BODY[1] * k, BODY[2] * k, BODY[3] * k], 0.9, faded(ink));
        }
    }
}

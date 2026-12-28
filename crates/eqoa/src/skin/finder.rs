//! The Group Finder's icon in the skin (`groupfinder::draw_icon` is the game's own way): a
//! block of the minimap's stone at its lower left corner with three people cut in it, gold
//! while the player is listed, and on its shoulder how many ask to join.

use super::paint::{self, GOLD, SHADE, shape};
use super::shape::Shape;
use super::stone::{self, Slab};
use crate::groupfinder::Icon;
use crate::ui::UiRaster;

/// Its place: on the frame's left side at its foot, clear of the compass over it and of
/// the quests' sheet under it (frame points).
pub fn rect() -> [i32; 4] {
    let [x, _, _, y] = crate::map::mini::FRAME;
    [x - 18, y - 25, x + 6, y - 1]
}

/// Three people over `at`, the one in front and those behind in the first two `inks`, in
/// the outline that is the third.
pub fn people([x, y, w, h]: [f32; 4], put: &mut dyn FnMut(Shape, [f32; 4], f32, [f32; 4]), inks: [[f32; 4]; 3]) {
    // the one in front takes all of the height: a head, and under it the shoulders
    let r = (h / 4.9).min(w / 7.0);
    let (cx, foot) = (x + w / 2.0, y + h);
    let mut one = |cx: f32, r: f32, ink: [f32; 4]| {
        let top = foot - 4.9 * r;
        let head = [cx - r, top, 2.0 * r, 2.0 * r];
        let body = [cx - 1.75 * r, top + 2.3 * r, 3.5 * r, 2.6 * r];
        let o = r * 0.24;
        for (grow, c) in [(o, inks[2]), (0.0, ink)] {
            let g = |a: [f32; 4]| [a[0] - grow, a[1] - grow, a[2] + 2.0 * grow, a[3] + 2.0 * grow];
            put(Shape::Round, g(head), r + grow, c);
            put(Shape::Round, g(body), 1.25 * r + grow, c);
            // (the shoulders are round, the foot is not)
            put(Shape::Round, g([body[0], body[1] + 1.3 * r, body[2], 1.3 * r]), 0.35 * r, c);
        }
    };
    one(cx - 1.95 * r, 0.80 * r, inks[1]);
    one(cx + 1.95 * r, 0.80 * r, inks[1]);
    one(cx, r, inks[0]);
}

/// The icon drawn: `lit` under the pointer, `open` while its window is up. False where the
/// skin cannot be.
pub fn draw(r: &mut UiRaster, icon: Icon, lit: bool, open: bool) -> bool {
    let Some((font, white, _)) = paint::fonts(r) else { return false };
    let [x, y, x1, y1] = rect().map(|v| v as f32);
    let at = [x, y, x1 - x, y1 - y];
    let on = icon.listed || icon.asking > 0;
    shape(r, white, Shape::Soft, [x - 3.0, y - 2.0, at[2] + 6.0, at[3] + 8.0], 9.0, [0.0, 0.0, SHADE, 0.6]);
    if stone::on() {
        let tint = match (on, lit || open) {
            (true, true) => [1.46, 1.08, 0.58, 1.0],
            (true, false) => [1.16, 0.85, 0.45, 1.0],
            (false, true) => [1.10, 0.98, 0.78, 1.0],
            _ => [0.78, 0.76, 0.72, 1.0],
        };
        shape(r, white, Shape::Block(Slab::Light), at, 0.0, tint);
        shape(r, white, Shape::Socket, [x + 2.0, y + 2.0, at[2] - 4.0, at[3] - 4.0], 0.0, [1.0; 4]);
    } else {
        shape(r, white, Shape::Round, at, 4.5, if on { [0.31, 0.25, 0.125, 0.97] } else { [0.043, 0.052, 0.076, 0.92] });
        shape(r, white, Shape::Ring, at, 4.5, if on || lit || open { GOLD } else { [0.46, 0.52, 0.65, 0.9] });
    }
    let [front, back] = if on {
        [[1.0, 0.86, 0.50, 1.0], [0.80, 0.62, 0.30, 1.0]]
    } else if lit || open {
        [[1.0, 0.97, 0.88, 1.0], [0.80, 0.76, 0.66, 1.0]]
    } else {
        [[0.90, 0.86, 0.76, 1.0], [0.62, 0.59, 0.51, 1.0]]
    };
    people([x + 4.2, y + 5.0, at[2] - 8.4, at[3] - 9.6], &mut |s, at, round, c| shape(r, white, s, at, round, c), [front, back, [0.0, 0.0, 0.0, 0.92]]);
    if open {
        shape(r, white, Shape::Ring, [x + 1.4, y + 1.4, at[2] - 2.8, at[3] - 2.8], 2.5, GOLD);
    }
    if icon.asking > 0 {
        let s = if icon.asking > 9 { "9+".to_string() } else { icon.asking.to_string() };
        let w = (paint::width(&r.ui, font, 0.52, &s) + 6.0).max(11.6);
        let b = [x - 3.4, y - 3.8, w, 11.6];
        shape(r, white, Shape::Round, [b[0] - 0.8, b[1] - 0.8, w + 1.6, 13.2], 6.6, [0.0, 0.0, 0.0, 0.9]);
        shape(r, white, Shape::Round, b, 5.8, [0.70, 0.13, 0.08, 1.0]);
        shape(r, white, Shape::Ring, b, 5.8, GOLD);
        paint::bar_text(r, font, b[0], b[1] - 0.2, w, 11.6, 0.52, [1.0, 0.97, 0.88, 1.0], &s);
    }
    true
}

//! One-Handed Mode's buttons in the skin (`Hud::draw_one_hand` is the game's own way): the
//! strip, the way asked over it, and the Action Menu, in the windows' stone. Where each is
//! is the official one's, so that its keys go the same ways.

use super::paint::{self, GOLD, SHADE, WHITE, shape};
use super::shape::Shape;
use super::stone::{self, Slab};
use crate::onehand::{ACROSS, Cue, FOOT, Menu, Press, TILES, Tile, View, WAYS};
use crate::ui::UiRaster;

type Hits = Vec<([i32; 4], Press)>;

const CREAM: [f32; 4] = [1.0, 0.95, 0.80, 1.0];
/// The Smart Button's colour, as the slot it uses next is ringed in.
pub const NEXT: [f32; 4] = [0.35, 1.0, 0.95, 1.0];

/// How a button stands: there to press, on, the keys on it.
fn look(r: &mut UiRaster, white: usize, at: [f32; 4], t: &Tile, sel: bool) {
    let [x, y, w, h] = at;
    if stone::on() {
        let tint = match (t.on, t.ready) {
            (true, _) => [1.16, 0.85, 0.45, 1.0],
            (_, true) => [0.80, 0.78, 0.74, 1.0],
            _ => [0.42, 0.41, 0.39, 0.92],
        };
        shape(r, white, Shape::Block(Slab::Light), at, 0.0, tint);
        // worn darker toward the foot
        shape(r, white, Shape::Up, [x + 0.7, y + h * 0.42, w - 1.4, h * 0.58 - 0.7], 0.0, [0.0, 0.0, 0.0, 0.40]);
    } else {
        shape(r, white, Shape::Round, at, 4.0, if t.on { [0.31, 0.25, 0.125, 0.98] } else { [0.10, 0.12, 0.17, if t.ready { 0.97 } else { 0.72 }] });
        shape(r, white, Shape::Ring, at, 4.0, if t.on { GOLD } else { [0.46, 0.52, 0.65, 0.8] });
    }
    if t.on || sel {
        shape(r, white, Shape::Ring, [x + 0.8, y + 0.8, w - 1.6, h - 1.6], 2.6, GOLD);
    }
    if sel {
        shape(r, white, Shape::Ring, [x - 1.6, y - 1.6, w + 3.2, h + 3.2], 4.0, WHITE);
    }
}

/// `label` in lines no wider than `max` at `scale`: whole on one, else over two at the
/// blank nearest its middle where there is room, what is still too long cut.
fn lines(r: &UiRaster, font: usize, label: &str, scale: f32, max: f32, two: bool) -> Vec<String> {
    if paint::width(&r.ui, font, scale, label) > max && two
        && let Some((a, b)) = label.match_indices(' ').map(|(i, _)| (&label[..i], &label[i + 1..])).min_by_key(|(a, b)| a.len().max(b.len()))
    {
        return [a, b].map(|s| paint::fit(&r.ui, font, scale, s, max)).to_vec();
    }
    vec![paint::fit(&r.ui, font, scale, label, max)]
}

fn tile(r: &mut UiRaster, hits: &mut Hits, [x, y, w, h]: [i32; 4], t: &Tile, sel: bool, scale: f32) {
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let at = [x, y, w, h].map(|v| v as f32);
    look(r, white, at, t, sel);
    let ink = if t.on { CREAM } else if t.ready { WHITE } else { [0.62, 0.60, 0.56, 1.0] };
    let step = 19.0 * scale;
    let said = lines(r, font, &t.label, scale, at[2] - 7.0, at[3] >= 2.0 * step + 2.0);
    let top = at[1] + at[3] / 2.0 - said.len() as f32 * step / 2.0;
    for (i, s) in said.iter().enumerate() {
        let tw = paint::width(&r.ui, font, scale, s);
        let (tx, ty) = (at[0] + (at[2] - tw) / 2.0, top + i as f32 * step + step / 2.0 - 11.4 * scale);
        paint::text(r, font, tx + 0.7, ty + 0.8, scale, [0.0, 0.0, 0.0, 0.85], s);
        paint::text(r, font, tx, ty, scale, ink, s);
    }
    hits.push(([x, y, x + w, y + h], t.press));
}

/// The ground buttons stand on.
fn plate(r: &mut UiRaster, white: usize, at: [f32; 4]) {
    let [x, y, w, h] = at;
    shape(r, white, Shape::Soft, [x - 6.0, y - 4.0, w + 12.0, h + 14.0], 11.0, [0.0, 0.0, SHADE, 0.55]);
    if stone::on() {
        shape(r, white, Shape::Slab(Slab::Dark), at, 0.0, [0.62, 0.60, 0.56, 1.0]);
        shape(r, white, Shape::Frame, [x - 3.0, y - 3.0, w + 6.0, h + 6.0], 3.6, [1.0; 4]);
    } else {
        shape(r, white, Shape::Round, at, 6.0, paint::PANEL_SOLID);
        shape(r, white, Shape::Ring, at, 6.0, paint::EDGE);
    }
}

/// The strip and what is asked beside it; where its buttons are. `left`: its side of the
/// screen, `size` its size in percent.
pub fn strip(r: &mut UiRaster, v: &View, left: bool, size: u16) -> Hits {
    const W: i32 = 74;
    const H: i32 = 20;
    const GAP: i32 = 3;
    const TALL: i32 = H + 8 + 4 * (H + GAP);
    let mut hits = Vec::new();
    let Some((font, white, _)) = paint::fonts(r) else { return hits };
    let x = if left { 12 } else { 640 - 12 - 2 * W - GAP };
    let top = 224 + (10300 / i32::from(size.max(1))) - TALL;
    if let Some((first, rest)) = v.strip.split_first() {
        let rows = rest.len().div_ceil(2) as i32;
        plate(r, white, [x as f32 - 4.0, top as f32 - 4.0, (2 * W + GAP) as f32 + 8.0, (H + 8 + rows * (H + GAP)) as f32 + 8.0]);
        tile(r, &mut hits, [x, top, 2 * W + GAP, H + 8], first, false, 0.78);
        if first.on {
            // the slot it uses next is ringed in it too (`Skin::Slot(7)`)
            shape(r, white, Shape::Round, [x as f32 + 4.0, top as f32 + 6.0, 2.4, (H + 8) as f32 - 12.0], 1.2, NEXT);
        }
        if v.wait > 0.0 {
            let w = (2 * W + GAP) as f32 - 12.0;
            paint::bar(r, white, x as f32 + 6.0, (top + H) as f32 + 2.0, w, 3.4, v.wait, GOLD);
        }
        let y = top + H + 8 + GAP;
        for (i, t) in rest.iter().enumerate() {
            let (col, row) = (i as i32 % 2, i as i32 / 2);
            tile(r, &mut hits, [x + col * (W + GAP), y + row * (H + GAP), W, H], t, false, 0.66);
        }
    }
    if let Some(cue) = v.cue {
        // toward the middle
        let (x, y) = (if left { x + 2 * W + GAP + 14 } else { x - 2 * W - GAP - 14 }, top + 2);
        let wide = 2 * W + GAP;
        let said = match cue {
            Cue::Walk => "Take a few steps".to_string(),
            Cue::Way(asked) => format!("Press {}", WAYS[asked]),
        };
        let h = if matches!(cue, Cue::Way(_)) { 48.0 } else { 22.0 };
        plate(r, white, [x as f32 - 4.0, y as f32 - 4.0, wide as f32 + 8.0, h + 4.0]);
        paint::bar_text(r, font, x as f32, y as f32 - 1.0, wide as f32, 20.0, 0.78, GOLD, &said);
        if let Cue::Way(asked) = cue {
            let w = (wide - 3 * GAP) / 4;
            for i in 0..4 {
                let at = [x + i * (w + GAP), y + 21, w, H + 1];
                let t = Tile::new("", Press::Way(i as u8)).lit(i as usize == asked);
                tile(r, &mut hits, at, &t, false, 0.7);
                arrow(r, white, at, i as usize, if t.on { CREAM } else { WHITE });
            }
        }
    }
    hits
}

/// A wedge in the middle of `at`, up, down, left or right.
fn arrow(r: &mut UiRaster, white: usize, at: [i32; 4], way: usize, ink: [f32; 4]) {
    let [x, y, w, h] = at.map(|v| v as f32);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let d: [[f32; 2]; 3] = match way {
        0 => [[-5.5, 3.2], [5.5, 3.2], [0.0, -4.0]],
        1 => [[-5.5, -3.2], [5.5, -3.2], [0.0, 4.0]],
        2 => [[3.2, -5.5], [3.2, 5.5], [-4.0, 0.0]],
        _ => [[-3.2, -5.5], [-3.2, 5.5], [4.0, 0.0]],
    };
    let p = d.map(|d| [cx + d[0], cy + d[1]]);
    r.ui.push(render::ui::Quad { tex: white, blend: 3, pos: [p[0], p[1], p[2], p[2]], uv: [[0.5, 0.5]; 4], color: ink, clip: None });
}

/// The Action Menu, over the middle.
pub fn menu(r: &mut UiRaster, m: &Menu) -> Hits {
    const W: i32 = 116;
    const H: i32 = 46;
    const GAP: i32 = 6;
    let mut hits = Vec::new();
    let Some((_, white, _)) = paint::fonts(r) else { return hits };
    let all = ACROSS as i32 * (W + GAP) - GAP;
    let (x, y) = (320 - all / 2, 130);
    let at = [x as f32 - 12.0, y as f32 - 34.0, all as f32 + 24.0, (3 * (H + GAP)) as f32 + 40.0];
    plate(r, white, at);
    if stone::on() {
        // the bronze let into it, as a window has round its room
        shape(r, white, Shape::Ring, [at[0] + 3.5, at[1] + 3.5, at[2] - 7.0, at[3] - 7.0], 2.0, [0.62, 0.46, 0.21, 0.8]);
    }
    let face = paint::name_face(r, paint::fonts(r).map_or(0, |f| f.0));
    let tw = paint::width(&r.ui, face, 0.98, &m.title);
    paint::name(r, 320.0 - tw / 2.0, y as f32 - 28.0, 0.98, GOLD, &m.title);
    for (i, t) in m.tiles.iter().enumerate() {
        let at = [x + (i % ACROSS) as i32 * (W + GAP), y + (i / ACROSS) as i32 * (H + GAP), W, H];
        match t {
            Some(t) => tile(r, &mut hits, at, t, m.sel == i, 0.82),
            None => {
                // nothing there: the hollow a button would lie in
                let f = at.map(|v| v as f32);
                shape(r, white, Shape::Round, f, 3.0, [0.0, 0.0, 0.0, 0.42]);
                shape(r, white, Shape::Ring, f, 3.0, if m.sel == i { WHITE } else { [0.5, 0.48, 0.42, 0.25] });
                hits.push(([at[0], at[1], at[0] + W, at[1] + H], Press::Way(0)));
            }
        }
    }
    let w = (all - 2 * GAP) / 3;
    for (i, (name, press)) in FOOT.iter().enumerate() {
        tile(r, &mut hits, [x + i as i32 * (w + GAP), y + 2 * (H + GAP), w, H], &Tile::new(*name, *press), m.sel == TILES + i, 0.86);
    }
    hits
}

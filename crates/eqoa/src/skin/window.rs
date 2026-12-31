//! The modern PC skin for every window that still lays itself out as the game
//! does (the who, buddy, ignore and guild lists, mail, options, quests, the
//! trainer, factions, dialogs, popups, ...). Those windows keep their own
//! layout, keys and hit notes: `vi::ui` offers each piece of window art to its
//! raster first (`vi::ui::Skin`), and `UiRaster` hands it here while its
//! `modern` flag is on (`play.rs` `draw_hud`, round the window layer only, in
//! the PC interface with the dense font). The stone frames become flat dark
//! panels, the parchment's black ink becomes light text (`ink`), the selection
//! gold, and the controller's button glyphs the keys that press them.

use super::paint::{self, GOLD, WHITE};
use super::shape::Shape;
use super::stone;
use crate::pointer::key;
use crate::ui::UiRaster;
use render::ui::Quad;
use vi::ui::Skin;

const PANEL: [f32; 4] = [0.043, 0.052, 0.076, 0.975];
const POPUP: [f32; 4] = [0.064, 0.077, 0.110, 0.99];
pub(crate) const TIP: [f32; 4] = [0.064, 0.077, 0.110, 0.92];
const EDGE: [f32; 4] = [0.36, 0.41, 0.52, 0.62];
const ROW: [f32; 4] = [0.092, 0.107, 0.140, 1.0];
const TITLE: [f32; 4] = [0.098, 0.115, 0.152, 1.0];
const HAIR: [f32; 4] = [1.0, 1.0, 1.0, 0.055];
const TRACK: [f32; 4] = [0.135, 0.155, 0.198, 1.0];
const THUMB: [f32; 4] = [0.46, 0.51, 0.61, 1.0];

/// The corners' radius of a window's card.
const ROUND: f32 = 8.0;

/// `Skin::Bar` of the chosen button in a question (`dialog::MBox`), none of the
/// atlas's.
pub const LIT: i32 = -1;

/// The keyboard's name for a pad key in a window (`viewer.rs`), and its size on
/// the cap; `None` for the ones no window's keyboard has.
fn cap(k: i32) -> Option<&'static str> {
    Some(match k {
        key::CROSS => "E",
        key::TRIANGLE => "Esc",
        key::SQUARE => "Q",
        key::CIRCLE => "C",
        key::L1 => "~",
        key::R1 => "Tab",
        _ => return None,
    })
}

/// The game's window ink over the dark panel: its black text light, its
/// selected teal and its yellow gold, its greys the muted tone; every other
/// colour (chat's, a con's, a warning's) as it is.
pub fn ink(c: [f32; 4]) -> [f32; 4] {
    let [r, g, b, a] = c;
    let with = |t: [f32; 4]| [t[0], t[1], t[2], a];
    let max = r.max(g).max(b);
    if max < 0.02 {
        return if stone::on() { with([0.93, 0.90, 0.82, 1.0]) } else { with([0.87, 0.89, 0.93, 1.0]) };
    }
    // UI_COLORS[1], the buddy list's blue
    if r < 0.12 && (0.10..0.30).contains(&g) && (0.18..0.36).contains(&b) {
        return with(GOLD);
    }
    if r > 0.95 && g > 0.95 && b < 0.05 {
        return with(GOLD);
    }
    let grey = max - r.min(g).min(b) < 0.06;
    if grey && max < 0.5 {
        return if stone::on() { with([0.62, 0.58, 0.50, 1.0]) } else { with([0.47, 0.51, 0.59, 1.0]) };
    }
    c
}

fn faded(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a.clamp(0.0, 1.0)]
}

/// A triangle pointing `d` (0 right, 1 left, 2 down, 3 up) in the box.
pub fn arrow(r: &mut UiRaster, white: usize, x: f32, y: f32, w: f32, h: f32, d: u8, color: [f32; 4]) {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let (a, b) = (3.0, 4.5);
    // three corners and the first again: a fan of one triangle
    let pos = match d {
        0 => [[cx - a, cy - b], [cx + a, cy], [cx - a, cy + b], [cx - a, cy - b]],
        1 => [[cx + a, cy - b], [cx + a, cy + b], [cx - a, cy], [cx + a, cy - b]],
        2 => [[cx - b, cy - a], [cx + b, cy - a], [cx, cy + a], [cx - b, cy - a]],
        _ => [[cx - b, cy + a], [cx, cy - a], [cx + b, cy + a], [cx - b, cy + a]],
    };
    r.ui.push(Quad { tex: white, blend: 3, pos, uv: [[0.5; 2]; 4], color, clip: None });
}

/// A window's or a popup's card: raised off what is behind it, lit along its top.
fn card(r: &mut UiRaster, white: usize, [x, y, w, h]: [f32; 4], ground: [f32; 4], a: f32) {
    paint::shape(r, white, Shape::Soft, [x - 16.0, y - 11.0, w + 32.0, h + 34.0], 26.0, [0.0, 0.0, 0.0, 0.62 * a]);
    paint::shape(r, white, Shape::Round, [x, y, w, h], ROUND, faded(ground, a));
    paint::shape(r, white, Shape::Down, [x + ROUND, y + 0.6, w - 2.0 * ROUND, (h * 0.5).min(90.0)], 0.0, [0.45, 0.60, 1.0, 0.055 * a]);
    paint::shape(r, white, Shape::Ring, [x, y, w, h], ROUND, faded(EDGE, a));
}

/// A chip: a bar, a button, a plate.
fn chip(r: &mut UiRaster, white: usize, at: [f32; 4], ground: [f32; 4], edge: [f32; 4], a: f32) {
    paint::shape(r, white, Shape::Round, at, 4.5, faded(ground, a));
    paint::shape(r, white, Shape::Ring, at, 4.5, faded(edge, a));
}

/// The dark tile an effect's icon at `at` (x, y, width, height) stands on.
pub fn plate(r: &mut UiRaster, [x, y, w, h]: [f32; 4], alpha: f32) {
    let Some((_, white, _)) = paint::fonts(r) else { return };
    if stone::on() {
        let e = w * 0.10;
        return paint::shape(r, white, Shape::Socket, [x - e, y - e, w + 2.0 * e, h + 2.0 * e], 0.0, [1.0, 1.0, 1.0, alpha]);
    }
    let e = (w / 32.0).max(0.6);
    let at = [x - e, y - e, w + 2.0 * e, h + 2.0 * e];
    paint::shape(r, white, Shape::Round, at, 3.0, faded([0.043, 0.052, 0.076, 0.85], alpha));
    paint::shape(r, white, Shape::Ring, at, 3.0, faded(EDGE, alpha));
}

/// `piece` of the HUD in the skin, over the world (`UiRaster::hud`): the chat
/// box, its tabs, the bars' slots, a border.
pub fn hud(r: &mut UiRaster, piece: Skin, at: [i32; 2], size: [i32; 2], alpha: f32) -> bool {
    let Some((_, white, _)) = paint::fonts(r) else { return false };
    let [x, y] = at.map(|v| v as f32);
    let [w, h] = size.map(|v| v as f32);
    match piece {
        Skin::Panel(101) | Skin::Fill(61) => {
            paint::shape(r, white, Shape::Round, [x, y, w, h], 6.0, faded(PANEL, alpha));
            paint::shape(r, white, Shape::Ring, [x, y, w, h], 6.0, faded(EDGE, alpha.min(0.8)));
        }
        Skin::Frame(101) => {}
        // the minimap's border, round the pictures
        Skin::Frame(36) => {
            let b = crate::map::mini::INSET as f32;
            if stone::on() {
                paint::shape(r, white, Shape::Frame, [x, y, w, h], b, [1.0, 1.0, 1.0, alpha]);
                r.glyphs.other();
                return true;
            }
            paint::shape(r, white, Shape::Ring, [x + b - 3.0, y + b - 3.0, w - 2.0 * b + 6.0, h - 2.0 * b + 6.0], 4.0, [0.0, 0.0, 0.0, 0.55 * alpha]);
            for [x, y, w, h] in [
                [x + b - 2.0, y + b - 2.0, w - 2.0 * b + 4.0, 2.0],
                [x + b - 2.0, y + h - b, w - 2.0 * b + 4.0, 2.0],
                [x + b - 2.0, y + b, 2.0, h - 2.0 * b],
                [x + w - b, y + b, 2.0, h - 2.0 * b],
            ] {
                paint::rect(r, white, x, y, w, h, faded([0.043, 0.052, 0.076, 0.92], alpha));
            }
            paint::shape(r, white, Shape::Ring, [x + b - 2.0, y + b - 2.0, w - 2.0 * b + 4.0, h - 2.0 * b + 4.0], 3.0, faded([0.46, 0.52, 0.65, 0.9], alpha));
        }
        Skin::Tab(on) => {
            let ground = if on { [0.150, 0.172, 0.225, 1.0] } else { PANEL };
            paint::shape(r, white, Shape::Round, [x, y, w, h], 4.0, faded(ground, alpha));
            if on {
                paint::shape(r, white, Shape::Round, [x + 4.0, y + h - 1.8, w - 8.0, 1.6], 0.8, GOLD);
            }
        }
        Skin::Tip => {
            paint::shape(r, white, Shape::Round, [x, y, w, h], 5.0, faded(TIP, alpha));
            paint::shape(r, white, Shape::Ring, [x, y, w, h], 5.0, faded(EDGE, alpha));
        }
        Skin::Slot(kind) => {
            let at = [x + 0.6, y + 0.6, w - 1.2, h - 1.2];
            match kind {
                0 if stone::on() => paint::shape(r, white, Shape::Socket, [x - 0.4, y - 0.4, w + 0.8, h + 0.8], 0.0, [1.0, 1.0, 1.0, alpha]),
                0 => {
                    paint::shape(r, white, Shape::Round, at, 3.5, faded([0.043, 0.052, 0.076, 0.78], alpha));
                    paint::shape(r, white, Shape::Ring, at, 3.5, faded(EDGE, alpha));
                }
                // in Slot Highlight's colour, where it has one
                1 => {
                    let ink = match crate::hudmenu::slot_highlight() {
                        c if c == crate::hudmenu::SLOT_GOLD => GOLD,
                        c => {
                            // (it is picked to be seen: a dark edge under it)
                            paint::shape(r, white, Shape::Ring, [at[0] - 0.9, at[1] - 0.9, at[2] + 1.8, at[3] + 1.8], 4.2, [0.0, 0.0, 0.0, 0.9 * alpha]);
                            c
                        }
                    };
                    paint::shape(r, white, Shape::Ring, at, 3.5, faded(ink, alpha));
                }
                // the one the Smart Button uses next: by its weight, not its colour alone
                7 => {
                    let grown = |by: f32| [at[0] - by, at[1] - by, at[2] + 2.0 * by, at[3] + 2.0 * by];
                    paint::shape(r, white, Shape::Ring, grown(1.6), 4.8, [0.0, 0.0, 0.0, alpha]);
                    paint::shape(r, white, Shape::Ring, grown(0.7), 4.0, faded(super::hand::NEXT, alpha));
                    paint::shape(r, white, Shape::Ring, grown(-0.2), 3.4, faded(super::hand::NEXT, alpha));
                }
                // out of reach, too little power, just come ready
                3 | 4 if alpha > 0.0 => {
                    let c = if kind == 3 { [0.78, 0.08, 0.08] } else { [0.08, 0.20, 0.85] };
                    paint::shape(r, white, Shape::Round, at, 3.5, [c[0], c[1], c[2], 0.46 * alpha]);
                    paint::shape(r, white, Shape::Ring, at, 3.5, [c[0], c[1] + 0.12, c[2] + 0.12, 0.95 * alpha]);
                }
                3 | 4 => {}
                // the bars' lock and x (`hudmenu::BarButton`)
                n if crate::hudmenu::BarButton::of(n).is_some() => {
                    let (b, over) = crate::hudmenu::BarButton::of(n).unwrap_or_default();
                    super::barbuttons::draw(r, white, b, over, [x, y, w, h], alpha);
                }
                6 => paint::shape(r, white, Shape::Round, [x, y, w, h], 2.8, [0.03, 0.036, 0.054, 0.74 * alpha]),
                5 => {
                    paint::shape(r, white, Shape::Round, at, 3.5, [1.0, 0.95, 0.75, 0.62 * alpha]);
                    paint::shape(r, white, Shape::Ring, [at[0] - 1.0, at[1] - 1.0, at[2] + 2.0, at[3] + 2.0], 4.0, faded(GOLD, alpha));
                }
                _ => {
                    paint::shape(r, white, Shape::Round, at, 3.5, [1.0, 1.0, 1.0, 0.13 * alpha]);
                    paint::shape(r, white, Shape::Ring, at, 3.5, faded(WHITE, alpha));
                }
            }
        }
        Skin::Track(..) => return draw(r, piece, at, size, alpha),
        _ => return false,
    }
    r.glyphs.other();
    true
}

/// `piece` drawn in the skin (`UiRaster::skin`): false leaves the game's art.
pub fn draw(r: &mut UiRaster, piece: Skin, at: [i32; 2], size: [i32; 2], alpha: f32) -> bool {
    let Some((font, white, line)) = paint::fonts(r) else { return false };
    let [x, y] = at.map(|v| v as f32);
    let [w, h] = size.map(|v| v as f32);
    if r.bare {
        match piece {
            Skin::Panel(36) | Skin::Frame(36) if w > 300.0 => {
                r.glyphs.other();
                return true;
            }
            Skin::Bar(33) => {
                r.heading = true;
                r.glyphs.other();
                return true;
            }
            _ => {}
        }
    }
    match piece {
        // the plain window's parchment; its frame (36) comes next with the card
        // whole, so a window shows one card
        Skin::Panel(44) => chip(r, white, [x, y, w, h], PANEL, EDGE, alpha),
        Skin::Panel(36) => card(r, white, [x, y, w, h], PANEL, alpha),
        // the translucent dialogs and popups (drawn at up to 0.75)
        Skin::Panel(101) => card(r, white, [x, y, w, h], POPUP, (alpha / 0.75).min(1.0)),
        Skin::Frame(36) => card(r, white, [x, y, w, h], PANEL, alpha),
        Skin::Frame(44) if stone::on() => paint::shape(r, white, Shape::Frame, [x, y, w, h], 5.0, [1.0, 1.0, 1.0, alpha]),
        Skin::Frame(44) => paint::shape(r, white, Shape::Ring, [x, y, w, h], ROUND, faded(EDGE, alpha)),
        // a popup's frame: its card is drawn already
        Skin::Frame(101) => {}
        // a whole screen's marble (before the world): the pages' own ground
        Skin::Fill(32) if w >= 640.0 && h >= 448.0 => super::menus::ground(r),
        Skin::Fill(32 | 35 | 51) if stone::on() => paint::shape(r, white, Shape::Slab(stone::Slab::Mid), [x, y, w, h], 0.0, [0.56, 0.545, 0.515, alpha]),
        Skin::Fill(32 | 35 | 51) => paint::rect(r, white, x, y, w, h, faded(PANEL, alpha)),
        Skin::Fill(61) => card(r, white, [x, y, w, h], POPUP, (alpha / 0.75).min(1.0)),
        Skin::Inset => {
            paint::shape(r, white, Shape::Round, [x, y, w, h], 4.5, [0.0, 0.0, 0.0, 0.22 * alpha]);
            paint::shape(r, white, Shape::Ring, [x, y, w, h], 4.5, faded(HAIR, alpha));
        }
        // a window's title, over its top edge
        Skin::Bar(33) => {
            paint::shape(r, white, Shape::Soft, [x - 6.0, y - 3.0, w + 12.0, h + 12.0], 10.0, [0.0, 0.0, 0.0, 0.45 * alpha]);
            chip(r, white, [x, y, w, h], TITLE, EDGE, alpha);
            paint::shape(r, white, Shape::Down, [x + 4.0, y + 0.6, w - 8.0, h * 0.6], 0.0, [0.6, 0.72, 1.0, 0.08 * alpha]);
            paint::shape(r, white, Shape::Round, [x + w / 2.0 - 12.0, y + h - 2.6, 24.0, 2.0], 1.0, faded(GOLD, alpha));
            r.heading = true;
        }
        // the chosen button of a question, and a list's lit bar (56)
        Skin::Bar(LIT | 56) => {
            chip(r, white, [x, y, w, h], [0.29, 0.235, 0.115, 1.0], GOLD, alpha);
            paint::shape(r, white, Shape::Down, [x + 4.0, y + 0.6, w - 8.0, h * 0.7], 0.0, [1.0, 0.85, 0.5, 0.16 * alpha]);
        }
        Skin::Bar(_) | Skin::Plate => {
            chip(r, white, [x, y, w, h], ROW, faded(EDGE, 0.8), alpha);
            paint::shape(r, white, Shape::Down, [x + 4.0, y + 0.6, w - 8.0, h * 0.6], 0.0, [0.6, 0.72, 1.0, 0.06 * alpha]);
        }
        Skin::Row(whole) => {
            if stone::on() && !whole {
                paint::shape(r, white, Shape::Round, [x, y, w, h], 1.0, faded([0.86, 0.60, 0.26, 0.26], alpha));
            } else if whole {
                paint::shape(r, white, Shape::Round, [x, y, w, h], 4.5, faded([1.0, 0.80, 0.38, 0.13], alpha));
                paint::shape(r, white, Shape::Ring, [x, y, w, h], 4.5, faded(GOLD, 0.5 * alpha));
            } else {
                paint::shape(r, white, Shape::Right, [x, y, w, h], 0.0, faded([1.0, 0.80, 0.38, 0.22], alpha));
                paint::shape(r, white, Shape::Round, [x, y + 2.5, 2.6, h - 5.0], 1.3, faded(GOLD, alpha));
            }
        }
        Skin::Slot(_) | Skin::Tab(_) | Skin::Tip => return hud(r, piece, at, size, alpha),
        Skin::Rail => paint::rect(r, white, x, y + h / 2.0 - 0.5, w, 1.0, faded(HAIR, alpha)),
        Skin::Track(knob, t) => {
            let cx = x + w / 2.0;
            paint::shape(r, white, Shape::Round, [cx - 1.75, y + 2.0, 3.5, h - 4.0], 1.75, faded(TRACK, alpha));
            if (0.0..=1.0).contains(&t) {
                let kh = knob[1] as f32;
                paint::shape(r, white, Shape::Round, [cx - 2.25, y + 1.0 + t * (h - 2.0 - kh), 4.5, kh], 2.25, faded(THUMB, alpha));
            }
        }
        Skin::Slider(t, on) => {
            let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
            let my = y + h / 2.0;
            let k = x + 5.0 + t * (w - 10.0);
            paint::shape(r, white, Shape::Round, [x, my - 2.0, w, 4.0], 2.0, faded(TRACK, alpha));
            paint::shape(r, white, Shape::Round, [x, my - 2.0, k - x, 4.0], 2.0, faded(if on { GOLD } else { THUMB }, alpha));
            if stone::on() {
                paint::shape(r, white, Shape::Stud, [k - 4.5, my - 5.5, 9.0, 11.0], 0.0, [1.0, 1.0, 1.0, alpha]);
                r.glyphs.other();
                return true;
            }
            paint::shape(r, white, Shape::Soft, [k - 8.0, my - 7.0, 16.0, 17.0], 8.0, [0.0, 0.0, 0.0, 0.5 * alpha]);
            paint::shape(r, white, Shape::Round, [k - 5.0, my - 5.0, 10.0, 10.0], 5.0, faded(if on { WHITE } else { [0.72, 0.75, 0.81, 1.0] }, alpha));
        }
        Skin::Mark(1, _) => chip(r, white, [x, y, w, h], ROW, HAIR, alpha),
        Skin::Mark(id @ (85..=90 | 128), flags) => {
            // which way the art points, before its mirror
            let d = match id {
                85 | 89 => 0,
                86 | 88 | 128 => 1,
                87 => 2,
                _ => 3,
            };
            let d = if flags & 1 != 0 && d < 2 { 1 - d } else { d };
            // the list's pointer: its row lit from the left, fading out
            if id == 89 && flags & 1 == 0 && alpha > 0.0 {
                paint::shape(r, white, Shape::Right, [x - 3.0, y + h / 2.0 - 8.5, 140.0, 17.0], 0.0, [1.0, 0.80, 0.38, 0.17]);
            }
            if alpha > 0.0 {
                arrow(r, white, x, y, w, h, d, faded(GOLD, 0.45 + 0.55 * alpha));
            }
        }
        Skin::Mark(id, flags) => {
            let Some(k) = crate::pointer::glyph_key(id, flags).filter(|_| r.keycaps && alpha > 0.0) else { return false };
            let way = match k {
                key::RIGHT => Some(0),
                key::LEFT => Some(1),
                key::DOWN => Some(2),
                key::UP => Some(3),
                _ => None,
            };
            let word = if r.enter && k == key::CROSS { Some("Ent") } else { cap(k) };
            if way.is_none() && word.is_none() {
                return false;
            }
            let (cw, ch) = (w.max(16.0), 14.0);
            // clear of the word after it
            let x = x - 4.0;
            let cy = y + (h - ch) / 2.0;
            paint::shape(r, white, Shape::Round, [x, cy + 1.2, cw, ch], 3.2, [0.0, 0.0, 0.0, 0.5 * alpha]);
            paint::shape(r, white, Shape::Round, [x, cy, cw, ch], 3.2, faded([0.150, 0.172, 0.225, 1.0], alpha));
            paint::shape(r, white, Shape::Ring, [x, cy, cw, ch], 3.2, faded([0.42, 0.47, 0.58, 1.0], alpha));
            if let Some(d) = way {
                arrow(r, white, x, cy, cw, ch, d, faded(WHITE, alpha));
            } else if let Some(s) = word {
                let full = paint::width(r.ui, font, 1.0, s).max(1.0);
                let scale = 0.58f32.min((cw - 3.0) / full);
                paint::text(r, font, x + (cw - full * scale) / 2.0, cy + (ch - line * scale) / 2.0, scale, faded(WHITE, alpha), s);
            }
            // the cap is its button for a click, as the glyph was
            let (p, q) = (r.ui.placed([x, cy]), r.ui.placed([x + cw, cy + ch]));
            r.glyphs.glyph([p[0], p[1], q[0], q[1]], k);
            return true;
        }
        _ => return false,
    }
    r.glyphs.other();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window ink over the dark panel: black and the palette's greys are
    /// readable, the selection gold, a coloured line untouched, and the
    /// caller's fade kept.
    #[test]
    fn the_window_ink_is_light_on_the_dark_panel() {
        let lum = |c: [f32; 4]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        assert!(lum(ink([0.0, 0.0, 0.0, 1.0])) > 0.8);
        assert_eq!(ink([0.0, 0.0, 0.0, 0.3])[3], 0.3, "the fade is the caller's");
        assert_eq!(ink(vi::ui::UI_COLORS[1]), GOLD);
        assert_eq!(ink([1.0, 1.0, 0.0, 1.0]), GOLD);
        assert!(lum(ink(vi::ui::UI_COLORS[2])) > 0.4);
        for c in [[1.0, 0.5, 1.0, 1.0], [0.8, 0.8, 0.8, 1.0], [0.9, 0.2, 0.2, 1.0], [1.0; 4]] {
            assert_eq!(ink(c), c);
        }
    }

    /// Every key a legend can show has a cap; the ones no window's keyboard
    /// has keep the controller's glyph.
    #[test]
    fn legend_keys_have_caps() {
        for k in [key::CROSS, key::TRIANGLE, key::SQUARE, key::CIRCLE, key::L1, key::R1] {
            assert!(cap(k).is_some(), "{k}");
        }
        assert!(cap(key::R3).is_none() && cap(key::L2).is_none());
    }
}

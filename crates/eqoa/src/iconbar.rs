//! The PC interface's Icon Bar: a painted picture in a socket for each window that
//! is often wanted, where the Bags, Menu and Settings buttons were. A piece of the
//! HUD as any other (`hudlayout::Piece::Settings`): moved and sized with it. What
//! each is, what it does and its key are said over it under the mouse.
//!
//! The pictures (`iconbar.png`, fifteen of 96 by 96 in a row) are the client's own.

use crate::skin::paint::{self, GOLD};
use crate::skin::shape::Shape;
use crate::skin::stone;
use crate::ui::UiRaster;
use render::ui::Quad;

/// An icon, in the order they stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Bags,
    Character,
    Abilities,
    Quick,
    Mastery,
    Quests,
    Map,
    Factions,
    Friends,
    Guild,
    Group,
    Auction,
    Craft,
    Settings,
    Menu,
}

pub const ICONS: [Icon; 15] = [Icon::Bags, Icon::Character, Icon::Abilities, Icon::Quick, Icon::Mastery, Icon::Quests, Icon::Map, Icon::Factions, Icon::Friends, Icon::Guild, Icon::Group, Icon::Auction, Icon::Craft, Icon::Settings, Icon::Menu];

const N: usize = ICONS.len();
const SHEET: &[u8] = include_bytes!("iconbar.png");
/// A picture's side in the sheet.
const SIDE: u32 = 96;

impl Icon {
    pub fn title(self) -> &'static str {
        match self {
            Icon::Bags => "Bags",
            Icon::Character => "Character",
            Icon::Abilities => "Abilities",
            Icon::Quick => "Quick Actions",
            Icon::Mastery => "Class Mastery",
            Icon::Quests => "Quests",
            Icon::Map => "Map",
            Icon::Factions => "Factions",
            Icon::Friends => "Friends",
            Icon::Guild => "Guild",
            Icon::Group => "Group Search",
            Icon::Auction => "Auction House",
            Icon::Craft => "Crafting",
            Icon::Settings => "Settings",
            Icon::Menu => "Menu",
        }
    }

    /// What it does, said under its name.
    pub fn about(self) -> &'static str {
        match self {
            Icon::Bags => "Everything you carry, and your tunar.",
            Icon::Character => "What you are wearing, and your stats.",
            Icon::Abilities => "Your spells and abilities. Put them on your bars from here.",
            Icon::Quick => "Things to say and do in one press: emotes, chat lines and commands. Hold its key for the wheel.",
            Icon::Mastery => "Spend your mastery points, and choose how much experience goes to them.",
            Icon::Quests => "Your quests, what is left to do, and which ones show on your screen.",
            Icon::Map => "The world map, with your waypoints and places to find.",
            Icon::Factions => "Who likes you and who doesn't.",
            Icon::Friends => "Your friends, and who is on now.",
            Icon::Guild => "Your guild and its members.",
            Icon::Group => "Find a group, or find people for yours.",
            Icon::Auction => "Buy from other players, and sell what you don't need.",
            Icon::Craft => "All your recipes in one place, what you can make right now, and experiments.",
            Icon::Settings => "Graphics, sound, controls and the look of your screen.",
            Icon::Menu => "Everything else: mail, trade skills, training, support and quitting.",
        }
    }

    /// The window of `play::SHORTCUTS` it opens.
    pub fn window(self) -> Option<usize> {
        let letter = match self {
            Icon::Bags => 'B',
            Icon::Character => 'C',
            Icon::Abilities => 'I',
            Icon::Quests => 'J',
            Icon::Friends => 'O',
            Icon::Guild => 'G',
            Icon::Group => 'K',
            Icon::Auction => 'P',
            Icon::Craft => crate::play::CRAFTING,
            Icon::Mastery => crate::play::MASTERY,
            Icon::Factions => crate::play::FACTIONS,
            Icon::Map | Icon::Quick | Icon::Settings | Icon::Menu => return None,
        };
        crate::play::SHORTCUTS.iter().position(|s| s.0 == letter)
    }

    /// The pop-up window it opens, lit while that is up.
    pub fn float(self) -> Option<crate::floats::Win> {
        use crate::floats::Win;
        Some(match self {
            Icon::Bags => Win::Bags,
            Icon::Character => Win::Character,
            Icon::Abilities => Win::Abilities,
            Icon::Quick => Win::Quick,
            Icon::Mastery => Win::Mastery,
            Icon::Quests => Win::Quests,
            Icon::Factions => Win::Factions,
            Icon::Friends => Win::Friends,
            Icon::Guild => Win::Guild,
            Icon::Group => Win::Group,
            Icon::Auction => Win::Auction,
            Icon::Craft => Win::Craft,
            Icon::Menu | Icon::Settings => Win::Options,
            Icon::Map => return None,
        })
    }

    /// Its key as it is said.
    pub fn key(self) -> Option<String> {
        match self {
            Icon::Map | Icon::Quick => {
                let row = crate::binds::row_named(if self == Icon::Map { "map" } else { "quick_chat" });
                row.and_then(|r| crate::settings::with_binds(|b| b.profile_key(r, true).filter(|k| !k.is_empty()).map(crate::binds::display)))
            }
            Icon::Settings => Some("F10".into()),
            Icon::Menu => Some("Esc".into()),
            i => crate::play::window_key_name(i.window()?),
        }
    }
}

/// How the icons are this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// its window is up
    pub open: [bool; N],
    /// this server has none of it
    pub off: [bool; N],
    pub hover: Option<Icon>,
    /// the mouse's button is down on it
    pub down: bool,
    /// the Group Finder's at the minimap (`skin::finder`): under the mouse, and up
    pub finder: [bool; 2],
}

impl State {
    pub fn is_off(&self, i: Icon) -> bool {
        ICONS.iter().position(|&k| k == i).is_some_and(|n| self.off[n])
    }
}

/// The sheet's pixels, for the 2D layer's texture.
pub fn sheet() -> Option<(u32, u32, Vec<u8>)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(SHEET)).read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let f = reader.next_frame(&mut buf).ok()?;
    if (f.width, f.height, f.color_type, f.bit_depth) != (SIDE * N as u32, SIDE, png::ColorType::Rgb, png::BitDepth::Eight) {
        return None;
    }
    Some((f.width, f.height, buf[..f.buffer_size()].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()))
}

/// The right and the bottom it stands at (frame points), as the button did.
const RIGHT: f32 = 632.0;
const BOTTOM: f32 = 440.0;
const GAP: f32 = 1.6;
const PAD: f32 = 2.6;

/// Each icon's place with `side` frame points past the frame's right, the HUD drawn
/// `scale` its size: one row beside the ability bars, two where the window is not
/// wide enough for it.
pub fn places(side: f32, scale: f32) -> Vec<[f32; 4]> {
    let room = (RIGHT + side - 472.0) / scale - 2.0 * PAD;
    let one = (room + GAP) / N as f32 - GAP;
    let (cols, s) = if one >= 12.5 { (N, one.min(20.0)) } else { (N.div_ceil(2), 12.6) };
    let rows = N.div_ceil(cols);
    let step = s + GAP;
    (0..N)
        .map(|i| {
            let (r, c) = (i / cols, i % cols);
            // the short row stands at the right, over the other's end
            let row = if r + 1 == rows { N - (rows - 1) * cols } else { cols };
            let x = RIGHT - PAD - row as f32 * step + GAP + c as f32 * step;
            [x, BOTTOM - PAD - (rows - r) as f32 * step + GAP, s, s]
        })
        .collect()
}

/// The bar drawn; each icon's place, for the pointer.
pub fn draw(r: &mut UiRaster, st: &State) -> Vec<([i32; 4], Icon)> {
    let (Some(white), Some(tex)) = (r.assets.white, r.assets.icons) else { return Vec::new() };
    let at = places(r.ui.side(), f32::from(crate::settings::client().display_ui().hud_scale) / 100.0);
    let (x0, y0) = at.iter().fold((f32::MAX, f32::MAX), |a, p| (a.0.min(p[0]), a.1.min(p[1])));
    // the plate they are let into
    let plate = [x0 - PAD, y0 - PAD, RIGHT - x0 + PAD, BOTTOM - y0 + PAD];
    if stone::on() {
        paint::shape(r, white, Shape::Slab(stone::Slab::Dark), plate, 0.0, [0.62, 0.60, 0.56, 1.0]);
        let [x, y, w, h] = plate;
        for (q, c) in [([x, y, w, 0.7], [0.62, 0.46, 0.21, 0.9]), ([x, y + h - 0.7, w, 0.7], [0.62, 0.46, 0.21, 0.55]), ([x, y, 0.7, h], [0.62, 0.46, 0.21, 0.8]), ([x + w - 0.7, y, 0.7, h], [0.62, 0.46, 0.21, 0.55])] {
            paint::rect(r, white, q[0], q[1], q[2], q[3], c);
        }
    } else {
        paint::shape(r, white, Shape::Round, plate, 4.0, paint::PANEL);
        paint::shape(r, white, Shape::Ring, plate, 4.0, paint::EDGE);
    }
    let mut out = Vec::new();
    for (i, (&icon, &p)) in ICONS.iter().zip(&at).enumerate() {
        let [x, y, w, h] = p;
        let (on, open, off) = (st.hover == Some(icon), st.open[i], st.off[i]);
        let down = on && st.down && !off;
        if stone::on() {
            paint::shape(r, white, Shape::Socket, p, 0.0, [1.0; 4]);
        } else {
            paint::shape(r, white, Shape::Round, p, 2.5, [0.018, 0.022, 0.034, 0.95]);
        }
        // pressed, it goes down into its socket
        let e = if down { 1.7 } else { 1.0 };
        let q = [x + e, y + e, w - 2.0 * e, h - 2.0 * e];
        let light = if off { 0.34 } else if down { 0.78 } else if on || open { 1.0 } else { 0.88 };
        let u = |n: f32| (i as f32 * SIDE as f32 + n) / (SIDE as f32 * N as f32);
        let v = 1.5 / SIDE as f32;
        r.ui.push(Quad { tex, blend: 3, pos: [[q[0], q[1]], [q[0] + q[2], q[1]], [q[0] + q[2], q[1] + q[3]], [q[0], q[1] + q[3]]], uv: [[u(1.5), v], [u(94.5), v], [u(94.5), 1.0 - v], [u(1.5), 1.0 - v]], color: [light, light, light, 1.0], clip: None });
        if on && !off && !down {
            paint::shape(r, white, Shape::Down, [q[0], q[1], q[2], q[3] * 0.7], 0.0, [1.0, 0.93, 0.72, 0.20]);
        }
        if open {
            paint::shape(r, white, Shape::Up, [q[0], q[1] + q[3] * 0.55, q[2], q[3] * 0.45], 0.0, [1.0, 0.72, 0.22, 0.42]);
        }
        if open || (on && !off) {
            paint::shape(r, white, Shape::Ring, [x + 0.3, y + 0.3, w - 0.6, h - 0.6], 2.0, if open { GOLD } else { [0.92, 0.80, 0.56, 0.95] });
        }
        // the gap between two is one's or the other's
        let g = GAP / 2.0;
        out.push(([(x - g).floor() as i32, (y - g).floor() as i32, (x + w + g).ceil() as i32, (y + h + g).ceil() as i32], icon));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_has_a_picture_for_each() {
        let (w, h, px) = sheet().expect("the sheet reads");
        assert_eq!((w as usize, h, px.len()), (96 * N, 96, 96 * N * 96 * 4));
        for i in ICONS {
            assert!(!i.title().is_empty() && !i.about().is_empty());
            assert!(i.window().is_some() != matches!(i, Icon::Map | Icon::Quick | Icon::Settings | Icon::Menu), "{i:?}");
            assert!(i.key().is_some(), "{i:?} has a key to say");
        }
    }

    /// Whatever the window's shape they are on it, apart, and clear of the ability
    /// bars to their left.
    #[test]
    fn they_fit_every_window() {
        for side in [0.0, 12.0, 38.0, 79.0, 99.0, 208.0] {
            let at = places(side, 1.0);
            for (i, a) in at.iter().enumerate() {
                assert!(a[2] >= 12.5 && a[0] + side >= 470.0 && a[0] + a[2] <= RIGHT && a[1] >= 408.0 && a[1] + a[3] <= BOTTOM, "{side}: {a:?}");
                for b in &at[i + 1..] {
                    assert!(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1], "{side}");
                }
            }
        }
        assert_eq!(places(99.0, 0.85).iter().filter(|p| p[1] == places(99.0, 0.85)[0][1]).count(), N, "one row on a wide screen");
    }
}

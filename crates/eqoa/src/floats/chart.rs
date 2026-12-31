//! The map as a pop-up: the map itself in the window's stone (`map::stone_ui::Sheet`
//! draws it), what it shows ticked over it, the worlds and towns to look at beside it,
//! and under it what the pointer is on.

use super::pane::{BRONZE, Choice, FOOT_BUTTON, MUTED, Pane};
use super::{Act, Shown};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

pub const ROOM: [f32; 2] = [440.0, 258.0];
pub const LEAST: [f32; 2] = [392.0, 190.0];
/// The list's width, its rows, and the room over and under the map.
const SIDE: f32 = 128.0;
const ROW: f32 = 13.6;
const BAR: f32 = 21.0;
/// The level the camps are lit for goes no higher.
const MOST: u8 = crate::map::LEVEL_MAX;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// the map: dragged, or clicked for a waypoint
    Sheet,
    /// nearer (1), farther (-1)
    Zoom(i32),
    Here,
    Markers,
    Towns,
    Quests,
    /// which quests, of the list that is down
    Filter(usize),
    /// the list of places, there or not, and one of it
    Places,
    Place(usize),
    /// the camps for a level lit or not, and which level
    Camps,
    Level(i32),
    Clear,
    Suggest,
    /// a marker of the player's own (`map::mine`)
    Mark,
    /// the dungeon or city the player is in, or the world
    Dungeon(bool),
}

#[derive(Default)]
pub struct Chart {
    /// the list of places is there; its first row
    pub places: bool,
    pub top: i32,
    rows: i32,
    n: i32,
    /// the list of quests is down
    pub quests: bool,
}

/// What it is drawn from.
pub struct Said<'a> {
    pub said: &'a crate::map::Said,
    /// the picture and how much of it, once there is one, for a map of so many pixels
    pub picture: &'a dyn Fn((u32, u32)) -> Option<(usize, [f32; 2])>,
    /// a rectangle of the frame's on whole pixels, and how many it is
    pub snap: &'a dyn Fn([f32; 4]) -> ([f32; 4], (u32, u32)),
    /// the places: their words, a town's or a world's, the one shown
    pub places: &'a [(String, bool, bool)],
    pub markers: bool,
    pub towns: bool,
    /// the kinds of quest to choose from, and the one chosen; none, a tick
    pub filters: Option<(Vec<&'static str>, usize)>,
    pub camps: Option<u8>,
    pub level: u8,
    pub waypoint: bool,
    pub following: bool,
    pub group: bool,
    /// there is a dungeon or a city round the player: whether it is shown
    pub dungeon: Option<bool>,
    /// it is a city
    pub city: bool,
}

impl Chart {
    pub fn scroll(&mut self, by: i32) {
        self.top = (self.top + by).clamp(0, (self.n - self.rows).max(0));
    }

    /// Whether frame point `f` is over the list and not the map.
    pub fn on_list(&self, s: &Shown, f: [f32; 2]) -> bool {
        self.places && f[0] < s.inner()[0] + (SIDE + 2.0) * s.k
    }

    /// Drawn; where the map is, in the frame's own points, and its pixels.
    pub fn draw(&mut self, p: &mut Pane, d: &Said) -> ([f32; 4], (u32, u32)) {
        let (w, h) = (p.w, p.h);
        let act = |d: Do| Act::Chart(d);
        // ---- over it: what it shows
        let mut x = 0.0;
        p.button([x, 0.0, 50.0, FOOT_BUTTON], "Places", self.places, act(Do::Places));
        x += 58.0;
        let mut tick = |p: &mut Pane, word: &str, on: bool, a: Do| {
            let tw = p.width(0.54, word);
            let at = [x - 2.0, 0.0, 16.5 + tw, FOOT_BUTTON];
            let lit = p.on(at);
            p.tick(x, 3.2, 9.6, on, lit);
            p.text(x + 13.0, 1.9, 0.54, if lit { GOLD } else if on { WHITE } else { DIM }, word);
            p.hit(at, act(a));
            x += 24.0 + tw;
        };
        tick(p, "Markers", d.markers, Do::Markers);
        tick(p, "Towns", d.towns, Do::Towns);
        let mut under = None;
        match (&d.filters, d.said.quests) {
            (Some((all, chosen)), Some(_)) => {
                let at = [x - 2.0, 0.6, 98.0, FOOT_BUTTON - 1.2];
                let set = *chosen != 0;
                let word = if set { all[*chosen] } else { "All Quests" };
                p.choose(at, word, set, self.quests, act(Do::Quests), None);
                under = Some(at);
            }
            (None, Some(on)) => tick(p, "Quests", on, Do::Quests),
            _ => self.quests = false,
        }
        // nearer, farther, and back to the player
        p.button([w - 50.0, 0.0, 50.0, FOOT_BUTTON], "Find Me", d.following, act(Do::Here));
        p.stepper([w - 71.0, 0.0, FOOT_BUTTON, FOOT_BUTTON], true, act(Do::Zoom(1)));
        p.stepper([w - 90.0, 0.0, FOOT_BUTTON, FOOT_BUTTON], false, act(Do::Zoom(-1)));
        // ---- the places beside it
        let (y, tall) = (BAR, h - 2.0 * BAR);
        let left = if self.places { SIDE + 6.0 } else { 0.0 };
        if self.places {
            p.well([0.0, y, SIDE, tall]);
            (self.n, self.rows) = (d.places.len() as i32, ((tall - 6.0) / ROW).floor().max(1.0) as i32);
            self.scroll(0);
            let bar = if self.n > self.rows { 9.0 } else { 2.0 };
            for (k, (i, (word, town, shown))) in d.places.iter().enumerate().skip(self.top as usize).take(self.rows as usize).enumerate() {
                let r = [2.0, y + 3.0 + k as f32 * ROW, SIDE - 2.0 - bar, ROW];
                let on = p.row(r, k, *shown);
                let ink = if on || *shown { GOLD } else if *town { WHITE } else { [0.93, 0.80, 0.52, 1.0] };
                let inset = if *town { 15.0 } else { 6.0 };
                let s = p.fit(0.54, word.trim(), r[2] - inset - 3.0);
                p.text(r[0] + inset, r[1] + 0.7, 0.54, ink, &s);
                p.hit(r, act(Do::Place(i)));
            }
            p.scroll(SIDE - 7.0, y + 3.0, tall - 6.0, self.rows, self.n, self.top);
        }
        // ---- the map, cut into the stone
        let at = [left, y, w - left, tall];
        p.well(at);
        let inside = [at[0] + 1.4, at[1] + 1.4, at[2] - 2.8, at[3] - 2.8];
        let (sheet, px) = (d.snap)(p.placed(inside));
        match (d.picture)(px) {
            Some((tex, uv)) if !d.said.title.is_empty() => p.sheet(tex, sheet, uv),
            _ => p.empty(inside, "Opening the map..."),
        }
        // in the shade of the stone over it
        p.shape(Shape::Down, [inside[0], inside[1], inside[2], 7.0], 0.0, [0.0, 0.0, 0.0, 0.55]);
        p.shape(Shape::Right, [inside[0], inside[1], 5.0, inside[3]], 0.0, [0.0, 0.0, 0.0, 0.35]);
        let edge = [BRONZE[0], BRONZE[1], BRONZE[2], 0.85];
        for r in [[at[0], at[1], at[2], 0.8], [at[0], at[1] + at[3] - 0.8, at[2], 0.8], [at[0], at[1], 0.8, at[3]], [at[0] + at[2] - 0.8, at[1], 0.8, at[3]]] {
            p.rect(r, edge);
        }
        p.hit(inside, act(Do::Sheet));
        // the world or the dungeon (the city), in its corner, where there is one to show
        if let Some(on) = d.dungeon {
            let x = inside[0] + inside[2] - 110.0;
            p.button([x, inside[1] + 5.0, 50.0, FOOT_BUTTON], "World", !on, act(Do::Dungeon(false)));
            p.button([x + 54.0, inside[1] + 5.0, 52.0, FOOT_BUTTON], if d.city { "City" } else { "Dungeon" }, on, act(Do::Dungeon(true)));
        }
        // ---- under it: its buttons from the right, what it says in the room left
        let y = h - FOOT_BUTTON;
        // (clear of the corner that sizes the window)
        let mut right = w - 6.0;
        for (word, wide, a) in [("Add Marker", 62.0, Some(Do::Mark)), ("Suggest a Place", 82.0, Some(Do::Suggest)), ("Clear Waypoint", 82.0, d.waypoint.then_some(Do::Clear))] {
            let Some(a) = a else { continue };
            right -= wide;
            p.button([right, y, wide, FOOT_BUTTON], word, false, act(a));
            right -= 4.0;
        }
        // the camps for a level
        right -= 5.0;
        let n = d.camps.unwrap_or(d.level).to_string();
        let word = "Camps for level";
        let tw = p.width(0.54, word);
        let all = 13.0 + tw + 4.0 + 14.0 + 20.0 + 14.0;
        if right - all > 60.0 {
            let x = right - all;
            let r = [x - 2.0, y, 15.0 + tw, FOOT_BUTTON];
            let lit = p.on(r);
            p.tick(x, y + 3.2, 9.6, d.camps.is_some(), lit);
            p.text(x + 13.0, y + 1.9, 0.54, if lit { GOLD } else if d.camps.is_some() { WHITE } else { DIM }, word);
            p.hit(r, act(Do::Camps));
            let x = x + 13.0 + tw + 4.0;
            p.stepper([x, y + 1.0, 14.0, 14.0], false, act(Do::Level(-1)));
            p.middle([x + 14.0, y, 20.0, FOOT_BUTTON], 0.58, if d.camps.is_some() { GOLD } else { DIM }, &n);
            p.stepper([x + 34.0, y + 1.0, 14.0, 14.0], true, act(Do::Level(1)));
            right = x - 13.0 - tw - 10.0;
        }
        let (said, ink) = match (&d.said.notice, d.said.progress, &d.said.pointer) {
            (Some(n), ..) => (n.clone(), GOLD),
            (_, Some((done, of)), _) => (format!("Drawing the map: {done} of {of}"), GOLD),
            (.., Some(at)) => (at.clone(), WHITE),
            // as much of what the mouse does as there is room for
            _ => {
                let all = if d.group { ["Click: waypoint. Shift+click: for your group", "Right-click: marker", "Shift+click: group waypoint", ""] } else { ["Click: waypoint. Right-click: marker. Drag: move", "Click: waypoint. Right-click: marker", "Right-click: marker", ""] };
                (all.into_iter().find(|s| p.width(0.52, s) <= right - 2.0).unwrap_or("").to_string(), MUTED)
            }
        };
        let said = p.fit(0.52, &said, right - 2.0);
        p.text(1.0, y + 2.4, 0.52, ink, &said);
        // the quests to choose from, over all of it
        if let (true, Some(at), Some((all, chosen))) = (self.quests, under, &d.filters) {
            let rows: Vec<Choice> = all.iter().enumerate().map(|(i, w)| Choice { word: w.to_string(), note: String::new(), tag: String::new(), ink: None, none: false, chosen: i == *chosen, act: act(Do::Filter(i)) }).collect();
            p.choices(at, &rows, None);
        }
        (sheet, px)
    }
}

/// The level the camps are lit for, `by` on.
pub fn step(now: Option<u8>, own: u8, by: i32) -> u8 {
    (i32::from(now.unwrap_or(own)) + by).clamp(1, i32::from(MOST)) as u8
}

/// The kinds of quest there are to choose from, and which is shown.
pub fn filters() -> (Vec<&'static str>, usize) {
    use crate::map::quests::{Row, row_label, rows};
    let now = if crate::settings::quest_markers() { Row::Show(crate::settings::quest_filter()) } else { Row::Hide };
    let all = rows();
    (all.iter().map(|&r| row_label(r)).collect(), all.iter().position(|&r| r == now).unwrap_or(0))
}

/// Frame rectangle `r` (corner to corner) on whole pixels of a `size` window, and how many
/// it is across and down.
pub fn snapped(size: (u32, u32), r: [f32; 4]) -> ([f32; 4], (u32, u32)) {
    use render::ui::{frame_from_window, window_from_frame};
    let (a, b) = (window_from_frame(size, [r[0], r[1]]).map(f32::round), window_from_frame(size, [r[2], r[3]]).map(f32::round));
    let (p, q) = (frame_from_window(size, a), frame_from_window(size, b));
    ([p[0], p[1], q[0], q[1]], ((b[0] - a[0]).max(1.0) as u32, (b[1] - a[1]).max(1.0) as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_the_players_until_it_is_turned() {
        assert_eq!((step(None, 16, 0), step(None, 16, 1), step(Some(30), 16, -1)), (16, 17, 29));
        assert_eq!((step(Some(1), 16, -5), step(Some(MOST), 16, 5)), (1, MOST));
    }

    /// The map's part is whole pixels, and they are its picture's.
    #[test]
    fn the_map_lies_on_whole_pixels() {
        for size in [(1920, 1027), (2560, 1369), (1280, 720)] {
            let (at, px) = snapped(size, [100.3, 50.7, 400.9, 260.2]);
            let (a, b) = (render::ui::window_from_frame(size, [at[0], at[1]]), render::ui::window_from_frame(size, [at[2], at[3]]));
            assert!((a[0] - a[0].round()).abs() < 0.01 && (b[1] - b[1].round()).abs() < 0.01, "{size:?}: {a:?} {b:?}");
            assert_eq!(((b[0] - a[0]).round() as u32, (b[1] - a[1]).round() as u32), px);
        }
    }
}

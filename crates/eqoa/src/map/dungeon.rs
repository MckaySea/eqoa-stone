//! The big map's choice of the world or the place the player is in: a dungeon, a cave, a
//! building, a city. The minimap has drawn these close up since `indoor`; this shows the
//! same view, larger, on the map itself: panned, zoomed and clicked as the world's is.
//!
//! The choice is offered wherever the minimap has such a view (`Map::dungeon_offer`).
//! A dungeon's is kept (`settings::map_dungeon`): unless World was chosen in one, the map
//! opens on the one the player stands in. In a city the map opens on the city;
//! World chosen there holds until the player is out of that city, and neither button
//! there changes what is kept for dungeons.
//!
//! What it can show is what the client has round the player: the zones loaded, and of
//! them the floors under the ceiling the player is under.

use super::*;

/// A click of the World and Dungeon button, V on a keyboard. No pad key has it (every
/// one is the map's).
pub const KEY_DUNGEON: i32 = 0x7E31_0005;
/// The world units across the window's shorter side it opens on, in a dungeon and a city
/// alike: what is round the player (420 and 900 were too far out),
/// and the most and the fewest its longer side shows.
pub const SPAN: f32 = 230.0;
pub const WIDEST: f32 = 2400.0;
pub const CLOSEST: f32 = 60.0;

/// The scale it opens at in a `size` window, `span` across its shorter side, and the
/// scales it zooms between.
fn opening(size: (u32, u32), span: f32) -> f32 {
    let (lo, hi) = limits(size);
    (span / size.0.min(size.1).max(1) as f32).clamp(lo, hi)
}

pub fn limits(size: (u32, u32)) -> (f32, f32) {
    let long = size.0.max(size.1).max(1) as f32;
    (CLOSEST / long, WIDEST / long)
}

impl Map {
    /// The choice as the map's button has it: none where the minimap has no view of its
    /// own of the place, else whether the map shows it.
    pub fn dungeon_offer(&self) -> Option<bool> {
        let here = self.home.is_none() && self.shown.is_none() && self.player_at.is_some();
        (here && (self.dungeon || self.indoor.inside())).then_some(self.dungeon)
    }

    /// Whether the place is a city: its button's word.
    pub fn in_city(&self) -> bool {
        self.indoor.in_town()
    }

    /// The place chosen, or the world, and a dungeon's choice kept.
    pub fn choose_dungeon(&mut self, on: bool) {
        if self.dungeon_offer().is_none_or(|now| now == on) {
            return;
        }
        if self.in_city() {
            self.indoor.world_chosen = !on;
        } else if let Err(e) = crate::settings::set_map_dungeon(on) {
            crate::say(&format!("map: the choice of world or dungeon not kept: {e}"));
        }
        self.world_next = false;
        if on { self.enter_dungeon() } else { self.leave_dungeon() }
        self.follow = true;
    }

    /// Each frame the map is up: from the dungeon to the world once the player is out of
    /// it; to the dungeon where that is the choice kept, and to the city unless the world was
    /// chosen in it, but not where the player looks elsewhere or has just put a waypoint
    /// from Find (`world_next`).
    pub(super) fn keep_dungeon(&mut self) {
        if self.dungeon && !self.indoor.inside() {
            self.leave_dungeon();
        } else if !self.dungeon && !self.world_next && self.follow && self.opens_on_it() && self.dungeon_offer().is_some() {
            self.enter_dungeon();
        }
    }

    /// Whether the map opens on the city the player is in, close up.
    pub(super) fn opens_on_city(&self) -> bool {
        self.in_city() && self.opens_on_it() && !self.world_next && self.dungeon_offer().is_some()
    }

    /// Whether the place the player is in is what the map opens on.
    fn opens_on_it(&self) -> bool {
        if self.in_city() { !self.indoor.world_chosen } else { crate::settings::map_dungeon() && self.indoor.in_dungeon() }
    }

    fn enter_dungeon(&mut self) {
        let Some(at) = self.player_at else { return };
        // the town's map first, so that the world's view is as it was kept
        self.world_view();
        self.dungeon = true;
        self.view = Some(View { center: at, scale: opening(self.size, SPAN) });
    }

    /// Back to the world's view as it was: `steer` keeps none of the dungeon's in it.
    pub(super) fn leave_dungeon(&mut self) {
        if std::mem::take(&mut self.dungeon) {
            self.view = self.world.as_ref().and_then(|w| w.view);
        }
    }

    /// The scales the view now shown zooms between, the world's `extent`.
    pub(super) fn zoom_limits(&self, extent: [f32; 4]) -> (f32, f32) {
        if self.dungeon { limits(self.size) } else { view::limits(extent, self.size) }
    }

    /// The middle and half of the longer side of what the dungeon's view shows, while it
    /// is up: what `Indoor::draw_big` draws.
    pub(super) fn dungeon_shows(&self) -> Option<([f32; 2], f32)> {
        let v = self.view.filter(|_| self.dungeon && (self.open || self.stone.on))?;
        Some((v.center, self.size.0.max(self.size.1) as f32 * v.scale / 2.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_close_and_zooms_within_what_is_loaded() {
        for size in [(1920, 1080), (900, 460), (460, 900)] {
            let (lo, hi) = limits(size);
            let at = opening(size, SPAN);
            assert!(lo < at && at < hi, "{size:?}: {lo} {at} {hi}");
            assert!(at < view::MIN_SCALE, "{size:?}: closer than the world's map goes");
            assert!((hi * size.0.max(size.1) as f32 - WIDEST).abs() < 0.1);
        }
    }

    /// The Places list has the other map of here first, for a pad: a press goes to it and
    /// closes the list. The control: where there is no such map the list is as it was.
    #[test]
    fn the_places_list_has_the_other_map_first() {
        crate::settings::testing::reset(false);
        let mut m = Map::default();
        m.size = (1920, 1080);
        let freeport = [25296.0, 15755.0];
        m.player_at = Some(freeport);
        assert_eq!(m.place_rows()[0], places::Row::Here);
        m.indoor.place(0, freeport);
        m.indoor.street_for_test(54.0);
        for (word, city) in [("City Map", true), ("World Map", false), ("City Map", true)] {
            m.toggle_places();
            assert_eq!((m.places.sel, m.place_label(m.place_rows()[0], None).as_str()), (0, word));
            m.places_key(key::CROSS, true);
            assert_eq!((m.dungeon, m.places.open), (city, false));
        }
        crate::settings::testing::reset(false);
    }

    /// In a city's streets, under the open sky, the map turns to the city by itself; World
    /// chosen there holds until the player is out of it; out of it the world's view is back.
    #[test]
    fn a_city_is_offered_in_its_streets() {
        let freeport = [25296.0, 15755.0];
        let mut m = Map { size: (900, 460), player_at: Some(freeport), follow: true, ..Map::default() };
        m.indoor.place(0, freeport);
        m.indoor.street_for_test(54.0);
        assert_eq!((m.dungeon_offer(), m.in_city(), m.indoor.in_dungeon()), (Some(false), true, false));
        let kept = crate::settings::map_dungeon();
        m.follow = false;
        m.keep_dungeon();
        assert!(!m.dungeon, "not while the player looks elsewhere");
        m.follow = true;
        m.keep_dungeon();
        assert_eq!((m.dungeon_offer(), m.view.map(|v| (v.center, v.scale))), (Some(true), Some((freeport, opening(m.size, SPAN)))));
        assert_eq!(crate::settings::map_dungeon(), kept, "the dungeons' choice is as it was");
        m.keep_dungeon();
        assert!(m.dungeon, "still in it");
        m.choose_dungeon(false);
        assert_eq!((m.dungeon_offer(), m.view), (Some(false), None), "the world's view again");
        m.indoor.place(0, freeport);
        m.keep_dungeon();
        assert!(!m.dungeon, "World chosen holds in the city");
        // out of the city and in again: the city by itself
        m.indoor.place(0, [0.0, 0.0]);
        m.indoor.place(0, freeport);
        m.keep_dungeon();
        assert!(m.dungeon, "the city again");
        m.choose_dungeon(false);
        // the control: the same sky in no town
        m.indoor.place(0, [0.0, 0.0]);
        m.indoor.inside_for_test(false);
        assert_eq!((m.dungeon_offer(), m.in_city()), (None, false));
    }

    /// Nothing is offered, and nothing changes, with open sky over the player in no town;
    /// out of the dungeon the world's view is back.
    #[test]
    fn it_is_offered_inside_alone() {
        let mut m = Map { size: (900, 460), player_at: Some([10.0, 20.0]), follow: true, ..Map::default() };
        m.choose_dungeon(true);
        assert_eq!((m.dungeon_offer(), m.dungeon), (None, false), "open sky");
        m.indoor.inside_for_test(true);
        assert_eq!(m.dungeon_offer(), Some(false));
        m.enter_dungeon();
        assert_eq!((m.dungeon_offer(), m.view.map(|v| v.center)), (Some(true), Some([10.0, 20.0])));
        m.keep_dungeon();
        assert!(m.dungeon, "still in it");
        m.indoor.inside_for_test(false);
        m.keep_dungeon();
        assert_eq!((m.dungeon_offer(), m.dungeon, m.view), (None, false, None), "the world's view again");
    }
}

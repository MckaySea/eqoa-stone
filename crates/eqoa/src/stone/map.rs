//! The Stone UI: what it adds to `map/mod.rs`, kept out of the official file.

use super::*;

impl Map {
    /// Find a Place's pick (`extras::finder`): world `world`'s waypoint put at
    /// `at`, as a click on the map puts it, and the map brought to it while
    /// that world's map is up.
    pub fn put_waypoint(&mut self, world: i32, at: [f32; 2]) {
        self.set_waypoint(world, Some(at));
        if self.open && self.world.as_ref().is_some_and(|w| w.index == world) {
            self.follow = false;
            let v = self.view.get_or_insert(View { center: at, scale: places::TOWN_SCALE });
            v.center = at;
            let view = self.view;
            if let Some(w) = self.world.as_mut() {
                w.view = view;
            }
        }
    }
}

//! The Stone UI: what it adds to `pregame/mod.rs`, kept out of the official file.

use super::*;

impl Pregame {
    /// STATION, and CLIENT with `top` up, no server behind either (a fixture's).
    #[cfg(test)]
    pub fn testing_station(&mut self) {
        self.enter(Stage::Station, 0);
    }

    #[cfg(test)]
    pub fn testing_client(&mut self, top: client::Wnd) {
        if self.stage != Stage::Client {
            self.enter(Stage::Client, 0);
        }
        self.client.testing_up(top);
    }
}

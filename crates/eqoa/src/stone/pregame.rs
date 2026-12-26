//! The Stone UI: what it adds to `pregame/mod.rs`, kept out of the official file.

use super::*;

impl Pregame {
    /// The pointer at frame point `p`: STATION's form lights what is under it.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.stage == Stage::Station && self.entering.is_none() {
            self.station.hover(p);
        }
    }

    /// STATION, and CLIENT with `top` up, no server behind either (a fixture's).
    #[cfg(test)]
    pub fn testing_station(&mut self) {
        self.enter(Stage::Station, 0);
    }

    /// The title's menu, as it is past the licence.
    #[cfg(test)]
    pub fn testing_title(&mut self) {
        self.stage = Stage::Setup;
        self.setup.focus = Some(setup::Focus::Title);
    }

    #[cfg(test)]
    pub fn testing_page(&mut self, name: &str) {
        self.station.testing_page(name);
    }

    #[cfg(test)]
    pub fn testing_client(&mut self, top: client::Wnd) {
        if self.stage != Stage::Client {
            self.enter(Stage::Client, 0);
        }
        self.client.testing_up(top);
    }
}

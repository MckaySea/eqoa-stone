//! The Stone UI: what it adds to `pregame/station/mod.rs`, kept out of the official file:
//! the pointer and the keys handed to the login's form (`station_form`).

use super::*;

impl Station {
    #[cfg(test)]
    pub fn testing_page(&mut self, name: &str) {
        self.run.as_mut().expect("up").r.testing_page(name);
    }

    /// The wheel, on a message longer than its panel.
    pub fn scroll(&mut self, lines: f32) {
        if let Some(run) = self.run.as_mut().filter(|r| crate::settings::pc_mode() && r.r.dialog.is_open()) {
            run.r.dialog.scrolled(lines);
        }
    }

    /// The pointer moved to frame point `p`.
    pub fn hover(&mut self, p: [f32; 2]) {
        if let Some(run) = self.run.as_mut() {
            run.r.form.pointer = Some(p);
        }
    }
}

impl Run {
    /// A click the form took.
    pub(super) fn form_click(&mut self, p: [f32; 2]) -> bool {
        self.r.form_up() && {
            self.keyboard = true;
            self.r.form_click(p);
            true
        }
    }
}

//! The Stone UI: what it adds to `groupsearch.rs`, kept out of the official file.

use super::*;

impl GroupSearch {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.editing || self.help_open && self.state < 2 {
            return;
        }
        match self.state {
            // the pane with the keys alone: a click is what changes panes
            0 | 1 if self.pane == 0 => {
                if let Some(f) = self.form_hits.at(p) {
                    self.row = f;
                }
            }
            0 | 1 => {
                if let Some(i) = self.list_hits.at(p) {
                    self.list.sel = i;
                }
            }
            _ => {
                if let Some(c) = self.pick_hits.at(p) {
                    self.cursor = c;
                }
            }
        }
    }
}

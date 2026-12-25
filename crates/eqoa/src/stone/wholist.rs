//! The Stone UI: what it adds to `wholist.rs`, kept out of the official file.

use super::*;

impl OptionList {
    /// The pointer over the popup: the choice under it lit.
    pub fn hover(&mut self, p: [f32; 2]) {
        if let Some(i) = self.hits.at(p).filter(|&i| i >= 0) {
            self.sel = i;
        }
    }
}

impl WhoList {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.options.visible {
            self.options.hover(p);
        } else if let Some(row) = self.hits.at(p).filter(|&row| row >= 0) {
            self.sel = row;
        }
    }
}

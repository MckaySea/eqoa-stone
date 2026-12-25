//! The Stone UI: what it adds to `social.rs`, kept out of the official file.

use super::*;

impl IgnoreList {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.mbox_visible {
            self.mbox.point(p);
        } else if self.menu.visible {
            self.menu.hover(p);
        } else if let Some(row) = self.hits.at(p).filter(|&row| row >= 0) {
            self.sel = row;
        }
    }
}

impl BuddyList {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.mbox_visible {
            self.mbox.point(p);
        } else if self.menu.visible {
            self.menu.hover(p);
        } else if let Some(row) = self.hits.at(p).filter(|&row| row >= 0) {
            self.sel = row;
        }
    }
}

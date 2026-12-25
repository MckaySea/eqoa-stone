//! The Stone UI: what it adds to `questlog.rs`, kept out of the official file.

use super::*;

impl QuestLog {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.boxed {
            self.mbox.point(p);
        } else if let Some(i) = self.hits.at(p).filter(|&i| i >= 0) {
            self.sel = i;
        }
    }
}

//! The Stone UI: what it adds to `faction.rs`, kept out of the official file.

use super::*;

impl FactionWnd {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.mode == 0
            && let Some(i) = self.hits.at(p).filter(|&i| i >= 0)
        {
            self.sel = i;
        }
    }
}

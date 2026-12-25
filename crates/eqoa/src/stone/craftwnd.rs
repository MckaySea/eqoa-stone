//! The Stone UI: what it adds to `craftwnd.rs`, kept out of the official file.

use super::*;

impl RecipeWnd {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        match self.focus {
            Focus::MBox => {
                self.mbox.point(p);
            }
            Focus::Menu => self.menu.hover(p),
            Focus::Main if self.mode < 2 => {
                if let Some(h) = self.hits.at(p).filter(|h| (0..COMP).contains(h)) {
                    self.sel = h;
                }
            }
            _ => {}
        }
    }
}

//! The Stone UI: what it adds to `craftwnd.rs`, kept out of the official file.

use super::*;

/// What a recipe of trade `skill` is listed under, for the pop-up (`floats::craft`).
pub(crate) fn material(vui: &Vui, skill: i32, comp: u8) -> String {
    let w = RecipeWnd { skill, ..Default::default() };
    String::from_utf16_lossy(&w.component_name(vui, i32::from(comp))).trim_matches(['\0', ' ']).to_string()
}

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

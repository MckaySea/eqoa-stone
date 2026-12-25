//! The Stone UI: what it adds to `wndlist.rs`, kept out of the official file.

use super::*;

impl MiniMenu {
    /// The rows' words as the modern PC popup draws them (`skin::menus`).
    pub fn labels(&self, vui: &Vui, menus: &Menus) -> Vec<String> {
        self.rows(menus).iter().map(|&(w, _, _)| row_word(vui, w)).collect()
    }

    /// The pointer over the popup: the row under it lit.
    pub fn hover(&mut self, p: [f32; 2]) {
        if let Some(row) = self.list.row_at(p) {
            self.list.sel = row;
        }
    }
}

//! The Stone UI: what it adds to `dialog.rs`, kept out of the official file.

use super::*;

impl MBox {
    /// The question just asked starts on Yes: what the player has said once already.
    pub fn on_yes(&mut self) {
        self.sel = 0;
    }
}

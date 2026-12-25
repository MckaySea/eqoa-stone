//! The Stone UI: what it adds to `pcwindows.rs`, kept out of the official file.

use super::*;

impl Windows {
    /// Whether the player has moved, sized, zoomed or pinned window `key`.
    pub fn placed(&mut self, key: i32) -> bool {
        self.sync_layouts();
        self.saved.contains_key(&key)
    }
}

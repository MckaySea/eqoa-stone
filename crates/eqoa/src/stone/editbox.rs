//! The Stone UI: what it adds to `editbox.rs`, kept out of the official file.

use super::*;

impl EditBox {
    /// Where the caret is, in characters.
    pub fn caret(&self) -> usize {
        self.cursor.min(self.text.len())
    }

    pub fn put_caret(&mut self, at: usize) {
        self.set_cursor(at as isize);
    }
}

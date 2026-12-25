//! The Stone UI: what it adds to `pointer.rs`, kept out of the official file.

use super::*;

/// The key atlas entry `id` drawn with mirror `flags` is, when it is a button
/// glyph (`skin::window` draws the keyboard's own cap in its place).
pub fn glyph_key(id: i32, flags: u32) -> Option<i32> {
    let k = GLYPHS.iter().find(|g| g.0 == id)?.1;
    Some(match k {
        GlyphKey::Key(k) => k,
        GlyphKey::Vertical => if flags & 2 != 0 { key::UP } else { key::DOWN },
        GlyphKey::Horizontal => if flags & 1 != 0 { key::LEFT } else { key::RIGHT },
    })
}

impl Hits {
    /// The last rectangle drawn for `what`.
    pub fn rect(&self, what: i32) -> Option<[i32; 4]> {
        self.0.iter().rev().find(|h| h.1 == what).map(|h| h.0)
    }
}

impl Glyphs {
    /// These glyphs alone, nothing following them.
    pub fn of(list: Vec<Glyph>) -> Self {
        Glyphs { list, label: None }
    }
}

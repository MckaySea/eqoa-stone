//! The Stone UI: what it adds to `mobwnd.rs`, kept out of the official file.

use super::*;

impl MobWnd {
    /// Whom it is open on, by name, and what the server has said of them.
    pub fn said(&self) -> Option<(&str, Option<&Answer>)> {
        self.wnd.as_ref().map(|w| (w.answer.as_ref().and_then(|a| a.details.as_ref()).map_or(w.name.as_str(), |d| d.name.as_str()), w.answer.as_ref()))
    }
}

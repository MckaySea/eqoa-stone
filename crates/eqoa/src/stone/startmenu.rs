//! The Stone UI: what it adds to `startmenu.rs`, kept out of the official file.

use super::*;

/// How long (ms) a sub-menu a click opened takes no click: the second of a
/// double click is the first's, not the new menu's row under it.
pub(super) const DOUBLE_CLICK_MS: i64 = 220;

impl MainMenu {
    /// The breadcrumbs of the menu that has the focus (tests).
    #[cfg(test)]
    pub(crate) fn test_trail(&self) -> Vec<String> {
        match self.sub.as_ref().filter(|s| s.visible && s.focused()) {
            Some(s) => s.test_trail(),
            None => self.trail.clone(),
        }
    }

    /// The menu put behind its item menu, as choosing Inventory puts it.
    pub fn pass_over(&mut self) {
        self.visible = false;
    }

    /// The rows the menu shows at once: the bars' seven, or the skin's.
    pub(super) fn shown(&self) -> i32 {
        if self.pc_skin { crate::skin::menus::SROWS } else { 7 }
    }

    /// The row under the pointer lit and selected, if there is one.
    pub(super) fn aim_at(&mut self, count: i32) {
        self.hover = self.pointer.filter(|_| self.mouse).and_then(|p| crate::skin::menus::start_row_at(p, count, self.top));
        if let Some(row) = self.hover {
            self.sel = row;
            self.blink_dir = 1;
            self.blink = 1.0;
        }
    }

    /// The selection put on `row` by a key, in view.
    pub(super) fn go(&mut self, row: i32, count: i32, now: i64, cues: &mut Vec<i32>) {
        let row = row.clamp(0, (count - 1).max(0));
        cues.push(if row == self.sel { 9 } else { 11 });
        self.sel = row;
        self.top = self.top.min(row).max(row - self.shown() + 1).max(0);
        self.hover = None;
        self.mouse = false;
        self.blink_dir = 1;
        self.blink = 1.0;
        self.time = now;
    }

    /// An entry's text and whether it is dimmed.
    pub(crate) fn entry_text(vui: &Vui, menus: &Menus, e: &crate::client_image::MenuEntry) -> (String, bool) {
        match menus.labels.get(&(e.msg, e.id)) {
            Some(l) => (String::from_utf16_lossy(&l.text) + &String::from_utf16_lossy(&l.tail), l.dim),
            None => (crate::duel::word(&vui.words, e.word, vui.language), false),
        }
    }

    /// The pointer at frame point `p` (`None`: gone) in the modern PC skin:
    /// the row under it becomes the selection and the hover highlight, and
    /// off every row the selection stays lit (skin).
    pub fn hover(&mut self, p: Option<[f32; 2]>, menus: &Menus) {
        if let Some(s) = self.sub.as_mut().filter(|s| s.visible && s.focused()) {
            s.hover(p, menus);
            return;
        }
        if !self.visible || !self.x48 {
            return;
        }
        (self.pointer, self.mouse) = (p, p.is_some());
        // a click under way keeps its row until it has been taken
        if !self.pc_skin || self.clicked.is_some() {
            return;
        }
        let count = menus.list.get(self.menu).map_or(0, |m| m.entries.len()) as i32;
        self.aim_at(count);
    }

    /// The keys a click at `p` on a breadcrumb is: △ once for each menu back.
    pub fn crumb_at(&self, p: [f32; 2]) -> Vec<i32> {
        if let Some(s) = self.sub.as_ref().filter(|s| s.visible && s.focused()) {
            return s.crumb_at(p);
        }
        if !self.visible || !self.pc_skin {
            return Vec::new();
        }
        vec![crate::pointer::key::TRIANGLE; self.crumbs.at(p).unwrap_or(0).max(0) as usize]
    }

    /// The wheel's `lines` (up positive) in the modern PC skin (skin): the
    /// list scrolls the rows shown instead of moving the selection as the
    /// d-pad's up and down would (a sub-menu's own list while one is open).
    /// True when the PC skin took the wheel.
    pub fn pc_wheel(&mut self, lines: f32, menus: &Menus) -> bool {
        if let Some(s) = self.sub.as_mut().filter(|s| s.visible && s.focused()) {
            return s.pc_wheel(lines, menus);
        }
        if !self.visible || !self.x48 || !self.pc_skin {
            return false;
        }
        let count = menus.list.get(self.menu).map_or(0, |m| m.entries.len()) as i32;
        let rows = if lines > 0.0 { lines.ceil() } else { lines.floor() } as i32;
        let max = (count - crate::skin::menus::SROWS).max(0);
        self.top = (self.top - rows).clamp(0, max);
        self.hover = None;
        self.aim = true;
        true
    }
}

impl StartMenu {
    /// The pointer moved over the focused menu (`None`: gone), for the
    /// modern PC skin's hover highlight.
    pub fn hover(&mut self, p: Option<[f32; 2]>, menus: &Menus) {
        if self.visible {
            self.main.hover(p, menus);
        }
    }

    /// A click on a breadcrumb (`MainMenu::crumb_at`).
    pub fn crumb_at(&self, p: [f32; 2]) -> Vec<i32> {
        if self.visible { self.main.crumb_at(p) } else { Vec::new() }
    }

    /// The wheel's `lines` on the modern PC menu (`MainMenu::pc_wheel`).
    pub fn pc_wheel(&mut self, lines: f32, menus: &Menus) -> bool {
        self.visible && self.main.pc_wheel(lines, menus)
    }
}

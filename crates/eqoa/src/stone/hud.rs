//! The Stone UI: what it adds to `hud.rs`, kept out of the official file.

use super::*;

impl Hud {
    /// Where an icon of the Icon Bar was drawn.
    pub fn icon_at(&self, i: crate::iconbar::Icon) -> Option<[f32; 4]> {
        let n = self.picks.iter().position(|&p| p == Pick::Icon(i))?;
        self.hits.rect(n as i32).map(|r| r.map(|v| v as f32))
    }

    /// The effect under the mouse named in the modern skin, on a card under its icon,
    /// over it where the screen ends first: its name and its time left.
    pub fn draw_fx_tip(&mut self, r: &mut UiRaster) {
        let Some((cell, name, left)) = self.fx_tip.take() else { return };
        let Some(mut c) = crate::extras::canvas::Canvas::new(r) else { return };
        let left = crate::buffwnd::time_text(left);
        let tw = if left.is_empty() { 0.0 } else { c.width(0.58, &left) + 10.0 };
        let (w, h) = (c.bold_width(0.60, &name) + tw + 18.0, 21.0);
        let [x0, y0, x1, y1] = c.screen();
        let x = ((cell[0] + cell[2] - w) / 2.0).min(x1 - 4.0 - w).max(x0 + 4.0);
        let y = if cell[3] + 3.0 + h <= y1 - 4.0 { cell[3] + 3.0 } else { (cell[1] - 3.0 - h).max(y0 + 4.0) };
        crate::floats::pane::card(&mut c, [x, y, w, h], 5.0);
        c.bold(x + 9.0, y + 3.2, 0.60, crate::skin::paint::GOLD, &name);
        c.right(x + w - 9.0, y + 3.6, 0.58, crate::skin::paint::WHITE, &left);
    }
}

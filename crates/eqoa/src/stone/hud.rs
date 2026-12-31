//! The Stone UI: what it adds to `hud.rs`, kept out of the official file.

use super::*;

impl Hud {
    /// Where an icon of the Icon Bar was drawn.
    pub fn icon_at(&self, i: crate::iconbar::Icon) -> Option<[f32; 4]> {
        let n = self.picks.iter().position(|&p| p == Pick::Icon(i))?;
        self.hits.rect(n as i32).map(|r| r.map(|v| v as f32))
    }

    /// Where the Group Finder's icon was drawn.
    pub fn finder_at(&self) -> Option<[f32; 4]> {
        let n = self.picks.iter().position(|&p| p == Pick::GroupFinder)?;
        self.hits.rect(n as i32).map(|r| r.map(|v| v as f32))
    }

    /// Where `what` was drawn, for a test's click.
    #[cfg(test)]
    pub(crate) fn testing_place(&self, what: Pick) -> Option<[f32; 4]> {
        let n = self.picks.iter().rposition(|&p| p == what)?;
        self.hits.rect(n as i32).map(|r| r.map(|v| v as f32))
    }

    /// One-Handed Mode's buttons in the skin (`skin::hand`), at the left of the PC
    /// interface: the quests and the item bars are down its right side. False where the
    /// interface is the game's own.
    pub(super) fn hand_in_skin(&mut self, ui: &mut UiRaster, v: &crate::onehand::View) -> bool {
        if !crate::settings::pc_mode() || !crate::skin::menus::ready(ui) {
            return false;
        }
        let was = (ui.ui.anchor, ui.ui.vertical);
        ui.ui.vertical = Vertical::Middle;
        if !v.strip.is_empty() || v.cue.is_some() {
            ui.ui.anchor = Anchor::Left;
            let mark = crate::hudlayout::begin(ui.ui, Piece::OneHand);
            for (at, press) in crate::skin::hand::strip(ui, v, true, crate::onehand::current().size) {
                self.note(ui, at, Pick::OneHand(press));
            }
            crate::hudlayout::end(ui.ui, mark);
        }
        if let Some(m) = &v.menu {
            ui.ui.anchor = Anchor::Middle;
            for (at, press) in crate::skin::hand::menu(ui, m) {
                self.note(ui, at, Pick::OneHand(press));
            }
        }
        (ui.ui.anchor, ui.ui.vertical) = was;
        true
    }

    /// The effect under the mouse named in the modern skin, on a card under its icon,
    /// over it where the screen ends first: its name and its time left. What is said of a
    /// whole frame stands beside it, clear of the ones under it.
    pub fn draw_fx_tip(&mut self, r: &mut UiRaster) {
        let Some((cell, name, left)) = self.fx_tip.take() else { return };
        let Some(mut c) = crate::extras::canvas::Canvas::new(r) else { return };
        let left = crate::buffwnd::time_text(left);
        let tw = if left.is_empty() { 0.0 } else { c.width(0.58, &left) + 10.0 };
        let (w, h) = (c.bold_width(0.60, &name) + tw + 18.0, 21.0);
        let [x0, y0, x1, y1] = c.screen();
        let x = ((cell[0] + cell[2] - w) / 2.0).min(x1 - 4.0 - w).max(x0 + 4.0);
        let y = if cell[3] + 3.0 + h <= y1 - 4.0 { cell[3] + 3.0 } else { (cell[1] - 3.0 - h).max(y0 + 4.0) };
        let frame = cell[2] - cell[0] > 3.0 * (cell[3] - cell[1]);
        // the pet's card has its buttons beside it and its mover over it: over them
        let pet = crate::hudlayout::drawn(crate::hudlayout::Piece::Pet).is_some_and(|p| (cell[0] - p[0]).abs() < 3.0 && (cell[1] - p[1]).abs() < 3.0);
        let (x, y) = if pet {
            let up = cell[1] - 13.0 - h;
            (x, if up >= y0 + 4.0 { up } else { cell[3] + 3.0 })
        } else if frame {
            let after = cell[2] + 4.0;
            let x = if after + w <= x1 - 4.0 { after } else { (cell[0] - 4.0 - w).max(x0 + 4.0) };
            (x, ((cell[1] + cell[3] - h) / 2.0).min(y1 - 4.0 - h).max(y0 + 4.0))
        } else {
            (x, y)
        };
        crate::floats::pane::card(&mut c, [x, y, w, h], 5.0);
        c.bold(x + 9.0, y + 3.2, 0.60, crate::skin::paint::GOLD, &name);
        c.right(x + w - 9.0, y + 3.6, 0.58, crate::skin::paint::WHITE, &left);
    }
}

//! The Stone UI: what it adds to `classmastery.rs`, kept out of the official file.

use super::*;

impl ClassMastery {
    /// Rank `id` bought, and every rank after it that the points pay for (`Run`):
    /// the first one's request. The pop-up's (`floats::mastery`).
    pub fn buy_all(&mut self, part: &mut Part, id: i32, now: i64) -> Option<Vec<u8>> {
        let ids = buy_all_plan(&part.skills, id, part.m.x0c);
        let m = part.send02(id)?;
        if ids.len() > 1 && ids[0] == id {
            self.run = Some(Run::new(part, ids, now));
        }
        Some(m)
    }

    /// Whether a run of purchases is under way.
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        match self.focus {
            Focus::Main if !self.busy && self.hits.at(p).is_none() => {
                let list = if self.column == 0 { &mut self.owned } else { &mut self.available };
                if let Some(i) = list.line_at(p).filter(|&i| i != list.sel) {
                    list.set_sel(i);
                }
            }
            _ => {}
        }
    }
}

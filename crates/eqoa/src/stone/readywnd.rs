//! The Stone UI: what it adds to `readywnd.rs`, kept out of the official file. The ready
//! check as a card in the skin, over the loot rolls' (`stone/rollwnd.rs`): who asks, Yes
//! and No, and the time left.

use super::*;
use crate::skin::paint::{self, GOLD, WHITE};
use crate::skin::rolls::{self, H as TALL, Look, PAD, W as WIDE};
use crate::ui::UiRaster;

impl Ready {
    /// The game's own strip is what is drawn.
    pub fn plain(&mut self) {
        self.area = None;
    }

    /// The card at `now` (the session's clock), the mouse at `p` of the piece's own
    /// points. False without the skin's shapes.
    pub fn draw_card(&mut self, r: &mut UiRaster, now: i64, p: Option<[f32; 2]>) -> bool {
        let Some((font, white, _)) = paint::fonts(r) else { return false };
        self.hits.clear();
        let at = rolls::corner(0);
        self.area = Some([at[0], at[1], at[0] + WIDE, at[1] + TALL]);
        let Some(o) = self.open.as_ref() else { return true };
        rolls::card(r, white, at, self.focused);
        let [x, y] = [(at[0] + PAD) as f32, at[1] as f32];
        let room = (WIDE - 2 * PAD) as f32;
        if crate::skin::stone::on() { paint::name(r, x, y + 3.4, 0.68, GOLD, "Are you ready?") } else { paint::text(r, font, x, y + 3.4, 0.68, GOLD, "Are you ready?") }
        let who = if o.asker.trim().is_empty() { "Ready check".to_string() } else { format!("{} is asking", o.asker.trim()) };
        let who = paint::fit(&r.ui, font, 0.52, &who, room);
        paint::text(r, font, x, y + 18.2, 0.52, WHITE, &who);
        for (c, label) in CHOICES.iter().enumerate() {
            let b = rolls::place(at, c, 2);
            let lit = (self.focused && c == self.choice) || p.is_some_and(|p| rolls::has(b, p));
            rolls::button(r, b, label, Look { first: c == 0, lit, ..Default::default() });
            self.hits.push((b, c));
        }
        let left = (o.ends - now).clamp(0, o.length);
        let secs = o.seconds(now);
        rolls::time(r, at, secs, left as f32 / o.length.max(1) as f32, secs <= 10, paint::HP);
        true
    }
}

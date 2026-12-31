//! What an ability on the bars is, said while the mouse rests on it: the card its row in
//! the abilities' window has (`book::facts`), over the bars and clear of their handles,
//! with its key and what keeps it from being used now. The official client's box for it
//! (`Play::draw_gem_tooltip`) is not drawn. A child of `play`.

use super::Play;
use crate::floats::Tip;
use crate::hudlayout::{Beyond, Piece, drawn};
use crate::skin::paint::{GOLD, WHITE};

/// How long the mouse rests on the bars before the card comes, and how long it may be off
/// them (between two slots) and still have it at once (ms).
const REST: i64 = 260;
const GAP: i64 = 220;
/// Room over the bars for the handle that moves them.
const CLEAR: f32 = 13.0;

/// When the card is up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rest {
    /// since when the mouse is on the bars, and when it was last on an ability
    since: Option<i64>,
    seen: i64,
    /// the slot clicked: nothing is said of it until the mouse has been off it
    quiet: Option<i64>,
    pub up: bool,
}

impl Rest {
    /// The mouse on the ability in slot `over`, or on none, at `now` ms; a button down.
    pub fn step(&mut self, now: i64, over: Option<i64>, pressed: bool) {
        let Some(slot) = over else {
            if now - self.seen > GAP {
                self.since = None;
            }
            (self.up, self.quiet) = (false, None);
            return;
        };
        let since = *self.since.get_or_insert(now);
        self.seen = now;
        if pressed {
            self.quiet = Some(slot);
        } else if self.quiet != Some(slot) {
            self.quiet = None;
        }
        self.up = self.quiet.is_none() && now - since >= REST;
    }
}

/// The row of the Controls page that slot `n` of the bars is.
fn row_of(n: i64) -> String {
    if n < 20 { format!("bar{}_slot{}", n / 5 + 1, n % 5 + 1) } else { format!("pcbar{}_slot{}", (n - 20) / 10 + 3, (n - 20) % 10 + 1) }
}

impl Play {
    /// The ability on the bars the mouse is on, with nothing over it, and where it is.
    fn under_mouse(&self) -> Option<(i64, [f32; 2])> {
        let f = self.extras.pointer?;
        let free = crate::settings::pc_mode() && !self.floats.covers(f) && !self.links.covers(f) && !self.extras_over() && self.floats.carry.is_none() && self.floats.hold.is_none() && !self.is_dead();
        free.then(|| self.bar_ability(self.hud_size)).flatten().map(|slot| (slot, f))
    }

    pub(super) fn draw_bar_tip(&mut self, vui: &vi::ui::Vui, r: &mut crate::ui::UiRaster, now: i64) {
        let over = self.under_mouse();
        let pressed = self.bar_pressed();
        self.extras.rest.step(now, over.map(|o| o.0), pressed);
        // the lock and a row's x
        if let Some((c, title, words)) = self.hud_menus.bar_button_said(crate::settings::bars_locked()).filter(|_| crate::settings::pc_mode()) {
            let b = Beyond::of(self.hud_size);
            let on = |x: i32, y: i32| crate::hudlayout::frame_point(Piece::SpellBars, [x as f32, y as f32], b);
            let (p, q) = (on(c[0], c[1]), on(c[2], c[3]));
            let t = Tip { title, ink: GOLD, lines: vec![(words.to_string(), WHITE)], ..Default::default() };
            // over the bars and the lock, not on the abilities
            let bars = drawn(Piece::SpellBars).unwrap_or([p[0], p[1], q[0], q[1]]);
            let foot = self.hud_menus.lock_hit.map_or(p[1], |l| on(l[0], l[1])[1]).min(p[1]).min(bars[1]);
            return super::floatsplay::tip_over(r, &t, (p[0] + q[0]) / 2.0, foot - 4.0, bars[3].max(q[1]) + 4.0, b.screen());
        }
        let Some((slot, f)) = over.filter(|_| self.extras.rest.up) else { return };
        let Some(a) = self.gem_in_slot(slot) else { return };
        let key = super::row_key(&row_of(slot));
        let mut lines = crate::floats::book::facts(vui, a, key.as_deref());
        // what keeps it from being used now, as its slot's wash has it
        let (far, poor) = self.hud_menus.cues.get(&a.id).copied().unwrap_or_default();
        let wait = self.hud_menus.cooldowns.left(a.id).map(|l| (l.1 + 999) / 1000);
        let mut not = Vec::new();
        if let Some(s) = wait {
            not.push((format!("Ready in {}", crate::floats::book::time(s)), GOLD));
        }
        if poor {
            not.push(("Not enough power".to_string(), [0.50, 0.70, 1.0, 1.0]));
        }
        if far {
            not.push(("Your target is out of range".to_string(), [1.0, 0.44, 0.38, 1.0]));
        }
        if !not.is_empty() {
            lines.push((String::new(), WHITE));
            lines.append(&mut not);
        }
        if !a.desc.trim().is_empty() {
            lines.push((String::new(), WHITE));
            lines.push((a.desc.trim().to_string(), WHITE));
        }
        let t = Tip { title: a.name.trim().to_string(), ink: GOLD, lines, foot: "Click to use, hold to move", ..Default::default() };
        let bars = drawn(Piece::SpellBars).unwrap_or([f[0], f[1] - 12.0, f[0], f[1] + 12.0]);
        let screen = Beyond::of(self.hud_size).screen();
        super::floatsplay::tip_over(r, &t, f[0], bars[1] - CLEAR, bars[3] + CLEAR, screen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The card comes once the mouse has rested on the bars, goes along from one slot to
    /// the next, and stays away from the one clicked until the mouse has been off it.
    #[test]
    fn the_card_waits_and_a_click_puts_it_away() {
        let mut r = Rest::default();
        r.step(1000, Some(3), false);
        assert!(!r.up);
        r.step(1000 + REST - 1, Some(3), false);
        assert!(!r.up);
        r.step(1000 + REST, Some(3), false);
        assert!(r.up);
        r.step(1300, None, false);
        assert!(!r.up);
        r.step(1400, Some(4), false);
        assert!(r.up, "on to the next: at once");
        r.step(1410, Some(4), true);
        assert!(!r.up);
        r.step(3000, Some(4), false);
        assert!(!r.up, "just used");
        r.step(3010, Some(5), false);
        assert!(r.up);
        r.step(3020, Some(4), false);
        assert!(r.up);
        r.step(3030, None, false);
        r.step(3030 + GAP + 1, None, false);
        r.step(3300, Some(4), false);
        assert!(!r.up, "come back later: it rests again");
    }

    #[test]
    fn a_slot_has_its_row() {
        assert_eq!([0, 4, 5, 19, 20, 29, 30, 39].map(row_of), ["bar1_slot1", "bar1_slot5", "bar2_slot1", "bar4_slot5", "pcbar3_slot1", "pcbar3_slot10", "pcbar4_slot1", "pcbar4_slot10"].map(String::from));
        for n in 0..40 {
            assert!(crate::binds::row_named(&row_of(n)).is_some(), "{n}");
        }
    }
}

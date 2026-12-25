//! Training: the seven stats points are spent on, how far each can go, and the ones
//! that come of them. What may be spent, and what is sent, is the trainer's
//! (`trainer`).

use super::pane::{FOOT_BUTTON, MUTED, Pane};
use super::Act;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::trainer::{self, Data};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a point onto a stat or off it, or as many as go
    Add(usize, i32),
    /// one of the seven looked at (0..), or of what comes of them (10..)
    Look(usize),
    Train,
    Clear,
}

#[derive(Default)]
pub struct Training {
    pub add: [i32; 7],
    /// sent, and since when it is waited for
    pub sent: Option<i64>,
}

const GREEN: [f32; 4] = [0.45, 0.86, 0.46, 1.0];
const ROW: f32 = 21.0;

/// Its room.
pub const ROOM: [f32; 2] = [420.0, 15.5 + 7.0 * ROW + 5.0 + 34.0 + FOOT_BUTTON];

impl Training {
    pub fn spent(&self) -> i32 {
        self.add.iter().sum()
    }

    /// The points taken, or new ones come: nothing spent of them yet.
    pub fn begin(&mut self) {
        *self = Training::default();
    }

    /// `d` points onto stat `i` (or off it), as many of them as may be.
    pub fn put(&mut self, d: &Data, i: usize, by: i32) -> bool {
        if self.sent.is_some() {
            return false;
        }
        let mut did = false;
        for _ in 0..by.abs() {
            let k = by.signum();
            if (k > 0 && self.spent() >= d.p40) || (k < 0 && self.add[i] == 0) || (k > 0 && d.base[i] + self.add[i] + 1 > trainer::stat_cap(d.p44, d.bonuses, -1)) {
                break;
            }
            self.add[i] += k;
            did = true;
        }
        did
    }

    pub fn draw(&self, p: &mut Pane, d: &Data, word: &dyn Fn(i32) -> String) {
        let w = 250.0;
        let foot = p.h - FOOT_BUTTON;
        p.section(0.0, 0.0, w, "Your stats");
        let left = d.p40 - self.spent();
        for (i, &(stat, caption)) in trainer::STATS.iter().enumerate() {
            let y = 15.5 + i as f32 * ROW;
            let at = [0.0, y, w, ROW];
            let on = p.row(at, i, false);
            p.hit(at, Act::Train(Do::Look(i)));
            // those the class lives by
            let own = d.highlighted(stat);
            if own {
                p.shape(Shape::Round, [4.0, y + ROW / 2.0 - 1.8, 3.6, 3.6], 1.8, GOLD);
            }
            let name = p.fit(0.58, &word(caption), 74.0);
            p.text(12.0, y + ROW / 2.0 - 6.7, 0.58, if on || own { GOLD } else { WHITE }, &name);
            let (now, cap) = (d.cur[stat as usize] + self.add[i], d.cap(stat));
            // how far it is
            let bar = [88.0, y + ROW / 2.0 - 3.0, 66.0, 6.0];
            p.rect([bar[0] - 0.7, bar[1] - 0.7, bar[2] + 1.4, bar[3] + 1.4], [0.0, 0.0, 0.0, 0.9]);
            let t = |v: i32| (v as f32 / cap.max(1) as f32).clamp(0.0, 1.0);
            let was = d.cur[stat as usize];
            p.rect([bar[0], bar[1], bar[2] * t(now), bar[3]], GREEN);
            p.rect([bar[0], bar[1], bar[2] * t(was), bar[3]], [0.82, 0.60, 0.20, 1.0]);
            p.rect([bar[0], bar[1], bar[2] * t(now), 1.8], [1.0, 1.0, 1.0, 0.20]);
            let s = trainer::stat_text(now, cap);
            p.right(206.0, y + ROW / 2.0 - 6.2, 0.54, if self.add[i] > 0 { GREEN } else { WHITE }, &s);
            let may = self.sent.is_none();
            for (x, k, s) in [(211.0, -1, "-"), (231.0, 1, "+")] {
                let r = [x, y + 2.5, 17.0, ROW - 5.0];
                let ok = may && if k < 0 { self.add[i] > 0 } else { left > 0 && d.base[i] + self.add[i] < trainer::stat_cap(d.p44, d.bonuses, -1) };
                if ok {
                    p.button(r, s, false, Act::Train(Do::Add(i, k)));
                } else {
                    p.idle(r, s);
                }
            }
        }
        let y = 15.5 + 7.0 * ROW + 6.0;
        p.rect([0.0, y, w, 24.0], [0.0, 0.0, 0.0, 0.30]);
        let (say, ink) = match (self.sent, left, d.p40) {
            (Some(_), ..) => ("Training...".to_string(), DIM),
            (_, _, n) if n <= 0 => ("You have no points to spend yet.".to_string(), DIM),
            (_, 0, _) => ("Every point is placed.".to_string(), WHITE),
            (_, 1, _) => ("1 point left to spend".to_string(), GOLD),
            (_, n, _) => (format!("{n} points left to spend"), GOLD),
        };
        p.middle([0.0, y, w, 24.0], 0.60, ink, &say);
        // what comes of them
        let (x, rw) = (w + 14.0, p.w - w - 14.0);
        p.section(x, 0.0, rw, "What they give you");
        for (i, &(stat, caption)) in trainer::DETAILS.iter().enumerate() {
            let at = [x, 15.5 + i as f32 * 18.0, rw, 18.0];
            let on = p.row(at, i, false);
            p.hit(at, Act::Train(Do::Look(10 + i)));
            let v = Data::derived(d.cur, stat).to_string();
            let vw = p.width(0.54, &v);
            let name = p.fit(0.54, &word(caption), rw - vw - 16.0);
            p.text(x + 5.0, at[1] + 2.8, 0.54, if on { GOLD } else { DIM }, &name);
            p.right(x + rw - 5.0, at[1] + 2.8, 0.54, WHITE, &v);
        }
        p.rule(0.0, foot - 4.0, p.w);
        let n = self.spent();
        let go = n > 0 && self.sent.is_none();
        let say = if n == 1 { "Train 1 Point".to_string() } else if n > 0 { format!("Train {n} Points") } else { "Train".to_string() };
        p.buttons(foot, &[("Start Over".into(), false, go.then_some(Act::Train(Do::Clear)))], &[(say, true, go.then_some(Act::Train(Do::Train)))]);
        let _ = MUTED;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points go on only while there are some and under the cap, and come off only
    /// where they were put; none while they are out.
    #[test]
    fn points_are_placed_as_the_trainer_allows() {
        let mut base = [10; 29];
        base[2] = 11;
        let inv = net::dump::ItemList::default();
        let d = Data { name: "X", class: 0, race: 0, level: 1, base: &base, cur: &base, p40: 5, p44: 12, mastery: &[0; 29], bonuses: &[0; 7], inv: &inv, slot_words: &[] };
        let mut t = Training::default();
        assert!(!t.put(&d, 0, -1), "nothing there to take");
        assert!(t.put(&d, 0, 10) && t.add[0] == 2, "to the cap");
        assert!(t.put(&d, 2, 10) && t.add[2] == 1);
        assert!(t.put(&d, 1, 10) && t.add[1] == 2 && t.spent() == 5);
        assert!(!t.put(&d, 3, 1), "none left");
        assert!(t.put(&d, 1, -1) && t.add[1] == 1);
        t.sent = Some(1);
        assert!(!t.put(&d, 1, -1));
        assert_eq!(trainer::train_stats(&t.add, d.p40).map(|m| m.len() > 2), Some(true));
    }
}

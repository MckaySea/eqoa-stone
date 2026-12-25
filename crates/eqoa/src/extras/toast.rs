//! Pop-up Notices: a card at the top of the screen for what is picked up, a
//! level, mail and the quests, up to four at once, each a few seconds, the same
//! again counted on the one that is up. The chat has the same words as before.

use super::canvas::Canvas;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// an item's icon
    Item(i32),
    Level,
    Mail,
    Quest,
    Done,
    Place,
}

#[derive(Clone, Debug)]
struct Toast {
    kind: Kind,
    head: String,
    text: String,
    count: i64,
    born: i64,
    /// its place down the stack, eased
    y: f32,
}

const LIFE_MS: i64 = 4200;
const IN_MS: f32 = 180.0;
const OUT_MS: f32 = 320.0;
const MOST: usize = 4;
const WAITING: usize = 24;
const W: f32 = 196.0;
const H: f32 = 34.0;
const STEP: f32 = 39.0;

#[derive(Default)]
pub struct Toasts {
    list: Vec<Toast>,
    now: i64,
}

impl Toasts {
    pub fn push(&mut self, kind: Kind, head: &str, text: &str, count: i64) {
        if text.trim().is_empty() || !crate::settings::client().notices {
            return;
        }
        let up = self.now;
        if let Some(t) = self.list.iter_mut().find(|t| t.head == head && t.text == text && (up - t.born) < LIFE_MS - OUT_MS as i64) {
            t.count += count.max(1);
            t.born = t.born.max(up - IN_MS as i64 - 1);
            return;
        }
        if self.list.len() < WAITING {
            let y = self.list.len().min(MOST) as f32 * STEP;
            self.list.push(Toast { kind, head: head.into(), text: text.trim().into(), count: count.max(1), born: up, y });
        }
    }

    /// The clock on: with `held` (a full page over the world) the cards wait,
    /// and those past the four up wait for a place.
    pub fn step(&mut self, now: i64, held: bool) {
        let dt = (now - self.now).clamp(0, 1000);
        // the clock's first look, or one after it stopped: nothing is older for it
        let leap = now - self.now - dt;
        self.now = now;
        for (i, t) in self.list.iter_mut().enumerate() {
            t.born += leap;
            if held || i >= MOST {
                t.born += dt;
            }
            let to = i as f32 * STEP;
            t.y += (to - t.y) * (dt as f32 / 90.0).min(1.0);
        }
        self.list.retain(|t| now - t.born < LIFE_MS);
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    #[cfg(test)]
    pub fn shown(&self) -> Vec<(String, i64)> {
        self.list.iter().map(|t| (t.text.clone(), t.count)).collect()
    }

    /// The cards, the first `top` points down the frame.
    pub fn draw(&self, c: &mut Canvas, top: f32) {
        for t in self.list.iter().take(MOST) {
            let age = (self.now - t.born) as f32;
            let come = (age / IN_MS).clamp(0.0, 1.0);
            let come = 1.0 - (1.0 - come).powi(3);
            let go = ((LIFE_MS as f32 - age) / OUT_MS).clamp(0.0, 1.0);
            c.alpha = come.min(go);
            let (x, y) = (320.0 - W / 2.0, c.screen()[1] + top + t.y - (1.0 - come) * 12.0);
            let tint = match t.kind {
                Kind::Item(_) => [0.42, 0.62, 0.95, 1.0],
                Kind::Level => GOLD,
                Kind::Mail => [0.62, 0.52, 0.95, 1.0],
                Kind::Quest => [0.95, 0.66, 0.28, 1.0],
                Kind::Done => [0.40, 0.80, 0.50, 1.0],
                Kind::Place => [0.40, 0.78, 0.92, 1.0],
            };
            c.card([x, y, W, H], 7.0);
            c.shape(Shape::Right, [x + 1.5, y + 2.0, 74.0, H - 4.0], 0.0, [tint[0], tint[1], tint[2], 0.18]);
            c.shape(Shape::Round, [x + 3.0, y + 6.0, 2.4, H - 12.0], 1.2, tint);
            let mut tx = x + 42.0;
            let badge = match t.kind {
                Kind::Item(icon) => {
                    // the list's icon, 114 by 44
                    let at = [x + 10.0, y + 5.5, 59.6, 23.0];
                    if c.icon(icon, at, [114.0, 44.0]) {
                        tx = x + 76.0;
                        None
                    } else {
                        Some("+")
                    }
                }
                Kind::Level => Some("\u{203a}"),
                Kind::Mail => Some("@"),
                Kind::Quest => Some("!"),
                Kind::Done => Some("?"),
                Kind::Place => Some(""),
            };
            if let Some(s) = badge {
                c.shape(Shape::Round, [x + 12.0, y + 6.0, 22.0, 22.0], 11.0, [tint[0] * 0.30, tint[1] * 0.30, tint[2] * 0.30, 1.0]);
                c.shape(Shape::Ring, [x + 12.0, y + 6.0, 22.0, 22.0], 11.0, tint);
                if t.kind == Kind::Level {
                    // an arrow up
                    let (cx, cy) = (x + 23.0, y + 17.0);
                    c.poly([[cx - 5.0, cy + 1.0], [cx, cy - 5.5], [cx + 5.0, cy + 1.0], [cx, cy + 1.0]], tint);
                    c.rect([cx - 1.6, cy, 3.2, 5.5], tint);
                } else if t.kind == Kind::Place {
                    // the map's waypoint, a diamond
                    let (cx, cy) = (x + 23.0, y + 17.0);
                    c.poly([[cx, cy - 6.0], [cx + 6.0, cy], [cx, cy + 6.0], [cx - 6.0, cy]], tint);
                } else {
                    let w = c.bold_width(0.76, s);
                    c.bold(x + 23.0 - w / 2.0, y + 8.6, 0.76, tint, s);
                }
            }
            let mut right = x + W - 10.0;
            if t.count > 1 {
                let s = format!("x{}", t.count);
                let w = c.width(0.66, &s);
                c.text(right - w, y + 10.0, 0.66, GOLD, &s);
                right -= w + 6.0;
            }
            c.text(tx, y + 4.0, 0.50, DIM, &t.head);
            let s = c.fit_bold(0.68, &t.text, right - tx);
            c.bold(tx, y + 14.4, 0.68, WHITE, &s);
        }
        c.alpha = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same again is counted, a fifth waits its turn, a page over the world
    /// holds them all, and each goes after its time.
    #[test]
    fn notices_count_wait_and_go() {
        crate::settings::testing::reset(false);
        let mut t = Toasts::default();
        t.step(1000, false);
        t.push(Kind::Item(3), "Picked up", "Bat Wing", 2);
        t.push(Kind::Item(3), "Picked up", "Bat Wing", 1);
        assert_eq!(t.shown(), [("Bat Wing".to_string(), 3)]);
        for n in ["a", "b", "c", "d"] {
            t.push(Kind::Quest, "Quest", n, 1);
        }
        t.push(Kind::Quest, "Quest", "  ", 1);
        assert_eq!(t.shown().len(), 5);
        // held behind a page: a minute goes by
        for k in 1..=60 {
            t.step(1000 + k * 1000, true);
        }
        assert_eq!(t.shown().len(), 5);
        let mut now = 61_000;
        for _ in 0..(LIFE_MS / 100 + 1) {
            now += 100;
            t.step(now, false);
        }
        assert_eq!(t.shown(), [("d".to_string(), 1)], "the fifth has its place now");
        for _ in 0..(LIFE_MS / 100 + 1) {
            now += 100;
            t.step(now, false);
        }
        assert!(t.shown().is_empty());
        let c = crate::settings::client();
        crate::settings::set_client(c.stone_with(|s| s.notices = false));
        t.push(Kind::Mail, "Mail", "Ann", 1);
        assert!(t.shown().is_empty(), "off");
        crate::settings::testing::reset(false);
    }
}

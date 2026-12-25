//! The player's health where it can be felt: the screen's edges glow red under
//! Low Health Warning's percent, breathing faster the less is left; and a health
//! bar's trail (Smooth Health Bars): what it just lost stays on it a moment, then
//! runs down to what is left.

use super::canvas::Canvas;
use crate::skin::shape::Shape;
use std::cell::RefCell;
use std::collections::HashMap;

/// Low Health Warning's steps, in percent; 0 is Off.
pub const STEPS: [u8; 6] = [0, 15, 20, 30, 40, 50];

pub fn step(now: u8, d: i32) -> u8 {
    let i = STEPS.iter().position(|&s| s == now).unwrap_or(3) as i32;
    STEPS[(i + d.signum()).rem_euclid(STEPS.len() as i32) as usize]
}

pub fn name(v: u8) -> String {
    if v == 0 { "Off".to_string() } else { format!("Under {v}%") }
}

/// Whose bar a trail is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Whose {
    Me,
    Target(u32),
    Member(u32),
    Pet,
}

/// How long a loss stays before it runs down, and how fast it does (of the
/// whole bar a second).
const HOLD_MS: i64 = 260;
const RUN: f32 = 0.85;

#[derive(Clone, Copy, Debug)]
struct Trail {
    at: f32,
    last: f32,
    held: i64,
    seen: i64,
}

thread_local! {
    static TRAILS: RefCell<HashMap<Whose, Trail>> = RefCell::new(HashMap::new());
}

#[derive(Default)]
pub struct Vitals {
    /// The glow's strength, eased.
    glow: f32,
    under: bool,
    now: i64,
}

/// How far the trail of `whose` bar reaches, its health now `frac` of the
/// whole, at `now` ms: `frac` itself when there is none.
pub fn trail(whose: Whose, frac: f32, now: i64) -> f32 {
    let frac = if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 };
    if !crate::settings::client().smooth_bars {
        return frac;
    }
    TRAILS.with(|trails| {
        let mut trails = trails.borrow_mut();
        let t = trails.entry(whose).or_insert(Trail { at: frac, last: frac, held: now, seen: now });
        // a bar not drawn for a while starts again
        if now - t.seen > 1500 || now < t.seen {
            *t = Trail { at: frac, last: frac, held: now, seen: now };
        }
        let dt = (now - t.seen) as f32 / 1000.0;
        t.seen = now;
        if frac < t.last - 0.002 {
            t.held = now;
        }
        t.last = frac;
        if frac >= t.at {
            t.at = frac;
        } else if now - t.held > HOLD_MS {
            t.at = (t.at - RUN * dt).max(frac);
        }
        t.at
    })
}

/// The trails of bars gone a while let go.
pub fn tidy(now: i64) {
    TRAILS.with(|t| t.borrow_mut().retain(|_, t| (now - t.seen).abs() < 10_000));
}

impl Vitals {
    /// The warning for `hp` of `max` at `now`: whether it just went under (the
    /// sound's moment).
    pub fn low(&mut self, hp: i32, max: i32, now: i64) -> bool {
        let limit = crate::settings::client().low_health;
        let frac = if max > 0 { hp as f32 / max as f32 } else { 1.0 };
        let under = limit > 0 && hp > 0 && max > 0 && frac * 100.0 < limit as f32;
        let dt = ((now - self.now).clamp(0, 100)) as f32 / 1000.0;
        self.now = now;
        // stronger the nearer to nothing
        let want = if under { 0.45 + 0.55 * (1.0 - frac * 100.0 / limit as f32) } else { 0.0 };
        self.glow += (want - self.glow) * (dt * 5.0).min(1.0);
        if !under && self.glow < 0.01 {
            self.glow = 0.0;
        }
        let just = under && !self.under;
        self.under = under;
        just
    }

    pub fn draw(&self, c: &mut Canvas) {
        if self.glow <= 0.0 {
            return;
        }
        // a breath: 1.1 s at the limit, 0.6 s near nothing
        let period = 1100.0 - 500.0 * self.glow;
        let t = (self.now as f64 % period as f64) as f32 / period;
        let beat = 0.72 + 0.28 * (t * std::f32::consts::TAU).cos();
        let a = self.glow * beat;
        let [x0, y0, x1, y1] = c.screen();
        let (w, h) = (x1 - x0 + 2.0, y1 - y0 + 2.0);
        let (x0, y0) = (x0 - 1.0, y0 - 1.0);
        let red = [0.86, 0.06, 0.07, 0.46 * a];
        let deep = [0.60, 0.0, 0.02, 0.38 * a];
        let (dx, dy) = (w * 0.11, h * 0.15);
        for (k, color) in [(1.0, red), (0.45, deep)] {
            c.shape(Shape::Right, [x0, y0, dx * k, h], 0.0, color);
            // the right edge: the left's turned round
            c.mirror([x0 + w - dx * k, y0, dx * k, h], color);
            c.shape(Shape::Down, [x0, y0, w, dy * k], 0.0, color);
            c.shape(Shape::Up, [x0, y0 + h - dy * k, w, dy * k], 0.0, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A loss holds, then runs down to what is left at a rate the frame's length
    /// does not change; a gain is there at once.
    #[test]
    fn a_trail_holds_then_runs_down() {
        for hz in [30, 165] {
            TRAILS.with(|t| t.borrow_mut().clear());
            let ms = 1000 / hz;
            assert_eq!(trail(Whose::Me, 1.0, 0), 1.0);
            assert_eq!(trail(Whose::Me, 0.5, ms), 1.0, "held");
            let mut t = ms;
            while t < 700 {
                t += ms;
                trail(Whose::Me, 0.5, t);
            }
            let at = trail(Whose::Me, 0.5, t);
            assert!((0.55..0.70).contains(&at), "{hz}: {at}");
            while t < 1400 {
                t += ms;
                trail(Whose::Me, 0.5, t);
            }
            assert_eq!(trail(Whose::Me, 0.5, t), 0.5);
            assert_eq!(trail(Whose::Me, 0.9, t + ms), 0.9, "healed");
            assert_eq!(trail(Whose::Target(7), 0.2, t), 0.2, "another's its own");
            assert_eq!(trail(Whose::Me, 0.1, t + 60_000), 0.1, "not seen for a while: none");
        }
        assert_eq!(trail(Whose::Pet, f32::NAN, 0), 0.0);
    }

    /// The warning comes once each time the health goes under, not for the dead.
    #[test]
    fn the_warning_comes_as_health_goes_under() {
        let mut v = Vitals::default();
        assert!(!v.low(100, 100, 0) && !v.low(30, 100, 30));
        assert!(v.low(29, 100, 60) && !v.low(20, 100, 90));
        assert!(v.glow > 0.0);
        assert!(!v.low(60, 100, 120) && v.low(10, 100, 150));
        assert!(!v.low(0, 100, 180), "dead");
        assert!(!v.low(0, 0, 210), "not known");
        for t in 0..100 {
            v.low(100, 100, 240 + t * 30);
        }
        assert_eq!(v.glow, 0.0);
        assert_eq!((step(30, 1), step(50, 1), step(0, -1)), (40, 0, 50));
        assert_eq!((name(0), name(30)), ("Off".into(), "Under 30%".into()));
    }
}

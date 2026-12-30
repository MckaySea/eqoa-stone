//! The quick chat's wheel (the PC interface's): held, its key brings up eight of the
//! player's own choosing round the pointer, and the one it is moved toward is done as the
//! key is let go. Let go in the middle, nothing is. What is on it is chosen in the Quick
//! Actions window (`floats::quick`), and is the character's, kept on this computer as its
//! macro gems are.

use super::canvas::Canvas;
use crate::floats::{Act, Hit, has, pane::Pane};
use crate::macrogems::{Gem, kept_of, with_kept};
use crate::skin::paint::{DIM, GOLD};
use crate::skin::shape::Shape;
use std::collections::BTreeMap;

pub const SPOTS: usize = 8;
pub const FILE: &str = "quickwheel.opt";
/// The key down this long is held (ms).
pub const HOLD: i64 = 190;
/// A line of the file that is no spot's: the wheel was changed, and may be empty.
const CHANGED: i64 = 99;

/// How far the spots are from the middle, their size, and the middle's half width.
const OUT: [f32; 2] = [108.0, 86.0];
const SPOT: [f32; 2] = [74.0, 22.0];
const HUB: f32 = 39.0;
/// Nearer the middle than this the pointer is on none of them.
const REST: f32 = 15.0;

/// The wheel up.
#[derive(Clone, Copy, Debug)]
pub struct Up {
    pub mid: [f32; 2],
    /// where the pointer was as it came, and is
    from: [f32; 2],
    at: [f32; 2],
    moved: bool,
    /// the pointer is held (the view turned with it): it goes by the mouse's own motion
    held: bool,
}

#[derive(Default)]
pub struct Wheel {
    who: Option<(i64, String)>,
    pub spots: [Option<Gem>; SPOTS],
    /// since when the key is down
    pub down: Option<i64>,
    pub up: Option<Up>,
}

/// What a click on something did while the wheel is set up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    On,
    Off,
    Full,
}

fn gem(name: &str, line: &str) -> Gem {
    Gem { name: name.encode_utf16().collect(), line: line.encode_utf16().collect() }
}

fn usual() -> [Option<Gem>; SPOTS] {
    [
        ("Attack", "|30"),
        ("Back Off", "|29"),
        ("Assist Me", "I am attacking %4, please assist me!"),
        ("Medic!", "MEDIC! I need healing badly!"),
        ("Follow Target", "|31"),
        ("Cheer", "|3"),
        ("Wave", "|0"),
        ("Ready?", "Ready?"),
    ]
    .map(|(n, l)| Some(gem(n, l)))
}

/// Whether a line is an order to the pet.
pub fn to_pet(line: &[u16]) -> bool {
    crate::quickchat::command(line).is_some_and(|(msg, _)| matches!(msg, 0x050A_0000..=0x050F_1000))
}

/// A spot's words: a pet's order says that it is one.
pub fn label(g: &Gem) -> String {
    if to_pet(&g.line) && !g.title().contains("Pet") { format!("Pet {}", g.title()) } else { g.title() }
}

/// Where spot `n` is, from the middle `mid` (x, y, width, height).
fn spot(mid: [f32; 2], n: usize) -> [f32; 4] {
    let a = n as f32 * std::f32::consts::TAU / SPOTS as f32;
    [mid[0] + OUT[0] * a.sin() - SPOT[0] / 2.0, mid[1] - OUT[1] * a.cos() - SPOT[1] / 2.0, SPOT[0], SPOT[1]]
}

impl Up {
    /// The spot it is on: the one under the pointer, else the one that way.
    pub fn aim(&self) -> Option<usize> {
        if !self.moved {
            return None;
        }
        if let Some(n) = (0..SPOTS).find(|&n| {
            let [x, y, w, h] = spot(self.mid, n);
            has([x, y, x + w, y + h], self.at)
        }) {
            return Some(n);
        }
        let d = [(self.at[0] - self.mid[0]) / OUT[0], (self.at[1] - self.mid[1]) / OUT[1]];
        if (self.at[0] - self.mid[0]).hypot(self.at[1] - self.mid[1]) < REST {
            return None;
        }
        let turn = d[0].atan2(-d[1]) / std::f32::consts::TAU * SPOTS as f32;
        Some(turn.round().rem_euclid(SPOTS as f32) as usize % SPOTS)
    }
}

impl Wheel {
    /// The character played: its wheel read when it is another.
    pub fn character(&mut self, server_id: i64, name: &str) {
        if self.who.as_ref().is_some_and(|(i, n)| *i == server_id && n == name) {
            return;
        }
        let kept = kept_of(&read(FILE), server_id, name);
        let spots = if kept.contains_key(&CHANGED) { std::array::from_fn(|n| kept.get(&(n as i64)).cloned()) } else { usual() };
        *self = Wheel { who: Some((server_id, name.to_string())), spots, ..Default::default() };
    }

    fn keep(&self) {
        let mut on: BTreeMap<i64, Gem> = self.spots.iter().enumerate().filter_map(|(n, g)| Some((n as i64, g.clone()?))).collect();
        on.insert(CHANGED, gem("changed", "-"));
        write(FILE, &self.who, &on);
    }

    pub fn has(&self, line: &[u16]) -> bool {
        self.spots.iter().flatten().any(|g| g.line == line)
    }

    pub fn count(&self) -> usize {
        self.spots.iter().flatten().count()
    }

    /// `g` put on the first free spot, or taken off, which leaves its spot free: the
    /// others stay where the hand knows them.
    pub fn turn(&mut self, g: &Gem) -> Did {
        let did = if let Some(s) = self.spots.iter_mut().find(|s| s.as_ref().is_some_and(|o| o.line == g.line)) {
            *s = None;
            Did::Off
        } else if let Some(s) = self.spots.iter_mut().find(|s| s.is_none()) {
            *s = Some(g.clone());
            Did::On
        } else {
            return Did::Full;
        };
        self.keep();
        did
    }

    /// A line edited: what is of it on the wheel is what it is now.
    pub fn edited(&mut self, was: &Gem, is: &Gem) {
        let mut any = false;
        for g in self.spots.iter_mut().flatten().filter(|g| *g == was) {
            *g = is.clone();
            any = true;
        }
        if any {
            self.keep();
        }
    }

    /// Up round the pointer at `p`, or in the middle with none, all of it on `screen`.
    pub fn open(&mut self, p: Option<[f32; 2]>, screen: [f32; 4]) {
        let room = [OUT[0] + SPOT[0] / 2.0 + 6.0, OUT[1] + SPOT[1] / 2.0 + 6.0];
        let half = |i: usize| (screen[i] + screen[i + 2]) / 2.0;
        let p = p.unwrap_or([half(0), half(1)]);
        let mid = std::array::from_fn(|i| {
            let (a, b) = (screen[i] + room[i], screen[i + 2] - room[i]);
            if a < b { p[i].clamp(a, b) } else { half(i) }
        });
        self.up = Some(Up { mid, from: p, at: p, moved: false, held: false });
    }

    /// The pointer at `p`.
    pub fn point(&mut self, p: [f32; 2]) {
        let Some(u) = self.up.as_mut().filter(|u| !u.held) else { return };
        u.at = p;
        u.moved |= (p[0] - u.from[0]).hypot(p[1] - u.from[1]) > 4.0;
    }

    /// The mouse moved `by` (frame points) with its pointer held still.
    pub fn motion(&mut self, by: [f32; 2]) -> bool {
        let Some(u) = self.up.as_mut() else { return false };
        if !u.held {
            (u.held, u.at) = (true, u.mid);
        }
        let d: [f32; 2] = std::array::from_fn(|i| u.at[i] + by[i] - u.mid[i]);
        let far = d[0].hypot(d[1]);
        let k = if far > 70.0 { 70.0 / far } else { 1.0 };
        u.at = [u.mid[0] + d[0] * k, u.mid[1] + d[1] * k];
        u.moved = true;
        true
    }

    /// The key let go, or a press: the wheel away, and what it was on.
    pub fn take(&mut self) -> Option<Gem> {
        let u = self.up.take()?;
        self.spots[u.aim()?].clone()
    }

    /// Away with nothing done. Whether it was up, or on its way.
    pub fn cancel(&mut self) -> bool {
        self.down.take().is_some() | self.up.take().is_some()
    }

    /// `pet`: there is one to give orders to; `key`: the one that is held.
    pub fn draw(&self, c: &mut Canvas, pet: bool, key: &str) {
        let Some(u) = &self.up else { return };
        let [mx, my] = u.mid;
        let aim = u.aim();
        c.shape(Shape::Soft, [mx - 172.0, my - 128.0, 344.0, 256.0], 90.0, [0.0, 0.0, 0.0, 0.62]);
        c.raw_round([mx - HUB, my - HUB, 2.0 * HUB, 2.0 * HUB], HUB, [0.055, 0.052, 0.046, 0.97]);
        ring(c, u.mid, HUB, 2.2, [0.40, 0.385, 0.35, 1.0]);
        ring(c, u.mid, HUB - 2.4, 0.9, [0.62, 0.46, 0.21, 0.95]);
        if let Some(n) = aim {
            // a wedge at the hub's edge, toward it
            let [x, y, w, h] = spot(u.mid, n);
            let (dx, dy) = (x + w / 2.0 - mx, y + h / 2.0 - my);
            let l = dx.hypot(dy).max(0.01);
            let (dx, dy) = (dx / l, dy / l);
            let p = |out: f32, side: f32| [mx + dx * (HUB + out) - dy * side, my + dy * (HUB + out) + dx * side];
            c.poly([p(1.5, -5.0), p(8.5, 0.0), p(8.5, 0.0), p(1.5, 5.0)], GOLD);
        }
        let mut hits: Vec<Hit> = Vec::new();
        let mut p = Pane::over(c, &mut hits, None);
        for n in 0..SPOTS {
            let at = spot(u.mid, n);
            match &self.spots[n] {
                Some(g) if pet || !to_pet(&g.line) => {
                    p.button(at, &label(g), aim == Some(n), Act::Ground);
                    if aim == Some(n) {
                        p.lit(at);
                    }
                }
                Some(g) => {
                    p.rect(at, [0.05, 0.047, 0.04, 0.88]);
                    p.idle(at, &label(g));
                }
                None => {
                    p.rect(at, [0.05, 0.047, 0.04, 0.70]);
                    p.idle(at, "Empty");
                }
            }
        }
        let on = aim.and_then(|n| self.spots[n].as_ref());
        let (title, said) = match on {
            Some(g) if to_pet(&g.line) && !pet => (label(g), "You have no pet".to_string()),
            Some(g) => (label(g), format!("Let go of {key}")),
            None => ("Quick".to_string(), "Move to choose".to_string()),
        };
        let lines = p.wrap(0.62, &title, 2.0 * HUB - 14.0);
        let y = my - 6.0 - 6.5 * lines.len().min(2) as f32;
        for (i, l) in lines.iter().take(2).enumerate() {
            let s = p.fit_bold(0.62, l, 2.0 * HUB - 12.0);
            let w = p.bold_width(0.62, &s);
            p.bold(mx - w / 2.0, y + 13.0 * i as f32, 0.62, GOLD, &s);
        }
        let s = p.fit(0.48, &said, 2.0 * HUB - 12.0);
        p.center(mx, y + 13.0 * lines.len().min(2) as f32 + 1.5, 0.48, DIM, &s);
    }
}

/// A circle `t` thick, its outer edge `r` from `mid`.
fn ring(c: &mut Canvas, mid: [f32; 2], r: f32, t: f32, ink: [f32; 4]) {
    const N: usize = 40;
    let p = |k: usize, r: f32| {
        let a = k as f32 * std::f32::consts::TAU / N as f32;
        [mid[0] + r * a.sin(), mid[1] - r * a.cos()]
    };
    for k in 0..N {
        c.poly([p(k, r), p(k + 1, r), p(k + 1, r - t), p(k, r - t)], ink);
    }
}

/// `file` as it is kept.
pub fn read(file: &str) -> String {
    crate::settings::store_read(file).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// `who`'s lines of `file` made `on`, the others' as they are.
pub fn write(file: &str, who: &Option<(i64, String)>, on: &BTreeMap<i64, Gem>) {
    let Some((id, name)) = who else { return };
    if let Err(e) = crate::settings::store_write(file, with_kept(&read(file), *id, name, on).as_bytes()) {
        crate::say(&format!("{file} was not kept: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: [f32; 4] = [-100.0, 0.0, 740.0, 448.0];

    /// Moved toward one it is that one, on it too; at rest in the middle none; and near the
    /// screen's edge all of it is still there.
    #[test]
    fn the_way_the_pointer_goes_is_the_one() {
        crate::settings::testing::reset(false);
        let mut w = Wheel::default();
        w.character(1, "Ann");
        for p in [[320.0, 224.0], [-95.0, 3.0], [739.0, 447.0]] {
            w.open(Some(p), SCREEN);
            let mid = w.up.unwrap().mid;
            for n in 0..SPOTS {
                let [x, y, sw, sh] = spot(mid, n);
                assert!(x >= SCREEN[0] && y >= SCREEN[1] && x + sw <= SCREEN[2] && y + sh <= SCREEN[3], "{n} from {p:?}");
            }
            assert_eq!(w.up.unwrap().aim(), None, "not moved yet");
            for n in 0..SPOTS {
                let [x, y, sw, sh] = spot(mid, n);
                let to = [x + sw / 2.0, y + sh / 2.0];
                w.point(to);
                assert_eq!(w.up.unwrap().aim(), Some(n));
                // half the way there
                w.point([(to[0] + mid[0]) / 2.0, (to[1] + mid[1]) / 2.0]);
                assert_eq!(w.up.unwrap().aim(), Some(n));
            }
            w.point([mid[0] + 3.0, mid[1]]);
            assert_eq!(w.up.unwrap().aim(), None);
            assert_eq!(w.take(), None);
            assert!(w.up.is_none());
        }
        // with the view turned by the mouse: by its motion
        w.open(Some([320.0, 224.0]), SCREEN);
        assert!(w.motion([-30.0, 0.0]));
        assert_eq!(w.take().map(|g| g.title()).as_deref(), Some("Wave"));
        assert!(!w.motion([5.0, 5.0]) && !w.cancel());
    }

    /// Off leaves its spot free and on takes the first free one; a ninth has no room; it is
    /// the character's and is kept, emptied too.
    #[test]
    fn what_is_on_it_is_kept() {
        crate::settings::testing::reset(false);
        let mut w = Wheel::default();
        w.character(1, "Ann");
        assert_eq!(w.count(), SPOTS);
        let (bow, wave) = (gem("Bow", "|1"), gem("Wave", "|0"));
        assert_eq!(w.turn(&bow), Did::Full);
        assert_eq!(w.turn(&wave), Did::Off);
        assert!(w.spots[6].is_none() && !w.has(&wave.line));
        assert_eq!(w.turn(&bow), Did::On);
        assert_eq!(w.spots[6].as_ref(), Some(&bow));
        w.edited(&gem("Ready?", "Ready?"), &gem("Go", "All ready?"));
        let mut again = Wheel::default();
        again.character(1, "Ann");
        assert_eq!((again.spots[6].as_ref(), again.spots[7].as_ref().map(|g| g.title())), (Some(&bow), Some("Go".to_string())));
        for g in again.spots.clone().iter().flatten() {
            again.turn(g);
        }
        w.character(2, "Bob");
        assert_eq!(w.count(), SPOTS, "another's own");
        w.character(1, "Ann");
        assert_eq!(w.count(), 0, "emptied, not put back");
        assert_eq!((label(&gem("Attack", "|30")), label(&bow)), ("Pet Attack".to_string(), "Bow".to_string()));
        crate::settings::testing::reset(false);
    }
}

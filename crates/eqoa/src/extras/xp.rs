//! The experience tracker: how fast the player is levelling, how long and how many kills
//! are left, and where and on what it has gone best. All of it is worked out here from the
//! level and the experience the server sends anyway (0x0020), and what lay dead beside the
//! player as it came. A small piece of the HUD (`hudlayout::Piece::Xp`) and a window
//! (`floats::Win::Xp`); the best places, the monsters and the levels are kept for each
//! character (`FILE`).
//!
//! The clock is the time spent at it: it stops `REST` after the last experience and goes on
//! with the next, so a trip to town or a night away from the keys is not counted against it.

use std::collections::VecDeque;

pub const FILE: &str = "xp.opt";

/// The clock stops so long after the last experience.
pub const REST: i64 = 4 * 60_000;
/// The pace is that of so much of the time spent at it, the last.
const PACE: i64 = 15 * 60_000;
/// No pace is told of before so long, nor before two gains.
const SURE: i64 = 45_000;
/// A bar of the course, and how many of them there are.
pub const BAR: i64 = 2 * 60_000;
pub const BARS: usize = 30;
/// Something dead is what gave the experience where it lay so near and is seen in time.
const NEAR: f32 = 120.0;
const WAIT: i64 = 2500;
/// No more places, kinds and levels are kept.
const SPOTS: usize = 60;
const FOES: usize = 240;
/// A place is judged afresh so many levels on.
const STALE: i64 = 3;

/// What a level takes (`hud::exp_for_level` of the next).
pub fn need(level: i64) -> i64 {
    i64::from(crate::hud::exp_for_level((level + 1).clamp(1, 120) as i32)).max(1)
}

/// The experience between two reports of it: none where it only fell (a death's).
pub fn gained(from: (i64, i64), to: (i64, i64)) -> i64 {
    let ((l0, e0), (l1, e1)) = (from, to);
    if l1 > l0 {
        return (need(l0) - e0).max(0) + (l0 + 1..l1).map(need).sum::<i64>() + e1.max(0);
    }
    if l1 < l0 {
        return 0;
    }
    // at the last level it fills for a point of mastery and starts over
    if e1 < e0 && e0 * 2 > need(l0) && e1 * 2 < need(l0) && l0 >= 60 {
        return (need(l0) - e0).max(0) + e1.max(0);
    }
    (e1 - e0).max(0)
}

/// Somewhere experience was had.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub name: String,
    /// what it is near
    pub area: String,
    pub world: i32,
    pub at: [f32; 2],
    pub level: i64,
    pub ms: i64,
    pub xp: i64,
    pub kills: i64,
}

impl Spot {
    /// Experience an hour there; none told of before there is enough to go by.
    pub fn rate(&self) -> Option<i64> {
        (self.ms >= 3 * 60_000 && self.kills >= 3).then(|| per_hour(self.xp, self.ms))
    }
}

/// A kind of monster.
#[derive(Clone, Debug, PartialEq)]
pub struct Foe {
    pub name: String,
    pub level: i64,
    pub kills: i64,
    pub xp: i64,
}

impl Foe {
    pub fn each(&self) -> i64 {
        self.xp / self.kills.max(1)
    }
}

/// Where a gain was had: the place it is counted to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Where {
    pub name: String,
    pub area: String,
    pub world: i32,
    pub at: [f32; 2],
}

/// Something that lies dead.
#[derive(Clone, Debug)]
pub struct Fallen {
    pub id: u32,
    pub name: String,
    pub level: i64,
    pub dist: f32,
    seen: i64,
    given: bool,
}

fn per_hour(xp: i64, ms: i64) -> i64 {
    (xp as f64 * 3_600_000.0 / ms.max(1) as f64).round() as i64
}

#[derive(Default)]
pub struct Tracker {
    who: Option<(i64, String)>,
    /// the level and the experience last heard, and as they were when this began
    now: Option<(i64, i64)>,
    begun: Option<(i64, i64)>,
    /// the clock's last look, and the last gain
    seen: Option<i64>,
    last: Option<i64>,
    /// the time spent at it (ms)
    pub ms: i64,
    pub xp: i64,
    pub kills: i64,
    pub best: Option<(i64, String)>,
    /// gains, by when in the time spent
    gains: VecDeque<(i64, i64)>,
    /// a gain whose giver is not known yet: when, how much
    owed: Vec<(i64, i64)>,
    /// the dead there are, and which gave theirs
    fallen: Vec<Fallen>,
    here: Option<String>,
    pub spots: Vec<Spot>,
    pub foes: Vec<Foe>,
    /// what each level took, the newest first
    pub levels: Vec<(i64, i64)>,
    /// the time this level has taken, and whether it was watched from its start
    pub level_ms: i64,
    pub whole: bool,
    dirty: bool,
    kept_at: i64,
}

impl Tracker {
    /// The character played: what is kept for it read when it is another.
    pub fn character(&mut self, server: i64, name: &str, level: i64, exp: i64) {
        if name.is_empty() || self.who.as_ref().is_some_and(|w| w.0 == server && w.1 == name) {
            return;
        }
        self.keep(i64::MAX);
        *self = Tracker { who: Some((server, name.to_string())), now: Some((level, exp)), begun: Some((level, exp)), ..Default::default() };
        self.read(&read_file(), level);
    }

    /// The session afresh; what is kept of places, monsters and levels stays.
    pub fn reset(&mut self) {
        (self.ms, self.xp, self.kills, self.best) = (0, 0, 0, None);
        (self.begun, self.last) = (self.now, None);
        self.gains.clear();
        self.owed.clear();
    }

    pub fn level(&self) -> i64 {
        self.now.map_or(0, |n| n.0)
    }

    pub fn exp(&self) -> i64 {
        self.now.map_or(0, |n| n.1)
    }

    /// The clock on, `now` ms on the session's.
    pub fn step(&mut self, now: i64) {
        let dt = self.seen.map_or(0, |s| (now - s).clamp(0, 1000));
        self.seen = Some(now);
        if self.at_it(now) {
            self.ms += dt;
            self.level_ms += dt;
            if let Some(s) = self.here.clone().and_then(|n| self.spots.iter_mut().find(|s| s.name == n)) {
                s.ms += dt;
            }
        }
        if self.dirty && now - self.kept_at > 30_000 {
            self.keep(now);
        }
    }

    /// The clock goes: there was experience not long ago.
    pub fn at_it(&self, now: i64) -> bool {
        self.last.is_some_and(|l| now - l < REST)
    }

    /// The level and the experience the server says now. What a level just done took, where
    /// all of it was seen.
    pub fn heard(&mut self, level: i64, exp: i64, now: i64, at: Where) -> Option<i64> {
        let from = self.now.replace((level, exp));
        let Some(from) = from.filter(|f| f.0 > 0) else {
            self.begun = Some((level, exp));
            return None;
        };
        if level < from.0 || (level == from.0 && exp < from.1 && gained(from, (level, exp)) == 0) {
            // a death's, or a GM's
            return None;
        }
        let xp = gained(from, (level, exp));
        if xp == 0 {
            return None;
        }
        // the first: a moment of the fight before it is its own
        if self.last.is_none() {
            self.ms += 20_000;
            self.level_ms += 20_000;
        }
        self.last = Some(now);
        self.xp += xp;
        self.gains.push_back((self.ms, xp));
        while self.gains.front().is_some_and(|g| self.ms - g.0 > BAR * BARS as i64) {
            self.gains.pop_front();
        }
        self.owed.push((now, xp));
        self.arrive(at, level, xp);
        self.dirty = true;
        if level > from.0 {
            self.kept_at = i64::MIN / 2;
            let took = std::mem::take(&mut self.level_ms);
            let whole = std::mem::replace(&mut self.whole, true) && level == from.0 + 1;
            if whole {
                self.levels.retain(|l| l.0 != from.0);
                self.levels.insert(0, (from.0, took));
                return Some(took);
            }
        }
        None
    }

    fn arrive(&mut self, at: Where, level: i64, xp: i64) {
        if at.name.is_empty() {
            self.here = None;
            return;
        }
        let i = self.spots.iter().position(|s| s.name == at.name).unwrap_or_else(|| {
            if self.spots.len() >= SPOTS {
                // the one least was done at
                if let Some(k) = (0..self.spots.len()).min_by_key(|&i| self.spots[i].kills) {
                    self.spots.remove(k);
                }
            }
            self.spots.push(Spot { name: at.name.clone(), area: at.area.clone(), world: at.world, at: at.at, level, ms: 20_000, xp: 0, kills: 0 });
            self.spots.len() - 1
        });
        let s = &mut self.spots[i];
        if level - s.level >= STALE {
            (s.ms, s.xp, s.kills, s.level) = (20_000, 0, 0, level);
        }
        s.xp += xp;
        // where most of it was
        let n = (s.kills + 1).min(20) as f32;
        s.at = std::array::from_fn(|k| s.at[k] + (at.at[k] - s.at[k]) / n);
        self.here = Some(s.name.clone());
    }

    /// What lies dead now, by id, name, level and how far off it is: what a gain not long
    /// ago came of is the nearest that fell about then and gave none yet.
    pub fn dead(&mut self, now: i64, near: &[(u32, &str, i64, f32)]) {
        self.owed.retain(|o| now - o.0 <= WAIT);
        self.fallen.retain(|f| now - f.seen <= WAIT || near.iter().any(|d| d.0 == f.id));
        for d in near {
            match self.fallen.iter_mut().find(|f| f.id == d.0) {
                Some(f) => f.dist = d.3,
                None => self.fallen.push(Fallen { id: d.0, name: d.1.trim().to_string(), level: d.2, dist: d.3, seen: now, given: false }),
            }
        }
        while let Some(&(when, xp)) = self.owed.first() {
            let mut of: Vec<usize> = (0..self.fallen.len()).filter(|&i| !self.fallen[i].given && self.fallen[i].dist <= NEAR && (self.fallen[i].seen - when).abs() <= WAIT).collect();
            of.sort_by(|&a, &b| self.fallen[a].dist.total_cmp(&self.fallen[b].dist));
            let Some(&i) = of.first() else { break };
            self.owed.remove(0);
            self.fallen[i].given = true;
            let f = self.fallen[i].clone();
            self.killed(&f.name, f.level, xp);
        }
    }

    fn killed(&mut self, name: &str, level: i64, xp: i64) {
        self.kills += 1;
        self.dirty = true;
        if let Some(s) = self.here.clone().and_then(|n| self.spots.iter_mut().find(|s| s.name == n)) {
            s.kills += 1;
        }
        if self.best.as_ref().is_none_or(|b| xp > b.0) {
            self.best = Some((xp, name.to_string()));
        }
        let mut f = match self.foes.iter().position(|f| f.name.eq_ignore_ascii_case(name)) {
            Some(i) => self.foes.remove(i),
            None => Foe { name: name.to_string(), level, kills: 0, xp: 0 },
        };
        // (the last fifty of them are what it is worth)
        if f.kills >= 50 {
            (f.xp, f.kills) = (f.xp - f.xp / f.kills, f.kills - 1);
        }
        (f.level, f.kills, f.xp) = (level, f.kills + 1, f.xp + xp);
        self.foes.insert(0, f);
        self.foes.truncate(FOES);
    }

    // ---- what is told of it ---------------------------------------------------------

    /// Experience an hour, by the last of the time spent; none yet with too little of it.
    pub fn pace(&self) -> Option<i64> {
        if self.gains.len() < 2 || self.ms < SURE {
            return None;
        }
        let over = self.ms.min(PACE);
        let xp: i64 = self.gains.iter().filter(|g| self.ms - g.0 <= over).map(|g| g.1).sum();
        Some(per_hour(xp, over))
    }

    /// Over all of the session.
    pub fn mean(&self) -> Option<i64> {
        (self.gains.len() >= 2 && self.ms >= SURE).then(|| per_hour(self.xp, self.ms))
    }

    pub fn left(&self) -> i64 {
        (need(self.level()) - self.exp()).max(0)
    }

    /// How far through the level: now, and where the session found it.
    pub fn through(&self) -> [f32; 2] {
        let n = need(self.level()) as f32;
        let at = self.exp() as f32 / n;
        let from = self.begun.filter(|b| b.0 == self.level() && b.1 <= self.exp()).map_or(0.0, |b| b.1 as f32 / n);
        [at.clamp(0.0, 1.0), if self.xp > 0 { from.clamp(0.0, 1.0) } else { at.clamp(0.0, 1.0) }]
    }

    /// Ms to the next level at the pace now.
    pub fn time_left(&self) -> Option<i64> {
        self.pace().filter(|&p| p > 0).map(|p| (self.left() as f64 * 3_600_000.0 / p as f64) as i64)
    }

    /// What a kill has been worth, lately.
    pub fn each(&self) -> Option<i64> {
        let mut v: Vec<i64> = self.gains.iter().rev().take(12).map(|g| g.1).collect();
        v.sort_unstable();
        // (the middle one, so a quest's reward does not make a kill of it)
        (v.len() >= 2).then(|| v[v.len() / 2]).filter(|&e| e > 0)
    }

    pub fn kills_left(&self) -> Option<i64> {
        self.each().map(|e| (self.left() + e - 1) / e)
    }

    /// The course: experience an hour in each bar of the time spent, the newest last.
    pub fn course(&self) -> Vec<i64> {
        let n = ((self.ms + BAR - 1) / BAR).clamp(0, BARS as i64);
        (0..n)
            .rev()
            .map(|k| {
                let (new, old) = (self.ms - k * BAR, (self.ms - (k + 1) * BAR).max(0));
                let xp: i64 = self.gains.iter().filter(|g| g.0 > old && g.0 <= new || (old == 0 && g.0 == 0)).map(|g| g.1).sum();
                per_hour(xp, (new - old).max(30_000))
            })
            .collect()
    }

    /// The places, the best first, those with too little to go by after them.
    pub fn best_spots(&self) -> Vec<&Spot> {
        let mut v: Vec<&Spot> = self.spots.iter().collect();
        v.sort_by_key(|s| (std::cmp::Reverse(s.rate().unwrap_or(-1)), std::cmp::Reverse(s.kills), s.name.clone()));
        v
    }

    /// The monsters, those worth most first.
    pub fn best_foes(&self) -> Vec<&Foe> {
        let mut v: Vec<&Foe> = self.foes.iter().collect();
        v.sort_by_key(|f| (std::cmp::Reverse(f.each()), f.name.clone()));
        v
    }

    pub fn is_here(&self, s: &Spot) -> bool {
        self.here.as_deref() == Some(s.name.as_str())
    }

    /// Something has been had since this began.
    pub fn going(&self) -> bool {
        self.xp > 0
    }

    // ---- what is kept ---------------------------------------------------------------

    fn read(&mut self, text: &str, level: i64) {
        let Some(me) = self.who.as_ref().map(|w| format!("{}:{}", w.0, clean(&w.1))) else { return };
        for l in text.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.first() != Some(&me.as_str()) {
                continue;
            }
            let n = |i: usize| f.get(i).and_then(|v| v.parse::<i64>().ok());
            let x = |i: usize| f.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite());
            match f.get(1).copied() {
                Some("spot") => {
                    if let (Some(name), Some(area), Some(world), Some(a), Some(b), Some(level), Some(ms), Some(xp), Some(kills)) = (f.get(2), f.get(3), n(4), x(5), x(6), n(7), n(8), n(9), n(10)) {
                        self.spots.push(Spot { name: name.to_string(), area: area.to_string(), world: world as i32, at: [a, b], level, ms, xp, kills });
                    }
                }
                Some("foe") => {
                    if let (Some(name), Some(level), Some(kills), Some(xp)) = (f.get(2), n(3), n(4), n(5)) {
                        self.foes.push(Foe { name: name.to_string(), level, kills, xp });
                    }
                }
                Some("level") => {
                    if let (Some(l), Some(ms)) = (n(2), n(3)) {
                        self.levels.push((l, ms));
                    }
                }
                Some("now") if n(2) == Some(level) => (self.level_ms, self.whole) = (n(3).unwrap_or(0), n(4) == Some(1)),
                _ => {}
            }
        }
    }

    /// The file with this character's lines as they are now, the others' as they were.
    fn text(&self, was: &str) -> String {
        let Some(me) = self.who.as_ref().map(|w| format!("{}:{}", w.0, clean(&w.1))) else { return was.to_string() };
        let mut out: String = was.lines().filter(|l| !l.trim().is_empty() && l.split('\t').next() != Some(me.as_str())).map(|l| format!("{l}\n")).collect();
        for s in &self.spots {
            out += &format!("{me}\tspot\t{}\t{}\t{}\t{:.0}\t{:.0}\t{}\t{}\t{}\t{}\n", clean(&s.name), clean(&s.area), s.world, s.at[0], s.at[1], s.level, s.ms, s.xp, s.kills);
        }
        for f in &self.foes {
            out += &format!("{me}\tfoe\t{}\t{}\t{}\t{}\n", clean(&f.name), f.level, f.kills, f.xp);
        }
        for l in &self.levels {
            out += &format!("{me}\tlevel\t{}\t{}\n", l.0, l.1);
        }
        out + &format!("{me}\tnow\t{}\t{}\t{}\n", self.level(), self.level_ms, i32::from(self.whole))
    }

    /// Kept, where there is something new. `now`: the clock.
    pub fn keep(&mut self, now: i64) {
        if self.who.is_none() || !std::mem::take(&mut self.dirty) {
            return;
        }
        self.kept_at = now;
        if let Err(e) = crate::settings::store_write(FILE, self.text(&read_file()).as_bytes()) {
            crate::say(&format!("the experience tracker's notes were not kept: {e}"));
        }
    }
}

#[cfg(test)]
impl Tracker {
    /// An hour and a half of it for the character `who`, up to `now`.
    pub fn testing(&mut self, who: (i64, &str), level: i64, now: i64) {
        self.character(who.0, who.1, level, need(level) / 5);
        let camps: Vec<_> = super::places::ENTRIES.iter().filter(|e| e.kind == "camp" && e.world == 0).step_by(37).take(7).collect();
        let foes = ["a gnoll scout", "a gnoll shaman", "Fippy Darkpaw the Unbowed", "a rabid timber wolf", "a skeletal warden", "a bandit cutpurse", "an elder treant of the Tangled Grove"];
        let mut at = now - 90 * 60_000;
        for i in 0..150_u32 {
            let long = 24_000 + i64::from((i * 7919) % 19) * 1500;
            for _ in 0..long / 500 {
                at += 500;
                self.step(at);
            }
            let k = (i / 22) as usize % camps.len();
            let xp = need(level) / 520 * (6 + i64::from((i * 31) % 7) + k as i64) / 6;
            let (l, e) = (self.level(), self.exp() + xp);
            let (l, e) = if e >= need(l) { (l + 1, e - need(l)) } else { (l, e) };
            self.heard(l, e, at, place(0, [camps[k].x, camps[k].z]));
            self.dead(at, &[(i + 10_000, foes[(i as usize * 5 + k) % foes.len()], l - 1, 4.0)]);
        }
        self.levels = (0..9).map(|n| (level - 1 - n, (180 - n * 17) * 60_000)).collect();
        self.step(now);
    }
}

fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_string()
}

fn read_file() -> String {
    crate::settings::store_read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// The place at `at` in `world`: the monsters' camp there, else the zone or the town it is
/// in or near; and what that is near.
pub fn place(world: i32, at: [f32; 2]) -> Where {
    use super::places::ENTRIES;
    let near = |kinds: &[&str], most: f32| {
        ENTRIES
            .iter()
            .filter(|e| i32::from(e.world) == world && kinds.contains(&e.kind))
            .map(|e| ((e.x - at[0]).hypot(e.z - at[1]), e.name))
            .filter(|e| e.0 <= most)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|e| e.1)
    };
    let area = near(&["zone", "town", "poi"], 4000.0).unwrap_or("");
    let name = near(&["camp", "rare", "raid"], 260.0).or(Some(area).filter(|a| !a.is_empty())).unwrap_or("The wilds");
    Where { name: name.to_string(), area: if area == name { String::new() } else { area.to_string() }, world, at }
}

/// A length of time in words: its two largest parts.
pub fn long(ms: i64) -> String {
    let s = (ms.max(0) + 500) / 1000;
    let (d, h, m) = (s / 86_400, s / 3600 % 24, s / 60 % 60);
    if d > 99 {
        "99d".into()
    } else if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m:02}m")
    } else if m > 0 {
        format!("{m}m")
    } else {
        "Under 1m".into()
    }
}

/// So much experience, short where it is long: 940, 12.4k, 3.1M.
pub fn short(v: i64) -> String {
    let f = v as f64;
    match v.abs() {
        ..=9_999 => crate::extras::shelf::thousands(v),
        ..=99_999 => format!("{:.1}k", f / 1e3),
        ..=999_999 => format!("{:.0}k", f / 1e3),
        ..=99_999_999 => format!("{:.1}M", f / 1e6),
        _ => format!("{:.0}M", f / 1e6),
    }
}

/// A part of a level as a percent, finer where it is little.
pub fn percent(part: i64, whole: i64) -> String {
    let p = part as f64 * 100.0 / whole.max(1) as f64;
    if p >= 100.0 { format!("{p:.0}%") } else if p >= 1.0 { format!("{p:.1}%") } else { format!("{p:.2}%") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(name: &str) -> Where {
        Where { name: name.into(), area: "Qeynos".into(), world: 0, at: [100.0, 200.0] }
    }

    fn started(level: i64, exp: i64) -> Tracker {
        crate::settings::testing::reset(false);
        let mut t = Tracker::default();
        t.character(1, "Tarin", level, exp);
        t
    }

    /// The clock on by `ms`, a look at it ten times a second.
    fn run(t: &mut Tracker, now: &mut i64, ms: i64) {
        for _ in 0..ms / 100 {
            *now += 100;
            t.step(*now);
        }
    }

    /// What was gained is counted across a level and over several, a death's loss is none,
    /// and at the last level the bar starting over is a point's.
    #[test]
    fn gains_are_counted_across_levels() {
        assert_eq!(gained((10, 100), (10, 350)), 250);
        assert_eq!(gained((10, need(10) - 40), (11, 60)), 100);
        assert_eq!(gained((10, need(10) - 40), (12, 60)), 100 + need(11));
        assert_eq!(gained((10, 500), (10, 200)), 0);
        assert_eq!(gained((10, 500), (9, 200)), 0);
        assert_eq!(gained((60, need(60) - 10), (60, 15)), 25);
        assert_eq!(gained((60, need(60) - 10), (60, need(60) - 900)), 0);
    }

    /// The pace is of the time spent at it: a rest does not slow it, and the time and the
    /// kills left follow from it.
    #[test]
    fn the_pace_leaves_a_rest_out() {
        let mut t = started(10, 0);
        let mut now = 1000;
        t.step(now);
        assert!(t.pace().is_none() && t.time_left().is_none() && !t.going());
        for _ in 0..30 {
            run(&mut t, &mut now, 30_000);
            let (l, e) = (t.level(), t.exp());
            t.heard(l, e + 100, now, at("Gnolls"));
        }
        let p = t.pace().unwrap();
        assert!((11_500..=12_800).contains(&p), "100 every half minute: {p}");
        let before = (t.ms, p);
        // an hour away: four minutes of it count
        run(&mut t, &mut now, 3_600_000);
        assert!(!t.at_it(now));
        assert!((t.ms - before.0 - REST).abs() < 1000, "{}", t.ms - before.0);
        let (l, e) = (t.level(), t.exp());
        t.heard(l, e + 100, now, at("Gnolls"));
        assert!(t.at_it(now) && t.pace().unwrap() > p / 2);
        assert_eq!(t.kills_left(), Some((t.left() + 99) / 100));
        let h = t.time_left().unwrap();
        assert!((h - t.left() * 3_600_000 / t.pace().unwrap()).abs() < 1000);
        assert!(!t.course().is_empty() && t.course().len() <= BARS);
        t.reset();
        assert_eq!((t.ms, t.xp, t.kills, t.pace(), t.going()), (0, 0, 0, None, false));
        assert_eq!(t.spots.len(), 1, "what is kept is kept");
    }

    /// A gain is the nearest's that fell about then, whichever of the two is seen first,
    /// each once; one with nothing dead beside it (a quest's) is no kill's.
    #[test]
    fn a_kill_is_the_nearest_dead() {
        let mut t = started(10, 0);
        t.step(0);
        t.dead(0, &[(1, "Old Bones", 9, 2.0)]);
        t.heard(10, 50, 9000, at("Gnolls"));
        t.dead(9000, &[(1, "Old Bones", 9, 2.0)]);
        assert_eq!(t.kills, 0, "it lay there before");
        t.dead(9100, &[(1, "Old Bones", 9, 2.0), (3, "far one", 9, 300.0), (2, "a gnoll", 9, 6.0)]);
        assert_eq!((t.kills, t.foes[0].name.as_str(), t.foes[0].each()), (1, "a gnoll", 50));
        t.dead(9200, &[(2, "a gnoll", 9, 6.0)]);
        assert_eq!(t.kills, 1, "once");
        // dead a moment before its experience comes
        t.dead(20_000, &[(2, "a gnoll", 9, 6.0), (4, "A Gnoll", 10, 7.0)]);
        t.heard(10, 200, 20_100, at("Gnolls"));
        t.dead(20_100, &[(2, "a gnoll", 9, 6.0), (4, "A Gnoll", 10, 7.0)]);
        assert_eq!((t.kills, t.foes.len(), t.foes[0].kills, t.foes[0].xp, t.foes[0].level), (2, 1, 2, 200, 10));
        assert_eq!(t.best, Some((150, "A Gnoll".to_string())));
        // a quest's: nothing dead in time
        t.heard(10, 900, 30_000, at("Gnolls"));
        t.dead(30_000 + WAIT + 1, &[(9, "a rat", 1, 1.0)]);
        assert_eq!((t.kills, t.spots[0].kills), (2, 2));
    }

    /// A level watched from its start is told of when it is done; the places are kept with
    /// the monsters and the levels, each character's own, and are judged afresh levels on.
    #[test]
    fn it_is_kept_for_each_character() {
        let mut t = started(10, need(10) - 10);
        let mut now = 0;
        t.step(now);
        assert_eq!(t.heard(11, 5, now, at("Gnolls")), None, "not all of ten was seen");
        run(&mut t, &mut now, 100_000);
        t.heard(11, 100, now, at("Gnolls"));
        t.dead(now, &[(7, "a gnoll", 11, 1.0)]);
        run(&mut t, &mut now, 100_000);
        let took = t.heard(12, 20, now, at("Wolves")).expect("all of eleven was");
        assert!((199_000..=201_000).contains(&took), "{took}");
        assert_eq!(t.levels, [(11, took)]);
        t.keep(now);
        // another's
        let mut u = Tracker::default();
        u.character(1, "Mirelda", 3, 0);
        assert!(u.spots.is_empty() && u.foes.is_empty());
        u.heard(3, 40, 10, at("Rats"));
        u.keep(20);
        // and the first's again
        let mut v = Tracker::default();
        v.character(1, "Tarin", 12, 20);
        assert_eq!((&v.spots, &v.foes, &v.levels, v.whole), (&t.spots.iter().map(|s| Spot { at: s.at.map(f32::round), ..s.clone() }).collect::<Vec<_>>(), &t.foes, &t.levels, true));
        v.heard(15, 5, 0, at("Gnolls"));
        let s = v.spots.iter().find(|s| s.name == "Gnolls").unwrap();
        assert_eq!((s.level, s.kills), (15, 0), "judged afresh");
        crate::settings::testing::reset(false);
    }

    /// The best place first, one there is too little to say of after it.
    #[test]
    fn the_best_place_is_first() {
        let mut t = started(10, 0);
        let s = |name: &str, xp: i64, ms: i64, kills: i64| Spot { name: name.into(), area: String::new(), world: 0, at: [0.0; 2], level: 10, ms, xp, kills };
        t.spots = vec![s("Slow", 1000, 3_600_000, 20), s("New", 9000, 60_000, 2), s("Fast", 5000, 3_600_000, 9)];
        assert_eq!(t.best_spots().iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Fast", "Slow", "New"]);
        assert_eq!((t.best_spots()[0].rate(), t.best_spots()[2].rate()), (Some(5000), None));
        crate::settings::testing::reset(false);
    }

    #[test]
    fn times_and_numbers_are_short() {
        assert_eq!([0, 59_000, 60_000, 3_599_000, 5_040_000, 90_000_000, i64::MAX / 4].map(long), ["Under 1m", "Under 1m", "1m", "59m", "1h 24m", "1d 1h", "99d"].map(String::from));
        assert_eq!([940, 9_999, 12_400, 312_000, 3_100_000, 372_000_000].map(short), ["940", "9,999", "12.4k", "312k", "3.1M", "372M"].map(String::from));
        assert_eq!([percent(1, 1000), percent(184, 1000), percent(30, 10)], ["0.10%", "18.4%", "300%"].map(String::from));
    }

    /// A camp's name where there is one, else what is about.
    #[test]
    fn a_place_has_a_name() {
        let p = place(0, [11435.0, 24597.0]);
        assert_eq!(p.name, "Ankexfen");
        assert!(!p.area.is_empty());
        assert_eq!(place(9, [0.0, 0.0]).name, "The wilds");
    }
}

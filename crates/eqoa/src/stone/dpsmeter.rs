//! The Stone UI: what it adds to `dpsmeter.rs`, kept out of the official file. The PC
//! interface's own count of the fights the server's meter tells of (`Tally`).
//!
//! The server counts every hit exactly, but it tells of one long fight for as long as
//! nobody in the group is quiet for ten seconds, and of its length alone: divided by that,
//! a hunt's DPS is that of its walks too, and in the sum of all of them somebody who came
//! an hour late has the hour against them. Here:
//!
//! - a fight ends when nothing has the group as its target any more (`step`), and the next
//!   hit begins another, whatever the server calls them: what is counted in it is what the
//!   server's figures have grown by since;
//! - each one's rates are over their own time: from the first thing they did in the fight
//!   to the fight's last hit, and in the sum of the fights over those times put together;
//! - whoever a message leaves out (a raid's, longer than it holds) keeps what they had.
//!
//! The figures themselves are never touched: they are the server's.

use super::*;
use crate::skin::paint::{self, DIM, FOE, GOLD};
use crate::skin::shape::Shape;
use crate::skin::stone::Slab;
use std::collections::{BTreeSet, VecDeque};

/// Nothing on the group and no hit for this long: the fight is over (ms).
const QUIET: i64 = 4_000;
/// The server tells of a hit this long after it at the most, where it had told nothing for
/// a second.
const TOLD: u64 = 500;
/// One's own time is no less than a round, so that a last blow is no burst; nor than a
/// second.
const ROUND: u64 = 6_000;
/// The fights kept to look back at.
const KEPT: usize = 25;
/// How far back "now" goes.
const LATELY: i64 = 10_000;
/// A foe that was gone before a word of the fight came was in it, this long after (ms).
const JUST: i64 = 2_500;

/// A player's name, or a merc's and its owner's (first).
type Key = (String, String);

fn key(t: &Total) -> Key {
    (t.merc_of.clone().unwrap_or_default(), t.name.clone())
}

/// `a` less what it had been.
fn since(a: &Total, was: Option<&Total>) -> Total {
    let Some(b) = was else { return a.clone() };
    Total {
        damage: a.damage.saturating_sub(b.damage),
        pet: a.pet.saturating_sub(b.pet),
        heal: a.heal.saturating_sub(b.heal),
        heal_pet: a.heal_pet.saturating_sub(b.heal_pet),
        power: a.power.saturating_sub(b.power),
        taken: a.taken.saturating_sub(b.taken),
        merc: std::array::from_fn(|i| a.merc[i].saturating_sub(b.merc[i])),
        ..a.clone()
    }
}

/// One's part in a fight: what they did in it, and when on its clock they began.
#[derive(Clone, Debug)]
struct Part {
    did: Total,
    from: Option<u64>,
}

/// A fight, from its first hit to its last.
#[derive(Clone, Debug, Default)]
struct Pull {
    no: u32,
    /// where on the server's clock it began, and its last hit
    start: u64,
    last: u64,
    parts: BTreeMap<Key, Part>,
    /// everybody's figures, with their mercs' and without
    whole: [[u64; METRICS]; 2],
    /// whom it is with: a name, its level, how many frames it was seen fighting
    foes: Vec<(String, u8, u32)>,
    ids: BTreeSet<u32>,
    /// what everybody had as each message came (ms of the session's clock)
    lately: VecDeque<(i64, BTreeMap<Key, [u64; METRICS]>)>,
}

impl Pull {
    fn clock(&self) -> u64 {
        self.last.saturating_sub(self.start)
    }

    /// One's own time in it: none who did nothing.
    fn time(&self, p: &Part) -> u64 {
        let all = self.clock();
        p.from.map_or(0, |f| all.saturating_sub(f).max(all.min(ROUND)).max(LEAST_MS))
    }

    fn met(&mut self, id: u32, name: &str, level: u8) {
        self.ids.insert(id);
        match self.foes.iter_mut().find(|f| f.0 == name) {
            Some(f) => (f.1, f.2) = (f.1.max(level), f.2 + 1),
            None => self.foes.push((name.to_string(), level, 1)),
        }
    }

    /// Whom it was with: the strongest, and how many more.
    fn name(&self) -> Option<String> {
        let f = self.foes.iter().max_by_key(|f| (f.1, f.2))?;
        let more = self.ids.len().saturating_sub(1);
        Some(if more > 0 { format!("{} +{more}", f.0) } else { f.0.clone() })
    }
}

/// One's sum over the fights, and of their own times in them.
#[derive(Clone, Debug)]
struct Sum {
    did: Total,
    ms: u64,
}

/// What the server last said of one of its fights.
#[derive(Clone, Debug, Default)]
struct Told {
    id: Option<u32>,
    who: BTreeMap<Key, Total>,
    whole: [[u64; METRICS]; 2],
    length: u64,
    /// how much of it is counted in the fights here that are over
    done: BTreeMap<Key, Total>,
    done_whole: [[u64; METRICS]; 2],
}

/// A creature the group is fighting, or has just killed (`Tally::step`).
#[derive(Clone, Copy, Debug)]
pub struct Foe<'a> {
    pub id: u32,
    pub name: &'a str,
    pub level: u8,
    pub alive: bool,
}

/// The fights as the PC interface shows them.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    told: Told,
    /// the one before it: a word of it may still come, as one joins a group
    before: Told,
    now: Option<Pull>,
    /// those that are over, the last first
    past: VecDeque<Pull>,
    sums: BTreeMap<Key, Sum>,
    sum_whole: [[u64; METRICS]; 2],
    sum_ms: u64,
    fights: u32,
    /// when something last had the group as its target, or a hit was told of
    stir: i64,
    /// the one looked back at, by its number
    back: Option<u32>,
    /// the foes of the last moments, for a fight that is not told of yet: when each was
    /// last alive, or first seen dead
    near: BTreeMap<u32, (String, u8, i64, bool)>,
    /// the server counts healing and power; damage taken
    pub heals: bool,
    pub takes: bool,
    mercs: bool,
}

/// What of the meter is shown, and how.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub overall: bool,
    pub sort: Metric,
    pub hide_mercs: bool,
    /// each merc on a line of its own
    pub merc_rows: bool,
}

/// A line as it is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub rank: usize,
    pub name: String,
    /// a merc's owner
    pub owner: Option<String>,
    pub class: u8,
    pub own: bool,
    pub left: bool,
    /// each metric's figure and its rate over their own time (ms)
    pub all: [u64; METRICS],
    pub rates: [f64; METRICS],
    pub time: u64,
    /// of the figure shown: how much of the whole, against the first line's, and its
    /// pet's and its mercs' parts
    pub share: f64,
    pub bar: f32,
    pub pet: u64,
    pub merc: u64,
    /// the rate of it over the last seconds, while the fight is on
    pub lately: Option<f64>,
}

/// The meter as it is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub title: String,
    pub overall: bool,
    pub sort: Metric,
    pub live: bool,
    pub ms: u64,
    pub fights: u32,
    pub whole: u64,
    pub rate: f64,
    pub rows: Vec<Entry>,
    /// there is an older fight, and a newer one
    pub older: bool,
    pub newer: bool,
    /// the server counts healing and power; damage taken
    pub heals: bool,
    pub takes: bool,
    /// some of it is mercs': whether they are hidden
    pub mercs: Option<bool>,
}

impl Tally {
    /// The server's word at `now` (the session's clock).
    pub fn take(&mut self, m: &DpsMeter, now: i64) {
        self.heals |= m.layout >= 2;
        self.takes |= m.layout >= net::session::DPS_METER_TAKEN;
        let f = Fight::from(m.clone());
        if self.told.id != Some(f.id) {
            self.close();
            self.leftover();
            std::mem::swap(&mut self.told, &mut self.before);
            if self.told.id != Some(f.id) {
                self.told = Told { id: Some(f.id), ..Default::default() };
            }
        }
        let length = u64::from(f.length_ms);
        let whole = [f.totals, f.without_mercs];
        // everybody as they are now; two mercs of a name and an owner are one
        let mut said: BTreeMap<Key, Total> = BTreeMap::new();
        for t in f.lines.iter().chain(&f.mercs) {
            said.entry(key(t)).and_modify(|s| s.add(t)).or_insert_with(|| t.clone());
        }
        self.mercs |= said.values().any(|t| t.merc_of.is_some() || t.merc != [0; METRICS]);
        if whole[0][0] > self.told.whole[0][0] {
            self.stir = now;
            if self.now.is_none() {
                // the first word of the server's fight has all of it; a later one a hit
                // it has just had
                let start = if self.told.whole[0][0] == 0 { 0 } else { self.told.length.max(length.saturating_sub(TOLD)) };
                self.fights += 1;
                let mut p = Pull { no: self.fights, start, last: start, ..Default::default() };
                for (id, (name, level, ..)) in self.near.iter().filter(|n| now - n.1.2 <= JUST) {
                    p.met(*id, name, *level);
                }
                self.now = Some(p);
                self.back = None;
            }
        }
        if whole[0][Metric::Taken as usize] > self.told.whole[0][Metric::Taken as usize] {
            self.stir = now;
        }
        for (k, t) in said {
            self.told.who.insert(k, t);
        }
        (self.told.whole, self.told.length) = (whole, length);
        if let Some(p) = &mut self.now {
            let was = p.clock();
            p.last = p.last.max(length);
            let clock = p.clock();
            for (k, t) in &self.told.who {
                let did = since(t, self.told.done.get(k));
                let part = p.parts.entry(k.clone()).or_insert_with(|| Part { did: did.clone(), from: None });
                if part.from.is_none() && did.figures(false).iter().any(|v| *v > 0) {
                    // since the last word, a second ago at the most
                    let first = p.lately.is_empty();
                    part.from = Some(if first { 0 } else { was.max(clock.saturating_sub(LEAST_MS)) });
                }
                part.did = did;
            }
            for (i, w) in whole.iter().enumerate() {
                p.whole[i] = std::array::from_fn(|k| w[k].saturating_sub(self.told.done_whole[i][k]));
            }
            p.lately.push_back((now, p.parts.iter().map(|(k, p)| (k.clone(), p.did.figures(false))).collect()));
            while p.lately.len() > 2 && p.lately[1].0 <= now - LATELY {
                p.lately.pop_front();
            }
        }
        if f.over {
            self.close();
            self.leftover();
        }
    }

    /// Each frame: `foes` are those the group is fighting, or has just killed.
    pub fn step<'a>(&mut self, now: i64, foes: impl Iterator<Item = Foe<'a>>) {
        for f in foes {
            let n = self.near.entry(f.id).or_insert_with(|| (f.name.to_string(), f.level, now, f.alive));
            if f.alive || n.3 {
                (n.2, n.3) = (now, f.alive);
            }
            if f.alive {
                self.stir = self.stir.max(now);
            }
            if let Some(p) = self.now.as_mut().filter(|_| f.alive || now - n.2 <= JUST) {
                p.met(f.id, f.name, f.level);
            }
        }
        // (a dead one is remembered while it may still be somebody's target)
        self.near.retain(|_, n| now - n.2 <= if n.3 { JUST } else { 600_000 });
        // (one nothing was seen in, a dummy's or one out of view, is as long as the
        // server's)
        if self.now.as_ref().is_some_and(|p| !p.foes.is_empty()) && now - self.stir >= QUIET {
            self.close();
        }
    }

    /// The fight under way is over: among those kept, and in the sum.
    fn close(&mut self) {
        let Some(mut p) = self.now.take() else { return };
        p.lately.clear();
        for (k, part) in p.parts.iter().filter(|p| p.1.from.is_some()) {
            let ms = p.time(part);
            self.sums.entry(k.clone()).and_modify(|s| { s.did.add(&part.did); s.ms += ms }).or_insert_with(|| Sum { did: part.did.clone(), ms });
        }
        for (s, w) in self.sum_whole.iter_mut().zip(p.whole) {
            s.iter_mut().zip(w).for_each(|(s, w)| *s += w);
        }
        self.sum_ms += p.clock().max(LEAST_MS);
        (self.told.done, self.told.done_whole) = (self.told.who.clone(), self.told.whole);
        self.past.push_front(p);
        self.past.truncate(KEPT);
    }

    /// What was healed after the last fight, with no other begun: the last fight's.
    fn leftover(&mut self) {
        let t = &mut self.told;
        if t.whole == t.done_whole || self.now.is_some() {
            return;
        }
        let Some(p) = self.past.front_mut() else { return };
        let clock = p.clock();
        for (k, v) in &t.who {
            let more = since(v, t.done.get(k));
            if more.figures(false) == [0; METRICS] {
                continue;
            }
            let part = p.parts.entry(k.clone()).or_insert_with(|| Part { did: Total { damage: 0, pet: 0, heal: 0, heal_pet: 0, power: 0, taken: 0, merc: [0; METRICS], ..v.clone() }, from: None });
            part.did.add(&more);
            let new = part.from.is_none();
            part.from.get_or_insert(clock);
            let ms = clock.min(ROUND).max(LEAST_MS);
            self.sums.entry(k.clone()).and_modify(|s| { s.did.add(&more); if new { s.ms += ms } }).or_insert_with(|| Sum { did: more.clone(), ms });
        }
        for i in 0..2 {
            for k in 0..METRICS {
                let more = t.whole[i][k].saturating_sub(t.done_whole[i][k]);
                p.whole[i][k] += more;
                self.sum_whole[i][k] += more;
            }
        }
        (t.done, t.done_whole) = (t.who.clone(), t.whole);
    }

    /// All of it cleared; a fight that is on is counted from here.
    pub fn reset(&mut self) {
        let mut told = std::mem::take(&mut self.told);
        (told.done, told.done_whole) = (told.who.clone(), told.whole);
        *self = Tally { told, near: std::mem::take(&mut self.near), heals: self.heals, takes: self.takes, ..Default::default() };
    }

    /// The fights there are to look at, the newest first.
    fn all(&self) -> impl Iterator<Item = &Pull> {
        self.now.iter().chain(&self.past)
    }

    /// An older fight (1) or a newer one shown.
    pub fn turn(&mut self, by: i32) {
        let nos: Vec<u32> = self.all().map(|p| p.no).collect();
        let at = self.back.and_then(|b| nos.iter().position(|n| *n == b)).unwrap_or(0) as i32;
        let to = (at + by).clamp(0, nos.len().max(1) as i32 - 1) as usize;
        self.back = if to == 0 { None } else { nos.get(to).copied() };
    }

    /// The meter at `now`.
    pub fn sheet(&self, look: Look, now: i64) -> Sheet {
        let sort = match look.sort {
            Metric::Healing | Metric::Power if !self.heals => Metric::Damage,
            Metric::Taken if !self.takes => Metric::Damage,
            m => m,
        };
        let mut s = Sheet { overall: look.overall, sort, heals: self.heals, takes: self.takes, fights: self.fights, mercs: self.mercs.then_some(look.hide_mercs), ..Default::default() };
        let which = usize::from(look.hide_mercs);
        // everybody, with their own time and where they were ten seconds ago
        let mut who: Vec<(Key, Total, u64, Option<(u64, f64)>)> = Vec::new();
        if look.overall {
            s.title = "Overall".into();
            let mut sums = self.sums.clone();
            (s.ms, s.whole) = (self.sum_ms, self.sum_whole[which][sort as usize]);
            if let Some(p) = &self.now {
                for (k, part) in p.parts.iter().filter(|p| p.1.from.is_some()) {
                    let ms = p.time(part);
                    sums.entry(k.clone()).and_modify(|s| { s.did.add(&part.did); s.ms += ms }).or_insert_with(|| Sum { did: part.did.clone(), ms });
                }
                s.ms += p.clock().max(LEAST_MS);
                s.whole += p.whole[which][sort as usize];
                s.live = true;
            }
            who.extend(sums.into_iter().map(|(k, mut v)| { v.did.left = false; (k, v.did, v.ms, None) }));
        } else {
            let at = self.back.and_then(|b| self.all().position(|p| p.no == b)).unwrap_or(0);
            let Some(p) = self.all().nth(at) else {
                s.title = "DPS Meter".into();
                return s;
            };
            s.live = self.now.as_ref().is_some_and(|n| n.no == p.no);
            s.title = p.name().unwrap_or_else(|| if s.live { "Fight".into() } else { "Last Fight".into() });
            (s.ms, s.whole) = (p.clock().max(LEAST_MS), p.whole[which][sort as usize]);
            (s.newer, s.older) = (at > 0, at + 1 < self.all().count());
            let then = p.lately.iter().rev().find(|l| l.0 <= now - LATELY).or(p.lately.front());
            for (k, part) in &p.parts {
                let before = then.filter(|_| s.live).map(|(t, had)| {
                    // (from nothing, where it has not been on that long)
                    let had = if *t <= now - LATELY { had.get(k).map_or(0, |h| h[sort as usize]) } else { 0 };
                    (had, (now - t).clamp(1_000, LATELY).max(p.clock().min(LATELY as u64) as i64) as f64 / 1000.0)
                });
                who.push((k.clone(), part.did.clone(), p.time(part), before));
            }
        }
        // the mercs: a line each, taken off their owners', or none
        let apart = look.merc_rows && !look.hide_mercs;
        if apart {
            for m in who.iter().filter(|w| !w.0.0.is_empty()).map(|w| (w.0.0.clone(), w.1.figures(false))).collect::<Vec<_>>() {
                if let Some(o) = who.iter_mut().find(|w| w.0.0.is_empty() && w.0.1 == m.0) {
                    o.1.merc.iter_mut().zip(m.1).for_each(|(a, b)| *a = a.saturating_sub(b));
                }
            }
        } else {
            who.retain(|w| w.0.0.is_empty());
        }
        let few = who.iter().filter(|w| w.0.0.is_empty()).count() <= 10;
        for ((owner, name), t, time, before) in who {
            let all = t.figures(look.hide_mercs);
            let v = all[sort as usize];
            // (a raid's idle hands are not listed, nor a merc's)
            if v == 0 && !t.own && (!few || !owner.is_empty() || look.overall) {
                continue;
            }
            let secs = time.max(LEAST_MS) as f64 / 1000.0;
            let merc = if owner.is_empty() && !look.hide_mercs { t.merc[sort as usize].min(v) } else { 0 };
            s.rows.push(Entry {
                rank: 0,
                name,
                owner: Some(owner).filter(|o| !o.is_empty()),
                class: t.class,
                own: t.own,
                left: t.left,
                all,
                rates: all.map(|v| v as f64 / secs),
                time,
                share: if s.whole > 0 { (v as f64 / s.whole as f64).min(1.0) } else { 0.0 },
                bar: 0.0,
                pet: match sort { Metric::Damage => t.pet, Metric::Healing => t.heal_pet, _ => 0 }.min(v - merc),
                merc,
                lately: before.map(|(had, secs)| t.figures(false)[sort as usize].saturating_sub(had) as f64 / secs),
            });
        }
        s.rows.sort_by(|a, b| b.all[sort as usize].cmp(&a.all[sort as usize]).then_with(|| b.all[0].cmp(&a.all[0])).then_with(|| a.name.cmp(&b.name)));
        let top = s.rows.first().map_or(1, |r| r.all[sort as usize].max(1)) as f64;
        for (i, r) in s.rows.iter_mut().enumerate() {
            (r.rank, r.bar) = (i + 1, (r.all[sort as usize] as f64 / top) as f32);
        }
        s.rate = s.whole as f64 / (s.ms.max(LEAST_MS) as f64 / 1000.0);
        s
    }
}

/// The lines `slots` of them show from `first`: the player's own in the last where it would
/// not be seen.
pub fn seen(rows: &[Entry], first: usize, slots: usize) -> Vec<usize> {
    let slots = slots.min(rows.len());
    let first = first.min(rows.len() - slots);
    let mut out: Vec<usize> = (first..first + slots).collect();
    if let Some(o) = rows.iter().position(|r| r.own)
        && !out.contains(&o)
        && let Some(l) = out.last_mut()
    {
        *l = o;
    }
    out
}

// ---------------------------------------------------------------- the panel

/// What a click on the panel does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Sort(Metric),
    View(View),
    Mercs,
    /// an older fight (1), or a newer one
    Turn(i32),
    Reset,
    /// a line, by its place
    Row(usize),
}

/// The PC interface's panel (`Shown::own`): drawn in place of the game's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Own {
    pub sheet: Sheet,
    pub columns: Columns,
    /// how far under the column's foot it may go, before the quests make room
    pub under: i32,
    pub lit: Option<Do>,
}

/// From its side to what is on it, and its parts' heights: the title, the tabs, the
/// headings (with more than one rate), a line, the foot.
const PAD: i32 = 5;
const TITLE: i32 = 17;
const TABS: i32 = 14;
const HEADS: i32 = 9;
const LINE: i32 = 14;
const FOOT: i32 = 17;
/// The lines a full group has: always seen.
const GROUP: usize = 6;
const CREAM: [f32; 4] = [1.0, 0.95, 0.80, 1.0];
const PALE: [f32; 4] = [0.96, 0.95, 0.90, 1.0];
const FAINT: [f32; 4] = [0.55, 0.53, 0.48, 1.0];
const HIRED: [f32; 4] = [0.88, 0.72, 0.98, 1.0];

impl Own {
    fn heads(&self) -> bool {
        self.columns.metrics().len() > 1
    }

    /// The rates of a line, left to right.
    fn rates(&self) -> Vec<Metric> {
        let counted = |m: &Metric| match m {
            Metric::Damage => true,
            Metric::Healing | Metric::Power => self.sheet.heals,
            Metric::Taken => self.sheet.takes,
        };
        let mut v: Vec<Metric> = if self.heads() { self.columns.metrics().to_vec() } else { Vec::new() };
        if !v.contains(&self.sheet.sort) {
            v.push(self.sheet.sort);
        }
        v.retain(counted);
        v
    }
}

/// The panel, and what a click does where on it (`hud.rs`): as `dpsmeter::panel` for the
/// game's.
pub(super) fn own_panel(own: &Own, first: usize, most_rows: usize, room: i32) -> Panel {
    let chrome = TITLE + TABS + if own.heads() { HEADS } else { 0 } + FOOT + 3;
    let n = own.sheet.rows.len().max(1);
    let most = if most_rows == 0 { n } else { n.min(most_rows) };
    let give = if most_rows == 0 { room.max(chrome + n.min(GROUP) as i32 * LINE) } else { room.max(chrome + LINE) };
    let slots = most.min((give.saturating_add(own.under).saturating_sub(chrome) / LINE).max(1) as usize);
    let h = chrome + slots as i32 * LINE;
    let bottom = COLUMN[3] + (h.saturating_sub(room)).clamp(0, own.under);
    let (x0, x1, top) = (COLUMN[0], COLUMN[2], bottom - h);
    let rows = [x0, bottom - FOOT - slots as i32 * LINE, x1, bottom - FOOT];
    let at = seen(&own.sheet.rows, first, slots);
    let mut does: Vec<([i32; 4], Do)> = Vec::new();
    let s = &own.sheet;
    let (l, r) = (x0 + PAD, x1 - PAD);
    if !s.overall && (s.older || s.newer) {
        for (k, on, by) in [(1, s.older, 1), (0, s.newer, -1)] {
            if on {
                does.push(([r - 12 * (k + 1), top + 3, r - 12 * k, top + 15], Do::Turn(by)));
            }
        }
    }
    let tabs: Vec<Metric> = [(Metric::Damage, true), (Metric::Healing, s.heals), (Metric::Taken, s.takes), (Metric::Power, s.heals)].into_iter().filter(|t| t.1).map(|t| t.0).collect();
    let n = tabs.len() as i32;
    let wide = (r - l - 2 * (n - 1)) / n;
    for (k, m) in tabs.iter().enumerate() {
        let x = l + k as i32 * (wide + 2);
        does.push(([x, top + TITLE, if k as i32 == n - 1 { r } else { x + wide }, top + TITLE + TABS - 2], Do::Sort(*m)));
    }
    does.extend(at.iter().enumerate().map(|(k, i)| ([x0, rows[1] + k as i32 * LINE, x1, rows[1] + (k as i32 + 1) * LINE], Do::Row(*i))));
    let foot = [bottom - FOOT + 2, bottom - 4];
    let mut x = l;
    for (w, d) in [(28, Some(Do::View(View::Fight))), (36, Some(Do::View(View::Overall))), (31, s.mercs.map(|_| Do::Mercs))] {
        if let Some(d) = d {
            does.push(([x, foot[0], x + w, foot[1]], d));
            x += w + 2;
        }
    }
    does.push(([r - 28, foot[0], r, foot[1]], Do::Reset));
    Panel {
        rect: [x0, top, x1, bottom],
        view: [0; 4],
        reset: [0; 4],
        merc_filter: None,
        rows: [0; 4],
        shown: at.into_iter().map(Item::Line).collect(),
        items: s.rows.len(),
        room: s.rows.len().saturating_sub(slots),
        does,
    }
}

/// The foot of what is over the panel in the column (`hud.rs`, the quests' and the
/// factions'), as piece `over` draws: where Move HUD has the panel lower than its own
/// place, or smaller, they have the room that leaves.
pub fn foot_over(over: crate::hudlayout::Piece, p: &Panel, b: crate::hudlayout::Beyond) -> i32 {
    use crate::hudlayout::{Piece, frame_point, local_point};
    let theirs = p.rect[1] - GAP;
    if p.does.is_empty() {
        return theirs;
    }
    let top = frame_point(Piece::Meter, [p.rect[0] as f32, p.rect[1] as f32], b);
    (local_point(over, top, b)[1].round() as i32 - GAP).clamp(theirs, COLUMN[3].max(theirs))
}

/// A small button, or a tab: `on` the one that is chosen.
fn chip(r: &mut UiRaster, at: [i32; 4], word: &str, on: bool, lit: bool) {
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let [x, y, w, h] = [at[0], at[1], at[2] - at[0], at[3] - at[1]].map(|v| v as f32);
    if crate::skin::stone::on() {
        let tint = match (on, lit) {
            (true, true) => [1.40, 1.04, 0.56, 1.0],
            (true, false) => [1.12, 0.82, 0.43, 1.0],
            (false, true) => [0.86, 0.80, 0.68, 1.0],
            _ => [0.50, 0.48, 0.45, 1.0],
        };
        paint::shape(r, white, Shape::Block(Slab::Light), [x, y, w, h], 0.0, tint);
        paint::shape(r, white, Shape::Up, [x + 0.6, y + h * 0.4, w - 1.2, h * 0.6 - 0.6], 0.0, [0.0, 0.0, 0.0, 0.34]);
    } else {
        let ground = match (on, lit) {
            (true, true) => [0.40, 0.32, 0.16, 1.0],
            (true, false) => [0.31, 0.25, 0.125, 1.0],
            (false, true) => [0.17, 0.20, 0.29, 1.0],
            _ => [0.10, 0.12, 0.17, 1.0],
        };
        paint::shape(r, white, Shape::Round, [x, y, w, h], 2.8, ground);
        paint::shape(r, white, Shape::Ring, [x, y, w, h], 2.8, if on { [GOLD[0], GOLD[1], GOLD[2], 0.7] } else { [0.36, 0.41, 0.52, 0.5] });
    }
    let k = 0.50;
    let word = paint::fit(&r.ui, font, k, word, w - 3.0);
    let (tx, ty) = (x + (w - paint::width(&r.ui, font, k, &word)) / 2.0, level(y, h, k));
    paint::text(r, font, tx + 0.5, ty + 0.6, k, [0.0, 0.0, 0.0, 0.8], &word);
    paint::text(r, font, tx, ty, k, if on { CREAM } else if lit { GOLD } else { DIM }, &word);
}

/// Where a line of text `k` tall is in the middle of `y`, `h`.
fn level(y: f32, h: f32, k: f32) -> f32 {
    y + h / 2.0 - 11.4 * k
}

fn tab_name(m: Metric) -> &'static str {
    match m {
        Metric::Damage => "Damage",
        Metric::Healing => "Healing",
        Metric::Power => "Power",
        Metric::Taken => "Taken",
    }
}

/// The panel drawn; false where the skin has nothing to draw with.
pub(super) fn draw_own(ui: &mut UiRaster, own: &Own, p: &Panel) -> bool {
    let Some((font, white, _)) = paint::fonts(ui) else { return false };
    let s = &own.sheet;
    let [x0, top, x1, bottom] = p.rect.map(|v| v as f32);
    let (l, r) = (x0 + PAD as f32, x1 - PAD as f32);
    paint::panel(ui, white, x0, top, x1 - x0, bottom - top);
    // the title: the fight's clock and the arrows at its right
    let mut right = r;
    if !s.overall && (s.older || s.newer) {
        for (k, on, by, d) in [(1.0, s.older, 1, 1u8), (0.0, s.newer, -1, 0)] {
            let lit = own.lit == Some(Do::Turn(by));
            let ink = if !on { [0.5, 0.48, 0.42, 0.35] } else if lit { GOLD } else { [GOLD[0], GOLD[1], GOLD[2], 0.72] };
            if lit {
                paint::shape(ui, white, Shape::Round, [r - 12.0 * (k + 1.0), top + 3.0, 12.0, 12.0], 2.5, [GOLD[0], GOLD[1], GOLD[2], 0.20]);
            }
            crate::skin::window::arrow(ui, white, r - 12.0 * (k + 1.0), top + 3.0, 12.0, 12.0, d, ink);
        }
        right -= 28.0;
    }
    if s.ms > 0 {
        let word = clock(s.ms / 1000);
        paint::text_right(ui, font, right, level(top + 1.0, TITLE as f32, 0.56), 0.56, if s.live { PALE } else { DIM }, &word);
        right -= paint::width(&ui.ui, font, 0.56, &word) + 5.0;
    }
    let mut x = l + 2.0;
    if s.live {
        paint::shape(ui, white, Shape::Round, [x, top + 7.0, 4.4, 4.4], 2.2, FOE);
        x += 8.0;
    }
    let face = paint::name_face(ui, font);
    let title = paint::fit(&ui.ui, face, 0.66, &s.title, right - x);
    if crate::skin::stone::on() { paint::name(ui, x, level(top, TITLE as f32, 0.66), 0.66, GOLD, &title) } else { paint::text(ui, font, x, level(top, TITLE as f32, 0.66), 0.66, GOLD, &title) }
    // the tabs, and the foot's buttons
    for (at, d) in &p.does {
        let lit = own.lit == Some(*d);
        match d {
            Do::Sort(m) => chip(ui, *at, tab_name(*m), *m == s.sort, lit),
            Do::View(View::Fight) => chip(ui, *at, "Fight", !s.overall, lit),
            Do::View(View::Overall) => chip(ui, *at, "Overall", s.overall, lit),
            Do::Mercs => chip(ui, *at, "Mercs", s.mercs == Some(false), lit),
            Do::Reset => chip(ui, *at, "Reset", false, lit),
            Do::Turn(_) | Do::Row(_) => {}
        }
    }
    let foot = (bottom - FOOT as f32 + 2.0, FOOT as f32 - 6.0);
    if s.whole > 0 {
        paint::text_right(ui, font, r - 32.0, level(foot.0, foot.1, 0.56), 0.56, PALE, &format!("{} {}", rate(s.rate), s.sort.unit()));
    }
    // what each line says at its right, from the right: its share, and its rates
    let rates = own.rates();
    let step = if rates.len() > 2 { 27.0 } else { 31.0 };
    let share = r - 3.0;
    let column = |k: usize| share - 23.0 - (rates.len() - 1 - k) as f32 * step;
    let first = p.does.iter().find_map(|d| matches!(d.1, Do::Row(_)).then_some(d.0[1])).unwrap_or(p.rect[3] - FOOT - LINE) as f32;
    if own.heads() {
        for (k, m) in rates.iter().enumerate() {
            paint::text_right(ui, font, column(k), level(first - HEADS as f32, HEADS as f32, 0.42), 0.42, if *m == s.sort { GOLD } else { DIM }, m.name());
        }
    }
    if s.rows.is_empty() {
        let word = "No fight yet";
        let w = paint::width(&ui.ui, font, 0.54, word);
        paint::text(ui, font, (x0 + x1 - w) / 2.0, level(first, LINE as f32, 0.54), 0.54, DIM, word);
    }
    for (at, d) in &p.does {
        let Do::Row(i) = d else { continue };
        let Some(e) = s.rows.get(*i) else { continue };
        let y = at[1] as f32;
        let lit = own.lit == Some(*d);
        // its class's emblem, and its bar
        if let Some(t) = crate::skin::class_emblem(i32::from(e.class)) {
            crate::skin::unit_crest(ui, t, [l + 6.5, y + LINE as f32 / 2.0], [13.0, 10.5]);
        }
        let [bx, by, bw, bh] = [l + 15.0, y + 1.6, r - l - 15.6, LINE as f32 - 3.4];
        let [cr, cg, cb] = class_colour(e.class);
        let fade = if e.left { 0.5 } else { 1.0 };
        paint::bar(ui, white, bx, by, bw, bh, e.bar, [cr, cg, cb, fade]);
        // the parts of it that are its pet's and its mercs', at the bar's end
        let whole = e.all[s.sort as usize].max(1) as f32;
        let (fill, merc) = (bw * e.bar, bw * e.bar * e.merc as f32 / whole);
        let pet = bw * e.bar * e.pet as f32 / whole;
        paint::rect(ui, white, bx + fill - merc, by + 0.8, merc, bh - 1.6, [0.62, 0.20, 0.86, 0.55]);
        paint::rect(ui, white, bx + fill - merc - pet, by + 0.8, pet, bh - 1.6, [0.0, 0.0, 0.0, 0.30]);
        // (words over a bright bar)
        paint::shape(ui, white, Shape::Round, [bx, by, bw, bh], 2.0, [0.0, 0.0, 0.0, if lit { 0.12 } else { 0.30 }]);
        if e.own || lit {
            paint::shape(ui, white, Shape::Ring, [bx - 0.6, by - 0.6, bw + 1.2, bh + 1.2], 2.6, [GOLD[0], GOLD[1], GOLD[2], if e.own { 0.85 } else { 0.5 }]);
        }
        let k = 0.54;
        let ty = level(by, bh, k);
        let said = |ui: &mut UiRaster, right: f32, k: f32, ink: [f32; 4], word: &str| {
            let ty = level(by, bh, k);
            paint::text_right(ui, font, right + 0.5, ty + 0.6, k, [0.0, 0.0, 0.0, 0.85], word);
            paint::text_right(ui, font, right, ty, k, ink, word);
            right - paint::width(&ui.ui, font, k, word)
        };
        // (who did none of it is quieter)
        let none = e.all[s.sort as usize] == 0;
        let (soft, loud) = if none { (FAINT, FAINT) } else { ([0.84, 0.82, 0.76, 1.0], PALE) };
        said(ui, share, 0.48, soft, &percent(e.share));
        let mut end = share;
        for (c, m) in rates.iter().enumerate().rev() {
            end = said(ui, column(c), k, if e.all[*m as usize] == 0 { FAINT } else if *m == s.sort { loud } else { [0.80, 0.78, 0.72, 1.0] }, &rate(e.rates[*m as usize]));
        }
        if rates.len() == 1 {
            end = said(ui, column(0) - 31.0, 0.48, soft, &amount(e.all[s.sort as usize]));
        }
        let name = match &e.owner {
            Some(o) => format!("{} ({o})", e.name),
            None => e.name.clone(),
        };
        let name = paint::fit(&ui.ui, font, k, &name, end - bx - 8.0);
        let ink = if e.left { DIM } else if e.own { GOLD } else if e.owner.is_some() { HIRED } else { PALE };
        paint::text(ui, font, bx + 4.5, ty + 0.6, k, [0.0, 0.0, 0.0, 0.85], &name);
        paint::text(ui, font, bx + 4.0, ty, k, ink, &name);
    }
    true
}

#[cfg(test)]
mod tally_tests {
    use super::*;

    /// The server's meter (`eqoa-server`'s `entity/dpsmeter.go`): every hit counted as it
    /// lands, the fight told of each half second at the most often, a second after the last
    /// word at the least, over ten seconds after its last hit.
    #[derive(Default)]
    struct Server {
        id: u32,
        live: bool,
        start: i64,
        last: i64,
        who: Vec<(String, u64)>,
        sent: i64,
        changed: bool,
    }

    impl Server {
        fn hit(&mut self, now: i64, name: &str, n: u64) {
            if !self.live {
                *self = Server { id: self.id + 1, live: true, start: now, last: now, who: self.who.iter().map(|w| (w.0.clone(), 0)).collect(), sent: self.sent, changed: false };
            }
            self.join(name);
            self.who.iter_mut().find(|w| w.0 == name).unwrap().1 += n;
            (self.last, self.changed) = (now, true);
        }

        fn join(&mut self, name: &str) {
            if !self.who.iter().any(|w| w.0 == name) {
                self.who.push((name.into(), 0));
            }
        }

        fn tick(&mut self, now: i64) -> Option<DpsMeter> {
            if !self.live || now % 500 != 0 {
                return None;
            }
            let over = now - self.last >= 10_000;
            if !over && (!self.changed || now - self.sent < 1_000) {
                return None;
            }
            (self.changed, self.sent, self.live) = (false, now, !over);
            let lines: Vec<DpsLine> = self.who.iter().map(|w| DpsLine { own: w.0 == "Me", class: 3, damage: w.1 as u32, name: w.0.clone(), ..Default::default() }).collect();
            Some(DpsMeter { layout: 2, fight: self.id, over, length_ms: (self.last - self.start) as u32, total: lines.iter().map(|l| l.damage).sum(), count: lines.len() as u16, place: 1, lines, ..Default::default() })
        }
    }

    fn sheet(t: &Tally, overall: bool, now: i64) -> Sheet {
        t.sheet(Look { overall, ..Default::default() }, now)
    }

    fn of<'a>(s: &'a Sheet, name: &str) -> &'a Entry {
        s.rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no {name}: {s:?}"))
    }

    /// An evening's hunt against what was truly done: three who each do so much a second
    /// while there is something to hit, one of them come for the last third of it alone, and
    /// walks between of six seconds, which the server takes for the same fight. Every one's
    /// DPS is theirs within a few in a hundred, in the fight, in each before it and in all.
    #[test]
    fn everybody_has_their_own_dps() {
        let (mut srv, mut t, mut old) = (Server::default(), Tally::default(), Meter::default());
        srv.join("Me");
        srv.join("Sorinthe");
        // a hit of so much each so many ms
        let hands = [("Me", 1_500, 90u64), ("Sorinthe", 2_400, 300), ("Late", 900, 45)];
        let close = |got: f64, want: f64| (got / want - 1.0).abs() < 0.04;
        let mut now = 10_000;
        // what each truly did, and the time they had for it
        let mut done = BTreeMap::<&str, (u64, i64)>::new();
        for pull in 0..30u32 {
            if pull == 20 {
                srv.join("Late");
            }
            let end = now + 24_000 + i64::from(pull % 5) * 3_000;
            let (began, mut last) = (now, now);
            let mut here = BTreeMap::<&str, (u64, i64)>::new();
            while now < end + 6_000 {
                for (name, each, n) in hands.iter().filter(|h| h.0 != "Late" || pull >= 20) {
                    if now < end && (now - began) % each == 0 {
                        srv.hit(now, name, *n);
                        here.entry(name).or_insert((0, now)).0 += n;
                        last = now;
                    }
                }
                if let Some(m) = srv.tick(now) {
                    t.take(&m, now);
                    old.take(m);
                }
                let foe = Foe { id: pull + 1, name: "Gnoll Scout", level: 20, alive: now < end };
                t.step(now, std::iter::once(foe));
                now += 100;
            }
            let s = sheet(&t, false, now);
            assert_eq!((s.title.as_str(), s.live, s.fights), ("Gnoll Scout", false, pull + 1), "a fight of its own");
            for (name, (n, first)) in &here {
                let (got, want) = (of(&s, name), *n as f64 * 1000.0 / (last - first) as f64);
                assert!(got.all[0] == *n && close(got.rates[0], want), "{pull}: {name} {} for {want}", got.rates[0]);
                let d = done.entry(name).or_default();
                (d.0, d.1) = (d.0 + n, d.1 + last - first);
            }
            assert!((s.ms as i64 - (last - began)).abs() <= 500, "{} for {}", s.ms, last - began);
        }
        let s = sheet(&t, true, now);
        for r in &s.rows {
            let (n, ms) = done[r.name.as_str()];
            assert_eq!(r.all[0], n, "every hit of {}'s", r.name);
            assert!(close(r.rates[0], n as f64 * 1000.0 / ms as f64), "{} {} for {n} in {ms}", r.name, r.rates[0]);
        }
        assert_eq!(s.rows.iter().map(|r| r.all[0]).sum::<u64>(), s.whole);
        // the control: the game's own way, all of it over all the time there was
        let was = old.shown(View::Overall, "");
        let late = was.rows.iter().find(|r| r.name == "Late").unwrap();
        let (n, ms) = done["Late"];
        let truth = n as f64 * 1000.0 / ms as f64;
        assert_eq!(late.damage, n, "the figures were right");
        println!("Late: {truth:.1} true, {:.1} here, {:.1} the old way", of(&s, "Late").rates[0], late.dps);
        assert!(late.dps < truth * 0.4, "{}", late.dps);
        // looked back at, one by one
        assert!(s.fights == 30 && t.past.len() == KEPT);
        t.turn(1);
        let one = sheet(&t, false, now);
        assert!(one.newer && one.older && one.title == "Gnoll Scout");
        t.turn(100);
        assert!(!sheet(&t, false, now).older);
        t.turn(-100);
        assert!(!sheet(&t, false, now).newer);
    }

    fn msg(id: u32, ms: u32, over: bool, who: &[(&str, u32)]) -> DpsMeter {
        let lines: Vec<DpsLine> = who.iter().map(|w| DpsLine { own: w.0 == "Me", class: 3, damage: w.1, name: w.0.into(), ..Default::default() }).collect();
        DpsMeter { layout: 2, fight: id, over, length_ms: ms, total: lines.iter().map(|l| l.damage).sum(), count: lines.len() as u16, place: 1, lines, ..Default::default() }
    }

    /// Who comes into it late has their own time, a last blow is no burst, whoever a message
    /// leaves out is not forgotten; one nothing is seen in is as long as the server's.
    #[test]
    fn ones_own_time_in_a_fight() {
        let mut t = Tally::default();
        assert_eq!(sheet(&t, false, 0).title, "DPS Meter");
        for k in 1..=20u32 {
            let mut who = vec![("Me", 100 * k), ("Ord", 50 * k)];
            if k > 10 {
                who.push(("Kel", 80 * (k - 10)));
            }
            if k == 20 {
                who.push(("Vox", 500));
                who.remove(1);
            }
            let mut m = msg(1, k * 1000, false, &who);
            m.total = 100 * k + 50 * k + if k > 10 { 80 * (k - 10) } else { 0 } + if k == 20 { 500 } else { 0 };
            t.take(&m, i64::from(k) * 1000);
            t.step(i64::from(k) * 1000, std::iter::empty());
        }
        let s = sheet(&t, false, 20_000);
        assert_eq!((s.title.as_str(), s.live, s.ms), ("Fight", true, 20_000));
        assert_eq!((of(&s, "Me").rates[0], of(&s, "Ord").all[0]), (100.0, 950), "left out of the last word, what they had");
        assert!((of(&s, "Kel").rates[0] - 80.0).abs() < 1.0, "{:?}", of(&s, "Kel"));
        assert!((of(&s, "Vox").rates[0] - 500.0 / 6.0).abs() < 0.1, "a round at the least");
        assert!((of(&s, "Me").lately.unwrap() - 100.0).abs() < 1.0);
        // quiet a long while, but nothing seen of what it was with: the server says when
        t.step(29_000, std::iter::empty());
        assert!(sheet(&t, false, 29_000).live && of(&sheet(&t, false, 29_000), "Me").lately.unwrap() < 15.0);
        t.take(&msg(1, 20_000, true, &[("Me", 2000)]), 30_000);
        assert!(!sheet(&t, false, 30_000).live && of(&sheet(&t, false, 30_000), "Me").lately.is_none());
    }

    /// Cleared in the middle of a fight, it goes on counting from there; another group's
    /// fight, or one after a restart, is another.
    #[test]
    fn cleared_and_begun_again() {
        let mut t = Tally::default();
        t.take(&msg(1, 0, false, &[("Me", 100)]), 1_000);
        t.take(&msg(1, 9_000, false, &[("Me", 1000)]), 10_000);
        t.reset();
        assert!(sheet(&t, false, 10_000).rows.is_empty() && sheet(&t, true, 10_000).rows.is_empty());
        t.take(&msg(1, 10_000, false, &[("Me", 1200)]), 11_000);
        t.take(&msg(1, 19_500, false, &[("Me", 3000)]), 20_500);
        let s = sheet(&t, true, 20_500);
        assert_eq!((of(&s, "Me").all[0], s.ms), (2000, 10_000));
        t.take(&msg(2, 0, false, &[("Me", 5), ("Kel", 7)]), 21_000);
        let s = sheet(&t, false, 21_000);
        assert_eq!((s.rows.len(), of(&s, "Me").all[0], s.older), (2, 5, true));
        assert_eq!(of(&sheet(&t, true, 21_000), "Me").all[0], 2005);
        // the first one's last word, late: nothing of it twice
        t.take(&msg(1, 20_000, true, &[("Me", 3100)]), 21_500);
        t.take(&msg(2, 2_000, true, &[("Me", 50), ("Kel", 7)]), 23_000);
        assert_eq!(of(&sheet(&t, true, 23_000), "Me").all[0], 2150);
    }

    /// Foes that fall at the first blow, one every eight seconds: a fight each, by name;
    /// what is healed after the last of them is its own, and counted once.
    #[test]
    fn a_foe_gone_at_once_is_a_fight() {
        let mut t = Tally::default();
        let mut done = 0;
        for n in 0..5u32 {
            let at = i64::from(n) * 8_000 + 1_000;
            done += 700;
            for ms in (0..8_000).step_by(50) {
                if ms == 400 {
                    t.take(&msg(9, n * 8_000, false, &[("Me", done)]), at + ms);
                }
                // its corpse is still the target until the next
                t.step(at + ms, std::iter::once(Foe { id: 50 + n, name: "Rat", level: 1 + n as u8, alive: false }));
            }
            let s = sheet(&t, false, at + 8_000);
            assert_eq!((s.title.as_str(), s.fights, s.live, of(&s, "Me").all[0]), ("Rat", n + 1, false, 700));
        }
        let mut m = msg(9, 32_000, false, &[("Me", done)]);
        (m.heal_total, m.lines[0].heal) = (90, 90);
        t.take(&m, 45_000);
        m.over = true;
        t.take(&m, 46_000);
        t.take(&m, 46_500);
        let healed = |t: &Tally, overall| t.sheet(Look { overall, sort: Metric::Healing, ..Default::default() }, 47_000);
        assert_eq!([false, true].map(|o| (healed(&t, o).whole, of(&healed(&t, o), "Me").all)), [(90, [700, 90, 0, 0]), (90, [3500, 90, 0, 0])]);
    }

    /// The mercs: in their owner's line, on their own, or left out; the whole goes with it.
    #[test]
    fn the_mercs_as_they_are_wanted() {
        let mut t = Tally::default();
        let mut m = msg(1, 10_000, false, &[("Me", 400), ("Kel", 500)]);
        m.layout = net::session::DPS_METER_LAYOUT;
        m.total = 1700;
        m.without_mercs = Some(net::session::DpsRankedTotals { totals: [900, 0, 0], places: [2, 0, 0] });
        m.lines[0].merc_share = [800, 0, 0];
        m.merc_lines = vec![DpsLine { merc: true, own_merc: true, damage: 800, owner: "Me".into(), name: "Ord".into(), class: 9, ..Default::default() }];
        t.take(&m, 1_000);
        let look = |hide_mercs, merc_rows| t.sheet(Look { hide_mercs, merc_rows, ..Default::default() }, 1_000);
        let said = |s: &Sheet| s.rows.iter().map(|r| (r.name.clone(), r.all[0], (r.share * 100.0).round() as i32)).collect::<Vec<_>>();
        assert_eq!(said(&look(false, false)), [("Me".to_string(), 1200, 71), ("Kel".into(), 500, 29)]);
        assert_eq!((look(false, false).rows[0].merc, look(false, false).mercs), (800, Some(false)));
        assert_eq!(said(&look(false, true)), [("Ord".to_string(), 800, 47), ("Kel".into(), 500, 29), ("Me".into(), 400, 24)]);
        assert_eq!(look(false, true).rows[0].owner.as_deref(), Some("Me"));
        assert_eq!(said(&look(true, true)), [("Kel".to_string(), 500, 56), ("Me".into(), 400, 44)]);
        assert_eq!(look(true, false).whole, 900);
    }

    /// The panel's parts do not lie over each other whatever it shows, a full group is
    /// always seen, and what the quests leave it is gone past only under its foot.
    #[test]
    fn the_panels_parts() {
        let own = |n: usize, columns, under| {
            let rows = (0..n).map(|i| Entry { own: i == n - 1, ..Default::default() }).collect();
            Own { sheet: Sheet { rows, heals: true, takes: true, older: true, newer: true, mercs: Some(false), ..Default::default() }, columns, under, lit: None }
        };
        for n in [0, 1, 6, 24] {
            for columns in [Columns::Dps, Columns::All] {
                for (room, under, most) in [(168, 0, 0), (84, 0, 0), (84, 100, 0), (i32::MAX, 0, 10), (20, 0, 5)] {
                    let p = own_panel(&own(n, columns, under), 0, most, room);
                    let lines = p.shown.len();
                    assert!(p.does.iter().all(|(a, _)| a[0] >= p.rect[0] && a[1] >= p.rect[1] && a[2] <= p.rect[2] && a[3] <= p.rect[3] && a[0] < a[2] && a[1] < a[3]), "{p:?}");
                    for (i, (a, _)) in p.does.iter().enumerate() {
                        assert!(p.does[i + 1..].iter().all(|(b, _)| a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1]), "{p:?}");
                    }
                    assert!(p.rect[3] >= COLUMN[3] && p.rect[3] <= COLUMN[3] + under);
                    assert_eq!(p.room, n - lines);
                    assert!(most > 0 || lines >= n.min(GROUP), "{n} {room}: {lines}");
                    assert!(most == 0 || lines <= most);
                    assert!(n == 0 || p.shown.last() == Some(&Item::Line(n - 1)), "one's own line");
                }
            }
        }
    }

    #[test]
    fn ones_own_line_is_always_seen() {
        let rows: Vec<Entry> = (0..20).map(|i| Entry { own: i == 17, ..Default::default() }).collect();
        assert_eq!(seen(&rows, 0, 5), [0, 1, 2, 3, 17]);
        assert_eq!(seen(&rows, 99, 5), [15, 16, 17, 18, 19]);
        assert!(seen(&[], 3, 5).is_empty());
    }
}

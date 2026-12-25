//! What a creature drops, as a pop-up (the full page is `mobwnd`, and the asking and the
//! answer are its): each thing with its picture and its chance, what is likeliest first,
//! under how often it is had. A row for one of a region's many opens to what that
//! region is known to drop near the creature's level (`extras::database`). What it is
//! narrowed by is `sift`'s.

use super::pane::{FOOT_BUTTON, HEAD, MUTED, Pane};
use super::sift::{self, Facts, Mine, One, Pick, Sift};
use super::Act;
use crate::extras::database;
use crate::skin::paint::{DIM, GOLD, WHITE};
use net::dump::NetItem;
use net::mobdetails::{Answer, Details, Row, Source, Status};

const RED: [f32; 4] = [1.0, 0.45, 0.38, 1.0];
const ROW: f32 = 27.0;
const GAP: f32 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a line of the list: a thing looked up, one of many opened or shut
    Line(usize),
    /// only what the player can use
    Mine,
    Sift(sift::Do),
}

/// How often a thing is had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    Always,
    Common,
    Uncommon,
    Rare,
    Quest,
}

impl Band {
    pub fn of(r: &Row) -> Band {
        match r.chance {
            _ if r.source == Source::Quest => Band::Quest,
            10000.. => Band::Always,
            2500.. => Band::Common,
            500.. => Band::Uncommon,
            _ => Band::Rare,
        }
    }

    pub fn word(self) -> (&'static str, &'static str, [f32; 4]) {
        match self {
            Band::Always => ("Every Kill", "", [1.0, 0.80, 0.36, 1.0]),
            Band::Common => ("Common", "25% or better", [0.93, 0.91, 0.84, 1.0]),
            Band::Uncommon => ("Uncommon", "5% to 25%", [0.49, 0.86, 0.45, 1.0]),
            Band::Rare => ("Rare", "under 5%", [0.45, 0.68, 1.0, 1.0]),
            Band::Quest => ("For a Quest", "", [0.85, 0.66, 1.0, 1.0]),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Head(Band, usize),
    /// a thing: its name, its chance in hundredths of a percent, from where
    Thing { name: String, chance: u16, from: &'static str, band: Band },
    /// one of a region's many: whose, how many the server says, and whether it is open
    /// and, with something looked for, how many of them answer
    Many { key: String, place: String, of: Option<usize>, chance: u16, band: Band, open: bool, found: Option<usize> },
    /// what that may be
    May { name: String, band: Band },
    Note(String),
}

#[derive(Default)]
pub struct Drops {
    /// what they are narrowed by, and that as the list was last laid
    pub sift: Sift,
    was: (String, [i32; 5], [Option<i64>; 2]),
    /// how many drops there are, whatever they are narrowed by
    pub all: usize,
    /// all there is to choose from, while a list is down
    ones: Vec<One>,
    pub top: i32,
    pub most: i32,
    /// only what the player can use
    pub mine: bool,
    /// the regions' rows laid open
    pub open: Vec<String>,
    pub lines: Vec<Line>,
    /// asked too soon: how often it has been asked again, and when last
    pub again: (u32, i64),
    /// whom it is about
    pub id: u32,
}

pub struct Said<'a> {
    pub answer: Option<&'a Answer>,
    pub can_use: &'a dyn Fn(&NetItem) -> bool,
    /// what the place the player is in drops, where a row does not say
    pub region: &'a str,
    pub now: i64,
    pub me: Mine,
}

/// A chance in hundredths of a percent, as a number.
pub fn percent(basis: u16) -> String {
    match basis {
        10000.. => "100%".into(),
        1000.. => format!("{}%", basis / 100),
        100.. => format!("{}.{}%", basis / 100, basis / 10 % 10),
        _ => format!("0.{basis:02}%"),
    }
}

fn from(s: Source) -> &'static str {
    match s {
        Source::Own | Source::Held => "Carried",
        Source::Table | Source::Every => "Loot",
        Source::Category => "Region",
        Source::Quest => "Quest",
        Source::Other(_) => "",
    }
}

/// The region a row's words name, by the tables the database has.
fn region<'a>(text: &str, here: &'a str) -> String {
    const PLACES: [&str; 13] = ["Rathe Mountains", "Red Desert", "Deep Jungle", "Arctic", "Desert", "Mountain", "Plains", "Forest", "Marine", "Swamp", "Wetlands", "Wastelands", "Generic"];
    let low = text.to_lowercase();
    PLACES.into_iter().find(|p| low.contains(&p.to_lowercase())).unwrap_or(here).to_string()
}

/// "one of 120 items": how many.
fn many(text: &str) -> Option<usize> {
    let low = text.to_lowercase();
    low.split("one of ").nth(1)?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// What `place` drops nearest `level`, `of` of them at most, the highest first.
pub fn likely(place: &str, level: i64, of: usize) -> Vec<&'static database::Thing> {
    let mut v: Vec<_> = database::get().items.iter().filter(|i| i.from == "mobDrop" && i.place == place).collect();
    v.sort_by_key(|i| ((i.level - level).abs(), i.name));
    v.truncate(of);
    v.sort_by_key(|i| (-i.level, i.name));
    v.dedup_by_key(|i| i.name);
    v
}

/// More than this are not listed of a region's.
const MAY: usize = 60;

impl Drops {
    pub fn begin(&mut self, id: u32) {
        let mut sift = std::mem::take(&mut self.sift);
        sift.next();
        *self = Drops { mine: self.mine, sift, id, ..Default::default() };
    }

    pub fn toggle(&mut self, key: &str) {
        match self.open.iter().position(|k| k == key) {
            Some(i) => {
                self.open.remove(i);
            }
            None => self.open.push(key.to_string()),
        }
    }

    /// The list an answer makes: by how often, then the likeliest first; a thing named
    /// twice is one, its chances put together.
    pub fn lay(&mut self, d: &Details, here: &str, can_use: &dyn Fn(&NetItem) -> bool) {
        let mut things: Vec<Line> = Vec::new();
        for r in d.rows.iter().filter(|r| !r.text.trim().is_empty()) {
            let text = r.text.trim();
            if r.source == Source::Category || (r.pattern == 0 && many(text).is_some()) {
                things.push(Line::Many { key: format!("{text}{}", things.len()), place: region(text, here), of: many(text), chance: r.chance, band: Band::of(r), open: false, found: None });
                continue;
            }
            let quest = r.source == Source::Quest;
            let same = things.iter_mut().find(|t| matches!(t, Line::Thing { name, band, .. } if name.eq_ignore_ascii_case(text) && (*band == Band::Quest) == quest));
            if let Some(Line::Thing { chance, band, .. }) = same {
                // either of two that do not hang on each other
                let miss = (1.0 - f64::from(*chance) / 1e4) * (1.0 - f64::from(r.chance) / 1e4);
                *chance = ((1.0 - miss) * 1e4).round().clamp(0.0, 1e4) as u16;
                if !quest {
                    *band = Band::of(&Row { chance: *chance, ..r.clone() });
                }
                continue;
            }
            things.push(Line::Thing { name: text.to_string(), chance: r.chance, from: from(r.source), band: Band::of(r) });
        }
        self.all = things.len();
        let was = (self.sift.field.text.clone(), self.sift.picked, self.sift.limits());
        if was != self.was {
            (self.was, self.top) = (was, 0);
        }
        let one = |t: &Line| match t {
            Line::Thing { name, band, .. } => Some(One { name: name.clone(), band: *band, facts: Facts::named(name) }),
            _ => None,
        };
        // the player's own: what is not gear is theirs too
        let own = |name: &str| !self.mine || database::record(name).is_none_or(|i| i.item.wear_slot < 0 || can_use(&i));
        things.retain(|t| if let Line::Thing { name, .. } = t { own(name) } else { true });
        // what a region's row may be, near the creature's level
        let sifted = self.sift.any();
        let level = i64::from(d.level);
        let may = |place: &str, of: Option<usize>, band: Band| -> Vec<One> {
            let most = if sifted || self.sift.open.is_some() { of.unwrap_or(usize::MAX) } else { of.unwrap_or(MAY).min(MAY) };
            likely(place, level, most).into_iter().filter(|i| !self.mine || i.wear < 0 || can_use(&i.net())).map(|i| One { name: i.name.to_string(), band, facts: Some(Facts::of(i)) }).collect()
        };
        self.ones = if self.sift.open.is_some() {
            things.iter().flat_map(|t| match t {
                Line::Many { place, of, band, .. } => may(place, *of, *band),
                t => one(t).into_iter().collect(),
            }).collect()
        } else {
            Vec::new()
        };
        if sifted {
            things.retain_mut(|t| match t {
                Line::Many { place, of, band, found, .. } => {
                    let n = may(place, *of, *band).iter().filter(|o| self.sift.keeps(o, None)).count();
                    *found = Some(n);
                    n > 0
                }
                t => one(t).is_none_or(|o| self.sift.keeps(&o, None)),
            });
        }
        // by how often, under headings; or all of them by level or by name, the regions'
        // last
        let sort = self.sift.picked(Pick::Sort);
        let how = |l: &Line| match l {
            Line::Thing { band, chance, name, .. } => (*band, *chance, name.to_lowercase()),
            Line::Many { band, chance, key, .. } => (*band, *chance, key.clone()),
            _ => (Band::Quest, 0, String::new()),
        };
        let strong = |l: &Line| if let Line::Thing { name, .. } = l { Facts::named(name).map_or(0, |f| f.level) } else { 0 };
        let many = |l: &Line| matches!(l, Line::Many { .. });
        match sort {
            1 => things.sort_by_cached_key(|l| (many(l), std::cmp::Reverse(strong(l)), how(l).2)),
            2 => things.sort_by_cached_key(|l| (many(l), how(l).2)),
            _ => things.sort_by_cached_key(|l| { let (b, c, n) = how(l); (b, std::cmp::Reverse(c), n) }),
        }
        let mut lines = Vec::new();
        let mut at = None;
        let all: Vec<Band> = things.iter().map(|t| how(t).0).collect();
        for t in things {
            let band = how(&t).0;
            if sort == 0 && at != Some(band) {
                at = Some(band);
                lines.push(Line::Head(band, all.iter().filter(|b| **b == band).count()));
            }
            let Line::Many { key, place, of, chance, band, found, .. } = t else {
                lines.push(t);
                continue;
            };
            // (narrowed, it is open at what fits)
            let open = found.is_some() || self.open.contains(&key);
            lines.push(Line::Many { key, place: place.clone(), of, chance, band, open, found });
            if open {
                let mut v = may(&place, of, band);
                v.retain(|o| self.sift.keeps(o, None));
                if sort == 2 {
                    v.sort_by_cached_key(|o| o.name.to_lowercase());
                }
                lines.push(Line::Note(if v.is_empty() { "The guide has no list for it.".into() } else { "It may be any of these, among others:".into() }));
                lines.extend(v.into_iter().map(|o| Line::May { name: o.name, band }));
            }
        }
        self.lines = lines;
        if d.left_out {
            self.lines.push(Line::Note("The server knows of more than it sends.".into()));
        }
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    /// A line's height: a heading and a note are not as high as a thing.
    fn high(l: &Line) -> f32 {
        match l {
            Line::Head(..) => HEAD + 5.0,
            Line::Note(_) => 13.0,
            _ => ROW + GAP,
        }
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        // (under a list that is down nothing is lit)
        let over = p.p;
        if self.sift.open.is_some() {
            p.p = None;
        }
        let details = s.answer.and_then(|a| a.details.as_ref().filter(|_| a.status == Status::Shown));
        let mut y = 0.0;
        if let Some(d) = details {
            // how strong it is: its level in its con's colour, its class, how hurt
            let con = [[1.0, 0.36, 0.30, 1.0], [1.0, 0.86, 0.30, 1.0], WHITE, [0.40, 0.55, 1.0, 1.0], [0.55, 0.82, 1.0, 1.0], [0.45, 0.88, 0.45, 1.0]].get(usize::from(d.con)).copied().unwrap_or(WHITE);
            let lv = format!("Level {}", d.level);
            p.text(1.0, 0.0, 0.58, con, &lv);
            let x = 1.0 + p.width(0.58, &lv) + 5.0;
            let class = p.fit(0.58, &d.class, p.w * 0.5 - x);
            p.text(x, 0.0, 0.58, WHITE, &class);
            if d.max_hp > 0 {
                let bar = [p.w * 0.5, 2.6, p.w * 0.5 - 1.0, 10.0];
                p.rect([bar[0] - 0.7, bar[1] - 0.7, bar[2] + 1.4, bar[3] + 1.4], [0.0, 0.0, 0.0, 0.9]);
                p.rect(bar, [0.10, 0.095, 0.085, 1.0]);
                let t = (d.hp as f32 / d.max_hp as f32).clamp(0.0, 1.0);
                if t > 0.0 {
                    p.gem_bar([bar[0], bar[1], bar[2] * t, bar[3]], [0.80, 0.20, 0.17, 1.0]);
                }
                let hp = |n: u32| crate::extras::shelf::thousands(i64::from(n));
                p.middle([bar[0], bar[1] - 0.4, bar[2], bar[3]], 0.50, WHITE, &format!("{} / {}", hp(d.hp), hp(d.max_hp)));
            }
            y = 17.0;
            let said: Vec<String> = d.lines.iter().flat_map(|l| p.wrap(0.52, l, p.w - 2.0)).take(3).collect();
            for l in said {
                p.text(1.0, y, 0.52, DIM, &l);
                y += 12.0;
            }
            y += 2.0;
            self.sift.draw(p, y, s.now);
            y += Sift::HIGH;
            self.lay(d, s.region, s.can_use);
        } else {
            self.lines.clear();
        }
        let foot = p.h - FOOT_BUTTON;
        let well = [0.0, y, p.w, foot - 7.0 - y];
        p.well(well);
        if self.lines.is_empty() {
            // nothing left: back to all of it with one click
            let left_out = details.is_some() && self.all > 0;
            let said = match s.answer {
                None => "Asking what it carries...",
                Some(a) if a.status == Status::TooSoon => "Asking again in a moment...",
                Some(a) if a.status == Status::Off => "This server does not tell what creatures drop.",
                Some(_) if left_out && self.sift.any() => "Nothing it drops fits all of that.",
                Some(_) if left_out => "Nothing you can use.",
                Some(_) => "Nothing is known of what it drops.",
            };
            p.empty(well, said);
            if left_out {
                let bw = 84.0;
                p.button([(p.w - bw) / 2.0, well[1] + well[3] * 0.42 + 14.0, bw, FOOT_BUTTON], "Show All", true, Act::Drops(Do::Sift(sift::Do::Reset)));
            }
        }
        // as many lines as go in, from the top one
        let (y0, y1) = (well[1] + 1.6, well[1] + well[3] - 1.4);
        let fits = |from: usize| {
            let mut h = 0.0;
            self.lines[from.min(self.lines.len())..].iter().take_while(|l| { h += Self::high(l); y0 + h <= y1 + 1.0 }).count()
        };
        let n = self.lines.len();
        self.most = (0..=n).find(|&k| k + fits(k) >= n).unwrap_or(0) as i32;
        self.top = self.top.clamp(0, self.most);
        let shown = fits(self.top as usize);
        let side = if self.most > 0 { 8.0 } else { 2.0 };
        let mut ly = y0;
        for (k, l) in self.lines.iter().enumerate().skip(self.top as usize).take(shown) {
            let w = p.w - 2.0 - side;
            let at = [2.0, ly, w, ROW];
            match l {
                Line::Head(b, n) => {
                    let (word, about, ink) = b.word();
                    p.rect([2.0, ly + 1.0, w, HEAD + 1.0], [ink[0] * 0.30, ink[1] * 0.30, ink[2] * 0.30, 0.55]);
                    p.rect([2.0, ly + 1.0, 1.8, HEAD + 1.0], ink);
                    p.bold(8.0, ly + 0.6, 0.56, ink, word);
                    let x = 8.0 + p.bold_width(0.56, word) + 6.0;
                    p.text(x, ly + 1.9, 0.48, DIM, about);
                    p.right(w - 3.0, ly + 1.9, 0.48, DIM, &n.to_string());
                }
                Line::Note(s) => p.text(16.0, ly - 0.4, 0.48, MUTED, s),
                Line::Thing { name, chance, from, band } => Self::thing(p, at, k, name, Some((*chance, from)), *band, s, 0.0),
                Line::May { name, band } => Self::thing(p, at, k, name, None, *band, s, 12.0),
                Line::Many { place, of, chance, band, open, found, .. } => {
                    let on = p.on(at);
                    if on {
                        p.rect(at, [0.62, 0.46, 0.21, 0.30]);
                    }
                    let hole = [4.0, ly + 2.3, 46.0, 22.4];
                    p.slot(hole, on);
                    p.item(database::CHEST, [hole[0] + 2.5, hole[1] + 3.3, 41.0, 15.8], 1.0);
                    let title = if place.is_empty() { "Region loot".to_string() } else if place == "Generic" { "Loot found anywhere".to_string() } else { format!("{place} loot") };
                    let title = p.fit(0.58, &title, w - 57.0 - 52.0);
                    p.text(55.0, ly + 1.0, 0.58, if on { GOLD } else { WHITE }, &title);
                    let sub = of.map_or(String::new(), |n| format!("One of {n}. "));
                    let then = match found {
                        Some(1) => "1 fits".to_string(),
                        Some(n) => format!("{n} fit"),
                        None if *open => "Click to close".into(),
                        None => "Click to see".into(),
                    };
                    p.text(55.0, ly + 13.4, 0.50, DIM, &format!("{sub}{then}"));
                    if found.is_none() {
                        p.wedge([w - 50.0, ly + 13.5], 3.2, !*open);
                    }
                    Self::chance(p, [w - 42.0, ly, 42.0, ROW], *chance, band.word().2);
                    p.hit(at, Act::Drops(Do::Line(k)));
                }
            }
            ly += Self::high(l);
        }
        p.scroll(p.w - 5.5, y0, y1 - y0, n as i32 - self.most, n as i32, self.top);
        // only what is of use to the player
        let word = "Only what I can use";
        let r = [0.0, foot, 15.0 + p.width(0.54, word) + 4.0, FOOT_BUTTON];
        let on = p.on(r);
        p.tick(1.0, foot + 3.2, 9.6, self.mine, on);
        p.text(15.0, foot + 1.8, 0.54, if on { GOLD } else { WHITE }, word);
        p.hit(r, Act::Drops(Do::Mine));
        let n = self.lines.iter().filter(|l| matches!(l, Line::Thing { .. } | Line::Many { .. })).count();
        if self.all > 0 {
            let mut x = p.w - 9.0;
            if self.mine || self.sift.touched() {
                x -= 40.0;
                p.button([x, foot, 40.0, FOOT_BUTTON], "Reset", false, Act::Drops(Do::Sift(sift::Do::Reset)));
                x -= 6.0;
            }
            let said = if n == self.all { format!("{n} drops") } else { format!("{n} of {}", self.all) };
            p.right(x, foot + 2.2, 0.52, DIM, &said);
        }
        p.p = over;
        self.sift.draw_list(p, &self.ones, s.me);
    }

    /// A thing's row: `had`, its chance and where it is from; none for one it may be.
    fn thing(p: &mut Pane, at: [f32; 4], k: usize, name: &str, had: Option<(u16, &str)>, band: Band, s: &Said, by: f32) {
        let [_, ly, w, _] = at;
        let on = p.on(at);
        if on {
            p.rect(at, [0.62, 0.46, 0.21, 0.36]);
        }
        let it = database::record(name);
        let hole = [4.0 + by, ly + 2.3, 46.0, 22.4];
        p.slot(hole, on);
        p.item(database::picture(name), [hole[0] + 2.5, hole[1] + 3.3, 41.0, 15.8], 1.0);
        let usable = it.as_ref().is_none_or(|i| i.item.wear_slot < 0 || (s.can_use)(i));
        if !usable {
            p.rect([hole[0] + 1.0, hole[1] + 1.0, hole[2] - 2.0, hole[3] - 2.0], [0.75, 0.08, 0.05, 0.30]);
        }
        let tx = 55.0 + by;
        let room = w - tx - if had.is_some() { 46.0 } else { 4.0 };
        let ink = if on { GOLD } else { band.word().2 };
        let title = p.fit(0.58, name, room);
        p.text(tx, ly + 1.0, 0.58, ink, &title);
        let mut sub = match &it {
            Some(i) => super::loot::about(i),
            None => String::new(),
        };
        if let Some((_, f)) = had.filter(|h| !h.1.is_empty() && h.1 != "Loot") {
            sub = if sub.is_empty() { f.to_string() } else { format!("{sub}. {f}") };
        }
        let sub = p.fit(0.50, &sub, room);
        p.text(tx, ly + 13.4, 0.50, if usable { DIM } else { RED }, &sub);
        if let Some((c, _)) = had {
            Self::chance(p, [w - 42.0, ly, 42.0, ROW], c, band.word().2);
        }
        p.hit(at, Act::Drops(Do::Line(k)));
    }

    /// How often, as a number over a bar of it.
    fn chance(p: &mut Pane, [x, y, w, _]: [f32; 4], c: u16, ink: [f32; 4]) {
        p.right(x + w, y + 2.4, 0.60, ink, &percent(c));
        let bar = [x + 4.0, y + 18.0, w - 4.0, 3.4];
        p.rect([bar[0] - 0.6, bar[1] - 0.6, bar[2] + 1.2, bar[3] + 1.2], [0.0, 0.0, 0.0, 0.85]);
        p.rect(bar, [0.13, 0.12, 0.10, 1.0]);
        let t = (f32::from(c) / 1e4).clamp(0.0, 1.0);
        p.rect([bar[0], bar[1], (bar[2] * t).max(0.8), bar[3]], ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(source: Source, chance: u16, text: &str) -> Row {
        Row { source, chance, pattern: u32::from(source != Source::Category), text: text.into() }
    }

    fn details() -> Details {
        Details {
            name: "frost bear".into(),
            level: 30,
            rows: vec![
                row(Source::Table, 40, "Icebear Fetish"),
                row(Source::Table, 5000, "Bear Pelt"),
                row(Source::Own, 10000, "Bear Claw"),
                row(Source::Every, 5000, "bear pelt"),
                row(Source::Category, 900, "Arctic: one of 12 items"),
                row(Source::Quest, 5000, "Frozen Heart (your quest)"),
            ],
            ..Default::default()
        }
    }

    /// Under how often, the likeliest first, a thing named twice once.
    #[test]
    fn what_it_drops_is_by_how_often() {
        let mut d = Drops::default();
        d.lay(&details(), "Plains", &|_| true);
        let said: Vec<String> = d.lines.iter().map(|l| match l {
            Line::Head(b, n) => format!("{} {n}", b.word().0),
            Line::Thing { name, chance, .. } => format!("{name} {}", percent(*chance)),
            Line::Many { place, of, .. } => format!("{place} {of:?}"),
            l => format!("{l:?}"),
        }).collect();
        assert_eq!(said, ["Every Kill 1", "Bear Claw 100%", "Common 1", "Bear Pelt 75%", "Uncommon 1", "Arctic Some(12)", "Rare 1", "Icebear Fetish 0.40%", "For a Quest 1", "Frozen Heart (your quest) 50%"]);
        assert_eq!([10000, 2550, 500, 499, 40, 1].map(percent), ["100%", "25%", "5.0%", "4.9%", "0.40%", "0.01%"]);
    }

    /// One of many opens to what its region drops near the creature's level.
    #[test]
    fn a_regions_row_opens_to_what_it_may_be() {
        let mut d = Drops::default();
        d.lay(&details(), "", &|_| true);
        let n = d.lines.len();
        let Some(Line::Many { key, .. }) = d.lines.iter().find(|l| matches!(l, Line::Many { .. })).cloned() else { panic!() };
        d.toggle(&key);
        d.lay(&details(), "", &|_| true);
        let may: Vec<_> = d.lines.iter().filter_map(|l| if let Line::May { name, .. } = l { Some(name.clone()) } else { None }).collect();
        assert!((8..=12).contains(&may.len()), "{may:?}");
        assert_eq!(d.lines.len(), n + 1 + may.len());
        let db = database::get();
        assert!(may.iter().all(|m| db.items.iter().any(|i| i.name == m && i.place == "Arctic" && (22..=38).contains(&i.level))), "{may:?}");
        d.toggle(&key);
        d.lay(&details(), "", &|_| true);
        assert_eq!(d.lines.len(), n);
        assert_eq!(region("rare: one of 120 items", "Swamp"), "Swamp", "the place the player is in, where it does not say");
        // narrowed: a region's row is open at what fits, and all of it is what it was
        let find = |d: &mut Drops| -> (usize, usize) {
            d.lay(&details(), "", &|_| true);
            (d.lines.iter().filter(|l| matches!(l, Line::Thing { .. })).count(), d.lines.iter().filter(|l| matches!(l, Line::May { .. })).count())
        };
        d.sift.field.text = "pelt".into();
        assert_eq!(find(&mut d), (1, 0));
        d.sift.reset();
        d.sift.set(0, Some(33));
        d.sift.set(1, Some(33));
        assert_eq!(find(&mut d).0, 1, "the fetish's level");
        d.sift.reset();
        d.sift.choose(Pick::Class, 13);
        let (_, wizard) = find(&mut d);
        assert!(wizard > 0 && !d.lines.iter().any(|l| matches!(l, Line::Thing { name, .. } if name == "Bear Pelt")), "loot is no class's");
        let db = database::get();
        assert!(d.lines.iter().all(|l| if let Line::May { name, .. } = l { db.items.iter().any(|i| i.name == name && i.classes & (1 << 13) != 0) } else { true }));
        d.sift.set(0, Some(98));
        assert_eq!((find(&mut d), d.lines.len(), d.all), ((0, 0), 0, 5));
        // in another order there are no headings, and the region's row is last
        d.sift.reset();
        d.sift.choose(Pick::Sort, 2);
        find(&mut d);
        assert!(!d.lines.iter().any(|l| matches!(l, Line::Head(..))) && matches!(d.lines[4], Line::Many { .. }));
        assert!(matches!(&d.lines[0], Line::Thing { name, .. } if name == "Bear Claw"));
        d.sift.reset();
        assert_eq!(find(&mut d), (4, 0));
        // what the player cannot use left out
        d.mine = true;
        d.lay(&details(), "", &|_| false);
        assert!(!d.lines.iter().any(|l| matches!(l, Line::Thing { name, .. } if name == "Icebear Fetish")));
    }
}

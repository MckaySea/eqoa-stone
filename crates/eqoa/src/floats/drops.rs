//! What a creature drops, as a pop-up (the full page is `mobwnd`, and the asking and the
//! answer are its): its own things first, then each kind of loot it shares with others
//! (trash, gems, uncommon gear...), a row that opens to all there is of it, everything with
//! its picture and its chance a kill. The server says a kind's chance and how many it has;
//! which they are is `extras::loot`'s. Or all of them in one list, by chance, level or
//! name. What it is narrowed by is `sift`'s.

use super::pane::{FOOT_BUTTON, HEAD, MUTED, Pane};
use super::sift::{self, Facts, Mine, One, Pick, Sift};
use super::Act;
use crate::extras::{database, loot};
use crate::skin::paint::{DIM, GOLD, WHITE};
use net::dump::NetItem;
use net::mobdetails::{Answer, Details, Row, Source, Status};

const RED: [f32; 4] = [1.0, 0.45, 0.38, 1.0];
const ROW: f32 = 27.0;
const GAP: f32 = 1.6;
/// How far in what a row has opened to is.
const IN: f32 = 12.0;
/// A creature's own things of a kind are with the rest of its own up to this many.
const FEW: usize = 4;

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
    VeryRare,
    Quest,
}

impl Band {
    pub fn of(chance: f64) -> Band {
        match chance {
            c if c >= 0.99995 => Band::Always,
            c if c >= 0.25 => Band::Common,
            c if c >= 0.05 => Band::Uncommon,
            c if c >= 0.005 => Band::Rare,
            _ => Band::VeryRare,
        }
    }

    pub fn word(self) -> (&'static str, &'static str, [f32; 4]) {
        match self {
            Band::Always => ("Every Kill", "", [1.0, 0.80, 0.36, 1.0]),
            Band::Common => ("Common", "25% or better", [0.93, 0.91, 0.84, 1.0]),
            Band::Uncommon => ("Uncommon", "5% to 25%", [0.49, 0.86, 0.45, 1.0]),
            Band::Rare => ("Rare", "0.5% to 5%", [0.45, 0.68, 1.0, 1.0]),
            Band::VeryRare => ("Very Rare", "under 0.5%", [0.80, 0.56, 1.0, 1.0]),
            Band::Quest => ("For a Quest", "", QUEST),
        }
    }
}

const QUEST: [f32; 4] = [0.98, 0.62, 0.80, 1.0];
const TRASH: [f32; 4] = [0.74, 0.72, 0.66, 1.0];

/// A kind of loot, as the server names it: its place among them, what it is called here and
/// its colour.
fn kind(category: &str) -> (i32, String, [f32; 4]) {
    let low = category.trim().to_lowercase();
    // ("top gems 42" is a level's own)
    let bare = low.trim_end_matches(|c: char| c.is_ascii_digit() || c == '+').trim_end();
    let at = |n: i32, word: &str, ink: [f32; 4]| (n, word.to_string(), ink);
    match bare {
        "trash" => at(0, "Trash", TRASH),
        "gems" => at(2, "Gems", [0.46, 0.86, 0.80, 1.0]),
        "top gems" => at(3, "Top Gems", [0.46, 0.86, 0.80, 1.0]),
        "modifiers" => at(4, "Craft Modifiers", [0.93, 0.76, 0.50, 1.0]),
        "top modifiers" => at(5, "Top Craft Modifiers", [0.93, 0.76, 0.50, 1.0]),
        "uncommon" => at(7, "Uncommon Gear", [0.49, 0.86, 0.45, 1.0]),
        "rare" => at(8, "Rare Gear", [0.45, 0.68, 1.0, 1.0]),
        "super rare" => at(9, "Super Rare Gear", [0.80, 0.56, 1.0, 1.0]),
        "ultra rare" => at(10, "Ultra Rare Gear", [1.0, 0.62, 0.28, 1.0]),
        "legendary" => at(11, "Legendary Gear", [1.0, 0.62, 0.28, 1.0]),
        "global" => at(20, "World Drops", [1.0, 0.62, 0.28, 1.0]),
        "sky parts" => at(13, "Sky Parts", [0.62, 0.86, 1.0, 1.0]),
        "sky named" => at(14, "Sky Gear", [0.62, 0.86, 1.0, 1.0]),
        _ if low.starts_with("drop scrolls") => {
            let level = low.split(' ').find(|w| w.parse::<u32>().is_ok());
            (6, level.map_or("Spell Scrolls".into(), |l| format!("Level {l} Scrolls")), [0.98, 0.90, 0.62, 1.0])
        }
        _ if low.split(' ').any(|w| w == "junk") => (1, titled(&low), TRASH),
        _ => (12, titled(&low), [0.93, 0.91, 0.84, 1.0]),
    }
}

/// `s` with its words' first letters large.
fn titled(s: &str) -> String {
    s.split(' ').map(|w| { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }).collect::<Vec<_>>().join(" ")
}

/// The kind of loot a thing is one of.
#[derive(Clone, Debug, PartialEq)]
pub struct Of {
    pub word: String,
    /// the chance of any of them, and how many there are
    pub chance: f64,
    pub n: usize,
    /// more than one may come at once
    pub several: bool,
    /// not as many as the server says: its chance is near, no more
    pub rough: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// a heading: its word, what is said of it, its colour, how many are under it
    Head(String, &'static str, [f32; 4], usize),
    /// a thing: its name, its chance a kill, from where
    Thing { name: String, chance: f64, from: &'static str, band: Band, ink: [f32; 4], of: Option<Of>, inside: bool },
    /// a kind of loot: how many there are, whose they are, whether it is open and, with
    /// something looked for, how many of them answer
    Many { key: String, word: String, place: String, of: Option<usize>, chance: f64, ink: [f32; 4], several: bool, open: bool, found: Option<usize> },
    Note(String),
}

/// What the list was last laid of.
#[derive(Clone, PartialEq)]
struct Laid {
    d: Details,
    here: String,
    listed: bool,
    open: Vec<String>,
    mine: bool,
    me: Mine,
}

type Narrowed = (String, [i32; 5], [Option<i64>; 2]);

#[derive(Default)]
pub struct Drops {
    /// what they are narrowed by, and that as the list was last laid
    pub sift: Sift,
    was: Narrowed,
    laid: Option<Laid>,
    /// how many things there are, whatever they are narrowed by, and how many are left
    pub all: usize,
    pub left: usize,
    /// all there is to choose from, while a list is down
    ones: Vec<One>,
    pub top: i32,
    pub most: i32,
    /// only what the player can use
    pub mine: bool,
    /// the kinds laid open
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
    /// what the place the player is in drops, for a creature the lists do not have
    pub region: &'a str,
    pub now: i64,
    pub me: Mine,
}

/// A chance a kill as a number, two figures of a small one; cut, not rounded up past a
/// word's edge.
pub fn percent(p: f64) -> String {
    if p >= 0.99995 {
        return "100%".into();
    }
    let places = match p {
        p if p >= 0.0999999 => 0,
        p if p >= 0.0099999 => 1,
        p if p >= 0.0009999 => 2,
        p if p >= 0.0000999 => 3,
        p if p >= 0.0000009 => 4,
        _ => return "<0.0001%".into(),
    };
    let ten = 10f64.powi(places);
    format!("{:.*}%", places as usize, (p * 100.0 * ten + 1e-6).floor() / ten)
}

/// "1 in 4,300".
pub fn one_in(p: f64) -> String {
    format!("1 in {}", crate::extras::shelf::thousands((1.0 / p.max(1e-9)).round() as i64))
}

fn from(s: Source) -> &'static str {
    match s {
        Source::Own | Source::Held => "Carried",
        Source::Table | Source::Every => "Loot",
        Source::Category => "Kind",
        Source::Quest => "Quest",
        Source::Other(_) => "",
    }
}

/// "uncommon: one of 41 items": the kind, and how many.
fn category(text: &str) -> (&str, Option<usize>) {
    let (name, rest) = text.rsplit_once(": ").unwrap_or((text, text));
    let of = rest.to_lowercase().split("one of ").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok());
    (if of.is_some() { name.trim() } else { text.trim() }, of)
}

/// A thing, as the list is put together.
struct Got {
    name: String,
    chance: f64,
    from: &'static str,
    band: Band,
    ink: [f32; 4],
    of: Option<Of>,
}

impl Got {
    /// What it may be narrowed by: the guide's, else its kind and its level.
    fn one(&self) -> One {
        let facts = Facts::named(&self.name).or_else(|| {
            let of = self.of.as_ref()?;
            Some(Facts { what: of.word.to_lowercase(), wear: -1, level: i64::from(loot::level(&self.name)?), classes: -1, races: -1 })
        });
        One { name: self.name.clone(), band: self.band, facts }
    }

    fn line(self, inside: bool) -> Line {
        Line::Thing { name: self.name, chance: self.chance, from: self.from, band: self.band, ink: self.ink, of: self.of, inside }
    }
}

/// A kind of loot, as the list is put together.
struct Kind {
    key: String,
    word: String,
    at: i32,
    ink: [f32; 4],
    chance: f64,
    of: Option<usize>,
    place: String,
    several: bool,
    /// how many the lists have, where that is not as many as the server says
    known: Option<usize>,
    /// the lists have nothing of it
    unknown: bool,
    things: Vec<Got>,
}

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

    /// The list an answer makes, where anything it is made of is not what it was.
    pub fn lay(&mut self, d: &Details, here: &str, can_use: &dyn Fn(&NetItem) -> bool, me: Mine) {
        let was = (self.sift.field.text.clone(), self.sift.picked, self.sift.limits());
        let same = self.laid.as_ref().is_some_and(|l| l.d == *d && l.here == here && l.listed == self.sift.open.is_some() && l.open == self.open && l.mine == self.mine && l.me == me);
        if same && was == self.was {
            return;
        }
        if was != self.was {
            // (from the top again, but for a creature just asked about)
            self.top = if self.laid.is_some() { 0 } else { self.top };
            self.was = was;
        }
        self.laid = Some(Laid { d: d.clone(), here: here.to_string(), listed: self.sift.open.is_some(), open: self.open.clone(), mine: self.mine, me });
        self.lay_now(d, here, can_use);
    }

    /// A kind's row as the server says it, with all it may be.
    fn kind(d: &Details, r: &Row, here: &str) -> Kind {
        let text = r.text.trim();
        let (name, of) = category(text);
        let (at, word, ink) = kind(name);
        let pool = loot::pool(&d.name, i32::from(d.level), &name.to_lowercase(), of, r.chance, here);
        let chance = pool.as_ref().map_or(f64::from(r.chance) / 1e4, |p| p.chance);
        let Some(pool) = pool else {
            return Kind { key: name.to_string(), word, at, ink, chance, of, place: String::new(), several: false, known: None, unknown: true, things: Vec::new() };
        };
        let n = pool.things.len();
        // (a thing twice in the server's list is one here)
        let known = (!pool.exact && of.is_some()).then_some(n);
        let of_it = Of { word: word.clone(), chance, n: of.unwrap_or(n), several: pool.several, rough: known.is_some() };
        let mut things: Vec<Got> = pool.things.into_iter().map(|(name, c)| Got { name: name.to_string(), chance: c, from: from(Source::Category), band: Band::of(c), ink, of: Some(of_it.clone()) }).collect();
        things.sort_by_cached_key(|t| (std::cmp::Reverse((t.chance * 1e9) as i64), std::cmp::Reverse(loot::level(&t.name)), t.name.to_lowercase()));
        // its own few are first of all
        let at = if pool.own && n <= FEW { -1 } else { at };
        Kind { key: name.to_string(), word, at, ink, chance, of, place: titled(pool.region), several: pool.several, known, unknown: false, things }
    }

    fn lay_now(&mut self, d: &Details, here: &str, can_use: &dyn Fn(&NetItem) -> bool) {
        let (mut own, mut every, mut quest, mut kinds) = (Vec::<Got>::new(), Vec::<Got>::new(), Vec::<Got>::new(), Vec::<Kind>::new());
        for r in d.rows.iter().filter(|r| !r.text.trim().is_empty()) {
            let text = r.text.trim();
            if r.source == Source::Category || (r.pattern == 0 && category(text).1.is_some()) {
                kinds.push(Self::kind(d, r, here));
                continue;
            }
            let chance = f64::from(r.chance) / 1e4;
            let to = match r.source {
                Source::Quest => &mut quest,
                Source::Every => &mut every,
                _ => &mut own,
            };
            let is = r.source == Source::Quest;
            // a thing named twice is one: either of two that do not hang on each other
            if let Some(t) = to.iter_mut().find(|t| t.name.eq_ignore_ascii_case(text)) {
                t.chance = 1.0 - (1.0 - t.chance) * (1.0 - chance);
                if !is {
                    t.band = Band::of(t.chance);
                    t.ink = t.band.word().2;
                }
                continue;
            }
            let band = if is { Band::Quest } else { Band::of(chance) };
            to.push(Got { name: text.to_string(), chance, from: from(r.source), band, ink: band.word().2, of: None });
        }
        kinds.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.word.cmp(&b.word)));
        let few = kinds.iter().take_while(|k| k.at < 0).count();
        for k in kinds.drain(..few) {
            own.extend(k.things);
        }
        let likely = |v: &mut Vec<Got>| v.sort_by(|a, b| b.chance.total_cmp(&a.chance).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        likely(&mut own);
        likely(&mut every);
        likely(&mut quest);
        let count = |k: &Kind| k.things.len().max(1);
        self.all = own.len() + every.len() + quest.len() + kinds.iter().map(count).sum::<usize>();
        // what there is to choose from, while a list is down
        self.ones = if self.sift.open.is_some() {
            own.iter().chain(&every).chain(&quest).chain(kinds.iter().flat_map(|k| &k.things)).map(Got::one).collect()
        } else {
            Vec::new()
        };
        // the player's own: what is not gear is theirs too
        let (sifted, mine) = (self.sift.any(), self.mine);
        let sift = &self.sift;
        let keep = |t: &Got| (!mine || database::record(&t.name).is_none_or(|i| i.item.wear_slot < 0 || can_use(&i))) && (!sifted || sift.keeps(&t.one(), None));
        if sifted || mine {
            for v in [&mut own, &mut every, &mut quest] {
                v.retain(keep);
            }
            for k in &mut kinds {
                k.things.retain(keep);
            }
        }
        let narrowed = sifted || mine;
        // (a kind the lists do not have fits nothing that is looked for)
        self.left = own.len() + every.len() + quest.len() + kinds.iter().map(|k| if narrowed { k.things.len() } else { count(k) }).sum::<usize>();
        let sort = self.sift.picked(Pick::Sort);
        self.lines = if sort == 0 { self.by_kind(own, every, quest, kinds, sifted, narrowed) } else { Self::in_one(sort, own, every, quest, kinds, narrowed) };
        if d.left_out {
            self.lines.push(Line::Note("The server knows of more than it sends.".into()));
        }
    }

    /// Its own, a quest's, then each kind of loot it shares with others.
    fn by_kind(&self, own: Vec<Got>, every: Vec<Got>, quest: Vec<Got>, kinds: Vec<Kind>, sifted: bool, narrowed: bool) -> Vec<Line> {
        let mut lines = Vec::new();
        let mut part = |word: &str, about, ink, v: Vec<Got>| {
            if !v.is_empty() {
                lines.push(Line::Head(word.into(), about, ink, v.len()));
                lines.extend(v.into_iter().map(|t| t.line(false)));
            }
        };
        part("Its Own Drops", "", GOLD, own);
        part("For a Quest", "", QUEST, quest);
        let kinds: Vec<Kind> = kinds.into_iter().filter(|k| !narrowed || !k.things.is_empty()).collect();
        if !kinds.is_empty() {
            lines.push(Line::Head("Shared Loot".into(), "each kind has its own chance", [0.93, 0.91, 0.84, 1.0], kinds.len()));
        }
        for k in kinds {
            // the one there is of a kind needs no opening
            if k.things.len() == 1 && k.of == Some(1) {
                lines.extend(k.things.into_iter().map(|t| t.line(false)));
                continue;
            }
            let open = sifted || self.open.contains(&k.key);
            let found = narrowed.then_some(k.things.len());
            lines.push(Line::Many { key: k.key, word: k.word, place: k.place, of: k.of, chance: k.chance, ink: k.ink, several: k.several, open, found });
            if !open {
                continue;
            }
            if let (Some(n), Some(of)) = (k.known, k.of) {
                lines.push(Line::Note(format!("The server has {of} now and our list {n}: chances are close, not exact.")));
            }
            if k.things.is_empty() {
                lines.push(Line::Note("The server does not say which these are.".into()));
            }
            lines.extend(k.things.into_iter().map(|t| t.line(true)));
        }
        let mut last = Vec::new();
        if !every.is_empty() {
            last.push(Line::Head("From Any Creature".into(), "", [1.0, 0.62, 0.28, 1.0], every.len()));
            last.extend(every.into_iter().map(|t| t.line(false)));
        }
        lines.extend(last);
        lines
    }

    /// All of them in one list: by chance (1), level (2) or name (3); the kinds nothing is
    /// known of last.
    fn in_one(sort: i32, own: Vec<Got>, every: Vec<Got>, quest: Vec<Got>, mut kinds: Vec<Kind>, narrowed: bool) -> Vec<Line> {
        let mut all: Vec<Got> = own.into_iter().chain(every).chain(quest).collect();
        for k in &mut kinds {
            all.append(&mut k.things);
        }
        let name = |t: &Got| t.name.to_lowercase();
        let often = |t: &Got| std::cmp::Reverse((t.chance * 1e9) as i64);
        match sort {
            1 => all.sort_by_cached_key(|t| (t.band, often(t), name(t))),
            2 => all.sort_by_cached_key(|t| (std::cmp::Reverse(t.one().facts.map_or(0, |f| f.level)), name(t))),
            _ => all.sort_by_cached_key(|t| (name(t), often(t))),
        }
        let mut of = std::collections::BTreeMap::<Band, usize>::new();
        all.iter().for_each(|t| *of.entry(t.band).or_default() += 1);
        let mut lines = Vec::new();
        let mut at = None;
        for t in all {
            if sort == 1 && at != Some(t.band) {
                at = Some(t.band);
                let (word, about, ink) = t.band.word();
                lines.push(Line::Head(word.into(), about, ink, of[&t.band]));
            }
            lines.push(t.line(false));
        }
        if !narrowed {
            lines.extend(kinds.into_iter().filter(|k| k.unknown).map(|k| Line::Many { key: k.key, word: k.word, place: k.place, of: k.of, chance: k.chance, ink: k.ink, several: k.several, open: false, found: None }));
        }
        lines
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
            self.lay(d, s.region, s.can_use, s.me);
        } else {
            self.lines.clear();
            self.laid = None;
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
                Line::Head(word, about, ink, n) => {
                    p.rect([2.0, ly + 1.0, w, HEAD + 1.0], [ink[0] * 0.30, ink[1] * 0.30, ink[2] * 0.30, 0.55]);
                    p.rect([2.0, ly + 1.0, 1.8, HEAD + 1.0], *ink);
                    p.bold(8.0, ly + 0.6, 0.56, *ink, word);
                    let x = 8.0 + p.bold_width(0.56, word) + 6.0;
                    p.text(x, ly + 1.9, 0.48, DIM, about);
                    p.right(w - 3.0, ly + 1.9, 0.48, DIM, &n.to_string());
                }
                Line::Note(s) => {
                    let s = p.fit(0.48, s, w - 14.0);
                    p.text(12.0, ly - 0.4, 0.48, MUTED, &s);
                }
                Line::Thing { .. } => Self::thing(p, at, k, l, s),
                Line::Many { word, place, of, chance, ink, several, open, found, .. } => {
                    let on = p.on(at);
                    if on {
                        p.rect(at, [0.62, 0.46, 0.21, 0.30]);
                    }
                    let hole = [4.0, ly + 2.3, 46.0, 22.4];
                    p.slot(hole, on);
                    p.item(database::CHEST, [hole[0] + 2.5, hole[1] + 3.3, 41.0, 15.8], 1.0);
                    let title = p.fit(0.58, word, w - 57.0 - 52.0);
                    p.text(55.0, ly + 1.0, 0.58, if on { GOLD } else { *ink }, &title);
                    let many = of.map_or("Some".to_string(), |n| if *several { format!("Any of {n}") } else { format!("One of {n}") });
                    let whose = if place.is_empty() { String::new() } else { format!(", {place}") };
                    let then = match found {
                        Some(1) => ". 1 fits",
                        Some(n) => &format!(". {n} fit"),
                        None => "",
                    };
                    let sub = p.fit(0.50, &format!("{many}{whose}{then}"), w - 57.0 - 56.0);
                    p.text(55.0, ly + 13.4, 0.50, DIM, &sub);
                    p.wedge([w - 50.0, ly + 13.5], 3.2, !*open);
                    Self::chance(p, [w - 42.0, ly, 42.0, ROW], *chance, *ink, false);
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
        if self.all > 0 {
            let mut x = p.w - 9.0;
            if self.mine || self.sift.touched() {
                x -= 40.0;
                p.button([x, foot, 40.0, FOOT_BUTTON], "Reset", false, Act::Drops(Do::Sift(sift::Do::Reset)));
                x -= 6.0;
            }
            let said = if self.left == self.all { format!("{} drops", self.all) } else { format!("{} of {}", self.left, self.all) };
            p.right(x, foot + 2.2, 0.52, DIM, &said);
        }
        p.p = over;
        self.sift.draw_list(p, &self.ones, s.me);
    }

    /// A thing's row.
    fn thing(p: &mut Pane, at: [f32; 4], k: usize, l: &Line, s: &Said) {
        let Line::Thing { name, chance, from, ink, of, inside, .. } = l else { return };
        let [_, ly, w, _] = at;
        let by = if *inside { IN } else { 0.0 };
        let on = p.on(at);
        if on {
            p.rect(at, [0.62, 0.46, 0.21, 0.36]);
        }
        if *inside {
            p.rect([7.0, ly, 1.2, ROW + GAP], [ink[0], ink[1], ink[2], 0.45]);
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
        let room = w - tx - 46.0;
        let title = p.fit(0.58, name, room);
        p.text(tx, ly + 1.0, 0.58, if on { GOLD } else { *ink }, &title);
        // what it is; of what kind, where it is not under it; and where from, where that
        // is worth a word
        let mut said: Vec<String> = Vec::new();
        said.extend(it.as_ref().map(super::loot::about).filter(|a| a != "Item"));
        said.extend(of.as_ref().filter(|_| !*inside).map(|o| o.word.clone()));
        said.extend(Some(from.to_string()).filter(|f| !matches!(f.as_str(), "" | "Loot" | "Kind")));
        if said.is_empty() {
            said.push("Item".into());
        }
        let sub = p.fit(0.50, &said.join(". "), room);
        p.text(tx, ly + 13.4, 0.50, if usable { DIM } else { RED }, &sub);
        Self::chance(p, [w - 42.0, ly, 42.0, ROW], *chance, *ink, of.as_ref().is_some_and(|o| o.rough));
        p.hit(at, Act::Drops(Do::Line(k)));
    }

    /// How often, as a number over a bar of it; `rough`: near that.
    fn chance(p: &mut Pane, [x, y, w, _]: [f32; 4], c: f64, ink: [f32; 4], rough: bool) {
        p.right(x + w, y + 2.4, 0.60, ink, &format!("{}{}", if rough { "~" } else { "" }, percent(c)));
        let bar = [x + 4.0, y + 18.0, w - 4.0, 3.4];
        p.rect([bar[0] - 0.6, bar[1] - 0.6, bar[2] + 1.2, bar[3] + 1.2], [0.0, 0.0, 0.0, 0.85]);
        p.rect(bar, [0.13, 0.12, 0.10, 1.0]);
        let t = (c as f32).clamp(0.0, 1.0);
        p.rect([bar[0], bar[1], (bar[2] * t).max(0.8), bar[3]], ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(source: Source, chance: u16, text: &str) -> Row {
        Row { source, chance, pattern: u32::from(source != Source::Category), text: text.into() }
    }

    /// What the server answers of a fire ant, and some of its own beside.
    fn ant() -> Details {
        Details {
            name: "fire ant".into(),
            level: 8,
            rows: vec![
                row(Source::Own, 10000, "Ant Claw"),
                row(Source::Table, 5000, "Ant Pelt"),
                row(Source::Table, 5000, "ant pelt"),
                row(Source::Every, 1, "rose of renewal"),
                row(Source::Category, 7500, "trash: one of 2 items"),
                row(Source::Category, 300, "modifiers: one of 20 items"),
                row(Source::Category, 333, "uncommon: one of 999 items"),
                row(Source::Category, 42, "rare: one of 1 item"),
                row(Source::Category, 40, "odd things: one of 12 items"),
                row(Source::Quest, 5000, "Frozen Heart (your quest)"),
            ],
            ..Default::default()
        }
    }

    fn said(d: &Drops) -> Vec<String> {
        d.lines.iter().map(|l| match l {
            Line::Head(w, _, _, n) => format!("[{w} {n}]"),
            Line::Thing { name, chance, inside, .. } => format!("{}{name} {}", if *inside { "- " } else { "" }, percent(*chance)),
            Line::Many { word, of, chance, open, .. } => format!("{word} {} {}{}", of.unwrap_or(0), percent(*chance), if *open { " open" } else { "" }),
            Line::Note(s) => format!("({s})"),
        }).collect()
    }

    fn lay(d: &mut Drops) -> Vec<String> {
        d.lay(&ant(), "", &|_| true, Mine::default());
        said(d)
    }

    /// Its own first, its own trash with them, a thing named twice once; then each kind it
    /// shares, by its name and the server's chance.
    #[test]
    fn its_own_and_then_each_kind() {
        let mut d = Drops::default();
        let rare = loot::pool("fire ant", 8, "rare", Some(1), 42, "").unwrap();
        let rare = format!("{} {}", rare.things[0].0, percent(rare.things[0].1));
        assert_eq!(lay(&mut d), [
            "[Its Own Drops 4]", "Ant Claw 100%", "Ant Pelt 75%", "fire ant leg segment 51%", "smashed fire ant eye 51%",
            "[For a Quest 1]", "Frozen Heart (your quest) 50%",
            "[Shared Loot 4]", "Craft Modifiers 20 3.0%", "Uncommon Gear 999 3.3%", rare.as_str(), "Odd Things 12 0.40%",
            "[From Any Creature 1]", "rose of renewal 0.010%",
        ]);
        assert_eq!([1.0, 0.255, 0.05, 0.0499, 0.004, 0.0001, 0.000013, 0.0000004].map(percent), ["100%", "25%", "5.0%", "4.9%", "0.40%", "0.010%", "0.0013%", "<0.0001%"]);
        assert_eq!((one_in(0.00023), category("uncommon: one of 41 items"), category("Odd: thing")), ("1 in 4,348".to_string(), ("uncommon", Some(41)), ("Odd: thing", None)));
        assert_eq!([kind("top gems 60+").1, kind("drop scrolls 57 xrag").1, kind("town guard junk").1, kind("sky parts").1], ["Top Gems", "Level 57 Scrolls", "Town Guard Junk", "Sky Parts"].map(String::from));
    }

    /// A kind opens to every thing it may be, each with its own chance; where the server's
    /// is no longer the list that is known, or not known at all, it says so.
    #[test]
    fn a_kind_opens_to_all_there_is_of_it() {
        let mut d = Drops::default();
        lay(&mut d);
        let n = d.lines.len();
        d.toggle("modifiers");
        lay(&mut d);
        let of: Vec<_> = d.lines.iter().filter_map(|l| if let Line::Thing { chance, inside: true, of: Some(of), .. } = l { Some((*chance, of.clone())) } else { None }).collect();
        assert_eq!((of.len(), d.lines.len()), (20, n + 20), "all of them");
        assert!((of.iter().map(|t| t.0).sum::<f64>() - 0.03).abs() < 1e-9 && of.windows(2).all(|w| w[0].0 >= w[1].0));
        assert!(of.iter().all(|t| t.1.n == 20 && !t.1.rough && !t.1.several));
        d.toggle("modifiers");
        d.toggle("uncommon");
        lay(&mut d);
        assert!(d.lines.iter().any(|l| matches!(l, Line::Note(s) if s.starts_with("The server has 999"))));
        assert!(d.lines.iter().any(|l| matches!(l, Line::Thing { inside: true, of: Some(of), .. } if of.rough)));
        d.toggle("uncommon");
        d.toggle("odd things");
        assert!(lay(&mut d).contains(&"(The server does not say which these are.)".to_string()));
        d.toggle("odd things");
        assert_eq!(lay(&mut d).len(), n);
    }

    /// Narrowed, a kind is open at what fits; in one list all of them are in it, those of
    /// its kinds too.
    #[test]
    fn narrowed_and_in_one_list() {
        let mut d = Drops::default();
        lay(&mut d);
        let all = d.all;
        assert!(all > 80 && d.left == all);
        d.sift.field.text = "pelt".into();
        assert_eq!(lay(&mut d), ["[Its Own Drops 1]", "Ant Pelt 75%"]);
        assert_eq!((d.left, d.all), (1, all));
        d.sift.reset();
        d.sift.choose(Pick::Slot, 0);
        let heads = lay(&mut d);
        assert!(heads.iter().any(|l| l.ends_with("open")) && d.left > 1 && d.left < all, "{heads:?}");
        assert!(d.lines.iter().all(|l| if let Line::Thing { name, .. } = l { database::record(name).unwrap().item.wear_slot == 1 } else { true }));
        d.sift.reset();
        for sort in 1..=3 {
            d.sift.choose(Pick::Sort, sort);
            lay(&mut d);
            let things: Vec<_> = d.lines.iter().filter_map(|l| if let Line::Thing { name, chance, .. } = l { Some((name.to_lowercase(), *chance)) } else { None }).collect();
            assert_eq!(things.len() + 1, all, "and the kind nothing is known of");
            assert!(matches!(d.lines.last(), Some(Line::Many { word, .. }) if word == "Odd Things"));
            match sort {
                1 => assert!(matches!(&d.lines[0], Line::Head(w, ..) if w == "Every Kill") && things[..4].windows(2).all(|w| w[0].1 >= w[1].1)),
                3 => assert!(things.windows(2).all(|w| w[0].0 <= w[1].0)),
                _ => {}
            }
        }
        // what the player cannot use left out
        d.sift.reset();
        d.mine = true;
        d.lay(&ant(), "", &|_| false, Mine::default());
        assert!(d.left < all / 2);
        d.sift.choose(Pick::Sort, 3);
        d.lay(&ant(), "", &|_| false, Mine::default());
        assert!(d.lines.iter().all(|l| if let Line::Thing { name, .. } = l { database::record(name).is_none_or(|i| i.item.wear_slot < 0) } else { true }), "what the guide does not know is kept");
    }
}

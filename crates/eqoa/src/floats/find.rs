//! Find (Ctrl+F): everything the client has a record of in one search. The towns, zones,
//! landmarks and camps; the creatures, the people and the merchants; the items, the
//! spells, the class masteries and the quests, with what is known of the one picked
//! beside the list, and from each to the others it names. What stands somewhere can be
//! given the map's waypoint. (Over the map, `extras::finder`'s box has the same places.)

use super::Act;
use super::pane::{FOOT_BUTTON, HEAD, LINE, MUTED, Pane, TAB};
use crate::extras::database::{self, Thing};
use crate::extras::field::Field;
use crate::extras::places::ENTRIES;
use crate::map::markers_data::{CAMPS, COACHES};
use crate::questguide::data::{CITIES, NPCS, QUESTS as GUIDED};
use crate::questguide::{Kind as Step, NONE};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::NetItem;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// A place in a world: x and z.
pub type At = (i32, [f32; 2]);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// one of the list, by its row; a line of what is said of it
    Pick(usize),
    Line(usize),
    Waypoint,
    Back,
}

/// What an entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum To {
    Spot(usize),
    Item(usize),
    Spell(usize),
    Mastery(usize),
    Quest(usize),
    Guide(usize),
}

pub const TABS: [&str; 7] = ["All", "Places", "Creatures", "Items", "Spells", "Masteries", "Quests"];
const PLACES: usize = 1;
const CREATURES: usize = 2;
const ITEMS: usize = 3;
const SPELLS: usize = 4;
const MASTERIES: usize = 5;
const QUESTS: usize = 6;

/// Somewhere, or someone who stands somewhere.
pub struct Spot {
    pub name: String,
    pub kind: &'static str,
    /// its level or levels
    pub level: String,
    pub at: Vec<At>,
    /// a camp (`CAMPS`), a coachman (`COACHES`)
    camp: Option<usize>,
    coach: Option<usize>,
    /// where a merchant is, that no list has the spot of
    town: &'static str,
}

pub struct Entry {
    pub name: String,
    low: String,
    /// what else it answers to, in small letters
    also: String,
    pub to: To,
    pub tab: usize,
}

pub struct Index {
    pub spots: Vec<Spot>,
    pub all: Vec<Entry>,
    by_name: HashMap<(String, usize), usize>,
}

pub const CLASSES: [&str; 15] = ["Warrior", "Ranger", "Paladin", "Shadowknight", "Monk", "Bard", "Rogue", "Druid", "Shaman", "Cleric", "Magician", "Necromancer", "Enchanter", "Wizard", "Alchemist"];

fn world_name(w: i32) -> &'static str {
    match w {
        0 => "Tunaria",
        1 => "Rathe Mountains",
        2 => "Odus",
        3 => "Lavastorm",
        4 => "Plane of Sky",
        _ => "Another world",
    }
}

/// Everything there is to look through, made once.
pub fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(build)
}

#[derive(Default)]
struct Spots {
    all: Vec<Spot>,
    named: HashMap<(String, bool), usize>,
}

impl Spots {
    /// One more, or its places given to the one of its name there is.
    fn add(&mut self, s: Spot) -> usize {
        let key = (s.name.to_lowercase(), matches!(s.kind, "Town" | "Zone" | "Landmark" | "Camp"));
        if s.camp.is_none() && let Some(&i) = self.named.get(&key) {
            let had = &mut self.all[i];
            for a in s.at {
                if !had.at.iter().any(|b| apart(*b, a).is_some_and(|d| d < 60.0)) {
                    had.at.push(a);
                }
            }
            if had.level.is_empty() {
                had.level = s.level;
            }
            had.coach = had.coach.or(s.coach);
            return i;
        }
        self.named.insert(key, self.all.len());
        self.all.push(s);
        self.all.len() - 1
    }
}

fn spot(name: &str, kind: &'static str) -> Spot {
    Spot { name: name.trim().to_string(), kind, level: String::new(), at: Vec::new(), camp: None, coach: None, town: "" }
}

/// How far apart two places are, in one world.
fn apart(a: At, b: At) -> Option<f32> {
    (a.0 == b.0).then(|| (a.1[0] - b.1[0]).hypot(a.1[1] - b.1[1]))
}

fn build() -> Index {
    let db = database::get();
    let mut spots = Spots::default();
    for (i, c) in CAMPS.iter().enumerate() {
        spots.add(Spot { level: range(c.levels), at: vec![(c.world, c.at)], camp: Some(i), ..spot(c.name, "Camp") });
    }
    // who the quests are against, and who are only spoken to
    let prey: HashSet<u16> = GUIDED.iter().flat_map(|q| q.steps.iter()).filter(|s| matches!(s.kind, Step::Kill | Step::Loot)).map(|s| s.target).collect();
    for (i, n) in NPCS.iter().enumerate() {
        let kind = if n.name.starts_with("Merchant ") { "Merchant" } else if prey.contains(&(i as u16)) { "Creature" } else { "Person" };
        spots.add(Spot { at: n.places.iter().map(|&(w, x, z)| (i32::from(w), [x, z])).collect(), ..spot(n.name, kind) });
    }
    for (i, c) in COACHES.iter().enumerate() {
        spots.add(Spot { at: vec![(c.world, c.at)], coach: Some(i), ..spot(c.coachman, "Coachman") });
    }
    for e in ENTRIES {
        let at: At = (i32::from(e.world), [e.x, e.z]);
        let kind = match e.kind {
            "town" => "Town",
            "zone" => "Zone",
            // (one the camps' own list has by another name, near enough)
            "camp" if CAMPS.iter().any(|c| apart((c.world, c.at), at).is_some_and(|d| d < 350.0)) => continue,
            "camp" => "Camp",
            "quest" => "Creature",
            "rare" => "Rare creature",
            "raid" => "Raid boss",
            _ => "Landmark",
        };
        // "Lizardman Outcast (5)": its level
        let (name, level) = match e.name.rsplit_once(" (") {
            Some((n, l)) if l.trim_end_matches(')').split(['-', '+']).all(|l| l.is_empty() || l.trim().parse::<u32>().is_ok()) => (n, l.trim_end_matches(')').to_string()),
            _ => (e.name, e.detail.strip_prefix("camp ").unwrap_or_default().to_string()),
        };
        // ("1-1" is one level)
        let level = match level.split_once('-') {
            Some((a, b)) if a == b => a.to_string(),
            _ => level,
        };
        spots.add(Spot { level, at: vec![at], ..spot(name, kind) });
    }
    // whoever the items name that no list has the spot of
    for i in db.items.iter().filter(|i| !i.whose.is_empty()) {
        let kind = match i.from {
            "merchant" => "Merchant",
            "questReward" if !i.place.is_empty() && !i.whose.contains("Quest") => "Person",
            "mobDrop" if !i.whose.ends_with("Loot Table") => "Creature",
            _ => continue,
        };
        let k = spots.add(spot(i.whose, kind));
        spots.all[k].town = i.place;
    }
    let mut all = Vec::new();
    let mut put = |name: &str, also: String, to: To, tab: usize| all.push(Entry { name: name.to_string(), low: name.to_lowercase(), also: also.to_lowercase(), to, tab });
    for (i, s) in spots.all.iter().enumerate() {
        let more = s.camp.map_or(String::new(), |c| format!("{} {} {}", CAMPS[c].place, CAMPS[c].table, CAMPS[c].rare.join(" ")));
        let tab = if matches!(s.kind, "Town" | "Zone" | "Landmark" | "Camp") { PLACES } else { CREATURES };
        put(&s.name, format!("{} {} level {} {} {more}", s.kind, if s.kind == "Merchant" { "vendor shop" } else { "" }, s.level, s.town), To::Spot(i), tab);
    }
    for (i, t) in db.items.iter().enumerate() {
        put(t.name, format!("item {} {} level {} {} {} {}", t.what(), t.kind, t.level, t.whose, t.place, t.desc), To::Item(i), ITEMS);
    }
    for (i, s) in db.spells.iter().enumerate() {
        put(s.name, format!("spell ability {} level {} {} {}", s.class, s.level, s.source, s.desc), To::Spell(i), SPELLS);
    }
    for (i, m) in db.masteries.iter().enumerate() {
        put(m.name, format!("mastery cm {} {} {} {}", m.whose, m.group, m.desc, m.ranks), To::Mastery(i), MASTERIES);
    }
    for (i, q) in GUIDED.iter().enumerate() {
        let mut also = format!("quest {} {} {} {} {}", CITIES[usize::from(q.city)], classes(q.classes), NPCS.get(usize::from(q.giver)).map_or("", |n| n.name), q.offer, q.rewards);
        for s in q.steps {
            also += " ";
            also += s.journal;
        }
        put(q.name, also, To::Quest(i), QUESTS);
    }
    for (i, g) in db.guides.iter().enumerate() {
        put(g.name, format!("quest guide {} {} {} {} {}", g.part, g.class, g.npc, g.place, g.text), To::Guide(i), QUESTS);
    }
    let mut by_name = HashMap::new();
    for (i, e) in all.iter().enumerate() {
        by_name.entry((e.low.clone(), e.tab)).or_insert(i);
    }
    Index { spots: spots.all, all, by_name }
}

fn range((a, b): (u8, u8)) -> String {
    if a == b { a.to_string() } else { format!("{a}-{b}") }
}

fn classes(mask: u16) -> String {
    if mask == 0 {
        return "Any class".into();
    }
    (0..15).filter(|b| mask & (1 << b) != 0).map(|b| CLASSES[b]).collect::<Vec<_>>().join(", ")
}

impl Index {
    /// The one of that name under that tab.
    pub fn named(&self, name: &str, tab: usize) -> Option<To> {
        self.by_name.get(&(name.trim().to_lowercase(), tab)).map(|&i| self.all[i].to)
    }

    pub fn entry(&self, to: To) -> Option<&Entry> {
        // (each kind lies in one run, in its own order)
        let first = self.all.iter().position(|e| std::mem::discriminant(&e.to) == std::mem::discriminant(&to))?;
        let (To::Spot(n) | To::Item(n) | To::Spell(n) | To::Mastery(n) | To::Quest(n) | To::Guide(n)) = to;
        self.all.get(first + n)
    }

    /// The nearest of its places to `here`, and how far off that is in the same world.
    pub fn nearest(&self, i: usize, here: At) -> Option<(At, Option<f32>)> {
        let s = &self.spots[i];
        s.at.iter().filter_map(|&a| Some((a, Some(apart(a, here)?)))).min_by(|a, b| a.1.unwrap().total_cmp(&b.1.unwrap())).or_else(|| s.at.first().map(|&a| (a, None)))
    }
}

/// How well an entry answers `q`, its words `ws` (all small letters): the whole name, its
/// start, a word's start, anywhere in it, each word somewhere in it, then what is known
/// of it.
fn score(e: &Entry, q: &str, ws: &[&str]) -> Option<u8> {
    if e.low == q {
        Some(0)
    } else if e.low.starts_with(q) {
        Some(1)
    } else if e.low.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(q)) || e.low.contains(&format!(" {q}")) {
        Some(2)
    } else if e.low.contains(q) {
        Some(3)
    } else if ws.len() > 1 && ws.iter().all(|w| e.low.contains(w)) {
        Some(4)
    } else if q.len() > 2 && ws.iter().all(|w| e.low.contains(w) || has_word(&e.also, w)) {
        Some(5)
    } else {
        None
    }
}

/// Whether a word of `text` starts with `w`; a number is the whole of one.
fn has_word(text: &str, w: &str) -> bool {
    let number = w.bytes().all(|b| b.is_ascii_digit());
    let mut at = 0;
    while let Some(i) = text[at..].find(w) {
        let (a, b) = (at + i, at + i + w.len());
        let before = text[..a].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        if before && !(number && text[b..].chars().next().is_some_and(|c| c.is_ascii_digit())) {
            return true;
        }
        at = b;
    }
    false
}

/// Who is looking: where they stand, their level and their class.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Me {
    pub at: At,
    pub level: i64,
    pub class: i64,
    pub race: i64,
}

/// What answers `query` under `tab`, the best first, and how many under each tab. With
/// nothing typed, what is near the player or near their level.
pub fn search(query: &str, tab: usize, me: &Me) -> (Vec<usize>, [usize; TABS.len()]) {
    let ix = index();
    let q = query.trim().to_lowercase();
    let ws: Vec<&str> = q.split_whitespace().collect();
    let db = database::get();
    let far = |to: To| match to {
        To::Spot(i) => ix.nearest(i, me.at).and_then(|n| n.1).unwrap_or(f32::MAX),
        _ => 0.0,
    };
    let mut n = [0; TABS.len()];
    let mut hits: Vec<(u8, usize, f32, usize)> = Vec::new();
    for (i, e) in ix.all.iter().enumerate() {
        let (rank, by) = if q.is_empty() {
            let off = |l: i64| (l - me.level).abs() as f32 + if l > me.level { 0.5 } else { 0.0 };
            (0, match e.to {
                To::Spot(_) => far(e.to),
                To::Item(k) => {
                    let t = &db.items[k];
                    off(t.level) + if t.wear < 0 { 100.0 } else { 0.0 } + if t.classes & (1 << me.class.clamp(0, 31)) == 0 { 200.0 } else { 0.0 }
                }
                To::Spell(k) => off(db.spells[k].level) + if CLASSES.get(me.class as usize) == Some(&db.spells[k].class) { 0.0 } else { 100.0 },
                To::Mastery(k) => if CLASSES.get(me.class as usize) == Some(&db.masteries[k].whose) { 0.0 } else { 100.0 },
                To::Quest(k) => {
                    let q = &GUIDED[k];
                    off(i64::from(q.levels.0)) + if q.classes == 0 || q.classes & (1 << me.class.clamp(0, 15)) != 0 { 0.0 } else { 100.0 }
                }
                To::Guide(_) => 300.0,
            })
        } else {
            let Some(rank) = score(e, &q, &ws) else { continue };
            (rank, far(e.to))
        };
        n[e.tab] += 1;
        n[0] += 1;
        if (tab == 0 && (!q.is_empty() || e.tab == PLACES)) || tab == e.tab {
            hits.push((rank, e.tab, by, i));
        }
    }
    if q.is_empty() {
        hits.sort_by(|a, b| a.2.total_cmp(&b.2).then_with(|| ix.all[a.3].low.cmp(&ix.all[b.3].low)));
    } else {
        // how well and of what kind, then what is nearest, the rest by their names
        hits.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)).then_with(|| ix.all[a.3].low.cmp(&ix.all[b.3].low)).then(a.3.cmp(&b.3)));
    }
    (hits.into_iter().map(|h| h.3).collect(), n)
}

/// Those that stand somewhere, for the map's box: what, and the nearest of it.
pub fn placed(query: &str, me: &Me, most: usize) -> Vec<(usize, At, Option<f32>)> {
    let ix = index();
    search(query, 0, me).0.into_iter().filter_map(|i| {
        let To::Spot(s) = ix.all[i].to else { return None };
        let (at, far) = ix.nearest(s, me.at)?;
        Some((i, at, far))
    }).take(most).collect()
}

pub fn how_far(at: At, far: Option<f32>) -> String {
    match far {
        Some(d) if d < 60.0 => "right here".into(),
        Some(d) => format!("{} away", crate::extras::shelf::thousands(d as i64)),
        None => world_name(at.0).into(),
    }
}

// ---- what is said of one ----------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Way(At, String),
    See(To),
}

/// A line: its words, its ink, whether it is a heading, what is at its right end and
/// where a click on it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub words: String,
    pub ink: [f32; 4],
    pub head: bool,
    pub right: String,
    pub go: Option<Go>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    None,
    Item(i64),
    Glyph(&'static str),
}

pub struct Page {
    pub title: String,
    pub sub: String,
    pub picture: Picture,
    pub lines: Vec<Said>,
    pub at: Option<At>,
}

fn line(words: impl Into<String>) -> Said {
    Said { words: words.into(), ink: WHITE, head: false, right: String::new(), go: None }
}

fn dim(words: impl Into<String>) -> Said {
    Said { ink: DIM, ..line(words) }
}

fn head(words: impl Into<String>) -> Said {
    Said { head: true, ink: GOLD, ..line(words) }
}

const LINK: [f32; 4] = [0.60, 0.80, 1.0, 1.0];
/// No longer lists than this of what else there is.
const LIST: usize = 14;

/// A place to go to, its distance at the right.
fn way(name: &str, at: At, me: &Me) -> Said {
    Said { ink: LINK, right: how_far(at, apart(at, me.at)), go: Some(Go::Way(at, name.to_string())), ..line(name) }
}

/// A line to another entry, where there is one of that name.
fn link(name: &str, tab: usize, right: String) -> Said {
    match index().named(name, tab) {
        Some(to) => Said { ink: LINK, right, go: Some(Go::See(to)), ..line(name) },
        None => Said { right, ..line(name) },
    }
}

/// Whoever is called `name`, by the lists: a way to them where they stand.
fn person(name: &str, place: &str, me: &Me) -> Said {
    let ix = index();
    match ix.named(name, CREATURES) {
        Some(to @ To::Spot(i)) => Said { ink: LINK, right: ix.nearest(i, me.at).map_or(place.to_string(), |(a, f)| how_far(a, f)), go: Some(Go::See(to)), ..line(name) },
        _ => Said { right: place.into(), ..line(name) },
    }
}

/// `stats`: an item's own lines, as its tooltip has them.
pub fn about(to: To, me: &Me, stats: &dyn Fn(&NetItem) -> Vec<(String, [f32; 4])>) -> Page {
    let (ix, db) = (index(), database::get());
    let mut l: Vec<Said> = Vec::new();
    match to {
        To::Item(i) => {
            let t = &db.items[i];
            let it = database::record(t.name).filter(|_| db.item(t.name) == Some(i)).unwrap_or_else(|| t.net());
            // its numbers, where it is had, then it beside what is worn
            let mut all: Vec<_> = stats(&it).into_iter().flat_map(|(w, ink)| w.split('\t').map(|s| (s.to_string(), if s.contains(": -") { [0.96, 0.46, 0.40, 1.0] } else { ink })).collect::<Vec<_>>()).collect();
            // (its numbers run on: a line is left only over its text)
            let before_text: Vec<bool> = (0..all.len()).map(|i| all.get(i + 1).is_some_and(|n| n.1 == DIM)).collect();
            let mut k = before_text.into_iter();
            all.retain(|l| k.next().unwrap_or(false) || !l.0.is_empty());
            let beside = all.iter().position(|(w, _)| ["Instead of ", "Fills an empty slot", "You cannot wear"].iter().any(|b| w.starts_with(b)));
            let worn = beside.map_or(Vec::new(), |i| all.split_off(i));
            while all.last().is_some_and(|l| l.0.is_empty()) {
                all.pop();
            }
            packed(all, 4, &mut l);
            l.push(head("Where it comes from"));
            get_it(t, me, &mut l);
            if !worn.is_empty() {
                l.push(head("Beside what you wear"));
                packed(worn, 3, &mut l);
            }
            camps_for(t, me, &mut l);
            let low = t.name.to_lowercase();
            let q: Vec<usize> = GUIDED.iter().enumerate().filter(|(_, q)| q.rewards.to_lowercase().contains(&low) || q.steps.iter().any(|s| s.items.iter().any(|i| i.0.eq_ignore_ascii_case(&low)) || s.gets.iter().any(|g| g.eq_ignore_ascii_case(&low)))).map(|q| q.0).collect();
            if !q.is_empty() {
                l.push(head("Quests it is in"));
                l.extend(q.into_iter().take(LIST).map(quest_link));
            }
            Page { title: t.name.into(), sub: said_of(To::Item(i)), picture: Picture::Item(crate::inventory::item_icon(&it, net::session::EXPANSION_FLAGS)), lines: l, at: None }
        }
        To::Spell(i) => {
            let s = &db.spells[i];
            l.push(line(s.desc));
            l.push(head("How to get it"));
            l.push(match s.source {
                "" => dim("The guide does not say."),
                "CM" => line("A class mastery gives it"),
                "Merchant" => line("Sold by a merchant"),
                o => line(o),
            });
            for t in db.items.iter().filter(|t| t.from == "merchant" && t.name.eq_ignore_ascii_case(s.name)).take(6) {
                l.push(person(t.whose, t.place, me));
            }
            let low = s.name.to_lowercase();
            for (k, _) in db.masteries.iter().enumerate().filter(|(_, m)| (m.whose == s.class || m.whose == "Archetype") && m.ranks.to_lowercase().contains(&low)).take(3) {
                l.push(Said { ink: LINK, right: "Mastery".into(), go: Some(Go::See(To::Mastery(k))), ..line(db.masteries[k].name) });
            }
            let others: Vec<_> = db.spells.iter().enumerate().filter(|(k, o)| *k != i && o.name == s.name && o.class != s.class).collect();
            if !others.is_empty() {
                l.push(head("Others who have it"));
                l.extend(others.into_iter().map(|(k, o)| Said { ink: LINK, right: format!("level {}", o.level), go: Some(Go::See(To::Spell(k))), ..line(o.class) }));
            }
            Page { title: s.name.into(), sub: said_of(to), picture: Picture::Glyph(s.icon), lines: l, at: None }
        }
        To::Mastery(i) => {
            let m = &db.masteries[i];
            if !m.desc.is_empty() {
                l.push(line(m.desc));
            }
            text(m.ranks, &mut l);
            Page { title: m.name.into(), sub: said_of(to), picture: Picture::None, lines: l, at: None }
        }
        To::Guide(i) => {
            let g = &db.guides[i];
            for (k, v) in [("Level", g.level), ("Class", g.class), ("Begins with", g.npc), ("Where", g.place)] {
                if !v.is_empty() {
                    l.push(dim(format!("{k}: {v}")));
                }
            }
            if let Some(to) = ix.named(g.npc, CREATURES) && let To::Spot(k) = to && let Some((a, f)) = ix.nearest(k, me.at) {
                l.push(Said { ink: LINK, right: how_far(a, f), go: Some(Go::See(to)), ..line(g.npc) });
            }
            text(g.text, &mut l);
            Page { title: g.name.into(), sub: g.part.into(), picture: Picture::None, lines: l, at: None }
        }
        To::Quest(i) => {
            let q = &GUIDED[i];
            let mut at = None;
            if !q.offer.is_empty() {
                l.push(line(q.offer));
            }
            if let Some(n) = NPCS.get(usize::from(q.giver)) {
                l.push(head("Begins with"));
                l.push(person(n.name, "", me));
                at = ix.named(n.name, CREATURES).and_then(|t| if let To::Spot(k) = t { ix.nearest(k, me.at) } else { None }).map(|a| a.0);
            }
            l.push(head("What to do"));
            for (k, s) in q.steps.iter().enumerate() {
                l.push(line(format!("{}. {}", k + 1, s.journal)));
                if let Some((w, x, z)) = s.at {
                    l.push(way("The place", (i32::from(w), [x, z]), me));
                } else if s.target != NONE && let Some(n) = NPCS.get(usize::from(s.target)) {
                    l.push(person(n.name, "", me));
                }
            }
            if !q.rewards.is_empty() {
                l.push(head("What it gives"));
                for r in q.rewards.split(", ") {
                    l.push(link(r, ITEMS, String::new()));
                }
            }
            let need: Vec<usize> = q.requires.iter().map(|&r| usize::from(r)).collect();
            let then: Vec<usize> = GUIDED.iter().enumerate().filter(|(_, o)| o.requires.contains(&(i as u16))).map(|o| o.0).collect();
            for (word, of) in [("After", need), ("Leads to", then)] {
                if !of.is_empty() {
                    l.push(head(word));
                    l.extend(of.into_iter().take(LIST).map(quest_link));
                }
            }
            Page { title: q.name.into(), sub: said_of(to), picture: Picture::None, lines: l, at }
        }
        To::Spot(i) => {
            let s = &ix.spots[i];
            let near = ix.nearest(i, me.at);
            if let Some(c) = s.camp.map(|c| &CAMPS[c]) {
                if !c.note.is_empty() {
                    l.push(line(c.note));
                }
                l.push(dim(format!("{}, {}", c.place, world_name(c.world))));
                if !c.rare.is_empty() {
                    l.push(head("Rare here"));
                    l.extend(c.rare.iter().map(|r| link(r.trim_end_matches(" (raid)"), CREATURES, if r.ends_with("(raid)") { "Raid".into() } else { String::new() })));
                }
                let own: Vec<_> = c.own.iter().chain(c.drops).collect();
                if !own.is_empty() {
                    l.push(head(if c.table.is_empty() { "Drops here".to_string() } else { format!("{} drops here", c.table) }));
                    l.extend(own.into_iter().map(|d| link(d, ITEMS, db.item(d).map_or(String::new(), |k| if db.items[k].level > 0 { format!("level {}", db.items[k].level) } else { String::new() }))));
                }
            }
            if let Some(c) = s.coach.map(|c| &COACHES[c]) {
                l.push(dim(format!("In {}. Goes to:", c.town)));
                l.extend(c.to.iter().map(|t| link(t, PLACES, String::new())));
            }
            if !s.town.is_empty() {
                l.push(dim(format!("In {}", s.town)));
            }
            if s.at.is_empty() {
                l.push(dim("The guide has no spot for them on the map."));
            } else if s.at.len() > 1 {
                l.push(head(format!("{} places", s.at.len())));
                let mut v: Vec<At> = s.at.clone();
                v.sort_by(|a, b| apart(*a, me.at).unwrap_or(f32::MAX).total_cmp(&apart(*b, me.at).unwrap_or(f32::MAX)));
                for (k, a) in v.into_iter().take(10).enumerate() {
                    l.push(Said { words: if k == 0 { "The nearest".into() } else { format!("x {:.0}, z {:.0}", a.1[0], a.1[1]) }, ..way(&s.name, a, me) });
                }
            }
            for (word, from) in [("Sells", "merchant"), ("Gives for quests", "questReward"), ("Drops", "mobDrop")] {
                let v: Vec<&Thing> = db.items.iter().filter(|t| t.from == from && t.whose.eq_ignore_ascii_case(&s.name)).collect();
                if !v.is_empty() {
                    l.push(head(word));
                    l.extend(v.into_iter().map(|t| Said { right: if t.level > 0 { format!("level {}", t.level) } else { String::new() }, ..link(t.name, ITEMS, String::new()) }));
                }
            }
            if let Some(n) = NPCS.iter().position(|n| n.name.eq_ignore_ascii_case(&s.name)) {
                let v: Vec<usize> = GUIDED.iter().enumerate().filter(|(_, q)| usize::from(q.giver) == n || q.steps.iter().any(|s| usize::from(s.target) == n)).map(|q| q.0).collect();
                if !v.is_empty() {
                    l.push(head("Quests"));
                    l.extend(v.into_iter().take(LIST).map(quest_link));
                }
            }
            // a town's or a zone's own: who and what is about it
            if matches!(s.kind, "Town" | "Zone") && let Some((at, _)) = near {
                for (word, kinds, reach) in [("Camps near it", &["Camp"][..], 1500.0), ("Merchants", &["Merchant"][..], 500.0), ("Coachman", &["Coachman"][..], 400.0)] {
                    let mut v: Vec<(f32, usize)> = ix.spots.iter().enumerate().filter(|(_, o)| kinds.contains(&o.kind)).filter_map(|(k, o)| Some((o.at.iter().filter_map(|&a| apart(a, at)).min_by(f32::total_cmp)?, k))).filter(|v| v.0 < reach).collect();
                    v.sort_by(|a, b| a.0.total_cmp(&b.0));
                    if !v.is_empty() {
                        l.push(head(word));
                        l.extend(v.into_iter().take(LIST).map(|(_, k)| Said { ink: LINK, right: if ix.spots[k].level.is_empty() { String::new() } else { format!("level {}", ix.spots[k].level) }, go: Some(Go::See(To::Spot(k))), ..line(&ix.spots[k].name) }));
                    }
                }
            }
            Page { title: s.name.clone(), sub: [said_of(to), near.map_or(String::new(), |(a, f)| how_far(a, f))].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "), picture: Picture::None, lines: l, at: near.map(|n| n.0) }
        }
    }
}

fn quest_link(i: usize) -> Said {
    let q = &GUIDED[i];
    Said { ink: LINK, right: format!("level {}", q.levels.0), go: Some(Go::See(To::Quest(i))), ..line(q.name) }
}

/// An item's lines, the short ones with a number in them as many as `most` to a line.
fn packed(of: Vec<(String, [f32; 4])>, most: usize, l: &mut Vec<Said>) {
    const GAP: &str = "    ";
    let short = |s: &str| s.contains(char::is_numeric) && s.chars().count() <= 17;
    let from = l.len();
    for (words, ink) in of {
        // (better and worse are told apart by their colours)
        let n = l.len();
        match l.last_mut().filter(|o| n > from && short(&words) && o.ink == ink && o.words.split(GAP).all(short)) {
            Some(last) if last.words.split(GAP).count() < most && last.words.chars().count() + words.chars().count() < 46 => {
                last.words += GAP;
                last.words += &words;
            }
            _ => l.push(Said { ink, ..line(words) }),
        }
    }
}

/// A long text's lines, its headings and its lists.
fn text(s: &str, l: &mut Vec<Said>) {
    for t in s.split('\u{1f}') {
        l.push(match t.strip_prefix('#') {
            Some(h) => head(h),
            None => line(t),
        });
    }
}

/// How an item is had: from whom, or where what drops it is.
fn get_it(t: &Thing, me: &Me, l: &mut Vec<Said>) {
    match t.from {
        "merchant" => {
            l.push(dim("Sold by"));
            l.push(person(t.whose, t.place, me));
        }
        "questReward" => {
            l.push(dim("For a quest"));
            l.push(person(t.whose, t.place, me));
        }
        "crafting" => l.push(line(format!("Made: the {} set", t.whose))),
        "mobDrop" if !t.whose.ends_with("Loot Table") => l.push(person(t.whose, t.place, me)),
        "mobDrop" if t.place == "Generic" => l.push(line("Creatures of about its level, anywhere")),
        "mobDrop" => l.push(line(format!("Creatures of about its level in the {}", t.place))),
        _ => l.push(dim("The guide does not say.")),
    }
}

/// The camps known for it, then those of its region at its level.
fn camps_for(t: &Thing, me: &Me, l: &mut Vec<Said>) {
    let known = |c: &crate::map::markers::Camp| c.own.iter().chain(c.drops).any(|d| d.eq_ignore_ascii_case(t.name));
    let level = |c: &crate::map::markers::Camp| t.level > 0 && i64::from(c.levels.0) - 4 <= t.level && t.level <= i64::from(c.levels.1) + 4;
    let mut v: Vec<(bool, f32, usize)> = CAMPS.iter().enumerate().filter(|(_, c)| known(c) || (t.from == "mobDrop" && !t.place.is_empty() && c.table == t.place && level(c))).map(|(k, c)| (!known(c), apart((c.world, c.at), me.at).unwrap_or(1e9), k)).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    if !v.is_empty() {
        l.push(head("Camps to try"));
        for (_, _, k) in v.into_iter().take(10) {
            let c = &CAMPS[k];
            l.push(Said { right: format!("level {}", range(c.levels)), go: index().named(c.name, PLACES).map(Go::See), ink: LINK, ..line(c.name) });
        }
    }
}

/// What an entry is, for its second line.
pub fn said_of(to: To) -> String {
    let db = database::get();
    let level = |l: &str| if l.is_empty() { String::new() } else { format!(", level {l}") };
    match to {
        To::Item(i) => {
            let t = &db.items[i];
            format!("{}{}", t.what(), if t.level > 0 { format!(", level {}", t.level) } else { String::new() })
        }
        To::Spell(i) => format!("{}, level {}", db.spells[i].class, db.spells[i].level),
        To::Mastery(i) => {
            let m = &db.masteries[i];
            if m.group.is_empty() { format!("{} mastery", m.whose) } else { format!("{} mastery, {}", m.whose, m.group) }
        }
        To::Quest(i) => format!("{}, level {}", classes(GUIDED[i].classes), GUIDED[i].levels.0),
        To::Guide(i) => format!("{}{}", db.guides[i].part, level(db.guides[i].level)),
        To::Spot(i) => {
            let s = &index().spots[i];
            format!("{}{}", s.kind, level(&s.level))
        }
    }
}

// ---- the window -------------------------------------------------------------

#[derive(Default)]
pub struct Find {
    pub field: Field,
    pub tab: usize,
    pub top: i32,
    pub most: i32,
    /// the list, and how many under each tab
    pub hits: Vec<usize>,
    pub counts: [usize; TABS.len()],
    looked: Option<(String, usize, Me)>,
    pub chosen: Option<To>,
    /// those looked at before it
    pub past: Vec<To>,
    pub read_top: i32,
    pub read_most: i32,
    pub page: Option<(To, Me, f32, Page, Vec<Laid>)>,
    /// something was picked by hand: the first is not chosen over it
    pub picked: bool,
}

/// A line as it is drawn: which of the page's it is of, its words, and whether the first.
#[derive(Clone, Debug)]
pub struct Laid {
    pub of: usize,
    pub words: String,
    pub first: bool,
}

const ROW: f32 = 25.0;
const READ: f32 = 12.6;

/// The spells' own pictures on the disc, by the names the guide has for them.
fn glyph(name: &str) -> Vec<u32> {
    let as_is = |n: &str| [vi::ui::icon_id(n), vi::ui::icon_id(&n.to_lowercase())];
    let known = match name {
        "Defense_Active" => "defence_active",
        "Physical_Stat" => "Physical_Alteration",
        "Fire" | "Brazier" => "Wand",
        "DoT" => "Poison",
        "Cold" => "Profile_Cloud",
        n => n,
    };
    [as_is(name), as_is(known), as_is("Wand")].concat()
}

fn colour(tab: usize) -> [f32; 4] {
    match tab {
        PLACES => [0.48, 0.80, 0.46, 1.0],
        CREATURES => [0.93, 0.50, 0.38, 1.0],
        SPELLS => [0.60, 0.62, 1.0, 1.0],
        MASTERIES => [0.90, 0.70, 0.32, 1.0],
        QUESTS => [0.98, 0.88, 0.45, 1.0],
        _ => WHITE,
    }
}

impl Find {
    pub fn begin(&mut self) {
        *self = Find { tab: self.tab, ..Default::default() };
        self.field.active = true;
    }

    pub fn go(&mut self, tab: usize) {
        (self.tab, self.top, self.picked) = (tab.min(TABS.len() - 1), 0, false);
    }

    /// The list for what is typed, made again where that or the player's place changed.
    pub fn look(&mut self, me: &Me) {
        // (a few steps change nothing)
        let near = |a: &Me| a.level == me.level && a.class == me.class && apart(a.at, me.at).is_some_and(|d| d < 40.0);
        if self.looked.as_ref().is_some_and(|l| l.0 == self.field.text && l.1 == self.tab && near(&l.2)) {
            return;
        }
        let new = self.looked.as_ref().is_none_or(|l| l.0 != self.field.text || l.1 != self.tab);
        self.looked = Some((self.field.text.clone(), self.tab, *me));
        (self.hits, self.counts) = search(&self.field.text, self.tab, me);
        if new {
            (self.top, self.picked) = (0, false);
        }
        if !self.picked {
            let first = self.hits.first().map(|&i| index().all[i].to);
            if first != self.chosen {
                (self.chosen, self.read_top) = (first, 0);
                self.past.clear();
            }
        }
    }

    /// One picked, from the list or from what is said of another.
    pub fn see(&mut self, to: To, from: bool) {
        if self.chosen == Some(to) {
            return;
        }
        if from {
            self.past.extend(self.chosen);
        } else {
            self.past.clear();
        }
        (self.chosen, self.read_top, self.picked) = (Some(to), 0, true);
    }

    pub fn back(&mut self) {
        if let Some(to) = self.past.pop() {
            (self.chosen, self.read_top, self.picked) = (Some(to), 0, true);
        }
    }

    /// The next of the list, `d` on.
    pub fn step(&mut self, d: i32) {
        let n = self.hits.len() as i32;
        if n == 0 {
            return;
        }
        let ix = index();
        let at = self.hits.iter().position(|&i| Some(ix.all[i].to) == self.chosen).map_or(if d > 0 { -1 } else { n }, |i| i as i32);
        let to = (at + d).clamp(0, n - 1);
        self.see(ix.all[self.hits[to as usize]].to, false);
        let rows = n - self.most;
        self.top = self.top.clamp((to - rows + 1).max(0), to).min(self.most);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn read(&mut self, d: i32) {
        self.read_top = (self.read_top + d).clamp(0, self.read_most);
    }

    /// How wide the list is, of `w`.
    pub fn split(w: f32) -> f32 {
        (w * 0.44).clamp(150.0, 250.0)
    }

    pub fn draw(&mut self, p: &mut Pane, me: &Me, stats: &dyn Fn(&NetItem) -> Vec<(String, [f32; 4])>, now: i64) {
        self.look(me);
        p.field(&mut self.field, [0.0, 0.0, p.w, LINE], "Find anything: a place, a creature, an item, a spell, a quest", now);
        let words: Vec<String> = TABS.iter().zip(self.counts).enumerate().map(|(i, (t, n))| if i == 0 || !self.field.on() { t.to_string() } else { format!("{t} {n}") }).collect();
        p.tabs(LINE + 4.0, p.w, &words, self.tab);
        let y = LINE + 4.0 + TAB;
        let lw = Self::split(p.w);
        self.draw_list(p, [0.0, y, lw, p.h - y], me);
        self.draw_page(p, [lw + 7.0, y, p.w - lw - 7.0, p.h - y], me, stats);
    }

    fn draw_list(&mut self, p: &mut Pane, well: [f32; 4], me: &Me) {
        let ix = index();
        let db = database::get();
        p.well(well);
        let [x, y, w, h] = well;
        let rows = ((h - 2.8) / ROW).floor().max(1.0) as i32;
        let n = self.hits.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let side = if self.most > 0 { 8.0 } else { 2.0 };
        for (r, &i) in self.hits.iter().skip(self.top as usize).take(rows as usize).enumerate() {
            let e = &ix.all[i];
            let at = [x + 1.5, y + 1.4 + r as f32 * ROW, w - 1.5 - side, ROW];
            let chosen = self.chosen == Some(e.to);
            let on = p.row(at, self.top as usize + r, chosen);
            let mut tx = at[0] + 6.0;
            match e.to {
                To::Item(k) => {
                    let t = &db.items[k];
                    let hole = [at[0] + 3.0, at[1] + 2.6, 40.0, 19.6];
                    p.slot(hole, on || chosen);
                    let icon = if db.item(t.name) == Some(k) { database::picture(t.name) } else { database::art(t.name, t.kind, t.wear, t.attack) };
                    p.item(icon, [hole[0] + 2.0, hole[1] + 2.9, 36.0, 13.8], 1.0);
                    tx += 41.0;
                }
                To::Spell(k) => {
                    let hole = [at[0] + 3.0, at[1] + 2.6, 19.6, 19.6];
                    p.slot(hole, on || chosen);
                    p.glyph(&glyph(db.spells[k].icon), [hole[0] + 2.3, hole[1] + 2.3, 15.0, 15.0]);
                    tx += 21.0;
                }
                _ => {
                    p.shape(Shape::Round, [at[0] + 4.0, at[1] + 5.4, 4.6, 4.6], 2.3, colour(e.tab));
                    tx += 6.0;
                }
            }
            let room = at[0] + at[2] - tx - 3.0;
            let name = p.fit(0.56, &e.name, room);
            p.text(tx, at[1] + 0.8, 0.56, if on || chosen { GOLD } else { WHITE }, &name);
            let far = match e.to {
                To::Spot(k) => ix.nearest(k, me.at).map_or(String::new(), |(a, f)| how_far(a, f)),
                _ => String::new(),
            };
            let fw = if far.is_empty() { 0.0 } else { p.width(0.48, &far) + 5.0 };
            let sub = p.fit(0.48, &said_of(e.to), room - fw);
            p.text(tx, at[1] + 12.8, 0.48, DIM, &sub);
            if !far.is_empty() {
                p.right(at[0] + at[2] - 3.0, at[1] + 12.8, 0.48, MUTED, &far);
            }
            p.hit(at, Act::Find(Do::Pick(self.top as usize + r)));
        }
        if n == 0 {
            let other = self.counts[0] > 0;
            p.empty(well, if other { "Nothing here by that name, but there is under the other tabs." } else { "Nothing by that name." });
        }
        p.scroll(x + w - 5.5, y + 1.4, h - 2.8, rows, n, self.top);
    }

    fn draw_page(&mut self, p: &mut Pane, [x, y, w, h]: [f32; 4], me: &Me, stats: &dyn Fn(&NetItem) -> Vec<(String, [f32; 4])>) {
        let well = [x, y, w, h];
        p.well(well);
        let Some(to) = self.chosen else {
            return p.empty(well, "Type what you are looking for. Names, places, slots, classes and levels all work.");
        };
        let same = self.page.as_ref().is_some_and(|c| c.0 == to && (c.2 - w).abs() < 0.5 && c.1.level == me.level && apart(c.1.at, me.at).is_some_and(|d| d < 20.0));
        if !same {
            let page = about(to, me, stats);
            let mut laid = Vec::new();
            for (of, s) in page.lines.iter().enumerate() {
                let rw = if s.right.is_empty() { 0.0 } else { p.width(0.48, &s.right) + 6.0 };
                let words = if s.words.is_empty() {
                    vec![String::new()]
                } else if s.go.is_some() || !s.right.is_empty() {
                    vec![p.fit(0.54, &s.words, w - 26.0 - rw)]
                } else {
                    p.wrap(0.54, &s.words, w - 20.0)
                };
                laid.extend(words.into_iter().enumerate().map(|(k, words)| Laid { of, words, first: k == 0 }));
            }
            self.page = Some((to, *me, w, page, laid));
        }
        let Some((_, _, _, page, laid)) = &self.page else { return };
        let mut tx = x + 7.0;
        match &page.picture {
            Picture::Item(i) => {
                let hole = [x + 6.0, y + 5.0, 52.0, 25.4];
                p.slot(hole, false);
                p.item(*i, [hole[0] + 2.6, hole[1] + 3.7, 46.8, 18.0], 1.0);
                tx += 57.0;
            }
            Picture::Glyph(g) => {
                let hole = [x + 6.0, y + 5.0, 25.4, 25.4];
                p.slot(hole, false);
                p.glyph(&glyph(g), [hole[0] + 3.0, hole[1] + 3.0, 19.4, 19.4]);
                tx += 31.0;
            }
            Picture::None => {}
        }
        let room = x + w - tx - 6.0;
        let title = p.fit_bold(0.72, &page.title, room);
        p.bold(tx, y + 3.4, 0.72, GOLD, &title);
        let sub = p.fit(0.54, &page.sub, room);
        p.text(tx, y + 18.6, 0.54, DIM, &sub);
        p.rule(x + 5.0, y + 34.0, w - 10.0);
        // its lines, over the buttons where it has any
        let back = !self.past.is_empty();
        let foot = page.at.is_some() || back;
        let (y0, room) = (y + 38.0, h - 38.0 - if foot { FOOT_BUTTON + 9.0 } else { 3.0 });
        let rows = (room / READ).floor().max(1.0) as i32;
        let n = laid.len() as i32;
        self.read_most = (n - rows).max(0);
        self.read_top = self.read_top.clamp(0, self.read_most);
        for (r, l) in laid.iter().skip(self.read_top as usize).take(rows as usize).enumerate() {
            let s = &page.lines[l.of];
            let ly = y0 + r as f32 * READ;
            let at = [x + 3.0, ly - 0.6, w - if self.read_most > 0 { 11.0 } else { 6.0 }, READ];
            if s.head {
                p.rect([at[0], at[1] + 0.6, at[2], HEAD - 2.0], [0.62, 0.46, 0.21, 0.20]);
                p.text(x + 7.0, ly - 0.7, 0.54, s.ink, &l.words);
                continue;
            }
            let on = s.go.is_some() && p.on(at);
            if on {
                p.rect(at, [0.62, 0.46, 0.21, 0.34]);
            }
            let by = if s.go.is_some() { 12.0 } else { 8.0 };
            p.text(x + by, ly - 0.8, 0.54, if on { GOLD } else { s.ink }, &l.words);
            if l.first && !s.right.is_empty() {
                p.right(at[0] + at[2] - 3.0, ly + 0.2, 0.48, MUTED, &s.right);
            }
            if s.go.is_some() {
                p.hit(at, Act::Find(Do::Line(l.of)));
            }
        }
        p.scroll(x + w - 5.5, y0, room - 1.0, rows, n, self.read_top);
        if foot {
            let by = y + h - FOOT_BUTTON - 4.0;
            p.rule(x + 5.0, by - 3.0, w - 10.0);
            if page.at.is_some() {
                p.button([x + 5.0, by, 92.0, FOOT_BUTTON], "Set Waypoint", true, Act::Find(Do::Waypoint));
            }
            if back {
                p.button([x + w - 55.0, by, 50.0, FOOT_BUTTON], "Back", false, Act::Find(Do::Back));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me() -> Me {
        // Freeport, a level 20 warrior
        Me { at: (0, [25269.0, 15715.0]), level: 20, class: 0, race: 0 }
    }

    fn first(q: &str, tab: usize) -> &'static Entry {
        let (hits, _) = search(q, tab, &me());
        &index().all[*hits.first().unwrap_or_else(|| panic!("nothing for {q}"))]
    }

    /// Every record of every list is in it, and each is found by its own name.
    #[test]
    fn everything_is_in_it() {
        let (ix, db) = (index(), database::get());
        let of = |t: usize| ix.all.iter().filter(|e| e.tab == t).count();
        assert_eq!((of(ITEMS), of(SPELLS), of(MASTERIES), of(QUESTS)), (db.items.len(), db.spells.len(), db.masteries.len(), db.guides.len() + GUIDED.len()));
        for e in ENTRIES {
            let name = e.name.rsplit_once(" (").map_or(e.name, |n| n.0).to_lowercase();
            let camp = e.kind == "camp";
            assert!(camp || ix.all.iter().any(|x| x.low == e.name.trim().to_lowercase() || x.low == name.trim()), "{} is lost", e.name);
        }
        for n in NPCS.iter().map(|n| n.name).chain(COACHES.iter().map(|c| c.coachman)).chain(CAMPS.iter().map(|c| c.name)) {
            assert!(ix.all.iter().any(|e| e.name == n.trim() || e.low == n.trim().to_lowercase()), "{n} is lost");
        }
        for (k, e) in ix.all.iter().enumerate().step_by(97) {
            let (hits, counts) = search(&e.name, 0, &me());
            assert!(hits.contains(&k), "{} finds itself", e.name);
            assert_eq!(counts[0], counts[1..].iter().sum::<usize>());
            assert_eq!(ix.entry(e.to).map(|x| &x.name), Some(&e.name));
        }
    }

    #[test]
    fn the_best_answer_is_first() {
        assert_eq!((first("freeport", 0).name.as_str(), first("freeport", 0).tab), ("Freeport", PLACES));
        assert_eq!(first("deathfist tunic", 0).tab, ITEMS);
        assert_eq!(first("merchant yulia", 0).name, "Merchant Yulia");
        assert_eq!(first("tunic deathfist", 0).name, "Deathfist Tunic", "in any order");
        assert!(matches!(first("blind ambition", MASTERIES).to, To::Mastery(_)));
        // what it is, not only what it is called
        let db = database::get();
        let (hits, _) = search("ring level 47", ITEMS, &me());
        assert!(!hits.is_empty());
        for &h in hits.iter().take(5) {
            let To::Item(i) = index().all[h].to else { panic!() };
            assert!(db.items[i].level == 47 || index().all[h].low.contains("47"), "{}", db.items[i].name);
        }
        assert!(search("zzzzqq", 0, &me()).0.is_empty());
        // nothing typed: what is near, and what is near their level
        let near = first("", 0);
        let To::Spot(i) = near.to else { panic!() };
        assert!(index().nearest(i, me().at).unwrap().1.unwrap() < 600.0, "{}", near.name);
        let To::Item(i) = first("", ITEMS).to else { panic!() };
        assert!((18..=21).contains(&db.items[i].level));
    }

    /// From an item to the camps it drops at, from a merchant to what they sell, and back.
    #[test]
    fn one_leads_to_another() {
        let none = |_: &NetItem| Vec::new();
        let To::Spot(_) = first("merchant yulia", CREATURES).to else { panic!() };
        let p = about(first("merchant yulia", CREATURES).to, &me(), &none);
        assert!(p.at.is_some() && p.lines.iter().any(|l| l.words == "Sells"));
        let Some(Go::See(robe)) = p.lines.iter().find(|l| l.words.eq_ignore_ascii_case("plain robe")).and_then(|l| l.go.clone()) else { panic!("its wares") };
        let q = about(robe, &me(), &none);
        assert!(q.lines.iter().any(|l| l.words == "Merchant Yulia" && l.go.is_some()));
        let db = database::get();
        let i = db.items.iter().position(|t| t.place == "Arctic" && (20..25).contains(&t.level)).unwrap();
        let p = about(To::Item(i), &me(), &none);
        assert!(p.lines.iter().any(|l| l.words == "Camps to try"), "{:?}", p.lines);
        let mut f = Find::default();
        f.look(&me());
        f.see(robe, false);
        f.see(To::Item(i), true);
        f.back();
        assert_eq!((f.chosen, f.past.len()), (Some(robe), 0));
        // every page can be made
        for e in index().all.iter().step_by(61) {
            assert!(!about(e.to, &me(), &none).title.is_empty());
        }
    }
}

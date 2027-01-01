//! Crafting: every recipe the player knows in one list, whatever trade it is of, narrowed
//! by a name and by what it is, with what can be made now from what is carried; beside it
//! the one chosen: what it takes, what it gives, and how many to make. Its last tab is the
//! experiment: up to four things put together to see what comes of it.
//!
//! The requests and the answers are `craft`'s, one at a time as the game has them: a
//! trade's book, then what each recipe takes, the one chosen and the ones in sight first
//! (`craftplay`). The game's own pages (`craftwnd`) are for the full windows.

use super::bags::{Things, thing};
use super::kinds::block;
use super::pane::{BRONZE, Choice, FOOT_BUTTON, LINE, MUTED, Pane, TAB};
use super::Act;
use crate::craft::{Detail, Recipe};
use crate::extras::database;
use crate::extras::field::Field;
use crate::skin::paint::{DIM, GOLD, WHITE};
use net::dump::{CraftSlot, ItemList, NetItem};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

/// The trades as the Recipe Book lists them (`craft`'s numbers), then the two that no
/// server has had yet, there once the player has a level in them.
const TRADES: [i32; 6] = [3, 1, 0, 2, 4, 5];
const ALWAYS: usize = 4;
/// What a trade's tab says, and its name in full, by its number.
const WORDS: [(&str, &str); 6] = [("Weapons", "Weapon Crafting"), ("Armor", "Armor Crafting"), ("Tailoring", "Tailoring"), ("Jewelry", "Jewel Crafting"), ("Carpentry", "Carpentry"), ("Alchemy", "Alchemy")];
/// Where a trade's tool is worn: this and the trade's number.
const TOOL_WEAR: i64 = 22;
/// A trade's ranks to a level.
const RANKS: f32 = 10.0;
/// The experiment's tab, after however many trades there are.
const LAST: usize = 99;
/// What an experiment holds.
pub const MOST: usize = 4;

const GOOD: [f32; 4] = [0.52, 0.86, 0.54, 1.0];
const BAD: [f32; 4] = [1.0, 0.45, 0.38, 1.0];
/// What a recipe's rarest part is, and its colour.
const RARITY: [(&str, [f32; 4]); 4] = [("Common", WHITE), ("Uncommon", [0.49, 0.86, 0.45, 1.0]), ("Rare", [0.45, 0.68, 1.0, 1.0]), ("Ultra Rare", [0.80, 0.56, 1.0, 1.0])];
/// What may be made, by where it is worn.
const MAKES: [(&str, &[i64]); 16] = [
    ("Weapon", &[12, 14, 15]),
    ("Ranged", &[16, 17]),
    ("Shield", &[13]),
    ("Head", &[1]),
    ("Chest", &[5]),
    ("Robe", &[2]),
    ("Forearm", &[6, 7]),
    ("Hands", &[19]),
    ("Waist", &[9]),
    ("Legs", &[10]),
    ("Feet", &[11]),
    ("Ring", &[8]),
    ("Ear", &[3]),
    ("Neck", &[4]),
    ("Held", &[18]),
    ("Other", &[]),
];
const SORTS: [&str; 7] = ["Your level first", "Can make first", "Highest first", "Lowest first", "By material", "By name", "Book order"];
/// The player's own order, which a recipe is dragged about in.
const OWN: i32 = 6;
pub const ANY: i32 = -1;

/// What a thing that is made is, by the word it is called by: where it is worn and how it is
/// swung. (Most of what is made no list has until the server has shown one.)
const CALLED: [(&[&str], i64, i64); 18] = [
    (&["helm", "coif", "cap", "hat", "hood", "circlet", "crown", "tiara"], 1, 0),
    (&["breastplate", "tunic", "vest", "shirt", "chestplate"], 5, 0),
    (&["robe"], 2, 0),
    (&["bracers", "bracer", "sleeves"], 7, 0),
    (&["gloves", "gauntlets", "mitts"], 19, 0),
    (&["greaves", "leggings", "pants", "trousers"], 10, 0),
    (&["boots", "shoes", "sandals", "slippers"], 11, 0),
    (&["belt", "sash", "girdle"], 9, 0),
    (&["shield", "targe", "buckler"], 13, 0),
    (&["ring"], 8, 0),
    (&["earring"], 3, 0),
    (&["necklace", "choker", "pendant", "amulet", "collar"], 4, 0),
    (&["bow", "crossbow"], 16, 7),
    (&["sword", "blade", "axe", "hatchet", "scimitar", "cutlass", "katana", "scythe", "sickle"], 12, 1),
    (&["flamberge", "claymore", "halberd", "glaive"], 15, 2),
    (&["mace", "hammer", "club", "flail", "morningstar", "maul"], 12, 3),
    (&["staff", "stave"], 15, 4),
    (&["dagger", "knife", "dirk", "stiletto", "rapier", "spear", "lance", "pike", "trident", "fork"], 12, 5),
];

fn called(name: &str) -> Option<(i64, i64)> {
    let low = name.to_lowercase();
    low.split(|c: char| !c.is_alphanumeric()).rev().find_map(|w| CALLED.iter().find(|c| c.0.contains(&w))).map(|c| (c.1, c.2))
}

/// What is chosen from a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Material,
    Makes,
    Rarity,
    Level,
    Sort,
}

const PICKS: [Pick; 5] = [Pick::Material, Pick::Makes, Pick::Rarity, Pick::Level, Pick::Sort];

/// Boxes to tick over the list.
const ONLY: [&str; 4] = ["Can make", "Gives XP", "I can use", "Favorites"];
const CAN: usize = 0;
const TEACHES: usize = 1;
const MINE: usize = 2;
const LIKED: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a recipe chosen, one starred
    One(i32),
    Star(i32),
    Open(Pick),
    Choose(Pick, i32),
    Only(usize),
    Reset,
    /// the trade's level, the thing made, one of what it takes, the tool: pointed at
    Trade(i32),
    Made,
    Need(usize),
    Tool,
    /// how many: a step, typed, as many as there can be
    Step(i32),
    Count,
    Make,
    MakeAll,
    Stop,
    Remove,
    /// something carried put in the experiment, by its inventory id; one of its four taken
    /// out, all of them; the four put together; the last four once more
    Put(u32),
    Out(usize),
    Empty,
    Mix,
    Again,
}

/// How a line said of what was done reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tone {
    #[default]
    Plain,
    Good,
    Bad,
}

impl Tone {
    fn ink(self) -> [f32; 4] {
        match self {
            Tone::Plain => DIM,
            Tone::Good => GOOD,
            Tone::Bad => BAD,
        }
    }
}

/// What was asked of the server and is not answered yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Book(i32),
    Detail(i32),
    Make,
    Mix,
    Remove,
    Move,
}

/// Something the player did that waits its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    Remove(i32),
    /// the first put where the second is
    Move(i32, i32),
    Mix,
    Scribe(i32),
}

/// A recipe being made, over and over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub id: i32,
    pub name: String,
    /// how many are wanted, made so far and failed, and the experience they gave
    pub of: i32,
    pub made: i32,
    pub failed: i32,
    pub xp: i64,
    /// when the next may be asked for
    pub due: i64,
}

impl Run {
    /// What it came to.
    fn said(&self) -> String {
        let mut s = if self.of > 1 || self.made != 1 { format!("Made {} of {}.", self.made, self.of) } else { format!("Made {}.", self.name) };
        match self.failed {
            0 => {}
            1 => s.push_str(" 1 failed."),
            n => s.push_str(&format!(" {n} failed.")),
        }
        if self.xp > 0 {
            s.push_str(&format!(" +{} XP.", crate::extras::shelf::thousands(self.xp)));
        }
        s
    }
}

/// What a recipe takes and gives, and the tool worn as the server said whether one is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    pub detail: Detail,
    pub tool: u32,
}

/// A recipe as it is listed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: i32,
    pub skill: i32,
    pub order: i32,
    pub level: i32,
    pub rarity: u8,
    pub name: String,
    /// its material, and that one's place in the trade's list
    pub of: String,
    pub comp: u8,
    /// by `MAKES`, where it is known
    pub makes: Option<usize>,
    pub usable: bool,
    /// how many can be made of what is carried, once it is known what it takes; how many
    /// of its parts are short
    pub can: Option<i64>,
    pub short: usize,
    pub icon: i64,
}

/// An experiment that was tried.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tried {
    pub what: Vec<String>,
    pub came: String,
    pub tone: Tone,
}

/// A thing in the experiment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub id: i64,
    pub name: String,
    pub icon: i64,
}

/// How a trade's tool is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolIs {
    /// worn, and good enough as far as is known; how much of it is left
    Fine(f32),
    Weak,
    Broken,
    /// in the bags, by its inventory id
    Carried(u32),
    None,
}

#[derive(Default)]
pub struct Craft {
    /// 0 every trade, then one each; `LAST` the experiment
    pub tab: usize,
    pub field: Field,
    /// how many, being typed
    pub num: Field,
    pub picked: [i32; 5],
    /// the material chosen: its name, as the list of them changes
    material: Option<String>,
    pub only: [bool; 4],
    pub open: Option<Pick>,
    under: [[f32; 4]; 5],
    pub top: i32,
    pub most: i32,
    pub read_top: i32,
    read_most: i32,
    /// how many rows were drawn, for the ones in sight
    rows: i32,
    pub chosen: Option<i32>,
    pub count: i32,
    pub note: (String, Tone),
    // ---- what the server said
    pub books: [Option<Vec<Recipe>>; 6],
    /// a book that has to be read again, what is listed of it meanwhile as it was
    pub stale: [bool; 6],
    pub known: HashMap<i32, Known>,
    /// recipes the server says nothing of
    pub none: HashSet<i32>,
    pub asked: Option<Asked>,
    /// when that was, and when the last answer came
    pub at: i64,
    pub heard: i64,
    pub deeds: Vec<Deed>,
    pub run: Option<Run>,
    /// a refusal's reason is told in the chat right after it
    pub listen: Option<i64>,
    /// how far each trade is into its rank where the server tells: its level and rank then,
    /// the experience and what the rank takes
    pub progress: [Option<([u32; 2], [i64; 2])>; 6],
    // ---- as they are listed
    key: u64,
    told: u32,
    /// what the list was last made by
    by: u64,
    pub all: Vec<Entry>,
    pub shown: Vec<usize>,
    materials: Vec<String>,
    pub have: HashMap<String, i64>,
    pub stored: HashMap<String, i64>,
    products: HashMap<i32, (String, Option<usize>, Option<NetItem>)>,
    pub trades: Vec<i32>,
    // ---- the experiment
    pub parts: Vec<Part>,
    pub last: Vec<Part>,
    pub tried: Vec<Tried>,
    /// one that made nothing, not known yet to be for want of something else
    pub doubt: Option<(i64, String)>,
    // ---- what is kept of it for a character
    who: Option<(i64, String)>,
    pub liked: BTreeSet<i32>,
    pub barren: BTreeSet<String>,
}

/// A name as names are told apart.
pub fn low(s: &str) -> String {
    s.trim_matches(['\0', ' ']).to_lowercase()
}

fn plain(s: &[u16]) -> String {
    String::from_utf16_lossy(s).trim_matches(['\0', ' ']).to_string()
}

/// What `d` takes, a thing named twice once: its name and how many.
pub fn needs(d: &Detail) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = Vec::new();
    for (name, n) in d.ingredients.iter().filter(|i| i.1 > 0) {
        let name = plain(name);
        match out.iter_mut().find(|o| low(&o.0) == low(&name)) {
            Some(o) => o.1 += i64::from(*n),
            None => out.push((name, i64::from(*n))),
        }
    }
    out
}

/// How many times what is carried is all that `d` takes, and how many of its parts are short.
pub fn can_make(d: &Detail, have: &HashMap<String, i64>) -> (i64, usize) {
    let all = needs(d);
    let of = |n: &(String, i64)| have.get(&low(&n.0)).copied().unwrap_or(0) / n.1;
    let can = all.iter().map(of).min().unwrap_or(0);
    (can, all.iter().filter(|n| of(n) == 0).count())
}

/// What a success gives a trade's level `skill` on a recipe of `level`: all of it, half,
/// or none (the server's rule).
pub fn teaches(level: i32, skill: i32) -> i32 {
    match skill - level {
        i32::MIN..0 => 0,
        0 => 2,
        1 => 1,
        _ => 0,
    }
}

/// Things put together told apart from others: their names in order.
pub fn mixture(names: &[String]) -> String {
    let mut all: Vec<String> = names.iter().map(|n| low(n)).collect();
    all.sort();
    all.join("|")
}

/// "jewel crafting level 3 rank 4: 120 of 300 XP to rank 5.": the trade, where it is and how
/// far.
pub fn progress(line: &str) -> Option<(usize, [u32; 2], [i64; 2])> {
    let (trade, rest) = line.split_once(" level ")?;
    let skill = WORDS.iter().position(|w| w.1.eq_ignore_ascii_case(trade.trim()))?;
    let (at, xp) = rest.split_once(": ")?;
    let (level, rank) = at.split_once(" rank ")?;
    let (have, of) = xp.split_once(" XP to ")?.0.split_once(" of ")?;
    let n = |s: &str| s.trim().replace(',', "").parse::<i64>().ok();
    Some((skill, [n(level)? as u32, n(rank)? as u32], [n(have)?, n(of)?.max(1)]))
}

/// A thing carried that may go in an experiment (the game's own rule).
pub fn component(it: &NetItem) -> bool {
    it.item.p54 > 0 && it.item.p4c != 8 && it.equip_slot == -1
}

/// How the tool of `skill` is, `known` what the server last said of one of its recipes.
pub fn tool(inv: &ItemList, skill: i32, level: i64, known: Option<&Known>) -> ToolIs {
    let mine = || inv.items.iter().filter(|i| i.item.wear_slot == TOOL_WEAR + i64::from(skill));
    if let Some(t) = mine().find(|i| i.equip_slot != -1) {
        if t.item.max_hp > 0 && t.cur_hp <= 0 {
            return ToolIs::Broken;
        }
        if known.is_some_and(|k| k.tool == t.inv_index && k.detail.tools.iter().any(|t| t.1 == 0)) {
            return ToolIs::Weak;
        }
        return ToolIs::Fine(if t.item.max_hp > 0 { t.cur_hp as f32 / t.item.max_hp as f32 } else { 1.0 });
    }
    // the best of them that can be held
    mine().filter(|i| i.item.level_req <= level && (i.item.max_hp <= 0 || i.cur_hp > 0)).max_by_key(|i| i.item.level_req).map_or(ToolIs::None, |i| ToolIs::Carried(i.inv_index))
}

/// The tool of `skill` that is worn, by its inventory id; 0 none.
pub fn worn_tool(inv: &ItemList, skill: i32) -> u32 {
    inv.items.iter().find(|i| i.equip_slot != -1 && i.item.wear_slot == TOOL_WEAR + i64::from(skill)).map_or(0, |i| i.inv_index)
}

const FILE: &str = "crafting.opt";

/// What the window is read from before it is drawn.
pub struct Look<'a> {
    pub inv: &'a ItemList,
    pub bank: &'a ItemList,
    pub slots: &'a [CraftSlot; 6],
    pub class: i64,
    pub race: i64,
    pub level: i64,
    /// a material's name, by the trade and its place there
    pub material: &'a dyn Fn(i32, u8) -> String,
}

/// What it is drawn from.
pub struct Said<'a> {
    pub things: &'a Things<'a>,
    pub slots: &'a [CraftSlot; 6],
    /// a stat's name by its number
    pub stat: &'a dyn Fn(i32) -> String,
    pub level: i64,
    /// a recipe being dragged
    pub held: Option<i32>,
    pub now: i64,
}

impl Craft {
    // ---- what is kept -------------------------------------------------------

    /// The character played: its favorites and what it has tried in vain.
    pub fn character(&mut self, id: i64, name: &str) {
        if self.who.as_ref().is_some_and(|w| w.0 == id && w.1 == name) {
            return;
        }
        let me = format!("{id}:{name}");
        *self = Craft { who: Some((id, name.to_string())), count: 1, picked: [ANY, ANY, ANY, ANY, 0], ..Default::default() };
        for l in crate::extras::wheel::read(FILE).lines() {
            let mut f = l.split('\t');
            if f.next() != Some(me.as_str()) {
                continue;
            }
            match (f.next(), f.next()) {
                (Some("like"), Some(n)) => self.liked.extend(n.parse::<i32>().ok()),
                (Some("vain"), Some(m)) => {
                    self.barren.insert(m.to_string());
                }
                _ => {}
            }
        }
    }

    pub fn keep(&self) {
        let Some((id, name)) = &self.who else { return };
        let me = format!("{id}:{name}");
        let mut out: String = crate::extras::wheel::read(FILE).lines().filter(|l| l.split('\t').next() != Some(me.as_str()) && !l.trim().is_empty()).map(|l| format!("{l}\n")).collect();
        out.extend(self.liked.iter().map(|n| format!("{me}\tlike\t{n}\n")));
        out.extend(self.barren.iter().map(|m| format!("{me}\tvain\t{m}\n")));
        if let Err(e) = crate::settings::store_write(FILE, out.as_bytes()) {
            crate::say(&format!("the crafting favorites were not kept: {e}"));
        }
    }

    // ---- its tabs -----------------------------------------------------------

    fn listed(&self) -> &[i32] {
        if self.trades.is_empty() { &TRADES[..ALWAYS] } else { &self.trades }
    }

    pub fn experiment(&self) -> bool {
        self.tab == LAST
    }

    /// Where the tab that is up stands among them.
    fn place(&self) -> usize {
        self.tab.min(self.listed().len() + 1)
    }

    /// The trade of the tab that is up; none for all of them and the experiment.
    pub fn trade(&self) -> Option<i32> {
        self.tab.checked_sub(1).and_then(|t| self.listed().get(t)).copied()
    }

    pub fn go(&mut self, tab: usize) {
        self.tab = if tab > self.listed().len() { LAST } else { tab };
        (self.top, self.read_top, self.open) = (0, 0, None);
        (self.picked[Pick::Material as usize], self.material) = (ANY, None);
        self.field = Field::default();
        self.num.active = false;
    }

    /// Trade `skill`'s tab up.
    pub fn show(&mut self, skill: i32) {
        let at = self.listed().iter().position(|t| *t == skill).unwrap_or(0);
        self.go(at + 1);
    }

    /// The experiment's up.
    pub fn show_experiment(&mut self) {
        self.go(LAST);
    }

    /// The next tab, or the one before.
    pub fn along(&mut self, d: i32) {
        self.go((self.place() as i32 + d).rem_euclid(self.listed().len() as i32 + 2) as usize);
    }

    /// As it comes up from being away.
    pub fn rest(&mut self) {
        (self.open, self.listen) = (None, None);
        self.num.active = false;
        self.note = Default::default();
        self.deeds.clear();
        self.parts.clear();
    }

    pub fn say(&mut self, s: impl Into<String>, t: Tone) {
        self.note = (s.into(), t);
    }

    /// Something a book holds is not as it was.
    pub fn touch(&mut self) {
        self.told = self.told.wrapping_add(1);
    }

    // ---- the list -----------------------------------------------------------

    /// The list made again where anything it is made of changed.
    pub fn look(&mut self, l: &Look) {
        let mut h = std::hash::DefaultHasher::new();
        for i in &l.inv.items {
            (i.inv_index, i.quantity, i.equip_slot, i.item.id).hash(&mut h);
        }
        for i in &l.bank.items {
            (i.inv_index, i.quantity).hash(&mut h);
        }
        let live = |s: i32| (1..99).contains(&l.slots[s as usize].0[1]);
        (self.told, l.level, l.slots.map(|s| s.0[1]), l.inv.items.len()).hash(&mut h);
        let key = h.finish() | 1;
        if key == self.key {
            return;
        }
        self.key = key;
        self.trades = TRADES.into_iter().enumerate().filter(|&(n, s)| n < ALWAYS || live(s)).map(|t| t.1).collect();
        let count = |items: &[NetItem]| {
            let mut m: HashMap<String, i64> = HashMap::new();
            for i in items.iter().filter(|i| i.equip_slot == -1) {
                *m.entry(low(&i.item.name)).or_default() += i.quantity.max(1);
            }
            m
        };
        (self.have, self.stored) = (count(&l.inv.items), count(&l.bank.items));
        let mut all = Vec::new();
        for r in self.books.iter().flatten().flatten() {
            let known = self.known.get(&r.id);
            let name = known.map(|k| plain(&k.detail.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| plain(&r.name));
            let p = self.products.entry(r.id).or_default();
            if p.0 != name || p.2.is_none() {
                let it = database::record(&name);
                let wear = it.as_ref().map(|i| i.item.wear_slot).or_else(|| known.and(Some(called(&name).map_or(-1, |c| c.0))));
                let makes = wear.map(|w| MAKES.iter().position(|m| m.1.contains(&w)).unwrap_or(MAKES.len() - 1));
                *p = (name.clone(), makes, it);
            }
            let (can, short) = known.map_or((None, 0), |k| {
                let (n, s) = can_make(&k.detail, &self.have);
                (Some(n), s)
            });
            all.push(Entry {
                id: r.id,
                skill: i32::from(r.skill),
                order: r.order,
                level: i32::from(r.level),
                rarity: r.difficulty.min(3),
                of: (l.material)(i32::from(r.skill), r.comp),
                comp: r.comp,
                makes: p.1,
                usable: p.2.as_ref().is_some_and(|i| crate::inventory::can_use(i, l.class, l.race, l.level)),
                can,
                short,
                icon: database::known_picture(&name).unwrap_or_else(|| called(&name).map_or_else(|| database::picture(&name), |(wear, how)| database::art(&name, "", wear, how))),
                name: plain(&r.name),
            });
        }
        self.all = all;
    }

    /// Whether `e` is in the list; `as_if`: with that chosen in place of what is.
    pub fn keeps(&self, e: &Entry, slots: &[CraftSlot; 6], as_if: Option<(Pick, i32)>) -> bool {
        let at = |w: Pick| match as_if {
            Some((v, id)) if v == w => id,
            _ => self.picked[w as usize],
        };
        let material = match as_if {
            Some((Pick::Material, id)) => usize::try_from(id).ok().and_then(|i| self.materials.get(i)),
            _ => self.material.as_ref(),
        };
        let level = slots[e.skill.clamp(0, 5) as usize].0[1] as i32;
        self.trade().is_none_or(|t| t == e.skill)
            && material.is_none_or(|m| *m == e.of)
            && (at(Pick::Makes) == ANY || e.makes == Some(at(Pick::Makes) as usize))
            && (at(Pick::Rarity) == ANY || i32::from(e.rarity) == at(Pick::Rarity))
            && (at(Pick::Level) == ANY || e.level == at(Pick::Level))
            && (!self.only[CAN] || e.can.is_some_and(|n| n > 0))
            && (!self.only[TEACHES] || teaches(e.level, level) > 0)
            && (!self.only[MINE] || e.usable)
            && (!self.only[LIKED] || self.liked.contains(&e.id))
            && self.field.keeps(&format!("{} {} {}", e.name, e.of, e.makes.map_or("", |m| MAKES[m].0)))
    }

    /// Which of them are listed, in their order.
    pub fn list(&mut self, slots: &[CraftSlot; 6]) {
        let mut h = std::hash::DefaultHasher::new();
        (self.key, self.tab, self.picked, &self.material, self.only, &self.field.text, &self.liked).hash(&mut h);
        let by = h.finish() | 1;
        if by == self.by {
            return;
        }
        self.by = by;
        let place = |s: i32| TRADES.iter().position(|t| *t == s).unwrap_or(9);
        // the materials there are, in the trades' own order
        let mut of: Vec<(usize, u8, &str)> = self.all.iter().filter(|e| self.trade().is_none_or(|t| t == e.skill)).map(|e| (place(e.skill), e.comp, e.of.as_str())).collect();
        of.sort();
        let mut materials: Vec<String> = Vec::new();
        for (_, _, m) in of {
            if !m.is_empty() && !materials.iter().any(|o| o == m) {
                materials.push(m.to_string());
            }
        }
        self.materials = materials;
        self.picked[Pick::Material as usize] = self.material.as_ref().and_then(|m| self.materials.iter().position(|o| o == m)).map_or(ANY, |i| i as i32);
        let mut list: Vec<usize> = (0..self.all.len()).filter(|&i| self.keeps(&self.all[i], slots, None)).collect();
        let name = |e: &Entry| e.name.to_lowercase();
        let all = &self.all;
        match self.picked[Pick::Sort as usize] {
            1 => list.sort_by_cached_key(|&i| (all[i].can.unwrap_or(0) == 0, all[i].short, -all[i].level, name(&all[i]))),
            2 => list.sort_by_cached_key(|&i| (-all[i].level, name(&all[i]))),
            3 => list.sort_by_cached_key(|&i| (all[i].level, name(&all[i]))),
            4 => list.sort_by_cached_key(|&i| (place(all[i].skill), all[i].comp, -all[i].level, name(&all[i]))),
            5 => list.sort_by_cached_key(|&i| name(&all[i])),
            OWN => list.sort_by_cached_key(|&i| (place(all[i].skill), all[i].order)),
            // what is over the player's level last
            _ => list.sort_by_cached_key(|&i| (all[i].level > slots[all[i].skill.clamp(0, 5) as usize].0[1] as i32, -all[i].level, name(&all[i]))),
        }
        self.shown = list;
        if self.chosen.is_none_or(|c| !self.all.iter().any(|e| e.id == c)) {
            self.chosen = self.shown.first().map(|&i| self.all[i].id);
        }
    }

    pub fn one(&self) -> Option<&Entry> {
        self.all.iter().find(|e| Some(e.id) == self.chosen)
    }

    pub fn product(&self, id: i32) -> Option<&NetItem> {
        self.products.get(&id)?.2.as_ref()
    }

    /// Whether the list may be put in another order by dragging: one trade's own, all of it.
    pub fn may_order(&self) -> bool {
        self.trade().is_some() && self.picked[Pick::Sort as usize] == OWN && !self.narrowed()
    }

    fn narrowed(&self) -> bool {
        self.field.on() || self.material.is_some() || self.picked[1..4] != [ANY; 3] || self.only != [false; 4]
    }

    pub fn choose(&mut self, id: i32) {
        if self.chosen != Some(id) {
            (self.chosen, self.read_top, self.count) = (Some(id), 0, 1);
            self.num.active = false;
            if self.run.is_none() {
                self.note = Default::default();
            }
        }
    }

    /// The keys a recipe on.
    pub fn step(&mut self, d: i32) {
        if self.shown.is_empty() {
            return;
        }
        let at = self.shown.iter().position(|&i| Some(self.all[i].id) == self.chosen);
        let to = at.map_or(0, |a| (a as i32 + d).clamp(0, self.shown.len() as i32 - 1));
        self.choose(self.all[self.shown[to as usize]].id);
        self.top = self.top.clamp((to - self.rows + 1).max(0), to);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn read(&mut self, d: i32) {
        self.read_top = (self.read_top + d).clamp(0, self.read_most);
    }

    pub fn pick(&mut self, w: Pick, id: i32) {
        self.picked[w as usize] = id;
        if w == Pick::Material {
            self.material = usize::try_from(id).ok().and_then(|i| self.materials.get(i)).cloned();
        }
        (self.open, self.top) = (None, 0);
    }

    pub fn reset(&mut self) {
        let sort = self.picked[Pick::Sort as usize];
        (self.picked, self.material, self.only, self.field, self.top) = ([ANY, ANY, ANY, ANY, sort], None, [false; 4], Field::default(), 0);
    }

    pub fn star(&mut self, id: i32) {
        if !self.liked.remove(&id) {
            self.liked.insert(id);
        }
        self.keep();
    }

    /// The next recipe to ask about: the one chosen (again where another tool is worn since),
    /// those in sight, the rest.
    pub fn wants(&self, worn: &dyn Fn(i32) -> u32) -> Option<i32> {
        if let Some(e) = self.one()
            && !self.none.contains(&e.id)
            && self.known.get(&e.id).is_none_or(|k| k.tool != worn(e.skill))
        {
            return Some(e.id);
        }
        let new = |e: &&Entry| !self.known.contains_key(&e.id) && !self.none.contains(&e.id);
        let sight = self.shown.iter().skip(self.top.max(0) as usize).take(self.rows.max(1) as usize).filter_map(|&i| self.all.get(i)).find(new);
        sight.or_else(|| self.shown.iter().filter_map(|&i| self.all.get(i)).find(new)).or_else(|| self.all.iter().find(new)).map(|e| e.id)
    }

    /// Why recipe `id` cannot be made now.
    pub fn why_not(&self, id: i32, slots: &[CraftSlot; 6], inv: &ItemList, level: i64) -> Option<String> {
        let e = self.all.iter().find(|e| e.id == id)?;
        let trade = WORDS[e.skill.clamp(0, 5) as usize].1;
        if slots[e.skill.clamp(0, 5) as usize].0[1] < e.level as u32 {
            return Some(format!("You need {trade} level {}.", e.level));
        }
        let known = self.known.get(&e.id);
        match tool(inv, e.skill, level, known) {
            ToolIs::None => return Some(format!("You need a {trade} tool.")),
            ToolIs::Carried(_) => return Some("Equip your tool first. It's in your bags.".into()),
            ToolIs::Weak => return Some("You need a better tool for this recipe.".into()),
            ToolIs::Broken => return Some("Your tool is broken.".into()),
            ToolIs::Fine(_) => {}
        }
        match e.can {
            None => Some("Looking up what it takes...".into()),
            Some(0) => Some("You don't have everything it needs.".into()),
            Some(_) => None,
        }
    }

    /// How many of the one chosen can be made.
    pub fn most_now(&self) -> i32 {
        self.one().and_then(|e| e.can).unwrap_or(0).clamp(0, 999) as i32
    }

    // ---- the experiment -----------------------------------------------------

    /// One of what is carried in it, if there is another of it and room.
    pub fn put(&mut self, it: &NetItem, icon: i64) -> bool {
        let there = self.parts.iter().filter(|p| p.id == it.item.id).count() as i64;
        let no = if !component(it) {
            format!("{} can't go in an experiment.", it.item.name)
        } else if self.parts.len() >= MOST {
            "It holds four things. Take one out first.".into()
        } else if there >= it.quantity.max(1) {
            format!("You have no more {}.", it.item.name)
        } else {
            self.parts.push(Part { id: it.item.id, name: it.item.name.clone(), icon });
            self.note = Default::default();
            return true;
        };
        self.say(no, Tone::Bad);
        false
    }

    /// The last four once more, those that are still carried.
    pub fn again(&mut self, inv: &ItemList) {
        self.parts.clear();
        for p in self.last.clone() {
            let there = self.parts.iter().filter(|o| o.id == p.id).count() as i64;
            let have: i64 = inv.items.iter().filter(|i| i.item.id == p.id && component(i)).map(|i| i.quantity.max(1)).sum();
            if there < have {
                self.parts.push(p);
            }
        }
        if self.parts.len() < self.last.len() {
            self.say("You don't have all of it any more.", Tone::Bad);
        }
    }

    /// A recipe the player knows that takes just what is in it.
    pub fn same(&self) -> Option<&Entry> {
        let mut mine: Vec<String> = self.parts.iter().map(|p| low(&p.name)).collect();
        mine.sort();
        self.all.iter().find(|e| {
            self.known.get(&e.id).is_some_and(|k| {
                let mut its: Vec<String> = needs(&k.detail).into_iter().flat_map(|(n, q)| std::iter::repeat_n(low(&n), q.clamp(0, 9) as usize)).collect();
                its.sort();
                !its.is_empty() && its == mine
            })
        })
    }

    /// What can go in it, by its place in the bags, in the order of their names.
    pub fn components(&self, inv: &ItemList) -> Vec<usize> {
        let mut list: Vec<usize> = (0..inv.items.len()).filter(|&i| component(&inv.items[i]) && self.field.keeps(&inv.items[i].item.name)).collect();
        list.sort_by_cached_key(|&i| (low(&inv.items[i].item.name), i));
        list
    }
}

// ---- drawn ------------------------------------------------------------------

/// Nine recipes, and under the target's frame.
pub const ROOM: [f32; 2] = [548.0, 294.0];
pub const LEAST: [f32; 2] = [470.0, 236.0];
const ROW: f32 = 24.0;
const GAP: f32 = 9.0;
/// Where the list begins, under the tabs, the search and the lists to choose from.
const UNDER: f32 = TAB + 6.0 + 2.0 * (LINE + 4.0);
/// What is under what is said of the chosen one: a note, how many and the buttons.
const ACTS: f32 = FOOT_BUTTON + 31.0;

fn a(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// A smith's hammer, for a tool there is none of.
const HAMMER: i64 = -133430711;

/// A star about `at`, `r` from its middle to its points.
fn star(p: &mut Pane, at: [f32; 2], r: f32, ink: [f32; 4]) {
    let pt = |k: i32| {
        let (t, r) = (k as f32 * std::f32::consts::PI / 5.0, if k % 2 == 0 { r } else { r * 0.45 });
        [at[0] + r * t.sin(), at[1] - r * t.cos()]
    };
    for k in 0..5 {
        p.poly([at, pt(2 * k - 1), pt(2 * k), pt(2 * k + 1)], ink);
    }
}

/// A gauge `t` of its way full.
fn gauge(p: &mut Pane, at: [f32; 4], t: f32, ink: [f32; 4]) {
    let [x, y, w, h] = at;
    p.rect([x - 0.7, y - 0.7, w + 1.4, h + 1.4], [0.0, 0.0, 0.0, 0.9]);
    p.rect(at, [0.10, 0.09, 0.08, 1.0]);
    if t > 0.0 {
        p.gem_bar([x, y, (w * t.min(1.0)).max(1.5), h], ink);
    }
}

fn picture(p: &mut Pane, icon: i64, at: [f32; 4], alpha: f32) {
    let [x, y, w, h] = at;
    p.rect(at, [0.0, 0.0, 0.0, 0.85]);
    let iw = (w - 3.0).min((h - 2.4) * 114.0 / 44.0);
    let ih = iw * 44.0 / 114.0;
    p.item(icon, [x + (w - iw) / 2.0, y + (h - ih) / 2.0, iw, ih], alpha);
}

/// A line of what is said of the chosen one.
enum Bit {
    Head(&'static str),
    Need(usize),
    Tool,
    Gives(String, Option<String>),
    Words(String),
    Gap,
    Remove,
}

impl Bit {
    fn high(&self) -> f32 {
        match self {
            Bit::Head(_) => 15.0,
            Bit::Need(_) | Bit::Tool => 17.0,
            Bit::Gives(..) | Bit::Words(_) => 12.0,
            Bit::Gap => 5.0,
            Bit::Remove => 14.0,
        }
    }
}

impl Craft {
    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        if !self.num.active {
            self.num.text.clear();
        }
        let over = p.p;
        if self.open.is_some() {
            p.p = None;
        }
        let (w, h) = (p.w, p.h);
        p.rule(0.0, TAB + 0.6, w);
        let mut words = vec!["All".to_string()];
        words.extend(self.trades.iter().map(|&t| WORDS[t as usize].0.to_string()));
        words.push("Experiment".into());
        let end = p.tabs(0.0, w - 116.0, &words, self.place());
        // the trade whose tab is up, or the chosen recipe's
        let trade = self.trade().or_else(|| self.one().filter(|_| !self.experiment()).map(|e| e.skill));
        if let Some(t) = trade {
            self.level(p, s, t, [end + 8.0, 0.0, w - end - 8.0, TAB]);
        }
        if self.experiment() {
            self.mixing(p, s);
        } else {
            self.narrow(p, s);
            let left = ((w - GAP) * 0.50).floor();
            self.recipes(&mut p.part([0.0, UNDER, left, h - UNDER]), s);
            self.chosen(&mut p.part([left + GAP, UNDER, w - left - GAP, h - UNDER]), s);
        }
        p.p = over;
        self.choices(p, s);
    }

    /// A trade's level, and its rank as a gauge.
    fn level(&self, p: &mut Pane, s: &Said, t: i32, at: [f32; 4]) {
        let sl = s.slots[t.clamp(0, 5) as usize].0;
        let (level, rank) = (sl[1].min(98), sl[2].min(98));
        let words = format!("{} {level}", if at[2] > 190.0 { format!("{} level", WORDS[t as usize].1) } else { "Level".into() });
        let end = format!("Rank {rank}");
        let (ww, ew) = (p.width(0.54, &words), p.width(0.50, &end));
        let bar = (at[2] - ww - ew - 12.0).min(70.0);
        let x = at[0] + at[2] - 1.0;
        p.right(x, 1.9, 0.50, DIM, &end);
        let into = self.progress[t as usize].filter(|g| g.0 == [sl[1], sl[2]]).map_or(0.0, |g| (g.1[0] as f32 / g.1[1] as f32).clamp(0.0, 1.0));
        if bar > 16.0 {
            gauge(p, [x - ew - 5.0 - bar, 5.6, bar, 5.0], (rank as f32 + into) / RANKS, [0.82, 0.60, 0.20, 1.0]);
        }
        p.right(x - ew - bar.max(0.0) - 10.0, 1.4, 0.54, GOLD, &words);
        p.hit(at, Act::Craft(Do::Trade(t)));
    }

    /// The search, the boxes to tick and the lists to choose from.
    fn narrow(&mut self, p: &mut Pane, s: &Said) {
        let w = p.w;
        let y = TAB + 6.0;
        let was = self.field.text.clone();
        let left = ((w - GAP) * 0.50).floor();
        p.field(&mut self.field, [0.0, y, left, LINE], "Search your recipes", s.now);
        if was != self.field.text {
            self.top = 0;
        }
        // the ticks, spread over the other half
        let words = ONLY.map(|o| p.width(0.52, o) + 12.5);
        let apart = ((w - left - GAP - words.iter().sum::<f32>()) / 3.0).min(16.0);
        let mut x = left + GAP;
        for (i, o) in ONLY.into_iter().enumerate() {
            let at = [x, y, words[i], LINE];
            let on = p.on(at);
            p.tick(x, y + 3.2, 8.4, self.only[i], on);
            p.text(x + 12.0, y + 1.6, 0.52, if self.only[i] { GOLD } else if on { WHITE } else { DIM }, o);
            p.hit(at, Act::Craft(Do::Only(i)));
            x += words[i] + apart;
        }
        let y = y + LINE + 4.0;
        const APART: f32 = 4.0;
        let cw = (w - 4.0 * APART) / 5.0;
        for (i, k) in PICKS.into_iter().enumerate() {
            let at = [i as f32 * (cw + APART), y, cw, LINE];
            self.under[k as usize] = at;
            let id = self.picked[k as usize];
            let off = if k == Pick::Sort { 0 } else { ANY };
            let clear = (k != Pick::Sort).then_some(Act::Craft(Do::Choose(k, ANY)));
            p.choose(at, &self.word(k, id), id != off, self.open == Some(k), Act::Craft(Do::Open(k)), clear);
        }
    }

    fn word(&self, k: Pick, id: i32) -> String {
        let i = id.max(0) as usize;
        match (k, id) {
            (Pick::Material, ANY) => "Any material".into(),
            (Pick::Makes, ANY) => "Any item".into(),
            (Pick::Rarity, ANY) => "Any rarity".into(),
            (Pick::Level, ANY) => "Any level".into(),
            (Pick::Material, _) => self.materials.get(i).cloned().unwrap_or_default(),
            (Pick::Makes, _) => MAKES[i].0.into(),
            (Pick::Rarity, _) => RARITY[i].0.into(),
            (Pick::Level, _) => format!("Level {id}"),
            (Pick::Sort, _) => SORTS[i].into(),
        }
    }

    /// The list that is down, over all the rest: how many recipes there would be with each.
    fn choices(&self, p: &mut Pane, s: &Said) {
        let Some(k) = self.open else { return };
        let ids: Vec<i32> = match k {
            Pick::Material => (ANY..self.materials.len() as i32).collect(),
            Pick::Makes => (ANY..MAKES.len() as i32).collect(),
            Pick::Rarity => (ANY..RARITY.len() as i32).collect(),
            Pick::Level => (ANY..=self.all.iter().map(|e| e.level).max().unwrap_or(0)).filter(|&l| l != 0).collect(),
            Pick::Sort => (0..SORTS.len() as i32).collect(),
        };
        let all: Vec<Choice> = ids
            .into_iter()
            .filter_map(|id| {
                let n = self.all.iter().filter(|e| self.keeps(e, s.slots, Some((k, id)))).count();
                // what none of the trade's recipes are is not worth saying
                if matches!(k, Pick::Makes | Pick::Level) && n == 0 && id != ANY && id != self.picked[k as usize] {
                    return None;
                }
                Some(Choice {
                    word: self.word(k, id),
                    note: String::new(),
                    tag: if k == Pick::Sort { String::new() } else { n.to_string() },
                    ink: (k == Pick::Rarity && id != ANY).then(|| RARITY[id as usize].1),
                    none: k != Pick::Sort && n == 0,
                    chosen: self.picked[k as usize] == id,
                    act: Act::Craft(Do::Choose(k, id)),
                })
            })
            .collect();
        p.choices(self.under[k as usize], &all, None);
    }

    /// The recipes, a row each: its picture, its name in its rarity's colour, its level and
    /// material, and how many can be made.
    fn recipes(&mut self, p: &mut Pane, s: &Said) {
        const FOOT: f32 = 14.0;
        let well = [0.0, 0.0, p.w, p.h - FOOT];
        p.well(well);
        let (y0, room) = (1.6, well[3] - 3.2);
        let rows = (room / ROW).floor().max(1.0) as i32;
        let n = self.shown.len() as i32;
        (self.rows, self.most) = (rows, (n - rows).max(0));
        self.top = self.top.clamp(0, self.most);
        let w = p.w - 3.0 - if self.most > 0 { 6.0 } else { 0.0 };
        for r in 0..rows {
            let Some(e) = self.shown.get((self.top + r) as usize).map(|&i| &self.all[i]) else { break };
            let at = [1.5, y0 + r as f32 * ROW, w, ROW];
            let [x, y, ..] = at;
            let chosen = self.chosen == Some(e.id);
            let on = p.row(at, (self.top + r) as usize, chosen);
            p.hit(at, Act::Craft(Do::One(e.id)));
            let level = s.slots[e.skill.clamp(0, 5) as usize].0[1] as i32;
            let hard = e.level > level;
            let held = s.held == Some(e.id);
            picture(p, e.icon, [x + 4.0, y + 2.8, 42.0, ROW - 5.6], if held { 0.35 } else if e.can == Some(0) || hard { 0.62 } else { 1.0 });
            // its star at the end, and what can be made before it
            let liked = self.liked.contains(&e.id);
            let st = [x + w - 15.0, y, 15.0, ROW];
            if liked || on {
                let lit = p.on(st);
                star(p, [st[0] + 7.0, y + ROW / 2.0], if lit { 5.0 } else { 4.4 }, if liked { GOLD } else if lit { [0.93, 0.76, 0.42, 1.0] } else { [0.42, 0.40, 0.36, 1.0] });
            }
            p.hit(st, Act::Craft(Do::Star(e.id)));
            let (tag, ink, scale) = match e.can {
                _ if hard => (format!("Needs level {}", e.level), BAD, 0.48),
                None => ("...".into(), MUTED, 0.50),
                Some(0) => (format!("{} missing", e.short.max(1)), MUTED, 0.48),
                Some(n) => (format!("x{}", n.min(999)), GOOD, 0.58),
            };
            let end = st[0] - 2.0;
            p.right(end, y + ROW / 2.0 - 11.4 * scale, scale, ink, &tag);
            let room = end - p.width(scale, &tag) - 6.0 - (x + 51.0);
            let name = p.fit(0.58, &e.name, room);
            p.text(x + 51.0, y + 0.8, 0.58, if chosen && e.rarity == 0 || on && e.rarity == 0 { GOLD } else { RARITY[e.rarity as usize].1 }, &name);
            let mut sub = format!("Level {}", e.level);
            if !e.of.is_empty() {
                sub.push_str(&format!("   {}", e.of));
            }
            let sub = p.fit(0.46, &sub, room);
            p.text(x + 51.0, y + 12.6, 0.46, DIM, &sub);
            if teaches(e.level, level) == 0 && !hard {
                let sw = p.width(0.46, &sub) + 9.0;
                if sw + 20.0 < room {
                    p.text(x + 51.0 + sw, y + 12.6, 0.46, MUTED, "No XP");
                }
            }
        }
        p.scroll(p.w - 5.5, y0, room, rows, n, self.top);
        let waiting = TRADES.iter().filter(|t| self.trade().is_none_or(|o| o == **t)).any(|&t| self.books[t as usize].is_none() && self.trades.contains(&t));
        if n == 0 {
            p.empty(well, match (waiting, self.narrowed()) {
                (true, _) => "Opening your recipe book...",
                (_, true) => "No recipe fits. Reset the filters to see all of them.",
                _ if self.trade().is_some() => "No recipes here yet. Learn them from trainers and recipe scrolls, or find them in Experiment.",
                _ => "You know no recipes yet. Learn them from trainers and recipe scrolls, or find them in Experiment.",
            });
        }
        // under it: how many, what is still being read, and all of it again
        let y = p.h - 11.6;
        let of = self.all.iter().filter(|e| self.trade().is_none_or(|t| t == e.skill)).count();
        let read = self.all.iter().filter(|e| self.known.contains_key(&e.id) || self.none.contains(&e.id)).count();
        let count = match (n as usize, of) {
            (1, 1) => "1 recipe".to_string(),
            (a, b) if a == b => format!("{b} recipes"),
            (a, b) => format!("{a} of {b} recipes"),
        };
        if of > 0 || !waiting {
            p.text(1.0, y, 0.50, DIM, &count);
        }
        if self.narrowed() {
            let word = "Reset filters";
            let ww = p.width(0.50, word);
            let at = [p.w - ww - 2.0, y, ww + 2.0, 12.0];
            let on = p.on(at);
            p.right(p.w - 1.0, y, 0.50, if on { WHITE } else { GOLD }, word);
            p.hit(at, Act::Craft(Do::Reset));
        } else if read < self.all.len() {
            p.right(p.w - 1.0, y, 0.50, MUTED, &format!("Checking materials {read}/{}", self.all.len()));
        }
    }

    /// The one chosen: what it is, what it takes and gives, and the making of it.
    fn chosen(&mut self, p: &mut Pane, s: &Said) {
        let well = [0.0, 0.0, p.w, p.h - ACTS];
        p.well(well);
        let Some(e) = self.one().cloned() else {
            return p.empty(well, "Choose a recipe to see what it takes.");
        };
        let known = self.known.get(&e.id).cloned();
        let d = known.as_ref().map(|k| &k.detail);
        let level = s.slots[e.skill.clamp(0, 5) as usize].0[1] as i32;
        // ---- its head
        let hole = [5.0, 5.0, 54.0, 26.0];
        let lit = p.on([0.0, 0.0, p.w - 18.0, 36.0]);
        p.slot(hole, lit);
        p.item(e.icon, [hole[0] + 2.6, hole[1] + 3.8, 48.8, 18.8], 1.0);
        let room = p.w - 66.0 - 18.0;
        let scale = if p.bold_width(0.62, &e.name) <= room { 0.62 } else { 0.52 };
        let name = p.fit_bold(scale, &e.name, room);
        p.bold(64.0, 4.2 + (0.62 - scale) * 11.0, scale, if e.rarity == 0 { GOLD } else { RARITY[e.rarity as usize].1 }, &name);
        let mut what: Vec<String> = Vec::new();
        what.extend(e.makes.filter(|m| m + 1 < MAKES.len()).map(|m| MAKES[m].0.to_string()));
        what.extend(d.filter(|d| d.level > 0).map(|d| format!("Level {}", d.level)));
        what.push(RARITY[e.rarity as usize].0.into());
        let what = p.fit(0.50, &what.join("   "), room);
        p.text(64.0, 19.4, 0.50, DIM, &what);
        p.hit([0.0, 0.0, p.w - 18.0, 36.0], Act::Craft(Do::Made));
        let liked = self.liked.contains(&e.id);
        let st = [p.w - 18.0, 2.0, 17.0, 17.0];
        let on = p.on(st);
        star(p, [st[0] + 8.0, st[1] + 8.6], if on { 6.0 } else { 5.4 }, if liked { GOLD } else if on { [0.93, 0.76, 0.42, 1.0] } else { [0.42, 0.40, 0.36, 1.0] });
        p.hit(st, Act::Craft(Do::Star(e.id)));
        // ---- all there is to say of it, as much as there is room for
        let mut bits = Vec::new();
        let all = d.map(needs).unwrap_or_default();
        bits.push(Bit::Head("You need"));
        bits.extend((0..all.len()).map(Bit::Need));
        bits.push(Bit::Tool);
        if d.is_none() {
            bits.push(Bit::Words(if self.none.contains(&e.id) { "The server doesn't say what it takes." } else { "Looking up what it takes..." }.into()));
        }
        if let Some(d) = d {
            let gives: Vec<String> = d.stats.iter().filter(|x| x.1 != 0).map(|x| format!("{}\t{}", (s.stat)(x.0), x.1)).collect();
            if !gives.is_empty() {
                bits.extend([Bit::Gap, Bit::Head("Stats")]);
                bits.extend(gives.chunks(2).map(|c| Bit::Gives(c[0].clone(), c.get(1).cloned())));
            }
            let desc = plain(&d.desc);
            if !desc.is_empty() {
                bits.push(Bit::Gap);
                bits.extend(p.wrap(0.50, &desc, p.w - 20.0).into_iter().filter(|l| !l.trim().is_empty()).map(Bit::Words));
            }
        }
        bits.extend([Bit::Gap, Bit::Remove]);
        let y0 = 37.0;
        let end = well[3] - 2.0;
        let mut left = end - y0;
        let fit = bits.iter().rev().take_while(|b| { left -= b.high(); left >= 0.0 }).count();
        self.read_most = (bits.len() - fit.min(bits.len())) as i32;
        self.read_top = self.read_top.clamp(0, self.read_most);
        let w = p.w - if self.read_most > 0 { 8.0 } else { 0.0 };
        let mut y = y0;
        for b in bits.iter().skip(self.read_top as usize) {
            if y + b.high() > end + 0.01 {
                break;
            }
            match b {
                Bit::Head(word) => p.section(6.0, y, w - 12.0, word),
                Bit::Need(i) => self.need(p, [6.0, y, w - 12.0, 17.0], *i, &all[*i]),
                Bit::Tool => tool_row(p, s, [6.0, y, w - 12.0, 17.0], e.skill, known.as_ref()),
                Bit::Gives(l, r) => {
                    for (k, g) in [Some(l), r.as_ref()].into_iter().flatten().enumerate() {
                        let x = 8.0 + k as f32 * (w - 14.0) / 2.0;
                        let (word, n) = g.split_once('\t').unwrap_or((g, ""));
                        p.text(x, y - 0.4, 0.52, DIM, word);
                        p.text(x + p.width(0.52, word) + 4.0, y - 0.4, 0.52, if n.starts_with('-') { BAD } else { GOOD }, n);
                    }
                }
                Bit::Words(l) => p.text(8.0, y - 0.2, 0.50, DIM, l),
                Bit::Gap => {}
                Bit::Remove => {
                    let word = "Remove from your recipe book";
                    let at = [6.0, y + 1.0, p.width(0.48, word) + 4.0, 12.0];
                    let on = p.on(at);
                    p.text(8.0, y + 1.4, 0.48, if on { BAD } else { MUTED }, word);
                    p.hit(at, Act::Craft(Do::Remove));
                }
            }
            y += b.high();
        }
        let fits = bits.len() as i32 - self.read_most;
        p.scroll(p.w - 5.5, y0, end - y0, fits, bits.len() as i32, self.read_top);
        self.making(p, s, &e, level, d.map_or(1, |d| i32::from(d.count.max(1))));
    }

    /// One of what it takes: its picture, its name, how many are carried of how many.
    fn need(&self, p: &mut Pane, at: [f32; 4], i: usize, (name, n): &(String, i64)) {
        let [x, y, w, _] = at;
        let on = p.on(at);
        if on {
            p.rect(at, a(BRONZE, 0.25));
        }
        p.hit(at, Act::Craft(Do::Need(i)));
        let have = self.have.get(&low(name)).copied().unwrap_or(0);
        let bank = self.stored.get(&low(name)).copied().unwrap_or(0);
        picture(p, database::picture(name), [x + 1.0, y + 1.0, 34.0, 15.0], if have > 0 { 1.0 } else { 0.55 });
        let count = format!("{}/{n}", crate::extras::shelf::thousands(have));
        let cw = p.width(0.56, &count);
        p.right(x + w - 2.0, y + 2.0, 0.56, if have >= *n { GOOD } else { BAD }, &count);
        let mut end = x + w - 2.0 - cw - 5.0;
        if bank > 0 {
            let s = format!("{} in bank", crate::extras::shelf::thousands(bank));
            p.right(end, y + 3.0, 0.46, [0.60, 0.80, 1.0, 1.0], &s);
            end -= p.width(0.46, &s) + 5.0;
        }
        let name = p.fit(0.55, name, end - x - 39.0);
        p.text(x + 39.0, y + 2.0, 0.55, if on { GOLD } else { WHITE }, &name);
    }

    /// Under it: how the last one went or why it cannot be made, how many, the buttons.
    fn making(&mut self, p: &mut Pane, s: &Said, e: &Entry, level: i32, each: i32) {
        let w = p.w;
        let foot = p.h - FOOT_BUTTON;
        let y = p.h - ACTS + 3.5;
        // clear of the corner that sizes the window
        let wide = w - 6.0;
        if let Some(r) = &self.run {
            let t = r.made as f32 / r.of.max(1) as f32;
            let words = format!("Making {}", r.name);
            let count = format!("{} of {}", r.made, r.of);
            let cw = p.width(0.52, &count);
            let words = p.fit(0.52, &words, w - cw - 8.0);
            p.text(1.0, y, 0.52, GOLD, &words);
            p.right(w - 1.0, y, 0.52, WHITE, &count);
            gauge(p, [1.0, y + 14.4, w - 2.0, 5.4], t, [0.82, 0.60, 0.20, 1.0]);
            p.button([0.0, foot, 62.0, FOOT_BUTTON], "Stop", true, Act::Craft(Do::Stop));
            // how it goes: what it has given, and what was lost
            let mut x = 70.0;
            for (s, ink) in [(format!("+{} XP", crate::extras::shelf::thousands(r.xp)), GOOD), (format!("{} failed", r.failed), BAD)].into_iter().zip([r.xp > 0, r.failed > 0]).filter(|s| s.1).map(|s| s.0) {
                p.text(x, foot + 1.8, 0.54, ink, &s);
                x += p.width(0.54, &s) + 12.0;
            }
            return;
        }
        let no = self.why_not(e.id, s.slots, s.things.inv, s.level);
        let most = self.most_now();
        // ---- the note
        let (words, ink) = match (&no, self.note.0.is_empty()) {
            (_, false) => (self.note.0.clone(), self.note.1.ink()),
            (Some(n), _) => (n.clone(), BAD),
            _ => {
                let xp = match teaches(e.level, level) {
                    2 => "Gives full XP.",
                    1 => "Gives half XP: it's a level below you.",
                    _ => "Too easy to give any XP.",
                };
                let many = if each > 1 { format!(" Makes {each} at a time.") } else { String::new() };
                (format!("You can make {most}.{many} {xp}"), DIM)
            }
        };
        let mut lines = p.wrap(0.52, &words, w - 2.0);
        if lines.len() > 2 {
            lines.truncate(2);
            lines[1] = p.fit(0.52, &format!("{}...", lines[1]), w - 2.0);
        }
        for (i, l) in lines.iter().enumerate() {
            p.text(1.0, y - 0.6 + i as f32 * 12.0, 0.52, ink, l);
        }
        // ---- how many
        self.count = self.count.clamp(1, most.max(1));
        let typing = self.num.active;
        if typing {
            self.num.text.retain(|c| c.is_ascii_digit());
            self.num.text.truncate(3);
            if let Ok(n) = self.num.text.parse::<i32>() {
                self.count = n.clamp(1, most.max(1));
            }
        }
        const STEP: f32 = 15.0;
        const NUM: f32 = 30.0;
        p.stepper([0.0, foot, STEP, FOOT_BUTTON], false, Act::Craft(Do::Step(-1)));
        let mid = [STEP + 2.0, foot, NUM, FOOT_BUTTON];
        let lit = p.on(mid);
        p.hollow(mid, lit, typing);
        let shown = if typing { self.num.text.clone() } else { self.count.to_string() };
        p.middle(mid, 0.58, if typing || lit { WHITE } else { GOLD }, &shown);
        if typing && s.now.rem_euclid(1000) < 560 {
            let tw = p.width(0.58, &shown);
            p.rect([mid[0] + (NUM + tw) / 2.0 + 0.8, foot + 3.0, 0.9, FOOT_BUTTON - 6.0], GOLD);
        }
        p.hit(mid, Act::Craft(Do::Count));
        p.stepper([STEP + NUM + 4.0, foot, STEP, FOOT_BUTTON], true, Act::Craft(Do::Step(1)));
        // ---- and the making
        let x = 2.0 * STEP + NUM + 10.0;
        let one = ((wide - x - 4.0) * 0.42).floor();
        let (b, all) = ([x, foot, one, FOOT_BUTTON], [x + one + 4.0, foot, wide - x - one - 4.0, FOOT_BUTTON]);
        let word = if self.count > 1 { format!("Make {}", self.count) } else { "Make".to_string() };
        if no.is_none() {
            p.button(b, &word, true, Act::Craft(Do::Make));
        } else {
            p.idle(b, &word);
        }
        if no.is_none() && most > 1 {
            p.button(all, &format!("Make All ({most})"), false, Act::Craft(Do::MakeAll));
        } else {
            p.idle(all, "Make All");
        }
    }

    // ---- the experiment ---------------------------------------------------------

    fn mixing(&mut self, p: &mut Pane, s: &Said) {
        let (w, h) = (p.w, p.h);
        let y = TAB + 6.0;
        let left = ((w - GAP) * 0.50).floor();
        {
            let mut p = p.part([0.0, y, left, h - y]);
            p.field(&mut self.field, [0.0, 0.0, left, LINE], "Search your materials", s.now);
            let well = [0.0, LINE + 4.0, left, p.h - LINE - 4.0];
            p.well(well);
            let list = self.components(s.things.inv);
            const CELL: [f32; 2] = [47.0, 23.5];
            const APART: f32 = 2.5;
            let room = [well[2] - 12.0, well[3] - 6.0];
            let cols = (((room[0] + APART) / (CELL[0] + APART)) as i32).max(1);
            let cw = (room[0] - APART * (cols - 1) as f32) / cols as f32;
            let rows = (((room[1] + APART) / (CELL[1] + APART)) as i32).max(1);
            let all = (list.len() as i32 + cols - 1) / cols;
            self.most = (all - rows).max(0);
            self.top = self.top.clamp(0, self.most);
            for (k, &i) in list.iter().enumerate().skip((self.top * cols) as usize).take((rows * cols) as usize) {
                let k = k as i32 - self.top * cols;
                let it = &s.things.inv.items[i];
                let at = [3.0 + (k % cols) as f32 * (cw + APART), well[1] + 3.0 + (k / cols) as f32 * (CELL[1] + APART), cw, CELL[1]];
                let on = p.on(at);
                p.slot(at, on);
                // what is in the experiment is no more in the bags
                let used = self.parts.iter().filter(|o| o.id == it.item.id).count() as i64;
                let left = NetItem { quantity: it.quantity - used, ..it.clone() };
                if left.quantity > 0 {
                    thing(&mut p, at, &left, s.things);
                } else {
                    p.item(crate::inventory::item_icon(it, s.things.flags), [at[0] + 2.5, at[1] + 2.5, at[2] - 5.0, at[3] - 5.0], 0.22);
                }
                p.hit(at, Act::Craft(Do::Put(it.inv_index)));
            }
            p.scroll(left - 5.5, well[1] + 2.0, well[3] - 4.0, rows, all, self.top);
            if list.is_empty() {
                p.empty(well, if self.field.on() { "Nothing by that name" } else { "You carry nothing that can go in an experiment: ores, gems, molds, cloth and the like." });
            }
        }
        let mut p = p.part([left + GAP, y, w - left - GAP, h - y]);
        let p = &mut p;
        let w = p.w;
        p.section(0.0, 0.0, w, "Put up to four things together");
        // ---- the four
        const TALL: f32 = 30.0;
        let cw = (w - 3.0 * 4.0) / 4.0;
        for i in 0..MOST {
            let at = [i as f32 * (cw + 4.0), 17.0, cw, TALL];
            let on = p.on(at);
            p.slot(at, on && i < self.parts.len());
            match self.parts.get(i) {
                Some(part) => {
                    let iw = (cw - 6.0).min((TALL - 7.0) * 114.0 / 44.0);
                    let ih = iw * 44.0 / 114.0;
                    p.item(part.icon, [at[0] + (cw - iw) / 2.0, at[1] + (TALL - ih) / 2.0, iw, ih], 1.0);
                    for (k, l) in p.wrap(0.44, &part.name, cw).iter().take(2).enumerate() {
                        let l = p.fit(0.44, l, cw);
                        p.center(at[0] + cw / 2.0, at[1] + TALL + 1.0 + k as f32 * 10.0, 0.44, DIM, &l);
                    }
                    p.hit(at, Act::Craft(Do::Out(i)));
                }
                None => p.middle(at, 0.56, [0.36, 0.34, 0.30, 1.0], &(i + 1).to_string()),
            }
        }
        // ---- what is known of them, or what came of the last
        let y = 17.0 + TALL + 24.0;
        let names: Vec<String> = self.parts.iter().map(|p| p.name.clone()).collect();
        let (words, ink) = if !self.note.0.is_empty() {
            (self.note.0.clone(), self.note.1.ink())
        } else if let Some(e) = self.same() {
            (format!("You know this one: it makes {}.", e.name), GOOD)
        } else if !names.is_empty() && self.barren.contains(&mixture(&names)) {
            ("You tried this before, and it makes nothing.".into(), BAD)
        } else if names.is_empty() {
            ("Click something on the left, or drag it here. Wear the trade's tool. If you find a new recipe, you can keep it.".into(), DIM)
        } else {
            ("You haven't tried this yet.".into(), WHITE)
        };
        for (i, l) in p.wrap(0.52, &words, w - 2.0).iter().take(3).enumerate() {
            p.text(1.0, y + i as f32 * 12.0, 0.52, ink, l);
        }
        // ---- the buttons, and what was tried under them
        let by = y + 39.0;
        let busy = self.asked == Some(Asked::Mix) || self.deeds.contains(&Deed::Mix);
        let third = (w - 8.0) / 3.0;
        let at = |i: usize| [i as f32 * (third + 4.0), by, third, FOOT_BUTTON];
        if self.parts.is_empty() || busy {
            p.idle(at(0), "Combine");
        } else {
            p.button(at(0), "Combine", true, Act::Craft(Do::Mix));
        }
        if self.last.is_empty() || busy {
            p.idle(at(1), "Same Again");
        } else {
            p.button(at(1), "Same Again", false, Act::Craft(Do::Again));
        }
        if self.parts.is_empty() {
            p.idle(at(2), "Clear");
        } else {
            p.button(at(2), "Clear", false, Act::Craft(Do::Empty));
        }
        let y = by + FOOT_BUTTON + 6.0;
        if p.h - y < 40.0 {
            return;
        }
        p.section(0.0, y, w, "What you tried");
        let well = [0.0, y + 15.0, w, p.h - y - 15.0];
        p.well(well);
        if self.tried.is_empty() {
            return p.middle(well, 0.52, MUTED, "Nothing yet");
        }
        const LINE2: f32 = 23.0;
        let fit = ((well[3] - 3.0) / LINE2).floor() as usize;
        for (k, t) in self.tried.iter().take(fit.max(1)).enumerate() {
            let y = well[1] + 1.5 + k as f32 * LINE2;
            p.row([1.5, y, w - 3.0, LINE2], k, false);
            let came = p.fit(0.54, &t.came, w - 12.0);
            p.text(6.0, y + 0.2, 0.54, t.tone.ink(), &came);
            let what = p.fit(0.46, &t.what.join(" + "), w - 12.0);
            p.text(6.0, y + 11.8, 0.46, DIM, &what);
        }
    }
}

/// The trade's tool: worn, and how much of it is left; in the bags, to put on; or none.
fn tool_row(p: &mut Pane, s: &Said, at: [f32; 4], skill: i32, known: Option<&Known>) {
    let [x, y, w, _] = at;
    let inv = s.things.inv;
    let is = tool(inv, skill, s.level, known);
    let worn = inv.items.iter().find(|i| i.inv_index == worn_tool(inv, skill) && i.equip_slot != -1);
    let it = match is {
        ToolIs::Carried(id) => inv.items.iter().find(|i| i.inv_index == id),
        _ => worn,
    };
    let on = p.on(at);
    if on {
        p.rect(at, a(BRONZE, 0.25));
    }
    let icon = it.map_or_else(|| HAMMER, |i| crate::inventory::item_icon(i, s.things.flags));
    picture(p, icon, [x + 1.0, y + 1.0, 34.0, 15.0], if it.is_some() { 1.0 } else { 0.35 });
    p.hit(at, Act::Craft(Do::Tool));
    let end = match is {
        ToolIs::Carried(_) => {
            let b = [x + w - 36.0, y + 1.6, 34.0, 13.6];
            block(p, b, true, p.on(b), false);
            p.middle(b, 0.48, WHITE, "Equip");
            b[0] - 4.0
        }
        _ => {
            let (word, ink) = match is {
                ToolIs::Fine(t) if t < 0.25 => (format!("{}% left", (t * 100.0).ceil()), BAD),
                ToolIs::Fine(t) => (format!("{}% left", (t * 100.0).ceil()), GOOD),
                ToolIs::Weak => ("Too weak".into(), BAD),
                ToolIs::Broken => ("Broken".into(), BAD),
                _ => ("Missing".into(), BAD),
            };
            p.right(x + w - 2.0, y + 2.4, 0.52, ink, &word);
            x + w - 2.0 - p.width(0.52, &word) - 5.0
        }
    };
    let name = it.map_or_else(|| format!("{} tool", WORDS[skill.clamp(0, 5) as usize].1), |i| i.item.name.clone());
    let name = p.fit(0.55, &name, end - x - 39.0);
    p.text(x + 39.0, y + 2.0, 0.55, if on { GOLD } else { WHITE }, &name);
}

/// A trade's name in full.
pub fn trade_name(skill: i32) -> &'static str {
    WORDS[skill.clamp(0, 5) as usize].1
}

impl Run {
    /// It is over: what it came to, and why where it stopped short.
    pub fn over(&self, why: &str) -> (String, Tone) {
        let tone = if self.made == 0 { Tone::Bad } else if self.made < self.of { Tone::Plain } else { Tone::Good };
        (if why.is_empty() { self.said() } else { format!("{} {why}", self.said()) }, tone)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    pub fn recipe(id: i32, skill: u8, level: u8, comp: u8, rarity: u8, name: &str) -> Recipe {
        Recipe { id, order: id, skill, level, comp, difficulty: rarity, name: w(name), ..Default::default() }
    }

    pub fn detail(name: &str, level: u8, parts: &[(&str, u16)], stats: &[(i32, i32)]) -> Detail {
        Detail { name: w(name), level, count: 1, ingredients: parts.iter().map(|p| (w(p.0), p.1)).collect(), tools: vec![(w("Armor Crafting tool, tier 1"), 1)], stats: stats.to_vec(), ..Default::default() }
    }

    fn carried(name: &str, n: i64, k: u32) -> NetItem {
        NetItem { quantity: n, inv_index: k, equip_slot: -1, quick_slot: -1, item: net::dump::Item { id: i64::from(k), name: name.into(), p54: 1, wear_slot: -1, ..Default::default() }, ..Default::default() }
    }

    const SLOTS: [CraftSlot; 6] = [CraftSlot([99, 1, 0, 98]), CraftSlot([99, 5, 3, 98]), CraftSlot([99, 1, 0, 98]), CraftSlot([99, 2, 0, 98]), CraftSlot([99, 99, 99, 98]), CraftSlot([99, 99, 99, 98])];

    fn bench(inv: &ItemList) -> Craft {
        let mut c = Craft { picked: [ANY, ANY, ANY, ANY, 0], count: 1, ..Default::default() };
        c.books[1] = Some(vec![recipe(1, 1, 5, 4, 0, "steel helm"), recipe(2, 1, 4, 3, 1, "lazulite brass helm"), recipe(3, 1, 1, 0, 0, "crude iron helm")]);
        c.books[3] = Some(vec![recipe(4, 3, 3, 2, 2, "bronze ruby ring")]);
        c.known.insert(1, Known { detail: detail("steel helm", 23, &[("Steel Ore", 2), ("Plate Helm Mold", 1)], &[]), tool: 0 });
        c.known.insert(2, Known { detail: detail("lazulite brass helm", 18, &[("Brass Ore", 1), ("Plate Helm Mold", 1), ("Lazulite", 1)], &[]), tool: 0 });
        look(&mut c, inv);
        c
    }

    fn look(c: &mut Craft, inv: &ItemList) {
        let none = ItemList::default();
        c.touch();
        c.look(&Look { inv, bank: &none, slots: &SLOTS, class: 0, race: 0, level: 30, material: &|_, n| ["Crude Iron", "Iron", "Bronze", "Brass", "Steel"][n as usize].to_string() });
        c.list(&SLOTS);
    }

    fn ids(c: &Craft) -> Vec<i32> {
        c.shown.iter().map(|&i| c.all[i].id).collect()
    }

    /// How many can be made is the part there is least of; what is worn is not a part, and a
    /// part named twice is one that is needed twice.
    #[test]
    fn what_can_be_made_of_what_is_carried() {
        let inv = ItemList { items: vec![carried("steel ore", 7, 1), carried("Plate Helm Mold", 9, 2)], ..Default::default() };
        let c = bench(&inv);
        let of = |id: i32| c.all.iter().find(|e| e.id == id).unwrap();
        assert_eq!((of(1).can, of(1).short), (Some(3), 0));
        assert_eq!((of(2).can, of(2).short), (Some(0), 2));
        assert_eq!(of(3).can, None, "not known yet what it takes");
        let twice = detail("x", 1, &[("Gold Bar", 1), ("gold bar", 1), ("Nothing", 0)], &[]);
        assert_eq!(needs(&twice), [("Gold Bar".to_string(), 2)]);
        assert_eq!(can_make(&twice, &HashMap::from([("gold bar".to_string(), 3)])), (1, 0));
        let mut worn = carried("Steel Ore", 9, 3);
        worn.equip_slot = 4;
        let c = bench(&ItemList { items: vec![worn, carried("Plate Helm Mold", 1, 2)], ..Default::default() });
        assert_eq!(c.all.iter().find(|e| e.id == 1).unwrap().can, Some(0));
    }

    /// Each filter leaves what it says, and they go together.
    #[test]
    fn the_filters_leave_what_fits() {
        let inv = ItemList { items: vec![carried("Steel Ore", 2, 1), carried("Plate Helm Mold", 1, 2)], ..Default::default() };
        let mut c = bench(&inv);
        assert_eq!(ids(&c), [1, 2, 3, 4], "the highest first, and last what is over the trade's level");
        let after = |c: &mut Craft, f: &dyn Fn(&mut Craft)| {
            c.reset();
            c.picked[Pick::Sort as usize] = 0;
            c.go(0);
            f(c);
            c.list(&SLOTS);
            ids(c)
        };
        assert_eq!(after(&mut c, &|c| c.only[CAN] = true), [1]);
        assert_eq!(after(&mut c, &|c| c.only[TEACHES] = true), [1, 2], "a level above gives none, nor do the easy ones");
        assert_eq!(after(&mut c, &|c| { c.liked.insert(4); c.only[LIKED] = true; }), [4]);
        assert_eq!(after(&mut c, &|c| c.show(1)), [1, 2, 3]);
        assert_eq!(after(&mut c, &|c| c.show(3)), [4]);
        assert_eq!(after(&mut c, &|c| c.pick(Pick::Rarity, 1)), [2]);
        assert_eq!(after(&mut c, &|c| c.pick(Pick::Level, 3)), [4]);
        assert_eq!(after(&mut c, &|c| c.pick(Pick::Sort, 1))[0], 1);
        assert_eq!(after(&mut c, &|c| c.pick(Pick::Sort, 2)), [1, 2, 4, 3]);
        assert_eq!(after(&mut c, &|c| c.pick(Pick::Sort, 3)), [3, 4, 2, 1]);
        assert_eq!(after(&mut c, &|c| c.field.text = "brass helm".into()), [2]);
        assert_eq!(after(&mut c, &|c| c.field.text = "bronze".into()), [4], "its material too");
        after(&mut c, &|_| {});
        let bronze = c.materials.iter().position(|m| m == "Bronze").unwrap() as i32;
        c.pick(Pick::Material, bronze);
        c.list(&SLOTS);
        assert_eq!(ids(&c), [4]);
        c.reset();
        c.list(&SLOTS);
        assert!(ids(&c).len() == 4 && !c.narrowed());
    }

    /// The one chosen is asked about first and again with another tool, then what is in
    /// sight, then the rest; one the server says nothing of is let be.
    #[test]
    fn what_is_asked_about_first() {
        let mut c = bench(&ItemList::default());
        c.rows = 2;
        c.choose(3);
        assert_eq!(c.wants(&|_| 0), Some(3));
        c.choose(1);
        assert_eq!(c.wants(&|_| 7), Some(1), "another tool is worn now");
        assert_eq!(c.wants(&|_| 0), Some(3), "the two in sight are known");
        c.none.extend([4, 3]);
        assert_eq!(c.wants(&|_| 0), None);
    }

    /// A tool worn, broken, too weak, or in the bags: the best that can be held.
    #[test]
    fn the_tool_is_found() {
        let t = |k: u32, level: i64, worn: bool, hp: i64| NetItem { inv_index: k, equip_slot: if worn { 19 } else { -1 }, cur_hp: hp, item: net::dump::Item { wear_slot: 23, level_req: level, max_hp: 100, ..Default::default() }, ..Default::default() };
        let inv = |v: Vec<NetItem>| ItemList { items: v, ..Default::default() };
        assert_eq!(tool(&inv(vec![]), 1, 30, None), ToolIs::None);
        assert_eq!(tool(&inv(vec![t(1, 1, false, 50), t(2, 26, false, 50), t(3, 46, false, 50)]), 1, 30, None), ToolIs::Carried(2));
        assert_eq!(tool(&inv(vec![t(1, 1, true, 50)]), 1, 30, None), ToolIs::Fine(0.5));
        assert_eq!(tool(&inv(vec![t(1, 1, true, 50)]), 3, 30, None), ToolIs::None, "another trade's");
        assert_eq!(tool(&inv(vec![t(1, 1, true, 0)]), 1, 30, None), ToolIs::Broken);
        let mut k = Known { detail: detail("x", 1, &[], &[]), tool: 1 };
        k.detail.tools[0].1 = 0;
        assert_eq!(tool(&inv(vec![t(1, 1, true, 50)]), 1, 30, Some(&k)), ToolIs::Weak);
        assert_eq!(tool(&inv(vec![t(9, 1, true, 50)]), 1, 30, Some(&k)), ToolIs::Fine(0.5), "said of the one before");
    }

    /// The experiment holds four, no more of a thing than is carried, and nothing that is no
    /// part; it knows a recipe by its parts in any order.
    #[test]
    fn the_experiment_holds_what_it_may() {
        let inv = ItemList { items: vec![carried("Steel Ore", 2, 1), carried("Plate Helm Mold", 1, 2), carried("Lazulite", 5, 3)], ..Default::default() };
        let mut c = bench(&inv);
        assert!(c.put(&inv.items[0], 0) && c.put(&inv.items[1], 0) && c.put(&inv.items[0], 0));
        assert!(!c.put(&inv.items[0], 0), "there are two of it");
        assert_eq!(c.same().map(|e| e.id), Some(1));
        assert!(c.put(&inv.items[2], 0) && c.same().is_none());
        assert!(!c.put(&inv.items[2], 0) && c.parts.len() == 4);
        let mut plain = carried("Bread", 3, 4);
        plain.item.p54 = 0;
        c.parts.clear();
        assert!(!c.put(&plain, 0) && c.note.1 == Tone::Bad);
        c.last = vec![Part { id: 1, ..Default::default() }, Part { id: 1, ..Default::default() }, Part { id: 2, ..Default::default() }, Part { id: 2, ..Default::default() }];
        c.again(&inv);
        assert_eq!(c.parts.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 1, 2]);
        assert_eq!(mixture(&["B".into(), "a ".into()]), "a|b");
    }

    /// What a made thing is goes by the last word of its name that says so.
    #[test]
    fn a_made_thing_is_what_it_is_called() {
        for (name, wear) in [("heartsblood steel breastplate", 5), ("steel tower shield", 13), ("bronze ruby ring", 8), ("steel jade earring", 3), ("fiery steel long sword", 12), ("Hemp Robe", 2), ("Hide Boots", 11)] {
            assert_eq!(called(name).map(|c| c.0), Some(wear), "{name}");
            assert!(MAKES.iter().any(|m| m.1.contains(&wear)));
        }
        assert_eq!(called("glass trinket"), None);
        assert_eq!((PICKS.len(), SORTS[OWN as usize]), (5, "Book order"));
    }

    /// The server's line of how far a trade is, and no other.
    #[test]
    fn how_far_a_trade_is() {
        assert_eq!(progress("Jewel Crafting level 3 rank 4: 120 of 300 XP to rank 5."), Some((3, [3, 4], [120, 300])));
        assert_eq!(progress("Tailoring level 1 rank 9: 40 of 100 XP to level 2."), Some((2, [1, 9], [40, 100])));
        for no in ["Your Jewel Crafting is now level 3!", "Vaelstor level 3 rank 4: 1 of 2 XP to rank 5.", "Tailoring level up: soon"] {
            assert_eq!(progress(no), None, "{no}");
        }
    }

    /// What is kept is the character's own.
    #[test]
    fn favorites_are_the_characters() {
        crate::settings::testing::reset(false);
        let mut c = Craft::default();
        c.character(1, "Ann");
        c.star(7);
        c.barren.insert("a|b".into());
        c.keep();
        c.character(2, "Bob");
        assert!(c.liked.is_empty() && c.barren.is_empty());
        c.star(9);
        c.character(1, "Ann");
        assert!(c.liked.contains(&7) && c.barren.contains("a|b") && !c.liked.contains(&9));
        c.star(7);
        c.character(2, "Bob");
        c.character(1, "Ann");
        assert!(c.liked.is_empty() && c.barren.len() == 1);
    }

    #[test]
    fn what_a_run_came_to() {
        let r = Run { name: "steel helm".into(), of: 20, made: 18, failed: 2, xp: 1450, ..Default::default() };
        assert_eq!(r.over("You ran out of materials."), ("Made 18 of 20. 2 failed. +1,450 XP. You ran out of materials.".into(), Tone::Plain));
        assert_eq!(Run { name: "steel helm".into(), of: 1, made: 1, ..Default::default() }.over(""), ("Made steel helm.".into(), Tone::Good));
    }
}

//! Pop-up Windows (the PC interface's, Options > HUD > Look & Alerts): the bags,
//! the character, the abilities, the quests and the lists a key opens, each a
//! window over the game instead of a page in place of it. Several may be up; the
//! player walks, fights and casts with them there, and only a line being typed in
//! takes the keyboard. A window goes by its title, is sized by its corner, and is
//! kept where it is put (`floats.opt`).
//!
//! Here is what each has in common: which are up and in what order, where they
//! are, the pointer's way to them, their frame. Each is drawn in its own module
//! through a `pane`, whose pieces they are all made of; `play` is `Play`'s half.
//!
//! Nothing here asks a server for anything new: an item used, moved or destroyed,
//! an ability put on a bar, a quest dropped go out as the full pages send them.

pub mod auction;
pub mod bags;
pub mod book;
pub mod chart;
pub mod chess;
pub mod chatopts;
pub mod count;
pub mod craft;
pub mod doll;
pub mod escape;
pub mod drops;
pub mod find;
pub mod group;
pub mod grouper;
pub mod kinds;
pub mod guilds;
pub mod loot;
pub mod mastery;
pub mod pane;
pub mod portrait;
pub mod prepare;
pub mod quick;
pub mod quests;
pub mod roster;
pub mod settings;
pub mod shop;
pub mod sift;
pub mod standings;
pub mod swap;
pub mod training;
pub mod vault;
pub mod worth;
pub mod xp;

use std::collections::BTreeMap;

/// A window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Win {
    Bags,
    Character,
    Abilities,
    Quests,
    Friends,
    Ignore,
    Guild,
    Who,
    Group,
    Factions,
    Mastery,
    Auction,
    Merchant,
    Bank,
    Trade,
    Options,
    Training,
    Loot,
    Find,
    Drops,
    Map,
    Xp,
    Guilds,
    /// the Group Finder
    Finder,
    /// the quick chat
    Quick,
    /// the chat's options, its cog's
    Chat,
    /// a chess table's board
    Chess,
    /// the recipe books and the experiment
    Craft,
}

pub const WINS: [Win; 28] = [Win::Bags, Win::Character, Win::Abilities, Win::Quests, Win::Friends, Win::Ignore, Win::Guild, Win::Who, Win::Group, Win::Factions, Win::Mastery, Win::Auction, Win::Merchant, Win::Bank, Win::Trade, Win::Options, Win::Training, Win::Loot, Win::Find, Win::Drops, Win::Map, Win::Xp, Win::Guilds, Win::Finder, Win::Quick, Win::Chat, Win::Chess, Win::Craft];

impl Win {
    fn key(self) -> &'static str {
        match self {
            Win::Bags => "bags",
            Win::Character => "character",
            Win::Abilities => "abilities",
            Win::Quests => "quests",
            Win::Friends => "friends",
            Win::Ignore => "ignore",
            Win::Guild => "guild",
            Win::Who => "who",
            Win::Group => "group",
            Win::Factions => "factions",
            Win::Mastery => "mastery",
            Win::Auction => "auction",
            Win::Merchant => "merchant",
            Win::Bank => "bank",
            Win::Trade => "trade",
            Win::Options => "settings",
            Win::Training => "training",
            Win::Loot => "loot",
            Win::Find => "find",
            Win::Drops => "drops",
            Win::Map => "map",
            Win::Xp => "xp",
            Win::Guilds => "guilds",
            Win::Finder => "finder",
            Win::Quick => "quick",
            Win::Chat => "chat",
            Win::Chess => "chess",
            Win::Craft => "craft",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Win::Bags => "Bags",
            Win::Character => "Character",
            Win::Abilities => "Abilities",
            Win::Quests => "Quests",
            Win::Friends => "Friends",
            Win::Ignore => "Ignored",
            Win::Guild => "Guild",
            Win::Who => "Who",
            Win::Group => "Group Search",
            Win::Factions => "Factions",
            Win::Mastery => "Class Mastery",
            Win::Auction => "Auction House",
            Win::Merchant => "Merchant",
            Win::Bank => "Bank",
            Win::Trade => "Trade",
            Win::Options => "Settings",
            Win::Training => "Training",
            Win::Loot => "Loot",
            Win::Find => "Find",
            Win::Drops => "Drops",
            Win::Map => "Map",
            Win::Xp => "Experience",
            Win::Guilds => crate::guildfinder::TITLE,
            Win::Finder => crate::groupfinder::TITLE,
            Win::Quick => "Quick Actions",
            Win::Chat => "Chat Options",
            Win::Chess => "Chess",
            Win::Craft => "Crafting",
        }
    }

    /// The window that is up as a full page in `VIWndGame`'s mode `mode`.
    pub fn of_mode(mode: i32) -> Option<Win> {
        Some(match mode {
            1 => Win::Loot,
            5 => Win::Abilities,
            6 | 37 => Win::Craft,
            10 => Win::Merchant,
            11 => Win::Bank,
            12 => Win::Training,
            34 => Win::Options,
            15 => Win::Trade,
            22 => Win::Quests,
            18 => Win::Friends,
            26 => Win::Ignore,
            21 => Win::Guild,
            35 => Win::Who,
            39 => Win::Auction,
            40 => Win::Mastery,
            41 => Win::Factions,
            42 => Win::Group,
            crate::play::GUILD_LIST => Win::Guilds,
            crate::play::GROUP_FINDER => Win::Finder,
            _ => return None,
        })
    }

    /// The window a letter of `play::SHORTCUTS` brings up.
    pub fn of_letter(letter: char) -> Option<Win> {
        Some(match letter {
            'B' => Win::Bags,
            'C' => Win::Character,
            'I' => Win::Abilities,
            'J' => Win::Quests,
            'O' => Win::Friends,
            'G' => Win::Guild,
            'L' => Win::Who,
            'K' => Win::Group,
            'P' => Win::Auction,
            crate::play::MASTERY => Win::Mastery,
            crate::play::FACTIONS => Win::Factions,
            crate::play::EXPERIENCE => Win::Xp,
            crate::play::CRAFTING => Win::Craft,
            _ => return None,
        })
    }

    /// One that stands beside the bags, and takes what is right-clicked in them.
    pub fn by_bags(self) -> bool {
        matches!(self, Win::Merchant | Win::Bank | Win::Trade)
    }

    /// One of the windows of people.
    pub fn people(self) -> bool {
        matches!(self, Win::Friends | Win::Ignore | Win::Guild | Win::Who)
    }

    /// One with a list of people (`roster`).
    pub fn lists_people(self) -> bool {
        self.people() || self == Win::Group
    }

    /// One that has keys of its own while it is in use: Tab, the arrows, Enter.
    pub fn keys(self) -> bool {
        matches!(self, Win::Group | Win::Factions | Win::Mastery | Win::Auction | Win::Options | Win::Find | Win::Drops | Win::Guilds | Win::Finder | Win::Craft)
    }

    /// What is under its title, in points, until it is sized: its width and its
    /// height; and whether its corner sizes the room it has (more cells, more
    /// rows) or all of it.
    fn natural(self) -> ([f32; 2], bool) {
        match self {
            Win::Bags => ([306.0, 245.0], true),
            Win::Character => ([336.0, 306.0], false),
            Win::Abilities => ([262.0, 264.0], true),
            Win::Quests => ([236.0, 220.0], true),
            Win::Ignore => ([210.0, 200.0], true),
            Win::Friends | Win::Guild | Win::Who => ([318.0, 246.0], true),
            Win::Group => ([444.0, 280.0], true),
            Win::Factions => ([360.0, 262.0], true),
            Win::Mastery => ([410.0, 264.0], true),
            Win::Auction => ([582.0, 276.0], true),
            Win::Merchant => ([316.0, 252.0], true),
            Win::Bank => (vault::room(), true),
            Win::Trade => (swap::ROOM, false),
            Win::Options => ([500.0, 314.0 + settings::TABS], true),
            Win::Training => (training::ROOM, false),
            Win::Loot => ([206.0, 120.0], false),
            Win::Find => ([478.0, 286.0], true),
            Win::Drops => ([292.0, 330.0], true),
            Win::Map => (chart::ROOM, true),
            Win::Xp => ([430.0, 262.0], true),
            Win::Guilds => ([490.0, 262.0], true),
            Win::Finder => ([478.0, 262.0], true),
            Win::Quick => ([426.0, 224.0], true),
            Win::Chat => (chatopts::ROOM, false),
            Win::Chess => (chess::ROOM, false),
            Win::Craft => (craft::ROOM, true),
        }
    }

    pub fn least(self) -> [f32; 2] {
        match self {
            Win::Bags => [146.0, 92.0],
            Win::Abilities => [204.0, 124.0],
            Win::Guild => [318.0, 124.0],
            Win::Friends | Win::Who => [290.0, 124.0],
            Win::Group => [370.0, 278.0],
            Win::Factions => [290.0, 130.0],
            Win::Mastery => [356.0, 176.0],
            Win::Auction => [558.0, 276.0],
            Win::Merchant => [196.0, 128.0],
            Win::Find => [392.0, 170.0],
            Win::Drops => [276.0, 204.0],
            Win::Map => chart::LEAST,
            Win::Craft => craft::LEAST,
            Win::Xp => [390.0, 226.0],
            Win::Guilds => [404.0, 206.0],
            Win::Finder => [424.0, 236.0],
            Win::Quick => [388.0, 212.0],
            Win::Bank => [262.0, 116.0],
            Win::Options => [370.0, 214.0 + settings::TABS],
            _ => [180.0, 110.0],
        }
    }

    /// Where it comes up until it is moved, as parts of the way across and down.
    fn home(self) -> [f32; 2] {
        match self {
            Win::Bags => [0.985, 0.62],
            Win::Character => [0.315, 0.22],
            Win::Abilities => [0.30, 0.28],
            Win::Quests => [0.72, 0.40],
            Win::Friends => [0.30, 0.34],
            Win::Ignore => [0.36, 0.40],
            Win::Guild => [0.34, 0.30],
            Win::Who => [0.40, 0.36],
            Win::Group | Win::Mastery => [0.46, 0.22],
            // clear of the player's own frame, and room beside it for what is said
            // of a thing
            Win::Auction => [0.74, 0.16],
            Win::Factions => [0.50, 0.36],
            // (beside the bags, while they are up: `lay`)
            Win::Merchant | Win::Bank | Win::Trade => [0.36, 0.40],
            Win::Options => [0.50, 0.36],
            Win::Training => [0.48, 0.30],
            Win::Loot => [0.62, 0.44],
            Win::Find => [0.50, 0.40],
            Win::Drops => [0.70, 0.46],
            // under the target's frame
            Win::Map => [0.42, 0.43],
            Win::Xp => [0.50, 0.40],
            Win::Guilds => [0.46, 0.30],
            Win::Finder => [0.48, 0.32],
            // clear of the pet's buttons and the target
            Win::Quick => [0.63, 0.37],
            // over the chat it is seen in
            Win::Chat => [0.02, 0.30],
            // clear of the pet's buttons, and of the target's frame over it
            Win::Chess => [0.62, 0.41],
            // under the target's frame, clear of its health
            Win::Craft => [0.56, 0.43],
        }
    }
}

/// The title's height over what a window shows, and the room round that.
pub const TITLE: f32 = 28.0;
pub const EDGE: f32 = 11.0;
const LEAST: u16 = 60;
const MOST: u16 = 200;

/// Where a window was put and how large: kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Of the way it could go across and down (so one at an edge stays there).
    pub at: [f32; 2],
    pub percent: u16,
    /// Its room, for one its corner sizes the room of.
    pub size: Option<[f32; 2]>,
}

impl Place {
    fn of(w: Win) -> Place {
        Place { at: w.home(), percent: 100, size: None }
    }
}

/// A window as drawn: its frame (x0 y0 x1 y1) and how much its insides are
/// scaled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub win: Win,
    pub rect: [f32; 4],
    pub k: f32,
}

impl Shown {
    /// What is under the title and inside the edges: its corner.
    pub fn inner(&self) -> [f32; 2] {
        [self.rect[0] + EDGE * self.k, self.rect[1] + TITLE * self.k]
    }
}

/// What a part of a window does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// the window's own ground: nothing, but not the world's
    Ground,
    Move,
    Size,
    Close,
    /// a line to type in taken up, and what is in it let go
    Field,
    Clear,
    /// an item, by its place in the pack
    Item(usize),
    /// an empty cell of the bags
    Cell,
    /// the bags' and the bank's: their orders down to choose from, or up again; one of
    /// them; a kind of thing alone
    Sort,
    Order(usize),
    Kind(kinds::Kind),
    /// the coin over them: what shops pay said on each thing's card, or not
    Worth,
    /// the abilities' order (`abilitysort`)
    SpellOrder,
    /// an equip slot, the item in it if any
    Slot(i64, Option<usize>),
    /// the character's own picture: turned
    Turn,
    /// the offence (0) or the defence (1) modifier: only pointed at
    Mod(usize),
    Ability(i64),
    /// a slot of the bars in the picker, and off them
    Gem(i64),
    Unbind,
    Tab(usize),
    Quest(usize),
    Track(usize),
    /// all of the quests on the HUD's scroll, or none
    TrackAll(bool),
    Drop(usize),
    /// someone, by their row; a list's heading; a button for the one chosen
    Person(usize),
    Head(usize),
    Deed(roster::Deed),
    /// a scroll bar: its track's top and bottom, and what it shows of how many
    Scroll([f32; 2], i32, i32),
    /// a row of the menu over an item, an answer to what is asked
    Row(usize),
    Answer(usize),
    /// the group search: a class (0) or a race (1) picked, all of them let go, a
    /// level (0 the lowest) a step on or typed, how the player stands with it, asked
    Pick(usize, i32),
    AnyOf(usize),
    Step(usize, i32),
    Level(usize),
    Standing(usize),
    Go,
    /// a faction, and the one chosen on the HUD or off it
    Faction(usize),
    Follow,
    /// a mastery by its id, the share turned and set, and what is done with it
    Skill(i32),
    Share(i32),
    SetShare,
    Buy,
    BuyAll,
    Unlearn,
    /// the auction house's own
    House(auction::Do),
    /// a merchant's ware, by its place; what is in the bank, by its place there
    Ware(usize),
    Vault(usize),
    /// the merchant's and the bank's buttons, a trade's parts, the game's menu's, and
    /// how many
    Shop(shop::Do),
    Swap(swap::Do),
    Escape(escape::Do),
    Count(count::Do),
    /// a weapon for the Equipment Switch
    Prepare(prepare::Do),
    Set(settings::Do),
    Train(training::Do),
    /// a corpse's
    Loot(loot::Do),
    Find(find::Do),
    /// what a creature drops
    Drops(drops::Do),
    /// the map's own
    Chart(chart::Do),
    /// the experience tracker's
    Xp(xp::Do),
    /// Find a Guild's
    Guild(guilds::Do),
    /// the Group Finder's
    Finder(grouper::Do),
    /// the quick chat's
    Quick(quick::Do),
    /// the chat's options'
    Chat(chatopts::Do),
    /// the chess board's
    Chess(chess::Do),
    /// the crafting window's
    Craft(craft::Do),
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// none: over every window (an item's menu, a question)
    pub win: Option<Win>,
    pub rect: [f32; 4],
    pub act: Act,
}

/// What the left button has hold of.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub win: Option<Win>,
    pub act: Act,
    pub from: [f32; 2],
    /// the window as it was then
    pub shown: Option<Shown>,
    pub place: Place,
    /// a scroll's or a turn's start
    pub start: f32,
    pub moved: bool,
}

/// What is carried from one place to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Carry {
    /// an item, by its inventory id
    Item(u32),
    Ability(i64),
    /// a merchant's ware, by its place; something of the bank's, by its inventory id
    Ware(usize),
    Kept(u32),
    /// something on the corpse, by its key
    Corpse(u32),
    /// something of the quick chat's (`Quick::carried`)
    Line,
    /// a recipe, by its number; something for the experiment, by its inventory id
    Recipe(i32),
    Part(u32),
}

/// What is said of the thing under the pointer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tip {
    pub icon: i64,
    pub title: String,
    pub ink: [f32; 4],
    pub lines: Vec<(String, [f32; 4])>,
    /// said under it: what the mouse does here
    pub foot: &'static str,
}

/// An item's menu (a click on it): what may be done with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub item: u32,
    pub at: [f32; 2],
    pub rows: Vec<(&'static str, Do)>,
}

/// What a row of an item's menu does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// to the merchant, the bank or the trade that is up: all of it, or how many asked
    Hand(bool),
    Use,
    /// a weapon on the Equipment Switch
    Prepare,
    Quick(i32),
    Link,
    Look(bool),
    Junk,
    Lock,
    Destroy,
}

/// The slots an ability clicked may go on (`draw_picker`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picker {
    pub ability: i64,
    pub at: [f32; 2],
}

/// A question over the windows, and what its first answers do.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub words: String,
    pub answers: Vec<(String, Answer)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    /// so many of the item with this inventory id destroyed
    Destroy(u32, i32),
    DropQuest(usize),
    /// a deed done to someone, by name and id
    Deed(Win, roster::Deed, u32),
    /// a mastery bought (with every rank after it), or taken off
    Buy(i32, bool),
    Unlearn(i32),
    /// a lot bid on (or bought at that): its price each, how many
    Bid(i32, i32, i32),
    /// the bank's record with this id up for auction: how many, the least bid, what
    /// buys it, the minutes
    PutUp(u32, [i32; 4]),
    /// so many of a thing carried sold; all that is junk; so many of a ware bought
    Sell(u32, i32),
    SellJunk,
    BuyWare(usize, i32),
    /// someone who asks to trade answered
    Trade(bool),
    /// the settings' changes saved or put back as the window goes; every key put back
    Settings(bool),
    ResetKeys,
    /// a setting turned on that it is a risk to turn on
    Accept(i32),
    /// a corpse's thing, by its key, to that player; the corpse let go to anyone
    Assign(u32, u32),
    AbandonLoot,
    /// someone who applied to the guild, by their id, told no
    TurnDown(u32),
    /// the quick chat's line being edited deleted
    DropLine,
    /// the pet's buttons off the HUD (Pet Buttons)
    HidePetButtons,
    /// a recipe out of the book; one an experiment found into it
    Forget(i32),
    Scribe(i32),
    Keep,
}

/// The windows, in `Play::floats`.
#[derive(Default)]
pub struct Floats {
    read_for: Option<(usize, bool)>,
    seen_reset: u32,
    pub(crate) places: BTreeMap<Win, Place>,
    /// the ones up, the front one last
    pub open: Vec<Win>,
    /// as the last frame drew them
    pub shown: Vec<Shown>,
    pub hits: Vec<Hit>,
    pub hold: Option<Hold>,
    pub carry: Option<Carry>,
    pub pointer: Option<[f32; 2]>,
    pub tip: Option<Tip>,
    pub menu: Option<Menu>,
    pub picker: Option<Picker>,
    pub ask: Option<Ask>,
    pub bags: bags::Bags,
    pub book: book::Book,
    pub doll: doll::Doll,
    pub quests: quests::Quests,
    pub people: BTreeMap<Win, roster::Roster>,
    pub groups: group::Groups,
    pub standings: standings::Standings,
    pub mastery: mastery::Mastery,
    pub house: auction::House,
    pub shop: shop::Shop,
    pub vault: vault::Vault,
    pub settings: settings::Settings,
    /// the Options window up as a full page, for its Macros
    pub full_options: bool,
    pub training: training::Training,
    pub loot: loot::Loot,
    pub find: find::Find,
    pub drops: drops::Drops,
    pub chart: chart::Chart,
    pub xp: xp::XpWnd,
    pub guilds: guilds::Guilds,
    pub grouper: grouper::Grouper,
    pub quick: quick::Quick,
    pub chat: chatopts::ChatOpts,
    pub chess: chess::Chess,
    pub craft: craft::Craft,
    /// what the server has shown of items last looked over
    pub looked: i64,
    /// how many, asked over them
    pub count: Option<count::Count>,
    /// a weapon for the Equipment Switch, asked over them, and the one being put there
    pub prepare: Option<prepare::Prepare>,
    pub making: Option<prepare::Making>,
    /// the window the bags came up with
    pub bags_for: Option<Win>,
    /// where the bags lie, for what stands beside them
    pub bags_at: Option<[f32; 4]>,
    /// the one that has keys of its own (`Win::keys`): from when it opens or is
    /// clicked until something else is
    pub keyed: Option<Win>,
    pub portrait: portrait::Portrait,
    /// the button is down on an icon of the Icon Bar
    pub icon_down: bool,
    /// the one under the mouse, where it is, and whether this server has none of it
    /// where the player stands, as the frame has them (`Play::player`'s is where the
    /// server last put them, not where they walked to)
    pub here: [f32; 3],
    pub icon_tip: Option<(crate::iconbar::Icon, [f32; 4], bool)>,
    /// the same of the Group Finder's at the minimap: where it is, and what is said
    pub finder_tip: Option<([f32; 4], String)>,
    /// how many of the frame's quads are these and what floats over them
    pub tail: usize,
    /// the last click on a thing, for a second one
    pub clicked: Option<(web_time::Instant, Act)>,
}

pub fn has(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3]
}

const FILE: &str = "floats.opt";

fn from_text(s: &str) -> BTreeMap<Win, Place> {
    s.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let [key, x, y, pct, rest @ ..] = f.as_slice() else { return None };
            let win = WINS.into_iter().find(|w| w.key() == *key)?;
            let part = |s: &str| s.parse::<f32>().ok().filter(|v| (0.0..=1.0).contains(v));
            let percent = pct.parse().ok().filter(|p| (LEAST..=MOST).contains(p))?;
            let size = match rest {
                [w, h] => {
                    let least = win.least();
                    let v = |s: &str, k: usize| s.parse::<f32>().ok().filter(|v| *v >= least[k] && *v <= 2000.0);
                    Some([v(w, 0)?, v(h, 1)?])
                }
                [] => None,
                _ => return None,
            };
            Some((win, Place { at: [part(x)?, part(y)?], percent, size }))
        })
        .collect()
}

fn to_text(p: &BTreeMap<Win, Place>) -> String {
    p.iter()
        .map(|(w, p)| {
            let size = p.size.map_or(String::new(), |s| format!(" {:.1} {:.1}", s[0], s[1]));
            format!("{} {:.4} {:.4} {}{size}\n", w.key(), p.at[0], p.at[1], p.percent)
        })
        .collect()
}

thread_local! {
    /// Counted up as the HUD goes back where the game puts it: the windows too.
    static RESET: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Every window back where it first came up (Reset HUD Layout).
pub fn reset() {
    RESET.with(|r| r.set(r.get() + 1));
}

impl Floats {
    fn read(&mut self) {
        let key = crate::settings::hud_cache_key();
        if self.read_for != Some(key) {
            self.read_for = Some(key);
            self.places = crate::settings::store_read(FILE).map(|b| from_text(&String::from_utf8_lossy(&b))).unwrap_or_default();
            self.seen_reset = RESET.with(|r| r.get());
        }
        let n = RESET.with(|r| r.get());
        if self.seen_reset != n {
            self.seen_reset = n;
            self.places.clear();
            self.keep();
        }
    }

    fn keep(&self) {
        if let Err(e) = crate::settings::store_write(FILE, to_text(&self.places).as_bytes()) {
            crate::say(&format!("the windows' places were not kept: {e}"));
        }
    }

    pub fn place(&mut self, w: Win) -> Place {
        self.read();
        self.places.get(&w).copied().unwrap_or(Place::of(w))
    }

    pub fn is_open(&self, w: Win) -> bool {
        self.open.contains(&w)
    }

    /// How far the player stands from `p`.
    pub fn far(&self, p: [f32; 3]) -> f32 {
        (0..3).map(|i| (p[i] - self.here[i]).powi(2)).sum::<f32>().sqrt()
    }

    /// Up, and in front.
    pub fn raise(&mut self, w: Win) {
        self.open.retain(|&o| o != w);
        self.open.push(w);
    }

    pub fn close(&mut self, w: Win) {
        self.open.retain(|&o| o != w);
        self.shown.retain(|s| s.win != w);
        self.hits.retain(|h| h.win != Some(w));
        if self.keyed == Some(w) {
            self.keyed = None;
        }
        if self.hold.is_some_and(|h| h.win == Some(w)) {
            self.hold = None;
        }
        self.tip = None;
        if matches!(w, Win::Bags | Win::Character) {
            self.menu = None;
        }
        if w == Win::Abilities {
            self.picker = None;
        }
        if w == Win::Auction {
            self.house.rest();
        }
        if w == Win::Guilds {
            self.guilds.rest();
        }
        if w == Win::Finder {
            self.grouper.rest();
        }
        if w == Win::Quick {
            self.quick.rest();
        }
        if w == Win::Craft {
            self.craft.rest();
        }
        if w == Win::Bags {
            self.bags_at = None;
        }
        // whole again as it next comes up
        if let Some(s) = self.sorting(w) {
            *s = kinds::Sorting::default();
        }
        if let Some(f) = self.field_of(w).filter(|_| w != Win::Finder) {
            *f = Default::default();
        }
    }

    pub fn close_all(&mut self) {
        for w in std::mem::take(&mut self.open) {
            self.close(w);
        }
        (self.menu, self.picker, self.ask, self.carry, self.hold, self.count, self.prepare) = (None, None, None, None, None, None, None);
    }

    /// `w`'s frame in a `screen` (x0 y0 x1 y1), its insides `inside` points until
    /// it is sized (`None`: as `natural`).
    pub fn lay(&mut self, w: Win, inside: Option<[f32; 2]>, screen: [f32; 4]) -> Shown {
        let p = self.place(w);
        let (natural, roomy) = w.natural();
        let size = match inside {
            _ if roomy && p.size.is_some() => p.size.unwrap_or(natural),
            Some(s) => s,
            None => natural,
        };
        let full = [size[0] + 2.0 * EDGE, size[1] + TITLE + EDGE];
        let sc = [screen[2] - screen[0], screen[3] - screen[1]];
        // never larger than the screen
        let k = (f32::from(p.percent) / 100.0).min(sc[0] / full[0]).min(sc[1] / full[1]);
        let mut at: [f32; 2] = std::array::from_fn(|i| screen[i] + p.at[i].clamp(0.0, 1.0) * (sc[i] - full[i] * k).max(0.0));
        // beside the bags until it is put somewhere, on the side with room for it
        if w.by_bags()
            && !self.places.contains_key(&w)
            && let Some(b) = self.bags_at
        {
            let wide = full[0] * k;
            at[0] = if b[0] - 4.0 - wide >= screen[0] || b[2] + 4.0 + wide > screen[2] { (b[0] - 4.0 - wide).max(screen[0]) } else { b[2] + 4.0 };
            at[1] = b[1].min(screen[3] - full[1] * k).max(screen[1]);
        }
        // over the chat it is seen in, or beside it, wherever that was as it came up
        if w == Win::Chat && !self.places.contains_key(&w) {
            let wide: [f32; 2] = std::array::from_fn(|i| full[i] * k);
            if self.chat.at.is_none() {
                self.chat.at = crate::hudlayout::drawn(crate::hudlayout::Piece::of_chat(self.chat.of)).map(|c| {
                    if c[1] - 3.0 - wide[1] >= screen[1] {
                        [c[0], c[1] - 3.0 - wide[1]]
                    } else {
                        [if c[2] + 4.0 + wide[0] <= screen[2] { c[2] + 4.0 } else { c[0] - 4.0 - wide[0] }, c[3] - wide[1]]
                    }
                });
            }
            if let Some(c) = self.chat.at {
                at = std::array::from_fn(|i| c[i].min(screen[i + 2] - wide[i]).max(screen[i]));
            }
        }
        // the loot at the mouse
        if let (Win::Loot, Some(m)) = (w, self.loot.at) {
            at = std::array::from_fn(|i| m[i].min(screen[i + 2] - full[i] * k).max(screen[i]));
        }
        Shown { win: w, rect: [at[0], at[1], at[0] + full[0] * k, at[1] + full[1] * k], k }
    }

    /// The front window with frame point `p` on it.
    pub fn at(&self, p: [f32; 2]) -> Option<Win> {
        self.shown.iter().rev().find(|s| has(s.rect, p)).map(|s| s.win)
    }

    /// Something is asked over all of them.
    pub fn asking(&self) -> bool {
        self.ask.is_some() || self.count.is_some() || self.prepare.is_some()
    }

    /// Whether a window, a menu or a question of these is under frame point `p`.
    pub fn covers(&self, p: [f32; 2]) -> bool {
        self.asking() || self.at(p).is_some() || self.hits.iter().any(|h| h.win.is_none() && has(h.rect, p))
    }

    /// What is under frame point `p`: a question's or a menu's own first, then the
    /// front window's, the last drawn first.
    pub fn hit(&self, p: [f32; 2]) -> Option<Hit> {
        if let Some(h) = self.hits.iter().rev().find(|h| h.win.is_none() && has(h.rect, p)) {
            return Some(*h);
        }
        if self.asking() {
            return Some(Hit { win: None, rect: [0.0; 4], act: Act::Ground });
        }
        let w = self.at(p)?;
        Some(self.hits.iter().rev().find(|h| h.win == Some(w) && has(h.rect, p)).copied().unwrap_or(Hit { win: Some(w), rect: [0.0; 4], act: Act::Ground }))
    }

    /// The window held by its title or its corner goes with the pointer at `p`.
    pub fn pull(&mut self, p: [f32; 2], screen: [f32; 4]) {
        let Some(h) = self.hold else { return };
        let (Some(w), Some(s)) = (h.win, h.shown) else { return };
        let by = [p[0] - h.from[0], p[1] - h.from[1]];
        let sc = [screen[2] - screen[0], screen[3] - screen[1]];
        let full = [s.rect[2] - s.rect[0], s.rect[3] - s.rect[1]];
        // (moved for now: the next comes up at the mouse again)
        if w == Win::Loot && h.act == Act::Move && self.loot.at.is_some() {
            self.loot.at = Some([s.rect[0] + by[0], s.rect[1] + by[1]]);
            return;
        }
        let mut place = h.place;
        let part = |at: f32, i: usize, size: f32| ((at - screen[i]) / (sc[i] - size).max(0.01)).clamp(0.0, 1.0);
        match h.act {
            Act::Move => place.at = std::array::from_fn(|i| part(s.rect[i] + by[i], i, full[i])),
            Act::Size => {
                let (_, roomy) = w.natural();
                let room = [screen[2] - s.rect[0], screen[3] - s.rect[1]];
                if roomy {
                    let old = [full[0] / s.k - 2.0 * EDGE, full[1] / s.k - TITLE - EDGE];
                    let least = w.least();
                    let size: [f32; 2] = std::array::from_fn(|i| {
                        let edges = if i == 0 { 2.0 * EDGE } else { TITLE + EDGE };
                        (old[i] + by[i] / s.k).clamp(least[i], (room[i] / s.k - edges).max(least[i]))
                    });
                    place.size = Some(size);
                    let now = [(size[0] + 2.0 * EDGE) * s.k, (size[1] + TITLE + EDGE) * s.k];
                    place.at = std::array::from_fn(|i| part(s.rect[i], i, now[i]));
                } else {
                    let grow = ((full[0] + by[0]) / full[0]).max((full[1] + by[1]) / full[1]);
                    let most = (room[0] / full[0]).min(room[1] / full[1]);
                    let pct = (s.k * 100.0 * grow.min(most)).round().clamp(f32::from(LEAST), f32::from(MOST));
                    place.percent = pct as u16;
                    let f = pct / 100.0 / s.k;
                    place.at = std::array::from_fn(|i| part(s.rect[i], i, full[i] * f));
                }
            }
            _ => return,
        }
        self.places.insert(w, place);
    }

    /// The front window's insides a step larger or smaller (Ctrl and the wheel).
    pub fn zoom(&mut self, w: Win, by: i32) {
        let mut p = self.place(w);
        p.percent = (i32::from(p.percent) + by * 5).clamp(i32::from(LEAST), i32::from(MOST)) as u16;
        self.places.insert(w, p);
        self.keep();
    }

    /// What was held let go; a window moved or sized is kept there.
    pub fn let_go(&mut self) -> Option<Hold> {
        let h = self.hold.take()?;
        if h.moved && matches!(h.act, Act::Move | Act::Size) {
            self.keep();
        }
        Some(h)
    }

    /// What the bags or the bank is narrowed to.
    pub fn sorting(&mut self, w: Win) -> Option<&mut kinds::Sorting> {
        match w {
            Win::Bags => Some(&mut self.bags.sorting),
            Win::Bank => Some(&mut self.vault.sorting),
            _ => None,
        }
    }

    /// Their orders up again; true where they were down.
    pub fn orders_up(&mut self) -> bool {
        std::mem::take(&mut self.bags.sorting.open) | std::mem::take(&mut self.vault.sorting.open)
    }

    /// The line to type in of `w`, where it has one.
    pub fn field_of(&mut self, w: Win) -> Option<&mut crate::extras::field::Field> {
        match w {
            Win::Bags => Some(&mut self.bags.field),
            Win::Abilities => Some(&mut self.book.field),
            Win::Group => Some(&mut self.groups.field),
            Win::Guilds => Some(self.guilds.line()),
            Win::Finder => Some(self.grouper.field_now()),
            Win::Quick => Some(self.quick.line()),
            Win::Chat => Some(&mut self.chat.field),
            Win::Factions => Some(&mut self.standings.field),
            Win::Auction => Some(&mut self.house.field),
            Win::Merchant => Some(&mut self.shop.field),
            Win::Bank => Some(&mut self.vault.field),
            Win::Options => Some(&mut self.settings.field),
            Win::Find => Some(&mut self.find.field),
            Win::Craft => Some(if self.craft.num.active { &mut self.craft.num } else { &mut self.craft.field }),
            Win::Drops => {
                let s = &mut self.drops.sift;
                Some(if s.typing.is_some() { &mut s.num } else { &mut s.field })
            }
            w if w.people() => Some(&mut self.people.entry(w).or_default().field),
            _ => None,
        }
    }

    /// The window whose line has the keyboard.
    pub fn typing_in(&self) -> Option<Win> {
        self.open.iter().copied().find(|w| match w {
            Win::Bags => self.bags.field.active,
            Win::Abilities => self.book.field.active,
            Win::Group => self.groups.field.active,
            Win::Guilds => self.guilds.typing(),
            Win::Finder => self.grouper.typing(),
            Win::Quick => self.quick.typing(),
            Win::Chat => self.chat.field.active,
            Win::Factions => self.standings.field.active,
            Win::Auction => self.house.field.active,
            Win::Merchant => self.shop.field.active,
            Win::Bank => self.vault.field.active,
            Win::Options => self.settings.field.active,
            Win::Find => self.find.field.active,
            Win::Craft => self.craft.field.active || self.craft.num.active,
            Win::Drops => self.drops.sift.field.active || self.drops.sift.num.active,
            w => self.people.get(w).is_some_and(|r| r.field.active),
        })
    }

    pub fn typing(&self) -> bool {
        self.typing_in().is_some()
    }

    pub fn field(&mut self) -> Option<&mut crate::extras::field::Field> {
        let w = self.typing_in()?;
        self.field_of(w)
    }

    /// `w`'s line taken up, any other let go of (`None`: all of them). False
    /// where it has none.
    pub fn type_in(&mut self, w: Option<Win>) -> bool {
        for o in self.open.clone() {
            if let Some(f) = self.field_of(o) {
                f.active = false;
            }
        }
        match w.and_then(|w| self.field_of(w)) {
            Some(f) => {
                f.active = true;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: [f32; 4] = [-100.0, 0.0, 740.0, 448.0];

    fn floats() -> Floats {
        crate::settings::testing::reset(false);
        Floats::default()
    }

    fn hold(f: &mut Floats, w: Win, act: Act, from: [f32; 2]) {
        let s = f.lay(w, None, SCREEN);
        let place = f.place(w);
        f.hold = Some(Hold { win: Some(w), act, from, shown: Some(s), place, start: 0.0, moved: true });
    }

    /// A window goes with the hand by its title and stops at the screen's edge;
    /// its corner gives the bags more room and the character more size, the upper
    /// left still.
    #[test]
    fn a_window_moves_by_its_title_and_sizes_by_its_corner() {
        let mut f = floats();
        let a = f.lay(Win::Character, None, SCREEN);
        hold(&mut f, Win::Character, Act::Move, [10.0, 10.0]);
        f.pull([60.0, 30.0], SCREEN);
        let b = f.lay(Win::Character, None, SCREEN);
        assert!((b.rect[0] - a.rect[0] - 50.0).abs() < 0.1 && (b.rect[1] - a.rect[1] - 20.0).abs() < 0.1, "{a:?} {b:?}");
        f.pull([5000.0, 5000.0], SCREEN);
        let c = f.lay(Win::Character, None, SCREEN);
        assert!((c.rect[2] - 740.0).abs() < 0.1 && (c.rect[3] - 448.0).abs() < 0.1);
        f.pull([10.0, 10.0], SCREEN);
        f.let_go();
        hold(&mut f, Win::Character, Act::Size, [0.0, 0.0]);
        f.pull([60.0, 40.0], SCREEN);
        let d = f.lay(Win::Character, None, SCREEN);
        assert!(d.k > 1.05 && (d.rect[0] - a.rect[0]).abs() < 1.0 && (d.rect[1] - a.rect[1]).abs() < 1.0, "{a:?} {d:?}");
        let a = f.lay(Win::Bags, None, SCREEN);
        hold(&mut f, Win::Bags, Act::Size, [0.0, 0.0]);
        f.pull([-70.0, -30.0], SCREEN);
        let b = f.lay(Win::Bags, None, SCREEN);
        assert!(b.k == a.k && (b.rect[2] - a.rect[2] + 70.0).abs() < 0.5 && (b.rect[0] - a.rect[0]).abs() < 0.5, "{a:?} {b:?}");
        f.pull([-900.0, -900.0], SCREEN);
        let p = f.place(Win::Bags);
        assert_eq!(p.size, Some(Win::Bags.least()), "no smaller than it can be read");
    }

    /// What is kept reads back; a line that does not is passed over.
    #[test]
    fn places_read_back() {
        let mut m = BTreeMap::new();
        m.insert(Win::Bags, Place { at: [0.25, 1.0], percent: 120, size: Some([300.0, 200.0]) });
        m.insert(Win::Guild, Place { at: [0.0, 0.5], percent: 80, size: None });
        assert_eq!(from_text(&to_text(&m)), m);
        assert!(from_text("bags 0.5 0.5 900\nnothing 0 0 100\nbags 2 0 100\nwho 0.1 0.1 100 5 5\n\n").is_empty());
    }

    /// The front one has the pointer; a question has it whole.
    #[test]
    fn the_front_window_has_the_pointer() {
        let mut f = floats();
        for w in [Win::Bags, Win::Quests] {
            f.raise(w);
        }
        f.shown = vec![Shown { win: Win::Bags, rect: [0.0, 0.0, 100.0, 100.0], k: 1.0 }, Shown { win: Win::Quests, rect: [50.0, 50.0, 150.0, 150.0], k: 1.0 }];
        f.hits = vec![
            Hit { win: Some(Win::Bags), rect: [40.0, 40.0, 90.0, 90.0], act: Act::Item(3) },
            Hit { win: Some(Win::Quests), rect: [100.0, 100.0, 120.0, 120.0], act: Act::Close },
        ];
        assert_eq!(f.hit([45.0, 45.0]).unwrap().act, Act::Item(3));
        assert_eq!(f.hit([60.0, 60.0]).map(|h| (h.win, h.act)), Some((Some(Win::Quests), Act::Ground)), "not what is behind it");
        assert_eq!(f.hit([110.0, 110.0]).unwrap().act, Act::Close);
        assert!(f.hit([300.0, 300.0]).is_none() && !f.covers([300.0, 300.0]));
        f.ask = Some(Ask { words: "?".into(), answers: Vec::new() });
        assert!(f.covers([300.0, 300.0]));
        f.raise(Win::Bags);
        assert_eq!(f.open, [Win::Quests, Win::Bags]);
        f.close_all();
        assert!(f.open.is_empty() && f.ask.is_none() && !f.covers([60.0, 60.0]));
    }

    /// Reset HUD Layout puts the windows back too.
    #[test]
    fn a_reset_takes_them_home() {
        let mut f = floats();
        hold(&mut f, Win::Bags, Act::Move, [0.0, 0.0]);
        f.pull([-200.0, 0.0], SCREEN);
        assert_ne!(f.place(Win::Bags), Place::of(Win::Bags));
        reset();
        assert_eq!(f.place(Win::Bags), Place::of(Win::Bags));
    }
}

//! The auction house as a pop-up (the game's own pages are `auctionwnd`, a search,
//! and `auction::SellWnd`, at a banker): what is for sale picked at the left as the
//! group search is and listed at the right, the player's own auctions, their bids,
//! and what is in their bank put up. What it asks is what those pages ask; the pages
//! of a search come one after another into one list, so that it has one order.

use super::pane::{Choice, FOOT_BUTTON, HEAD, LINE, MUTED, Pane, TAB};
use super::Act;
use crate::auction::{Auction, Query, can_sell};
use crate::extras::field::Field;
use crate::extras::prices::{Price, ago};
use crate::extras::shelf::thousands;
use crate::skin::paint::{DIM, GOLD, WHITE};
use net::dump::{AuctionItem, Bank, NetItem};

pub const TABS: [&str; 4] = ["Browse", "My Auctions", "My Bids", "Sell"];
pub const BROWSE: usize = 0;
pub const MINE: usize = 1;
pub const BIDS: usize = 2;
pub const SELL: usize = 3;

/// The most a price may be (`DrawSell`'s, the search's), and no limit to one.
pub const MOST: i32 = 999_999_999;
/// Any wear slot, any attack type (`auctionwnd`'s pickers').
pub const ANY_SLOT: i32 = -2;
pub const ANY_WEAPON: i32 = -1;
/// A search's pages asked for without being told to go on.
const PAGES: i32 = 5;
/// An answer that does not come is not waited for longer.
const WAIT: i64 = 12_000;
/// How long after something is asked for what the server says is about it.
const HEARD: i64 = 5_000;

const SIDE: f32 = 222.0;
const TOP: f32 = TAB + 7.0;
const ROW: f32 = 21.0;
const PICK: f32 = 11.8;
const RED: [f32; 4] = [1.0, 0.45, 0.38, 1.0];
const GREEN: [f32; 4] = [0.48, 0.92, 0.58, 1.0];
const AMBER: [f32; 4] = [0.98, 0.72, 0.36, 1.0];

/// A line to type in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Name,
    Seller,
    /// the least and the most, of the level and of the price
    Level(usize),
    Price(usize),
    Bid,
    BidQty,
    /// what is looked for in the bank, and the form's numbers
    Find,
    Qty,
    Start,
    Buyout,
}

/// What a part of it does (besides its tabs, its headings and its scroll bar).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Pick(usize, i32),
    Any(usize),
    Usable,
    Ended,
    Step(usize, i32),
    Line(Line),
    /// the slots (0) or the weapons (1) to choose from, and one of them
    Open(usize),
    Choose(usize, i32),
    Reset,
    Search,
    More,
    Lot(i64),
    History,
    Back,
    Bid,
    Buy,
    Again,
    Item(u32),
    Count(i32),
    Hours(i32),
    PutUp,
    /// a scan of all there is, begun or stopped
    Scan,
    /// the form's prices at the lowest there is, or a little under it
    Match(bool),
}

/// A lot as a page has it: who leads, the bid, the least the next may be.
#[derive(Clone, Debug, Default)]
pub struct Lot {
    pub it: AuctionItem,
    pub lead: i64,
    pub high: i64,
    pub next: i64,
}

/// A tab's lots.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub lots: Vec<Lot>,
    /// how many the first page had, and the pages read since it was asked to go on
    size: usize,
    pages: i32,
    /// there are more to be had
    pub more: bool,
    /// answered, at least once
    pub asked: bool,
    /// the ids asked about (the player's own auctions and bids)
    ids: Vec<i64>,
    pub chosen: Option<i64>,
    sort: Option<usize>,
    down: bool,
    top: i32,
    most: i32,
}

/// What is to be asked, one thing at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Search,
    More,
    Own(usize),
    History(i64),
}

pub struct House {
    pub tab: usize,
    /// those picked, a bit each: 0 the classes, 1 the races
    pub picked: [i32; 2],
    pub levels: [i32; 2],
    pub prices: [i32; 2],
    pub slot: i32,
    pub weapon: i32,
    pub name: String,
    pub seller: String,
    pub usable: bool,
    pub ended: bool,
    /// the line being typed in, what of it is, and that Enter ended it
    pub typing: Option<Line>,
    pub field: Field,
    pub entered: bool,
    /// where the slots' and the weapons' lists hang from, as drawn
    under: [[f32; 4]; 2],
    /// the slots or the weapons are down to choose from
    pub open: Option<usize>,
    pub found: [Found; 3],
    pub want: Option<Want>,
    pub waiting: Option<(Want, i64)>,
    /// the server's minutes, and when it said them (`Auction::get_minutes`)
    clock: (i64, i64),
    /// whose bidders are shown, once they are here
    pub history: Option<i64>,
    bidders: Vec<(String, i64, i64)>,
    back: [i32; 2],
    pub bid: i32,
    pub bid_qty: i32,
    /// what the server said of the last thing asked, and until when it is listened to
    pub said: Option<(String, [f32; 4])>,
    pub ordered: i64,
    /// the form: the bank's record, how many, the prices, the hours
    pub item: Option<u32>,
    pub find: String,
    pub qty: i32,
    pub start: i32,
    pub buyout: i32,
    pub hours: i32,
    sell: [i32; 2],
    /// whose they are: the player's own class, race and level, for Only What I Can Use
    me: [i32; 3],
    top_level: i32,
}

impl Default for House {
    fn default() -> Self {
        House {
            tab: BROWSE,
            picked: [0; 2],
            levels: [1, 60],
            prices: [0, MOST],
            slot: ANY_SLOT,
            weapon: ANY_WEAPON,
            name: String::new(),
            seller: String::new(),
            usable: false,
            ended: false,
            typing: None,
            field: Field::default(),
            entered: false,
            under: [[0.0; 4]; 2],
            open: None,
            found: Default::default(),
            want: None,
            waiting: None,
            clock: (-1, -1),
            history: None,
            bidders: Vec::new(),
            back: [0; 2],
            bid: 0,
            bid_qty: 1,
            said: None,
            ordered: i64::MIN / 2,
            item: None,
            find: String::new(),
            qty: 1,
            start: 0,
            buyout: 0,
            hours: 24,
            sell: [0; 2],
            me: [0, 0, 1],
            top_level: 60,
        }
    }
}

/// What it is drawn from besides itself.
pub struct Said<'a> {
    /// the classes and the races, by number and name
    pub names: [&'a [(i32, String)]; 2],
    /// the wear slots and the attack types, any first
    pub kinds: [&'a [(i32, String)]; 2],
    pub bank: &'a Bank,
    /// the bank's tunar, which pays for all of it
    pub tunar: i64,
    /// the player's id and name
    pub me: (i64, &'a str),
    pub can_use: &'a dyn Fn(&NetItem) -> bool,
    pub icon: &'a dyn Fn(&NetItem) -> i64,
    /// a bid or a sale has gone out and is not answered yet
    pub busy: bool,
    /// a banker is at hand, whom a sale is made to
    pub banker: bool,
    /// a scan under way, how many lots it has read; else how long until another may be
    pub scan: Option<usize>,
    pub rest: i64,
    /// what the form's thing goes for, and that it is being looked up
    pub price: Option<Price>,
    pub looking: bool,
    /// the clock on the wall
    pub wall: i64,
    pub now: i64,
}

/// A banker's, on a server with the live client's forms: prices of each item, and
/// how many of them.
fn stacks() -> bool {
    crate::live::features().has(crate::live::Features::STACKS)
}

/// A time left in as few words as say it.
pub fn time_left(minutes: i64) -> (String, [f32; 4]) {
    let (d, h, m) = (minutes / 1440, minutes / 60, minutes % 60);
    match minutes {
        ..=0 => ("Ended".into(), MUTED),
        1..60 => (format!("{m}m"), RED),
        60..180 => (format!("{h}h {m}m"), AMBER),
        180..1440 => (format!("{h}h {m}m"), DIM),
        _ => (format!("{d}d {}h", h % 24), DIM),
    }
}

/// The disc's words in capitals said as words ("PRIMARY"), its short ones as they are
/// ("1HS").
pub fn tidy(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            if w.chars().count() > 2 && w.chars().all(|c| c.is_uppercase() || !c.is_alphabetic()) && !w.chars().any(|c| c.is_ascii_digit()) {
                let mut c = w.chars();
                c.next().map_or(String::new(), |f| f.to_string() + &c.as_str().to_lowercase())
            } else if let Some(rest) = w.strip_prefix('2').filter(|r| r.len() > 3 && r.chars().all(char::is_alphabetic)) {
                // "2FOREARM"
                format!("2 {}", tidy(rest))
            } else {
                w.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl House {
    /// The player it is for: their class, race and level. The levels a search may ask
    /// for are the server's.
    pub fn who(&mut self, me: [i32; 3]) {
        let top = crate::s2::get().auction_max_level.max(1);
        if self.top_level != top {
            if self.levels[1] == self.top_level {
                self.levels[1] = top;
            }
            self.top_level = top;
        }
        self.me = me;
    }

    /// Up, on `tab`.
    pub fn begin(&mut self, tab: usize) {
        self.waiting = None;
        self.open = None;
        self.go(tab);
    }

    pub fn go(&mut self, tab: usize) {
        self.settle();
        self.tab = tab.min(SELL);
        (self.history, self.open, self.said) = (None, None, None);
        self.fill_bid();
        self.want = match self.tab {
            BROWSE if !self.found[BROWSE].asked => Some(Want::Search),
            t @ (MINE | BIDS) => Some(Want::Own(t)),
            _ => self.want.filter(|w| !matches!(w, Want::Own(_) | Want::History(_))),
        };
    }

    /// Put away: what was typed is kept, what was being asked is not.
    pub fn rest(&mut self) {
        self.settle();
        (self.want, self.waiting, self.open, self.history, self.said) = (None, None, None, None, None);
    }

    /// The classes, the races and the levels asked for: the player's own with Only What
    /// I Can Use.
    fn wanted(&self) -> ([i32; 2], [i32; 2]) {
        if self.usable { ([1 << self.me[0].clamp(0, 30), 1 << self.me[1].clamp(0, 30)], [1, self.me[2].clamp(1, self.top_level)]) } else { (self.picked, self.levels) }
    }

    /// Only What I Can Use let go of, with what it picked still picked.
    fn own_picks(&mut self) {
        (self.picked, self.levels) = self.wanted();
        self.usable = false;
    }

    pub fn pick(&mut self, which: usize, id: i32, all: &[(i32, String)]) {
        self.own_picks();
        let m = &mut self.picked[which];
        *m ^= 1 << id;
        if all.iter().all(|(id, _)| *m & (1 << id) != 0) {
            *m = 0;
        }
    }

    pub fn any(&mut self, which: usize) {
        self.own_picks();
        self.picked[which] = 0;
    }

    pub fn step(&mut self, which: usize, d: i32) {
        self.settle();
        self.own_picks();
        self.level(which, self.levels[which] + d);
    }

    fn level(&mut self, which: usize, to: i32) {
        self.levels[which] = to.clamp(1, self.top_level);
        if self.levels[0] > self.levels[1] {
            self.levels[1 - which] = self.levels[which];
        }
    }

    pub fn reset(&mut self) {
        let old = std::mem::take(self);
        *self = House { found: old.found, clock: old.clock, bid: old.bid, bid_qty: old.bid_qty, me: old.me, top_level: old.top_level, levels: [1, old.top_level], waiting: old.waiting, want: old.want, ..Default::default() };
    }

    /// Whether anything is picked that a search is narrower for.
    pub fn narrowed(&self) -> bool {
        self.query() != House { top_level: self.top_level, levels: [1, self.top_level], ..Default::default() }.query()
    }

    /// The search as it is picked.
    pub fn query(&self) -> Query {
        let (picked, levels) = self.wanted();
        let mask = |m: i32| if m == 0 { u32::MAX } else { m as u32 };
        let name = self.name.trim();
        let mut kind = 0;
        kind |= if self.prices[1] < MOST { 16 } else { 0 };
        kind |= if self.slot != ANY_SLOT { 2 } else { 0 };
        kind |= if self.weapon != ANY_WEAPON { 1 } else { 0 };
        kind |= if name.is_empty() { 0 } else { 12 };
        Query {
            kind,
            name: self.seller.trim().chars().take(23).collect(),
            text: name.to_string(),
            p9c: mask(picked[0]),
            pa0: mask(picked[1]),
            pa4: levels[0],
            pa8: levels[1],
            pac: self.prices[0],
            pb0: self.prices[1],
            pb4: self.slot,
            pb8: self.weapon,
            pbc: !self.ended,
        }
    }

    /// The line `l` taken up to type in: a word as it is, a number afresh.
    pub fn type_in(&mut self, l: Line) {
        self.settle();
        self.open = None;
        self.field = Field {
            text: match l {
                Line::Name => self.name.clone(),
                Line::Seller => self.seller.clone(),
                Line::Find => self.find.clone(),
                _ => String::new(),
            },
            active: true,
            ..Default::default()
        };
        self.typing = Some(l);
    }

    /// What was typed taken, as its line is let go of.
    pub fn settle(&mut self) {
        self.field.active = false;
        self.settled();
    }

    fn settled(&mut self) {
        let Some(l) = self.typing.filter(|_| !self.field.active) else { return };
        self.typing = None;
        let text = std::mem::take(&mut self.field.text);
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        let n = digits.parse::<i64>().ok().map(|n| n.min(i64::from(MOST)) as i32);
        match l {
            Line::Name => self.name = text.trim().to_string(),
            Line::Seller => self.seller = text.trim().to_string(),
            Line::Find => self.find = text.trim().to_string(),
            Line::Level(w) => {
                if let Some(n) = n {
                    self.own_picks();
                    self.level(w, n);
                }
            }
            // nothing typed is no limit
            Line::Price(w) => {
                self.prices[w] = n.unwrap_or([0, MOST][w]);
                if self.prices[0] > self.prices[1] {
                    self.prices[1 - w] = self.prices[w];
                }
            }
            Line::Bid => self.bid = n.unwrap_or(self.bid),
            Line::BidQty => self.bid_qty = n.unwrap_or(self.bid_qty),
            Line::Qty => self.qty = n.unwrap_or(self.qty),
            Line::Start => {
                self.start = n.unwrap_or(self.start);
                self.buyout = self.buyout.max(self.start);
            }
            Line::Buyout => self.buyout = n.unwrap_or(self.buyout),
        }
    }

    // ---- what the server sends ------------------------------------------------

    /// What is to be asked now, `idle` that the bank waits for nothing: sent, and
    /// waited for.
    pub fn ask(&mut self, a: &mut Auction, bank: &Bank, idle: bool, now: i64) -> Option<Vec<u8>> {
        if self.waiting.is_some_and(|(_, t)| now - t >= WAIT || now < t) {
            self.waiting = None;
            self.said = Some(("The auction house did not answer. Try again.".into(), RED));
        }
        if self.waiting.is_some() || !idle {
            return None;
        }
        // one more or one fewer of the player's own than was asked about
        if self.want.is_none()
            && let t @ (MINE | BIDS) = self.tab
            && self.found[t].asked
            && self.found[t].ids != ids(bank, t)
        {
            self.want = Some(Want::Own(t));
        }
        let w = self.want.take()?;
        let msg = match w {
            Want::Search => {
                let f = &mut self.found[BROWSE];
                (f.pages, f.size, f.more) = (0, 0, false);
                a.page_after(self.query(), -1)
            }
            Want::More => {
                let last = self.found[BROWSE].lots.iter().map(|l| l.it.lot_id).min().unwrap_or(-1);
                a.page_after(a.query.clone(), last)
            }
            Want::Own(t) => {
                let v = ids(bank, t);
                self.found[t].ids = v.clone();
                if v.is_empty() {
                    let f = &mut self.found[t];
                    (f.lots, f.asked) = (Vec::new(), true);
                    return None;
                }
                a.request_ids(&v)
            }
            Want::History(lot) => Auction::bidders(lot as i32),
        };
        self.waiting = Some((w, now));
        Some(msg)
    }

    /// A page of lots that has come (`a`'s).
    pub fn page(&mut self, a: &Auction) {
        let Some((w, _)) = self.waiting.filter(|w| !matches!(w.0, Want::History(_))) else { return };
        self.waiting = None;
        self.clock = (a.minutes, a.arrived);
        let col = |k: usize, i: usize, none: i64| a.cols[k].get(i).copied().unwrap_or(none);
        let new: Vec<Lot> = a.results.iter().enumerate().map(|(i, l)| Lot { it: l.clone(), lead: col(0, i, 0), high: col(1, i, -1), next: col(2, i, 0) }).collect();
        let n = new.len();
        let t = match w {
            Want::Own(t) => t,
            _ => BROWSE,
        };
        let f = &mut self.found[t];
        f.asked = true;
        match w {
            Want::More => {
                let had = f.lots.len();
                for l in new {
                    if !f.lots.iter().any(|o| o.it.lot_id == l.it.lot_id) {
                        f.lots.push(l);
                    }
                }
                f.more = f.lots.len() > had && n >= f.size;
            }
            _ => {
                (f.lots, f.size, f.top) = (new, n, if w == Want::Search { 0 } else { f.top });
                f.more = w == Want::Search && n > 0;
                if !f.lots.iter().any(|l| Some(l.it.lot_id) == f.chosen) {
                    f.chosen = None;
                }
            }
        }
        if t == BROWSE {
            f.pages += 1;
            // a page that is not a whole one is the last (they are 20 on the server
            // this was made against; one alone cannot tell)
            f.more &= n >= f.size && n >= 10;
            if f.more && f.pages < PAGES && self.want.is_none() {
                self.want = Some(Want::More);
            }
        }
        self.fill_bid();
    }

    /// The rest of a search asked for.
    pub fn go_on(&mut self) {
        if self.found[BROWSE].more {
            self.found[BROWSE].pages = 0;
            self.want = Some(Want::More);
        }
    }

    pub fn bidders(&mut self, a: &Auction) {
        if let Some((Want::History(lot), _)) = self.waiting {
            self.waiting = None;
            self.history = Some(lot);
            self.back[0] = 0;
            self.bidders = if a.p78bc == lot && a.p78b8 == 0 { a.bidders.iter().map(|b| (b.name.trim().to_string(), b.x28, b.x24)).collect() } else { Vec::new() };
        }
    }

    /// One lot changed, wherever it is shown (`RecvUpdateLot`).
    pub fn changed(&mut self, new: &Lot) {
        for f in &mut self.found {
            for l in f.lots.iter_mut().filter(|l| l.it.lot_id == new.it.lot_id) {
                *l = new.clone();
            }
        }
        if self.lot().is_some_and(|l| l.it.lot_id == new.it.lot_id) {
            self.bid = self.bid.max(least(new));
        }
    }

    /// The server would not: what was waited for is not coming.
    pub fn refused(&mut self) {
        self.waiting = None;
    }

    /// What was asked for that costs something: what the server says next is about it.
    pub fn order(&mut self, now: i64) {
        (self.ordered, self.said) = (now, None);
    }

    pub fn hear(&mut self, s: &str, ink: [f32; 4], now: i64) {
        if (0..HEARD).contains(&(now - self.ordered)) {
            // white on black in the chat; here a refusal is the window's red
            let ink = if ink[0] > 0.8 && ink[1] < 0.6 { RED } else { GOLD };
            self.said = Some((s.trim().to_string(), ink));
        }
    }

    // ---- the lots --------------------------------------------------------------

    pub fn minutes_left(&self, l: &Lot, now: i64) -> i64 {
        if self.clock.0 < 0 {
            return 1;
        }
        l.it.p2fc - (self.clock.0 + (now - self.clock.1) / 60_000)
    }

    fn list(&self) -> Option<&Found> {
        self.found.get(self.tab)
    }

    /// The lot chosen on this tab.
    pub fn lot(&self) -> Option<&Lot> {
        let f = self.list()?;
        f.lots.iter().find(|l| Some(l.it.lot_id) == f.chosen)
    }

    pub fn lot_by(&self, id: i64) -> Option<&Lot> {
        self.found.iter().flat_map(|f| &f.lots).find(|l| l.it.lot_id == id)
    }

    pub fn choose(&mut self, id: i64) {
        if let Some(f) = self.found.get_mut(self.tab) {
            f.chosen = Some(id);
        }
        self.said = None;
        self.fill_bid();
    }

    /// The bid's line at the least that may be bid on the one chosen.
    fn fill_bid(&mut self) {
        let Some(l) = self.lot() else { return };
        (self.bid, self.bid_qty) = (least(l), if stacks() { l.it.quantity.max(1) as i32 } else { 1 });
    }

    /// The bid as it stands, within what the lot takes: each item's price, and how
    /// many.
    pub fn offer(&self) -> Option<(i64, i32, i32)> {
        let l = self.lot()?;
        let most = if l.it.p2f8 > 0 { l.it.p2f8.min(i64::from(MOST)) as i32 } else { MOST };
        let n = if stacks() { self.bid_qty.clamp(1, l.it.quantity.max(1) as i32) } else { 1 };
        Some((l.it.lot_id, self.bid.max(least(l).min(most)).min(most), n))
    }

    /// The columns by `sort`, as they are read.
    fn order_of(&self, bank: &Bank) -> Vec<usize> {
        let Some(f) = self.list() else { return Vec::new() };
        let mut v: Vec<usize> = (0..f.lots.len()).collect();
        if let Some(s) = f.sort {
            let key = |l: &Lot| match s {
                1 => l.it.item.level_req,
                2 => l.it.p2fc,
                3 => shown_bid(l),
                4 => l.it.p2f8,
                5 => Auction::find_bid(bank, l.it.lot_id).map_or(0, |b| b.0),
                _ => 0,
            };
            v.sort_by(|&a, &b| {
                let (a, b) = (&f.lots[a], &f.lots[b]);
                let name = a.it.item.name.to_lowercase().cmp(&b.it.item.name.to_lowercase());
                let by = if s == 0 { name } else { key(a).cmp(&key(b)).then(name) };
                if f.down { by.reverse() } else { by }
            });
        }
        v
    }

    pub fn sort_by(&mut self, n: usize) {
        if let Some(f) = self.found.get_mut(self.tab).filter(|_| self.history.is_none()) {
            (f.down, f.sort) = (f.sort == Some(n) && !f.down, Some(n));
            f.top = 0;
        }
    }

    /// The next lot (or thing of the bank's) chosen, `d` on.
    pub fn next(&mut self, d: i32, bank: &Bank) {
        let step = |n: usize, at: Option<usize>, top: &mut i32, most: i32| {
            let at = at.map_or(if d > 0 { -1 } else { n as i32 }, |i| i as i32);
            let to = (at + d).clamp(0, n as i32 - 1);
            let rows = n as i32 - most;
            *top = (*top).clamp((to - rows + 1).max(0), to).min(most);
            to as usize
        };
        if self.tab == SELL {
            let v = for_sale(bank, &self.find);
            if v.is_empty() {
                return;
            }
            let at = v.iter().position(|&i| Some(bank.items.items[i].inv_index) == self.item);
            let [mut top, most] = self.sell;
            let to = step(v.len(), at, &mut top, most);
            self.sell[0] = top;
            self.put(&bank.items.items[v[to]]);
            return;
        }
        let v = self.order_of(bank);
        if v.is_empty() || self.history.is_some() {
            return;
        }
        let f = &mut self.found[self.tab];
        let at = v.iter().position(|&i| Some(f.lots[i].it.lot_id) == f.chosen);
        let to = step(v.len(), at, &mut f.top, f.most);
        let id = f.lots[v[to]].it.lot_id;
        self.choose(id);
    }

    /// The bar of the list that is up moved to `top`.
    pub fn scroll_to(&mut self, top: i32) {
        let t = match (self.history, self.tab) {
            (Some(_), _) => &mut self.back[0],
            (_, SELL) => &mut self.sell[0],
            (_, t) => &mut self.found[t].top,
        };
        *t = top;
    }

    pub fn scroll(&mut self, d: i32) {
        let (top, most) = match (self.history, self.tab) {
            (Some(_), _) => (self.back[0], self.back[1]),
            (_, SELL) => (self.sell[0], self.sell[1]),
            (_, t) => (self.found[t].top, self.found[t].most),
        };
        self.scroll_to((top + d).clamp(0, most));
    }

    // ---- the form --------------------------------------------------------------

    /// A record of the bank's taken to be put up: at its value, twice that to buy it
    /// at once (`SellWnd::select`).
    pub fn put(&mut self, it: &NetItem) {
        self.settle();
        if self.item == Some(it.inv_index) {
            return;
        }
        (self.item, self.said) = (Some(it.inv_index), None);
        self.qty = if stacks() { it.quantity.max(1) as i32 } else { 1 };
        self.start = (it.item.value.clamp(1, i64::from(MOST))) as i32;
        self.buyout = self.start.saturating_mul(2).min(MOST);
    }

    /// The form's prices at `each`, to start at and to buy it for.
    pub fn price(&mut self, each: i64) {
        self.settle();
        let v = each.clamp(1, i64::from(MOST)) as i32;
        (self.start, self.buyout, self.said) = (v, v, None);
    }

    /// The form's numbers as the server takes them (`DrawSell`'s clamps): how many, the
    /// prices, the minutes; and what it costs to put them up.
    pub fn form(&self, it: &NetItem) -> ([i32; 4], i64) {
        let n = if stacks() { self.qty.clamp(1, it.quantity.max(1) as i32) } else { 1 };
        let start = self.start.clamp((it.item.value.clamp(1, i64::from(MOST))) as i32, MOST);
        let buyout = self.buyout.clamp(start, MOST);
        ([n, start, buyout, self.hours.clamp(12, 72) * 60], i64::from((start / 100).max(1)) * i64::from(n))
    }

    // ---- drawn -----------------------------------------------------------------

    /// One line of words with the glass and the x, or one of a number.
    fn line(&self, p: &mut Pane, at: [f32; 4], l: Line, shown: &str, hint: &str, now: i64) {
        let typing = self.typing == Some(l);
        let lit = p.on(at);
        p.hollow(at, lit, typing);
        if typing {
            p.typed(&self.field, at, at[0] + 5.0, "", now);
        } else {
            let y = at[1] + at[3] / 2.0 - 11.4 * 0.54;
            let (s, ink) = if shown.is_empty() { (hint, MUTED) } else { (shown, if lit { GOLD } else { WHITE }) };
            let s = p.fit(0.54, s, at[2] - 9.0);
            p.text(at[0] + 5.0, y, 0.54, ink, &s);
        }
        p.hit(at, Act::House(Do::Line(l)));
    }

    fn glass(&self, p: &mut Pane, at: [f32; 4], l: Line, shown: &str, hint: &str, now: i64) {
        let mut f = if self.typing == Some(l) { self.field.clone() } else { Field { text: shown.to_string(), ..Default::default() } };
        p.field(&mut f, at, hint, now);
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        if self.typing.is_some() && !self.field.active {
            let words = matches!(self.typing, Some(Line::Name | Line::Seller | Line::Level(_) | Line::Price(_)));
            self.settled();
            // Enter on what is looked for looks for it
            if std::mem::take(&mut self.entered) && words {
                self.want = Some(Want::Search);
            }
        }
        self.entered = false;
        let over = p.p;
        if self.open.is_some() {
            p.p = None;
        }
        // the tabs on a course of stone, the money that pays for it all beside them
        let (w, h) = (p.w, p.h);
        let words = TABS.map(String::from);
        p.rule(0.0, TAB + 0.6, w);
        p.tabs(0.0, w - 130.0, &words, self.tab);
        let x = p.coins(w - 1.0, 1.4, 0.58, s.tunar);
        p.right(x - 5.0, 2.2, 0.50, DIM, "In your bank");
        match self.tab {
            BROWSE => {
                self.filters(&mut p.part([0.0, TOP, SIDE, h - TOP]), s);
                self.lots(&mut p.part([SIDE + 9.0, TOP, w - SIDE - 9.0, h - TOP]), s);
            }
            SELL => self.stall(&mut p.part([0.0, TOP, w, h - TOP]), s),
            _ => self.lots(&mut p.part([0.0, TOP, w, h - TOP]), s),
        }
        p.p = over;
        if let Some(which) = self.open {
            self.kinds(p, which, s.kinds[which]);
        }
    }

    /// What a search asks for, down the left.
    fn filters(&mut self, p: &mut Pane, s: &Said) {
        let (picked, levels) = self.wanted();
        let mut y = 0.0;
        for (which, title) in ["Class", "Race"].into_iter().enumerate() {
            let any = picked[which] == 0;
            p.section(0.0, y, p.w - 32.0, title);
            let r = [p.w - 28.0, y + 0.6, 28.0, 12.0];
            let on = p.on(r);
            p.right(p.w - 1.0, y + 0.8, 0.50, if any { MUTED } else if on { GOLD } else { WHITE }, if any { "Any" } else { "Clear" });
            if !any {
                p.hit(r, Act::House(Do::Any(which)));
            }
            y += 14.0;
            let all = s.names[which];
            let down = all.len().div_ceil(3);
            let cw = p.w / 3.0;
            for (i, (id, name)) in all.iter().enumerate() {
                let at = [(i / down) as f32 * cw, y + (i % down) as f32 * PICK, cw - 1.0, PICK];
                let ticked = picked[which] & (1 << id) != 0;
                let on = p.on(at);
                if on {
                    p.rect(at, [0.62, 0.46, 0.21, 0.25]);
                }
                p.tick(at[0] + 1.5, at[1] + 2.3, 7.2, ticked, on);
                let s = p.fit(0.49, name, cw - 11.5);
                p.text(at[0] + 11.0, at[1] + 0.3, 0.49, if ticked { GOLD } else if on { WHITE } else { DIM }, &s);
                p.hit(at, Act::House(Do::Pick(which, *id)));
            }
            y += down as f32 * PICK + 5.0;
        }
        let label = 36.0;
        let bw = (p.w - label - 14.0) / 2.0;
        p.bold(0.0, y + 0.6, 0.54, GOLD, "Level");
        for which in 0..2 {
            let x = label + which as f32 * (bw + 14.0);
            p.stepper([x, y, 13.0, LINE], false, Act::House(Do::Step(which, -1)));
            p.stepper([x + bw - 13.0, y, 13.0, LINE], true, Act::House(Do::Step(which, 1)));
            let r = [x + 14.0, y, bw - 28.0, LINE];
            let typing = self.typing == Some(Line::Level(which));
            let lit = p.on(r);
            p.hollow(r, lit, typing);
            if typing {
                p.typed(&self.field, r, r[0] + 5.0, "", s.now);
            } else {
                p.middle(r, 0.56, if lit { GOLD } else { WHITE }, &levels[which].to_string());
            }
            p.hit(r, Act::House(Do::Line(Line::Level(which))));
        }
        p.middle([label + bw, y, 14.0, LINE], 0.50, DIM, "to");
        y += LINE + 3.0;
        p.bold(0.0, y + 0.6, 0.54, GOLD, "Price");
        for which in 0..2 {
            let v = self.prices[which];
            let shown = if v == [0, MOST][which] { String::new() } else { thousands(i64::from(v)) };
            self.line(p, [label + which as f32 * (bw + 14.0), y, bw, LINE], Line::Price(which), &shown, ["Any", "Any"][which], s.now);
        }
        p.middle([label + bw, y, 14.0, LINE], 0.50, DIM, "to");
        y += LINE + 3.0;
        let half = (p.w - 4.0) / 2.0;
        for (which, (at, any)) in [(self.slot, "Any slot"), (self.weapon, "Any weapon")].into_iter().enumerate() {
            let r = [which as f32 * (half + 4.0), y, half, LINE];
            let on = s.kinds[which].iter().skip(1).find(|k| k.0 == at);
            let clear = s.kinds[which].first().map(|k| Act::House(Do::Choose(which, k.0)));
            p.choose(r, on.map_or(any, |k| k.1.as_str()), on.is_some(), self.open == Some(which), Act::House(Do::Open(which)), clear);
            self.under[which] = [r[0], y + TOP, half, LINE];
        }
        y += LINE + 3.0;
        p.bold(0.0, y + 0.6, 0.54, GOLD, "Seller");
        self.line(p, [label, y, p.w - label, LINE], Line::Seller, &self.seller, "Anyone", s.now);
        y += LINE + 3.0;
        for (i, (word, on, act)) in [("Only what I can use", self.usable, Do::Usable), ("Ended auctions", self.ended, Do::Ended)].into_iter().enumerate() {
            let x = i as f32 * (p.w * 0.53);
            let at = [x, y, if i == 0 { p.w * 0.53 - 2.0 } else { p.w * 0.47 }, 12.4];
            let lit = p.on(at);
            p.tick(x + 1.5, y + 2.4, 7.2, on, lit);
            let word = p.fit(0.49, word, at[2] - 12.0);
            p.text(x + 11.5, y + 0.6, 0.49, if lit { GOLD } else if on { WHITE } else { DIM }, &word);
            p.hit(at, Act::House(act));
        }
        let foot = p.h - FOOT_BUTTON;
        let side = 48.0;
        let at = [0.0, foot, p.w - side - 4.0, FOOT_BUTTON];
        if matches!(self.waiting, Some((Want::Search, _))) {
            p.idle(at, "Searching...");
        } else {
            p.button(at, "Search", true, Act::House(Do::Search));
        }
        let at = [p.w - side, foot, side, FOOT_BUTTON];
        if self.narrowed() {
            p.button(at, "Reset", false, Act::House(Do::Reset));
        } else {
            p.idle(at, "Reset");
        }
    }

    /// The wear slots or the attack types, to choose one.
    fn kinds(&self, p: &mut Pane, which: usize, all: &[(i32, String)]) {
        let at = if which == 0 { self.slot } else { self.weapon };
        let choices: Vec<Choice> = all.iter().map(|(id, name)| Choice { word: name.clone(), note: String::new(), tag: String::new(), ink: None, none: false, chosen: *id == at, act: Act::House(Do::Choose(which, *id)) }).collect();
        p.choices(self.under[which], &choices, None);
    }

    /// The lots of a tab: their list, and under it what may be done with the one chosen.
    fn lots(&mut self, p: &mut Pane, s: &Said) {
        let w = p.w;
        let mut y = 0.0;
        if self.tab == BROWSE {
            let name = self.name.clone();
            const SCAN: f32 = 74.0;
            self.glass(p, [0.0, 0.0, w - SCAN - 4.0, LINE], Line::Name, &name, "Search by item name", s.now);
            let at = [w - SCAN, 0.0, SCAN, LINE];
            match s.scan {
                Some(n) => {
                    p.button(at, &format!("Stop ({})", thousands(n as i64)), false, Act::House(Do::Scan));
                }
                None if s.rest > 0 => {
                    p.idle(at, "Scanned");
                    p.hit(at, Act::House(Do::Scan));
                }
                None => {
                    p.button(at, "Scan Prices", false, Act::House(Do::Scan));
                }
            }
            y = LINE + 4.0;
        }
        let foot = p.h - FOOT_BUTTON;
        let well = [0.0, y + HEAD, w, foot - 17.0 - y - HEAD];
        if let Some(lot) = self.history {
            return self.rankings(p, y, well, lot, s);
        }
        let order = self.order_of(s.bank);
        let f = &self.found[self.tab];
        let n = order.len() as i32;
        p.well(well);
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / ROW).floor().max(1.0) as i32;
        let most = (n - rows).max(0);
        let top = f.top.clamp(0, most);
        let side = if most > 0 { 7.0 } else { 1.0 };
        let own = self.tab != BROWSE;
        // the columns after the first, each with its width
        let cols: Vec<(&str, f32)> = match self.tab {
            BROWSE => vec![("Lv", 26.0), ("Ends", 45.0), ("\tBid", 52.0), ("\tBuy Now", 56.0)],
            MINE => vec![("Lv", 30.0), ("Ends", 62.0), ("\tBid", 84.0), ("\tBuy Now", 84.0)],
            _ => vec![("Lv", 30.0), ("Ends", 58.0), ("\tBid", 76.0), ("\tBuy Now", 76.0), ("\tYour Limit", 80.0)],
        };
        let first = w - side - cols.iter().map(|c| c.1).sum::<f32>();
        let mut heads = vec![("Item", 0.0, first)];
        let mut x = first;
        for (i, &(word, cw)) in cols.iter().enumerate() {
            let last = i + 1 == cols.len();
            heads.push((word, x, if last { w - x - side + 1.0 } else { cw }));
            x += cw;
        }
        p.heads([0.0, y, w, HEAD], &heads, f.sort.unwrap_or(usize::MAX), f.down);
        for (r, (i, &k)) in order.iter().enumerate().skip(top as usize).take(rows as usize).enumerate() {
            let l = &f.lots[k];
            let ry = y0 + r as f32 * ROW;
            let at = [1.5, ry, w - 2.0 - side, ROW];
            let chosen = f.chosen == Some(l.it.lot_id);
            let on = p.row(at, i, chosen);
            let it = crate::auctionwnd::as_net_item(&l.it);
            let left = self.minutes_left(l, s.now);
            let fade = if left <= 0 { 0.6 } else { 1.0 };
            let pic = [6.0, ry + 3.4, 36.0, 13.9];
            p.item((s.icon)(&it), pic, fade);
            if it.quantity > 1 {
                let q = it.quantity.to_string();
                let qw = p.width(0.42, &q);
                p.rect([pic[0] + pic[2] - qw - 2.6, ry + ROW - 10.6, qw + 3.0, 8.4], [0.0, 0.0, 0.0, 0.72]);
                p.right(pic[0] + pic[2] - 1.0, ry + ROW - 11.4, 0.42, GOLD, &q);
            }
            let ink = if !(s.can_use)(&it) { [1.0, 0.60, 0.54, 1.0] } else if on || chosen { GOLD } else { WHITE };
            let name = p.fit(0.54, &l.it.item.name, first - 50.0);
            p.text(46.5, ry + 0.6, 0.54, ink, &name);
            let mine = Auction::find_bid3(s.bank, l.it.lot_id);
            let own_lot = is_own(l, s);
            let (under, ink) = match (self.tab, own_lot) {
                (BROWSE, true) => ("Yours".to_string(), GREEN),
                (MINE, _) => (if l.high >= 0 { if left <= 0 { "Sold" } else { "Has a bid" } } else if left <= 0 { "Not sold" } else { "No bids yet" }.to_string(), if l.high >= 0 { GREEN } else { MUTED }),
                (BIDS, _) => match (mine.is_some_and(|m| m.1 > 0), left <= 0) {
                    (true, false) => ("Winning".to_string(), GREEN),
                    (true, true) => ("Won".to_string(), GREEN),
                    (false, false) => ("Outbid".to_string(), RED),
                    (false, true) => ("Ended".to_string(), MUTED),
                },
                _ => (l.it.seller.trim().to_string(), if chosen { DIM } else { MUTED }),
            };
            let under = p.fit(0.44, &under, first - 50.0);
            p.text(46.5, ry + 10.6, 0.44, ink, &under);
            let mut x = first;
            for (c, &(_, cw)) in cols.iter().enumerate() {
                let end = x + cw - 5.0;
                match c {
                    0 => p.text(x + 5.0, ry + 4.4, 0.51, DIM, &l.it.item.level_req.max(1).to_string()),
                    1 => {
                        let (t, ink) = time_left(left);
                        p.text(x + 5.0, ry + 4.4, 0.51, ink, &t);
                    }
                    2 => {
                        p.right(end, ry + 0.8, 0.52, WHITE, &thousands(shown_bid(l)));
                        let word = if l.high < 0 { "no bids" } else if left <= 0 { "sold for" } else if l.lead == s.me.0 && l.lead != 0 { "yours" } else { "high bid" };
                        p.right(end, ry + 10.6, 0.44, if word == "yours" { GREEN } else { MUTED }, word);
                    }
                    3 if l.it.p2f8 > 0 => {
                        let each = stacks() && l.it.quantity > 1;
                        p.right(end, ry + if each { 0.8 } else { 4.4 }, 0.52, GOLD, &thousands(l.it.p2f8));
                        if each {
                            p.right(end, ry + 10.6, 0.44, MUTED, "each");
                        }
                    }
                    4 => {
                        if let Some((a, held, _)) = mine {
                            p.right(end, ry + 0.8, 0.52, WHITE, &thousands(a));
                            p.right(end, ry + 10.6, 0.44, MUTED, &format!("{} held", thousands(held)));
                        }
                    }
                    _ => {}
                }
                x += cw;
            }
            p.hit(at, Act::House(Do::Lot(l.it.lot_id)));
        }
        let waiting = self.waiting.is_some_and(|w| !matches!(w.0, Want::History(_))) || self.want.is_some();
        if order.is_empty() {
            let said = match (self.tab, waiting) {
                (_, true) => "Asking the auction house...",
                (MINE, _) => "You have nothing up for auction. Sell puts something up.",
                (BIDS, _) => "You have no bids. Find something under Browse.",
                (_, _) if f.asked => "Nothing found. Try fewer picks, or Reset.",
                _ => "Pick what you are after, then Search.",
            };
            p.empty(well, said);
        }
        p.scroll(w - 5.5, y0, room, rows, n, top);
        // said of the one chosen, or of them all
        let lot = self.lot().cloned();
        let left = lot.as_ref().map_or(1, |l| self.minutes_left(l, s.now));
        let own_lot = lot.as_ref().is_some_and(|l| is_own(l, s));
        let may = lot.is_some() && left > 0 && !own_lot;
        let many = lot.as_ref().is_some_and(|l| stacks() && l.it.quantity > 1);
        let (line, ink) = if s.busy {
            ("Asking the auction house...".to_string(), DIM)
        } else if let Some((t, ink)) = &self.said {
            (t.clone(), *ink)
        } else if let Some(l) = &lot {
            let held = Auction::find_bid3(s.bank, l.it.lot_id);
            let each = if many { " each" } else { "" };
            if left <= 0 {
                ("This auction has ended.".to_string(), DIM)
            } else if own_lot {
                ("This is your own auction.".to_string(), DIM)
            } else if held.is_some_and(|b| b.1 > 0) {
                (format!("You are winning. Your limit is {}{each}.", thousands(held.unwrap_or_default().0)), GREEN)
            } else if held.is_some() {
                (format!("You were outbid. Bid at least {}{each}.", thousands(i64::from(least(l)))), RED)
            } else {
                (format!("Bid at least {}{each}{}", thousands(i64::from(least(l))), if l.it.p2f8 > 0 { ", or buy it now." } else { "." }), DIM)
            }
        } else if n > 0 {
            let more = if f.more { "+" } else { "" };
            (format!("{n}{more} {}. Pick one to bid on it or buy it.", if n == 1 { "auction" } else { "auctions" }), DIM)
        } else {
            (String::new(), DIM)
        };
        let ly = foot - 14.0;
        let mut line_w = w - 8.0;
        if self.tab == BROWSE && f.more && !waiting {
            let word = "Show more";
            let ww = p.width(0.50, word);
            let r = [w - ww - 8.0, ly, ww + 6.0, 12.0];
            let on = p.on(r);
            p.right(w - 5.0, ly + 0.2, 0.50, if on { WHITE } else { GOLD }, word);
            p.hit(r, Act::House(Do::More));
            line_w -= ww + 10.0;
        }
        let line = p.fit(0.50, &line, line_w);
        p.text(1.0, ly + 0.2, 0.50, ink, &line);
        // what may be done
        let b = |p: &mut Pane, at: [f32; 4], word: &str, first: bool, act: Option<Do>| match act {
            Some(a) => {
                p.button(at, word, first, Act::House(a));
            }
            None => p.idle(at, word),
        };
        b(p, [0.0, foot, 62.0, FOOT_BUTTON], "Bid History", false, lot.as_ref().map(|_| Do::History));
        if own {
            b(p, [66.0, foot, 54.0, FOOT_BUTTON], "Refresh", false, (!waiting).then_some(Do::Again));
        }
        if self.tab != MINE {
            let end = w - 6.0;
            let may = may && !s.busy;
            b(p, [end - 58.0, foot, 58.0, FOOT_BUTTON], "Buy Now", true, lot.as_ref().filter(|l| may && l.it.p2f8 > 0).map(|_| Do::Buy));
            b(p, [end - 122.0, foot, 60.0, FOOT_BUTTON], "Place Bid", false, may.then_some(Do::Bid));
            let at = [end - 192.0, foot, 66.0, FOOT_BUTTON];
            if let (Some((_, bid, qty)), true) = (self.offer(), may) {
                self.line(p, at, Line::Bid, &thousands(i64::from(bid)), "", s.now);
                if many {
                    p.right(at[0] - 3.0, foot + 2.0, 0.50, DIM, "at");
                    self.line(p, [at[0] - 42.0, foot, 27.0, FOOT_BUTTON], Line::BidQty, &qty.to_string(), "", s.now);
                } else {
                    p.right(at[0] - 5.0, foot + 2.0, 0.50, DIM, "Your bid");
                }
            } else {
                p.rect(at, [0.0, 0.0, 0.0, 0.34]);
            }
        }
        let f = &mut self.found[self.tab];
        (f.top, f.most) = (top, most);
    }

    /// Who has bid on a lot, in place of the list.
    fn rankings(&mut self, p: &mut Pane, y: f32, well: [f32; 4], lot: i64, s: &Said) {
        let w = p.w;
        let many = stacks() && self.lot_by(lot).is_some_and(|l| l.it.quantity > 1);
        let (a, b) = (w * 0.5, w * 0.72);
        if many {
            p.heads([0.0, y, w, HEAD], &[("Bidder", 0.0, a), ("How Many", a, b - a), ("\tBid", b, w - b)], usize::MAX, false);
        } else {
            p.heads([0.0, y, w, HEAD], &[("Bidder", 0.0, b), ("\tBid", b, w - b)], usize::MAX, false);
        }
        p.well(well);
        const R: f32 = 15.5;
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / R).floor().max(1.0) as i32;
        let n = self.bidders.len() as i32;
        self.back[1] = (n - rows).max(0);
        self.back[0] = self.back[0].clamp(0, self.back[1]);
        let side = if self.back[1] > 0 { 7.0 } else { 1.0 };
        for (r, (i, (name, count, bid))) in self.bidders.iter().enumerate().skip(self.back[0] as usize).take(rows as usize).enumerate() {
            let ry = y0 + r as f32 * R;
            p.row([1.5, ry, w - 2.0 - side, R], i, false);
            let mine = name.eq_ignore_ascii_case(s.me.1);
            let name = p.fit(0.55, name, a - 10.0);
            p.text(6.5, ry + 1.4, 0.55, if mine { GREEN } else if i == 0 { GOLD } else { WHITE }, &name);
            if many {
                p.text(a + 5.0, ry + 1.6, 0.53, DIM, &count.to_string());
            }
            p.right(w - side - 6.0, ry + 1.6, 0.53, WHITE, &thousands(*bid));
        }
        if n == 0 {
            p.empty(well, "No one has bid on it yet.");
        }
        p.scroll(w - 5.5, y0, room, rows, n, self.back[0]);
        let foot = p.h - FOOT_BUTTON;
        let name = self.lot_by(lot).map_or(String::new(), |l| l.it.item.name.clone());
        let line = p.fit(0.50, &format!("Bids on {name}, the highest first."), w - 8.0);
        p.text(1.0, foot - 13.8, 0.50, DIM, &line);
        p.button([0.0, foot, 44.0, FOOT_BUTTON], "Back", false, Act::House(Do::Back));
    }

    /// The bank's things at the left, the form for the one taken at the right.
    fn stall(&mut self, p: &mut Pane, s: &Said) {
        let lw = (p.w * 0.47).floor();
        let find = self.find.clone();
        self.glass(p, [0.0, 0.0, lw, LINE], Line::Find, &find, "Search your bank", s.now);
        let words = if self.typing == Some(Line::Find) { self.field.text.clone() } else { find };
        let all = for_sale(s.bank, &words);
        let well = [0.0, LINE + 4.0, lw, p.h - LINE - 4.0];
        p.well(well);
        const R: f32 = 18.0;
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / R).floor().max(1.0) as i32;
        let n = all.len() as i32;
        self.sell[1] = (n - rows).max(0);
        self.sell[0] = self.sell[0].clamp(0, self.sell[1]);
        let side = if self.sell[1] > 0 { 7.0 } else { 1.0 };
        for (r, (i, &k)) in all.iter().enumerate().skip(self.sell[0] as usize).take(rows as usize).enumerate() {
            let it = &s.bank.items.items[k];
            let ry = y0 + r as f32 * R;
            let at = [1.5, ry, lw - 2.0 - side, R];
            let chosen = self.item == Some(it.inv_index);
            let on = p.row(at, i, chosen);
            p.item((s.icon)(it), [6.0, ry + 2.4, 34.0, 13.1], 1.0);
            let qty = if it.quantity > 1 { format!("x{}", it.quantity) } else { String::new() };
            let qw = p.width(0.52, &qty);
            let name = p.fit(0.55, &it.item.name, lw - side - 54.0 - qw);
            p.text(44.5, ry + 2.6, 0.55, if on || chosen { GOLD } else { WHITE }, &name);
            p.right(lw - side - 6.0, ry + 2.9, 0.52, DIM, &qty);
            p.hit(at, Act::House(Do::Item(it.inv_index)));
        }
        if n == 0 {
            p.empty(well, if words.trim().is_empty() { "Nothing in your bank can be auctioned. Put something in it first." } else { "Nothing by that name in your bank." });
        }
        p.scroll(lw - 5.5, y0, room, rows, n, self.sell[0]);
        let mut form = p.part([lw + 11.0, 0.0, p.w - lw - 11.0, p.h]);
        self.form_side(&mut form, s);
    }

    fn form_side(&mut self, p: &mut Pane, s: &Said) {
        let (w, h) = (p.w, p.h);
        let foot = h - FOOT_BUTTON;
        let taken = self.item.and_then(|id| s.bank.items.items.iter().find(|i| i.inv_index == id)).filter(|i| can_sell(i));
        let Some(it) = taken else {
            self.item = None;
            p.well([0.0, 0.0, w, h]);
            // what was just put up, or how it goes
            match &self.said {
                Some((t, ink)) if !s.busy => {
                    for (i, l) in p.wrap(0.58, t, w - 30.0).iter().enumerate() {
                        p.center(w / 2.0, h * 0.34 + i as f32 * 14.0, 0.58, *ink, l);
                    }
                    p.center(w / 2.0, h * 0.34 + 62.0, 0.52, MUTED, "Pick something else to put up another.");
                }
                _ => p.empty([0.0, 0.0, w, h], "Pick something from your bank to put it up for auction."),
            }
            return;
        };
        let ([n, start, buyout, _], fee) = self.form(it);
        let many = stacks() && it.quantity > 1;
        // the thing itself
        let pic = [0.0, 1.0, 60.0, 25.6];
        p.slot(pic, false);
        p.item((s.icon)(it), [4.0, 3.4, 52.0, 20.1], 1.0);
        let name = p.fit_bold(0.66, &it.item.name, w - 70.0);
        p.bold(67.0, 0.0, 0.66, GOLD, &name);
        let worth = format!("Worth {} tunar{}", thousands(it.item.value), if it.quantity > 1 { " each" } else { "" });
        p.text(67.5, 13.6, 0.50, DIM, &worth);
        p.rule(0.0, 32.0, w);
        let label = 86.0;
        let (mut y, step) = (39.0, LINE + 6.0);
        let row = |p: &mut Pane, y: f32, word: &str| p.bold(0.0, y + 0.6, 0.54, GOLD, word);
        if many {
            row(p, y, "How many");
            p.stepper([label, y, 13.0, LINE], false, Act::House(Do::Count(-1)));
            self.line(p, [label + 14.0, y, 40.0, LINE], Line::Qty, &n.to_string(), "", s.now);
            p.stepper([label + 55.0, y, 13.0, LINE], true, Act::House(Do::Count(1)));
            p.text(label + 75.0, y + 1.6, 0.52, DIM, &format!("of {}", it.quantity));
            y += step;
        }
        let each = if many { " each" } else { "" };
        // what others ask for it
        row(p, y, "Lowest on AH");
        let price = s.price.filter(|p| p.count > 0);
        let (words, ink) = match (price, s.price) {
            (Some(a), _) => (format!("{}{each}", thousands(a.low)), WHITE),
            (None, _) if s.looking => ("Looking it up...".to_string(), DIM),
            (None, Some(a)) if a.low > 0 => (format!("None now, last {}", thousands(a.low)), DIM),
            (None, Some(_)) => ("None are up".to_string(), DIM),
            (None, None) => ("Not known".to_string(), DIM),
        };
        let words = p.fit(0.56, &words, if price.is_some() { w - label - 104.0 } else { w - label });
        p.text(label, y + 1.2, 0.56, ink, &words);
        if price.is_some() {
            p.button([w - 100.0, y, 40.0, LINE], "Match", false, Act::House(Do::Match(false)));
            p.button([w - 57.0, y, 51.0, LINE], "Undercut", false, Act::House(Do::Match(true)));
        }
        y += step;
        for (word, l, v) in [("Starting bid", Line::Start, start), ("Buy now", Line::Buyout, buyout)] {
            row(p, y, word);
            self.line(p, [label, y, 92.0, LINE], l, &thousands(i64::from(v)), "", s.now);
            p.text(label + 97.0, y + 1.6, 0.52, DIM, &format!("tunar{each}"));
            y += step;
        }
        row(p, y, "Lasts");
        let cw = ((w - label - 6.0) / 4.0).min(40.0);
        for (i, hours) in [12, 24, 48, 72].into_iter().enumerate() {
            let word = if hours < 48 { format!("{hours}h") } else { format!("{} days", hours / 24) };
            p.button([label + i as f32 * (cw + 2.0), y, cw, LINE], &word, self.hours == hours, Act::House(Do::Hours(hours)));
        }
        y += step + 1.0;
        p.rule(0.0, y, w);
        y += 6.0;
        p.coins(w - 1.0, y - 0.8, 0.56, fee);
        p.text(0.0, y, 0.52, DIM, "Listing fee, paid now from your bank");
        y += 14.0;
        if !stacks() && it.quantity > 1 {
            p.text(0.0, y, 0.52, DIM, &format!("All {} go together, at these prices.", it.quantity));
            y += 14.0;
        } else if many && n > 1 {
            p.text(0.0, y, 0.52, DIM, &format!("All {n} at Buy now come to {}.", thousands(i64::from(buyout) * i64::from(n))));
            y += 14.0;
        }
        // what there is to know of its price
        let about = match price {
            Some(a) if it.item.value > a.low => (format!("The auction house takes no less than {} for this.", thousands(it.item.value)), AMBER),
            Some(a) if a.odd() => (format!("That is far under the rest: most are about {}. It may be a mistake.", thousands(a.mid)), AMBER),
            Some(a) => (format!("{} {} up, seen {}.", a.count, if a.count == 1 { "other is" } else { "others are" }, ago(s.wall - a.seen)), DIM),
            None => (String::new(), DIM),
        };
        // why not, or what the server said
        let short = s.tunar < fee;
        let (line, ink) = if s.busy {
            ("Asking the auction house...", DIM)
        } else if let Some((t, ink)) = &self.said {
            (t.as_str(), *ink)
        } else if !s.banker {
            ("Selling needs a banker. Talk to one, then come back here.", AMBER)
        } else if short {
            ("Your bank does not hold enough for the fee.", RED)
        } else {
            ("", DIM)
        };
        for l in p.wrap(0.52, &about.0, w - 4.0).iter().take(2) {
            p.text(0.0, y, 0.52, about.1, l);
            y += 12.2;
        }
        for (i, l) in p.wrap(0.52, line, w - 4.0).iter().take(3).enumerate() {
            p.text(0.0, y + 3.0 + i as f32 * 12.2, 0.52, ink, l);
        }
        let at = [w - 126.0, foot, 120.0, FOOT_BUTTON];
        if s.banker && !short && !s.busy {
            p.button(at, "Put Up for Auction", true, Act::House(Do::PutUp));
        } else {
            p.idle(at, "Put Up for Auction");
        }
    }
}

/// All there is with `words` in its name (none: whatever its name), at any level the
/// server has, still up.
pub fn everything(words: &str) -> Query {
    let top = crate::s2::get().auction_max_level.max(1);
    House { name: words.to_string(), levels: [1, top], top_level: top, ..Default::default() }.query()
}

/// The ids of the player's own auctions, or of those they have bid on.
fn ids(bank: &Bank, tab: usize) -> Vec<i64> {
    let mut v: Vec<i64> = if tab == MINE { bank.lots.iter().map(|l| l.lot_id).collect() } else { bank.bids.iter().map(|b| b.auction_id).collect() };
    // the newest first, and one asked about once
    v.sort_by_key(|&i| std::cmp::Reverse(i));
    v.dedup();
    v
}

/// What of the bank's may be put up, by its place there: not what is locked.
pub fn for_sale(bank: &Bank, words: &str) -> Vec<usize> {
    let mut v: Vec<usize> = bank.items.items.iter().enumerate().filter(|(_, i)| can_sell(i) && !crate::extras::marks::locked(i) && crate::extras::field::keeps(words, &i.item.name)).map(|(k, _)| k).collect();
    v.sort_by_key(|&k| bank.items.items[k].item.name.to_lowercase());
    v
}

fn is_own(l: &Lot, s: &Said) -> bool {
    s.bank.lots.iter().any(|o| o.lot_id == l.it.lot_id) || (!s.me.1.is_empty() && l.it.seller.trim().eq_ignore_ascii_case(s.me.1))
}

/// The bid a lot shows: the high one, or where it starts.
fn shown_bid(l: &Lot) -> i64 {
    if l.high >= 0 { l.high } else { l.it.p2f4 }
}

/// The least that may be bid on it: the page's own figure, never under where it
/// starts; from a server that has the disc's rules alone, over the high bid.
pub fn least(l: &Lot) -> i32 {
    let over = if !crate::live::features().live() && l.next <= 0 && l.high >= 0 { l.high + 1 } else { 0 };
    l.it.p2f4.max(l.next).max(over).clamp(1, i64::from(MOST)) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use net::dump::{Bid, Item};

    fn lot(id: i64, name: &str, start: i64, buyout: i64, ends: i64) -> AuctionItem {
        AuctionItem { lot_id: id, quantity: 1, p2f4: start, p2f8: buyout, p2fc: ends, seller: "Tolvan".into(), item: Item { name: name.into(), rent: 1, ..Default::default() }, ..Default::default() }
    }

    /// A page as it comes: `n` lots under `from`.
    fn page(a: &mut Auction, from: i64, n: i64) {
        a.results = (0..n).map(|i| lot(from - i, &format!("Thing {}", (from - i) % 7), 100, 300, 500)).collect();
        a.cols = [vec![0; n as usize], vec![-1; n as usize], vec![100; n as usize]];
        (a.minutes, a.arrived, a.p7860) = (440, 0, 0);
    }

    fn house() -> House {
        crate::settings::testing::reset(false);
        let mut h = House::default();
        h.who([3, 2, 35]);
        h
    }

    /// Several classes and races at once, nothing picked anything; Only What I Can Use
    /// the player's own, and still picked once one is changed.
    #[test]
    fn what_is_picked_is_what_is_asked_for() {
        let all: Vec<(i32, String)> = (0..5).map(|i| (i, i.to_string())).collect();
        let mut h = house();
        let q = h.query();
        assert_eq!((q.kind, q.p9c, q.pa0, q.pa4, q.pbc), (0, u32::MAX, u32::MAX, 1, true));
        assert!(!h.narrowed());
        h.pick(0, 1, &all);
        h.pick(0, 4, &all);
        h.pick(1, 2, &all);
        (h.slot, h.weapon) = (12, 1);
        h.type_in(Line::Name);
        h.field.text = " bow ".into();
        h.type_in(Line::Price(1));
        h.field.text = "1,500".into();
        h.settle();
        let q = h.query();
        assert_eq!((q.kind, q.p9c, q.pa0, q.text.as_str(), q.pac, q.pb0, q.pb4, q.pb8), (31, 0b10010, 0b100, "bow", 0, 1500, 12, 1));
        assert!(h.narrowed());
        h.type_in(Line::Price(0));
        h.field.text = "2000".into();
        h.settle();
        assert_eq!(h.prices, [2000, 2000], "the most goes up with the least");
        h.type_in(Line::Price(1));
        h.settle();
        assert_eq!(h.prices, [2000, MOST], "nothing typed: no limit");
        h.usable = true;
        let q = h.query();
        assert_eq!((q.p9c, q.pa0, q.pa4, q.pa8), (1 << 3, 1 << 2, 1, 35));
        h.pick(0, 1, &all);
        assert!(!h.usable && h.picked == [0b1010, 0b100] && h.levels == [1, 35]);
        h.reset();
        assert!(!h.narrowed());
    }

    /// The pages of a search come one after another into one list until one is short,
    /// or as many as are asked for at once.
    #[test]
    fn a_searchs_pages_are_one_list() {
        let (mut h, mut a, bank) = (house(), Auction::new(), Bank::default());
        h.begin(BROWSE);
        assert!(h.ask(&mut a, &bank, false, 0).is_none(), "not while the bank waits for something");
        assert!(h.ask(&mut a, &bank, true, 0).is_some());
        assert!(h.ask(&mut a, &bank, true, 10).is_none(), "one at a time");
        page(&mut a, 1000, 20);
        h.page(&a);
        assert!(h.found[0].more && h.ask(&mut a, &bank, true, 20).is_some(), "the next at once");
        page(&mut a, 980, 7);
        h.page(&a);
        assert_eq!((h.found[0].lots.len(), h.found[0].more, h.want), (27, false, None));
        // more than are asked for at once wait to be told
        h.want = Some(Want::Search);
        for k in 0..PAGES {
            assert!(h.ask(&mut a, &bank, true, 30).is_some(), "page {k}");
            page(&mut a, 1000 - 20 * i64::from(k), 20);
            h.page(&a);
        }
        assert_eq!((h.found[0].lots.len(), h.found[0].more, h.want), (100, true, None));
        h.go_on();
        assert!(h.ask(&mut a, &bank, true, 40).is_some());
        // the page before again, as a server gives at the end: that is all
        page(&mut a, 920, 20);
        h.page(&a);
        assert_eq!((h.found[0].lots.len(), h.found[0].more), (100, false));
        // an answer that never comes
        h.want = Some(Want::Search);
        h.ask(&mut a, &bank, true, 100);
        assert!(h.ask(&mut a, &bank, true, 100 + WAIT).is_none() && h.waiting.is_none() && h.said.is_some());
    }

    /// A column's order goes both ways; the arrows go down the list as it is shown.
    #[test]
    fn the_list_has_the_order_its_heading_gives() {
        let (mut h, bank) = (house(), Bank::default());
        h.found[0].lots = [("Bow", 300, 5), ("Axe", 100, 9), ("Club", 200, 1)].iter().enumerate().map(|(i, &(n, b, e))| Lot { it: lot(i as i64, n, b, b * 2, e), high: -1, ..Default::default() }).collect();
        let names = |h: &House| h.order_of(&bank).iter().map(|&i| h.found[0].lots[i].it.item.name.clone()).collect::<Vec<_>>().join(" ");
        assert_eq!(names(&h), "Bow Axe Club", "as it came");
        h.sort_by(3);
        assert_eq!(names(&h), "Axe Club Bow");
        h.sort_by(3);
        assert_eq!(names(&h), "Bow Club Axe");
        h.sort_by(2);
        assert_eq!(names(&h), "Club Bow Axe");
        h.next(1, &bank);
        h.next(1, &bank);
        assert_eq!(h.lot().unwrap().it.item.name, "Bow");
        assert_eq!(h.bid, 300, "the least it takes");
        h.next(9, &bank);
        assert_eq!(h.lot().unwrap().it.item.name, "Axe");
    }

    /// A bid is never under the least nor over what buys it; a lot that changes shows
    /// it.
    #[test]
    fn a_bid_is_what_the_lot_takes() {
        let mut h = house();
        h.found[0].lots = vec![Lot { it: lot(7, "Bow", 100, 300, 500), high: 120, next: 121, lead: 9 }];
        h.choose(7);
        assert_eq!(h.offer(), Some((7, 121, 1)));
        h.type_in(Line::Bid);
        h.field.text = "5".into();
        h.settle();
        assert_eq!(h.offer(), Some((7, 121, 1)));
        h.type_in(Line::Bid);
        h.field.text = "99999".into();
        h.settle();
        assert_eq!(h.offer(), Some((7, 300, 1)));
        h.bid = 121;
        h.changed(&Lot { it: lot(7, "Bow", 100, 300, 500), high: 200, next: 201, lead: 9 });
        assert_eq!((h.lot().unwrap().high, h.offer().unwrap().1), (200, 201));
    }

    /// The form opens at what the thing is worth, and costs a hundredth of that.
    #[test]
    fn the_form_keeps_to_what_the_server_takes() {
        let mut h = house();
        let it = NetItem { quantity: 1, inv_index: 5, item: Item { name: "Bow".into(), value: 900, rent: 1, ..Default::default() }, ..Default::default() };
        h.put(&it);
        assert_eq!(h.form(&it), ([1, 900, 1800, 1440], 9));
        (h.start, h.buyout, h.hours) = (1, 2, 500);
        assert_eq!(h.form(&it), ([1, 900, 900, 72 * 60], 9), "never under its worth");
        let v = |w: &NetItem, words: &str| for_sale(&Bank { items: net::dump::ItemList { p04: 0, items: vec![w.clone()] }, ..Default::default() }, words).len();
        assert_eq!((v(&it, ""), v(&it, "bo"), v(&it, "axe")), (1, 1, 0));
        let mut no = it.clone();
        no.item.no_trade = 1;
        assert_eq!(v(&no, ""), 0);
    }

    /// The player's own are asked about again as one is added; none are not asked for.
    #[test]
    fn my_own_are_asked_about_as_they_change() {
        let (mut h, mut a, mut bank) = (house(), Auction::new(), Bank::default());
        h.begin(BIDS);
        assert!(h.ask(&mut a, &bank, true, 0).is_none() && h.found[BIDS].asked, "none: nothing to ask");
        bank.bids.push(Bid { auction_id: 12, ..Default::default() });
        assert!(h.ask(&mut a, &bank, true, 1).is_some());
        page(&mut a, 12, 1);
        h.page(&a);
        assert_eq!(h.found[BIDS].lots.len(), 1);
        assert!(h.ask(&mut a, &bank, true, 2).is_none(), "once");
    }

    #[test]
    fn words_and_times_read_well() {
        assert_eq!((tidy("PRIMARY"), tidy("1HS"), tidy("LEFT EAR"), tidy("Held"), tidy("2HAND")), ("Primary".into(), "1HS".into(), "Left Ear".into(), "Held".into(), "2 Hand".into()));
        let t = |m| time_left(m).0;
        assert_eq!([t(0), t(59), t(61), t(1440 * 2 + 65)], ["Ended", "59m", "1h 1m", "2d 1h"]);
    }
}

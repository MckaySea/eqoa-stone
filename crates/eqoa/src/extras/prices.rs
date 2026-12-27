//! What things go for at the auction house: the lowest price each was up at when it was
//! last seen, kept by the server and said wherever an item is pointed at. It is learnt
//! from every page of a search that comes, from a scan of all there is, a page at a time
//! (`Scan`, whether the auction house's window is up or not), and from a look at one
//! thing's own auctions as it is about to be put up.
//!
//! A scan asks nothing a search does not: the same request, one page after another, each
//! only once the last is answered and a moment has gone by.

use crate::auction::{Auction, Query};
use crate::extras::shelf::thousands;
use net::dump::AuctionItem;
use std::collections::{HashMap, HashSet};

pub const FILE: &str = "prices.opt";

/// The first page number of a scan's own, far from the window's.
const PAGES: i32 = 1 << 24;
/// A scan's wait between an answer and the next page.
const PAUSE: i64 = 350;
/// An answer that does not come is asked for once more, then given up.
const WAIT: i64 = 12_000;
/// How long until a scan may be asked for again.
pub const AGAIN: i64 = 60_000;
/// The most pages of a scan, and of a look at one thing.
const MOST: i32 = 1000;
const LOOK: i32 = 5;
/// A price seen so lately (seconds) is not looked up again.
const FRESH: i64 = 45;

/// What a thing went for: each one's Buy Now price.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Price {
    /// the lowest, 0 where none has been seen, and the middle one
    pub low: i64,
    pub mid: i64,
    /// how many were up, 0 for none (and `low` what it was before)
    pub count: u32,
    /// when, in seconds since 1970
    pub seen: i64,
}

impl Price {
    /// The lowest is so far under the others that it may be a mistake.
    pub fn odd(&self) -> bool {
        self.count >= 3 && self.low > 0 && self.mid >= self.low * 2
    }

    /// A little under the lowest: a hundredth, or one.
    pub fn under(&self) -> i64 {
        (self.low - (self.low / 100).max(1)).max(1)
    }
}

/// One of a lot's Buy Now price; none for one that is only bid on.
fn each(l: &AuctionItem, stacks: bool) -> Option<i64> {
    let n = if stacks { 1 } else { l.quantity.max(1) };
    (l.p2f8 > 0).then(|| (l.p2f8 + n - 1) / n)
}

/// Lots read together, each once.
#[derive(Clone, Debug, Default)]
pub struct Sheaf {
    ids: HashSet<i64>,
    names: HashMap<String, Vec<i64>>,
}

impl Sheaf {
    /// `lots` added but for those that are the player's (`mine`); how many are new.
    pub fn add(&mut self, lots: &[AuctionItem], stacks: bool, mine: &dyn Fn(&AuctionItem) -> bool) -> usize {
        let had = self.ids.len();
        for l in lots {
            if self.ids.insert(l.lot_id) && !mine(l) {
                self.names.entry(key(&l.item.name)).or_default().extend(each(l, stacks));
            }
        }
        self.ids.len() - had
    }

    pub fn lots(&self) -> usize {
        self.ids.len()
    }
}

/// How much of what is up a sheaf is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whole<'a> {
    /// all of it
    All,
    /// all with these words in their name
    Named(&'a str),
    /// some of it: a price of its is only known to be no higher
    Part,
}

fn key(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The prices of the server that is played on.
#[derive(Default)]
pub struct Book {
    server: Option<String>,
    known: HashMap<String, Price>,
    /// when all of it was last read, and how many lots that was
    pub scanned: Option<(i64, u32)>,
    dirty: bool,
}

impl Book {
    /// The server played on is `server`: its prices read.
    pub fn at(&mut self, server: &str) {
        if self.server.as_deref() == Some(server) {
            return;
        }
        self.keep();
        *self = Book { server: Some(server.to_string()), ..Default::default() };
        self.read(&read_file());
    }

    fn read(&mut self, text: &str) {
        let Some(me) = self.server.clone() else { return };
        for f in text.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|f| f.first() == Some(&me.as_str())) {
            let n = |i: usize| f.get(i).and_then(|v| v.parse::<i64>().ok()).filter(|v| *v >= 0);
            match (f.get(1), n(2), n(3), n(4), n(5)) {
                (Some(&""), Some(at), Some(lots), ..) => self.scanned = Some((at, lots as u32)),
                (Some(name), Some(low), Some(mid), Some(count), Some(seen)) => {
                    self.known.insert(name.to_string(), Price { low, mid, count: count as u32, seen });
                }
                _ => {}
            }
        }
    }

    /// The file with this server's lines as they are now, the others' as they were.
    fn text(&self, was: &str) -> String {
        let Some(me) = &self.server else { return was.to_string() };
        let mut out: String = was.lines().filter(|l| !l.trim().is_empty() && l.split('\t').next() != Some(me.as_str())).map(|l| format!("{l}\n")).collect();
        if let Some((at, lots)) = self.scanned {
            out += &format!("{me}\t\t{at}\t{lots}\n");
        }
        let mut all: Vec<_> = self.known.iter().collect();
        all.sort_by_key(|a| a.0);
        for (name, p) in all {
            out += &format!("{me}\t{name}\t{}\t{}\t{}\t{}\n", p.low, p.mid, p.count, p.seen);
        }
        out
    }

    /// Kept, where there is something new.
    pub fn keep(&mut self) {
        if self.server.is_none() || !std::mem::take(&mut self.dirty) {
            return;
        }
        if let Err(e) = crate::settings::store_write(FILE, self.text(&read_file()).as_bytes()) {
            crate::say(&format!("the auction house's prices were not kept: {e}"));
        }
    }

    /// What was read at `now` (seconds) taken up.
    pub fn take(&mut self, s: &Sheaf, whole: Whole, now: i64) {
        self.dirty = true;
        for (name, all) in &s.names {
            let mut v = all.clone();
            v.sort_unstable();
            let p = self.known.entry(name.clone()).or_default();
            let new = match v.first() {
                Some(&low) => Price { low, mid: v[v.len() / 2], count: v.len() as u32, seen: now },
                None => Price { count: 0, seen: now, ..*p },
            };
            // of some of them only a lower price says anything
            if whole != Whole::Part || (new.count > 0 && (p.count == 0 || new.low < p.low)) {
                *p = if whole == Whole::Part { Price { count: new.count.max(p.count), mid: new.mid.max(p.mid), ..new } } else { new };
            }
        }
        // what was there and is not now
        let gone = |name: &str| match whole {
            Whole::All => true,
            Whole::Named(w) => name.contains(&key(w)),
            Whole::Part => false,
        };
        for (_, p) in self.known.iter_mut().filter(|(n, _)| !s.names.contains_key(*n) && gone(n)) {
            (p.count, p.seen) = (0, now);
        }
        match whole {
            Whole::All => self.scanned = Some((now, s.lots() as u32)),
            Whole::Named(w) => {
                self.known.entry(key(w)).or_insert(Price { seen: now, ..Default::default() });
            }
            Whole::Part => {}
        }
        self.known.retain(|_, p| p.seen > 0);
    }

    pub fn of(&self, name: &str) -> Option<Price> {
        self.known.get(&key(name)).copied()
    }

    /// What is said of `name` where it is pointed at: its lowest price, then how many there
    /// were and when; that there was none; nothing where nothing is known.
    pub fn told(&self, name: &str, stacks: bool, now: i64) -> Vec<(String, bool)> {
        let each = if stacks { " each" } else { "" };
        let p = match (self.of(name), self.scanned) {
            (Some(p), _) => p,
            (None, Some((at, _))) => Price { seen: at, ..Default::default() },
            (None, None) => return Vec::new(),
        };
        if p.count > 0 {
            vec![(format!("Lowest on AH: {}{each}", thousands(p.low)), true), (format!("{} listed, {}", p.count, ago(now - p.seen)), false)]
        } else if p.low > 0 {
            vec![("None on the AH now".into(), true), (format!("Last seen at {}{each}", thousands(p.low)), false)]
        } else {
            vec![(format!("None on the AH, {}", ago(now - p.seen)), false)]
        }
    }
}

fn read_file() -> String {
    crate::settings::store_read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// The clock on the wall, in seconds since 1970.
pub fn clock() -> i64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// So many seconds ago, in as few words as say it.
pub fn ago(s: i64) -> String {
    match s {
        ..90 => "just now".into(),
        90..3600 => format!("{}m ago", s / 60),
        3600..86_400 => format!("{}h ago", s / 3600),
        _ => format!("{}d ago", s / 86_400),
    }
}

/// Pages being read, one after another.
struct Job {
    query: Query,
    /// the one thing looked up, of a look
    name: Option<String>,
    last: i64,
    size: usize,
    pages: i32,
    sheaf: Sheaf,
    again: bool,
}

impl Job {
    fn new(query: Query, name: Option<String>) -> Job {
        Job { query, name, last: -1, size: 0, pages: 0, sheaf: Sheaf::default(), again: false }
    }
}

/// What came of a scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Done {
    /// all of it: so many lots
    All(usize),
    /// the auction house stopped answering after so many
    Short(usize),
}

pub struct Scan {
    a: Auction,
    full: Option<Job>,
    look: Option<Job>,
    /// what is waited for: a look's page, and since when
    waiting: Option<(bool, i64)>,
    /// when the last page came, and when a scan ended
    came: i64,
    ended: Option<i64>,
    pub done: Option<Done>,
}

impl Default for Scan {
    fn default() -> Self {
        Scan { a: Auction { page: PAGES, ..Auction::new() }, full: None, look: None, waiting: None, came: i64::MIN / 2, ended: None, done: None }
    }
}

impl Scan {
    /// The moment between two pages gone by.
    #[cfg(test)]
    pub fn hurry(&mut self) {
        self.came = i64::MIN / 2;
    }

    /// How many lots a scan under way has read.
    pub fn running(&self) -> Option<usize> {
        self.full.as_ref().map(|j| j.sheaf.lots())
    }

    /// An answer is waited for: nothing else is asked of the auction house till then.
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// So long (ms) until another may be asked for.
    pub fn rest(&self, now: i64) -> i64 {
        self.ended.map_or(0, |t| (AGAIN - (now - t)).clamp(0, AGAIN))
    }

    /// All there is, by `query`.
    pub fn begin(&mut self, query: Query) {
        if self.full.is_none() {
            (self.full, self.done) = (Some(Job::new(query, None)), None);
        }
    }

    /// No more of it, with what has been read kept.
    pub fn stop(&mut self, book: &mut Book, wall: i64) -> bool {
        if matches!(self.waiting, Some((false, _))) {
            self.waiting = None;
        }
        let Some(j) = self.full.take() else { return false };
        book.take(&j.sheaf, Whole::Part, wall);
        true
    }

    /// One thing's own auctions, by `query`, where its price is not just seen.
    pub fn look(&mut self, name: &str, query: Query, book: &Book, wall: i64) {
        if self.looking(name) || book.of(name).is_some_and(|p| wall - p.seen < FRESH && wall >= p.seen) {
            return;
        }
        if matches!(self.waiting, Some((true, _))) {
            self.waiting = None;
        }
        self.look = Some(Job::new(query, Some(name.to_string())));
    }

    pub fn looking(&self, name: &str) -> bool {
        self.look.as_ref().is_some_and(|j| j.name.as_deref() == Some(name))
    }

    /// The next page to ask for, where nothing else is being asked (`idle`): a look's
    /// before a scan's.
    pub fn ask(&mut self, book: &mut Book, idle: bool, now: i64, wall: i64) -> Option<Vec<u8>> {
        if let Some((look, t)) = self.waiting {
            if (0..WAIT).contains(&(now - t)) {
                return None;
            }
            self.waiting = None;
            let j = if look { &mut self.look } else { &mut self.full };
            if j.as_ref().is_some_and(|j| j.again) {
                self.give_up(look, book, now, wall);
            } else if let Some(j) = j {
                j.again = true;
            }
        }
        if !idle {
            return None;
        }
        let look = self.look.is_some();
        if !look && (0..PAUSE).contains(&(now - self.came)) {
            return None;
        }
        let j = if look { self.look.as_ref() } else { self.full.as_ref() }?;
        self.waiting = Some((look, now));
        Some(self.a.page_after(j.query.clone(), j.last))
    }

    fn give_up(&mut self, look: bool, book: &mut Book, now: i64, wall: i64) {
        let Some(j) = (if look { self.look.take() } else { self.full.take() }) else { return };
        book.take(&j.sheaf, Whole::Part, wall);
        if !look {
            (self.done, self.ended) = (Some(Done::Short(j.sheaf.lots())), Some(now));
        }
    }

    /// 0x1206: whether it was for this, and then nobody else's.
    pub fn told(&mut self, data: &[u8], book: &mut Book, mine: &dyn Fn(&AuctionItem) -> bool, stacks: bool, now: i64, wall: i64) -> bool {
        // it would not say: nothing of the window's is asked at the same time
        if data.first() == Some(&128) && self.waiting.is_some() {
            let look = self.waiting.take().is_some_and(|w| w.0);
            self.give_up(look, book, now, wall);
            return true;
        }
        let Some((page, lots)) = Auction::read_page(data).filter(|p| p.0 > i64::from(PAGES)) else { return false };
        let Some((look, _)) = self.waiting.filter(|_| page == i64::from(self.a.page)) else { return true };
        self.waiting = None;
        self.came = now;
        let slot = if look { &mut self.look } else { &mut self.full };
        let Some(j) = slot else { return true };
        let new = j.sheaf.add(&lots, stacks, mine);
        let n = lots.len();
        j.size = j.size.max(n);
        j.pages += 1;
        j.again = false;
        j.last = lots.iter().map(|l| l.lot_id).min().unwrap_or(j.last);
        // (a page that is not a whole one is the last, as the window has it)
        let more = new > 0 && n >= j.size && n >= 10;
        let most = if look { LOOK } else { MOST };
        if more && j.pages < most {
            return true;
        }
        let Some(j) = slot.take() else { return true };
        let whole = match &j.name {
            _ if more => Whole::Part,
            Some(name) => Whole::Named(name),
            None => Whole::All,
        };
        book.take(&j.sheaf, whole, wall);
        if !look {
            (self.done, self.ended) = (Some(Done::All(j.sheaf.lots())), Some(now));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use net::dump::Item;

    fn lot(id: i64, name: &str, buyout: i64) -> AuctionItem {
        AuctionItem { lot_id: id, quantity: 1, p2f4: 1, p2f8: buyout, seller: "Tolvan".into(), item: Item { name: name.into(), rent: 1, ..Default::default() }, ..Default::default() }
    }

    fn sheaf(lots: &[AuctionItem]) -> Sheaf {
        let mut s = Sheaf::default();
        s.add(lots, true, &|l| l.seller == "Me");
        s
    }

    fn book() -> Book {
        Book { server: Some("a.example".into()), ..Default::default() }
    }

    /// The lowest Buy Now price of each, whatever its capitals; not the player's own, nor
    /// one that is only bid on, nor one lot twice.
    #[test]
    fn the_lowest_is_kept() {
        let mut b = book();
        let own = AuctionItem { seller: "Me".into(), ..lot(5, "Bone Chips", 1) };
        b.take(&sheaf(&[lot(9, "Bone Chips", 40), lot(8, "bone chips", 25), lot(7, "Bone Chips", 0), lot(8, "Bone Chips", 25), own, lot(4, "Moonstone", 900)]), Whole::All, 1000);
        assert_eq!(b.of("BONE  CHIPS"), Some(Price { low: 25, mid: 40, count: 2, seen: 1000 }));
        assert_eq!(b.scanned, Some((1000, 5)));
        assert_eq!(b.of("Ruby"), None);
    }

    /// A stack's price is each one's: as it is with prices of each, else its share.
    #[test]
    fn a_stack_is_priced_by_each() {
        let l = AuctionItem { quantity: 20, ..lot(1, "Arrow", 90) };
        assert_eq!((each(&l, true), each(&l, false)), (Some(90), Some(5)));
        assert_eq!(each(&lot(1, "Arrow", 0), true), None);
    }

    /// Some of them only ever lower a price; all of them say what it is now, and that what
    /// is not there has gone, its last price kept.
    #[test]
    fn some_of_them_and_all_of_them() {
        let mut b = book();
        b.take(&sheaf(&[lot(1, "Ruby", 100), lot(2, "Ruby Ring", 500), lot(3, "Opal", 70)]), Whole::All, 10);
        b.take(&sheaf(&[lot(4, "Ruby", 300)]), Whole::Part, 20);
        assert_eq!(b.of("Ruby").unwrap(), Price { low: 100, mid: 100, count: 1, seen: 10 });
        b.take(&sheaf(&[lot(5, "Ruby", 80)]), Whole::Part, 30);
        assert_eq!((b.of("Ruby").unwrap().low, b.of("Ruby").unwrap().seen), (80, 30));
        // a look at rubies: they went up, the ring sold, the opal was not asked about
        b.take(&sheaf(&[lot(6, "Ruby", 120)]), Whole::Named("Ruby"), 40);
        assert_eq!(b.of("Ruby").unwrap(), Price { low: 120, mid: 120, count: 1, seen: 40 });
        assert_eq!(b.of("Ruby Ring").unwrap(), Price { low: 500, mid: 500, count: 0, seen: 40 });
        assert_eq!(b.of("Opal").unwrap().seen, 10);
        // one that never was there is known not to be
        b.take(&sheaf(&[]), Whole::Named("Sapphire"), 50);
        assert_eq!(b.of("Sapphire"), Some(Price { seen: 50, ..Default::default() }));
        assert_eq!(b.scanned, Some((10, 3)), "a look is no scan");
    }

    #[test]
    fn it_is_said_in_a_line_or_two() {
        let mut b = book();
        assert!(b.told("Ruby", false, 0).is_empty(), "nothing is known");
        b.take(&sheaf(&[lot(1, "Ruby", 1800), lot(2, "Ruby", 2000), lot(3, "Opal", 70)]), Whole::All, 100);
        let said = |b: &Book, n: &str, each: bool, now: i64| b.told(n, each, now).into_iter().map(|l| l.0).collect::<Vec<_>>();
        assert_eq!(said(&b, "ruby", false, 100 + 7300), ["Lowest on AH: 1,800", "2 listed, 2h ago"]);
        assert_eq!(said(&b, "ruby", true, 130), ["Lowest on AH: 1,800 each", "2 listed, just now"]);
        assert_eq!(said(&b, "Bone Chips", false, 100 + 600), ["None on the AH, 10m ago"]);
        b.take(&sheaf(&[]), Whole::All, 200);
        assert_eq!(said(&b, "Opal", false, 300), ["None on the AH now", "Last seen at 70"]);
        assert_eq!([ago(-5), ago(89), ago(90), ago(3 * 86_400)], ["just now", "just now", "1m ago", "3d ago"]);
    }

    /// A low one far under the rest is said to be; a little under it is a hundredth.
    #[test]
    fn a_strange_price_and_one_under() {
        assert!(Price { low: 50, mid: 5000, count: 4, seen: 0 }.odd());
        assert!(!Price { low: 50, mid: 5000, count: 2, seen: 0 }.odd() && !Price { low: 4000, mid: 5000, count: 9, seen: 0 }.odd());
        let u = |low: i64| Price { low, mid: low, count: 1, seen: 0 }.under();
        assert_eq!([u(1), u(2), u(80), u(5000)], [1, 1, 79, 4950]);
    }

    /// The file: another server's lines stay, and what is read is what was kept.
    #[test]
    fn each_server_has_its_own() {
        let other = "b.example\truby\t5\t5\t1\t9\n";
        let mut b = book();
        b.take(&sheaf(&[lot(1, "Ruby", 100), lot(2, "Queen's Ring", 7)]), Whole::All, 10);
        let text = b.text(&format!("{other}a.example\told thing\t1\t1\t1\t1\n"));
        assert!(text.starts_with(other) && !text.contains("old thing"), "{text}");
        let mut c = book();
        c.read(&text);
        assert_eq!((c.known, c.scanned), (b.known, b.scanned));
        let mut c = book();
        c.read("a.example\truby\t-4\tx\na.example\n\n\t\t\t\na.example\t\t5\n");
        assert!(c.known.is_empty() && c.scanned.is_none(), "a torn file is no harm");
    }

    /// The answer to the page asked for last.
    fn answer(s: &Scan, lots: &[AuctionItem]) -> Vec<u8> {
        Auction::write_page(i64::from(s.a.page), 440, lots)
    }

    /// All there is, a page after a page, each once the last has come and a moment gone by;
    /// a look goes first; the page that is short is the last.
    #[test]
    fn a_scan_reads_to_the_end() {
        let (mut s, mut b) = (Scan::default(), book());
        let q = Query::default();
        s.begin(q.clone());
        assert!(s.ask(&mut b, false, 0, 0).is_none(), "not while something else is asked");
        assert!(s.ask(&mut b, true, 0, 0).is_some() && s.ask(&mut b, true, 10, 0).is_none());
        let page = |from: i64, n: i64| (0..n).map(|i| lot(from - i, &format!("Thing {}", (from - i) % 7), 100 + from - i)).collect::<Vec<_>>();
        assert!(s.told(&answer(&s, &page(100, 20)), &mut b, &|_| false, true, 20, 0));
        assert_eq!((s.running(), s.waiting()), (Some(20), false));
        assert!(s.ask(&mut b, true, 100, 0).is_none(), "a moment first");
        // a look in the middle of it
        s.look("Ruby", q.clone(), &b, 0);
        assert!(s.looking("Ruby") && s.ask(&mut b, true, 110, 0).is_some());
        assert!(s.told(&answer(&s, &[lot(300, "Ruby", 9)]), &mut b, &|_| false, true, 120, 5));
        assert_eq!((b.of("ruby").map(|p| p.low), s.looking("Ruby"), s.running()), (Some(9), false, Some(20)));
        s.look("Ruby", q, &b, 6);
        assert!(!s.looking("Ruby"), "just seen");
        assert!(s.ask(&mut b, true, 500, 0).is_some());
        assert!(!s.told(&Auction::write_page(3, 440, &[]), &mut b, &|_| false, true, 510, 0), "the window's own page");
        assert!(s.told(&answer(&s, &page(80, 5)), &mut b, &|_| false, true, 520, 7));
        assert_eq!((s.running(), s.done, b.scanned), (None, Some(Done::All(25)), Some((7, 25))));
        assert!(s.rest(520) == AGAIN && s.rest(520 + AGAIN) == 0);
        assert!(s.ask(&mut b, true, 9000, 0).is_none(), "that is all");
    }

    /// No answer: once more, then it ends with what it has, which is not all. One stopped is
    /// kept the same way, and its late page is nobody's.
    #[test]
    fn a_scan_that_is_not_answered() {
        let (mut s, mut b) = (Scan::default(), book());
        s.begin(Query::default());
        assert!(s.ask(&mut b, true, 0, 0).is_some());
        assert!(s.ask(&mut b, true, WAIT, 0).is_some(), "asked again");
        assert!(s.ask(&mut b, true, 2 * WAIT, 0).is_none());
        assert_eq!((s.running(), s.done, b.scanned), (None, Some(Done::Short(0)), None));
        s.begin(Query::default());
        let t = 3 * WAIT;
        assert!(s.ask(&mut b, true, t, 0).is_some());
        let page: Vec<_> = (0..20).map(|i| lot(100 - i, "Ruby", 50 + i)).collect();
        assert!(s.told(&answer(&s, &page), &mut b, &|_| false, true, t, 0) && s.ask(&mut b, true, t + 400, 0).is_some());
        let late = answer(&s, &page);
        assert!(s.stop(&mut b, 1) && !s.stop(&mut b, 1) && !s.waiting());
        assert_eq!((b.of("Ruby").map(|p| p.low), b.scanned, s.done), (Some(50), None, None));
        assert!(s.told(&late, &mut b, &|_| false, true, t + 500, 0), "swallowed");
        assert!(!s.told(&[128], &mut b, &|_| false, true, t + 500, 0), "a no of the window's");
    }
}

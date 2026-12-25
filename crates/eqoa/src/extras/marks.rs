//! Junk and locked: what the player says of an item, by its name, for every one
//! of that name and every character (`itemmarks.opt`). Junk is what Sell Junk
//! sells at a merchant; locked is never sold, put up for auction or destroyed by
//! this client until it is unlocked. A mark is the client's own: no server hears
//! of it.

use crate::client_image::{MenuEntry, Menus};
use net::dump::{ItemList, NetItem};
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};

const FILE: &str = "itemmarks.opt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Junk,
    Locked,
}

type Marks = BTreeMap<String, Mark>;

thread_local! {
    static MARKS: RefCell<Option<Marks>> = const { RefCell::new(None) };
}

/// The file's marks: a line each, "junk Rusty Sword" or "lock Fine Cloak".
fn from_text(s: &str) -> Marks {
    s.lines()
        .filter_map(|l| {
            let (k, name) = l.trim().split_once(' ')?;
            let mark = match k {
                "junk" => Mark::Junk,
                "lock" => Mark::Locked,
                _ => return None,
            };
            let name = name.trim();
            (!name.is_empty()).then(|| (name.to_lowercase(), mark))
        })
        .collect()
}

fn to_text(m: &Marks) -> String {
    m.iter().map(|(n, k)| format!("{} {n}\n", if *k == Mark::Junk { "junk" } else { "lock" })).collect()
}

fn read() -> Marks {
    crate::settings::store_read(FILE).map(|b| from_text(&String::from_utf8_lossy(&b))).unwrap_or_default()
}

/// The mark on items named `name`.
pub fn of(name: &str) -> Option<Mark> {
    MARKS.with(|m| m.borrow_mut().get_or_insert_with(read).get(&name.trim().to_lowercase()).copied())
}

pub fn locked(it: &NetItem) -> bool {
    of(&it.item.name) == Some(Mark::Locked)
}

/// The marks as a fixture has them, no file read.
#[cfg(test)]
pub fn testing(m: &[(&str, Mark)]) {
    MARKS.with(|k| *k.borrow_mut() = Some(m.iter().map(|(n, m)| (n.to_string(), *m)).collect()));
}

/// `mark` put on items named `name`, or taken off when it is on; the mark they
/// have then. The file is read again first: another window may have marked.
pub fn toggle(name: &str, mark: Mark) -> Option<Mark> {
    let key = name.trim().to_lowercase();
    if key.is_empty() {
        return None;
    }
    let before = of(name);
    let to = if before == Some(mark) { None } else { Some(mark) };
    // (with no file, a store that keeps nothing: this run's own)
    let mut m = match crate::settings::store_read(FILE) {
        Some(b) => from_text(&String::from_utf8_lossy(&b)),
        None => MARKS.with(|o| o.borrow().clone()).unwrap_or_default(),
    };
    match to {
        Some(k) => { m.insert(key, k); }
        None => { m.remove(&key); }
    }
    if let Err(e) = crate::settings::store_write(FILE, to_text(&m).as_bytes()) {
        crate::say(&format!("the item marks were not kept: {e}"));
    }
    MARKS.with(|o| *o.borrow_mut() = Some(m));
    to
}

/// The item menu's rows of these (`with_rows`), the client's own.
pub const MSG_JUNK: u32 = 0x020F_0010;
pub const MSG_LOCK: u32 = 0x020F_0011;
const WORDS: [(i32, &str); 4] = [(-40, "Mark as Junk"), (-41, "Not Junk"), (-42, "Lock"), (-43, "Unlock")];

pub fn word(w: i32) -> Option<&'static str> {
    WORDS.iter().find(|x| x.0 == w).map(|x| x.1)
}

/// The item menu's popups with the two marks after what they have (the PC
/// interface's: the Controller's have the game's rows).
pub fn with_rows(built: (Menus, [usize; 4]), inv: &ItemList) -> (Menus, [usize; 4]) {
    let (mut menus, tabs) = built;
    if !crate::settings::pc_mode() {
        return (menus, tabs);
    }
    for t in tabs {
        let rows: Vec<(usize, i32)> = menus.list[t].entries.iter().filter_map(|e| Some((e.sub?, e.id))).collect();
        for (sub, id) in rows {
            let Some(it) = usize::try_from(id).ok().and_then(|k| inv.items.get(k)) else { continue };
            let mark = of(&it.item.name);
            let row = |word: i32, msg: u32| MenuEntry { word, msg, id, icon: -1, icon2: -1, number: -1, ..Default::default() };
            let entries = &mut menus.list[sub].entries;
            entries.push(row(if mark == Some(Mark::Junk) { -41 } else { -40 }, MSG_JUNK));
            entries.push(row(if mark == Some(Mark::Locked) { -43 } else { -42 }, MSG_LOCK));
        }
    }
    (menus, tabs)
}

/// The item menu's lists with only what `keep` says of an item's name, the rest
/// of their rows empty.
pub fn narrowed(built: (Menus, [usize; 4]), inv: &ItemList, keep: &dyn Fn(&str) -> bool) -> (Menus, [usize; 4]) {
    let (mut menus, tabs) = built;
    for t in tabs {
        let entries = &mut menus.list[t].entries;
        let n = entries.len();
        entries.retain(|e| e.sub.is_some() && usize::try_from(e.id).ok().and_then(|k| inv.items.get(k)).is_some_and(|it| keep(&it.item.name)));
        entries.resize(n, MenuEntry::default());
    }
    (menus, tabs)
}

/// The pack's junk a merchant paying `rate` percent would give something for,
/// by index: marked, not worn, on no quick slot.
pub fn junk(inv: &ItemList, rate: i32) -> Vec<usize> {
    (0..inv.items.len()).filter(|&i| {
        let it = &inv.items[i];
        sellable(it) && of(&it.item.name) == Some(Mark::Junk) && crate::merchant::sell_price(it, rate) > 0
    }).collect()
}

fn sellable(it: &NetItem) -> bool {
    it.equip_slot == -1 && it.quick_slot < 0 && it.quantity > 0
}

/// What the junk fetches, all of it.
pub fn junk_worth(inv: &ItemList, rate: i32) -> i64 {
    junk(inv, rate).iter().map(|&i| crate::merchant::sell_price(&inv.items[i], rate) as i64 * inv.items[i].quantity.max(1)).sum()
}

/// How long the merchant may take over one sale before the rest are let go.
const PATIENCE_MS: i64 = 6000;

/// The junk going to the merchant, a sale at a time: the next only once the
/// server has answered the last, as a player's own clicks go.
#[derive(Default)]
pub struct Sale {
    queue: VecDeque<(u32, String)>,
    pub sold: usize,
    pub of: usize,
    since: i64,
}

impl Sale {
    pub fn start(&mut self, inv: &ItemList, rate: i32, now: i64) {
        self.queue = junk(inv, rate).into_iter().map(|i| (inv.items[i].inv_index, inv.items[i].item.name.clone())).collect();
        (self.sold, self.of, self.since) = (0, self.queue.len(), now);
    }

    pub fn running(&self) -> bool {
        !self.queue.is_empty()
    }

    pub fn stop(&mut self) {
        self.queue.clear();
    }

    /// The next item to sell (its place in the pack and how many), the merchant
    /// free (`pending` false). One gone, renamed, put on or locked meanwhile is
    /// passed over.
    pub fn next(&mut self, inv: &ItemList, pending: bool, now: i64) -> Option<(usize, i64)> {
        if pending {
            if self.running() && now - self.since > PATIENCE_MS {
                self.queue.clear();
            }
            return None;
        }
        while let Some((key, name)) = self.queue.pop_front() {
            self.since = now;
            if let Some(i) = inv.items.iter().position(|it| it.inv_index == key)
                && inv.items[i].item.name == name
                && sellable(&inv.items[i])
                && of(&name) == Some(Mark::Junk)
            {
                self.sold += 1;
                return Some((i, inv.items[i].quantity));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use net::dump::Item;

    pub fn it(key: u32, name: &str, n: i64) -> NetItem {
        NetItem { quantity: n, equip_slot: -1, quick_slot: -1, inv_index: key, item: Item { name: name.into(), value: 100, wear_slot: -1, ..Default::default() }, ..Default::default() }
    }

    fn forget() {
        MARKS.with(|m| *m.borrow_mut() = None);
        crate::settings::store_write(FILE, b"").unwrap();
    }

    /// A mark is by name, in any case, one or the other, kept and read back.
    #[test]
    fn marks_are_kept_by_name() {
        forget();
        assert_eq!(of("Rusty Sword"), None);
        assert_eq!(toggle("Rusty Sword", Mark::Junk), Some(Mark::Junk));
        assert_eq!(of("rusty sword "), Some(Mark::Junk));
        assert_eq!(toggle("Rusty Sword", Mark::Locked), Some(Mark::Locked), "the one for the other");
        toggle("Bat Wing", Mark::Junk);
        MARKS.with(|m| *m.borrow_mut() = None);
        assert_eq!((of("Rusty Sword"), of("Bat Wing")), (Some(Mark::Locked), Some(Mark::Junk)), "read back");
        assert_eq!(toggle("Rusty Sword", Mark::Locked), None);
        assert_eq!(of("Rusty Sword"), None);
        assert_eq!(from_text("junk a b\nlock  c\nnoise\nmaybe d\njunk"), [("a b".to_string(), Mark::Junk), ("c".to_string(), Mark::Locked)].into());
    }

    /// The popups' two rows say what they would do, and a search leaves only the
    /// items it names, each still its own place in the pack.
    #[test]
    fn the_item_menus_have_the_marks_and_are_narrowed() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        forget();
        toggle("Bat Wing", Mark::Junk);
        let inv = ItemList { p04: 0, items: vec![it(1, "Ruby", 1), it(2, "Bat Wing", 1), it(3, "Rusty Nail", 1)] };
        let built = || crate::itemmenu::build(&inv, [4; 4], &|_| -1, &|_| true);
        let (m, tabs) = with_rows(built(), &inv);
        let rows = |m: &Menus, tabs: &[usize; 4]| -> Vec<(i32, Vec<&'static str>)> {
            tabs.iter().flat_map(|&t| m.list[t].entries.iter()).filter_map(|e| Some((e.id, m.list[e.sub?].entries.iter().filter_map(|x| word(x.word)).collect()))).collect()
        };
        let got = rows(&m, &tabs);
        assert_eq!(got.len(), 3);
        for (id, words) in &got {
            assert_eq!(words, if *id == 1 { &["Not Junk", "Lock"] } else { &["Mark as Junk", "Lock"] });
        }
        let (m, tabs) = narrowed((m, tabs), &inv, &|n| crate::extras::field::keeps("ru", n));
        assert_eq!(rows(&m, &tabs).iter().map(|r| r.0).collect::<Vec<_>>(), [0, 2]);
        assert!(tabs.iter().all(|&t| m.list[t].entries.len() == 4), "the rest empty");
        crate::settings::set_ui_mode(false).unwrap();
        let (m, tabs) = with_rows(built(), &inv);
        assert!(rows(&m, &tabs).iter().all(|r| r.1.is_empty()), "the Controller's: the game's rows");
        crate::settings::testing::reset(false);
    }

    /// Only marked junk is sold: never what is worn, on a quick slot or locked;
    /// one at a time, each once the last was answered; one that changed
    /// meanwhile is left.
    #[test]
    fn junk_sells_one_at_a_time_and_nothing_else() {
        forget();
        for n in ["Bat Wing", "Rusty Sword", "Torn Cap", "Old Boot"] {
            toggle(n, Mark::Junk);
        }
        toggle("Fine Cloak", Mark::Locked);
        let mut inv = ItemList { p04: 0, items: vec![it(5, "Bat Wing", 7), it(6, "Fine Cloak", 1), it(7, "Rusty Sword", 1), it(8, "Torn Cap", 1), it(9, "Old Boot", 1), it(10, "Ruby", 1)] };
        inv.items[2].equip_slot = 14;
        assert_eq!(junk(&inv, 50), [0, 3, 4], "not the sword that is worn");
        assert_eq!(junk_worth(&inv, 50), 50 * 9);
        inv.items[3].quick_slot = 1;
        assert_eq!(junk(&inv, 50), [0, 4]);
        inv.items[3].quick_slot = -1;
        assert_eq!(junk(&inv, 0), Vec::<usize>::new(), "worth nothing here");
        let mut s = Sale::default();
        s.start(&inv, 50, 0);
        assert_eq!(s.next(&inv, false, 0), Some((0, 7)), "the whole stack");
        assert_eq!(s.next(&inv, true, 100), None, "not answered");
        inv.items.remove(0);
        toggle("Torn Cap", Mark::Locked);
        assert_eq!(s.next(&inv, false, 200), Some((3, 1)), "the cap locked meanwhile: the boot");
        assert_eq!((s.sold, s.of, s.running()), (2, 3, false));
        s.start(&inv, 50, 300);
        assert!(s.running());
        assert_eq!(s.next(&inv, true, 300 + PATIENCE_MS + 1), None);
        assert!(!s.running(), "no answer: the rest let go");
        forget();
    }
}

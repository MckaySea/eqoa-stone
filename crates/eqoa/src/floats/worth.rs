//! Shop Prices: what a merchant pays for a thing, on its card wherever it is pointed at, no
//! merchant near. The server sends a thing's value with it, and pays that less what wear
//! takes (`merchant::sell_price`); of a thing only read about (what a creature drops, what
//! Find finds) the client's own list says it (`tools/gen_worth.py`). Shown or put away by
//! the coin over the bags and the bank.

use super::Act;
use super::kinds::block;
use super::pane::{LINE, Pane};
use crate::extras::shelf::thousands;
use crate::skin::paint::{DIM, GOLD};
use crate::skin::shape::Shape;
use net::dump::NetItem;
use std::io::Read as _;
use std::sync::OnceLock;

/// What of a thing's value every merchant pays, percent (the server's one rate).
const RATE: i32 = 100;

/// What no merchant takes, whatever it is worth: the server says so of these by name.
const REFUSED: [&str; 7] =
    ["rose of rehabilitation", "party popper", "muniel's party popper", "new year's champagne", "dragonfire rocket", "frostbreath rocket", "venombreath rocket"];
const COSTUME: &str = "costume draught: ";

/// Whether they are shown.
pub fn on() -> bool {
    crate::settings::pc_mode() && crate::settings::client().shop_prices
}

/// Shown, or put away; kept as it is left.
pub fn turn() {
    crate::settings::set_client(crate::settings::client().stone_with(|s| s.shop_prices = !s.shop_prices));
    if let Err(e) = crate::settings::save_client() {
        crate::say(&format!("Shop Prices was not kept: {e}"));
    }
}

// ---- what a thing fetches ---------------------------------------------------

/// The list's value of `name`, the least and the most of those with that name.
fn listed(name: &str) -> Option<[i64; 2]> {
    static LIST: OnceLock<(String, Vec<u32>)> = OnceLock::new();
    let (text, at) = LIST.get_or_init(|| {
        let mut text = String::new();
        if let Err(e) = flate2::read::GzDecoder::new(&include_bytes!("../extras/worth.txt.gz")[..]).read_to_string(&mut text) {
            crate::say(&format!("the client's prices did not read: {e}"));
        }
        let mut from = 0;
        let at = text.split_inclusive('\n').map(|l| { let a = from; from += l.len() as u32; a }).collect();
        (text, at)
    });
    let line = |i: u32| text[i as usize..].split('\n').next().unwrap_or("");
    let key = name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let i = at.binary_search_by(|&i| line(i).split('\t').next().unwrap_or("").cmp(&key)).ok()?;
    let mut n = line(at[i]).split('\t').skip(1).map_while(|v| v.parse::<i64>().ok());
    let low = n.next()?;
    Some([low, n.next().unwrap_or(low)])
}

/// What one of `it` fetches, the least and the most; none where it is not known.
pub fn each(it: &NetItem) -> Option<[i64; 2]> {
    let name = it.item.name.trim();
    let low = name.to_lowercase();
    if REFUSED.contains(&low.as_str()) || low.starts_with(COSTUME) {
        return Some([0, 0]);
    }
    // the server's own record, of one the player has or is shown
    if it.item.id != 0 || it.item.value != 0 {
        let v = i64::from(crate::merchant::sell_price(it, RATE)).max(0);
        return Some([v, v]);
    }
    listed(name).or_else(|| listed(&crate::extras::database::bare(name)))
}

/// It in words, for the thing's card.
pub fn line(it: &NetItem) -> Option<(String, [f32; 4])> {
    let n = it.quantity.max(1);
    Some(match each(it)? {
        [_, 0] => ("Shops pay nothing for it".to_string(), DIM),
        [0, b] => (format!("Shop price: up to {}", thousands(b)), GOLD),
        [a, b] if a != b => (format!("Shop price: {} to {}", thousands(a), thousands(b)), GOLD),
        [a, _] if n > 1 => (format!("Shop price: {}, {} each", thousands(a * n), thousands(a)), GOLD),
        [a, _] => (format!("Shop price: {}", thousands(a)), GOLD),
    })
}

/// What the coin does now, for its own card.
pub fn about() -> &'static str {
    if on() { "Hide shop prices on tooltips" } else { "Show shop prices on tooltips" }
}

// ---- drawn ------------------------------------------------------------------

/// A coin `side` across; `lit` 1 its own gold, less of it darker.
fn coin(p: &mut Pane, x: f32, y: f32, side: f32, lit: f32) {
    let k = side / 7.4;
    let c = |r: f32, g: f32, b: f32| [r * lit, g * lit, b * lit, 1.0];
    p.shape(Shape::Round, [x, y, side, side], side / 2.0, c(0.48, 0.33, 0.10));
    p.shape(Shape::Round, [x + 0.7 * k, y + 0.7 * k, 6.0 * k, 6.0 * k], 3.0 * k, c(0.98, 0.78, 0.34));
    p.shape(Shape::Ring, [x + 1.8 * k, y + 1.8 * k, 3.8 * k, 3.8 * k], 1.9 * k, c(0.62, 0.43, 0.13));
}

/// The coin's stone at `x` on the search's line: bronze while the prices are shown.
pub fn button(p: &mut Pane, x: f32) {
    let at = [x, 0.0, LINE, LINE];
    let (is, lit) = (on(), p.on(at));
    block(p, at, is, lit, false);
    let side = 8.6;
    coin(p, x + (LINE - side) / 2.0, (LINE - side) / 2.0, side, if is { 1.12 } else if lit { 0.95 } else { 0.62 });
    p.hit(at, Act::Worth);
}

#[cfg(test)]
mod tests {
    use super::*;
    use net::dump::Item;

    fn it(name: &str, id: i64, value: i64, quantity: i64) -> NetItem {
        NetItem { quantity, cur_hp: 10, item: Item { id, value, name: name.into(), ..Default::default() }, ..Default::default() }
    }

    /// The server's word goes before the list's; wear takes its share, of one and of all.
    #[test]
    fn a_thing_fetches_its_value() {
        assert_eq!(each(&it("Onyx", 7, 62, 20)), Some([62, 62]));
        assert_eq!(line(&it("Onyx", 7, 62, 20)).unwrap().0, "Shop price: 1,240, 62 each");
        assert_eq!(line(&it("Onyx", 7, 62, 1)).unwrap().0, "Shop price: 62");
        assert_eq!(line(&it("Onyx", 7, 0, 3)).unwrap().0, "Shops pay nothing for it", "sent, and worth nothing");
        let mut worn = it("Rusty Dagger", 9, 100, 1);
        (worn.item.max_hp, worn.cur_hp) = (50, 25);
        assert_eq!(each(&worn), Some([75, 75]));
        for n in ["Rose of Rehabilitation", "Costume Draught: Ghoul", "Party Popper "] {
            assert_eq!(each(&it(n, 5, 10_000_000, 1)), Some([0, 0]), "{n}");
        }
    }

    /// Every line of the list is found by its name, and what is not on it is not known.
    #[test]
    fn the_list_is_read() {
        assert!(listed("onyx") == Some([20, 20]) && listed("Sublime  Belt") == Some([8647, 8647]));
        assert_eq!(listed("belt of the dragon"), Some([0, 3614]));
        assert_eq!(line(&it("Belt of the Dragon", 0, 0, 1)).unwrap().0, "Shop price: up to 3,614");
        assert_eq!(line(&it("Aged Blackjack", 0, 0, 1)).unwrap().0, "Shop price: 3,065 to 3,319");
        assert!(listed("no such thing at all").is_none() && each(&it("no such thing at all", 0, 0, 1)).is_none());
        let mut text = String::new();
        flate2::read::GzDecoder::new(&include_bytes!("../extras/worth.txt.gz")[..]).read_to_string(&mut text).unwrap();
        assert!(text.lines().count() > 30_000);
        for l in text.lines().step_by(61).chain(text.lines().last()) {
            let mut f = l.split('\t');
            let (name, low) = (f.next().unwrap(), f.next().unwrap().parse::<i64>().unwrap());
            let high = f.next().map_or(low, |v| v.parse().unwrap());
            assert!(f.next().is_none() && listed(name) == Some([low, high]), "{l}");
        }
    }
}

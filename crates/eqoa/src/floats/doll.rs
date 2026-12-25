//! The character: the player as others see it, every place something can be worn
//! round it with what is there or the place's name, and the figures under it.

use super::bags::{Things, thing};
use super::pane::{MUTED, Pane};
use super::Act;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::NetItem;

#[derive(Default)]
pub struct Doll {
    /// how far the player has turned it, radians
    pub turn: f32,
}

/// A place on the character: its name, and the equip slots that fill it (a pair
/// of bracers fills both forearms, a two-handed weapon the main hand).
pub struct Place {
    pub name: &'static str,
    pub equip: &'static [i64],
}

const fn at(name: &'static str, equip: &'static [i64]) -> Place {
    Place { name, equip }
}

/// The left side down, the right side down, then the hands along the foot.
pub const PLACES: [Place; 20] = [
    at("Head", &[0]),
    at("Ear", &[2]),
    at("Ear", &[3]),
    at("Neck", &[4]),
    at("Chest", &[5]),
    at("Robe", &[21]),
    at("Waist", &[11]),
    at("Hands", &[1]),
    at("Forearm", &[6, 8]),
    at("Forearm", &[7, 8]),
    at("Ring", &[9]),
    at("Ring", &[10]),
    at("Legs", &[12]),
    at("Feet", &[13]),
    at("Main Hand", &[14, 16]),
    at("Off Hand", &[15, 17]),
    at("Ranged", &[18]),
    at("Held", &[19]),
    at("Held", &[20]),
    at("Cape", &[crate::cape::EQUIP_SLOT]),
];
const SIDE: usize = 7;
const HANDS: usize = 14;
pub const CAPE: usize = 19;

/// The things worn at place `n`, by its slots in order.
pub fn worn(inv: &net::dump::ItemList, n: usize) -> Option<usize> {
    PLACES[n].equip.iter().find_map(|&s| inv.items.iter().position(|i| i.equip_slot == s))
}

/// Whether `it` could be worn at place `n`.
pub fn takes(n: usize, it: &NetItem) -> bool {
    PLACES[n].equip.iter().any(|&s| crate::inventory::can_wear_in(it.item.wear_slot, s))
}

/// A figure under the character: its name, what it says and whether something worn
/// or cast has it over or under the player's own.
pub struct Figure {
    pub name: &'static str,
    pub says: String,
    pub up: i32,
}

/// The player's figures from the stat channel's (`net::dump::Stats`), and the
/// offence and defence modifiers (`extras::mods`).
pub fn figures(s: &net::dump::Stats, mods: [i32; 2]) -> Vec<Figure> {
    let f = |name, i: usize| Figure { name, says: s.stat[i].to_string(), up: if i < 7 && s.base[i] != 0 { (s.stat[i] - s.base[i]).signum() } else { 0 } };
    let m = |name, n: i32| Figure { name, says: crate::extras::mods::signed(n), up: n.signum() };
    let of = |name, a: usize, b: usize| Figure { name, says: format!("{}/{}", s.stat[a], s.stat[b]), up: 0 };
    vec![
        f("Strength", 0), f("Stamina", 1), f("Agility", 2), f("Dexterity", 3),
        f("Wisdom", 4), f("Intelligence", 5), f("Charisma", 6), f("Armor", 14),
        of("Health", 7, 8), of("Power", 9, 10), f("Fire", 24), f("Cold", 25),
        f("Lightning", 26), f("Arcane", 27), f("Disease", 23), f("Poison", 22),
        m("Offense Mod", mods[0]), m("Defense Mod", mods[1]),
    ]
}

/// The player's picture (`portrait`): its texture, when there is one.
pub struct Body {
    pub tex: Option<usize>,
}

/// Where the two modifiers are among the figures.
const MOD: usize = 16;
const SW: f32 = 53.0;
const SH: f32 = 26.0;
/// The character's own picture's height, and how wide it is.
pub const BODY: [f32; 2] = [184.0, 199.0];

pub fn draw(p: &mut Pane, t: &Things, who: &str, what: &str, stats: &net::dump::Stats, mods: [i32; 2], body: &Body) {
    let cape = crate::cape::offered();
    let left = if cape { SIDE + 1 } else { SIDE };
    let mid = [SW + (p.w - 2.0 * SW - BODY[0]) / 2.0, 0.0, BODY[0], BODY[1]];
    // the alcove it stands in
    p.well(mid);
    if let Some(tex) = body.tex {
        p.picture(tex, [mid[0] + 2.0, mid[1] + 2.0, mid[2] - 4.0, mid[3] - 4.0]);
    } else {
        p.center(mid[0] + mid[2] / 2.0, mid[1] + mid[3] / 2.0 - 8.0, 0.58, MUTED, "...");
    }
    // the light on it alone
    let (x, y, w, h) = (mid[0] + 2.0, mid[1] + 2.0, mid[2] - 4.0, mid[3] - 4.0);
    p.shape(Shape::Down, [x, y, w, 40.0], 0.0, [0.0, 0.0, 0.0, 0.75]);
    p.shape(Shape::Up, [x, y + h - 26.0, w, 26.0], 0.0, [0.0, 0.0, 0.0, 0.70]);
    p.shape(Shape::Right, [x, y, 34.0, h], 0.0, [0.0, 0.0, 0.0, 0.60]);
    p.mirror([x + w - 34.0, y, 34.0, h], [0.0, 0.0, 0.0, 0.60]);
    let s = p.fit_bold(0.80, who, mid[2] - 12.0);
    let sw = p.bold_width(0.80, &s);
    p.bold(mid[0] + (mid[2] - sw) / 2.0, mid[1] + 3.0, 0.80, GOLD, &s);
    p.center(mid[0] + mid[2] / 2.0, mid[1] + 19.0, 0.54, DIM, what);
    p.hit(mid, Act::Turn);
    // the sides, as many down as there are
    let place = |p: &mut Pane, n: usize, r: [f32; 4]| {
        let item = worn(t.inv, n);
        let carried = t.held.and_then(|h| t.inv.items.iter().find(|i| i.inv_index == h)).filter(|i| i.equip_slot == -1);
        let on = p.on(r);
        p.slot(r, on);
        match item {
            Some(i) => thing(p, r, &t.inv.items[i], t),
            None => {
                // what a two-handed weapon has of the off hand
                let both = PLACES[n].equip.contains(&15) && t.inv.items.iter().any(|i| i.equip_slot == 16);
                let word = if both { "Both Hands" } else { PLACES[n].name };
                p.middle(r, 0.48, [0.50, 0.49, 0.46, 1.0], word);
            }
        }
        if carried.is_some_and(|it| takes(n, it)) {
            let ring = [r[0] + 0.6, r[1] + 0.6, r[2] - 1.2, r[3] - 1.2];
            p.shape(Shape::Ring, ring, 3.0, if on { [0.55, 1.0, 0.55, 1.0] } else { GOLD });
        }
        p.hit(r, Act::Slot(n as i64, item));
    };
    let pitch = |n: usize| (BODY[1] - SH) / (n - 1) as f32;
    for k in 0..left {
        let n = if k == SIDE { CAPE } else { k };
        let h = SH.min(pitch(left) - 1.5);
        place(p, n, [0.0, k as f32 * (BODY[1] - h) / (left - 1) as f32, SW, h]);
    }
    for k in 0..SIDE {
        place(p, SIDE + k, [p.w - SW, k as f32 * pitch(SIDE), SW, SH]);
    }
    let y = BODY[1] + 5.0;
    let gap = (p.w - 5.0 * SW) / 4.0;
    for k in 0..5 {
        place(p, HANDS + k, [k as f32 * (SW + gap), y, SW, SH]);
    }
    // the figures: what the character is, has and withstands
    let y = y + SH + 5.0;
    let f = figures(stats, mods);
    // each its figures, how many down, its part of the width and its first column's
    let blocks: [(&str, &[usize], usize, f32, f32); 3] = [("Attributes", &[0, 1, 2, 3, 4, 5, 6], 4, 0.405, 0.48), ("Vitals", &[8, 9, 7, MOD, MOD + 1], 5, 0.28, 1.0), ("Resistance", &[10, 11, 13, 12, 14, 15], 3, 0.315, 0.46)];
    let (gap, tall) = (5.0, 71.0);
    let room = p.w - 2.0 * gap;
    let mut x = 0.0;
    for (name, which, down, part, first) in blocks {
        let w = room * part;
        p.well([x, y, w, tall]);
        p.section(x + 5.0, y + 1.6, w - 9.0, name);
        for (i, &n) in which.iter().enumerate() {
            let of = w - 7.0;
            let (cx, cw) = if i < down { (x + 5.0, of * first) } else { (x + 5.0 + of * first, of * (1.0 - first)) };
            let ry = y + 14.6 + (i % down) as f32 * 10.9;
            let ink = match f[n].up {
                1 => [0.50, 0.90, 0.55, 1.0],
                -1 => [0.95, 0.45, 0.40, 1.0],
                _ => WHITE,
            };
            // its name whole: large figures have the line smaller, not the name cut
            let need = p.width(0.44, f[n].name) + p.width(0.46, &f[n].says) + 3.0;
            let k = ((cw - 4.0) / need).clamp(0.72, 1.0);
            let (small, low) = (0.44 * k, (1.0 - k) * 5.0);
            let s = p.fit(small, f[n].name, cw - p.width(0.46 * k, &f[n].says) - 6.0);
            p.text(cx, ry + low, small, DIM, &s);
            p.right(cx + cw - 4.0, ry + low - 0.2, 0.46 * k, ink, &f[n].says);
            if n >= MOD {
                p.hit([cx - 3.0, ry - 0.8, cw + 2.0, 10.9], Act::Mod(n - MOD));
            }
        }
        x += w + gap;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every place something can be worn is on the character once, and what goes
    /// nowhere is taken nowhere.
    #[test]
    fn every_wear_slot_has_its_place() {
        let mut seen: Vec<i64> = PLACES.iter().flat_map(|p| p.equip.iter().copied()).filter(|&s| s != 8).collect();
        seen.sort_unstable();
        let mut want: Vec<i64> = (0..=21).filter(|&s| s != 8).collect();
        want.push(crate::cape::EQUIP_SLOT);
        want.sort_unstable();
        assert_eq!(seen, want);
        for wear in 1..=27 {
            let it = NetItem { item: net::dump::Item { wear_slot: wear, ..Default::default() }, ..Default::default() };
            assert!((0..PLACES.len()).any(|n| takes(n, &it)), "wear slot {wear}");
        }
        let junk = NetItem { item: net::dump::Item { wear_slot: -1, ..Default::default() }, ..Default::default() };
        assert!(!(0..PLACES.len()).any(|n| takes(n, &junk)));
    }

    #[test]
    fn a_pair_of_bracers_is_on_both_arms() {
        let it = |slot| NetItem { equip_slot: slot, ..Default::default() };
        let inv = net::dump::ItemList { items: vec![it(-1), it(8), it(16)], ..Default::default() };
        let arms: Vec<_> = (0..PLACES.len()).filter(|&n| worn(&inv, n) == Some(1)).map(|n| PLACES[n].name).collect();
        assert_eq!(arms, ["Forearm", "Forearm"]);
        assert_eq!(worn(&inv, HANDS), Some(2));
        assert_eq!(worn(&inv, 0), None);
    }
}

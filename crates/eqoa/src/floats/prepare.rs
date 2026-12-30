//! Prepare: a weapon made one of the four sets on the Equipment Switch bar (`gear`).
//! Asked over the windows: which slot, and what it is to be called.

use super::pane::{MUTED, Pane};
use super::{Act, Hit};
use crate::extras::canvas::Canvas;
use crate::extras::field::{Field, Typed};
use crate::gear::{Gear, NAME_MAX, SETS, Set};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::{ItemList, NetItem};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Slot(usize),
    Yes,
    No,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prepare {
    /// the weapon, by its inventory id and by the id the sets know it by
    pub item: u32,
    of: i64,
    pub title: String,
    icon: i64,
    pub slot: usize,
    pub name: Field,
    /// nothing typed yet: the name goes with the slot, and the first letter starts another
    fresh: bool,
}

/// A weapon being put on, and the set to be made of it once it is.
#[derive(Clone, Debug)]
pub struct Making {
    pub item: u32,
    pub slot: usize,
    pub name: String,
    pub since: web_time::Instant,
    /// the set as it was when it was asked for; none until it is
    pub was: Option<Set>,
}

/// As much of `s` as a set's name holds.
fn cut(s: &str) -> String {
    let mut n = 0;
    s.trim().chars().take_while(|c| { n += c.len_utf16(); n < NAME_MAX }).collect::<String>().trim_end().to_string()
}

/// A weapon's own name as a set's: whole words of it, where it is too long.
fn short(s: &str) -> String {
    let (all, got) = (s.trim(), cut(s));
    let whole = got.len() == all.len() || all[got.len()..].starts_with(' ');
    match got.rsplit_once(' ') {
        Some((words, _)) if !whole => words.trim_end().to_string(),
        _ => got,
    }
}

impl Prepare {
    /// On `slot`, else the one it is on now, else the first with nothing on it.
    pub fn new(it: &NetItem, icon: i64, gear: &Gear, slot: Option<usize>) -> Prepare {
        let on = gear.sets.iter().position(|s| s.main != -1 && s.main == it.item.id);
        let slot = slot.or(on).or_else(|| gear.sets.iter().position(|s| s.main == -1)).unwrap_or(0).min(SETS - 1);
        let name = Field { active: true, most: NAME_MAX - 1, ..Default::default() };
        let mut p = Prepare { item: it.inv_index, of: it.item.id, title: it.item.name.clone(), icon, slot, name, fresh: true };
        p.choose(slot, gear);
        p
    }

    pub fn choose(&mut self, slot: usize, gear: &Gear) {
        self.slot = slot.min(SETS - 1);
        if self.fresh {
            let s = &gear.sets[self.slot];
            self.name.text = if s.main == self.of && !s.name.trim().is_empty() { cut(&s.name) } else { short(&self.title) };
        }
    }

    pub fn turn(&mut self, by: i32, gear: &Gear) {
        self.choose((self.slot as i32 + by).rem_euclid(SETS as i32) as usize, gear);
    }

    /// What it is to be called, once it is called something.
    pub fn called(&self) -> Option<String> {
        Some(cut(&self.name.text)).filter(|s| !s.is_empty())
    }

    /// A key: `Some(true)` to go ahead, `Some(false)` to let it be.
    pub fn key(&mut self, k: &Typed, gear: &Gear) -> Option<bool> {
        match k {
            Typed::Enter => return Some(true),
            Typed::Escape => return Some(false),
            Typed::Tab | Typed::Down => self.turn(1, gear),
            Typed::Up => self.turn(-1, gear),
            Typed::Text(_) | Typed::Backspace => {
                if std::mem::take(&mut self.fresh) {
                    self.name.text.clear();
                }
                self.name.key(k);
            }
            _ => {}
        }
        None
    }

    fn said(&self, gear: &Gear) -> String {
        let s = &gear.sets[self.slot];
        match s.main {
            -1 => "The slot keeps what is in both hands.".into(),
            m if m == self.of => "It is on this slot now.".into(),
            _ if s.name.trim().is_empty() => "Takes the place of what is there.".into(),
            _ => format!("Takes the place of {}.", s.name.trim()),
        }
    }
}

/// The card in the middle of the screen.
pub fn draw(c: &mut Canvas, hits: &mut Vec<Hit>, q: &Prepare, gear: &Gear, inv: &ItemList, p: Option<[f32; 2]>, [x0, y0, x1, y1]: [f32; 4], now: i64) {
    const W: f32 = 262.0;
    const H: f32 = 164.0;
    const GAP: f32 = 6.0;
    c.rect([x0, y0, x1 - x0, y1 - y0], [0.0, 0.0, 0.0, 0.35]);
    let (x, y) = (320.0 - W / 2.0, 196.0 - H / 2.0);
    c.shape(Shape::Soft, [x - 20.0, y - 12.0, W + 40.0, H + 40.0], 24.0, [0.0, 0.0, 0.0, 0.6]);
    crate::floats::pane::card(c, [x, y, W, H], 8.0);
    let mut p = Pane::over(c, hits, p);
    let (lx, lw) = (x + 16.0, W - 32.0);
    let mut tx = lx;
    if q.icon != 0 && q.icon != -1 {
        let at = [lx, y + 12.0, 50.0, 24.0];
        p.slot(at, false);
        p.item(q.icon, [at[0] + 2.5, at[1] + 3.3, 45.0, 17.4], 1.0);
        tx += 58.0;
    }
    let s = p.fit_bold(0.68, &q.title, x + W - 14.0 - tx);
    p.bold(tx, y + 10.0, 0.68, GOLD, &s);
    p.text(tx, y + 24.6, 0.54, DIM, "Put it on the Equipment Switch");
    // the bar's four
    let at = y + 44.0;
    let cw = (lw - GAP * (SETS - 1) as f32) / SETS as f32;
    for (k, set) in gear.sets.iter().enumerate() {
        let r = [lx + k as f32 * (cw + GAP), at, cw, 27.0];
        let all = [r[0], r[1], cw, 40.0];
        let (mine, on) = (k == q.slot, p.on(all));
        p.slot(r, false);
        if set.main == -1 {
            p.middle(r, 0.60, MUTED, &(k + 1).to_string());
        } else {
            let i = [r[0] + (cw - 21.0) / 2.0, r[1] + 3.0, 21.0, 21.0];
            for id in [gear.badge(k as i64, inv), gear.icon(k as i64, inv)] {
                if id != -1 {
                    p.glyph(&[id as u32], i);
                }
            }
        }
        if mine {
            p.lit(r);
        } else if on {
            p.shape(Shape::Ring, r, 3.0, [GOLD[0], GOLD[1], GOLD[2], 0.55]);
        }
        let ink = if mine || on { GOLD } else if set.main == -1 { MUTED } else { WHITE };
        let word = if set.main == -1 { "Empty".to_string() } else { p.fit(0.48, set.name.trim(), cw) };
        p.center(r[0] + cw / 2.0, r[1] + 28.4, 0.48, ink, &word);
        p.hit(all, Act::Prepare(Do::Slot(k)));
    }
    // what it is called
    let at = at + 46.0;
    let line = [lx + 34.0, at, lw - 34.0, 17.0];
    p.text(lx, at + 2.4, 0.56, DIM, "Name");
    p.hollow(line, false, true);
    if q.fresh && !q.name.text.is_empty() {
        let w = p.width(0.55, &q.name.text);
        p.rect([line[0] + 4.6, at + 2.8, w + 2.8, line[3] - 5.6], [GOLD[0], GOLD[1], GOLD[2], 0.24]);
    }
    p.typed(&q.name, line, line[0] + 6.0, "", now);
    let s = p.fit(0.52, &q.said(gear), lw);
    p.center(x + W / 2.0, at + 20.6, 0.52, DIM, &s);
    let bw = (W - 28.0 - 6.0) / 2.0;
    let foot = y + H - 29.0;
    if q.called().is_some() {
        p.button([x + 14.0, foot, bw, 18.0], "Prepare", true, Act::Prepare(Do::Yes));
    } else {
        p.idle([x + 14.0, foot, bw, 18.0], "Prepare");
    }
    p.button([x + 20.0 + bw, foot, bw, 18.0], "Never Mind", false, Act::Prepare(Do::No));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weapon(id: i64, name: &str) -> NetItem {
        NetItem { equip_slot: -1, inv_index: id as u32 + 100, item: net::dump::Item { id, name: name.into(), wear_slot: 12, ..Default::default() }, ..Default::default() }
    }

    /// It starts on the slot it is on, else the first with nothing on it; its name goes
    /// with the slot until one is typed.
    #[test]
    fn a_slot_and_a_name_are_ready_and_may_be_changed() {
        let mut g = Gear::default();
        g.set(0, "Tank".into(), 7, u32::MAX);
        let sword = weapon(9, "Runed Bastard Sword of Dawn");
        let mut q = Prepare::new(&sword, 0, &g, None);
        assert_eq!((q.slot, q.called().as_deref()), (1, Some("Runed Bastard")), "the first empty one, whole words that fit");
        assert_eq!(q.key(&Typed::Up, &g), None);
        assert_eq!((q.slot, q.said(&g).as_str()), (0, "Takes the place of Tank."));
        q.key(&Typed::Up, &g);
        assert_eq!(q.slot, 3, "round to the last");
        // the first letter starts the name again, and it stays as typed
        q.key(&Typed::Text("B".into()), &g);
        q.key(&Typed::Text("ig".into()), &g);
        q.key(&Typed::Tab, &g);
        assert_eq!((q.slot, q.called().as_deref()), (0, Some("Big")));
        for _ in 0..3 {
            q.key(&Typed::Backspace, &g);
        }
        assert_eq!(q.called(), None);
        q.key(&Typed::Text("abcdefghijklmnopqrst".into()), &g);
        assert_eq!(q.called().as_deref(), Some("abcdefghijklmno"), "fifteen, the server's most");
        assert_eq!((q.key(&Typed::Enter, &g), q.key(&Typed::Escape, &g)), (Some(true), Some(false)));
        // the one on the bar already: where it is, under its own name
        let q = Prepare::new(&weapon(7, "Rusty Sword"), 0, &g, None);
        assert_eq!((q.slot, q.called().as_deref()), (0, Some("Tank")));
        // let go of on a slot: that one
        assert_eq!(Prepare::new(&sword, 0, &g, Some(2)).slot, 2);
        assert_eq!((short("Oak Short Bow"), short("Swordofthegreatking"), short("Fine Steel Long Sword")), ("Oak Short Bow".into(), "Swordofthegreat".into(), "Fine Steel Long".into()));
        // none of them empty: the first
        for k in 0..4 {
            g.set(k, format!("{k}"), 20 + u32::from(k), u32::MAX);
        }
        assert_eq!(Prepare::new(&sword, 0, &g, None).slot, 0);
    }
}

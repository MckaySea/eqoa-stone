//! What is kept in the bank, a socket each as the bags beside it: put in and taken
//! out with a right click or by hand, its tunar, its pages.

use super::pane::{FOOT_BUTTON, LINE, MUTED, Pane};
use super::bags::{Things, foot, grid, thing};
use super::shop::Do;
use super::Act;
use crate::extras::field::Field;

#[derive(Default)]
pub struct Vault {
    pub field: Field,
    pub top: i32,
    pub most: i32,
    pub name: String,
    pub who: Option<u32>,
    /// where the player stood as it came up
    pub from: [f32; 3],
    pub asked: i64,
}

const GAP: f32 = 2.5;
const HEAD: f32 = 21.0;
/// The buttons under the bags' own foot.
const UNDER: f32 = 24.0;

/// As tall as what it holds.
pub fn room() -> [f32; 2] {
    let w = 306.0;
    let (cols, _, [_, ch]) = grid(w, 200.0);
    let rows = (crate::inventory::bank_cap() as i32 + cols - 1).div_euclid(cols).clamp(3, 7);
    [w, HEAD + rows as f32 * (ch + GAP) - GAP + 21.0 + UNDER]
}

impl Vault {
    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn draw(&mut self, p: &mut Pane, t: &Things, tunar: i64, busy: bool, auctions: bool) {
        let (cols, rows, [cw, ch]) = grid(p.w, p.h - UNDER);
        let list: Vec<usize> = (0..t.inv.items.len()).filter(|&i| self.field.keeps(&t.inv.items[i].item.name)).collect();
        let cap = crate::inventory::bank_cap();
        let free = (cap as i32 - t.inv.items.len() as i32).max(0);
        let cells = list.len() as i32 + if self.field.on() { 0 } else { free };
        let all = (cells + cols - 1) / cols;
        self.most = (all - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        p.field(&mut self.field, [0.0, 0.0, p.w, LINE], "Search your bank", t.now);
        for r in 0..rows {
            for c in 0..cols {
                let n = (self.top + r) * cols + c;
                if n >= cells {
                    continue;
                }
                let at = [c as f32 * (cw + GAP), HEAD + r as f32 * (ch + GAP), cw, ch];
                let on = p.on(at);
                p.slot(at, on);
                match list.get(n as usize) {
                    Some(&i) => {
                        thing(p, at, &t.inv.items[i], t);
                        p.hit(at, Act::Vault(i));
                    }
                    None => p.hit(at, Act::Cell),
                }
            }
        }
        if cells == 0 {
            p.center(p.w / 2.0, HEAD + 14.0, 0.60, MUTED, "Nothing by that name");
        }
        p.scroll(p.w - 4.0, HEAD, rows as f32 * (ch + GAP) - GAP, rows, all, self.top);
        foot(p, p.h - UNDER, t.inv.items.len(), cap, tunar);
        let b = |w: &str, first: bool, d: Do| (w.to_string(), first, (!busy).then_some(Act::Shop(d)));
        let mut right = vec![b("Last Page", false, Do::Page(-1)), b("Next Page", false, Do::Page(1))];
        if auctions {
            right.push(b("Auction", false, Do::Auction));
        }
        p.buttons(p.h - FOOT_BUTTON, &[b("Deposit", true, Do::Deposit), b("Withdraw", true, Do::Withdraw)], &right);
    }
}

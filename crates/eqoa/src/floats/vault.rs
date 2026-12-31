//! What is kept in the bank, a socket each as the bags beside it: put in and taken
//! out with a right click or by hand, its tunar, its pages, and one kind of thing alone
//! where that is asked for (`kinds`).

use super::kinds::{self, Kind, Sorting};
use super::pane::{FOOT_BUTTON, LINE, Pane};
use super::bags::{Things, foot, grid, head};
use super::shop::Do;
use super::Act;
use crate::extras::field::Field;

#[derive(Default)]
pub struct Vault {
    pub field: Field,
    pub sorting: Sorting,
    pub top: i32,
    pub most: i32,
    pub name: String,
    pub who: Option<u32>,
    /// where the player stood as it came up
    pub from: [f32; 3],
    pub asked: i64,
}

const GAP: f32 = 2.5;
/// The buttons under the bags' own foot.
const UNDER: f32 = 24.0;

/// As tall as what it holds.
pub fn room() -> [f32; 2] {
    let w = 306.0;
    let (cols, _, [_, ch]) = grid(w, 200.0);
    let rows = (crate::inventory::bank_cap() as i32 + cols - 1).div_euclid(cols).clamp(3, 6);
    [w, head(w) + rows as f32 * (ch + GAP) - GAP + 21.0 + UNDER]
}

impl Vault {
    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn draw(&mut self, p: &mut Pane, t: &Things, tunar: i64, busy: bool, auctions: bool) {
        let sort = crate::settings::bank_sort();
        let words = kinds::BANK.map(|b| b.1);
        let up = kinds::BANK.iter().position(|b| b.0 == sort).unwrap_or(0);
        let kind = self.sorting.kind;
        let (cols, _, cell) = grid(p.w, p.h - UNDER);
        let mut list: Vec<usize> = crate::bank::order(t.inv, sort).into_iter().filter(|&i| self.field.keeps(&t.inv.items[i].item.name)).collect();
        let room = p.h - UNDER - 20.0 - head(p.w);
        let parts = sort == crate::bank::Sort::Type && kind == Kind::All && kinds::parted(cell[1], room);
        if sort == crate::bank::Sort::Type {
            kinds::by_kind(t.inv, &mut list);
        }
        let n = kinds::count(t.inv, &list);
        list.retain(|&i| kind == Kind::All || Kind::of(&t.inv.items[i]) == kind);
        let cap = crate::inventory::bank_cap();
        let whole = kind == Kind::All && !self.field.on();
        let free = if whole && !parts { cap.saturating_sub(t.inv.items.len()) } else { 0 };
        let lines = kinds::lines(t.inv, &list, parts, free, cols as usize);
        let sw = kinds::order_box(p, &words, up, self.sorting.open);
        p.field(&mut self.field, [0.0, 0.0, p.w - sw - LINE - 6.0, LINE], &kinds::hint(kind, "Search your bank"), t.now);
        super::worth::button(p, p.w - sw - LINE - 3.0);
        kinds::row(p, LINE + 4.0, &n, kind);
        let head = head(p.w);
        if lines.is_empty() {
            kinds::nothing(p, head, self.field.on(), kind, "Nothing kept here");
        }
        self.most = kinds::shelves(p, t, &lines, &mut self.top, [head, room], cell, Act::Vault);
        foot(p, p.h - UNDER, t.inv.items.len(), cap, tunar);
        let b = |w: &str, first: bool, d: Do| (w.to_string(), first, (!busy).then_some(Act::Shop(d)));
        let mut right = vec![b("Last Page", false, Do::Page(-1)), b("Next Page", false, Do::Page(1))];
        if auctions {
            right.push(b("Auction", false, Do::Auction));
        }
        p.buttons(p.h - FOOT_BUTTON, &[b("Deposit", true, Do::Deposit), b("Withdraw", true, Do::Withdraw)], &right);
        if self.sorting.open {
            kinds::order_list(p, &words, up, sw);
        }
    }
}

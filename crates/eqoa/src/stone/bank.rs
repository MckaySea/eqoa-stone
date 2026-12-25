//! The Stone UI: what it adds to `bank.rs`, kept out of the official file.

use super::*;

impl Bank {
    /// The tunar's form put away: the money menu again, or the PC item page it
    /// was opened from.
    pub(super) fn form_done(&mut self, vui: &Vui, r: &dyn Raster) {
        self.money_reset(vui, r);
        if std::mem::take(&mut self.form_from_items) {
            self.page = Page::Items;
        }
    }

    /// The PC item page, while it has the keys.
    pub fn shelf(&mut self) -> Option<&mut crate::extras::shelf::Shelf> {
        (self.visible && self.page == Page::Items && self.item.pc).then_some(&mut self.item.page)
    }

    /// The quantity picker, while it is asking.
    pub fn picker(&mut self) -> Option<&mut Quantity> {
        (self.visible && self.page == Page::Quantity && self.item.qty.visible).then_some(&mut self.item.qty)
    }

    /// The PC item page is up, the picker or the tunar's form over it or not.
    pub fn paged(&self) -> bool {
        self.visible && self.item.pc && (matches!(self.page, Page::Items | Page::Quantity) || (self.page == Page::Deposit && self.form_from_items))
    }

    /// A key on the PC item page: a move as the lists' ✕ makes it.
    pub(super) fn page_key(&mut self, vui: &Vui, r: &dyn Raster, v: &View, key: i32, down: bool, cues: &mut Vec<i32>, out: &mut Vec<BankOut>) {
        use crate::extras::shelf::{Act, THEIRS};
        if down && matches!(key, 140 | 142) {
            return self.turn_page(v, if key == 140 { -1 } else { 1 }, cues, out);
        }
        let list = |s: usize| if s == THEIRS { v.bank } else { v.inv };
        let name = |s: usize, i: usize| list(s).items.get(i).map_or_else(String::new, |it| it.item.name.clone());
        match self.item.page.key(key, down, &name, cues) {
            Act::Close => self.back(vui, r, out),
            Act::Use(side, i) => {
                let Some(it) = list(side).items.get(i) else { return };
                if !v.idle {
                    cues.push(9);
                    return;
                }
                cues.push(13);
                let from_bank = side == THEIRS;
                self.item.from = -1;
                if it.item.max_stack != 0 && it.quantity >= 2 {
                    self.item.from = from_bank as i32;
                    self.item.qty.open(vui, r, it.quantity as i32, i as i32, -1);
                    self.item.qty.all(if from_bank { "Withdraw" } else { "Deposit" });
                    self.page = Page::Quantity;
                } else {
                    out.push(BankOut::Move(from_bank as u8, i as i32, 1));
                }
            }
            Act::Button(b @ (0 | 1)) => {
                cues.push(13);
                self.form_from_items = true;
                self.deposit_open(vui, r, v, b as i32 + 1);
            }
            Act::Button(4) => {
                // the menu's Auction (310)
                cues.push(13);
                out.push(BankOut::ChatMode(1));
                self.page = Page::Auction;
                self.sell.focus(vui, r);
                out.push(BankOut::Auction);
            }
            Act::Button(b) => self.turn_page(v, if b == 2 { -1 } else { 1 }, cues, out),
            Act::SellJunk | Act::None => {}
        }
    }

    /// The PC item page drawn (`Bank::paged`), and what is open over it.
    pub fn draw_page(&mut self, vui: &Vui, r: &mut dyn crate::ui::Layout, info: &Info, v: &View, icon: &dyn Fn(&NetItem) -> i32, can_use: &dyn Fn(&NetItem) -> bool, now: i64, cues: &mut Vec<i32>) {
        use crate::extras::shelf::{Detail, Side, THEIRS, Thing, View as Page_, thousands};
        let side = |title: &'static str, l: &'static str, room: usize| -> Side {
            let list = if l == "bank" { v.bank } else { v.inv };
            Side {
                title,
                things: list.items.iter().map(|it| Thing { it, icon: icon(it), price: None, usable: it.item.wear_slot == -1 || can_use(it) }).collect(),
                room: Some(room),
            }
        };
        let summary = format!("Carried {}   Bank {}", thousands(v.carried as i64), thousands(v.banked as i64));
        let (class, race, level) = self.item.player;
        let detail = |s: usize, i: usize| -> Detail {
            let list = if s == THEIRS { v.bank } else { v.inv };
            let Some(it) = list.items.get(i) else { return Detail::default() };
            let body = if s == THEIRS { info.bank_item(it) } else { info.inv_item(i as i32, 0) };
            Detail { body, lines: crate::compare::in_words(v.inv, it, class, race, level, info.words) }
        };
        let view = Page_ {
            title: "Bank",
            summary: &summary,
            sides: [side("BANK", "bank", crate::inventory::bank_cap()), side("YOUR ITEMS", "pack", crate::inventory::pack_cap())],
            verbs: ["Withdraw", "Deposit"],
            greeting: "Point at an item to see it. Double-click it, right-click it or drag it across to move it.",
            busy: !v.idle,
            junk: None,
            buttons: &["Add Tunar", "Take Tunar", "Bank Page \u{2013}", "Bank Page +", "Auction an Item"][..if self.menu.auction { 5 } else { 4 }],
            detail: &detail,
        };
        self.item.page.draw(r, &view, now, cues);
        match self.page {
            Page::Quantity => self.item.qty.draw(vui, r, cues),
            Page::Deposit => self.deposit.draw(vui, r, cues),
            _ => {}
        }
    }
}

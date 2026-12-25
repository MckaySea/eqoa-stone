//! The Stone UI: what it adds to `merchant.rs`, kept out of the official file.

use super::*;

/// The question's id (`MBox`) Sell Junk asks with, no item's place.
pub(super) const JUNK_ASK: i32 = -7;

impl Merchant {
    /// The PC page, while it has the keys (no question or picker over it).
    pub fn shelf(&mut self) -> Option<&mut crate::extras::shelf::Shelf> {
        (self.pc && self.visible && self.focus == Focus::List).then_some(&mut self.page)
    }

    /// The quantity picker, while it is asking.
    pub fn picker(&mut self) -> Option<&mut Quantity> {
        (self.visible && self.focus == Focus::Quantity && self.quantity.visible).then_some(&mut self.quantity)
    }

    /// The pointer over a question's buttons: the one under it is the one Enter
    /// takes.
    pub fn hover_box(&mut self, p: [f32; 2]) {
        if self.focus == Focus::MBox {
            self.mbox.point(p);
        }
    }

    /// The PC page has the window, a question over it or not.
    pub fn paged(&self) -> bool {
        self.pc && self.visible
    }

    /// A key on the PC page.
    pub(super) fn page_key(&mut self, vui: &Vui, r: &mut dyn Raster, view: &View, key: i32, down: bool, cues: &mut Vec<i32>, out: &mut Vec<MerchantOut>) {
        use crate::extras::shelf::{Act, THEIRS};
        let name = |s: usize, i: usize| {
            let l = if s == THEIRS { &view.shop.wares } else { view.info.inv };
            l.items.get(i).map_or_else(String::new, |it| it.item.name.clone())
        };
        match self.page.key(key, down, &name, cues) {
            Act::Close => out.push(MerchantOut::Close),
            Act::Use(side, i) => {
                if view.shop.pending || view.selling.is_some() {
                    cues.push(9);
                    return;
                }
                self.mode = if side == THEIRS { 2 } else { 1 };
                self.pick(vui, r, view, i as i32, cues, out);
            }
            Act::SellJunk => {
                let rate = view.shop.sell_rate;
                let n = crate::extras::marks::junk(view.info.inv, rate).len();
                if n == 0 || view.selling.is_some() {
                    cues.push(9);
                    return;
                }
                cues.push(13);
                let worth = crate::extras::shelf::thousands(crate::extras::marks::junk_worth(view.info.inv, rate));
                let s = if n == 1 { format!("Sell the item marked junk for {worth} tunar?") } else { format!("Sell the {n} items marked junk for {worth} tunar?") };
                self.mbox.prompt(&wide(&s), 1, JUNK_ASK, 0, vui.time);
                self.mbox.on_yes();
                self.focus = Focus::MBox;
            }
            Act::Button(_) | Act::None => {}
        }
    }

    /// The PC page drawn, and what is open over it.
    pub(super) fn draw_page(&mut self, vui: &Vui, r: &mut dyn Layout, view: &View, cues: &mut Vec<i32>) {
        use crate::extras::shelf::{Detail, PACK, Side, THEIRS, Thing, View as Page};
        let shop = view.shop;
        if std::mem::take(&mut self.fresh) && shop.wares.items.is_empty() {
            self.page.open(PACK);
        }
        let things = |l: &'static str, mine: bool| -> Side {
            let list = if mine { view.info.inv } else { &shop.wares };
            Side {
                title: l,
                things: list.items.iter().map(|it| Thing {
                    it,
                    icon: (view.inv_icon)(it),
                    price: Some(if mine { sell_price(it, shop.sell_rate) } else { merchant_price(it, shop.buy_rate) }),
                    usable: it.item.wear_slot == -1 || (view.can_use)(it),
                }).collect(),
                room: mine.then(crate::inventory::pack_cap),
            }
        };
        let summary = match view.selling {
            Some((n, of)) => format!("Selling {n} of {of}"),
            None => format!("{} tunar", crate::extras::shelf::thousands(view.coin as i64)),
        };
        let detail = |s: usize, i: usize| -> Detail {
            let list = if s == THEIRS { &shop.wares } else { view.info.inv };
            let Some(it) = list.items.get(i) else { return Detail::default() };
            let body = if s == THEIRS { view.info.merchant_item(it) } else { view.info.inv_item(i as i32, 0) };
            let body = if it.item.desc.trim().is_empty() || body.contains(it.item.desc.trim()) { body } else { format!("{body}\n\n{}", it.item.desc) };
            let lines = (view.words)(it);
            Detail { body, lines }
        };
        let junk = crate::extras::marks::junk(view.info.inv, shop.sell_rate).len();
        let greeting = String::from_utf16_lossy(&self.menu.text);
        let greeting = greeting.trim_end_matches('\0');
        let page = Page {
            title: "Merchant",
            summary: &summary,
            sides: [things("FOR SALE", false), things("YOUR ITEMS", true)],
            verbs: ["Buy", "Sell"],
            greeting,
            busy: shop.pending || view.selling.is_some(),
            junk: Some((junk, crate::extras::marks::junk_worth(view.info.inv, shop.sell_rate))),
            buttons: &[],
            detail: &detail,
        };
        let now = vui.time;
        self.page.draw(r, &page, now, cues);
        if self.quantity.visible {
            self.quantity.draw(vui, r, cues);
        }
        if self.focus == Focus::MBox {
            self.mbox.draw(vui, r, now);
        }
    }
}

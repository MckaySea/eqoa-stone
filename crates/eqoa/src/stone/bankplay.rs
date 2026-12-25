//! The Stone UI: what it adds to `bankplay.rs`, kept out of the official file.

use super::*;

impl Play {
    pub(in super::super) fn bank_picker(&mut self) -> Option<&mut crate::quantity::Quantity> {
        self.bank.wnd.picker()
    }

    /// The bank's item page in the PC interface (`extras::shelf`).
    pub(in super::super) fn bank_shelf(&mut self) -> Option<&mut crate::extras::shelf::Shelf> {
        if self.mode == 11 { self.bank.wnd.shelf() } else { None }
    }

    pub(in super::super) fn bank_paged(&self) -> bool {
        self.mode == 11 && self.bank.wnd.paged()
    }

    /// What the bank's window asks: of whom is targeted, as the game does, or, play
    /// going on beside the pop-up, of the banker it was opened by.
    pub(in super::super) fn bank_do(&mut self, o: BankOut) {
        let to = self.bank.banker.filter(|_| self.floats.is_open(crate::floats::Win::Bank)).unwrap_or(self.target);
        match o {
            BankOut::Close => self.bank_close(),
            BankOut::ChatMode(m) => {
                if let Some(c) = self.wnd_chat.as_mut() {
                    c.mode = m;
                }
            }
            BankOut::Move(from_bank, slot, n) => {
                // VIBankControl::Move: the record's key in the list it leaves
                let list = if from_bank != 0 { &self.dump.bank.items } else { &self.dump.inventory };
                if let Some(it) = list.items.get(slot.max(0) as usize).filter(|_| slot >= 0) {
                    let mut w = net::stream::Writer::op(0x1254);
                    w.u32(to).u8(from_bank).u32(it.inv_index).signed(n as i64);
                    self.session.send(&w.data);
                    self.bank.state = 2;
                }
            }
            BankOut::MoveMoney(dir, n) => {
                let mut w = net::stream::Writer::op(0x1255);
                w.u32(to).u8(dir).signed(n as i64);
                self.session.send(&w.data);
                self.bank.state = 1;
            }
            // the pop-up's own page for it, the banker still at hand
            BankOut::Auction => {
                if self.floats_on() {
                    if let Some(c) = self.wnd_chat.as_mut() {
                        c.mode = 0;
                    }
                    self.bank_close();
                    self.open_house(crate::floats::auction::SELL);
                }
            }
            BankOut::Sell(slot, n, a, b, c) => {
                // VIBankControl::Sell: the bank record's key, the count
                // (the live client's quantity), state 3
                if let Some(it) = self.dump.bank.items.items.get(slot.max(0) as usize).filter(|it| slot >= 0 && crate::extras::marks::locked(it)) {
                    let text = format!("{} is locked. Unlock it to sell it.", it.item.name);
                    self.add_chat(text, [1.0, 0.25, 0.25, 1.0]);
                } else if let Some(it) = self.dump.bank.items.items.get(slot.max(0) as usize).filter(|_| slot >= 0) {
                    let msg = crate::auction::Auction::sell(to, it.inv_index, n, a, b, c);
                    self.session.send(&msg);
                    self.bank.state = 3;
                }
            }
            BankOut::CannotSell => {
                let text = self.words.as_ref().map_or_else(String::new, |w| w.get(1727, 0).to_string());
                self.add_chat(text, [1.0, 0.25, 0.25, 1.0]);
            }
            // the bank's page (petition 3297): the server's own "/bank
            // next" or "/bank prev", sent as the chat line sends it typed
            BankOut::Page(d) => {
                self.bank.page_quiet = Some(web_time::Instant::now() + PAGE_QUIET);
                self.chat_line(crate::bank::page_line(d))
            }
        }
    }
}

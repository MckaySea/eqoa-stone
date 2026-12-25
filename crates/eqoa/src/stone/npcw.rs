//! The Stone UI: what it adds to `npcw.rs`, kept out of the official file.

use super::*;

impl NpcWindows {
    /// The corpse's window put away: nothing more is taken by itself.
    pub(in super::super) fn loot_done(&mut self) {
        self.loot.visible = false;
        self.auto_loot = AutoLoot::default();
    }
}

impl Play {
    /// The merchant's page in the PC interface (`extras::shelf`).
    pub(in super::super) fn merchant_shelf(&mut self) -> Option<&mut crate::extras::shelf::Shelf> {
        if self.mode == 10 { self.npcw.merchant.shelf() } else { None }
    }

    pub(in super::super) fn merchant_picker(&mut self) -> Option<&mut crate::quantity::Quantity> {
        self.npcw.merchant.picker()
    }

    /// The pointer over the merchant's question (`Merchant::hover_box`).
    pub(in super::super) fn merchant_hover(&mut self, p: [f32; 2]) {
        self.npcw.merchant.hover_box(p);
    }

    pub(in super::super) fn merchant_paged(&self) -> bool {
        self.mode == 10 && self.npcw.merchant.paged()
    }

    /// What a corpse's window asks.
    pub(in super::super) fn loot_do(&mut self, o: LootOut) {
        match o {
            LootOut::Close if self.floats.loot.on => self.leave_loot(),
            LootOut::Close => self.session.send_opcode(0x0016),
            LootOut::One(key, n) => {
                // SendLoot(25, key, n)
                let mut w = net::stream::Writer::op(0x0019);
                w.u32(key as u32).u32(n as u32);
                self.session.send(&w.data);
            }
            LootOut::All => self.session.send_opcode(0x001A),
            // the master looter's (`masterloot`): to the server, which says
            // what it did in raid chat and sends the corpse again
            LootOut::Assign { key, id } => {
                self.session.send_raid_command(net::raid::Command::Assign { key, id });
            }
            LootOut::Abandon => {
                self.session.send_raid_command(net::raid::Command::Abandon);
            }
        }
    }

    /// What a merchant's window asks.
    pub(in super::super) fn merchant_do(&mut self, o: MerchantOut) {
        match o {
            MerchantOut::Locked(i) => {
                let name = self.dump.inventory.items.get(i.max(0) as usize).map_or("It", |it| it.item.name.as_str());
                self.add_chat(format!("{name} is locked. Unlock it to sell it."), [1.0, 0.25, 0.25, 1.0]);
            }
            MerchantOut::SellJunk => {
                let now = self.session.now() as i64;
                self.extras.sale.start(&self.dump.inventory, self.npcw.shop.sell_rate, now);
            }
            MerchantOut::Close => self.merchant_close(),
            MerchantOut::ChatMode(m) => self.chat_mode(m),
            MerchantOut::Buy(i, n) => {
                // MerchantRequest: SendOpSigned2Int(74, i, n, id)
                let mut w = net::stream::Writer::op(0x004A);
                w.signed(i as i64).signed(n as i64).u32(self.npcw.shop.id.unwrap_or(u32::MAX));
                self.session.send(&w.data);
                self.npcw.shop.pending = true;
            }
            MerchantOut::Sell(i, n) => {
                // SellItem: SendOpIntSignedInt(75, key, n, id), while it holds that many
                if let Some(it) = self.dump.inventory.items.get(i.max(0) as usize).filter(|it| i >= 0 && it.quantity >= n as i64) {
                    let mut w = net::stream::Writer::op(0x004B);
                    w.u32(it.inv_index).signed(n as i64).u32(self.npcw.shop.id.unwrap_or(u32::MAX));
                    self.session.send(&w.data);
                    self.npcw.shop.pending = true;
                }
            }
            MerchantOut::Word(id) => self.show_word(id),
        }
    }

    /// 268 from the ask: TradeSetup, TradeSend2.
    pub(in super::super) fn trade_agreed(&mut self) {
        let coin = self.coin();
        self.npcw.trade_state.setup(&self.dump.inventory, coin);
        self.trade_send(2);
    }

    /// What a trade's window asks.
    pub(in super::super) fn trade_do(&mut self, o: TradeOut) {
        match o {
            TradeOut::Cancel => self.trade_cancel(),
            TradeOut::Agree => self.trade_agreed(),
            TradeOut::Add(i, n) => match self.npcw.trade_state.send_add(i, n) {
                Some(m) if self.npcw.trade_state.with != u32::MAX => self.session.send(&m),
                _ => self.trade_done(),
            },
            TradeOut::Remove(i) => {
                if self.npcw.trade_state.with == u32::MAX {
                    self.trade_done();
                } else if let Some(m) = self.npcw.trade_state.send_remove(i) {
                    self.session.send(&m);
                }
            }
            TradeOut::Money(x) => {
                if self.npcw.trade_state.with == u32::MAX {
                    self.trade_done();
                } else {
                    let m = self.npcw.trade_state.send_money(x);
                    self.session.send(&m);
                }
            }
            TradeOut::Accept => self.trade_send(6),
            TradeOut::Unaccept => self.trade_send(7),
            TradeOut::Chat(text) => {
                if !text.is_empty() {
                    self.chat_line(&text);
                }
            }
        }
    }
}

//! `Play`'s half of the windows that stand beside the bags (a merchant's goods, the
//! bank, a trade), of how many (`floats::count`) and of the game's menu
//! (`floats::escape`). What goes to the server is what the full pages send.

use super::Play;
use crate::bank::BankOut;
use crate::extras::marks;
use crate::floats::count::{self, Count, What};
use crate::floats::escape::{self, Entry, Row, Section};
use crate::floats::{Answer, Ask, Win, shop, swap};
use crate::merchant::{MerchantOut, merchant_price, sell_price};
use crate::sound::Cue;
use crate::trade::TradeOut;
use net::dump::NetItem;

const RED: [f32; 4] = [1.0, 0.25, 0.25, 1.0];
/// Farther than this from whom they are talking to, the player has walked away.
const AWAY: f32 = 18.0;
/// Something asked that is never answered holds nothing up longer than this.
const WAIT: i64 = 8_000;

impl Play {
    // ---- up, and away -------------------------------------------------------

    /// One of the three as it comes up: the bags beside it, where they were not.
    pub(super) fn beside_bags(&mut self, w: Win) {
        if !self.floats.is_open(Win::Bags) {
            self.floats.raise(Win::Bags);
            self.floats.raise(w);
            self.floats.bags_for = Some(w);
        }
    }

    /// And as it goes: they go with it, where it brought them.
    pub(super) fn bags_after(&mut self, w: Win) {
        if self.floats.bags_for == Some(w) {
            self.floats.bags_for = None;
            self.floats.close(Win::Bags);
        }
        self.floats.count = None;
    }

    /// Who the player is talking to: their id and name, `first` where they are in
    /// view, else whom is targeted.
    pub(super) fn talking_to(&self, first: Option<u32>) -> (Option<u32>, String) {
        for id in [first, Some(self.target)].into_iter().flatten() {
            if let Some(e) = self.entities.slots.iter().flatten().find(|e| e.id == id)
                && let Some(c) = e.creature.as_ref()
            {
                return (Some(id), c.name.clone());
            }
        }
        (None, String::new())
    }

    /// The player gone from where they were (`from`) as they began with `who`, and from
    /// `who` too. Standing still never is.
    pub(super) fn walked_away(&self, who: Option<u32>, from: [f32; 3]) -> bool {
        let Some(id) = who else { return false };
        let near = self.entities.slots.iter().flatten().any(|e| e.id == id && self.floats.far(e.pos) <= AWAY);
        self.floats.far(from) > AWAY && !near
    }

    pub(super) fn adopt_shop(&mut self) {
        self.npcw.merchant_open = false;
        let (who, name) = self.talking_to(self.npcw.shop.id);
        let ctx = vi::ui::ExpandContext { player_name: self.dump.player.name.clone(), ..Default::default() };
        let said = String::from_utf16_lossy(&vi::ui::expand(&self.npcw.shop.greeting, 256, true, &ctx));
        let here = self.floats.here;
        let s = &mut self.floats.shop;
        (s.who, s.name, s.top, s.from) = (who, name, 0, here);
        s.field.clear();
        // (their name over it is the window's title)
        let said = said.trim_end_matches('\0').trim();
        s.greeting = said.strip_prefix(s.name.as_str()).filter(|_| !s.name.is_empty()).unwrap_or(said).replace('\n', " ").trim().to_string();
        self.beside_bags(Win::Merchant);
    }

    pub(super) fn adopt_bank(&mut self) {
        self.bank.open = false;
        let (who, name) = self.talking_to(self.bank.banker);
        let here = self.floats.here;
        let v = &mut self.floats.vault;
        (v.who, v.name, v.top, v.from) = (who, name, 0, here);
        v.field.clear();
        self.beside_bags(Win::Bank);
    }

    /// Someone asks to trade: asked over the windows, play going on under it.
    pub(super) fn adopt_trade_ask(&mut self) {
        self.npcw.trade_ask = false;
        self.mode = 0;
        let name = self.trade_name();
        let rest = self.words.as_ref().map_or_else(|| "wants to trade with you.".to_string(), |w| w.get(472, 0).trim_end_matches('\0').to_string());
        self.floats.ask = Some(Ask { words: format!("{name} {rest}"), answers: vec![("Trade".into(), Answer::Trade(true)), ("No Thanks".into(), Answer::Trade(false))] });
        self.cues.push(Cue::Ui(15));
    }

    pub(super) fn adopt_trade(&mut self) {
        self.npcw.trade_start = false;
        self.npcw.trade.i_accepted = false;
        self.npcw.trade.they_accepted = false;
        self.chat_mode(0);
        self.beside_bags(Win::Trade);
    }

    /// A trade asked about or under way in the pop-ups.
    pub(super) fn trade_floats(&self) -> bool {
        self.floats.is_open(Win::Trade) || self.floats.ask.as_ref().is_some_and(|a| a.answers.iter().any(|x| matches!(x.1, Answer::Trade(_))))
    }

    /// The trade over: what of it is up put away.
    pub(super) fn trade_floats_done(&mut self) {
        if self.floats.ask.as_ref().is_some_and(|a| a.answers.iter().any(|x| matches!(x.1, Answer::Trade(_)))) {
            self.floats.ask = None;
        }
        if self.floats.is_open(Win::Trade) {
            self.floats.close(Win::Trade);
            self.bags_after(Win::Trade);
        }
    }

    /// Before each frame: whoever was walked away from is left, and what they never
    /// answered is waited for no longer.
    pub(super) fn step_shops(&mut self) {
        let now = self.session.now() as i64;
        if self.floats.is_open(Win::Merchant) && (self.npcw.shop.id.is_none() || self.walked_away(self.floats.shop.who, self.floats.shop.from)) {
            self.close_float(Win::Merchant);
        }
        if self.floats.is_open(Win::Bank) && self.walked_away(self.floats.vault.who, self.floats.vault.from) {
            self.close_float(Win::Bank);
        }
        if self.floats.is_open(Win::Merchant) && self.npcw.shop.pending && now - self.floats.shop.asked > WAIT {
            self.npcw.shop.pending = false;
        }
        if self.floats.is_open(Win::Bank) && matches!(self.bank.state, 1 | 2) && now - self.floats.vault.asked > WAIT {
            self.bank.state = 0;
        }
        // what is asked about gone
        let gone = self.floats.count.as_ref().is_some_and(|q| match q.what {
            What::Buy(i) => !self.floats.is_open(Win::Merchant) || i >= self.npcw.shop.wares.items.len(),
            What::Sell(id) => !self.floats.is_open(Win::Merchant) || self.item_by_id(id).is_none(),
            What::Store(id) => !self.floats.is_open(Win::Bank) || self.item_by_id(id).is_none(),
            What::Take(id) => !self.floats.is_open(Win::Bank) || self.kept(id).is_none(),
            What::Deposit | What::Withdraw => !self.floats.is_open(Win::Bank),
            What::Offer(_) | What::Tunar => !self.floats.is_open(Win::Trade),
        });
        if gone {
            self.floats.count = None;
        }
    }

    // ---- what is done in them -----------------------------------------------

    /// The window that takes what is right-clicked in the bags: the one in front of
    /// the three.
    pub(super) fn taker(&self) -> Option<Win> {
        self.floats.open.iter().rev().copied().find(|w| matches!(w, Win::Merchant | Win::Bank | Win::Trade))
    }

    /// The bank's record with this inventory id, by its place.
    pub(super) fn kept(&self, id: u32) -> Option<usize> {
        self.dump.bank.items.items.iter().position(|it| it.inv_index == id)
    }

    fn no(&mut self, why: String) {
        if !why.is_empty() {
            self.add_chat(why, RED);
        }
        self.cues.push(Cue::Ui(9));
    }

    fn icon_of(it: &NetItem) -> i64 {
        crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS)
    }

    fn ask_count(&mut self, q: Count) {
        self.floats.type_in(None);
        self.floats.menu = None;
        self.floats.count = Some(q);
        self.cues.push(Cue::Ui(13));
    }

    /// The pack's item `i` given to whichever of them is up: sold, put away, put in
    /// the trade. All of it, or with `some` how many asked first.
    pub(super) fn hand_over(&mut self, i: usize, some: bool) {
        let Some(w) = self.taker() else { return };
        let Some(it) = self.dump.inventory.items.get(i) else { return };
        let (id, n, name, icon) = (it.inv_index, it.quantity as i32, it.item.name.clone(), Self::icon_of(it));
        match w {
            Win::Merchant => {
                if self.npcw.shop.pending || self.extras.sale.running() {
                    return self.no(String::new());
                }
                if marks::locked(it) {
                    self.cues.push(Cue::Ui(9));
                    return self.merchant_do(MerchantOut::Locked(i as i32));
                }
                if some && n > 1 {
                    let each = i64::from(sell_price(it, self.npcw.shop.sell_rate));
                    return self.ask_count(Count::new(&name, icon, "Sell", What::Sell(id), n, n, Some(each)));
                }
                self.sell_some(id, n);
            }
            Win::Bank => {
                if self.bank.state != 0 {
                    return self.no(String::new());
                }
                if some && n > 1 {
                    return self.ask_count(Count::new(&name, icon, "Store", What::Store(id), n, n, None));
                }
                self.store(id, n);
            }
            _ => {
                let inv = &self.npcw.trade_state.inv;
                let Some(k) = crate::inventory::find(inv, id) else { return self.no(String::new()) };
                let left = inv.items[k].quantity as i32;
                if self.npcw.trade_state.mine.len() >= 4 && !self.npcw.trade_state.mine.iter().any(|o| o.item.inv_index == id) {
                    return self.no("A trade holds four things from each side.".into());
                }
                if some && left > 1 {
                    return self.ask_count(Count::new(&name, icon, "Offer", What::Offer(id), left, left, None));
                }
                self.cues.push(Cue::Ui(13));
                self.trade_do(TradeOut::Add(k, left));
            }
        }
    }

    /// `n` of a thing carried sold, asked about first where the merchant's own page
    /// asks (`Merchant::sell`).
    fn sell_some(&mut self, id: u32, n: i32) {
        let Some(i) = self.item_by_id(id) else { return };
        let it = &self.dump.inventory.items[i];
        let word = |w: i32| self.words.as_ref().map_or_else(String::new, |t| crate::livewords::word(t, w, 0).trim_end_matches('\0').replacen("%S", &it.item.name, 1).replacen("%s", &it.item.name, 1));
        let warn = if it.equip_slot != -1 {
            Some(word(930))
        } else if it.quick_slot >= 0 {
            Some(word(931))
        } else if it.item.no_trade > 0 {
            Some(word(932))
        } else if !crate::infotext::is_misc(it) && marks::of(&it.item.name) != Some(marks::Mark::Junk) {
            Some(word(1842))
        } else {
            None
        };
        match warn {
            Some(words) => {
                let worth = i64::from(sell_price(it, self.npcw.shop.sell_rate)) * i64::from(n);
                let words = format!("{words} You get {} tunar.", crate::extras::shelf::thousands(worth));
                self.floats.ask = Some(Ask { words, answers: vec![("Sell It".into(), Answer::Sell(id, n)), ("Keep It".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(15));
            }
            None => self.sell_now(id, n),
        }
    }

    pub(super) fn sell_now(&mut self, id: u32, n: i32) {
        if let Some(i) = self.item_by_id(id).filter(|_| self.floats.is_open(Win::Merchant)) {
            self.floats.shop.asked = self.session.now() as i64;
            self.merchant_do(MerchantOut::Sell(i as i32, n));
        }
    }

    fn store(&mut self, id: u32, n: i32) {
        if let Some(i) = self.item_by_id(id) {
            self.floats.vault.asked = self.session.now() as i64;
            self.bank_do(BankOut::Move(0, i as i32, n));
        }
    }

    /// The bank's record `i` taken out: all of it, or how many asked.
    pub(super) fn take_out(&mut self, i: usize, some: bool) {
        let Some(it) = self.dump.bank.items.items.get(i) else { return };
        if self.bank.state != 0 {
            return self.no(String::new());
        }
        let (id, n) = (it.inv_index, it.quantity as i32);
        if some && n > 1 {
            let q = Count::new(&it.item.name, Self::icon_of(it), "Take", What::Take(id), n, n, None);
            return self.ask_count(q);
        }
        self.floats.vault.asked = self.session.now() as i64;
        self.bank_do(BankOut::Move(1, i as i32, n));
    }

    /// The merchant's ware `i`: one bought at once, or (`ask`) how many asked first,
    /// or whether at all of one that comes singly.
    pub(super) fn buy(&mut self, i: usize, ask: bool) {
        let Some(it) = self.npcw.shop.wares.items.get(i) else { return };
        if self.npcw.shop.pending || self.extras.sale.running() {
            return self.no(String::new());
        }
        let (each, purse) = (i64::from(merchant_price(it, self.npcw.shop.buy_rate)), self.dump.player.p34);
        if each > purse {
            let s = format!("You need {} tunar for {}.", crate::extras::shelf::thousands(each), it.item.name);
            return self.no(s);
        }
        if !ask {
            return self.buy_now(i, 1);
        }
        if it.item.max_stack > 1 {
            let afford = if each > 0 { purse / each } else { i64::MAX };
            let most = it.item.max_stack.min(afford) as i32;
            let q = Count::new(&it.item.name, Self::icon_of(it), "Buy", What::Buy(i), 1, most, Some(each));
            return self.ask_count(q);
        }
        let words = format!("Buy {} for {} tunar?", it.item.name, crate::extras::shelf::thousands(each));
        self.floats.ask = Some(Ask { words, answers: vec![("Buy It".into(), Answer::BuyWare(i, 1)), ("Never Mind".into(), Answer::Keep)] });
        self.cues.push(Cue::Ui(13));
    }

    pub(super) fn buy_now(&mut self, i: usize, n: i32) {
        if self.floats.is_open(Win::Merchant) && i < self.npcw.shop.wares.items.len() {
            self.floats.shop.asked = self.session.now() as i64;
            self.merchant_do(MerchantOut::Buy(i as i32, n));
        }
    }

    pub(super) fn shop_act(&mut self, d: shop::Do) {
        use shop::Do;
        match d {
            Do::Junk => {
                let rate = self.npcw.shop.sell_rate;
                let n = marks::junk(&self.dump.inventory, rate).len();
                let worth = crate::extras::shelf::thousands(marks::junk_worth(&self.dump.inventory, rate));
                let words = if n == 1 { format!("Sell the item marked junk for {worth} tunar?") } else { format!("Sell the {n} items marked junk for {worth} tunar?") };
                self.floats.ask = Some(Ask { words, answers: vec![("Sell Them".into(), Answer::SellJunk), ("Keep Them".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(13));
            }
            Do::Deposit | Do::Withdraw => {
                let (what, verb, most) = if d == Do::Deposit { (What::Deposit, "Deposit", self.dump.player.p34) } else { (What::Withdraw, "Withdraw", self.dump.player.p38) };
                if most <= 0 {
                    return self.no(if d == Do::Deposit { "You are not carrying any tunar." } else { "There is no tunar in your bank." }.into());
                }
                let most = most.min(i64::from(i32::MAX)) as i32;
                self.ask_count(Count::new(if d == Do::Deposit { "Tunar into the bank" } else { "Tunar out of the bank" }, 0, verb, what, most, most, None));
            }
            Do::Page(n) => {
                self.cues.push(Cue::Ui(11));
                self.floats.vault.top = 0;
                self.bank_do(BankOut::Page(n));
            }
            Do::Auction => self.open_house(crate::floats::auction::SELL),
        }
    }

    pub(super) fn swap_act(&mut self, d: swap::Do) {
        use swap::Do;
        match d {
            Do::Mine(i) => {
                self.cues.push(Cue::Ui(8));
                self.trade_do(TradeOut::Remove(i));
            }
            Do::Theirs(_) | Do::Hole => {}
            Do::Tunar => {
                let st = &self.npcw.trade_state;
                let all = st.carried.saturating_add(st.my_money);
                if all <= 0 {
                    return self.no("You are not carrying any tunar.".into());
                }
                let mut q = Count::new("Tunar for the trade", 0, "Offer", What::Tunar, st.my_money, all, None);
                q.least = 0;
                self.ask_count(q);
            }
            Do::Accept(yes) => {
                self.cues.push(Cue::Ui(13));
                self.npcw.trade.i_accepted = yes;
                self.trade_do(if yes { TradeOut::Accept } else { TradeOut::Unaccept });
            }
            Do::Cancel => {
                self.cues.push(Cue::Ui(8));
                self.close_float(Win::Trade);
            }
        }
    }

    // ---- how many -----------------------------------------------------------

    pub(super) fn count_act(&mut self, d: count::Do, x: f32) {
        let Some(q) = self.floats.count.as_mut() else { return };
        match d {
            count::Do::Step(n) => q.set(i64::from(q.n) + i64::from(n)),
            count::Do::All => q.set(i64::from(q.most)),
            count::Do::Bar(ends) => q.slide(x, ends),
            count::Do::Yes => return self.count_done(true),
            count::Do::No => return self.count_done(false),
        }
        self.cues.push(Cue::Ui(11));
    }

    pub(crate) fn count_key(&mut self, k: &crate::extras::field::Typed) {
        if let Some(yes) = self.floats.count.as_mut().and_then(|q| q.key(k)) {
            self.count_done(yes);
        }
    }

    fn count_done(&mut self, yes: bool) {
        let Some(q) = self.floats.count.take() else { return };
        if !yes {
            return self.cues.push(Cue::Ui(8));
        }
        if q.n < q.least {
            self.floats.count = Some(q);
            return self.cues.push(Cue::Ui(9));
        }
        let n = q.n;
        self.cues.push(Cue::Ui(13));
        match q.what {
            What::Buy(i) => self.buy_now(i, n),
            What::Sell(id) => self.sell_some(id, n),
            What::Store(id) => self.store(id, n),
            What::Take(id) => {
                if let Some(i) = self.kept(id) {
                    self.floats.vault.asked = self.session.now() as i64;
                    self.bank_do(BankOut::Move(1, i as i32, n));
                }
            }
            What::Offer(id) => {
                if let Some(k) = crate::inventory::find(&self.npcw.trade_state.inv, id) {
                    self.trade_do(TradeOut::Add(k, n));
                }
            }
            What::Deposit | What::Withdraw => {
                if self.bank.state != 0 {
                    return self.no(String::new());
                }
                self.floats.vault.asked = self.session.now() as i64;
                self.bank_do(BankOut::MoveMoney((q.what == What::Withdraw) as u8, n));
            }
            What::Tunar => self.trade_do(TradeOut::Money(n)),
        }
    }

    // ---- the game's menu ----------------------------------------------------

    /// The start menu as the settings window's other tab: true where that is how it comes.
    pub(super) fn open_escape(&mut self) -> bool {
        if !self.floats_on() || self.start.is_none() {
            return false;
        }
        self.set_mode_zero();
        self.floats.raise(Win::Options);
        self.floats.keyed = Some(Win::Options);
        self.adopt_settings();
        self.floats.settings.tab(1);
        true
    }

    /// The start menu's tree laid out for it, as this server has it now.
    pub(super) fn escape_rows(&mut self, vui: &vi::ui::Vui) -> Vec<Row> {
        let bank_tables = crate::live::features().auction(self.dump.bank.p78cc);
        let test = self.admin.part.test_entry();
        let expansion = self.session.expansion;
        let Some(s) = self.start.as_mut() else { return Vec::new() };
        s.pick_test(bank_tables, expansion, test);
        super::liveplay::group_menu(&mut s.menus);
        let menus = &s.menus;
        let entry = |e: &crate::client_image::MenuEntry| -> Option<Entry> {
            let (text, dim) = crate::startmenu::MainMenu::entry_text(vui, menus, e);
            let text = text.trim_end_matches('\0').trim().to_string();
            let key = super::SHORTCUTS.iter().position(|s| s.2 == e.msg).and_then(super::window_key_name);
            (!text.is_empty()).then_some(Entry { text, dim, key, msg: e.msg, id: e.id })
        };
        // a menu's own entries, then each menu in it under its name
        fn open(menus: &crate::client_image::Menus, m: usize, trail: &str, depth: usize, entry: &dyn Fn(&crate::client_image::MenuEntry) -> Option<Entry>, seen: &mut Vec<usize>, out: &mut Vec<Section>) {
            let Some(menu) = menus.list.get(m).filter(|_| depth < 6) else { return };
            let mut own: Vec<Entry> = menu.entries.iter().filter(|e| e.msg != 0).filter_map(entry).collect();
            // the experience tracker's, after the factions'
            if let (Some(i), Some(n)) = (own.iter().position(|e| e.msg == 0xAA00_0001), super::SHORTCUTS.iter().position(|s| s.0 == super::EXPERIENCE)) {
                own.insert(i + 1, Entry { text: super::SHORTCUTS[n].1.into(), dim: false, key: super::window_key_name(n), msg: super::SHORTCUTS[n].2, id: 0 });
            }
            if !own.is_empty() {
                out.push(Section { title: trail.to_string(), entries: own });
            }
            for e in menu.entries.iter().filter(|e| e.msg == 0) {
                if let (Some(sub), Some(t)) = (e.sub, entry(e)) {
                    // the leader's Loot Rules are in Group and in its Raid too: once is enough here
                    if crate::startmenu::own_entry(e) && seen.contains(&sub) {
                        continue;
                    }
                    seen.push(sub);
                    let name = if depth == 0 { t.text } else { format!("{trail} \u{203a} {}", t.text) };
                    open(menus, sub, &name, depth + 1, entry, seen, out);
                }
            }
        }
        let Some(top) = menus.list.get(s.menu.main.menu) else { return Vec::new() };
        let mut rows: Vec<Row> = top.entries
            .iter()
            .filter_map(|e| {
                let t = entry(e)?;
                match (e.msg, e.sub) {
                    (escape::OPTIONS | escape::QUIT, _) => None,
                    (0, Some(sub)) => {
                        let mut sections = Vec::new();
                        open(menus, sub, &t.text, 0, &entry, &mut Vec::new(), &mut sections);
                        Some(Row::Category(t.text, sections))
                    }
                    (0, None) => None,
                    _ => Some(Row::Now(t)),
                }
            })
            .collect();
        // Quick Actions after the last that is done at once (Quest), else at the end
        let key = super::stone_ui::row_key("quick_chat");
        let at = rows.iter().rposition(|r| !r.category()).map_or(rows.len(), |i| i + 1);
        rows.insert(at, Row::Now(Entry { text: Win::Quick.title().into(), dim: false, key, msg: escape::QUICK, id: 0 }));
        rows
    }

    pub(super) fn escape_act(&mut self, d: escape::Do) {
        use escape::Do;
        match d {
            Do::Category(n) => {
                self.floats.settings.choose_category(n);
                self.cues.push(Cue::Ui(11));
            }
            Do::Quit => self.escape_send(escape::QUIT, 0),
            Do::Send(msg, id) => self.escape_send(msg, id),
        }
    }

    fn escape_send(&mut self, msg: u32, id: i32) {
        self.close_float(Win::Options);
        // changes to be kept or not first
        if self.floats.is_open(Win::Options) {
            return;
        }
        if msg == escape::QUICK {
            if !self.floats.is_open(Win::Quick) {
                self.toggle_float(Win::Quick);
            }
            return;
        }
        self.cues.push(Cue::Ui(13));
        // a window with a pop-up of its own is that one
        if let Some(n) = super::SHORTCUTS.iter().position(|s| s.2 == msg) {
            let up = crate::floats::Win::of_letter(super::SHORTCUTS[n].0).is_some_and(|w| self.floats.is_open(w));
            if !up {
                self.open_window(n);
            }
            return;
        }
        self.start_actions(vec![(msg, id)]);
    }
}

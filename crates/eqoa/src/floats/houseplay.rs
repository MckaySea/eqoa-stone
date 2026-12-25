//! `Play`'s half of the auction house's window (`floats::auction`): what opens it,
//! what is asked and heard, and what its parts do.

use super::Play;
use crate::auction::Auction;
use crate::auctionwnd as wnd;
use crate::extras::shelf::thousands;
use crate::floats::auction::{self as house, Do, Line, Lot, Want};
use crate::floats::{Answer, Ask, Tip, Win};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;

/// How near a banker must stand for a sale (the server's own reach).
const REACH: f32 = 10.0;
/// An order that is never answered is given up.
const WAIT: i64 = 12_000;

impl Play {
    /// This server has an auction house: the dump's flag, or the feature word's.
    pub(super) fn has_auctions(&self) -> bool {
        crate::live::features().auction(self.dump.bank.p78cc)
    }

    /// The auction house up on `tab`.
    pub(super) fn open_house(&mut self, tab: usize) {
        self.house_who();
        self.floats.house.begin(tab);
        self.floats.raise(Win::Auction);
        self.floats.keyed = Some(Win::Auction);
        self.cues.push(Cue::Ui(13));
    }

    fn house_who(&mut self) {
        let pl = &self.dump.player;
        self.floats.house.who([pl.class as i32, pl.race as i32, pl.level as i32]);
    }

    /// The banker last talked to, while they are at hand.
    pub(super) fn banker_near(&self) -> Option<u32> {
        let id = self.bank.banker?;
        let e = self.entities.slots.iter().flatten().find(|e| e.id == id)?;
        (self.floats.far(e.pos) <= REACH).then_some(id)
    }

    /// What it is waiting to ask, asked once the bank waits for nothing else.
    pub(super) fn step_house(&mut self) {
        if !self.floats.is_open(Win::Auction) {
            return;
        }
        self.house_who();
        let now = self.session.now() as i64;
        let h = &mut self.floats.house;
        if matches!(self.bank.state, 3 | 4) && now - h.ordered >= WAIT {
            self.bank.state = 0;
            h.said = Some(("The auction house did not answer. Try again.".into(), [1.0, 0.45, 0.38, 1.0]));
        }
        let was = h.waiting.is_some();
        // (5 and 6, a page or the bidders, are only ever its own: one asked for before
        // it was put away and opened again is not waited for)
        let m = h.ask(&mut self.bank.auction, &self.dump.bank, !matches!(self.bank.state, 1..=4), now);
        if let Some(m) = m {
            self.bank.state = if matches!(h.waiting, Some((Want::History(_), _))) { 6 } else { 5 };
            self.session.send(&m);
        } else if was && h.waiting.is_none() {
            self.bank.state = 0;
        }
    }

    /// 0x1206, after `Recv1206` has read it.
    pub(super) fn house_told(&mut self, data: &[u8]) {
        let (h, a) = (&mut self.floats.house, &self.bank.auction);
        match data.first() {
            Some(129) if a.p7860 == 0 => h.page(a),
            Some(128) => h.refused(),
            Some(130) => {
                h.item = None;
                h.said.get_or_insert_with(|| ("It is up for auction.".into(), GOLD));
            }
            Some(135 | 136) => h.bidders(a),
            Some(137) => {
                if let Some((it, [lead, high, next])) = Auction::read_update(data) {
                    h.changed(&Lot { it, lead, high, next });
                }
            }
            _ => {}
        }
    }

    /// 0x00D7: what was asked for is not to be, said where the server did not say why.
    pub(super) fn house_refused(&mut self) {
        let state = self.bank.state;
        let h = &mut self.floats.house;
        h.refused();
        let red = [1.0, 0.45, 0.38, 1.0];
        match state {
            3 => {
                h.said.get_or_insert_with(|| ("That was not put up. Stand beside a banker and try again.".into(), red));
            }
            4 => {
                h.said.get_or_insert_with(|| ("The auction house would not take that.".into(), red));
            }
            _ => {}
        }
    }

    /// A line of the server's, which may be about what was just asked for.
    pub(super) fn house_hears(&mut self, text: &str, color: [f32; 4]) {
        let (red, cyan) = (color[0] > 0.9 && color[1] < 0.4 && color[2] < 0.4, color[0] < 0.3 && color[1] > 0.9 && color[2] > 0.9);
        if (red || cyan) && self.floats.is_open(Win::Auction) {
            let now = self.session.now() as i64;
            self.floats.house.hear(text, color, now);
        }
    }

    /// The wear slots and the attack types a search may ask for, by name.
    pub(super) fn house_kinds(&self, vui: &vi::ui::Vui) -> [Vec<(i32, String)>; 2] {
        let word = |id: i32| house::tidy(vui.words.get(id, vui.language));
        let empty = Vec::new();
        let attacks = self.start.as_ref().map_or(&empty, |s| &s.attack_words);
        let slots = wnd::kinds(7)
            .into_iter()
            .filter_map(|v| {
                Some((
                    v,
                    match v {
                        house::ANY_SLOT => "Any slot".to_string(),
                        -1 => "Not worn".to_string(),
                        wnd::WEAR_CRAFTING => "Crafting".to_string(),
                        _ => word(crate::infotext::wear_slot_word(i64::from(v))?),
                    },
                ))
            })
            .collect();
        let weapons = wnd::kinds(8)
            .into_iter()
            .filter_map(|v| Some((v, if v == house::ANY_WEAPON { "Any weapon".to_string() } else { word(crate::infotext::attack_word(attacks, i64::from(v))?) })))
            .filter(|(_, w)| !w.trim().is_empty())
            .collect();
        [slots, weapons]
    }

    /// Its line taken up by its own field: the item's name, or what is in the bank.
    pub(super) fn house_find(&mut self) {
        let l = if self.floats.house.tab == house::SELL { Line::Find } else { Line::Name };
        self.floats.type_in(None);
        self.floats.house.type_in(l);
    }

    pub(super) fn house_act(&mut self, d: Do) {
        let h = &mut self.floats.house;
        if !matches!(d, Do::Line(_)) {
            h.settle();
        }
        let mut cue = 11;
        match d {
            Do::Pick(which, id) => {
                if let Some(vui) = self.hud.as_ref().map(|h| &h.0) {
                    let all = self.group_names(vui);
                    self.floats.house.pick(which, id, &all[which]);
                }
            }
            Do::Any(which) => h.any(which),
            Do::Usable => h.usable = !h.usable,
            Do::Ended => h.ended = !h.ended,
            Do::Step(which, d) => h.step(which, d),
            Do::Line(l) => h.type_in(l),
            Do::Open(which) => h.open = if h.open == Some(which) { None } else { Some(which) },
            Do::Choose(which, v) => {
                *(if which == 0 { &mut h.slot } else { &mut h.weapon }) = v;
                h.open = None;
            }
            Do::Reset => h.reset(),
            Do::Search => {
                h.want = Some(Want::Search);
                cue = 13;
            }
            Do::More => h.go_on(),
            Do::Lot(id) => h.choose(id),
            Do::History => {
                h.want = h.lot().map(|l| Want::History(l.it.lot_id));
                cue = 13;
            }
            Do::Back => {
                h.history = None;
                cue = 8;
            }
            Do::Again => h.want = Some(Want::Own(h.tab)),
            Do::Item(id) => {
                if let Some(it) = self.dump.bank.items.items.iter().find(|i| i.inv_index == id) {
                    h.put(it);
                }
            }
            Do::Count(d) => {
                if let Some(it) = h.item.and_then(|id| self.dump.bank.items.items.iter().find(|i| i.inv_index == id)) {
                    h.qty = (h.qty + d).clamp(1, it.quantity.max(1) as i32);
                }
            }
            Do::Hours(n) => h.hours = n,
            Do::Bid | Do::Buy => return self.ask_bid(d == Do::Buy),
            Do::PutUp => return self.ask_put_up(),
        }
        self.cues.push(Cue::Ui(cue));
    }

    fn house_says(&mut self, s: String) {
        self.floats.house.said = Some((s, [1.0, 0.45, 0.38, 1.0]));
        self.cues.push(Cue::Ui(9));
    }

    /// A bid on the lot chosen, or the price that buys it: asked first.
    fn ask_bid(&mut self, buy: bool) {
        let live = crate::live::features().live();
        let h = &self.floats.house;
        let (Some(l), Some((id, bid, qty))) = (h.lot(), h.offer()) else { return };
        let all = l.it.quantity.max(1);
        let many = live && crate::live::features().has(crate::live::Features::STACKS) && all > 1;
        let (price, n) = if buy { (l.it.p2f8, if live { all as i32 } else { 1 }) } else { (i64::from(bid), qty) };
        let name = l.it.item.name.clone();
        // the price that buys it is for the whole of it (word 1858)
        if !buy && many && price == l.it.p2f8 && i64::from(n) != all {
            return self.house_says(format!("At the Buy Now price you take all {all}. Bid less, or press Buy Now."));
        }
        let cost = price * if many { i64::from(n) } else { 1 };
        let held = Auction::find_bid(&self.dump.bank, id).map_or(0, |b| b.1);
        if self.dump.player.p38 < cost - held {
            return self.house_says(format!("That takes {} tunar in your bank, which holds {}.", thousands(cost - held), thousands(self.dump.player.p38)));
        }
        let (words, yes) = match (buy, many) {
            (true, false) => (format!("Buy {name} now for {} tunar?", thousands(price)), "Buy It"),
            (true, true) => (format!("Buy all {all} {name} now at {} tunar each? {} tunar in all.", thousands(price), thousands(cost)), "Buy Them"),
            (false, false) => (format!("Bid up to {} tunar on {name}? Your bank holds it back until you win or are outbid.", thousands(price)), "Place Bid"),
            (false, true) => (format!("Bid up to {} tunar each for {n} {name}? Your bank holds back {} tunar until you win or are outbid.", thousands(price), thousands(cost)), "Place Bid"),
        };
        self.floats.ask = Some(Ask { words, answers: vec![(yes.into(), Answer::Bid(id as i32, price as i32, n)), ("Never Mind".into(), Answer::Keep)] });
        self.cues.push(Cue::Ui(15));
    }

    /// The form's thing up for auction: asked first.
    fn ask_put_up(&mut self) {
        let Some(it) = self.floats.house.item.and_then(|id| self.dump.bank.items.items.iter().find(|i| i.inv_index == id)) else { return };
        let (v, fee) = self.floats.house.form(it);
        let [n, start, buyout, minutes] = v;
        let what = if n > 1 { format!("{n} {}", it.item.name) } else { it.item.name.clone() };
        let each = if n > 1 { " each" } else { "" };
        let words = format!("Put up {what} for {} hours? Bids start at {} tunar{each}, {} buys it. The fee is {} tunar.", minutes / 60, thousands(i64::from(start)), thousands(i64::from(buyout)), thousands(fee));
        let id = it.inv_index;
        self.floats.ask = Some(Ask { words, answers: vec![("Put It Up".into(), Answer::PutUp(id, v)), ("Never Mind".into(), Answer::Keep)] });
        self.cues.push(Cue::Ui(15));
    }

    /// Yes said to one of those: sent.
    pub(super) fn house_yes(&mut self, a: Answer) {
        let now = self.session.now() as i64;
        let (m, state) = match a {
            Answer::Bid(lot, price, n) => (Auction::bid_n(lot, price, n), 4),
            Answer::PutUp(id, [n, start, buyout, minutes]) => {
                let Some(banker) = self.banker_near() else {
                    return self.house_says("The banker is too far away. Stand beside one and try again.".into());
                };
                (Auction::sell(banker, id, n, start, buyout, minutes), 3)
            }
            _ => return,
        };
        self.floats.house.order(now);
        self.bank.state = state;
        self.session.send(&m);
    }

    /// What is said of a lot or of a thing of the bank's under the pointer.
    pub(super) fn house_tip(&self, vui: &vi::ui::Vui, d: Do) -> Option<Tip> {
        let (it, mine, foot) = match d {
            Do::Lot(id) => {
                let l = self.floats.house.lot_by(id)?;
                (wnd::as_net_item(&l.it), false, "Right-click for the seller")
            }
            Do::Item(id) => {
                let it = self.dump.bank.items.items.iter().find(|i| i.inv_index == id)?;
                (it.clone(), true, "Click to put it up for auction")
            }
            Do::Usable => return Some(Tip { title: "Only what I can use".into(), ink: GOLD, lines: vec![("Your class, your race, and nothing over your level".into(), DIM)], ..Default::default() }),
            Do::Ended => return Some(Tip { title: "Ended auctions".into(), ink: GOLD, lines: vec![("What sold in the last days, and for how much".into(), DIM)], ..Default::default() }),
            _ => return None,
        };
        let mut lines = self.lines_told(vui, &it, mine, false);
        if let Do::Lot(id) = d
            && let Some(l) = self.floats.house.lot_by(id)
        {
            lines.push((String::new(), WHITE));
            lines.push((format!("Sold by {}", l.it.seller.trim()), DIM));
        }
        Some(Tip { icon: crate::inventory::item_icon(&it, net::session::EXPANSION_FLAGS), title: it.item.name.clone(), ink: GOLD, lines, foot })
    }
}

//! The Stone UI: what it adds to `auction.rs`, kept out of the official file.

use super::*;

impl Auction {
    /// A page of `q` from the lot after `from` (-1: the first), for the pop-up
    /// (`floats::auction`), which keeps the pages before it itself.
    pub fn page_after(&mut self, q: Query, from: i64) -> Vec<u8> {
        self.query = q;
        self.clear_saved();
        self.clear_results();
        self.page_request(from, true)
    }

    /// A page of lots (129): its number, and them. None for anything else, or one that is
    /// not whole.
    pub fn read_page(data: &[u8]) -> Option<(i64, Vec<AuctionItem>)> {
        let mut r = Reader::new(data);
        if r.u8() != 129 {
            return None;
        }
        let page = r.signed();
        r.signed();
        let n = r.signed().max(0) as usize;
        let lots: Vec<AuctionItem> = (0..n).map_while(|_| (!r.error).then(|| net::dump::read_auction_item(&mut r))).collect();
        (!r.error && lots.len() == n).then_some((page, lots))
    }

    /// The same page, for a fixture.
    #[cfg(test)]
    pub fn write_page(page: i64, minutes: i64, lots: &[AuctionItem]) -> Vec<u8> {
        let mut w = Writer::default();
        w.u8(129).signed(page).signed(minutes).signed(lots.len() as i64);
        for l in lots {
            for v in [l.lot_id, l.quantity, l.cur_hp, l.charges, l.p2f4, l.p2f8, l.p2fc] {
                w.signed(v);
            }
            w.string(l.seller.as_bytes());
            let i = &l.item;
            for v in [i.id, i.value, i.p08, i.icon, i.icon2, i.wear_slot, i.p18, i.no_trade, i.rent, i.p24, i.attack_type, i.damage, i.range, i.level_req, i.max_stack, i.max_hp, i.durability, i.class_mask, i.race_mask, i.p4c, i.lore, i.p58, i.p54] {
                w.signed(v);
            }
            w.wide(&i.name).wide(&i.desc).signed(i.stats.len() as i64);
            for s in &i.stats {
                w.signed(s.id).signed(s.value);
            }
        }
        for _ in 0..3 {
            w.signed(0);
        }
        w.data
    }

    /// One lot changed (137), as the page has it: the lot and its three columns.
    pub fn read_update(data: &[u8]) -> Option<(AuctionItem, [i64; 3])> {
        let mut r = Reader::new(data);
        if r.u8() != 137 {
            return None;
        }
        let lot = net::dump::read_auction_item(&mut r);
        r.signed();
        let cols = [r.signed(), r.signed(), r.signed()];
        (!r.error).then_some((lot, cols))
    }
}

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

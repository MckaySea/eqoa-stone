//! The Stone UI: what it adds to `auctionwnd.rs`, kept out of the official file.

use super::*;

/// The wear slots (7) or the attack types (8) a search may ask for, any first.
pub(crate) fn kinds(s: i32) -> Vec<i32> {
    picker(s).map_or_else(Vec::new, |p| p.rows)
}

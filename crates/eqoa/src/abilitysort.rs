//! Ability Sort, the client's own: the abilities' window and the spell book in
//! the character's own order (the server's, moved by Arrange), or by level, the
//! lowest or the highest first. Only the list drawn: the server's order stays.

use net::dump::Ability;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Own,
    Low,
    High,
}

/// The spell book's popup row: what choosing it does next.
pub const WORD_SORT: i32 = -50;

impl Sort {
    pub const ALL: [Sort; 3] = [Sort::Own, Sort::Low, Sort::High];

    pub fn next(self) -> Sort {
        match self {
            Sort::Own => Sort::Low,
            Sort::Low => Sort::High,
            Sort::High => Sort::Own,
        }
    }

    /// `client.opt`'s word.
    pub fn key(self) -> &'static str {
        match self {
            Sort::Own => "own",
            Sort::Low => "level",
            Sort::High => "level_high",
        }
    }

    pub fn from_key(s: &str) -> Option<Sort> {
        Sort::ALL.into_iter().find(|o| o.key() == s)
    }

    /// The window's button: the order now, Sort in the character's own.
    pub fn name(self) -> &'static str {
        match self {
            Sort::Own => "Sort",
            Sort::Low => "Lowest Level",
            Sort::High => "Highest Level",
        }
    }

    /// Where `a` goes: by its level, those of one level (and all, in the
    /// character's own order) by display index, -1 last.
    pub fn place(self, a: &Ability) -> (i64, bool, i64) {
        let level = match self {
            Sort::Own => 0,
            Sort::Low => a.level,
            Sort::High => -a.level,
        };
        (level, a.display_index == -1, a.display_index)
    }
}

/// A popup row's words, where it is ours.
pub fn word(w: i32) -> Option<&'static str> {
    (w == WORD_SORT).then(|| match crate::settings::ability_sort().next() {
        Sort::Own => "Sort: My Order",
        Sort::Low => "Sort: Lowest",
        Sort::High => "Sort: Highest",
    })
}

/// Chosen, and kept.
pub fn choose(sort: Sort) {
    if let Err(e) = crate::settings::set_ability_sort(sort) {
        crate::say(&format!("ability sort: {e}"));
    }
}

#[cfg(test)]
mod tests {
    /// No two of our own words for the popups' rows have one number: Ability Sort had
    /// Mark as Junk's, and was called that.
    #[test]
    fn the_popups_words_have_their_own_numbers() {
        for w in -2000..0 {
            let said = [
                [crate::wndlist::WORD_UNMEMORIZE, crate::wndlist::WORD_LINK_ITEM].contains(&w),
                crate::mercwnd::word(w).is_some(),
                crate::extras::marks::word(w).is_some(),
                crate::hidelook::word(w).is_some(),
                super::word(w).is_some(),
            ];
            assert!(said.iter().filter(|s| **s).count() < 2, "{w}: {said:?}");
        }
    }
}

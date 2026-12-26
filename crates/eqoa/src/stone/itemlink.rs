//! The Stone UI: a linked item in the PC interface, kept out of the official file. It is
//! the card the bags, the merchants and the drops say an item on (`floats::play`), held up
//! until it is put away: beside the chat as it comes, moved by any of it, closed by its X.
//! The link, its item and which are up are `Links`' own.

use super::*;

/// The card as it was drawn last: its corners, its X, and how far down it is turned of how
/// much there is more than the screen is tall for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Card {
    pub rect: [f32; 4],
    pub close: [f32; 4],
    pub top: usize,
    pub most: usize,
}

#[derive(Clone, Copy, Debug)]
enum Hold {
    /// the card in this place, by this point of it
    Move(usize, [f32; 2]),
    /// its X pressed
    Close(usize),
}

/// The cards, one to a window's place (`Wnd::slot`).
#[derive(Default)]
pub struct Cards {
    /// The last frame drew them: they are the pointer's.
    pub on: bool,
    pub card: [Card; WINDOWS],
    /// Where each stands, once what it says is known; and whether a hand put it there,
    /// where the next to come up in its place comes up too.
    pub at: [Option<[f32; 2]>; WINDOWS],
    pub put: [bool; WINDOWS],
    /// Where the pointer was as it came up.
    pub from: [Option<[f32; 2]>; WINDOWS],
    pub screen: [f32; 4],
    hold: Option<Hold>,
    /// The pointer while one is held.
    over: [f32; 2],
    /// One was closed: its sound is due.
    pub closed: bool,
}

fn has(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3]
}

/// A card's corner kept where all of it is on the screen.
pub fn kept(at: [f32; 2], [w, h]: [f32; 2], [x0, y0, x1, y1]: [f32; 4]) -> [f32; 2] {
    [at[0].min(x1 - 3.0 - w).max(x0 + 3.0), at[1].min(y1 - 3.0 - h).max(y0 + 3.0)]
}

/// Where a card comes up: beside the chat it was clicked in, level with the pointer, over
/// the bars at the screen's foot and clear of the other card.
pub fn place(size: [f32; 2], chat: Option<[f32; 4]>, from: Option<[f32; 2]>, bars: &[[f32; 4]], others: &[[f32; 4]], screen: [f32; 4]) -> [f32; 2] {
    let [w, h] = size;
    let chat = chat.unwrap_or([screen[0], screen[3] - 120.0, screen[0] + 8.0, screen[3]]);
    let y = from.map_or(chat[1], |p| p[1] - 20.0);
    let level = |x: f32| {
        let foot = bars.iter().filter(|b| b[0] < x + w && b[2] > x && b[1] - 4.0 - h >= screen[1] + 3.0).map(|b| b[1] - 4.0).fold(screen[3] - 3.0, f32::min);
        kept([x, y.min(foot - h)], size, screen)
    };
    let beside = |r: [f32; 4]| [r[2] + 5.0, r[0] - 5.0 - w];
    let fits = |x: &f32| *x >= screen[0] + 3.0 && *x + w <= screen[2] - 3.0;
    let all: Vec<f32> = beside(chat).into_iter().chain(others.iter().flat_map(|&o| beside(o))).filter(fits).collect();
    let clear = |at: &[f32; 2]| !others.iter().chain([&chat]).any(|o| o[0] < at[0] + w && o[2] > at[0] && o[1] < at[1] + h && o[3] > at[1]);
    all.iter().map(|&x| level(x)).find(clear).unwrap_or_else(|| {
        let at = all.first().map_or([chat[2] + 5.0, y], |&x| level(x));
        kept([at[0] + 16.0 * others.len() as f32, at[1] + 16.0 * others.len() as f32], size, screen)
    })
}

impl Links {
    /// The place of each card that is up, the one behind first.
    pub(crate) fn slots(&self) -> Vec<usize> {
        self.windows.iter().map(|w| w.slot).collect()
    }

    /// What the card in place `slot` is of: the name the line had, the item once it is
    /// known, and whether the server has no such link.
    pub(crate) fn of_slot(&self, slot: usize) -> Option<(&str, Option<&NetItem>, bool)> {
        self.windows.iter().find(|w| w.slot == slot).map(|w| (w.name.as_str(), w.item.as_ref(), w.gone))
    }

    /// The card under `p`, the one in front first.
    fn card_at(&self, p: [f32; 2]) -> Option<usize> {
        self.windows.iter().rev().map(|w| w.slot).find(|&s| has(self.stone.card[s].rect, p))
    }

    /// `p` is on a card.
    pub(crate) fn carded(&self, p: [f32; 2]) -> bool {
        self.stone.on && self.card_at(p).is_some()
    }

    /// The left button down at `p`: the card there comes in front and is held.
    pub(super) fn card_press(&mut self, p: [f32; 2]) -> bool {
        let Some(s) = self.card_at(p) else { return false };
        if let Some(i) = self.windows.iter().position(|w| w.slot == s) {
            let w = self.windows.remove(i);
            self.windows.push(w);
        }
        let c = self.stone.card[s];
        self.stone.hold = Some(if has(c.close, p) { Hold::Close(s) } else { Hold::Move(s, [p[0] - c.rect[0], p[1] - c.rect[1]]) });
        self.stone.over = p;
        true
    }

    pub(super) fn card_drag(&mut self, p: [f32; 2]) -> bool {
        self.stone.over = p;
        match self.stone.hold {
            Some(Hold::Move(s, by)) => {
                let r = self.stone.card[s].rect;
                let to = kept([p[0] - by[0], p[1] - by[1]], [r[2] - r[0], r[3] - r[1]], self.stone.screen);
                if to != [r[0], r[1]] {
                    (self.stone.at[s], self.stone.put[s]) = (Some(to), true);
                }
                true
            }
            Some(Hold::Close(_)) => true,
            None => false,
        }
    }

    pub(super) fn card_release(&mut self) -> bool {
        let Some(h) = self.stone.hold.take() else { return false };
        if let Hold::Close(s) = h
            && has(self.stone.card[s].close, self.stone.over)
        {
            self.windows.retain(|w| w.slot != s);
            self.stone.closed = true;
        }
        true
    }

    /// A tap at `p`: on a card's X it closes.
    pub(super) fn card_point(&mut self, p: [f32; 2]) -> bool {
        let Some(s) = self.card_at(p).filter(|&s| has(self.stone.card[s].close, p)) else { return false };
        self.windows.retain(|w| w.slot != s);
        true
    }

    /// The wheel over a card longer than the screen: what it says turned by two lines.
    pub(super) fn card_wheel(&mut self, p: [f32; 2], lines: f32) -> bool {
        let Some(s) = self.card_at(p) else { return false };
        let c = &mut self.stone.card[s];
        c.top = (c.top as i32 - 2 * lines.signum() as i32).clamp(0, c.most as i32) as usize;
        true
    }

    /// The places no card is in made ready for the next: those a hand chose stay.
    pub(crate) fn tidy_cards(&mut self) {
        let up = self.slots();
        for s in (0..WINDOWS).filter(|s| !up.contains(s)) {
            self.stone.card[s] = Card::default();
            self.stone.from[s] = None;
            if !self.stone.put[s] {
                self.stone.at[s] = None;
            }
            if matches!(self.stone.hold, Some(Hold::Move(h, _) | Hold::Close(h)) if h == s) {
                self.stone.hold = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: [f32; 4] = [-78.0, 0.0, 718.0, 448.0];
    const CHAT: [f32; 4] = [-74.0, 216.0, 102.0, 442.0];
    const BARS: [f32; 4] = [180.0, 346.0, 450.0, 446.0];

    fn over(a: [f32; 2], [w, h]: [f32; 2], r: [f32; 4]) -> bool {
        a[0] < r[2] && a[0] + w > r[0] && a[1] < r[3] && a[1] + h > r[1]
    }

    /// A card comes up beside the chat, on the screen, off the bars where it can be and off
    /// the other card, on either side of the screen and whatever its height.
    #[test]
    fn a_card_comes_up_beside_the_chat() {
        for h in [40.0, 180.0, 300.0, 430.0] {
            let size = [158.0, h];
            for chat in [CHAT, [540.0, 216.0, 714.0, 442.0]] {
                let p = Some([chat[0] + 40.0, 400.0]);
                let a = place(size, Some(chat), p, &[BARS], &[], SCREEN);
                assert!(!over(a, size, chat), "{h}: {a:?} on the chat");
                assert!(h > 340.0 || !over(a, size, BARS), "{h}: {a:?} on the bars");
                assert_eq!(a, kept(a, size, SCREEN));
                let first = [a[0], a[1], a[0] + size[0], a[1] + size[1]];
                let b = place(size, Some(chat), p, &[BARS], &[first], SCREEN);
                assert!(!over(b, size, first) && !over(b, size, chat), "{h}: {b:?} on {first:?}");
            }
        }
        // no chat at all, and a window too narrow for two
        assert_eq!(place([158.0, 100.0], None, None, &[], &[], SCREEN)[0], SCREEN[0] + 13.0);
        let small = [0.0, 0.0, 340.0, 448.0];
        let b = place([158.0, 200.0], Some([0.0, 300.0, 170.0, 448.0]), None, &[], &[[175.0, 100.0, 333.0, 300.0]], small);
        assert_eq!(b, kept(b, [158.0, 200.0], small));
    }

    /// Held, a card goes with the pointer and stays on the screen; let go on its X it
    /// closes, let go off it it does not; and the next in its place is where it was put.
    #[test]
    fn a_card_is_moved_and_closed() {
        let mut l = Links::default();
        for id in [1, 2, 3] {
            l.open(id, "Sword");
        }
        assert_eq!(l.windows.iter().map(|w| w.id).collect::<Vec<_>>(), [2, 3]);
        l.stone.on = true;
        l.stone.screen = SCREEN;
        let up = l.slots();
        let card = |x: f32| Card { rect: [x, 100.0, x + 158.0, 300.0], close: [x + 143.0, 104.0, x + 154.0, 115.0], top: 0, most: 5 };
        l.stone.card[up[0]] = card(120.0);
        l.stone.card[up[1]] = card(200.0);
        assert!(l.covers([210.0, 200.0]) && !l.covers([400.0, 200.0]) && !l.press([400.0, 200.0]) && !l.release());
        // the one behind comes in front
        assert!(l.press([130.0, 200.0]));
        assert_eq!(l.slots(), [up[1], up[0]]);
        assert!(l.drag([-400.0, 210.0]) && l.release());
        assert_eq!((l.stone.at[up[0]], l.stone.put[up[0]]), (Some([SCREEN[0] + 3.0, 110.0]), true));
        // turned, no further than there is
        assert!(l.wheel([350.0, 200.0], -9.0) && l.wheel([350.0, 200.0], -1.0) && l.wheel([350.0, 200.0], -1.0));
        assert_eq!(l.stone.card[up[1]].top, 5);
        // its X, let go off it and then on it
        assert!(l.press([350.0, 110.0]) && l.drag([350.0, 200.0]) && l.release());
        assert_eq!((l.windows.len(), l.stone.closed), (2, false));
        assert!(l.press([350.0, 110.0]) && l.release());
        assert_eq!((l.slots(), l.stone.closed), (vec![up[0]], true));
        assert!(l.close_newest());
        l.tidy_cards();
        assert_eq!((l.stone.at[up[0]], l.stone.at[up[1]]), (Some([SCREEN[0] + 3.0, 110.0]), None));
        assert!(!l.covers([130.0, 200.0]));
    }
}

//! The Stone UI: what its pop-up (`floats::chess`) takes of the chess window, and what is
//! pressed there. What may be done is the window's own to say (`press_square`,
//! `press_button`), so the page and the pop-up are played alike.

use super::*;

/// The column and the row square `sq` is drawn at.
pub fn place_of(sq: u8, flip: bool) -> [i32; 2] {
    place(sq, flip)
}

pub fn clock_words(ms: i64) -> String {
    clock(ms)
}

impl ChessWnd {
    pub fn held(&self) -> Option<u8> {
        self.held
    }

    pub fn flipped(&self) -> bool {
        self.flip()
    }

    /// A pawn waits for what it becomes.
    pub fn becoming(&self) -> bool {
        self.promo.is_some()
    }

    /// The piece held may go to `sq`.
    pub fn reaches(&self, sq: u8) -> bool {
        self.held.is_some_and(|from| self.table.legal.iter().any(|m| m[0] == from && m[1] == sq))
    }

    /// The piece on `sq` may be picked up.
    pub fn moves(&self, sq: u8) -> bool {
        self.sent.is_none() && self.may_move(sq)
    }

    pub fn deeds(&self) -> Vec<Does> {
        self.buttons()
    }

    pub fn wager(&self) -> u32 {
        BETS[self.bet.min(self.bets() - 1)]
    }

    /// "Resign?" was pressed a moment ago.
    pub fn sure_at(&self, now: i64) -> bool {
        self.sure.is_some_and(|at| (0..SURE_MS).contains(&(now - at)))
    }

    pub fn clock_of(&self, side: u8, now: i64) -> i64 {
        self.left(side, now)
    }

    /// The leaderboard, while it is up: none yet until the server has sent it.
    pub fn ranked(&self) -> Option<Option<&Leaders>> {
        self.board_of.map(|_| self.leaders.as_ref())
    }

    /// How the game stands, and whether that is the player's to answer.
    pub fn standing(&self) -> (String, bool) {
        let t = &self.table;
        let name = |s: u8| &t.sides[s as usize].name;
        if !t.result.is_empty() {
            (t.result.clone(), false)
        } else if t.held {
            ("Waiting for both players to come back.".into(), false)
        } else if t.draw.is_some() && t.draw == t.side {
            ("You offered a draw.".into(), false)
        } else if let Some(d) = t.draw {
            (format!("{} offers a draw.", name(d)), t.side.is_some())
        } else if t.side == Some(t.turn) {
            (if t.check { "Check! Your move." } else { "Your move." }.into(), true)
        } else {
            (format!("{} to move.", name(t.turn)), false)
        }
    }

    pub fn press_at(&mut self, sq: u8, cues: &mut Vec<i32>) -> Option<ChessUp> {
        if self.table.legal.is_empty() || self.promo.is_some() {
            return None;
        }
        (self.panel, self.cursor) = (None, sq);
        self.press_square(sq, cues)
    }

    /// The piece held put back.
    pub fn let_go(&mut self) -> bool {
        self.held.take().is_some()
    }

    pub fn press_deed(&mut self, d: Does, now: i64, cues: &mut Vec<i32>) -> Option<ChessUp> {
        // (one gone since it was drawn is not pressed)
        self.buttons().contains(&d).then(|| self.press_button(d, now, cues)).flatten()
    }

    pub fn press_bet(&mut self, more: bool, cues: &mut Vec<i32>) {
        if self.buttons().contains(&Does::Bet) {
            self.more_bet(more, cues);
        }
    }

    pub fn press_become(&mut self, kind: u8, cues: &mut Vec<i32>) -> Option<ChessUp> {
        let [from, to] = self.promo?;
        self.play([from, to, kind], cues)
    }

    /// A step back: what a pawn becomes not said, the piece put down, the leaderboard away.
    pub fn back(&mut self) -> bool {
        if self.promo.take().is_some() {
            self.held = None;
            return true;
        }
        self.held.take().is_some() || self.board_of.take().is_some()
    }

    /// The leaderboard up, as if asked for (tests' pictures).
    #[cfg(test)]
    pub fn show_leaders(&mut self, l: Option<Leaders>) {
        (self.board_of, self.leaders) = (Some(0), l);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chess::tests::first;

    fn wnd(t: Table) -> ChessWnd {
        let mut w = ChessWnd::default();
        w.take(t, 0);
        w
    }

    /// A piece pressed and then where it goes is a move; the controls: a square it can not
    /// reach, and a second move before the server has answered.
    #[test]
    fn the_pop_up_moves_a_piece() {
        let (mut w, mut c) = (wnd(first()), Vec::new());
        assert!(w.moves(12) && !w.moves(28) && !w.reaches(28));
        assert_eq!(w.press_at(12, &mut c), None);
        assert!(w.reaches(28) && !w.reaches(36));
        assert_eq!((w.press_at(36, &mut c), w.held()), (None, None));
        w.press_at(12, &mut c);
        assert_eq!(w.press_at(28, &mut c), Some(ChessUp::Move([12, 28, 0], 0)));
        assert!(!w.moves(11), "one at a time");
        assert_eq!((w.press_at(11, &mut c), w.held()), (None, None));
    }

    #[test]
    fn a_step_back_at_a_time() {
        let mut t = first();
        t.board = [0; 64];
        t.board[52] = 1;
        t.legal = [5, 4, 3, 2].map(|k| [52, 60, k]).to_vec();
        let (mut w, mut c) = (wnd(t), Vec::new());
        w.press_at(52, &mut c);
        assert_eq!(w.press_at(60, &mut c), None);
        assert!(w.becoming() && w.press_at(52, &mut c).is_none());
        assert!(w.back() && !w.becoming() && w.held().is_none() && !w.back());
        w.press_at(52, &mut c);
        w.press_at(60, &mut c);
        assert_eq!(w.press_become(4, &mut c), Some(ChessUp::Move([52, 60, 4], 0)));
        assert_eq!(w.press_deed(Does::Leaders, 0, &mut c), Some(ChessUp::Leaders));
        assert!(w.ranked().is_some() && w.back() && w.ranked().is_none());
    }

    /// Only what is there now is pressed.
    #[test]
    fn a_button_that_is_gone() {
        let (mut w, mut c) = (wnd(first()), Vec::new());
        assert_eq!(w.press_deed(Does::Resign, 0, &mut c), None, "no one has moved: it is called off, not lost");
        assert_eq!(w.press_deed(Does::CallOff, 0, &mut c), Some(ChessUp::CallOff));
        w.press_bet(true, &mut c);
        assert_eq!(w.wager(), 0, "no bet changed in a game");
    }
}

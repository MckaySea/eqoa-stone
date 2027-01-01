//! The Stone UI: the chess board in play as a pop-up (`floats::chess`), where the windows
//! are pop-ups. The game goes on round it, and it goes on with the pop-up closed.

use super::*;
use crate::floats::chess::Do;
use crate::floats::{Act, Hit, Win};
use crate::sound::Cue;

/// How far from its table the board may be played, the server's own; and how far one who
/// has no part in it goes before it closes.
const REACH: f32 = 30.0;
const AWAY: f32 = 40.0;

impl Play {
    /// The board is up, as a page or as a pop-up.
    pub(in crate::play) fn chess_up(&self) -> bool {
        self.mode == MODE || self.floats.is_open(Win::Chess)
    }

    /// `run_chess` where the windows are pop-ups: up when the server opens it, the server
    /// told once it is closed on a table the player has no part in. False where it is a page.
    pub(super) fn chess_popup(&mut self, vui: &vi::ui::Vui, r: &dyn vi::ui::Raster) -> bool {
        let was = self.floats.is_open(Win::Chess);
        if !was && !self.floats_on() {
            return false;
        }
        let c = &mut self.chess;
        c.now = vui.time;
        if let Some(at) = c.came.take() {
            c.wnd.came(vui.time - at.elapsed().as_millis() as i64);
        }
        c.keys.clear();
        c.chat = None;
        if self.mode == MODE {
            // a page until now
            (self.mode, c.open) = (0, true);
        }
        if c.open && self.mode == 0 {
            c.open = false;
            c.wnd.open(vui, r, was);
            self.floats.chess.begin();
            if !was {
                self.cues.push(Cue::Ui(13));
            }
            self.floats.raise(Win::Chess);
        }
        if !self.floats.is_open(Win::Chess) {
            let c = &mut self.chess;
            if c.at && !c.open && !c.wnd.taking_part() {
                c.at = false;
                self.session.send(&ask_close(&c.wnd.table.name));
            }
            return true;
        }
        let here = self.floats.here;
        let from = *self.floats.chess.from.get_or_insert(here);
        let from = self.floats.far(from);
        let there = self.chess_table_far();
        self.floats.chess.far = there.is_some_and(|d| d > REACH);
        if !self.chess.wnd.taking_part() && from > AWAY && there.is_none_or(|d| d > AWAY) {
            self.close_float(Win::Chess);
        }
        true
    }

    /// How far the player stands from the table, where it is in sight.
    fn chess_table_far(&self) -> Option<f32> {
        let name = self.chess.wnd.table.name.trim();
        let at = self.entities.slots.iter().flatten().filter(|e| e.creature.as_ref().is_some_and(|c| c.name.trim() == name)).map(|e| self.floats.far(e.pos));
        at.min_by(f32::total_cmp)
    }

    /// The window put away by the player, a game of theirs still on.
    pub(in crate::play) fn chess_closed(&mut self) {
        let w = &mut self.chess.wnd;
        while w.back() {}
        if !w.taking_part() {
            return;
        }
        let line = if w.table.waiting {
            "Chess: you still wait for a player. Stay near the table, and the board opens when someone plays."
        } else {
            "Chess: your game goes on, and so does your clock. Talk to the table to come back to it."
        };
        self.add_chat(line.to_string(), GOLD);
    }

    pub(in crate::play) fn chess_act(&mut self, d: Do) {
        let (now, w, mut cues) = (self.chess.now, &mut self.chess.wnd, Vec::new());
        self.floats.chess.again = false;
        let up = match d {
            // let go with the button, unless it is dragged from there
            Do::Square(sq) if w.held() == Some(sq) => {
                self.floats.chess.again = true;
                None
            }
            Do::Square(sq) => w.press_at(sq, &mut cues),
            Do::Deed(d) => {
                self.floats.chess.top = 0;
                w.press_deed(d, now, &mut cues)
            }
            Do::Bet(more) => {
                w.press_bet(more, &mut cues);
                None
            }
            Do::Become(kind) => w.press_become(kind, &mut cues),
            Do::Cancel | Do::Back => {
                w.back();
                cues.push(8);
                None
            }
        };
        self.chess_sends(up, cues);
    }

    fn chess_sends(&mut self, up: Option<ChessUp>, cues: Vec<i32>) {
        self.cues.extend(cues.into_iter().map(Cue::Ui));
        if let Some(ask) = up.and_then(|u| u.ask()) {
            self.session.send(&ask);
        }
    }

    /// The button let go at `f`: a piece dragged is put down where it may go, or goes back.
    pub(in crate::play) fn chess_let_go(&mut self, d: Do, f: [f32; 2], moved: bool) {
        let Do::Square(from) = d else { return };
        let again = std::mem::take(&mut self.floats.chess.again);
        let to = match self.floats.hit(f) {
            Some(Hit { win: Some(Win::Chess), act: Act::Chess(Do::Square(sq)), .. }) => Some(sq),
            _ => None,
        };
        let (w, mut cues) = (&mut self.chess.wnd, Vec::new());
        if w.held() != Some(from) || !moved && !again || moved && to == Some(from) {
            return;
        }
        let up = match to.filter(|&sq| moved && w.reaches(sq)) {
            Some(sq) => w.press_at(sq, &mut cues),
            None => {
                w.let_go();
                cues.push(if moved { 9 } else { 11 });
                None
            }
        };
        self.chess_sends(up, cues);
    }

    /// Escape or the right button: a step back, before the window goes.
    pub(in crate::play) fn chess_back(&mut self) -> bool {
        self.chess.wnd.back()
    }
}

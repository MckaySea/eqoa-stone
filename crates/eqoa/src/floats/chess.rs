//! The chess tables of Muniel's Tea Garden as a pop-up (`chess` keeps the table and says
//! what may be pressed; its own page is a window in place of play): the board in its frame
//! at the left, and at the right the two players and their clocks, the moves, the bet and
//! what can be done. A piece is clicked and then where it goes, or it is dragged there.

use super::Act;
use super::pane::{BRONZE, FOOT_BUTTON, HEAD, MUTED, Pane};
use crate::chess::{ChessWnd, Does, Leader, Leaders, Phase, Table, amount};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::skin::stone::{self, Slab};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a square of the board, 0 a1
    Square(u8),
    /// a button; the bet a step up or down
    Deed(Does),
    Bet(bool),
    /// what a pawn becomes, or none after all
    Become(u8),
    Cancel,
    /// from the leaderboard to the board
    Back,
}

/// A square's side, the frame's width round the board, and what is beside it.
const SQ: f32 = 27.0;
const RIM: f32 = 11.0;
const BOARD: f32 = 8.0 * SQ;
const ALL: f32 = BOARD + 2.0 * RIM;
const GAP: f32 = 9.0;
const SIDE: f32 = 180.0;
pub const ROOM: [f32; 2] = [ALL + GAP + SIDE, ALL];

const PLATE: f32 = 35.0;
const ROW: f32 = 15.0;
const MOVE: f32 = 12.0;
/// From one button to the one under it.
const NEXT: f32 = FOOT_BUTTON + 3.0;
/// A clock with less left is red (ms).
const LOW: i64 = 60_000;

const GOOD: [f32; 4] = [0.52, 0.86, 0.54, 1.0];
const BAD: [f32; 4] = [1.0, 0.45, 0.38, 1.0];

/// What the window keeps of its own.
#[derive(Default)]
pub struct Chess {
    /// the leaderboard's first row, and the last one it may be
    pub top: i32,
    pub most: i32,
    /// the piece held was pressed again: it is let go with the button
    pub again: bool,
    /// where the player stood as it was first drawn, and whether the table is out of reach
    /// now
    pub from: Option<[f32; 3]>,
    pub far: bool,
}

/// What the window is drawn from.
pub struct Said<'a> {
    pub wnd: &'a ChessWnd,
    /// the tunar the player carries
    pub purse: i64,
    pub now: i64,
    /// a piece is dragged: where the pointer has it, in the window's points
    pub drag: Option<[f32; 2]>,
}

fn a(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// Square `sq`'s place, corner and side.
fn spot(sq: u8, flip: bool) -> [f32; 4] {
    let [c, r] = crate::chess::place_of(sq, flip);
    [RIM + c as f32 * SQ, RIM + r as f32 * SQ, SQ, SQ]
}

/// What side `side` has lost, the least first, as pieces of its own: a pawn that became
/// something is not one of them.
pub fn lost(board: &[u8; 64], side: u8) -> Vec<u8> {
    const FULL: [i32; 5] = [8, 2, 2, 2, 1];
    let mut n = [0i32; 5];
    for q in board.iter().filter(|q| (1 + 6 * side..6 + 6 * side).contains(q)) {
        n[(q - 1 - 6 * side) as usize] += 1;
    }
    let became: i32 = (1..5).map(|k| (n[k] - FULL[k]).max(0)).sum();
    n[0] += became;
    (0..5).flat_map(|k| std::iter::repeat_n(k as u8 + 1 + 6 * side, (FULL[k] - n[k]).max(0) as usize)).collect()
}

impl Chess {
    pub fn begin(&mut self) {
        *self = Chess::default();
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        if let Some(l) = s.wnd.ranked() {
            return self.leaders(p, l);
        }
        board(p, s);
        panel(&mut p.part([ALL + GAP, 0.0, SIDE, ALL]), s, self.far);
        if s.wnd.becoming() {
            becomes(p, s.wnd.table.turn);
        }
        // the piece in hand, over all of it
        if let (Some(d), Some(sq)) = (s.drag, s.wnd.held()) {
            let side = SQ * 1.22;
            p.man(s.wnd.table.board[sq as usize], [d[0] - side / 2.0, d[1] - side / 2.0, side, side], 1.0);
        }
    }

    /// The leaderboard in the board's place.
    fn leaders(&mut self, p: &mut Pane, l: Option<&Leaders>) {
        let (w, h) = (p.w, p.h);
        let foot = h - FOOT_BUTTON;
        p.button([w - 74.0, foot, 68.0, FOOT_BUTTON], "Back", true, Act::Chess(Do::Back));
        let Some(l) = l else {
            let well = [0.0, 0.0, w, foot - 8.0];
            p.well(well);
            return p.empty(well, "Asking who the best players are...");
        };
        if l.place == 0 {
            let s = p.fit(0.52, &format!("Finish {} rated games to be ranked. Everyone starts at 1200.", l.games), w - 84.0);
            p.text(1.0, foot + 1.8, 0.52, DIM, &s);
        }
        // the columns' right sides, but the name's
        let cols = [("Rating", w - 138.0), ("Won", w - 96.0), ("Lost", w - 54.0), ("Drawn", w - 10.0)];
        p.shape(Shape::Round, [0.0, 0.0, w, HEAD], 2.5, [0.085, 0.100, 0.142, 1.0]);
        p.text(8.0, 1.1, 0.52, DIM, "#");
        p.text(34.0, 1.1, 0.52, DIM, "Name");
        for (word, x) in cols {
            p.right(x, 1.1, 0.52, DIM, word);
        }
        let row = |p: &mut Pane, y: f32, place: &str, r: &Leader, ink: [f32; 4]| {
            p.text(8.0, y + 1.1, 0.54, if ink == GOLD { GOLD } else { DIM }, place);
            let name = p.fit(0.57, &r.name, w - 190.0 - 34.0);
            p.text(34.0, y + 0.7, 0.57, ink, &name);
            for ((_, x), (n, ink)) in cols.into_iter().zip([(r.rating, ink), (r.won, GOOD), (r.lost, BAD), (r.drawn, DIM)]) {
                p.right(x, y + 1.1, 0.54, if n == 0 { MUTED } else { ink }, &n.to_string());
            }
        };
        // the player's own under them
        let own = [0.0, foot - 8.0 - ROW - 2.0, w, ROW + 2.0];
        let well = [0.0, HEAD, w, own[1] - HEAD - 4.0];
        p.well(well);
        let rows = ((well[3] - 2.8) / ROW).floor().max(1.0) as i32;
        let n = l.top.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        for (k, i) in (self.top..n.min(self.top + rows)).enumerate() {
            let y = well[1] + 1.4 + k as f32 * ROW;
            let mine = i + 1 == i32::from(l.place);
            p.row([1.5, y, w - if self.most > 0 { 9.0 } else { 3.0 }, ROW], i as usize, mine);
            row(p, y, &(i + 1).to_string(), &l.top[i as usize], if mine { GOLD } else { WHITE });
        }
        p.scroll(w - 5.5, well[1] + 1.4, well[3] - 2.8, rows, n, self.top);
        if l.top.is_empty() {
            p.empty(well, "No one is ranked yet.");
        }
        p.well(own);
        let mine = Leader { name: "You".into(), ..l.mine.clone() };
        row(p, own[1] + 1.0, &if l.place > 0 { l.place.to_string() } else { "-".into() }, &mine, GOLD);
    }
}

/// The board in its frame, the player's own side at the foot.
fn board(p: &mut Pane, s: &Said) {
    let (t, flip) = (&s.wnd.table, s.wnd.flipped());
    let frame = [0.0, 0.0, ALL, ALL];
    let on = [RIM, RIM, BOARD, BOARD];
    if stone::on() {
        p.shape(Shape::Slab(Slab::Wood), frame, 0.0, [0.66, 0.56, 0.46, 1.0]);
        p.shape(Shape::Up, [0.0, ALL * 0.5, ALL, ALL * 0.5], 0.0, [0.0, 0.0, 0.0, 0.30]);
        // one slab, its dark squares stained
        p.shape(Shape::Slab(Slab::Light), on, 0.0, [1.62, 1.49, 1.24, 1.0]);
    } else {
        p.shape(Shape::Round, frame, 4.0, [0.075, 0.090, 0.130, 1.0]);
        p.rect(on, [0.68, 0.73, 0.82, 1.0]);
    }
    p.edge(frame, 0.8, a(BRONZE, 0.95), a(BRONZE, 0.55));
    p.edge([RIM - 1.6, RIM - 1.6, BOARD + 3.2, BOARD + 3.2], 0.8, [0.0, 0.0, 0.0, 0.9], a(BRONZE, 0.75));
    let dark = if stone::on() { [0.25, 0.145, 0.065, 0.56] } else { [0.30, 0.36, 0.48, 0.95] };
    let played = matches!(t.phase, Phase::Playing | Phase::Over);
    let may = !t.legal.is_empty() && !s.wnd.becoming();
    for sq in 0..64u8 {
        let at = spot(sq, flip);
        let [x, y, ..] = at;
        if (sq / 8 + sq % 8) % 2 == 0 {
            p.rect(at, dark);
        }
        let q = t.board[sq as usize];
        let held = s.wnd.held() == Some(sq);
        if held {
            p.rect(at, a(GOLD, 0.50));
        } else if played && t.check && q == 6 + 6 * t.turn {
            p.rect(at, [0.86, 0.13, 0.08, 0.66]);
        } else if played && t.last.contains(&sq) {
            p.rect(at, a(GOLD, if stone::on() { 0.34 } else { 0.48 }));
        }
        let goes = s.wnd.reaches(sq);
        let hot = may && s.drag.is_none() && p.on(at) && (goes || s.wnd.moves(sq));
        if hot || goes && s.drag.is_some_and(|d| super::has([x, y, x + SQ, y + SQ], d)) {
            p.rect(at, a(GOLD, 0.24));
        }
        if q > 0 {
            p.shape(Shape::Soft, [x + 3.0, y + SQ - 10.0, SQ - 6.0, 10.0], 5.0, [0.0, 0.0, 0.0, 0.42]);
            p.man(q, [x + 1.0, y + 0.4, SQ - 2.0, SQ - 2.0], if held && s.drag.is_some() { 0.30 } else { 1.0 });
        }
        if goes && q > 0 {
            // it can be taken
            p.edge([x + 0.8, y + 0.8, SQ - 1.6, SQ - 1.6], 1.6, GOLD, GOLD);
        } else if goes {
            let m = SQ / 2.0;
            p.shape(Shape::Round, [x + m - 4.6, y + m - 4.6, 9.2, 9.2], 4.6, [0.05, 0.035, 0.02, 0.72]);
            p.shape(Shape::Round, [x + m - 3.2, y + m - 3.2, 6.4, 6.4], 3.2, [0.98, 0.78, 0.34, 1.0]);
        }
        if may {
            p.hit(at, Act::Chess(Do::Square(sq)));
        }
    }
    // the files' letters and the ranks' numbers, cut in the frame
    for i in 0..8u8 {
        let file = ((b'a' + if flip { 7 - i } else { i }) as char).to_string();
        let rank = (if flip { i + 1 } else { 8 - i }).to_string();
        let mid = RIM + (f32::from(i) + 0.5) * SQ;
        p.center(mid, ALL - RIM + 0.2, 0.44, DIM, &file);
        p.center(RIM / 2.0, mid - 5.0, 0.44, DIM, &rank);
    }
}

/// What a pawn on its last square becomes, asked over the board.
fn becomes(p: &mut Pane, side: u8) {
    const CELL: f32 = 38.0;
    p.rect([RIM, RIM, BOARD, BOARD], [0.0, 0.0, 0.0, 0.52]);
    p.hit([0.0, 0.0, ALL, ALL], Act::Chess(Do::Cancel));
    let (w, h) = (4.0 * CELL + 3.0 * 4.0 + 18.0, CELL + 34.0);
    let (x, y) = ((ALL - w) / 2.0, (ALL - h) / 2.0);
    p.over_card([x, y, w, h]);
    p.hit([x, y, w, h], Act::Ground);
    p.center(ALL / 2.0, y + 7.0, 0.58, GOLD, "Your pawn becomes a...");
    for (i, k) in [5u8, 4, 3, 2].into_iter().enumerate() {
        let at = [x + 9.0 + i as f32 * (CELL + 4.0), y + 24.0, CELL, CELL];
        let on = p.on(at);
        p.slot(at, on);
        p.man(k + 6 * side, [at[0] + 3.0, at[1] + 2.0, CELL - 6.0, CELL - 6.0], 1.0);
        p.hit(at, Act::Chess(Do::Become(k)));
    }
}

/// A player's plate: who, their rating and what they have lost, and their clock.
fn plate(p: &mut Pane, s: &Said, side: u8, y: f32, clocked: bool) {
    let t = &s.wnd.table;
    let who = &t.sides[side as usize];
    let at = [0.0, y, p.w, PLATE];
    let turn = clocked && t.phase == Phase::Playing && t.turn == side && t.result.is_empty();
    p.well(at);
    if turn {
        p.shape(Shape::Right, [1.0, y + 1.0, p.w * 0.8, PLATE - 2.0], 0.0, [0.66, 0.47, 0.18, 0.42]);
        p.edge(at, 1.0, GOLD, a(GOLD, 0.7));
    }
    // on a square of the board, as light as its king is dark
    tile(p, [4.0, y + 4.0, 27.0, 27.0], side);
    p.man(6 + 6 * side, [4.5, y + 4.2, 26.0, 26.0], 1.0);
    let clock = if clocked { 47.0 } else { 0.0 };
    let name = p.fit(0.60, &who.name, p.w - 36.0 - clock - 6.0);
    p.text(36.0, y + 3.0, 0.60, if turn { GOLD } else { WHITE }, &name);
    let rating = who.rating.to_string();
    p.text(36.0, y + 18.5, 0.50, DIM, &rating);
    let mut x = 36.0 + p.width(0.50, &rating) + 4.0;
    if who.moved != 0 {
        let by = format!("{:+}", who.moved);
        p.text(x, y + 18.5, 0.50, if who.moved > 0 { GOOD } else { BAD }, &by);
        x += p.width(0.50, &by) + 4.0;
    }
    if !clocked {
        return;
    }
    // closer together as there are more, so that all of them are there
    let gone = lost(&t.board, side);
    let room = p.w - clock - 7.0 - x - 10.0;
    let step = (room / (gone.len().max(2) - 1) as f32).min(5.6);
    if !gone.is_empty() {
        tile(p, [x, y + 19.0, (gone.len() - 1) as f32 * step + 10.0, 11.4], side);
    }
    for (i, q) in gone.into_iter().enumerate() {
        p.man(q, [x + i as f32 * step, y + 19.6, 10.0, 10.0], 0.92);
    }
    let left = s.wnd.clock_of(side, s.now);
    let at = [p.w - clock, y + 7.0, clock - 6.0, PLATE - 14.0];
    p.hollow(at, false, turn);
    let ink = if left < LOW && clocked && t.phase == Phase::Playing { BAD } else if turn { GOLD } else { DIM };
    p.middle([at[0], at[1] + 0.5, at[2], at[3]], 0.70, ink, &crate::chess::clock_words(left));
}

/// A piece of the board for `side`'s own to stand on, clear of their colour.
fn tile(p: &mut Pane, at: [f32; 4], side: u8) {
    let ink = match (stone::on(), side) {
        (true, 0) => [0.30, 0.225, 0.155, 1.0],
        (true, _) => [0.66, 0.60, 0.49, 1.0],
        (false, 0) => [0.24, 0.29, 0.39, 1.0],
        (false, _) => [0.62, 0.67, 0.76, 1.0],
    };
    p.rect(at, ink);
    p.edge(at, 0.6, [0.0, 0.0, 0.0, 0.8], a(BRONZE, 0.6));
}

/// `n` tunar in the middle of `at`, or that there is no bet.
fn purse(p: &mut Pane, at: [f32; 4], n: u32, short: bool) {
    if n == 0 {
        return p.middle(at, 0.55, WHITE, "No bet");
    }
    let words = amount(n);
    let w = p.width(0.55, &words) + 10.5;
    let right = at[0] + (at[2] + w) / 2.0;
    p.coins(right, at[1] + at[3] / 2.0 - 11.4 * 0.55, 0.55, i64::from(n));
    if short {
        p.right(right, at[1] + at[3] / 2.0 - 11.4 * 0.55, 0.55, BAD, &words);
    }
}

/// A line of the panel: its words, and an amount at its end.
fn sum(p: &mut Pane, y: f32, words: &str, n: u32) {
    p.text(1.0, y, 0.54, DIM, words);
    p.coins(p.w - 1.0, y, 0.54, i64::from(n));
}

/// `s` in lines from `y`; where the next would be.
fn said(p: &mut Pane, y: f32, s: &str, ink: [f32; 4]) -> f32 {
    let lines = p.wrap(0.54, s, p.w - 2.0);
    for (i, l) in lines.iter().enumerate() {
        p.text(1.0, y + i as f32 * 12.2, 0.54, ink, l);
    }
    y + lines.len() as f32 * 12.2
}

fn panel(p: &mut Pane, s: &Said, far: bool) {
    let t = &s.wnd.table;
    let played = matches!(t.phase, Phase::Playing | Phase::Over);
    let floor = if played { p.h - PLATE - 5.0 } else { p.h };
    let top = buttons(p, s, floor);
    if !played {
        return resting(p, s, top);
    }
    let own = t.side.unwrap_or(0);
    plate(p, s, 1 - own, 0.0, true);
    plate(p, s, own, p.h - PLATE, true);
    let y = PLATE + 4.0;
    p.text(1.0, y, 0.52, DIM, if t.rated { "Rated game" } else { "Unrated game" });
    if t.bet > 0 {
        let x = p.coins(p.w - 1.0, y, 0.52, i64::from(t.bet));
        p.right(x - 4.0, y, 0.52, DIM, "Bet each");
    } else {
        p.right(p.w - 1.0, y, 0.52, DIM, "No bet");
    }
    // how it stands, right over the buttons
    let (words, mine) = s.wnd.standing();
    let (words, ink) = if far && t.side.is_some() && t.phase == Phase::Playing {
        ("You are too far from the table to move. Your clock keeps running.".to_string(), BAD)
    } else {
        (words, if mine { GOLD } else { WHITE })
    };
    let lines = p.wrap(0.56, &words, p.w - 4.0);
    let y1 = top - 4.0 - lines.len() as f32 * 12.4;
    for (i, l) in lines.iter().enumerate() {
        p.center(p.w / 2.0, y1 + i as f32 * 12.4 - 0.6, 0.56, ink, l);
    }
    moves(p, t, [0.0, y + 14.0, p.w, y1 - 4.0 - y - 14.0]);
}

/// The last moves, a line a move of both sides', the last one of all lit.
fn moves(p: &mut Pane, t: &Table, well: [f32; 4]) {
    if well[3] < MOVE + 3.0 {
        return;
    }
    p.well(well);
    let made = t.made as usize;
    let first = made.saturating_sub(t.moves.len());
    let lines = made.div_ceil(2);
    let rows = ((well[3] - 3.0) / MOVE).floor() as usize;
    if made == 0 {
        return p.middle(well, 0.52, MUTED, "No moves yet");
    }
    let from = lines.saturating_sub(rows);
    for (k, n) in (from..lines).enumerate() {
        let y = well[1] + 1.5 + k as f32 * MOVE;
        if n % 2 == 1 {
            p.rect([1.0, y, p.w - 2.0, MOVE], [1.0, 0.97, 0.90, 0.032]);
        }
        p.right(24.0, y - 0.2, 0.50, MUTED, &format!("{}.", n + 1));
        for (i, x) in [(2 * n, 32.0), (2 * n + 1, 32.0 + (p.w - 36.0) / 2.0)] {
            if let Some(m) = i.checked_sub(first).and_then(|i| t.moves.get(i)) {
                p.text(x, y - 0.5, 0.54, if i + 1 == made { GOLD } else { WHITE }, m);
            }
        }
    }
}

/// The panel at a table no game is played at: who waits there, for what.
fn resting(p: &mut Pane, s: &Said, end: f32) {
    let t = &s.wnd.table;
    match t.phase {
        Phase::Waiting if t.waiting => {
            p.section(0.0, 0.0, p.w, "Waiting for a player");
            let mut y = 19.0;
            if t.bet > 0 {
                sum(p, y, "Your bet", t.bet);
                sum(p, y + 13.0, "The winner gets", 2 * t.bet);
                y += 31.0;
            } else {
                y = said(p, y, "No bet.", WHITE) + 5.0;
            }
            said(p, y, "You can close this window. Stay near the table, and it opens again when someone plays.", DIM);
        }
        Phase::Waiting => {
            plate(p, s, 0, 0.0, false);
            let y = said(p, PLATE + 6.0, "Wants to play you.", WHITE) + 5.0;
            let y = if t.bet > 0 {
                sum(p, y, "Bet each", t.bet);
                sum(p, y + 13.0, "The winner gets", 2 * t.bet);
                y + 31.0
            } else {
                said(p, y, "No bet.", WHITE) + 5.0
            };
            let y = said(p, y, "10 minutes each for all your moves. If your clock runs out, you lose.", DIM);
            if i64::from(t.bet) > s.purse {
                said(p, y + 5.0, "You do not carry that much.", BAD);
            }
        }
        Phase::Shut => {
            p.section(0.0, 0.0, p.w, "This table is closed");
        }
        _ => {
            p.section(0.0, 0.0, p.w, "No one is playing here");
            let y = said(p, 19.0, "Choose a bet and wait for another player. Both of you bet the same, and the winner gets it all.", WHITE) + 5.0;
            let y = said(p, y, "10 minutes each for all your moves. If your clock runs out, you lose.", DIM) + 6.0;
            if y + 14.0 < end {
                p.text(1.0, y, 0.54, DIM, "You carry");
                p.coins(p.w - 1.0, y, 0.54, s.purse);
            }
        }
    }
}

/// The buttons, up from `floor`: where the first of them starts.
fn buttons(p: &mut Pane, s: &Said, floor: f32) -> f32 {
    let t = &s.wnd.table;
    let all = s.wnd.deeds();
    let sure = s.wnd.sure_at(s.now);
    let word = |d: Does| match d {
        Does::Bet => String::new(),
        Does::Sit if t.phase == Phase::Over && t.side.is_some() => "Play Again".into(),
        Does::Sit => "Wait for a Player".into(),
        Does::Rise => "Stop Waiting".into(),
        Does::Play if t.bet > 0 => format!("Play for {}", amount(t.bet)),
        Does::Play => "Play".into(),
        Does::Draw => "Offer Draw".into(),
        Does::Accept => "Accept Draw".into(),
        Does::NoDraw => "Decline".into(),
        Does::CallOff => "Call It Off".into(),
        Does::Resign => if sure { "Press Again" } else { "Resign" }.into(),
        Does::Leaders => "Leaderboard".into(),
    };
    // two of a kind side by side
    let mut rows: Vec<Vec<Does>> = Vec::new();
    for d in all {
        let beside = rows.last().filter(|r| r.len() == 1).is_some_and(|r| {
            matches!((r[0], d), (Does::Accept, Does::NoDraw) | (Does::Draw, Does::Resign | Does::CallOff) | (Does::Resign | Does::CallOff, Does::Leaders))
        });
        if beside {
            rows.last_mut().unwrap().push(d);
        } else if d == Does::Bet {
            // the bet over the button that puts it down
            rows.insert(rows.len().saturating_sub(1), vec![d]);
        } else {
            rows.push(vec![d]);
        }
    }
    let top = floor - rows.len() as f32 * NEXT + NEXT - FOOT_BUTTON;
    for (k, r) in rows.iter().enumerate() {
        let y = top + k as f32 * NEXT;
        if r[0] == Does::Bet {
            let n = s.wnd.wager();
            p.stepper([0.0, y, 20.0, FOOT_BUTTON], false, Act::Chess(Do::Bet(false)));
            p.stepper([p.w - 20.0, y, 20.0, FOOT_BUTTON], true, Act::Chess(Do::Bet(true)));
            let at = [23.0, y, p.w - 46.0, FOOT_BUTTON];
            p.hollow(at, false, false);
            purse(p, at, n, i64::from(n) > s.purse);
            continue;
        }
        let w = (p.w - 4.0 * (r.len() as f32 - 1.0)) / r.len() as f32;
        for (i, &d) in r.iter().enumerate() {
            let at = [i as f32 * (w + 4.0), y, w, FOOT_BUTTON];
            p.button(at, &word(d), matches!(d, Does::Sit | Does::Play | Does::Accept) || d == Does::Resign && sure, Act::Chess(Do::Deed(d)));
        }
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is gone of a side's sixteen, a pawn that became a queen not counted as lost.
    #[test]
    fn what_a_side_has_lost() {
        let mut b = [0u8; 64];
        for (i, q) in [4, 2, 3, 5, 6, 3, 2, 4].into_iter().enumerate() {
            (b[i], b[8 + i], b[48 + i], b[56 + i]) = (q, 1, 7, q + 6);
        }
        assert!(lost(&b, 0).is_empty() && lost(&b, 1).is_empty());
        (b[8], b[1], b[59]) = (0, 0, 0);
        assert_eq!((lost(&b, 0), lost(&b, 1)), (vec![1, 2], vec![11]));
        // a pawn gone up the board and become a second queen
        (b[9], b[57]) = (0, 5);
        assert_eq!((lost(&b, 0), lost(&b, 1)), (vec![1, 2], vec![8, 11]));
    }

    /// Black's own side is at the foot for Black, and every square has a place of its own.
    #[test]
    fn a_square_has_its_place() {
        assert_eq!(spot(0, false), [RIM, RIM + 7.0 * SQ, SQ, SQ]);
        assert_eq!(spot(63, true), [RIM, RIM + 7.0 * SQ, SQ, SQ]);
        for flip in [false, true] {
            let mut all: Vec<_> = (0..64).map(|sq| spot(sq, flip).map(|v| v as i32)).collect();
            all.sort();
            all.dedup();
            assert_eq!(all.len(), 64);
        }
    }
}

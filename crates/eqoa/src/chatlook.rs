//! The chat box in the PC interface's skin: one card with its tabs in a header,
//! each row marked in its channel's colour, a speaker's name in it and what was
//! said in a softer one. What the box holds and how it scrolls is `chat`'s own;
//! a child of it, for `WndChat`'s fields.

use super::*;
use crate::skin::shape::Shape;

/// A tab a channel's lines go to besides Main (`Channel Tabs`), in order: its
/// name and the kinds of line it shows.
pub const CHANNEL_TABS: [(&str, &[Kind]); 8] = [
    ("Say", &[Kind::Say]),
    ("Party", &[Kind::Group, Kind::Raid]),
    ("Guild", &[Kind::Guild]),
    ("Tells", &[Kind::Tells]),
    ("LFG", &[Kind::Lfg]),
    ("Shout", &[Kind::Shouts]),
    ("Combat", &[Kind::Combat]),
    ("System", &[Kind::System, Kind::Loot, Kind::Rolls, Kind::Experience]),
];

/// The tab `kind`'s lines go to with Channel Tabs on.
pub fn channel_tab(kind: Kind) -> usize {
    TABS + 1 + CHANNEL_TABS.iter().position(|(_, kinds)| kinds.contains(&kind)).unwrap_or(CHANNEL_TABS.len() - 1)
}

/// Which of `CHANNEL_TABS` had tab `t` until LFG came among them: 5 Party to 10 System.
/// 4 was Say's, and is the official fourth tab's now (`settings::ClientOptions::
/// channel_line`).
pub fn old_channel(t: usize) -> Option<usize> {
    const WERE: [&str; 6] = ["Party", "Guild", "Tells", "Shout", "Combat", "System"];
    let name = WERE.get(t.checked_sub(5)?)?;
    CHANNEL_TABS.iter().position(|c| c.0 == *name)
}

/// The first line of LFG's own channel tab, where what is typed goes to it (`tab_channel`).
const HINT: &str = "Type here to look for a group. Everyone hears it.";

/// The line LFG's tab starts with (`LFG_HINT`), and whether one is it.
pub(super) fn hint() -> &'static str {
    if crate::settings::pc_mode() && crate::settings::client().chat_channels { HINT } else { LFG_HINT }
}

pub(super) fn is_hint(text: &[u16]) -> bool {
    [HINT, LFG_HINT].iter().any(|h| text.iter().copied().eq(h.encode_utf16()) || lang::on() && text.iter().copied().eq(lang::text(h).encode_utf16()))
}

/// Main has `kind`'s lines too: all but what hits and misses.
pub fn on_main(kind: Kind) -> bool {
    kind != Kind::Combat
}

/// The channel (`Channel::mode`) a line typed in tab `t` goes to; none for a tab
/// that is not talk's.
pub fn tab_channel(t: usize) -> Option<u8> {
    match CHANNEL_TABS.get(t.checked_sub(TABS + 1)?)?.0 {
        "Say" => Some(0),
        "Party" => Some(2),
        "Shout" => Some(3),
        "Guild" => Some(4),
        "LFG" => Some(LFG_MODE),
        _ => None,
    }
}

/// The header's height, and the tabs' words' size against the rows'.
const HEAD: f32 = 17.0;
const TAB_TEXT: f32 = 0.88;
/// Where the rows' words begin, in from the window's left.
pub(super) const INSET: i32 = 21;
/// How far in from its window the card's edges are.
const EDGE_IN: f32 = 10.0;
/// The cog's room at the end of the tabs, its button's beside it.
const COG: f32 = 13.4;
const LINE: [f32; 4] = [1.0, 1.0, 1.0, 0.075];
const REST: [f32; 4] = [0.62, 0.66, 0.74, 1.0];

/// Tell Alert: what someone's tell does while its tab is not the one shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TellAlert {
    /// an arrow over the tab till it is read, and a ping as it comes in
    #[default]
    Ping,
    Arrow,
    Off,
}

impl TellAlert {
    const ALL: [(Self, &str, &str); 3] = [(Self::Ping, "ping", "Arrow & Ping"), (Self::Arrow, "arrow", "Arrow Only"), (Self::Off, "off", "Off")];

    fn at(self) -> usize {
        Self::ALL.iter().position(|a| a.0 == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        Self::ALL[self.at()].2
    }

    pub fn key(self) -> &'static str {
        Self::ALL[self.at()].1
    }

    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.iter().find(|a| a.1 == k).map(|a| a.0)
    }

    pub fn step(self, d: i32) -> Self {
        Self::ALL[(self.at() as i32 + d.signum()).rem_euclid(Self::ALL.len() as i32) as usize].0
    }
}

/// The room LFG's tab has for its cross.
const CROSS: f32 = 9.0;
/// The tabs' words may be this small, of their size, before the tabs take a second row.
const ONE_ROW: f32 = 0.595;

/// A tab for the header: its words, their width at full size, its cross's room.
struct Head {
    t: usize,
    words: Vec<u16>,
    w: f32,
    cross: f32,
}

/// The header's rows of tabs, the room at a tab's sides, and its words' size.
struct Heads {
    rows: Vec<Vec<Head>>,
    pad: f32,
    k: f32,
}

/// One tab as the header last had it: enough to draw it again.
struct Seat {
    t: usize,
    /// left, top, right, bottom
    rect: [f32; 4],
    words: Vec<u16>,
    /// its words' width, its cross's room, the room beside them, their size against the
    /// tabs' own
    w: f32,
    cross: f32,
    pad: f32,
    k: f32,
    /// where the words begin, and how high they are
    ty: f32,
    text_h: f32,
}

/// Tell Alert's state (`Tabs::alert`).
#[derive(Default)]
pub(super) struct Alert {
    /// a tell came in to a tab not shown, since the last frame
    pub due: bool,
    /// a tab with a tell unread was shown, since the last frame
    pub read: bool,
    /// when it last rang
    rang: Option<u32>,
    /// the LFG channel is closed: no tab of its own (`WndChat::set_channels`)
    pub lfg_off: bool,
    /// someone said a word that is watched for (`style::watch`), since the last frame
    pub named: bool,
    /// the header's tabs, as last drawn
    seats: Vec<Seat>,
}

/// Tells that come in together ring once (ms).
const RING_GAP: u32 = 1000;
/// The arrow: from its tip to its end, half its head's width, how far it goes up and
/// down, and how long it takes over it (ms).
const ARROW: [f32; 2] = [14.0, 6.6];
const BOB: f32 = 5.0;
const BOB_MS: u32 = 850;

/// How far off its tab the arrow is at `ms`.
fn bob(ms: u32) -> f32 {
    let p = (ms % BOB_MS) as f32 / BOB_MS as f32;
    BOB * (0.5 - 0.5 * (p * std::f32::consts::TAU).cos())
}

/// The gold arrow, its tip at `tip`, pointing down or up.
fn arrow(ui: &mut dyn crate::ui::Layout, tip: [f32; 2], down: bool, glow: f32) {
    let [long, half] = ARROW;
    let at = |x: f32, back: f32| [tip[0] + x, if down { tip[1] - back } else { tip[1] + back }];
    let (mid, r) = (at(0.0, long * 0.45), long * 0.95);
    ui.shape(Shape::Glow, [mid[0] - r, mid[1] - r, 2.0 * r, 2.0 * r], 0.0, [1.0, 0.78, 0.30, glow]);
    // its dark edge, then its head and its shaft, the left side lit
    let (neck, shaft) = (long * 0.54, half * 0.40);
    let edge = [0.07, 0.045, 0.015, 0.96];
    ui.solid(3, edge, [at(0.0, -2.0), at(half + 2.7, neck + 1.3), at(-half - 2.7, neck + 1.3), at(0.0, -2.0)]);
    ui.solid(3, edge, [at(-shaft - 1.3, neck), at(shaft + 1.3, neck), at(shaft + 1.3, long + 1.3), at(-shaft - 1.3, long + 1.3)]);
    for (side, c) in [(-1.0, [1.0, 0.88, 0.52, 1.0]), (1.0, [0.88, 0.63, 0.22, 1.0])] {
        ui.solid(3, c, [at(0.0, 0.0), at(side * half, neck), at(0.0, neck), at(0.0, 0.0)]);
        ui.solid(3, c, [at(0.0, neck - 0.1), at(side * shaft, neck - 0.1), at(side * shaft, long), at(0.0, long)]);
    }
}

/// A channel's colour as a speaker's name has it, and as what was said does:
/// the server's own, taken off its full strength.
pub(super) fn tones(c: [f32; 4]) -> ([f32; 4], [f32; 4]) {
    let to = |k: f32, white: f32| [c[0] * k + white * (1.0 - k), c[1] * k + white * (1.0 - k), c[2] * k + white * (1.0 - k), c[3]];
    if crate::skin::stone::on() {
        return (to(0.80, 0.86), to(0.46, 0.90));
    }
    (to(0.74, 0.92), to(0.30, 0.93))
}

/// How much of a row (UTF-16 units) is who is speaking, "Ann shouts:", the
/// speaker's name at `name`: up to the colon or the quote after it.
pub(super) fn lead(text: &[u16], name: (u16, u16)) -> usize {
    let end = (name.0 as usize + name.1 as usize).min(text.len());
    let rest = &text[end..];
    let colon = rest.iter().position(|&c| c == b':' as u16).map(|i| i + 1);
    let quote = rest.windows(2).position(|w| w == [b',' as u16, b' ' as u16]).map(|i| i + 1);
    end + match (colon, quote) {
        (Some(a), Some(b)) => a.min(b),
        (a, b) => a.or(b).unwrap_or(0),
    }
}

impl WndChat {
    /// How far in from the window's left the rows' words begin.
    pub(super) fn inset(&self) -> i32 {
        if self.modern { INSET + self.size.lead } else { 25 }
    }

    /// The card, its rows' and its header's, where the last frame drew it.
    pub(super) fn draw_card(&mut self, vui: &Vui, ui: &mut dyn crate::ui::Layout) {
        let step = self.row_height as f32;
        let rows = (self.size.rows + i32::from(self.typing)).max(1);
        let tl = self.window.top_left();
        let x = tl[0] as f32 + EDGE_IN;
        let w = self.window.size[0] as f32 - 2.0 * EDGE_IN;
        let head = HEAD * self.heads(ui, w).rows.len() as f32;
        let top = self.window.row_center(vui, ui, 0)[1] as f32 - step / 2.0 - 4.0 - head;
        let bottom = self.window.row_center(vui, ui, rows - 1)[1] as f32 + step / 2.0 + 5.0;
        let at = [x, top, w, bottom - top];
        let a = self.opacity as f32 / 100.0;
        self.card = Some([x, top, x + w, bottom]);
        if crate::skin::stone::on() {
            // the slab under its tabs, which stand on its edge
            let slab = [x - 2.0, top + head - 2.0, w + 4.0, bottom - top - head + 4.0];
            ui.shape(Shape::Soft, [slab[0] - 7.0, slab[1] - 4.0, slab[2] + 14.0, slab[3] + 13.0], 12.0, [0.0, 0.0, crate::skin::paint::SHADE, 0.34 * a]);
            ui.shape(Shape::Round, slab, 5.0, [0.030, 0.036, 0.054, a]);
            return;
        }
        ui.shape(Shape::Soft, [x - 7.0, top - 4.0, w + 14.0, bottom - top + 13.0], 12.0, [0.0, 0.0, crate::skin::paint::SHADE, 0.34 * a]);
        ui.shape(Shape::Round, at, 6.0, [0.030, 0.036, 0.054, a]);
        ui.shape(Shape::Down, [x + 6.0, top + 0.6, w - 12.0, head], 0.0, [0.45, 0.60, 1.0, 0.07]);
        ui.shape(Shape::Ring, at, 6.0, [0.36, 0.41, 0.52, 0.62 * a.max(0.4)]);
        ui.shape(Shape::Round, [x + 1.0, top + head, w - 2.0, 0.8], 0.4, LINE);
    }

    /// The card's header: the tabs, and at its right the button that takes the
    /// tab shown out into a window of its own, or puts a window's back.
    pub(super) fn draw_header(&mut self, ui: &mut dyn crate::ui::Layout) {
        self.tabs.hits.clear();
        self.control_hit = None;
        self.close_hit = None;
        let Some([x0, y0, x1, _]) = self.card else { return };
        let on = |p: Option<[f32; 2]>, r: [f32; 4]| p.is_some_and(|p| p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3]);
        // (the scale is on the rows' own, `ui::TextScale`)
        let text_h = ui.point_size() as f32 * TAB_TEXT;
        let Heads { rows, pad, k } = self.heads(ui, x1 - x0);
        let mut seats = std::mem::take(&mut self.tabs.alert.seats);
        seats.clear();
        for (j, row) in rows.into_iter().enumerate() {
            let y = y0 + HEAD * j as f32;
            let ty = y + (HEAD - text_h) / 2.0 - 0.2;
            let mut x = x0 + 3.5;
            for Head { t, words, w, cross } in row {
                let w = w * k;
                let rect = [x, y + 1.5, x + w + cross + 2.0 * pad, y + HEAD];
                let seat = Seat { t, rect, words, w, cross, pad, k, ty, text_h };
                self.draw_tab(ui, &seat);
                if self.pane_title.is_none() {
                    self.tabs.hits.push((rect.map(|v| v.round() as i32), t));
                }
                // LFG's, while it is the one shown, has a cross that closes the channel
                if cross > 0.0 && self.lfg_shown() {
                    let r = [rect[2] - pad - cross + 1.0, rect[1], rect[2] - 0.5, rect[3] - 1.0];
                    let lit = on(self.pointer, r);
                    let c = if lit { crate::skin::paint::GOLD } else { [0.80, 0.80, 0.78, 1.0] };
                    let (cx, cy) = ((r[0] + r[2]) / 2.0 - 0.4, (r[1] + r[3]) / 2.0 - 0.2);
                    let (l, n) = (2.7, if lit { 0.62 } else { 0.5 });
                    for d in [1.0, -1.0] {
                        ui.solid(3, c, [[cx - l - n, cy + d * (n - l)], [cx - l + n, cy - d * (n + l)], [cx + l + n, cy + d * (l - n)], [cx + l - n, cy + d * (l + n)]]);
                    }
                    self.close_hit = Some(r.map(|v| v.round() as i32));
                    if lit {
                        self.header_tip(ui, r[0] - 5.0, x1, y0, text_h, "Close LFG");
                    }
                }
                x = rect[2] + 0.5;
                seats.push(seat);
            }
        }
        if self.pane_title.is_some() {
            seats.clear();
        }
        self.tabs.alert.seats = seats;
        if self.pane_title.is_some() || self.tabs.active > 0 {
            let r = [x1 - 16.4 - COG, y0 + 1.5, x1 - 3.2 - COG, y0 + HEAD - 1.0];
            let lit = on(self.pointer, r);
            let c = if lit { crate::skin::paint::GOLD } else { REST };
            if lit {
                ui.shape(Shape::Round, [r[0], r[1], r[2] - r[0], r[3] - r[1]], 4.0, [0.62, 0.72, 1.0, 0.13]);
            }
            let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
            // two windows: the one in front solid where it would go
            let [l, t, w, h] = [cx - 4.4, cy - 1.8, 6.4, 6.0];
            for side in [[l, t, w, 0.9], [l, t + h - 0.9, w, 0.9], [l, t, 0.9, h], [l + w - 0.9, t, 0.9, h]] {
                let [x, y, w, h] = side;
                ui.solid(3, c, [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
            }
            let [x, y, w, h] = if self.pane_title.is_some() { [cx - 2.8, cy - 0.2, 3.2, 2.8] } else { [cx - 0.6, cy - 4.4, 5.2, 4.8] };
            ui.solid(3, c, [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
            self.control_hit = Some(r.map(|v| v.round() as i32));
            if lit {
                self.header_tip(ui, x1, x1, y0, text_h, if self.pane_title.is_some() { "Back to the tabs" } else { "Own window" });
            }
        }
        let r = [x1 - 15.8, y0 + 1.3, x1 - 2.4, y0 + HEAD - 2.3];
        let lit = on(self.pointer, r);
        self.draw_cog(ui, r, lit);
        if lit {
            self.header_tip(ui, x1, x1, y0, text_h, "Chat options");
        }
    }

    /// The header's tabs on a card `wide`, in a row, or two where they would be too small
    /// to read in one. A tab is where it is and as big whichever is shown, so none moves
    /// from under the mouse: the buttons' room, and LFG's cross's, are kept always.
    fn heads(&self, ui: &dyn crate::ui::Layout, wide: f32) -> Heads {
        let own = self.pane_title.as_ref();
        let shown: Vec<usize> = match own {
            Some(_) => vec![0],
            None => self.tabs.shown().into_iter().filter(|&t| t == 0 || self.panes[t - 1].is_none()).collect(),
        };
        let stone = crate::skin::stone::on();
        let lfg = self.tabs.lfg_at();
        let mut all: Vec<Head> = shown
            .into_iter()
            .map(|t| {
                let words = crate::ui::wide(&own.cloned().unwrap_or_else(|| self.tabs.name(t)));
                let w = (if stone { ui.bold_width(&words) } else { ui.string_width(&words) }).max(0) as f32 * TAB_TEXT;
                let is_lfg = if own.is_some() { self.lfg_pane } else { t > 0 && t == lfg };
                Head { t, words, w, cross: if is_lfg { CROSS } else { 0.0 } }
            })
            .collect();
        // as roomy as the box is wide, and smaller words in a narrow one
        let fit = |row: &[Head], room: f32| {
            let (n, words) = (row.len().max(1) as f32, row.iter().map(|h| h.w).sum::<f32>().max(1.0));
            let room = room - 0.5 * n - row.iter().map(|h| h.cross).sum::<f32>();
            let pad = ((room - words) / n / 2.0).clamp(1.8, 7.0);
            [pad, ((room - n * 2.0 * pad) / words).clamp(0.3, 1.0)]
        };
        let (first, next) = (wide - 3.5 - 17.0 - COG, wide - 3.5 - 3.0);
        let one = fit(&all, first);
        if one[1] >= ONE_ROW || all.len() < 4 {
            return Heads { rows: vec![all], pad: one[0], k: one[1] };
        }
        // two: Tells in the upper, clear for its arrow, where that leaves both readable
        let two = |s: usize| {
            let (a, b) = (fit(&all[..s], first), fit(&all[s..], next));
            [a[0].min(b[0]), a[1].min(b[1])]
        };
        let best = (1..all.len()).max_by(|&a, &b| two(a)[1].total_cmp(&two(b)[1]).then(two(a)[0].total_cmp(&two(b)[0]))).unwrap_or(1);
        let tells = all.iter().position(|h| h.t == channel_tab(Kind::Tells)).map(|i| i + 1).filter(|&s| s > best && s < all.len() && two(s)[1] >= ONE_ROW);
        let s = tells.unwrap_or(best);
        let [pad, k] = two(s);
        let lower = all.split_off(s);
        Heads { rows: vec![all, lower], pad, k }
    }

    /// What a button of the header does, over it.
    /// From `x` on, within the card's right side `x1`.
    fn header_tip(&self, ui: &mut dyn crate::ui::Layout, x: f32, x1: f32, y0: f32, text_h: f32, words: &str) {
        let s = crate::ui::wide(words);
        let w = ui.string_width(&s) as f32 * TAB_TEXT;
        let at = [x.min(x1 - w - 12.0), y0 - 18.0, w + 12.0, 15.0];
        self.dress.tip.set(Some([at[0], at[0] + at[2]]));
        ui.shape(Shape::Round, at, 4.0, [0.030, 0.036, 0.054, 0.96]);
        ui.shape(Shape::Ring, at, 4.0, [0.36, 0.41, 0.52, 0.8]);
        ui.draw_string_scaled([at[0] + 6.0, at[1] + (15.0 - text_h) / 2.0], [0.97, 0.97, 0.95, 1.0], &s, TAB_TEXT);
    }

    /// A tab of the header.
    fn draw_tab(&self, ui: &mut dyn crate::ui::Layout, seat: &Seat) {
        let &Seat { t, rect, ref words, w, cross, pad, k, ty, text_h } = seat;
        let y0 = rect[1] - 1.5;
        let stone = crate::skin::stone::on();
        let active = self.pane_title.is_some() || t == self.tabs.active;
        // (in the middle of its tab while the cross is not there)
        let x = rect[0] + if active { 0.0 } else { cross / 2.0 };
        let lit = !active && self.pointer.is_some_and(|p| p[0] >= rect[0] && p[0] < rect[2] && p[1] >= rect[1] && p[1] < rect[3]);
        if stone {
            // a block standing on the slab, the one shown the taller and lighter
            let up = if active { 0.0 } else { 2.0 };
            let tint = if active { 0.98 } else if lit { 0.80 } else { 0.62 };
            let a = (self.opacity as f32 / 100.0 * 1.2).clamp(0.55, 1.0);
            ui.shape(Shape::Block(crate::skin::stone::Slab::Light), [rect[0] + 0.4, rect[1] + up, rect[2] - rect[0] - 0.8, HEAD - 2.8 - up], 0.0, [tint, tint * 0.985, tint * 0.95, a]);
        } else if active || lit {
            ui.shape(Shape::Round, [rect[0], rect[1], rect[2] - rect[0], HEAD - 3.0], 4.0, [0.62, 0.72, 1.0, if active { 0.13 } else { 0.07 }]);
        }
        if active && !stone {
            ui.shape(Shape::Round, [rect[0] + pad, y0 + HEAD - 1.2, w + cross, 1.7], 0.8, crate::skin::paint::GOLD);
        }
        let color = if active || lit { [0.97, 0.97, 0.95, 1.0] } else if self.tabs.told[t] { [1.0, 0.72, 0.96, 1.0] } else if self.tabs.unread[t] { [0.80, 0.86, 0.98, 1.0] } else { REST };
        if stone {
            let color = if active { crate::skin::paint::GOLD } else if self.tabs.told[t] { [1.0, 0.62, 0.94, 1.0] } else if lit || self.tabs.unread[t] { crate::skin::paint::WHITE } else { [0.80, 0.76, 0.66, 1.0] };
            ui.draw_bold([x + pad, ty + text_h * (1.0 - k) / 2.0 + if active { 0.2 } else { 1.0 }], color, words, TAB_TEXT * k);
        } else {
            ui.draw_string_scaled([x + pad, ty + text_h * (1.0 - k) / 2.0], color, words, TAB_TEXT * k);
        }
        // lines not seen: a dot, red for someone's tell
        if !stone && !active && (self.tabs.unread[t] || self.tabs.told[t]) {
            let d = if self.tabs.told[t] { 4.6 } else { 3.0 };
            let c = if self.tabs.told[t] { TELL_DOT } else { crate::skin::paint::GOLD };
            let at = [rect[2] - pad * 0.5 - d / 2.0, y0 + 2.4, d, d];
            ui.shape(Shape::Round, [at[0] - 0.8, at[1] - 0.8, d + 1.6, d + 1.6], d, [0.0, 0.0, 0.0, 0.7]);
            ui.shape(Shape::Round, at, d / 2.0, c);
        }
    }

    /// Tell Alert, over the box as drawn (`m` its piece, `alpha` how much of it is left
    /// of its fade): a ping for a tell to the player come in to a tab not shown, and a
    /// gold arrow going up and down over that tab till it is shown. With the box faded or
    /// put away the tab stays, and shows it again by a click, as the arrow does. None of
    /// it counts as the box's own size (`hudlayout::seal`).
    pub fn draw_alert(&mut self, r: &mut crate::ui::UiRaster, m: crate::hudlayout::Mark, scale: f32, now: u32, alpha: f32, cues: &mut Vec<crate::sound::Cue>) -> crate::hudlayout::Mark {
        let m = crate::hudlayout::seal(r.ui, m);
        let how = crate::settings::client().tell_alert;
        let named = std::mem::take(&mut self.tabs.alert.named) && crate::settings::client().chat_ping;
        if (std::mem::take(&mut self.tabs.alert.due) && how == TellAlert::Ping) || named {
            let a = &mut self.tabs.alert;
            if self.modern && a.rang.is_none_or(|t| now.wrapping_sub(t) >= RING_GAP) {
                a.rang = Some(now);
                cues.push(crate::sound::Cue::Named(crate::extras::ping::NAME, crate::extras::ping::VOLUME));
            }
        }
        if std::mem::take(&mut self.tabs.alert.read) && self.modern {
            self.freshen(now);
        }
        crate::hudlayout::note_arrow(r.ui, None);
        if !self.modern || how == TellAlert::Off || crate::hudlayout::unlocked() {
            return m;
        }
        let open = self.window.is_open() || self.window.is_opening();
        let top = crate::hudlayout::screen_rect(r.ui, &m)[1] as f32;
        let up = bob(now);
        let seats = std::mem::take(&mut self.tabs.alert.seats);
        let mut over = None;
        let mut scaled = crate::ui::TextScale::new(r, scale);
        let ui: &mut dyn crate::ui::Layout = &mut scaled;
        for s in &seats {
            if !self.tabs.told[s.t] || !self.tabs.exists(s.t) || (s.t > 0 && self.panes[s.t - 1].is_some()) {
                continue;
            }
            if !open || alpha < 1.0 {
                // (slate's tabs are words on the box: alone, on a card of their own)
                if !crate::skin::stone::on() {
                    let at = [s.rect[0], s.rect[1], s.rect[2] - s.rect[0], s.rect[3] - s.rect[1]];
                    let a = if open { 1.0 - alpha } else { 1.0 };
                    ui.shape(Shape::Round, at, 4.0, [0.030, 0.036, 0.054, 0.88 * a]);
                    ui.shape(Shape::Ring, at, 4.0, [0.36, 0.41, 0.52, 0.62 * a]);
                }
                self.draw_tab(ui, s);
            }
            if !open {
                self.tabs.hits.push((s.rect.map(|v| v.round() as i32), s.t));
            }
            let x = (s.rect[0] + s.rect[2]) / 2.0;
            // (not over what is said of a button)
            if self.dress.tip.get().is_some_and(|t| x + ARROW[1] > t[0] && x - ARROW[1] < t[1]) {
                continue;
            }
            // under its tab where the screen's top leaves no room over it
            let down = s.rect[1] - ARROW[0] - BOB - 3.0 >= top;
            let y = if down { s.rect[1] - 0.6 - up } else { s.rect[3] + 1.6 + up };
            arrow(ui, [x, y], down, 0.34 + 0.16 * up / BOB);
            let (y0, y1) = if down { (s.rect[1] - ARROW[0] - BOB - 2.0, s.rect[1]) } else { (s.rect[3], s.rect[3] + ARROW[0] + BOB + 3.0) };
            let at = [x - ARROW[1] - 2.0, y0, x + ARROW[1] + 2.0, y1];
            self.tabs.hits.push((at.map(|v| v.round() as i32), s.t));
            over = Some(at);
        }
        crate::hudlayout::note_arrow(r.ui, over);
        self.tabs.alert.seats = seats;
        m
    }

    /// The newest lines as good as new, so a box that goes away by itself shows them.
    fn freshen(&mut self, now: u32) {
        let stop = ChatText::prev(self.text.first());
        let mut i = ChatText::prev(self.text.end());
        for _ in 0..self.size.rows {
            if i == stop {
                break;
            }
            (self.text.lines[i].kind, self.text.lines[i].time) = (1, now);
            i = ChatText::prev(i);
        }
    }

    /// Whether the last frame drew the alert's arrow over the tab named `name`: its place.
    #[cfg(test)]
    pub fn testing_arrow(&self, name: &str) -> Option<[f32; 2]> {
        let t = self.tabs.alert.seats.iter().find(|s| self.tabs.name(s.t) == name)?;
        let x = (t.rect[0] + t.rect[2]) / 2.0;
        self.tabs.hits.iter().rev().find(|h| h.1 == t.t && h.0[2] - h.0[0] < 20 && h.0 != t.rect.map(|v| v.round() as i32)).map(|h| [x, (h.0[1] + h.0[3]) as f32 / 2.0])
    }

    /// The middle of the tab named `name`, and of the header's button, as drawn.
    #[cfg(test)]
    pub fn testing_tab(&self, name: &str) -> Option<[f32; 2]> {
        self.tabs.hits.iter().find(|h| self.tabs.name(h.1) == name).map(|h| [(h.0[0] + h.0[2]) as f32 / 2.0, (h.0[1] + h.0[3]) as f32 / 2.0])
    }

    #[cfg(test)]
    pub fn testing_close(&self) -> Option<[f32; 2]> {
        self.close_hit.map(|r| [(r[0] + r[2]) as f32 / 2.0, (r[1] + r[3]) as f32 / 2.0])
    }

    /// The pointer held at `p` (as `testing_control` gives one).
    #[cfg(test)]
    pub fn testing_point(&mut self, p: [f32; 2]) {
        self.pointer = Some(p);
    }

    /// The rows tab `t` holds, oldest first.
    #[cfg(test)]
    pub fn testing_rows(&self, t: usize) -> Vec<String> {
        let ring = if t == self.tabs.active { Some(&self.text) } else { self.pane(t).map(|p| &p.text).or(self.tabs.parked[t].as_ref()) };
        let Some(ring) = ring else { return Vec::new() };
        let (mut out, mut i) = (Vec::new(), ring.first());
        while i != ring.end() {
            out.extend(ring.line(i).map(|l| String::from_utf16_lossy(&l.text).trim_end_matches('\0').to_string()));
            i = ChatText::next(i);
        }
        out
    }

    #[cfg(test)]
    pub fn testing_control(&self) -> Option<[f32; 2]> {
        self.control_hit.map(|r| [(r[0] + r[2]) as f32 / 2.0, (r[1] + r[3]) as f32 / 2.0])
    }

    /// A row's words at row middle `mid`: the channel's mark at the card's edge,
    /// who speaks in its colour, what is said in a softer one, the item links in
    /// theirs, each link's place noted (`link_hits`).
    pub(super) fn draw_modern_row(&mut self, vui: &Vui, ui: &mut dyn crate::ui::Layout, text: &[u16], links: &[RowLink], name: Option<(u16, u16)>, color: [f32; 4], [top, bottom]: [i32; 2]) {
        let look = self.dress.style;
        let (head, mut body) = if self.dress.plain { (color, color) } else { tones(color) };
        if look.names == style::Names::Line {
            body = head;
        }
        let x0 = self.window.top_left()[0];
        let left = x0 as f32 + EDGE_IN;
        if look.bar() {
            let c = [head[0], head[1], head[2], 0.72];
            if crate::skin::stone::on() {
                // (cut square, as the stone's own lines are)
                let [x, y, y1] = [left + 3.6, top as f32 + 0.6, bottom as f32 - 0.6];
                ui.solid(3, c, [[x, y], [x + 1.8, y], [x + 1.8, y1], [x, y1]]);
            } else {
                ui.shape(Shape::Round, [left + 4.0, top as f32 + 0.6, 2.0, (bottom - top) as f32 - 1.2], 1.0, c);
            }
        }
        let said = name.map_or(0, |n| lead(text, n)).min(text.len());
        let who = name.filter(|_| look.names == style::Names::Bold).map_or(0, |n| usize::from(n.0) + usize::from(n.1)).min(said);
        // where the row's words change colour
        let mut cuts = vec![0, who, said, text.len()];
        for l in links {
            cuts.push((l.start as usize).min(text.len()));
            cuts.push((l.start as usize + l.len as usize).min(text.len()));
        }
        cuts.sort_unstable();
        cuts.dedup();
        let y = (top + bottom - ui.point_size()) / 2;
        for p in cuts.windows(2) {
            let (a, b) = (p[0], p[1]);
            let run = &text[a..b];
            let x = x0 + self.inset() + self.window.text_width(vui, ui, &text[..a]);
            let link = links.iter().find(|l| a >= l.start as usize && a < l.start as usize + l.len as usize);
            let c = if link.is_some() { if self.dress.plain { [1.0, 1.0, 0.55, 1.0] } else { crate::itemlink::COLOR } } else if a < said { head } else { body };
            // a soft shadow, not the game's: the card is dark already (the Stone
            // theme's words have their own)
            if !crate::skin::stone::on() {
                ui.draw_string_scaled([x as f32 + 0.7, y as f32 + 0.8], [0.0, 0.0, 0.0, 0.7], run, 1.0);
            }
            if b <= who {
                // (as wide as it was: what is after it, and what is clicked, stay where they are)
                ui.draw_strong([x as f32 - 0.3, y as f32], c, run, 1.0);
            } else {
                ui.draw_string([x, y], c, run);
            }
            if let Some(l) = link {
                let w = self.window.text_width(vui, ui, run);
                if self.dress.plain {
                    ui.fill_blended(c, [[x, bottom - 1], [x + w, bottom - 1], [x + w, bottom], [x, bottom]]);
                }
                self.link_hits.push(LinkHit { rect: [x, top, x + w, bottom], id: l.id, inst: l.inst });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &[u16]) -> i32 {
        s.len() as i32 * 8
    }

    /// The tabs keep their places whichever is shown, stay on the card at every width,
    /// and take a second row where one would leave them too small.
    #[test]
    fn the_tabs_fit_every_width() {
        struct Ruler;
        impl crate::ui::Layout for Ruler {}
        impl Raster for Ruler {
            fn blit(&mut self, _: u32, _: u32, _: [i32; 2], _: [i32; 2], _: [i32; 2], _: i32, _: f32) {}
            fn stretch_blit(&mut self, _: u32, _: u32, _: [i32; 2], _: [i32; 2], _: [i32; 2], _: [i32; 2], _: i32, _: f32) {}
            fn fill_fan(&mut self, _: [f32; 4], _: [[i32; 2]; 4]) {}
            fn blit_full(&mut self, _: u32, _: u32, _: [i32; 2], _: i32, _: f32) {}
            fn draw_string(&mut self, _: [i32; 2], _: [f32; 4], _: &[u16]) {}
            fn draw_centered_string(&mut self, _: [i32; 2], _: [f32; 4], _: &[u16], _: u32) {}
            fn string_width(&self, s: &[u16]) -> i32 {
                s.len() as i32 * 8
            }
            fn point_size(&self) -> i32 {
                16
            }
            fn viewport(&self) -> [i32; 4] {
                [0, 0, 640, 448]
            }
            fn set_viewport(&mut self, _: [i32; 4]) {}
        }
        let mut c = split();
        let mut two = 0;
        for wide in (165..900).step_by(5) {
            let wide = wide as f32;
            let of = |h: Heads| h.rows.iter().map(|r| r.iter().map(|h| h.t).collect::<Vec<_>>()).collect::<Vec<_>>();
            c.show_tab(0);
            let at = c.heads(&Ruler, wide);
            let sizes = (at.pad, at.k);
            for (j, row) in at.rows.iter().enumerate() {
                let end = 3.5 + row.iter().map(|h| h.w * at.k + h.cross + 2.0 * at.pad + 0.5).sum::<f32>();
                assert!(end <= wide - if j == 0 { 29.9 } else { 2.5 }, "{wide}: row {j} ends at {end}");
            }
            two += usize::from(at.rows.len() == 2);
            assert!(at.rows.len() == 2 || at.k >= ONE_ROW);
            assert!(wide < 200.0 || at.k >= ONE_ROW, "{wide}: {}", at.k);
            let rows = of(at);
            c.show_tab(channel_tab(Kind::Lfg));
            let lfg = c.heads(&Ruler, wide);
            assert_eq!(((lfg.pad, lfg.k), of(lfg)), (sizes, rows), "none moves as another is shown");
        }
        assert!(two > 5 && two < 100, "{two}");
    }

    fn split() -> WndChat {
        let mut c = WndChat::new();
        c.set_channels(true, true);
        c
    }

    /// Channel Tabs: a line is in its channel's tab and in Main, a hit in Combat
    /// alone; a line Main showed lights no tab, but a tell's dot stays till read.
    #[test]
    fn each_channel_has_a_tab_and_main_has_all_but_the_fight() {
        let mut c = split();
        let names: Vec<String> = c.tab_names().into_iter().map(|t| t.1).collect();
        assert_eq!(names, ["Main", "Say", "Party", "Guild", "Tells", "LFG", "Shout", "Combat", "System"]);
        let white = [1.0; 4];
        c.add_line("Bob: hello", white, 0, w, &[]);
        c.add_line("You hit a rat for 5 damage.", white, 0, w, &[]);
        c.add_line("Ann tells you, 'hey'", white, 0, w, &[]);
        assert_eq!(c.text.count(), 2, "the say and the tell");
        let lit: Vec<String> = c.tab_names().into_iter().filter(|t| t.2).map(|t| t.1).collect();
        assert_eq!(lit, ["Combat"], "what Main showed is read");
        assert!(c.tabs.told[channel_tab(Kind::Tells)], "a tell's red dot is there all the same");
        assert!(c.show_tab(channel_tab(Kind::Combat)));
        assert_eq!(c.text.count(), 1);
        assert!(c.show_tab(channel_tab(Kind::Say)));
        assert_eq!(c.text.count(), 1);
        // with a tab shown, Main's line is news to it, and the tab's own is not
        c.add_line("Bob: again", white, 0, w, &[]);
        assert_eq!(c.text.count(), 2);
        assert!(!c.tab_names()[1].2);
        assert!(c.show_tab(0));
        assert_eq!(c.text.count(), 3, "Main kept it too");
    }

    /// A tab taken out into its own window has its lines alone, and gives them
    /// back; the player's own tabs, with Channel Tabs off, are as they were.
    #[test]
    fn a_channel_taken_out_has_its_lines_to_itself() {
        let mut c = split();
        let guild = channel_tab(Kind::Guild);
        assert!(c.set_detached(guild, true));
        c.add_line("Ann tells the guild: hi", [0.25, 1.0, 0.8, 1.0], 0, w, &[]);
        assert_eq!((c.text.count(), c.pane(guild).unwrap().text.count()), (0, 1));
        assert!(c.set_detached(guild, false));
        assert!(c.show_tab(guild));
        assert_eq!(c.text.count(), 1);
        c.set_channels(false, true);
        assert_eq!((c.tab(), c.tab_names().len()), (0, 1), "back on Main, no other tab");
    }

    /// Tell Alert: a tell to a tab not shown is told once; the tab shown ends it, and one
    /// read as it comes in, or the player's own, is none.
    #[test]
    fn a_tell_is_told_once() {
        let mut c = split();
        let tells = channel_tab(Kind::Tells);
        c.add_line("You told Ann, 'hi'", [1.0; 4], 0, w, &[]);
        assert!(!c.tabs.alert.due);
        c.add_line("Ann tells you, 'hey'", [1.0; 4], 0, w, &[]);
        assert!(std::mem::take(&mut c.tabs.alert.due) && c.tabs.told[tells] && !c.tabs.alert.read);
        assert!(c.show_tab(tells) && std::mem::take(&mut c.tabs.alert.read) && !c.tabs.told[tells]);
        // gone stale, its lines are as new as if said now
        c.text.age(30_000);
        assert_eq!(c.count_lines(), 0);
        c.freshen(30_000);
        assert_eq!(c.count_lines(), 2);
        c.add_line("Ann tells you, 'you there?'", [1.0; 4], 0, w, &[]);
        assert!(!c.tabs.alert.due && !c.tabs.told[tells], "read as it came");
        for a in [TellAlert::Ping, TellAlert::Arrow, TellAlert::Off] {
            assert_eq!((TellAlert::from_key(a.key()), a.step(1).step(-1), a.step(1).step(1).step(1)), (Some(a), a, a));
        }
        assert!((0..2 * BOB_MS).all(|t| (0.0..=BOB).contains(&bob(t))) && bob(0) == 0.0 && bob(BOB_MS / 2) > BOB - 0.1);
    }

    /// LFG closed has no tab, and Main is shown for it; its hint is in its own tab alone,
    /// once, however often it is opened.
    #[test]
    fn lfg_opens_and_closes() {
        let mut c = split();
        let lfg = channel_tab(Kind::Lfg);
        let hints = |c: &WndChat, t: usize| c.testing_rows(t).iter().filter(|r| is_hint(&crate::ui::wide(r))).count();
        c.lfg_hint(0, w);
        c.add_line("Ann tells LFG: tank?", LFG_COLOR, 0, w, &[]);
        assert_eq!((hints(&c, lfg), hints(&c, 0), c.testing_rows(0).len()), (1, 0, 1));
        assert!(c.show_tab(lfg) && c.lfg_shown());
        c.set_channels(true, false);
        c.lfg_hint(0, w);
        assert!(c.tab() == 0 && !c.lfg_shown() && !c.show_tab(lfg) && c.tab_names().len() == 8);
        for _ in 0..3 {
            c.set_channels(true, true);
            c.lfg_hint(0, w);
        }
        assert!(c.show_tab(lfg));
        assert_eq!((hints(&c, lfg), c.testing_rows(lfg).len()), (1, 2), "what was said is still there");
        assert!(c.set_detached(lfg, true));
        c.set_channels(true, true);
        assert!(c.pane(lfg).unwrap().lfg_shown() && !c.lfg_shown());
        assert_eq!([5, 6, 7, 8, 9, 10, 4, 11].map(|t| old_channel(t).map(|k| CHANNEL_TABS[k].0)), [Some("Party"), Some("Guild"), Some("Tells"), Some("Shout"), Some("Combat"), Some("System"), None, None]);
    }

    #[test]
    fn a_tab_talks_to_its_channel() {
        let to = |k: Kind| tab_channel(channel_tab(k));
        assert_eq!((to(Kind::Say), to(Kind::Group), to(Kind::Raid), to(Kind::Shouts), to(Kind::Guild)), (Some(0), Some(2), Some(2), Some(3), Some(4)));
        assert_eq!((to(Kind::Tells), to(Kind::Combat), tab_channel(0), tab_channel(1), to(Kind::Lfg)), (None, None, None, None, Some(LFG_MODE)));
    }

    #[test]
    fn who_speaks_is_told_from_what_is_said() {
        let of = |s: &str, n: (u16, u16)| {
            let t = crate::ui::wide(s);
            String::from_utf16_lossy(&t[..lead(&t, n)])
        };
        assert_eq!(of("Ann shouts: its 5:30", (0, 3)), "Ann shouts:");
        assert_eq!(of("Ann tells you, 'a: b'", (0, 3)), "Ann tells you,");
        assert_eq!(of("[GM] Ann: hi", (5, 3)), "[GM] Ann:");
        assert_eq!(of("Ann", (0, 3)), "Ann");
        // the colours are never out of range, and the name's is the stronger
        let (a, b) = tones([0.25, 1.0, 0.25, 1.0]);
        assert!(a.iter().chain(&b).all(|v| (0.0..=1.0).contains(v)) && a[0] < b[0]);
    }
}

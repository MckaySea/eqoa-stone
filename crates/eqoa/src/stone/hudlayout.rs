//! The Stone UI: what it adds to `hudlayout.rs`, kept out of the official file.

use super::*;

/// The least and most a piece's size can be, in percent.
pub(super) const SIZE_LEAST: u16 = 40;

pub(super) const SIZE_MOST: u16 = 300;

/// Each piece: the official ones, and after the chat's own windows a channel's.
pub const PIECES: [Piece; THEIR_PIECES.len() + CHANNELS.len() + 3] = {
    let mut out = [Piece::Player; THEIR_PIECES.len() + CHANNELS.len() + 3];
    let (mut i, mut j) = (0, 0);
    while i < THEIR_PIECES.len() {
        out[j] = THEIR_PIECES[i];
        j += 1;
        if matches!(THEIR_PIECES[i], Piece::Chat3) {
            let mut k = 0;
            while k < CHANNELS.len() {
                out[j] = CHANNELS[k];
                j += 1;
                k += 1;
            }
        }
        i += 1;
    }
    out[j] = Piece::Xp;
    out[j + 1] = Piece::PetBar;
    out[j + 2] = Piece::Compass;
    out
};

/// The channels' windows, in their tabs' order (`chat::CHANNEL_TABS`).
const CHANNELS: [Piece; crate::chat::CHANNEL_TABS.len()] = [Piece::SayChat, Piece::PartyChat, Piece::GuildChat, Piece::TellsChat, Piece::LfgChat, Piece::ShoutChat, Piece::CombatChat, Piece::SystemChat];

/// Their names in `hud.opt`, and on their outlines.
const CHANNEL_NAMES: [(&str, &str); CHANNELS.len()] = [
    ("say-chat", "Say Chat"),
    ("party-chat", "Party Chat"),
    ("guild-chat", "Guild Chat"),
    ("tells-chat", "Tells"),
    ("lfg-chat", "LFG"),
    ("shout-chat", "Shouts"),
    ("combat-chat", "Combat Log"),
    ("system-chat", "System Chat"),
];

/// A line of `hud.opt` with a channel's window under its own name: until LFG came they
/// were chat4 to chat10, and chat4 is the official fourth tab's now.
pub(super) fn stone_line(line: &str) -> String {
    let named = |w: &str| w.strip_prefix("chat").and_then(|n| n.parse().ok()).and_then(crate::chat::old_channel).map(|k| CHANNEL_NAMES[k].0.to_string());
    line.split_whitespace().take(2).find_map(|w| named(w).map(|n| line.replacen(w, &n, 1))).unwrap_or_else(|| line.to_string())
}

impl Piece {
    /// The chat tab a channel's window shows.
    pub(super) fn stone_tab(self) -> Option<usize> {
        CHANNELS.iter().position(|&p| p == self).map(|i| crate::chat::TABS + 1 + i)
    }

    /// A channel's window's name in `hud.opt`.
    pub(super) fn stone_key(self) -> &'static str {
        if self == Piece::Xp {
            return "xp";
        }
        if self == Piece::PetBar {
            return "petbuttons";
        }
        if self == Piece::Compass {
            return "compass";
        }
        CHANNELS.iter().position(|&p| p == self).map_or("", |i| CHANNEL_NAMES[i].0)
    }

    /// The outline's name where it is not the official one.
    pub(super) fn stone_label(self) -> Option<&'static str> {
        if self == Piece::Settings {
            return Some("Icon Bar");
        }
        if self == Piece::Xp {
            return Some("XP Tracker");
        }
        if self == Piece::PetBar {
            return Some("Pet Buttons");
        }
        if self == Piece::Compass {
            return Some("Compass");
        }
        CHANNELS.iter().position(|&p| p == self).map(|i| CHANNEL_NAMES[i].1)
    }

    /// The window of chat tab `t` (0 the main box).
    pub fn of_chat(t: usize) -> Piece {
        PIECES.into_iter().find(|p| p.chat_tab() == Some(t)).unwrap_or(Piece::Chat)
    }

    /// A chat window, the main box or a tab's own.
    pub fn is_chat(self) -> bool {
        self.chat_tab().is_some()
    }
}

/// Something for each piece: an array that starts empty however many there are (the
/// standard library's own does up to 32).
#[derive(Clone, Copy)]
pub(super) struct Each<T>([T; N]);

impl<T: Default + Copy> Default for Each<T> {
    fn default() -> Self {
        Each([T::default(); N])
    }
}

impl<T> From<[T; N]> for Each<T> {
    fn from(a: [T; N]) -> Self {
        Each(a)
    }
}

impl<T> std::ops::Deref for Each<T> {
    type Target = [T; N];
    fn deref(&self) -> &[T; N] {
        &self.0
    }
}

impl<T> std::ops::DerefMut for Each<T> {
    fn deref_mut(&mut self) -> &mut [T; N] {
        &mut self.0
    }
}

/// What the layout keeps for the Stone UI (`State::stone`).
#[derive(Default)]
pub(super) struct StoneState {
    /// The pet's bar has been up since the group's cards were: their place under
    /// it is kept while it is away, so they do not move in the middle of a fight.
    pub(super) pet_seen: bool,
    /// The player's frame is drawn with no emblem or compass left of it (`skin::unit::player`).
    pub(super) bare: bool,
    /// The piece under the mouse in play, since when, and its handles as drawn
    /// (`draw_handles`).
    pub(super) under: Option<(Piece, i64)>,
    pub(super) pointer: Option<[f32; 2]>,
    pub(super) handles: Option<Handles>,
    /// Where the tell alert's arrow is over the main chat (`chatlook::draw_alert`).
    pub(super) arrow: Option<[f32; 4]>,
    /// Where on the minimap the compass rides while it has no place of its own, as the
    /// minimap draws; none where it is in the player's frame (`compass_rides`).
    pub(super) rides: Option<[f32; 2]>,
    /// A chat window being resized by its handle: the size it has meanwhile.
    pub(super) live_size: Option<(usize, [u8; 2])>,
}

/// The unit frame's own drawing (`skin::unit::player`): its left, its bottom
/// and the compass's left; the pet's card's height; the gap between cards.
pub(super) const UNIT: [f32; 3] = [62.0, 78.0, 12.0];

pub(super) const PET_CARD: f32 = 26.0;

pub(super) const CARD_GAP: f32 = 4.0;

/// Where the group's and the pet's cards are drawn (`hud::GROUP_AT`).
pub(super) const CARDS_AT: [f32; 2] = [20.0, 93.0];

/// The compass's middle and how far out its rose goes, as it draws (its place in the
/// player's frame).
pub const COMPASS: ([f32; 2], f32) = ([35.0, 39.0], 22.0);

/// The compass rides at `on` the minimap while the player has not placed it, or (none) is
/// in the player's frame.
pub fn compass_rides(on: Option<[f32; 2]>) {
    with(|s| s.stone.rides = on);
}

/// Whether the player has put `piece` somewhere.
pub fn placed(piece: Piece) -> bool {
    with(|s| s.layout.get(piece).is_some())
}

/// Whether frame point `p` is on the compass where it is drawn: a click there opens the map.
pub fn on_compass(p: [f32; 2], b: Beyond) -> bool {
    if drawn(Piece::Compass).is_none() {
        return false;
    }
    let (c, r) = COMPASS;
    let at = local_point(Piece::Compass, p, b);
    (at[0] - c[0]).hypot(at[1] - c[1]) <= r
}

/// `piece`'s size, percent: the compass is as large as what it rides on makes it, until it
/// has a place of its own.
pub(super) fn percent_in(s: &State, piece: Piece) -> u16 {
    let own = s.layout.percent[piece.index()];
    if piece != Piece::Compass || s.layout.get(piece).is_some() {
        return own;
    }
    let host = s.layout.percent[host(s).index()];
    size_step((f32::from(own) * f32::from(host) / 100.0).round() as u16)
}

fn host(s: &State) -> Piece {
    if s.stone.rides.is_some() { Piece::Minimap } else { Piece::Player }
}

/// The compass about to have a place of its own keeps the size it has.
pub(super) fn settle(s: &mut State, piece: Piece) {
    if piece == Piece::Compass {
        s.layout.percent[piece.index()] = percent_in(s, piece);
    }
}

/// The drag `d` as it goes on with the pointer at `p`: the compass's first move takes it
/// off what it rides on, where it is and as large as it is. None before that: a press on
/// its handle alone leaves it riding.
pub(super) fn come_loose(s: &mut State, d: Drag, p: [f32; 2], b: Beyond) -> Option<Drag> {
    if d.piece != Piece::Compass || s.layout.get(d.piece).is_some() {
        return Some(d);
    }
    let rect = s.drawn[d.piece.index()].filter(|_| (p[0] - d.from[0]).hypot(p[1] - d.from[1]) >= 1.0)?;
    settle(s, d.piece);
    let at = Place::of(d.piece, drawn_shift(s, d.piece, b), rect, b);
    s.layout.set(d.piece, Some(at));
    let kind = match d.kind {
        DragKind::Scale { rect, direction, .. } => DragKind::Scale { rect, direction, percent: s.layout.percent[d.piece.index()], place: Some(at) },
        k => k,
    };
    let d = Drag { kind, ..d };
    s.drag = Some(d);
    Some(d)
}

/// The PC interface's column at the upper left, for what the player has not
/// placed: the pet's bar under the player's own frame, the group's cards under
/// that, each going with the frame where it is put and however large it is.
pub(super) fn column(s: &State, piece: Piece, b: Beyond) -> [f32; 2] {
    let k = crate::settings::client().hud_scale as f32 * 0.01;
    let factor = |p: Piece| k * f32::from(s.layout.percent[p.index()]) / 100.0;
    if piece == Piece::PetBar {
        // beside the pet's card wherever that is, on its other side where the screen ends
        use crate::extras::petbar::{WIDTH, beside};
        let (at, pet, own) = (shift_in(s, Piece::Pet, b), factor(Piece::Pet), factor(piece));
        let card = at[0] + CARDS_AT[0] * pet;
        let beside = beside();
        let after = card + (beside - CARDS_AT[0]) * pet;
        let x = if after + WIDTH * own > SCREEN_W + 2.0 * b.side { card - 3.0 * pet - WIDTH * own } else { after };
        return [x - beside * own, at[1] + CARDS_AT[1] * (pet - own)];
    }
    if piece == Piece::Compass {
        // on the minimap's corner, or in the player's own frame, wherever that is
        let lies = |p: Piece, at: [f32; 2], f: f32| -> [f32; 2] {
            let (corner, off) = anchor(p, b);
            std::array::from_fn(|i| corner[i] + off[i] + (at[i] - corner[i]) * f)
        };
        let on = host(s);
        let (to, moved) = (lies(on, s.stone.rides.unwrap_or(COMPASS.0), factor(on)), shift_in(s, on, b));
        let from = lies(piece, COMPASS.0, k * f32::from(percent_in(s, piece)) / 100.0);
        return [to[0] + moved[0] - from[0], to[1] + moved[1] - from[1]];
    }
    let (me, own) = (factor(Piece::Player), factor(piece));
    let at = shift_in(s, Piece::Player, b);
    // the frame's own corner is the screen's, as the cards' is
    let under = at[1] + UNIT[1] * me + CARD_GAP * k;
    let [x, y] = if piece == Piece::Pet {
        [at[0] + if s.stone.bare { UNIT[2] } else { UNIT[0] } * me, under]
    } else {
        let pet = if s.stone.pet_seen && s.layout.get(Piece::Pet).is_none() { PET_CARD * factor(Piece::Pet) + CARD_GAP * k } else { 0.0 };
        [at[0] + UNIT[2] * me, under + pet]
    };
    [x - CARDS_AT[0] * own, y - CARDS_AT[1] * own]
}

/// Class Emblems off: the player's bars stand where the emblem was, the pet's card under them.
pub fn set_bare(on: bool) {
    with(|s| s.stone.bare = on);
}

/// The pet's card, `n` moved by `at`, over the action bars where it would be behind them:
/// put close above them, it was covered once another row was shown. Its place is kept, and
/// it is back there when the row goes.
pub(super) fn clear_of_bars(s: &State, n: [f32; 4], at: [f32; 2], b: Beyond) -> [f32; 2] {
    let Some(bars) = s.drawn[Piece::SpellBars.index()] else { return at };
    // its buttons go with it, beside it, while they are not put elsewhere
    let with = if s.layout.get(Piece::PetBar).is_none() && crate::settings::client().pet_buttons {
        s.drawn[Piece::PetBar.index()].map_or(0.0, |r| r[2] - r[0] + CARD_GAP)
    } else {
        0.0
    };
    let (x0, x1) = (n[0] + at[0], n[2] + at[0] + with);
    let over = x0 < bars[2] && x1 > bars[0] && n[1] + at[1] < bars[3] && n[3] + at[1] > bars[1];
    let up = (bars[1] - CARD_GAP - n[3]).round();
    if over && n[1] + up >= b.screen()[1] { [at[0], up] } else { at }
}

/// How far under where the game has it the group's piece begins, in its own
/// drawing's pixels: what a raid's list has less room by (`raidlist::Fit`).
pub fn group_drop(b: Beyond) -> i32 {
    let k = scale(Piece::Group, b).factor;
    (shift(Piece::Group, b)[1] / k.max(0.1)).ceil().clamp(0.0, 200.0) as i32
}

/// A piece's handles in play, as drawn: the one that moves it, the one at its
/// corner that sizes it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Handles {
    pub(super) piece: Piece,
    pub(super) mover: [f32; 4],
    pub(super) corner: ScaleGrip,
    pub(super) row: f32,
}

/// How long the mouse is on a piece before its handles come (ms), and how long
/// they take to.
pub(super) const REST: i64 = 260;

pub(super) const COME: f32 = 120.0;

/// How far off a piece its handles still are, once up.
pub(super) const HOLD: f32 = 13.0;

pub(super) fn within(r: [f32; 4], p: [f32; 2], by: f32) -> bool {
    p[0] >= r[0] - by && p[0] <= r[2] + by && p[1] >= r[1] - by && p[1] <= r[3] + by
}

/// A bar held where it is, as large as it is, by the hotbars' lock: no handles in play.
/// Move HUD still moves it.
fn held_by_lock(k: Piece) -> bool {
    matches!(k, Piece::SpellBars | Piece::UtilityBars | Piece::EquipmentBar) && crate::settings::bars_locked()
}

/// The mouse at frame point `p` in play at `now` ms (`None`: gone, or a window's):
/// the piece it rests on has its handles.
pub fn hover(p: Option<[f32; 2]>, now: i64) {
    with(|s| {
        s.stone.pointer = p;
        let Some(p) = p.filter(|_| !s.unlocked && crate::settings::client().hud_handles) else {
            s.stone.under = None;
            return;
        };
        // locked with its handles up
        s.stone.under = s.stone.under.filter(|u| !held_by_lock(u.0));
        // the one it has, on its handles whatever is under them (the pet's lie
        // on the player's frame) and out to them; else the smallest there
        if let Some((k, _)) = s.stone.under
            && s.stone.handles.is_some_and(|h| h.piece == k && (within(h.mover, p, 3.0) || within(h.corner.rect, p, 3.0)))
        {
            return;
        }
        if let Some((k, _)) = s.stone.under
            && s.stone.handles.is_some_and(|h| h.piece == k)
            && s.drawn[k.index()].is_some_and(|r| within(r, p, HOLD))
            && piece_at_in(s, p).is_none_or(|o| o == k)
        {
            return;
        }
        let fixed = |k: Piece| k.clicks_through() || matches!(k, Piece::MapTooltip | Piece::SpellTooltip | Piece::RaidPrompts | Piece::TargetInfo) || s.layout.pinned[k.index()] || held_by_lock(k);
        let at = piece_at_in(s, p).filter(|&k| !fixed(k));
        if s.stone.under.map(|u| u.0) != at {
            s.stone.under = at.map(|k| (k, now));
        }
    });
}

/// A press at frame point `p` on a handle: its piece taken by it.
pub fn press_handle(p: [f32; 2], b: Beyond) -> bool {
    with(|s| {
        let Some(h) = s.stone.handles.filter(|h| !held_by_lock(h.piece)) else { return false };
        let i = h.piece.index();
        let Some(rect) = s.drawn[i] else { return false };
        let shift = drawn_shift(s, h.piece, b);
        let kind = if within(h.corner.rect, p, 2.0) {
            match h.piece.chat_tab() {
                Some(tab) => {
                    let (w, rows) = s.layout.pane_size(tab);
                    let k = crate::settings::client().display_ui().hud_scale as f32 / 100.0 * f32::from(s.layout.percent[i]) / 100.0;
                    let unit = [crate::chat::ChatSize::BASE_WIDTH as f32 * k / 100.0, h.row];
                    let place = Some(Place::of(h.piece, shift, rect, b));
                    DragKind::Chat(ChatResize { initial: [w, rows], next: [w, rows], unit, place, way: h.corner.direction, live: true })
                }
                None => DragKind::Scale { rect, direction: h.corner.direction, percent: s.layout.percent[i], place: s.layout.get(h.piece) },
            }
        } else if within(h.mover, p, 2.0) {
            DragKind::Move
        } else {
            return false;
        };
        s.drag = Some(Drag { piece: h.piece, from: p, shift, kind });
        s.pressed = true;
        true
    })
}

/// The tell alert's arrow is over the main chat this frame, at `at` as the chat draws;
/// none is.
pub fn note_arrow(ui: &Ui, at: Option<[f32; 4]>) {
    let b = Beyond { side: ui.side(), top: ui.top() };
    let on = |x: f32, y: f32| frame_point(Piece::Chat, [x, y], b);
    let at = at.map(|r| (on(r[0], r[1]), on(r[2], r[3]))).map(|(a, z)| [a[0], a[1], z[0], z[1]]);
    with(|s| s.stone.arrow = at);
}

/// The middle of the mover 30 wide that would be at `mid`, its top at `top`, beside the
/// arrow at `w` where it would cover it.
fn beside(mid: f32, top: f32, w: [f32; 4]) -> f32 {
    let (left, right) = (w[0] - 19.0, w[2] + 19.0);
    if top + 8.0 <= w[1] || top >= w[3] || mid <= left || mid >= right {
        return mid;
    }
    if mid - left < right - mid { left } else { right }
}

/// The handles of the piece the mouse rests on, over the HUD (`frame_end` first):
/// a line round it, a grip over it that moves it, one at its corner that sizes it.
pub fn draw_handles(r: &mut crate::ui::UiRaster, now: i64) {
    use crate::skin::{paint, shape::Shape};
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let b = Beyond { side: r.ui.side(), top: r.ui.top() };
    let (drag, pointer, up) = with(|s| (s.drag, s.stone.pointer, s.stone.under.filter(|u| !held_by_lock(u.0))));
    let shown = drag.map(|d| (d.piece, 1.0)).or_else(|| up.map(|(k, t)| (k, ((now - t - REST) as f32 / COME).min(1.0)))).filter(|u| u.1 > 0.0);
    let Some(((piece, a), at)) = shown.and_then(|u| drawn(u.0).map(|r| (u, r))) else {
        with(|s| s.stone.handles = None);
        return;
    };
    let (anchor, vertical, shift) = (r.ui.anchor, r.ui.vertical, r.ui.shift);
    (r.ui.anchor, r.ui.vertical, r.ui.shift) = (render::ui::Anchor::Middle, render::ui::Vertical::Middle, [0.0; 2]);
    let from = r.ui.quads.len();
    let screen = b.screen();
    let mut grip = grips(piece, at, b)[0];
    // the chat's own corner is its box's top, over its tabs
    if grip.direction[1] < 0.0 { grip.rect[1] += 4.0; grip.rect[3] += 4.0; }
    let mid = ((at[0] + at[2]) / 2.0).clamp(screen[0] + 16.0, screen[2] - 16.0);
    let top = if at[1] - 11.0 >= screen[1] { at[1] - 10.0 } else { (at[3] + 2.0).min(screen[3] - 9.0) };
    let mid = with(|s| s.stone.arrow).filter(|_| piece == Piece::Chat).map_or(mid, |w| beside(mid, top, w));
    let mover = [mid - 15.0, top, mid + 15.0, top + 8.0];
    let gold = |k: f32| [paint::GOLD[0], paint::GOLD[1], paint::GOLD[2], k * a];
    let held = |r: [f32; 4]| pointer.is_some_and(|p| within(r, p, 2.0));
    let (moving, sizing) = match drag {
        Some(d) => (matches!(d.kind, DragKind::Move), !matches!(d.kind, DragKind::Move)),
        None => (held(mover) && !held(grip.rect), held(grip.rect)),
    };
    let size = |r: [f32; 4]| [r[0], r[1], r[2] - r[0], r[3] - r[1]];
    paint::shape(r, white, Shape::Ring, [at[0] - 1.5, at[1] - 1.5, at[2] - at[0] + 3.0, at[3] - at[1] + 3.0], 5.0, gold(if drag.is_some() { 0.85 } else { 0.38 }));
    // the mover: a pill with its dots
    paint::shape(r, white, Shape::Round, size(mover), 4.0, [0.04, 0.048, 0.07, 0.94 * a]);
    paint::shape(r, white, Shape::Ring, size(mover), 4.0, gold(if moving { 1.0 } else { 0.55 }));
    for k in 0..5 {
        paint::shape(r, white, Shape::Round, [mid - 8.8 + 4.0 * k as f32, top + 3.1, 1.8, 1.8], 0.9, gold(if moving { 1.0 } else { 0.8 }));
    }
    // the corner: a round tab with an arrow each way
    let [l, t, x1, y1] = grip.rect;
    let (cx, cy) = ((l + x1) / 2.0, (t + y1) / 2.0);
    let [dx, dy] = grip.direction;
    paint::shape(r, white, Shape::Round, [l, t, x1 - l, y1 - t], 5.5, [0.04, 0.048, 0.07, 0.94 * a]);
    paint::shape(r, white, Shape::Ring, [l, t, x1 - l, y1 - t], 5.5, gold(if sizing { 1.0 } else { 0.55 }));
    let c = gold(if sizing { 1.0 } else { 0.85 });
    for (k, n) in [(0.0, 3.0), (2.2, 2.0), (4.4, 1.0)] {
        // three short lines across the corner, the longest inmost
        for j in 0..(n as i32 * 2) {
            let u = j as f32 / 2.0 - n / 2.0 + 0.25;
            let (x, y) = (cx + dx * (k - 1.9) * 0.62 + dx * u * 1.5, cy + dy * (k - 1.9) * 0.62 - dy * u * 1.5);
            paint::shape(r, white, Shape::Round, [x - 0.55, y - 0.55, 1.1, 1.1], 0.55, c);
        }
    }
    // what it is, and its size while it changes
    let words = match drag.map(|d| d.kind) {
        Some(DragKind::Chat(z)) => format!("{}  {} rows", piece.label(), z.next[1]),
        Some(DragKind::Scale { .. }) => format!("{}  {}%", piece.label(), piece_scale_percent(piece)),
        _ if moving => format!("Move {}", piece.label()),
        _ if sizing => format!("Resize {}", piece.label()),
        _ => String::new(),
    };
    if !words.is_empty() {
        let w = paint::width(&r.ui, font, 0.62, &words) + 12.0;
        let x = (mid - w / 2.0).clamp(screen[0] + 2.0, (screen[2] - w - 2.0).max(screen[0] + 2.0));
        let y = if top < at[1] { top - 16.0 } else { top + 11.0 };
        let y = if y < screen[1] + 1.0 { at[1] + 4.0 } else { y.min(screen[3] - 15.0) };
        paint::shape(r, white, Shape::Round, [x, y, w, 14.0], 4.0, [0.04, 0.048, 0.07, 0.95]);
        paint::text(r, font, x + 6.0, y + 0.6, 0.62, paint::WHITE, &words);
    }
    for q in &mut r.ui.quads[from..] {
        q.clip = Some(render::ui::WHOLE);
    }
    (r.ui.anchor, r.ui.vertical, r.ui.shift) = (anchor, vertical, shift);
    let row = piece.chat_tab().map_or(0.0, |_| ((r.ui.fonts[font].height as f32 * crate::settings::chat_text_scale()).round() - 4.0).max(1.0) * scale(piece, b).factor);
    with(|s| s.stone.handles = Some(Handles { piece, mover, corner: grip, row }));
}

/// The pieces where a file of the player's has them.
#[cfg(test)]
pub(crate) fn testing_text(text: &str) {
    with(|s| s.layout = Layout::from_text(text));
}

/// The handles up: their piece, the mover's middle and the corner's, and which
/// way the corner pulls.
#[cfg(test)]
pub(crate) fn testing_handles() -> Option<(Piece, [f32; 2], [f32; 2], [f32; 2])> {
    let mid = |r: [f32; 4]| [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
    with(|s| s.stone.handles.map(|h| (h.piece, mid(h.mover), mid(h.corner.rect), h.corner.direction)))
}

/// `piece` put `by` from where it is by itself.
#[cfg(test)]
pub(crate) fn testing_put(piece: Piece, by: [f32; 2]) {
    let (h, v) = piece.own();
    with(|s| s.layout.set(piece, Some(Place { h, dx: by[0], v, dy: by[1] })));
}

impl ChatResize {
    /// Where the box goes at the size it is dragged to, its other corner still.
    pub(super) fn kept(self) -> Option<Place> {
        let [dx, dy] = self.delta();
        self.place.map(|p| Place { dx: p.dx + dx * self.way[0].max(0.0), dy: p.dy + dy * self.way[1].max(0.0), ..p })
    }
}

#[cfg(test)]
mod tests {
    /// The mover stands beside the tell alert's arrow, on the nearer side, and where it
    /// was when it is clear of it.
    #[test]
    fn the_mover_keeps_off_the_arrow() {
        let w = [90.0, 40.0, 107.0, 60.0];
        assert_eq!([super::beside(95.0, 48.0, w), super::beside(103.0, 48.0, w)], [71.0, 126.0]);
        assert_eq!([super::beside(60.0, 48.0, w), super::beside(140.0, 48.0, w), super::beside(98.0, 62.0, w)], [60.0, 140.0, 98.0]);
    }

    /// The compass is as large as what it rides on makes it, and keeps that size as it is
    /// given a place; its line reads back.
    #[test]
    fn the_compass_keeps_its_size_as_it_comes_loose() {
        use super::*;
        let mut s = State::default();
        s.stone.rides = Some([479.0, 55.0]);
        s.layout.percent[Piece::Minimap.index()] = 150;
        s.layout.percent[Piece::Compass.index()] = 80;
        assert_eq!((percent_in(&s, Piece::Compass), percent_in(&s, Piece::Minimap)), (120, 150));
        s.stone.rides = None;
        assert_eq!(percent_in(&s, Piece::Compass), 80, "the player's frame is at its own size");
        s.stone.rides = Some([479.0, 55.0]);
        settle(&mut s, Piece::Compass);
        s.layout.set(Piece::Compass, Some(Place { h: Edge::End, dx: 4.0, v: Edge::Start, dy: 9.0 }));
        assert_eq!(percent_in(&s, Piece::Compass), 120);
        let t = s.layout.to_text();
        assert!(t.contains("compass r 4 t 9") && t.contains("size compass 120"), "{t}");
        assert_eq!(Layout::from_text(&t), s.layout);
    }

    /// A channel's window placed before LFG came is the same channel's now; the official
    /// tabs' are theirs.
    #[test]
    fn a_channels_window_keeps_its_place() {
        use super::{Layout, Piece};
        let old = Layout::from_text("chat5 r -8 b 12\nsize chat7 120\npin chat10\nchat4 r -9 b 30\nchat l 5 b 6\nchat-size 70 8\n");
        assert!(old.get(Piece::PartyChat).is_some() && old.get(Piece::Chat4).is_some() && old.get(Piece::Chat).is_some() && old.get(Piece::SayChat).is_none());
        assert_eq!((old.percent[Piece::TellsChat.index()], old.pinned[Piece::SystemChat.index()]), (120, true));
        let t = old.to_text();
        assert!(t.contains("party-chat r -8 b 12") && t.contains("size tells-chat 120") && t.contains("pin system-chat") && t.contains("chat-size 70 8"), "{t}");
        assert_eq!(Layout::from_text(&t).to_text(), t);
        for t in 0..=crate::chat::PANES {
            assert_eq!(Piece::of_chat(t).chat_tab(), Some(t));
        }
    }
}

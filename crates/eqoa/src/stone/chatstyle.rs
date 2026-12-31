//! Chat Options (`floats::chatopts`, the cog on the chat's header): how a tab's
//! messages are laid out, what in them is lit, and when each came in. The box is as
//! large as Chat Width, Chat Rows and Chat Text Size make it whatever is chosen here:
//! more room between messages is fewer of them, not a taller box. The PC interface's
//! skin alone has any of it. A child of `chat`, for its fields.

use super::*;
use crate::skin::shape::Shape;
use crate::ui::TextScale;

/// The time a message came in, before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stamps {
    #[default]
    Off,
    /// 3:35
    Short,
    /// 3:35 PM
    Full,
}

/// How a speaker's name stands out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Names {
    /// in the channel's colour, what is said in a softer one
    #[default]
    Colored,
    Bold,
    /// all of the line in the channel's colour
    Line,
}

/// How a tab's messages look: one for all of the chat, and any tab may have its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatStyle {
    /// between one message and the next, of `GAPS`
    pub gap: u8,
    /// a line's height, of `SPACINGS`
    pub line: u8,
    pub stamps: Stamps,
    pub names: Names,
    /// the bar of the channel's colour at the left; none: as the theme has it (`bar`)
    pub strip: Option<bool>,
    /// every other message on a lighter ground
    pub stripes: bool,
    /// its text's size, 0 Chat Text Size's
    pub text: u8,
}

impl Default for ChatStyle {
    fn default() -> Self {
        ChatStyle { gap: 0, line: 1, stamps: Stamps::Off, names: Names::Colored, strip: None, stripes: false, text: 0 }
    }
}

pub const GAPS: [&str; 4] = ["None", "Small", "Medium", "Large"];
pub const SPACINGS: [&str; 3] = ["Tight", "Normal", "Loose"];
/// Each as a part of the text's height: the room between messages, and what a line has
/// over or under the usual.
const GAP: [f32; 4] = [0.0, 0.20, 0.42, 0.75];
const SPACING: [f32; 3] = [-0.11, 0.0, 0.17];

impl Stamps {
    pub const ALL: [Self; 3] = [Self::Off, Self::Short, Self::Full];

    pub fn name(self) -> &'static str {
        ["Off", "3:35", "3:35 PM"][self as usize]
    }

    /// The minute of the day `m`, said so.
    pub fn say(self, m: u16) -> String {
        let (h, m) = (m / 60 % 24, m % 60);
        let hour = if h % 12 == 0 { 12 } else { h % 12 };
        match self {
            Self::Off => String::new(),
            Self::Short => format!("{hour}:{m:02}"),
            Self::Full => format!("{hour}:{m:02} {}", if h < 12 { "AM" } else { "PM" }),
        }
    }
}

impl Names {
    pub const ALL: [Self; 3] = [Self::Colored, Self::Bold, Self::Line];

    pub fn name(self) -> &'static str {
        ["Colored", "Bold", "Whole Line"][self as usize]
    }
}

impl ChatStyle {
    /// Whether the channel's bar is there: slate has it until it is turned off, stone
    /// where it is turned on.
    pub fn bar(&self) -> bool {
        self.strip.unwrap_or(!crate::skin::stone::on())
    }

    /// As its line of the settings file has it.
    pub fn text(&self) -> String {
        let n = [self.gap, self.line, self.stamps as u8, self.names as u8, self.strip.map_or(0, |on| 2 - u8::from(on)), u8::from(self.stripes), self.text];
        n.map(|n| n.to_string()).join(",")
    }

    /// One that does not read is none.
    pub fn from_text(s: &str) -> Option<Self> {
        let n: Vec<u8> = s.split(',').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
        let &[gap, line, stamps, names, strip, stripes, text] = n.as_slice() else { return None };
        let sized = text == 0 || (crate::settings::CHAT_TEXT_MIN..=crate::settings::CHAT_TEXT_MAX).contains(&text);
        (usize::from(gap) < GAP.len() && usize::from(line) < SPACING.len() && strip < 3 && stripes < 2 && sized).then_some(())?;
        Some(ChatStyle { gap, line, stamps: *Stamps::ALL.get(usize::from(stamps))?, names: *Names::ALL.get(usize::from(names))?, strip: (strip > 0).then_some(strip == 1), stripes: stripes == 1, text })
    }
}

/// The colours a channel can be given: each its key, its name and itself. 0 is the
/// game's own, so the first of these is 1.
pub const INKS: [(&str, &str, [u8; 3]); 16] = [
    ("white", "White", [255, 255, 255]),
    ("grey", "Grey", [178, 178, 178]),
    ("sand", "Sand", [226, 202, 150]),
    ("yellow", "Yellow", [255, 238, 92]),
    ("gold", "Gold", [255, 192, 60]),
    ("orange", "Orange", [255, 146, 50]),
    ("red", "Red", [255, 90, 78]),
    ("rose", "Rose", [255, 150, 160]),
    ("pink", "Pink", [255, 120, 220]),
    ("violet", "Violet", [198, 140, 255]),
    ("blue", "Blue", [112, 142, 255]),
    ("sky", "Sky Blue", [120, 200, 255]),
    ("teal", "Teal", [70, 224, 214]),
    ("mint", "Mint", [130, 255, 194]),
    ("green", "Green", [84, 236, 84]),
    ("lime", "Lime", [190, 240, 80]),
];

pub fn ink(n: u8) -> Option<[f32; 4]> {
    let [r, g, b] = INKS.get(usize::from(n).checked_sub(1)?)?.2.map(|v| f32::from(v) / 255.0);
    Some([r, g, b, 1.0])
}

/// About the colour a server gives a channel's lines.
pub fn usual(kind: Kind) -> [f32; 4] {
    let [r, g, b] = match kind {
        Kind::Tells => [255, 127, 255],
        Kind::Group => [128, 128, 255],
        Kind::Guild => [64, 255, 204],
        Kind::Shouts => SHOUT_COLOR,
        Kind::Rolls => [255, 215, 64],
        Kind::Lfg => return LFG_COLOR,
        _ => [255, 255, 255],
    }
    .map(|v| f32::from(v) / 255.0);
    [r, g, b, 1.0]
}

/// The words lit besides the player's name, as they were typed: with commas between.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Words {
    n: u8,
    b: [u8; WORDS_MOST],
}

pub const WORDS_MOST: usize = 120;

impl Default for Words {
    fn default() -> Self {
        Words { n: 0, b: [0; WORDS_MOST] }
    }
}

impl std::fmt::Debug for Words {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.text())
    }
}

impl Words {
    pub fn of(s: &str) -> Self {
        let mut w = Words::default();
        for c in s.trim().chars().filter(|c| !c.is_control()) {
            let (n, len) = (usize::from(w.n), c.len_utf8());
            if n + len > WORDS_MOST {
                break;
            }
            c.encode_utf8(&mut w.b[n..n + len]);
            w.n += len as u8;
        }
        w
    }

    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.b[..usize::from(self.n)]).unwrap_or("")
    }

    fn list(&self) -> impl Iterator<Item = &str> {
        self.text().split(',').map(str::trim).filter(|w| !w.is_empty())
    }
}

/// What lights a line now.
#[derive(Default)]
struct Watch {
    me: String,
    named: bool,
    words: Words,
    /// each in lower case
    list: Vec<String>,
    /// counted up as any of it changes
    n: u32,
}

thread_local! {
    static WATCH: RefCell<Watch> = RefCell::default();
    #[cfg(test)]
    pub static CLOCK: std::cell::Cell<Option<u16>> = const { std::cell::Cell::new(None) };
}

/// The player's name, whether a line with it is lit, and the words that light one too.
pub fn watch(me: &str, named: bool, words: Words) {
    WATCH.with_borrow_mut(|w| {
        if w.me == me && w.named == named && w.words == words {
            return;
        }
        (w.me, w.named, w.words) = (me.to_string(), named, words);
        w.list = words.list().chain((named && !me.is_empty()).then_some(me)).map(str::to_lowercase).collect();
        w.n = w.n.wrapping_add(1).max(1);
    });
}

/// `what` is in `s` as words of its own, both in lower case.
fn holds(s: &str, what: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    s.match_indices(what).any(|(i, w)| edge(s[..i].chars().next_back()) && edge(s[i + w.len()..].chars().next()))
}

/// Someone else says a word that is watched for in `text`, their name at `name`.
pub(super) fn lit(text: &[u16], name: Option<(u16, u16)>) -> bool {
    let Some((a, n)) = name else { return false };
    WATCH.with_borrow(|w| {
        if w.list.is_empty() {
            return false;
        }
        let who = String::from_utf16_lossy(text.get(usize::from(a)..usize::from(a) + usize::from(n)).unwrap_or_default());
        if who.eq_ignore_ascii_case(&w.me) {
            return false;
        }
        let said = String::from_utf16_lossy(&text[look::lead(text, (a, n)).min(text.len())..]).to_lowercase();
        w.list.iter().any(|l| holds(&said, l))
    })
}

/// No time is known of it.
pub(super) const NEVER: u16 = u16::MAX;

/// The minute of the day where the player is.
pub(super) fn clock() -> u16 {
    #[cfg(test)]
    if let Some(m) = CLOCK.get() {
        return m;
    }
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(t: *mut [u16; 8]);
        }
        let mut t = [0u16; 8];
        // SAFETY: a SYSTEMTIME is eight u16s: the hour is the fifth, the minute the sixth
        unsafe { GetLocalTime(&mut t) };
        t[4] % 24 * 60 + t[5] % 60
    }
    #[cfg(not(windows))]
    {
        let t = crate::alarm::local_time();
        (t.3.rem_euclid(24) * 60 + t.4.rem_euclid(60)) as u16
    }
}

/// What a row keeps of its message (`ChatLine::mark`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    /// the same for all of a message's rows, one more for the next
    pub(super) msg: u32,
    /// the minute of the day it came in
    pub(super) clock: u16,
    pub(super) lit: bool,
}

/// What a ring keeps (`ChatText::kept`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Kept {
    /// the message being wrapped
    pub mark: Mark,
    /// the text sizes it is wrapped at, and what its words are of the box's own
    pub key: u32,
    pub k: f32,
    /// the watch (`Watch::n`) its lines are lit by
    watch: u32,
}

impl Default for Kept {
    fn default() -> Self {
        Kept { mark: Mark::default(), key: 0, k: 1.0, watch: 0 }
    }
}

/// What a chat window keeps (`WndChat::dress`).
#[derive(Debug)]
pub struct Dress {
    pub(super) style: ChatStyle,
    /// its words' size against the box's own
    k: f32,
    /// a row's height, and the room between messages
    step: i32,
    gap: i32,
    /// some tab has a look of its own: a tab not shown is laid out as it is shown
    pub apart: bool,
    /// High Contrast: the colours as they are
    pub(super) plain: bool,
    /// Chat Options is up for this window
    pub open: bool,
    cog: Option<[i32; 4]>,
    /// what is said over the header now: its left and right sides
    pub(super) tip: std::cell::Cell<Option<[f32; 2]>>,
}

impl Default for Dress {
    fn default() -> Self {
        Dress { style: ChatStyle::default(), k: 1.0, step: 0, gap: 0, apart: false, plain: false, open: false, cog: None, tip: Default::default() }
    }
}

/// The stamps' words against the rows'.
const STAMP: f32 = 0.80;
/// What the rows have back where there is no bar at their left.
const NO_STRIP: i32 = 5;

impl ChatText {
    /// Its lines lit by what is watched for now.
    fn relight(&mut self) {
        let n = WATCH.with_borrow(|w| w.n);
        if self.kept.watch == n {
            return;
        }
        self.kept.watch = n;
        let is: Vec<(u64, bool)> = self.messages.iter().map(|m| (m.end_seq, lit(&m.text, m.name))).collect();
        let (mut k, mut i) = (0, self.first());
        while i != self.end() {
            let l = &mut self.lines[i];
            while is.get(k).is_some_and(|m| m.0 <= l.seq) {
                k += 1;
            }
            l.mark.lit = is.get(k).is_some_and(|m| m.1);
            i = Self::next(i);
        }
    }
}

impl WndChat {
    /// This window as `style` has it, `size` large at Chat Text Size `shared` (`key`: it,
    /// and which interface's), `measure` its words' width there.
    pub fn wear(&mut self, style: ChatStyle, shared: u8, key: u8, size: ChatSize, measure: &dyn Fn(&[u16]) -> i32) {
        let style = if self.modern { style } else { ChatStyle::default() };
        let own = if style.text == 0 { shared } else { style.text };
        let k = f32::from(own) / f32::from(shared.max(1));
        let mut size = size;
        if self.modern {
            let stamp = match style.stamps {
                Stamps::Off => 0,
                s => (TextScale::width_at(measure(&crate::ui::wide(&s.say(12 * 60 + 55))), k) as f32 * STAMP).ceil() as i32 + 6,
            };
            size.lead = stamp - if style.bar() || crate::skin::stone::on() { 0 } else { NO_STRIP };
        }
        let width = size.wrap_width();
        let key = u32::from(key) << 8 | u32::from(own);
        let mut again = self.size != size;
        self.size = size;
        (self.dress.style, self.dress.k) = (style, k);
        let apart = self.dress.apart;
        for (n, ring) in std::iter::once(&mut self.text).chain(self.tabs.parked.iter_mut().flatten()).enumerate() {
            ring.relight();
            if (ring.kept.key == key && ring.width == width - 30) || (n > 0 && apart) {
                continue;
            }
            (ring.kept.key, ring.kept.k) = (key, k);
            ring.rewrap(width, &|s: &[u16]| measure(s));
            again |= n == 0;
        }
        if again {
            self.sel = None;
            self.drag = None;
            self.told = None;
            self.set_scroll(self.scroll);
        }
    }

    /// A row's height and the room between messages at the size the box is drawn at.
    pub(super) fn set_steps(&mut self, vui: &Vui, ui: &mut dyn crate::ui::Layout) {
        self.dress.cog = None;
        self.dress.tip.set(None);
        if !self.modern {
            return;
        }
        let h = vui.font_height(&TextScale::new(ui, self.dress.k));
        let s = self.dress.style;
        let of = |parts: &[f32], n: u8| (h as f32 * parts.get(usize::from(n)).copied().unwrap_or(0.0)).round() as i32;
        self.dress.step = (h - 4 + of(&SPACING, s.line)).max(6);
        self.dress.gap = of(&GAP, s.gap);
        if self.scroll == 1 {
            self.top = self.top_of(self.bottom);
        }
    }

    /// The room row `i` has over its words and under them, half of what is between two
    /// messages each. `lowest`: the last one shown, with nothing under it.
    fn room_of(&self, i: usize, lowest: bool) -> [i32; 2] {
        let msg = |i: usize| self.text.lines[i].mark.msg;
        let gap = self.dress.gap;
        let next = ChatText::next(i);
        let first = i == self.text.first() || msg(ChatText::prev(i)) != msg(i);
        let last = next == self.text.end() || msg(next) != msg(i);
        [if first { gap / 2 } else { 0 }, if last && !lowest { gap - gap / 2 } else { 0 }]
    }

    /// The first line of a view that ends before line `bottom`.
    pub(super) fn top_of(&self, bottom: usize) -> usize {
        let first = self.text.first();
        let mut i = bottom;
        if !self.modern {
            for _ in 0..self.size.rows {
                if i == first {
                    break;
                }
                i = ChatText::prev(i);
            }
            return i;
        }
        let mut left = self.size.rows * self.row_height;
        while i != first {
            let k = ChatText::prev(i);
            let [over, under] = self.room_of(k, i == bottom);
            left -= under + self.dress.step;
            if left < 0 && i != bottom {
                break;
            }
            left -= over;
            i = k;
        }
        i
    }

    /// There is more than the box shows.
    pub(super) fn overflows(&self) -> bool {
        if self.modern { self.top_of(self.text.end()) != self.text.first() } else { self.text.count() > self.size.rows as usize }
    }

    /// How many lines the box has now, for a page's step.
    pub(super) fn page(&self) -> i32 {
        if !self.modern {
            return self.size.rows;
        }
        let bottom = if self.scroll == 1 { self.bottom } else { self.text.end() };
        (self.text.index(bottom) as i32 - self.text.index(self.top_of(bottom)) as i32).max(1)
    }

    /// The oldest line a view can start with, counted from the first: how far the bar goes.
    pub(super) fn span(&self) -> usize {
        if self.modern { self.text.index(self.top_of(self.text.end())) } else { self.text.count().saturating_sub(self.size.rows as usize) }
    }

    /// The rows of the box's own height the fresh lines need.
    pub(super) fn fresh_rows(&self) -> i32 {
        let (mut i, mut tall, mut lowest) = (self.text.end(), 0, true);
        while i != self.text.first() {
            i = ChatText::prev(i);
            if self.text.lines[i].kind == 1 || self.scroll == 1 {
                let [over, under] = self.room_of(i, std::mem::take(&mut lowest));
                tall += over + self.dress.step + under;
            }
        }
        let row = self.row_height.max(1);
        ((tall + row - 1) / row).min(self.size.rows)
    }

    /// The lines that end before line `end`, the newest at the foot.
    pub(super) fn draw_rows(&mut self, vui: &Vui, ui: &mut dyn crate::ui::Layout, end: usize) {
        let vision = crate::accessibility::current();
        let inks = crate::settings::client().chat_inks;
        let tags = vision.cue(crate::accessibility::Cue::Chat);
        let (style, k, step) = (self.dress.style, self.dress.k, self.dress.step);
        self.dress.plain = vision.contrast;
        let roof = self.window.row_center(vui, ui, 0)[1] - self.row_height / 2;
        let mut foot = roof + self.lines * self.row_height;
        let x0 = self.window.top_left()[0];
        let [left, right] = [x0 + 11, x0 + self.window.size[0] - 11];
        let mut small = TextScale::new(ui, k);
        let ui: &mut dyn crate::ui::Layout = &mut small;
        let stop = ChatText::prev(self.text.first());
        let (mut i, mut lowest) = (ChatText::prev(end), true);
        while i != stop {
            let Some(l) = self.text.line(i).filter(|l| l.drawn() && (self.scroll == 1 || l.kind == 1 || self.fixed())) else {
                i = ChatText::prev(i);
                continue;
            };
            let [over, under] = self.room_of(i, std::mem::take(&mut lowest));
            let bottom = foot - under;
            let top = bottom - step;
            if top < roof {
                break;
            }
            foot = top - over;
            let first = i == self.text.first() || self.text.lines[ChatText::prev(i)].mark.msg != l.mark.msg;
            let kind = l.channel.unwrap_or(Kind::System);
            let color = ink(inks[kind.index()]).or_else(|| vision.color(crate::accessibility::channel(kind))).unwrap_or(l.color);
            let (text, seq, name, mark) = (l.text.clone(), l.seq, l.name, l.mark);
            let links = if self.show_links { l.links.clone() } else { Vec::new() };
            // a message's rows and the room round them are one ground
            let (y0, y1) = ((top - over).max(roof - 2), bottom + under);
            let ground = [[left, y0], [right, y0], [right, y1], [left, y1]];
            if vision.contrast {
                ui.fill_blended([0.0, 0.0, 0.0, 1.0], ground);
            } else if style.stripes && mark.msg % 2 == 1 {
                ui.fill_blended([1.0, 0.97, 0.90, 0.055], ground);
            }
            if mark.lit {
                ui.fill_blended([1.0, 0.72, 0.20, 0.22], ground);
                ui.fill_blended([1.0, 0.80, 0.36, 0.95], [[left, y0], [left + 2, y0], [left + 2, y1], [left, y1]]);
            }
            if tags {
                // one glyph in the margin, never a part of what is copied
                let at = self.window.size[0] - 40;
                let dy = (top + bottom) / 2 - self.window.row_center(vui, ui, 0)[1];
                self.window.center[1] += dy;
                self.window.text_box(vui, ui, &[kind.marker()], at, 0, 17, 1, [1.0; 4], 8 | 2);
                self.window.center[1] -= dy;
            }
            if first && style.stamps != Stamps::Off && mark.clock != NEVER {
                let s = crate::ui::wide(&style.stamps.say(mark.clock));
                let w = ui.string_width(&s) as f32 * STAMP;
                let y = (top + bottom) as f32 / 2.0 - ui.point_size() as f32 * STAMP / 2.0 + 0.4;
                let c = if vision.contrast { [1.0; 4] } else { [0.62, 0.61, 0.58, 1.0] };
                ui.draw_string_scaled([(x0 + self.inset()) as f32 - 5.0 - w, y], c, &s, STAMP);
            }
            self.draw_modern_row(vui, ui, &text, &links, name, color, [top, bottom]);
            if self.click_names
                && let Some((a, n)) = name
            {
                self.note_name(vui, ui, &text, a as usize, n as usize, [top, bottom]);
            }
            self.shown.push(Shown { seq, top: y0.max(roof), bottom: y1 });
            i = ChatText::prev(i);
        }
    }

    /// The header's cog over `r` (its corners): on a stone of its own, so that it is seen
    /// to be something to press.
    pub(super) fn draw_cog(&mut self, ui: &mut dyn crate::ui::Layout, r: [f32; 4], lit: bool) {
        use crate::skin::stone::{self, Slab};
        let at = [r[0], r[1], r[2] - r[0], r[3] - r[1]];
        let is = self.dress.open;
        if stone::on() {
            let t = match (lit, is) {
                (true, _) => [1.46, 1.08, 0.58, 1.0],
                (_, true) => [1.32, 0.97, 0.52, 1.0],
                _ => [1.10, 0.81, 0.43, 1.0],
            };
            ui.shape(Shape::Block(Slab::Light), at, 0.0, t);
        } else {
            ui.shape(Shape::Round, at, 3.0, if lit { [0.42, 0.34, 0.17, 1.0] } else { [0.30, 0.24, 0.12, 1.0] });
            ui.shape(Shape::Ring, at, 3.0, [0.98, 0.80, 0.42, if lit || is { 0.95 } else { 0.62 }]);
        }
        let c = [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
        cog(ui, [c[0] + 0.5, c[1] + 0.7], 5.0, [0.0, 0.0, 0.0, 0.62], None);
        let hole = if stone::on() { [0.17, 0.115, 0.05, 1.0] } else { [0.17, 0.135, 0.065, 1.0] };
        cog(ui, c, 5.0, if lit || is { [1.0, 0.98, 0.88, 1.0] } else { [1.0, 0.90, 0.66, 1.0] }, Some(hole));
        self.dress.cog = Some(r.map(|v| v.round() as i32));
    }

    /// Tab `t`'s name, where there is one.
    pub fn tab_name(&self, t: usize) -> Option<String> {
        (t <= PANES && self.tabs.exists(t)).then(|| self.tabs.name(t))
    }

    /// Whether point `p` (as `contains` takes one) is on the cog.
    pub fn cog_at(&self, p: [f32; 2]) -> bool {
        self.dress.cog.is_some_and(|r| p[0] >= r[0] as f32 && p[0] < r[2] as f32 && p[1] >= r[1] as f32 && p[1] < r[3] as f32)
    }

    /// The middle of the cog as drawn.
    #[cfg(test)]
    pub fn testing_cog(&self) -> Option<[f32; 2]> {
        self.dress.cog.map(|r| [(r[0] + r[2]) as f32 / 2.0, (r[1] + r[3]) as f32 / 2.0])
    }

    /// The rows drawn, the top one first: a line's words, its top and bottom, and whether
    /// it is lit.
    #[cfg(test)]
    pub fn testing_drawn(&self) -> Vec<(String, [i32; 2], bool)> {
        self.shown.iter().rev().filter_map(|r| {
            let l = self.text.lines.iter().find(|l| l.seq == r.seq && l.drawn())?;
            Some((plain(&l.text), [r.top, r.bottom], l.mark.lit))
        }).collect()
    }
}

/// A cog about `c`, `r` to its teeth's ends, its middle bored through to `hole`.
pub fn cog(ui: &mut dyn crate::ui::Layout, c: [f32; 2], r: f32, ink: [f32; 4], hole: Option<[f32; 4]>) {
    let disc = |ui: &mut dyn crate::ui::Layout, r: f32, ink: [f32; 4]| ui.shape(Shape::Round, [c[0] - r, c[1] - r, 2.0 * r, 2.0 * r], r, ink);
    const TEETH: usize = 8;
    for n in 0..TEETH / 2 {
        // one bar across is two teeth
        let (s, k) = ((n as f32 / TEETH as f32) * std::f32::consts::TAU).sin_cos();
        let at = |along: f32, side: f32| [c[0] + k * along - s * side, c[1] + s * along + k * side];
        let (base, end) = (r * 0.235, r * 0.165);
        for d in [1.0, -1.0] {
            ui.solid(3, ink, [at(0.0, -base), at(d * r, -end), at(d * r, end), at(0.0, base)]);
        }
    }
    disc(ui, r * 0.74, ink);
    if let Some(h) = hole {
        disc(ui, r * 0.32, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &[u16]) -> i32 {
        s.len() as i32 * 8
    }

    fn boxed(style: ChatStyle) -> WndChat {
        let mut c = WndChat::new();
        c.modern = true;
        c.row_height = 14;
        c.set_channels(true, true);
        wear(&mut c, style);
        c
    }

    fn wear(c: &mut WndChat, style: ChatStyle) {
        c.wear(style, 21, 21, ChatSize::ORIGINAL.tight(), &w);
        // (as `set_steps` has them at the usual size)
        c.dress.step = 14 + (18.0 * SPACING[usize::from(style.line)]).round() as i32;
        c.dress.gap = (18.0 * GAP[usize::from(style.gap)]).round() as i32;
    }

    fn say(c: &mut WndChat, s: &str) {
        let name = speaker(s, [1.0; 4]);
        c.add_line_named(s, [1.0; 4], 0, w, &[], name);
    }

    #[test]
    fn a_look_is_kept_as_it_is() {
        for gap in 0..4 {
            for (stamps, names) in [(Stamps::Off, Names::Line), (Stamps::Short, Names::Bold), (Stamps::Full, Names::Colored)] {
                let s = ChatStyle { gap, line: gap % 3, stamps, names, strip: [None, Some(true), Some(false), None][gap as usize], stripes: gap > 1, text: if gap == 3 { 0 } else { 26 } };
                assert_eq!(ChatStyle::from_text(&s.text()), Some(s));
            }
        }
        for bad in ["", "1", "4,1,0,0,1,0,0", "0,3,0,0,1,0,0", "0,1,3,0,1,0,0", "0,1,0,0,3,0,0", "0,1,0,0,1,0,9", "0,1,0,0,1,0,0,0", "a,1,0,0,1,0,0"] {
            assert_eq!(ChatStyle::from_text(bad), None, "{bad}");
        }
        assert_eq!([0, 5, 12 * 60, 13 * 60 + 7, 23 * 60 + 59].map(|m| Stamps::Full.say(m)), ["12:00 AM", "12:05 AM", "12:00 PM", "1:07 PM", "11:59 PM"]);
        assert_eq!((Stamps::Short.say(15 * 60 + 35), clock() < 24 * 60), ("3:35".to_string(), true));
    }

    /// The words watched for are found as words, in what someone else says alone.
    #[test]
    fn a_line_with_the_players_name_is_lit() {
        watch("Tarin", true, Words::of(" LFG cleric,, dragon "));
        let is = |s: &str| lit(&crate::ui::wide(s), speaker(s, [1.0; 4]));
        assert!(is("Ann shouts: hey tarin, over here") && is("Ann: Tarin") && is("Ann tells you, 'thanks Tarin'") && is("Ann shouts: lfg CLERIC 35") && is("Ann tells the guild: a dragon!"));
        assert!(!is("Ann: Tarinda is here") && !is("Tarin shouts: I am Tarin") && !is("Ann: lfg a cleric") && !is("Ann: dragons") && !is("You hit Tarin for 5 damage."));
        assert!(!is("Dragon shouts: hi"), "who says it is not what is said");
        // turned off, and on again: the lines there are go with it
        let mut c = boxed(ChatStyle::default());
        say(&mut c, "Ann: a line long enough to be on two rows of the box, and at its end there is a dragon in it, I say");
        say(&mut c, "Ann: hi Tarin");
        say(&mut c, "Ann: hi");
        let of = |c: &WndChat| (0..c.text.count()).map(|i| c.text.lines[i].mark.lit).collect::<Vec<_>>();
        let n = c.text.count() - 2;
        assert!(n >= 2 && of(&c) == [vec![true; n], vec![true, false]].concat(), "all of a message's rows");
        watch("Tarin", false, Words::of("dragon"));
        wear(&mut c, ChatStyle::default());
        assert_eq!(of(&c), [vec![true; n], vec![false, false]].concat());
        watch("Tarin", false, Words::default());
        wear(&mut c, ChatStyle::default());
        assert!(!of(&c).contains(&true));
        // no more than there is room for, and whole letters
        assert_eq!(Words::of(&"\u{e9}".repeat(200)).text().chars().count(), WORDS_MOST / 2);
        watch("", false, Words::default());
    }

    /// Room between messages is room for fewer of them, never a line lost: the oldest and
    /// the newest are both reached, by the wheel, by pages and by the bar.
    #[test]
    fn every_line_is_reached_whatever_the_room() {
        for gap in 0..4 {
            for line in 0..3 {
                let mut c = boxed(ChatStyle { gap, line, ..Default::default() });
                for n in 0..40 {
                    say(&mut c, &format!("Ann: message {n}{}", if n % 3 == 0 { " that is long enough to go on over more than one row of the box it is in" } else { "" }));
                }
                assert!(c.overflows());
                let shown = c.page();
                assert!(shown >= 2 && (gap > 0 || line != 1 || shown == c.size.rows), "{gap} {line}: {shown}");
                let tall = |c: &WndChat| {
                    let (mut i, mut t) = (c.bottom, 0);
                    while i != c.top {
                        let k = ChatText::prev(i);
                        let [o, u] = c.room_of(k, i == c.bottom);
                        t += u + c.dress.step + if k == c.top { 0 } else { o };
                        i = k;
                    }
                    t
                };
                c.set_scroll(1);
                let mut seen = 0;
                while c.top != c.text.first() {
                    assert!(tall(&c) <= c.size.rows * c.row_height, "never past the box");
                    c.scroll_up();
                    seen += 1;
                    assert!(seen < 200);
                }
                c.scroll_up();
                assert_eq!(c.top, c.text.first());
                for _ in 0..200 {
                    c.scroll_down();
                }
                assert_eq!(c.bottom, c.text.end());
                // a page leaves none out
                let mut under = c.top;
                while c.top != c.text.first() {
                    c.page_history(true);
                    assert!(c.text.index(c.bottom) >= c.text.index(under), "{gap} {line}");
                    under = c.top;
                }
                assert!(c.span() > 0 && c.span() == c.text.index(c.top_of(c.text.end())));
            }
        }
    }

    /// Stamps take their room off what a row holds, and a tab laid out its own way is
    /// wrapped as it is shown: the words are the same ones.
    #[test]
    fn a_tab_of_its_own_look_keeps_its_words() {
        let long = "Ann: message that is long enough to go on over more than one row of the box it is in, and over the next";
        let mut c = boxed(ChatStyle::default());
        say(&mut c, long);
        let rows = c.text.count();
        let said = |c: &WndChat| (0..c.text.count()).map(|i| plain(&c.text.lines[i].text).trim().to_string()).collect::<Vec<_>>().join(" ");
        wear(&mut c, ChatStyle { stamps: Stamps::Full, text: 32, ..Default::default() });
        assert!(c.size.lead > 30 && c.text.count() > rows && said(&c) == long);
        wear(&mut c, ChatStyle { strip: Some(false), ..Default::default() });
        assert_eq!((c.size.lead, said(&c).as_str()), (if crate::skin::stone::on() { 0 } else { -NO_STRIP }, long));
        // Say's own look: Main's lines are as they were till it is shown again
        c.dress.apart = true;
        let say_tab = channel_tab(Kind::Say);
        let before = c.text.count();
        assert!(c.show_tab(say_tab));
        wear(&mut c, ChatStyle { text: 32, ..Default::default() });
        assert!(said(&c) == long && c.text.count() > before && c.tabs.parked[0].as_ref().unwrap().count() == before);
        assert!(c.show_tab(0));
        wear(&mut c, ChatStyle::default());
        assert_eq!(said(&c), long);
        // the controller's box has none of it
        c.modern = false;
        wear(&mut c, ChatStyle { stamps: Stamps::Full, gap: 3, text: 32, ..Default::default() });
        assert!(c.size.lead == 0 && c.dress.k == 1.0);
    }
}

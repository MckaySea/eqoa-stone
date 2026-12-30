//! Quick Actions, the quick chat (`quickchat`) as a pop-up: the emotes, the pet's orders
//! and what is handy at the left, a button each, and at the right every line the menus
//! have, by what it is for, found by its words, with the player's own beside them. A click
//! says one or does it; one dragged to the bars is a macro gem there; a right click edits
//! it. Set Up Wheel has the clicks put things on the wheel (`extras::wheel`) instead.
//!
//! The menus' lines are the server's to keep and are edited as the menus' own editor edits
//! them. The player's own (Mine) are the character's, kept on this computer (`FILE`).

use super::pane::{BRONZE, FOOT_BUTTON, LINE, Pane, TAB};
use super::Act;
use crate::extras::field::Field;
use crate::extras::petbar::{ORDERS, STANCES};
use crate::extras::strokes::{self, Icon};
use crate::extras::wheel::Wheel;
use crate::macrogems::Gem;
use crate::skin::paint::{DIM, GOLD, WHITE};
use std::collections::BTreeMap;
use vi::textset::TextSets;
use vi::ui::wide;

pub const FILE: &str = "quicklines.opt";
/// The most lines of the player's own.
const MOST: i64 = 60;
/// As many letters as a name and a line of the menus' may have.
const NAME: usize = 24;
const TEXT: usize = 127;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// one of `Quick::acts`
    Use(usize),
    /// where what is said goes: the next
    Channel,
    Setup,
    New,
    /// the editor's: its two lines, a code put in, its buttons
    Name,
    Text,
    Put(usize),
    Save,
    Cancel,
    Delete,
    Bar,
}

/// Where a line is kept: a set of the menus' and which of its four, or the player's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Menu(u8, usize),
    Mine(i64),
}

/// Something that can be done.
#[derive(Clone, Debug, PartialEq)]
pub struct One {
    pub name: String,
    pub line: Vec<u16>,
    /// none: a button's
    pub at: Option<Place>,
}

impl One {
    fn button(name: &str, command: i32) -> One {
        One { name: name.to_string(), line: wide(&format!("|{command}")), at: None }
    }

    pub fn gem(&self) -> Gem {
        Gem { name: wide(&self.name), line: self.line.clone() }
    }

    /// A line of the player's to change: not a command, nor a macro, which has an editor of
    /// its own.
    pub fn text(&self) -> bool {
        self.at.is_some() && self.line.first() != Some(&(b'|' as u16)) && !crate::macrolines::is_macro(&self.line)
    }
}

const EMOTES: [(&str, Icon, i32); 4] = [("Wave", strokes::WAVE, 0), ("Bow", strokes::BOW, 1), ("Point", strokes::POINT, 2), ("Cheer", strokes::CHEER, 3)];
const HANDY: [(&str, i32); 4] = [("Follow Target", 31), ("Assist Target", 22), ("Assist Leader", 21), ("Roll 0 to 100", 23)];
const DISMISS: i32 = 28;

/// What command `n` does, where a list has it: none for one with a button here, and for the
/// chat's modes, which the channel's button turns.
fn told(n: i32) -> Option<&'static str> {
    Some(match n {
        4 => "Invites your target to your group",
        5 => "Takes your target out of the group",
        6 => "Leaves your group",
        7 => "Ignores your target",
        8 => "Stops ignoring your target",
        9 => "Shows whom you ignore",
        10 => "Hides what others shout",
        11 => "Shows shouts again",
        12 => "Hides guild chat",
        13 => "Shows guild chat again",
        18 => "Answers your last tell",
        19 => "Sends someone a tell",
        20 => "Opens your settings",
        32 | 33 => "Sets an alarm",
        34 => "Talks in LFG",
        _ => return None,
    })
}

fn number(line: &[u16]) -> Option<i32> {
    line.first().filter(|&&c| c == b'|' as u16)?;
    String::from_utf16_lossy(&line[1..]).trim().parse().ok()
}

/// Where a line goes that is in none of `KNOWN`.
const MORE: usize = 4;
/// The menus as eqoa-server gives them to a character: what each set of theirs is for, in
/// the order they are listed.
const USUAL: [&str; 5] = ["Fighting", "Group", "Hello", "Ask", "More"];
const ROOT: [&str; 4] = ["Responses", "Options", "Group", "Communicate"];
const KNOWN: [(u8, usize); 15] = [(10, 0), (58, 0), (42, 0), (51, 0), (26, 1), (91, 1), (219, 1), (38, 1), (14, 2), (1, 2), (50, 2), (243, 2), (179, 2), (46, 3), (30, 3)];

/// Everything the menus have to say, and the player's own: a tab each, with its name.
/// Menus the player has made over are by their own first four names.
pub fn tabs(sets: &TextSets, name: &dyn Fn(&[u16], &[u16]) -> String, mine: &BTreeMap<i64, Gem>) -> Vec<(String, Vec<One>)> {
    let label = |id: i32, k: usize| sets.set(id).and_then(|s| s.pairs[k].label.as_deref()).map(|l| name(l, &[])).unwrap_or_default();
    let usual = (0..4).all(|k| label(0, k).trim() == ROOT[k]);
    let lines = |id: u8| -> Vec<One> {
        let Some(s) = sets.set(id as i32) else { return Vec::new() };
        (0..4)
            .filter_map(|k| {
                let line = s.pairs[k].text.clone().filter(|t| !t.is_empty())?;
                if number(&line).is_some_and(|n| told(n).is_none()) {
                    return None;
                }
                Some(One { name: name(s.pairs[k].label.as_deref().unwrap_or(&[]), &line).trim().to_string(), line, at: Some(Place::Menu(id, k)) })
            })
            .collect()
    };
    let mut out: Vec<(String, Vec<One>)> = Vec::new();
    if usual {
        out.extend(USUAL.map(|t| (t.to_string(), Vec::new())));
        let rest = (0..=255u8).filter(|i| !KNOWN.iter().any(|k| k.0 == *i)).map(|id| (id, MORE));
        for (id, t) in KNOWN.into_iter().chain(rest) {
            for one in lines(id) {
                let command = number(&one.line);
                // whom one hears is no fight's, and a command is there once, by its fuller name
                let t = if matches!(command, Some(7..=13)) { MORE } else { t };
                match out[t].1.iter_mut().find(|o| command.is_some() && o.line == one.line) {
                    Some(o) if o.name.len() < one.name.len() => *o = one,
                    Some(_) => {}
                    None => out[t].1.push(one),
                }
            }
        }
    } else {
        out.push(("Main".to_string(), lines(0)));
        for k in 0..4 {
            // a branch and all under it, the nearer first
            let mut all = Vec::new();
            let mut due: Vec<u8> = sets.child(0, k as i32).into_iter().collect();
            while !due.is_empty() {
                let id = due.remove(0);
                all.extend(lines(id));
                due.extend((0..4).filter_map(|j| sets.child(id, j)));
            }
            out.push((label(0, k).trim().to_string(), all));
        }
        out.iter_mut().filter(|t| t.0.is_empty()).for_each(|t| t.0 = "More".to_string());
    }
    out.retain(|t| !t.1.is_empty());
    out.push(("Mine".to_string(), mine.iter().map(|(&n, g)| One { name: g.title(), line: g.line.clone(), at: Some(Place::Mine(n)) }).collect()));
    out
}

/// The codes a line may hold, as they are shown while it is edited and named on their
/// buttons.
const CODES: [(&str, &str, char); 4] = [("Target", "[target]", '4'), ("My Name", "[name]", '1'), ("My Level", "[level]", '2'), ("My Class", "[class]", '3')];

/// A line as it is edited: `%4` is [target].
pub fn shown(line: &[u16]) -> String {
    let s = String::from_utf16_lossy(line);
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        let next = it.peek().copied();
        match (c, next) {
            ('%', Some('%')) => {
                it.next();
                out.push('%');
            }
            ('%', Some(n)) if CODES.iter().any(|k| k.2 == n) => {
                it.next();
                out.push_str(CODES.iter().find(|k| k.2 == n).map_or("", |k| k.1));
            }
            _ => out.push(c),
        }
    }
    out
}

/// ... and back, as it is kept. A letter straight after a code would be read as part of it
/// (`vi::ui::expand`), so it stands off.
pub fn kept(s: &str) -> Vec<u16> {
    let mut out = String::new();
    let mut rest = s.trim().trim_start_matches('|');
    let mut after = false;
    while let Some(c) = rest.chars().next() {
        if let Some(k) = CODES.iter().find(|k| rest.get(..k.1.len()).is_some_and(|r| r.eq_ignore_ascii_case(k.1))) {
            if after {
                out.push(' ');
            }
            out.push('%');
            out.push(k.2);
            rest = &rest[k.1.len()..];
            after = true;
            continue;
        }
        if after && (c.is_alphanumeric() || matches!(c, '&' | '*' | '(' | '%')) {
            out.push(' ');
        }
        after = false;
        out.push(c);
        if c == '%' {
            out.push('%');
        }
        rest = &rest[c.len_utf8()..];
    }
    wide(&out)
}

/// A line being changed, or made.
#[derive(Clone, Debug, Default)]
pub struct Edit {
    /// none: a new one
    pub at: Option<Place>,
    pub was: Option<One>,
    pub name: Field,
    pub text: Field,
    /// its second line has the keyboard
    pub second: bool,
}

impl Edit {
    pub fn of(one: Option<One>) -> Edit {
        let field = |t: String, most| Field { text: t, most, ..Default::default() };
        let (name, text) = one.as_ref().map_or_else(Default::default, |o| (o.name.clone(), shown(&o.line)));
        Edit { at: one.as_ref().and_then(|o| o.at), name: field(name, NAME), text: field(text, TEXT), was: one, second: false }
    }

    /// What it is now, once it has both and is not too long.
    pub fn made(&self) -> Option<One> {
        let (name, line) = (self.name.text.trim().to_string(), kept(&self.text.text));
        (!name.is_empty() && !line.is_empty() && line.len() <= TEXT).then_some(One { name, line, at: self.at })
    }

    pub fn changed(&self) -> bool {
        self.made().is_some_and(|m| self.was.as_ref().is_none_or(|w| w.name != m.name || w.line != m.line))
    }
}

#[derive(Default)]
pub struct Quick {
    who: Option<(i64, String)>,
    pub mine: BTreeMap<i64, Gem>,
    pub field: Field,
    pub tab: usize,
    pub top: i32,
    pub most: i32,
    /// clicks put things on the wheel
    pub setup: bool,
    /// said at the foot
    pub note: String,
    pub edit: Option<Edit>,
    /// what can be done, as drawn
    pub acts: Vec<One>,
    /// what is being dragged
    pub carried: Option<One>,
}

/// What the window is drawn from.
pub struct Said<'a> {
    pub tabs: &'a [(String, Vec<One>)],
    pub channel: &'a str,
    /// the pet's name and its health of a hundred
    pub pet: Option<(String, i32)>,
    pub stance: Option<usize>,
    pub wheel: &'a Wheel,
    /// a line as others read it
    pub read: &'a dyn Fn(&[u16]) -> String,
    pub me: &'a str,
    pub now: i64,
}

const LEFT: f32 = 146.0;
const GAP: f32 = 10.0;
const ROW: f32 = 16.5;
const BUTTON: f32 = 16.0;
const STEP: f32 = 17.4;
/// A dismissal's red.
const RED: [f32; 4] = [1.0, 0.56, 0.48, 1.0];

impl Quick {
    /// The character played: its own lines read when it is another.
    pub fn character(&mut self, server_id: i64, name: &str) {
        if self.who.as_ref().is_some_and(|(i, n)| *i == server_id && n == name) {
            return;
        }
        let mine = crate::macrogems::kept_of(&crate::extras::wheel::read(FILE), server_id, name);
        *self = Quick { who: Some((server_id, name.to_string())), mine, ..Default::default() };
    }

    /// A line of the player's own kept: where it was, or in a place of its own. False with
    /// no room for another.
    pub fn keep(&mut self, at: Option<i64>, g: Gem) -> bool {
        let Some(n) = at.or_else(|| {
            // after the last, while there are places after it
            let next = self.mine.keys().next_back().map_or(0, |n| n + 1);
            (next < MOST).then_some(next).or_else(|| (0..MOST).find(|n| !self.mine.contains_key(n)))
        }) else {
            return false;
        };
        self.mine.insert(n, g);
        crate::extras::wheel::write(FILE, &self.who, &self.mine);
        true
    }

    pub fn forget(&mut self, n: i64) {
        self.mine.remove(&n);
        crate::extras::wheel::write(FILE, &self.who, &self.mine);
    }

    pub fn go(&mut self, tab: usize) {
        (self.tab, self.top) = (tab, 0);
        self.field = Field { most: self.field.most, ..Default::default() };
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    /// Put away: nothing is being edited or set up when it comes again.
    pub fn rest(&mut self) {
        (self.edit, self.setup, self.carried) = (None, false, None);
        self.note.clear();
        self.field.active = false;
    }

    /// The line that has the keyboard, or would.
    pub fn line(&mut self) -> &mut Field {
        match self.edit.as_mut() {
            Some(e) if e.second => &mut e.text,
            Some(e) => &mut e.name,
            None => &mut self.field,
        }
    }

    pub fn typing(&self) -> bool {
        self.edit.as_ref().map_or(self.field.active, |e| e.name.active || e.text.active)
    }

    /// A code put in at the end of the line being edited.
    pub fn put(&mut self, n: usize) {
        if let (Some(e), Some(k)) = (self.edit.as_mut(), CODES.get(n)) {
            let t = &mut e.text.text;
            let with = if t.is_empty() || t.ends_with(' ') { k.1.to_string() } else { format!(" {}", k.1) };
            if t.chars().count() + with.chars().count() <= TEXT {
                t.push_str(&with);
            }
            self.second(true);
        }
    }

    /// The first or the second of the editor's lines is the one the keyboard is for.
    pub fn second(&mut self, second: bool) {
        if let Some(e) = self.edit.as_mut() {
            (e.name.active, e.text.active, e.second) = (false, false, second);
        }
    }

    /// `one` a button's, its hit noted; gold round it where it is on the wheel and that is
    /// being set up.
    fn act(&mut self, p: &mut Pane, at: [f32; 4], one: One, wheel: &Wheel) {
        if self.setup && wheel.has(&one.line) {
            p.lit(at);
        }
        p.hit(at, Act::Quick(Do::Use(self.acts.len())));
        self.acts.push(one);
    }

    pub fn draw(&mut self, p: &mut Pane, said: &Said) {
        self.acts.clear();
        self.left(p, said);
        let (w, h) = (p.w, p.h);
        p.rect([LEFT + GAP / 2.0 - 0.4, 2.0, 0.7, h - 4.0 - FOOT_BUTTON - 6.0], [0.0, 0.0, 0.0, 0.75]);
        p.rect([LEFT + GAP / 2.0 + 0.3, 2.0, 0.7, h - 4.0 - FOOT_BUTTON - 6.0], [0.80, 0.77, 0.68, 0.16]);
        let mut right = p.part([LEFT + GAP, 0.0, w - LEFT - GAP, h]);
        if self.edit.is_some() { self.editor(&mut right, said) } else { self.right(&mut right, said) }
    }

    fn left(&mut self, p: &mut Pane, said: &Said) {
        p.section(0.0, 0.0, LEFT, "Emotes");
        let bw = (LEFT - 3.0 * 3.0) / 4.0;
        for (n, (name, icon, command)) in EMOTES.into_iter().enumerate() {
            let at = [n as f32 * (bw + 3.0), 15.0, bw, 31.0];
            let on = p.button(at, "", false, Act::Ground);
            picture(p, icon, [at[0], at[1] + 2.4, bw, 16.0], if on { WHITE } else { GOLD });
            p.center(at[0] + bw / 2.0, at[1] + 18.6, 0.50, if on { GOLD } else { WHITE }, name);
            self.act(p, at, One::button(name, command), said.wheel);
        }
        let mut y = 51.0;
        let whose = said.pet.as_ref().map_or_else(|| "No pet out".to_string(), |(name, hp)| format!("{name}, {hp}%"));
        let whose = p.fit(0.48, &whose, LEFT - 34.0);
        p.section(0.0, y, LEFT - p.width(0.48, &whose) - 6.0, "Pet");
        p.right(LEFT - 1.0, y + 0.6, 0.48, DIM, &whose);
        y += 15.0;
        let half = (LEFT - 3.0) / 2.0;
        for (n, o) in ORDERS.iter().enumerate() {
            let at = [(n % 2) as f32 * (half + 3.0), y + (n / 2) as f32 * STEP, half, BUTTON];
            self.order(p, at, o.name, o.command, n >= STANCES && said.stance == Some(n), said);
        }
        y += 3.0 * STEP;
        let at = [0.0, y, LEFT, BUTTON];
        self.order(p, at, "Dismiss Pet", DISMISS, false, said);
        y += STEP + 3.0;
        p.section(0.0, y, LEFT, "Handy");
        y += 15.0;
        for (n, (name, command)) in HANDY.into_iter().enumerate() {
            let at = [(n % 2) as f32 * (half + 3.0), y + (n / 2) as f32 * STEP, half, BUTTON];
            p.button(at, name, false, Act::Ground);
            self.act(p, at, One::button(name, command), said.wheel);
        }
    }

    /// One of the pet's: nothing to press without one, but to put it on the wheel.
    fn order(&mut self, p: &mut Pane, at: [f32; 4], name: &str, command: i32, lit: bool, said: &Said) {
        if said.pet.is_none() && !self.setup {
            return p.idle(at, name);
        }
        if command == DISMISS {
            let on = p.button(at, "", false, Act::Ground);
            p.middle(at, 0.55, if on { WHITE } else { RED }, name);
        } else {
            p.button(at, name, lit, Act::Ground);
        }
        self.act(p, at, One::button(name, command), said.wheel);
    }

    fn right(&mut self, p: &mut Pane, said: &Said) {
        let w = p.w;
        let foot = p.h - FOOT_BUTTON;
        let word = format!("Says in: {}", said.channel);
        let cw = p.width(0.55, &word) + 14.0;
        p.section(0.0, 0.0, w - cw - 6.0, "Say");
        p.button([w - cw, -1.0, cw, 14.5], &word, false, Act::Quick(Do::Channel));
        p.field(&mut self.field, [0.0, 17.0, w, LINE], "Search your lines", said.now);
        self.tab = self.tab.min(said.tabs.len().saturating_sub(1));
        let find = self.field.on();
        let words: Vec<String> = said.tabs.iter().map(|t| t.0.clone()).collect();
        let ty = 17.0 + LINE + 4.0;
        p.part([0.0, ty, w, TAB]).tabs(0.0, w, &words, if find { usize::MAX } else { self.tab });
        let list: Vec<&One> = if find {
            said.tabs.iter().flat_map(|t| &t.1).filter(|o| self.field.keeps(&format!("{} {}", o.name, (said.read)(&o.line)))).collect()
        } else {
            said.tabs.get(self.tab).map_or_else(Vec::new, |t| t.1.iter().collect())
        };
        let well = [0.0, ty + TAB, w, foot - 6.0 - ty - TAB];
        p.well(well);
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / ROW).floor().max(1.0) as i32;
        let n = list.len() as i32;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let side = if self.most > 0 { 7.0 } else { 1.0 };
        let widest = list.iter().map(|o| p.width(0.56, &o.name)).fold(0.0, f32::max);
        let name_w = (widest + 18.0).clamp(52.0, w * 0.42);
        for (r, (i, one)) in list.iter().enumerate().skip(self.top as usize).take(rows as usize).enumerate() {
            let at = [1.5, y0 + r as f32 * ROW, w - 2.0 - side, ROW];
            let up = self.setup && said.wheel.has(&one.line);
            let on = p.row(at, i, up);
            let s = p.fit(0.56, &one.name, name_w - 9.0);
            p.text(7.0, at[1] + 1.8, 0.56, if on || up { GOLD } else { WHITE }, &s);
            let (what, ink) = match number(&one.line).and_then(told) {
                Some(t) => (t.to_string(), [0.62, 0.72, 0.84, 1.0]),
                None if crate::macrolines::is_macro(&one.line) => (format!("Macro: {}", String::from_utf16_lossy(crate::macrolines::body(&one.line)).replace('\n', ", ")), [0.62, 0.72, 0.84, 1.0]),
                None => ((said.read)(&one.line), DIM),
            };
            let s = p.fit(0.52, &what, at[2] - name_w - 5.0);
            p.text(name_w + 2.0, at[1] + 2.3, 0.52, if on { WHITE } else { ink }, &s);
            p.hit(at, Act::Quick(Do::Use(self.acts.len())));
            self.acts.push((*one).clone());
        }
        if list.is_empty() {
            p.empty(well, if find { "Nothing you can say has those words." } else { "Lines you write yourself go here. Press New Line." });
        }
        p.scroll(w - 5.5, y0, room, rows, n, self.top);
        let setup = (if self.setup { "Done" } else { "Set Up Wheel" }.to_string(), self.setup, Some(Act::Quick(Do::Setup)));
        p.buttons(foot, &[], &[setup, ("New Line".to_string(), false, Some(Act::Quick(Do::New)))]);
        let hint = format!("Click to put it on your wheel, or take it off. {} of 8.", said.wheel.count());
        let (s, ink) = match (&self.note[..], self.setup) {
            ("", true) => (&hint[..], GOLD),
            ("", false) => ("Click to use, drag to your bars, right-click to edit.", DIM),
            (s, _) => (s, GOLD),
        };
        // over all the foot's left
        let x = -(LEFT + GAP) + 1.0;
        let s = p.fit(0.52, s, w + LEFT + GAP - 134.0);
        p.text(x, foot + 2.2, 0.52, ink, &s);
    }

    fn editor(&mut self, p: &mut Pane, said: &Said) {
        let Some(e) = self.edit.as_mut() else { return };
        let (w, foot) = (p.w, p.h - FOOT_BUTTON);
        p.section(0.0, 0.0, w, if e.was.is_some() { "Edit Line" } else { "New Line" });
        p.text(1.0, 15.0, 0.50, DIM, "Name");
        let at = [0.0, 26.0, w, LINE];
        p.hollow(at, p.on(at), e.name.active);
        p.typed(&e.name, at, 5.0, "What its button says", said.now);
        p.hit(at, Act::Quick(Do::Name));
        p.text(1.0, 45.0, 0.50, DIM, "What you say");
        let at = [0.0, 56.0, w, 43.0];
        p.hollow(at, p.on(at), e.text.active);
        paper(p, &e.text, at, "Click here and type", said.now);
        p.hit(at, Act::Quick(Do::Text));
        p.text(1.0, 105.4, 0.50, DIM, "Put in");
        let bw = (w - 34.0 - 9.0) / 4.0;
        for (n, k) in CODES.iter().enumerate() {
            p.button([34.0 + n as f32 * (bw + 3.0), 103.5, bw, 14.5], k.0, false, Act::Quick(Do::Put(n)));
        }
        p.text(1.0, 123.0, 0.50, DIM, "Others will read");
        let line = kept(&e.text.text);
        let read = (said.read)(&line);
        let long = line.len() > TEXT || read.encode_utf16().count() > TEXT;
        let at = [0.0, 134.0, w, (foot - 6.0 - 134.0).max(20.0)];
        p.well(at);
        let (s, ink) = match (long, line.is_empty(), line.first() == Some(&(b'/' as u16))) {
            (true, ..) => ("That is too long to say. Make it shorter.".to_string(), RED),
            (_, true, _) => ("Nothing yet.".to_string(), DIM),
            (_, _, true) => ("This is a command, not said to anybody.".to_string(), DIM),
            _ => (format!("{}: {read}", said.me), WHITE),
        };
        let lines = p.wrap(0.55, &s, w - 12.0);
        for (n, l) in lines.iter().take(((at[3] - 5.0) / 12.4).max(1.0) as usize).enumerate() {
            p.text(6.0, at[1] + 2.6 + n as f32 * 12.4, 0.55, ink, l);
        }
        let ready = e.made().is_some() && !long;
        let mut left = Vec::new();
        if e.was.is_some() {
            left.push(("Delete".to_string(), false, Some(Act::Quick(Do::Delete))));
        }
        let save = ready && e.changed();
        p.buttons(foot, &left, &[
            ("Put on Bar".to_string(), false, ready.then_some(Act::Quick(Do::Bar))),
            ("Cancel".to_string(), false, Some(Act::Quick(Do::Cancel))),
            ("Save".to_string(), save, save.then_some(Act::Quick(Do::Save))),
        ]);
    }
}

fn picture(p: &mut Pane, icon: Icon, at: [f32; 4], ink: [f32; 4]) {
    for q in strokes::quads(icon, at, 2.9) {
        p.poly(q, ink);
    }
}

/// What is typed in a box of several lines, the last of them where there is no room for all.
fn paper(p: &mut Pane, f: &Field, at: [f32; 4], hint: &str, now: i64) {
    const TALL: f32 = 12.6;
    if f.text.is_empty() && !f.active {
        return p.text(at[0] + 5.0, at[1] + 2.6, 0.55, BRONZE, hint);
    }
    let lines = p.wrap(0.55, &f.text, at[2] - 12.0);
    let most = ((at[3] - 4.0) / TALL).max(1.0) as usize;
    let lines = &lines[lines.len().saturating_sub(most)..];
    for (n, l) in lines.iter().enumerate() {
        p.text(at[0] + 5.0, at[1] + 2.6 + n as f32 * TALL, 0.55, WHITE, l);
    }
    if f.active && now.rem_euclid(1000) < 560 {
        let last = lines.last().map_or("", |s| s.as_str());
        let x = at[0] + 5.8 + p.width(0.55, last);
        p.rect([x, at[1] + 4.0 + (lines.len().max(1) - 1) as f32 * TALL, 0.9, 9.6], GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vi::textset::Record;

    /// The menus as eqoa-server gives them.
    pub fn servers() -> TextSets {
        let raw: &[(i32, [(&str, &str); 4])] = &[
            (0, [(" ", "Responses"), (" ", "Options"), (" ", "Group"), (" ", "Communicate")]),
            (1, [("Yes", "Yes"), ("No", "No"), ("I don't know", "I don't know"), ("", "More Responses")]),
            (5, [(" ", "Chat Mode"), (" ", "Pet Command"), (" ", "Grouping"), (" ", "Chat Filter")]),
            (6, [("|14", "Normal Say"), ("|17", "Guild Speak"), ("|15", "Group Speak"), ("|16", "Shout")]),
            (9, [(" ", "Attacking"), (" ", "Creation"), (" ", "Readiness"), (" ", "Important!")]),
            (10, [("I am attacking %4", "Pulling"), ("|22", "Assist Target"), ("|21", "Assist Leader"), ("I am attacking %4, please assist me!", "Assist Me")]),
            (13, [(" ", "Player"), ("", "Navigation"), (" ", "Ask Help"), (" ", "Action")]),
            (14, [("Hail %4", "Hail"), ("|19", "Tell"), ("|18", "Reply"), ("Goodbye %4", "Goodbye")]),
            (22, [("|24", "Passive"), (" ", "More Pet Commands"), ("|25", "Defensive"), ("|26", "Aggressive")]),
            (26, [("|4", "Invite"), (" ", "Organization"), ("%2 %3 seeking xp  group!", "Need Group"), (" ", "Hunting")]),
            (38, [("|4", "Invite"), ("|5", "Boot Member"), ("|15", "Group Speak"), ("|6", "Leave Group")]),
            (42, [("Ready?", "Ready?"), ("Low on health / power.", "Health/Power"), ("I am good to go!", "Good to Go!"), ("I need a short break, be right back in a minute!", "Break 1min")]),
            (46, [("Do you have spare time to answer a question?", "Request"), ("Where can I find ...", "Where to find?"), ("I am lost, where am I?", "Where am I?"), ("Where can I find the nearest town with merchants?", "Where Town?")]),
            (50, [("Thanks", "Thanks"), ("Nevermind", "Nevermind"), ("", "Greetings"), ("", "Notifications")]),
            (51, [("%4 is training people!!!!!", "training people"), ("Looking for a healer lvs 1-2 PST", "looking 4"), ("|7", "ignore"), ("Watch out for trainers!!!!!!", "trainers")]),
            (54, [("|7", "Ignore Target"), ("|12", "Ignore Guild"), ("|10", "Ignore Shouts"), (" ", "Restore Commands")]),
            (58, [("RUN! This is a battle we cannot win!", "Retreat!"), ("Someone just went Link Dead!", "Link Dead!"), ("HELP! I'm being attacked, peel it off of me!", "Peel!"), ("MEDIC! I need healing badly!", "Medic!")]),
            (62, [("|0", "Wave"), ("|2", "Point"), ("|3", "Cheer"), ("|1", "Bow")]),
            (87, [("|27", "Neutral"), ("|30", "Pet Attack"), ("|29", "Pet Backoff"), ("|28", "Dismiss Pet")]),
            (91, [("Roll for loot please!", "Request Roll"), ("Loot up if you want this.", "Loot up!"), ("Would you like to group?", "Want Group?"), ("|23", "Roll 0-100")]),
            (219, [("Follow me.", "Follow me"), ("Let's find another place to hunt.", "New Hunt"), ("Who wants to handle pulling?", "Puller?"), ("Where shall we hunt?", "Where hunt?")]),
            (247, [("|9", "Privacy List"), ("|13", "Restore guild"), ("|11", "Restore shout"), ("|8", "Stop Ignoring")]),
            (30, [("North", "North"), ("West", "West"), ("East", "East"), ("South", "South")]),
            (179, [("Good", "Good"), ("Bad", "Bad"), ("How's it?", "How's it?"), ("Okay", "Okay")]),
            (243, [("Sorry, busy", "Sorry, busy"), ("Quit", "Quit"), ("Long break", "Long break"), ("Keyboard", "Keyboard")]),
        ];
        let mut t = TextSets::default();
        t.load(&raw.iter().map(|(id, r)| (*id, r.iter().enumerate().map(|(k, (text, label))| Record { slot: k as i32, text: wide(text), label: wide(label) }).collect())).collect::<Vec<_>>());
        t
    }

    fn name(l: &[u16], line: &[u16]) -> String {
        let s = String::from_utf16_lossy(l);
        if s.trim().is_empty() { String::from_utf16_lossy(line) } else { s }
    }

    /// The server's menus are by what they are for, each line once and none that has a
    /// button; menus of the player's own making by their own names; and Mine always.
    #[test]
    fn the_menus_lines_are_by_what_they_are_for() {
        let mut mine = BTreeMap::new();
        mine.insert(3, Gem { name: wide("Oom"), line: wide("Out of power") });
        let of = |t: &[(String, Vec<One>)]| t.iter().map(|(n, l)| format!("{n}: {}", l.iter().map(|o| o.name.clone()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>();
        let t = tabs(&servers(), &name, &mine);
        assert_eq!(of(&t), [
            "Fighting: Pulling, Assist Me, Retreat!, Link Dead!, Peel!, Medic!, Ready?, Health/Power, Good to Go!, Break 1min, training people, looking 4, trainers",
            "Group: Invite, Need Group, Request Roll, Loot up!, Want Group?, Follow me, New Hunt, Puller?, Where hunt?, Boot Member, Leave Group",
            "Hello: Hail, Tell, Reply, Goodbye, Yes, No, I don't know, Thanks, Nevermind, Sorry, busy, Quit, Long break, Keyboard, Good, Bad, How's it?, Okay",
            "Ask: Request, Where to find?, Where am I?, Where Town?, North, West, East, South",
            "More: Ignore Target, Ignore Guild, Ignore Shouts, Privacy List, Restore guild, Restore shout, Stop Ignoring",
            "Mine: Oom",
        ]);
        assert_eq!((t[0].1[1].at, t[5].1[0].at), (Some(Place::Menu(10, 3)), Some(Place::Mine(3))));
        assert!(t[0].1[1].text() && !t[1].1[0].text());
        let mut own = TextSets::default();
        let rec = |k, text: &str, label: &str| Record { slot: k, text: wide(text), label: wide(label) };
        own.load(&[
            (0, vec![rec(0, " ", "Raid"), rec(1, "Hello all", "Hi"), rec(2, " ", "")]),
            (1, vec![rec(0, "Pull now", "Pull"), rec(1, " ", "Later")]),
            (vi::textset::make_id(0, 1, -1), vec![rec(2, "Stop", "Stop")]),
        ]);
        assert_eq!(of(&tabs(&own, &name, &BTreeMap::new())), ["Main: Hi", "Raid: Pull, Stop", "Mine: "]);
    }

    /// A line is edited with its codes in words, and is what it was when it is put back.
    #[test]
    fn a_lines_codes_are_words_while_it_is_edited() {
        for s in ["I am attacking %4, please assist me!", "%2 %3 seeking xp group!", "100%% sure", "Hello"] {
            assert_eq!(String::from_utf16_lossy(&kept(&shown(&wide(s)))), s);
        }
        assert_eq!(shown(&wide("Hail %4")), "Hail [target]");
        let made = |s: &str| {
            let ctx = vi::ui::ExpandContext { player_name: "Ann".into(), level: 35, class_name: "Shaman".into(), target_name: "a gnoll".into() };
            String::from_utf16_lossy(&vi::ui::expand(&kept(s), 256, false, &ctx))
        };
        assert_eq!(made("[Target] is mine"), "a gnoll is mine");
        assert_eq!(made("[level][class]s: 50% off"), "35 Shaman s: 50% off");
        assert_eq!(made("[name]"), "Ann");
        assert_eq!(kept("|28"), wide("28"), "words, not a command");
    }

    /// A line needs a name and words, and is changed only where it is; the player's own
    /// are kept, put where they were, and forgotten.
    #[test]
    fn a_line_is_made_changed_and_kept() {
        crate::settings::testing::reset(false);
        let mut q = Quick::default();
        q.character(1, "Ann");
        let mut e = Edit::of(None);
        assert!(e.made().is_none());
        e.name.text = "Oom".into();
        assert!(e.made().is_none());
        e.text.text = "Out of power".into();
        let made = e.made().unwrap();
        assert!(e.changed() && q.keep(None, made.gem()) && q.keep(None, made.gem()));
        let mut again = Quick::default();
        again.character(1, "Ann");
        assert_eq!(again.mine.keys().copied().collect::<Vec<_>>(), [0, 1]);
        let e = Edit::of(Some(One { at: Some(Place::Mine(0)), ..made }));
        assert!(e.made().is_some() && !e.changed());
        again.forget(0);
        assert!(again.keep(Some(1), Gem { name: wide("Low"), line: wide("Low on power") }));
        q = Quick::default();
        q.character(1, "Ann");
        assert_eq!(q.mine.iter().map(|(n, g)| (*n, g.title())).collect::<Vec<_>>(), [(1, "Low".to_string())]);
        q.character(2, "Bob");
        assert!(q.mine.is_empty());
        // full
        for _ in 0..MOST {
            assert!(q.keep(None, Gem { name: wide("x"), line: wide("x") }));
        }
        assert!(!q.keep(None, Gem { name: wide("x"), line: wide("x") }));
        q.edit = Some(Edit::of(None));
        q.put(0);
        q.put(1);
        assert_eq!(q.line().text, "[target] [name]");
        crate::settings::testing::reset(false);
    }
}

#[cfg(test)]
pub use tests::servers;

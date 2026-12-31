//! Chat Options, up from the cog on the chat's header: how the messages look, for all of
//! the chat or for the tab that is shown alone; what is lit in them; the window's size
//! and fade; each channel's colour. All of it is seen in the chat as it is changed.

use super::Act;
use super::pane::{BRONZE, FOOT_BUTTON, LINE, MUTED, Pane, TAB};
use super::settings::{Do as Set, control};
use crate::chat::{Kind, style};
use crate::extras::field::Field;
use crate::options::{Control, Line};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a row's setting a step either way
    Step(Row, i32),
    /// a slider, from here to there
    Slide(Row, [f32; 2]),
    /// the channel being given a colour, and the colour (0 the game's own)
    Channel(usize),
    Ink(u8),
    /// this page as it was at first
    Reset,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// the tab shown has a look of its own
    Own,
    Gap,
    Spacing,
    Stamps,
    Names,
    Strip,
    Stripes,
    Text,
    Me,
    Ping,
    Tell,
    Width,
    Rows,
    Back,
    Fade,
}

impl Row {
    pub const ALL: [Row; 15] = [
        Row::Own, Row::Gap, Row::Spacing, Row::Stamps, Row::Names, Row::Strip, Row::Stripes, Row::Text, Row::Me, Row::Ping, Row::Tell, Row::Width, Row::Rows, Row::Back, Row::Fade,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Row::Own => "Different look for this tab",
            Row::Gap => "Space Between Messages",
            Row::Spacing => "Line Spacing",
            Row::Stamps => "Timestamps",
            Row::Names => "Names",
            Row::Strip => "Channel Color Bar",
            Row::Stripes => "Shade Every Other Message",
            Row::Text => "Text Size",
            Row::Me => "Light Up My Name",
            Row::Ping => "Play a Sound",
            Row::Tell => "Tell Alert",
            Row::Width => "Width",
            Row::Rows => "Height",
            Row::Back => "Background",
            Row::Fade => "Fade Out After",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Row::Own => "On, this tab keeps a look of its own. Off, it looks like the rest of your chat.",
            Row::Gap => "Room between one message and the next. More room shows fewer messages at once.",
            Row::Spacing => "How close together the lines are.",
            Row::Stamps => "The time each message came in, by your own clock.",
            Row::Names => "Bold names, or the whole message in its channel's color.",
            Row::Strip => "The thin bar at the left in each channel's color.",
            Row::Stripes => "A faint lighter shade behind every other message.",
            Row::Text => "How large the messages are.",
            Row::Me => "A message lights up gold when someone else says your name in it.",
            Row::Ping => "A ping when a message lights up.",
            Row::Tell => "What a new tell does while you are on another tab.",
            Row::Width => "How wide this chat window is.",
            Row::Rows => "How many lines tall this chat window is.",
            Row::Back => "How dark it is behind the chat, in every chat window.",
            Row::Fade => "The chat fades out after this long with nothing new. Point at it to bring it back.",
        }
    }

    fn of(item: i32) -> Row {
        Row::ALL.get(item as usize).copied().unwrap_or(Row::Own)
    }
}

/// The pages, and what is on each.
pub const PAGES: [&str; 4] = ["Messages", "Highlights", "Window", "Colors"];
pub const MESSAGES: [Row; 7] = [Row::Gap, Row::Spacing, Row::Stamps, Row::Names, Row::Strip, Row::Stripes, Row::Text];
pub const ROOM: [f32; 2] = [316.0, 226.0];
const ROW: f32 = 17.0;
const HEAD: f32 = 16.0;
const NOTE: f32 = 24.0;

#[derive(Default)]
pub struct ChatOpts {
    /// whose cog brought it up: a window of its own by its tab, or 0 the main one
    pub of: usize,
    pub tab: usize,
    pub field: Field,
    /// the line was being typed in as the last frame was drawn
    pub typed: bool,
    /// changed and not kept yet
    pub due: bool,
    /// the channel being given a colour
    pub channel: usize,
    /// where it came up, by the chat, until it is put somewhere
    pub at: Option<[f32; 2]>,
}

pub struct Said<'a> {
    /// the tab shown there, by name
    pub name: &'a str,
    /// what each row has now
    pub line: &'a dyn Fn(Row) -> Line,
    pub inks: [u8; crate::chat::KINDS],
    pub may_reset: bool,
    pub now: i64,
}

impl ChatOpts {
    pub fn rest(&mut self) {
        self.at = None;
        (self.typed, self.field) = (false, Field { most: style::WORDS_MOST, ..Default::default() });
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        let words = PAGES.map(String::from);
        p.tabs(0.0, p.w, &words, self.tab);
        p.rule(0.0, TAB + 1.0, p.w);
        let foot = p.h - FOOT_BUTTON;
        let y = TAB + 7.0;
        let mut about = String::new();
        match self.tab {
            1 => {
                self.rows(p, y, s, &[Row::Me], &mut about);
                let y = y + ROW;
                p.text(6.0, y + 2.4, 0.55, WHITE, "And These Words");
                self.words(p, [104.0, y + 1.0, p.w - 107.0, LINE], s.now);
                if p.on([0.0, y, p.w, ROW]) {
                    about = "Other words to light up a message for. Put a comma between them.".into();
                }
                self.rows(p, y + ROW, s, &[Row::Ping], &mut about);
                p.section(0.0, y + 2.0 * ROW + 10.0, p.w, "Tells");
                self.rows(p, y + 2.0 * ROW + 10.0 + HEAD, s, &[Row::Tell], &mut about);
            }
            2 => {
                p.section(0.0, y, p.w, &if self.of == 0 { "This Window".to_string() } else { format!("The {} Window", s.name) });
                self.rows(p, y + HEAD, s, &[Row::Width, Row::Rows], &mut about);
                let y = y + HEAD + 2.0 * ROW + 10.0;
                p.section(0.0, y, p.w, "Every Chat Window");
                self.rows(p, y + HEAD, s, &[Row::Back, Row::Fade], &mut about);
            }
            3 => self.colors(p, y, s, &mut about),
            _ => {
                self.rows(p, y, s, &MESSAGES, &mut about);
                let y = y + MESSAGES.len() as f32 * ROW + 6.0;
                p.rule(0.0, y, p.w);
                self.rows(p, y + 5.0, s, &[Row::Own], &mut about);
            }
        }
        if about.is_empty() {
            about = match self.tab {
                0 if matches!((s.line)(Row::Own).control, Control::Tick(true)) => format!("These are for the {} tab.", s.name),
                0 => "Point at anything here to see what it does.".into(),
                3 => format!("Pick a channel, then a color for it."),
                _ => String::new(),
            };
        }
        for (i, l) in p.wrap(0.50, &about, p.w - 6.0).iter().take(2).enumerate() {
            p.text(2.0, foot - 8.0 - NOTE + 2.0 + i as f32 * 10.6, 0.50, DIM, l);
        }
        p.rule(0.0, foot - 4.0, p.w);
        let b = |w: &str, first: bool, may: bool, d: Do| (w.to_string(), first, may.then_some(Act::Chat(d)));
        let left = if self.tab == 2 { Vec::new() } else { vec![b(if self.tab == 3 { "Game's Colors" } else { "Reset" }, false, s.may_reset, Do::Reset)] };
        p.buttons(foot, &left, &[b("Done", true, true, Do::Done)]);
    }

    /// The line the words are typed in.
    fn words(&self, p: &mut Pane, at: [f32; 4], now: i64) {
        let [x, y, w, h] = at;
        let lit = p.on(at);
        p.hollow(at, lit, self.field.active);
        p.typed(&self.field, [x, y, w - 9.0, h], x + 5.0, "dragon, LFG cleric", now);
        p.hit(at, Act::Field);
        if self.field.on() {
            let r = [x + w - 13.0, y, 13.0, h];
            let c = if p.on(r) { GOLD } else { DIM };
            p.middle(r, 0.55, c, "x");
            p.hit(r, Act::Clear);
        }
    }

    fn rows(&self, p: &mut Pane, y: f32, s: &Said, rows: &[Row], about: &mut String) {
        let cw = 122.0;
        for (n, &row) in rows.iter().enumerate() {
            let at = [0.0, y + n as f32 * ROW, p.w, ROW];
            let l = (s.line)(row);
            let on = p.row(at, n, false);
            if on {
                *about = row.about().into();
            }
            if matches!(l.control, Control::Tick(_)) {
                // all of its row turns it
                p.hit(at, Act::Chat(Do::Step(row, 1)));
            }
            let label = p.fit(0.55, &l.label, p.w - 44.0);
            p.text(6.0, at[1] + ROW / 2.0 - 6.4, 0.55, if on { GOLD } else { WHITE }, &label);
            control(p, [p.w - cw - 3.0, at[1] + 1.3, cw, ROW - 2.6], &l, &|d| match d {
                Set::Slide(i, ends) => Act::Chat(Do::Slide(Row::of(i), ends)),
                Set::Step(i, by) => Act::Chat(Do::Step(Row::of(i), by)),
                _ => Act::Ground,
            });
        }
    }

    /// The channels at the left, each in the colour it has, and the colours to give the one
    /// chosen.
    fn colors(&mut self, p: &mut Pane, y: f32, s: &Said, about: &mut String) {
        const R: f32 = 12.4;
        let w = 122.0;
        let tall = Kind::ALL.len() as f32 * R + 3.0;
        p.well([0.0, y, w, tall]);
        self.channel = self.channel.min(Kind::ALL.len() - 1);
        for (n, k) in Kind::ALL.into_iter().enumerate() {
            let at = [1.0, y + 1.5 + n as f32 * R, w - 2.0, R];
            p.row(at, n, n == self.channel);
            let own = style::ink(s.inks[n]);
            let c = own.unwrap_or(style::usual(k));
            p.shape(Shape::Round, [at[0] + 6.0, at[1] + 3.3, 6.0, 6.0], 3.0, c);
            p.text(at[0] + 17.0, at[1] + 0.1, 0.54, c, k.label());
            if own.is_some() {
                p.right(at[0] + at[2] - 5.0, at[1] + 1.0, 0.46, MUTED, "yours");
            }
            p.hit(at, Act::Chat(Do::Channel(n)));
        }
        let x = w + 12.0;
        let kind = Kind::ALL[self.channel];
        p.section(x, y, p.w - x, kind.label());
        let (cols, gap) = (4, 5.0);
        let (cw, ch) = ((p.w - x - gap * (cols as f32 - 1.0)) / cols as f32, 21.0);
        let up = s.inks[self.channel];
        for (i, (_, name, _)) in style::INKS.iter().enumerate() {
            let n = i as u8 + 1;
            let at = [x + (i % cols) as f32 * (cw + gap), y + 19.0 + (i / cols) as f32 * (ch + gap), cw, ch];
            let on = p.on(at);
            let c = style::ink(n).unwrap_or(WHITE);
            p.rect([at[0] - 1.0, at[1] - 1.0, cw + 2.0, ch + 2.0], if n == up { GOLD } else if on { [BRONZE[0] * 1.4, BRONZE[1] * 1.4, BRONZE[2] * 1.4, 1.0] } else { [0.0, 0.0, 0.0, 0.85] });
            if n == up {
                p.rect(at, [0.0, 0.0, 0.0, 1.0]);
            }
            let i = if n == up { 1.0 } else { 0.0 };
            let face = [at[0] + i, at[1] + i, cw - 2.0 * i, ch - 2.0 * i];
            // a cut stone of it, lit from over it
            p.rect(face, [c[0] * 0.86, c[1] * 0.86, c[2] * 0.86, 1.0]);
            p.shape(Shape::Down, [face[0], face[1], face[2], face[3] * 0.5], 0.0, [1.0, 1.0, 1.0, 0.30]);
            p.shape(Shape::Up, [face[0], face[1] + face[3] * 0.5, face[2], face[3] * 0.5], 0.0, [0.0, 0.0, 0.0, 0.34]);
            p.hit(at, Act::Chat(Do::Ink(n)));
            if on {
                *about = format!("{name} for {}.", kind.label());
            }
        }
        let at = [x, y + 19.0 + 4.0 * (ch + gap) + 2.0, p.w - x, FOOT_BUTTON];
        if p.button(at, "The Game's Own", up == 0, Act::Chat(Do::Ink(0))) {
            *about = format!("{} as the game colors it.", kind.label());
        }
    }
}

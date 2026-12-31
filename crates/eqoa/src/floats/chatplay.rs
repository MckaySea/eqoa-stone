//! `Play`'s half of Chat Options (`floats::chatopts`): the cog pressed, and what each row
//! changes.

use super::Play;
use crate::chat::style::{self, ChatStyle, Names, Stamps, Words};
use crate::floats::Win;
use crate::floats::chatopts::{Do, Row};
use crate::options::{Control, Line};
use crate::settings::{self, CHAT_ROWS_MOST, CHAT_TEXT_GAME, CHAT_TEXT_MAX, CHAT_TEXT_MIN, CHAT_WIDTH_MOST, ClientOptions};
use crate::sound::Cue;

/// A change made at once, and kept as the hand is off it (`step_chat_options`).
fn change(f: impl FnOnce(&mut ClientOptions)) {
    let mut c = settings::client();
    f(&mut c);
    settings::set_client(c);
}

impl Play {
    /// The cog of the main box (0), or of tab `of`'s own window: its options up, or away.
    pub(super) fn press_cog(&mut self, of: usize) {
        if self.floats.is_open(Win::Chat) && self.floats.chat.of == of {
            self.close_float(Win::Chat);
            return self.cues.push(Cue::Ui(8));
        }
        self.floats.chat.of = of;
        self.floats.chat.rest();
        self.floats.raise(Win::Chat);
        self.cues.push(Cue::Ui(13));
    }

    /// The tab the options are for: the one shown where the cog is.
    fn chat_opts_tab(&self) -> usize {
        match self.floats.chat.of {
            0 => self.wnd_chat.as_ref().map_or(0, |c| c.tab()),
            of => of,
        }
    }

    pub(super) fn chat_opts_name(&self) -> String {
        let t = self.chat_opts_tab();
        self.wnd_chat.as_ref().and_then(|c| c.tab_name(t)).unwrap_or_default()
    }

    /// Each frame: what is watched for, whose cog is lit, and what was changed kept.
    pub(super) fn step_chat_options(&mut self) {
        let c = settings::client();
        // (a name alone: a shard's mark or a title is no part of what is said)
        style::watch(self.dump.player.name.split_whitespace().next().unwrap_or(""), c.chat_me, c.chat_words);
        let up = self.floats.is_open(Win::Chat);
        let of = self.floats.chat.of;
        if let Some(w) = self.wnd_chat.as_mut() {
            w.dress.apart = c.chat_looks.iter().any(Option::is_some);
            w.dress.open = up && of == 0;
            for t in 1..=crate::chat::PANES {
                if let Some(p) = w.pane_mut(t) {
                    p.dress.open = up && of == t;
                }
            }
            // its window put back among the tabs: the options are the box's
            if of > 0 && w.pane(of).is_none() {
                self.floats.chat.of = 0;
            }
        }
        if up {
            let o = &mut self.floats.chat;
            if o.typed {
                let words = Words::of(&o.field.text);
                if words != c.chat_words {
                    change(|c| c.chat_words = words);
                    o.due = true;
                }
            }
            o.typed = o.field.active;
            if !o.typed {
                o.field.text = settings::client().chat_words.text().to_string();
            }
        }
        if self.floats.chat.due && self.floats.hold.is_none() && !(up && self.floats.chat.typed) {
            self.floats.chat.due = false;
            if let Err(e) = settings::save_chat() {
                crate::say(&format!("the chat's options were not kept: {e}"));
            }
        }
    }

    /// What `row` has now.
    pub(super) fn chat_opts_line(&self, row: Row) -> Line {
        let t = self.chat_opts_tab();
        let c = settings::client();
        let s = settings::chat_look(t);
        let step = |s: &str| Control::Step(s.to_string(), None);
        let slide = |v: u8, [a, b]: [u8; 2], s: String| Control::Slide((f32::from(v) - f32::from(a)) / f32::from(b - a), s);
        let (wide, rows) = settings::chat_pane_size(self.floats.chat.of);
        let control = match row {
            Row::Own => Control::Tick(c.chat_looks[t].is_some()),
            Row::Gap => step(style::GAPS[usize::from(s.gap)]),
            Row::Spacing => step(style::SPACINGS[usize::from(s.line)]),
            Row::Stamps => step(s.stamps.name()),
            Row::Names => step(s.names.name()),
            Row::Strip => Control::Tick(s.bar()),
            Row::Stripes => Control::Tick(s.stripes),
            Row::Text => slide(s.text, [CHAT_TEXT_MIN, CHAT_TEXT_MAX], format!("{}%", (f32::from(s.text) * 100.0 / f32::from(CHAT_TEXT_GAME)).round())),
            Row::Me => Control::Tick(c.chat_me),
            Row::Ping => Control::Tick(c.chat_ping),
            Row::Tell => step(c.tell_alert.name()),
            Row::Width => slide(wide, CHAT_WIDTH_MOST, format!("{wide}%")),
            Row::Rows => slide(rows, [3, CHAT_ROWS_MOST], format!("{rows} lines")),
            Row::Back => slide(c.chat_opacity, [0, 100], format!("{}%", c.chat_opacity)),
            Row::Fade => slide(c.chat_fade_seconds, [0, 120], if c.chat_fade_seconds == 0 { "Never".into() } else { format!("{} s", c.chat_fade_seconds) }),
        };
        let label = match row {
            Row::Own => format!("Different Look for {}", self.chat_opts_name()),
            r => r.label().to_string(),
        };
        Line { item: row as i32, label, control, off: false }
    }

    /// There is something on the page shown to put back.
    pub(super) fn chat_opts_changed(&self) -> bool {
        let c = settings::client();
        match self.floats.chat.tab {
            0 => settings::chat_look(self.chat_opts_tab()) != ChatStyle { text: CHAT_TEXT_GAME, ..Default::default() },
            1 => c.chat_me || c.chat_ping || c.chat_words != Words::default() || c.tell_alert != Default::default(),
            3 => c.chat_inks.iter().any(|&n| n != 0),
            _ => false,
        }
    }

    /// The look the tab has changed: its own, where it has one, or all of the chat's.
    fn change_look(&mut self, f: impl FnOnce(&mut ChatStyle)) {
        let t = self.chat_opts_tab();
        let mut s = settings::chat_look(t);
        f(&mut s);
        change(|c| match c.chat_looks[t] {
            Some(_) => c.chat_looks[t] = Some(s),
            None => {
                c.chat_text_size = s.text;
                c.chat_look = ChatStyle { text: 0, ..s };
            }
        });
    }

    pub(super) fn chat_opts_act(&mut self, d: Do, x: f32) {
        self.floats.chat.due = true;
        let mut sound = 11;
        match d {
            Do::Step(row, by) => {
                let round = |n: usize, len: usize| (n as i32 + by).rem_euclid(len as i32) as usize;
                let t = self.chat_opts_tab();
                match row {
                    Row::Own => change(|c| {
                        c.chat_looks[t] = match c.chat_looks[t] {
                            Some(_) => None,
                            None => Some(settings::chat_look(t)),
                        }
                    }),
                    Row::Gap => self.change_look(|s| s.gap = round(s.gap.into(), style::GAPS.len()) as u8),
                    Row::Spacing => self.change_look(|s| s.line = round(s.line.into(), style::SPACINGS.len()) as u8),
                    Row::Stamps => self.change_look(|s| s.stamps = Stamps::ALL[round(s.stamps as usize, 3)]),
                    Row::Names => self.change_look(|s| s.names = Names::ALL[round(s.names as usize, 3)]),
                    Row::Strip => self.change_look(|s| s.strip = Some(!s.bar())),
                    Row::Stripes => self.change_look(|s| s.stripes = !s.stripes),
                    Row::Me => change(|c| c.chat_me = !c.chat_me),
                    Row::Ping => change(|c| c.chat_ping = !c.chat_ping),
                    Row::Tell => change(|c| c.tell_alert = c.tell_alert.step(by)),
                    _ => {}
                }
            }
            Do::Slide(row, [x0, x1]) => {
                let t = ((x - x0) / (x1 - x0).max(0.01)).clamp(0.0, 1.0);
                let to = |[a, b]: [u8; 2], by: u8| {
                    let v = f32::from(a) + t * f32::from(b - a);
                    ((v / f32::from(by)).round() as u8 * by).clamp(a, b)
                };
                let of = self.floats.chat.of;
                let (wide, rows) = settings::chat_pane_size(of);
                let sized = |wide: u8, rows: u8| {
                    change(|c| match of {
                        0 => (c.chat_width, c.chat_rows) = (wide, rows),
                        _ => c.chat_pane_sizes[of - 1] = Some([wide, rows]),
                    });
                };
                let was = self.chat_opts_line(row);
                match row {
                    Row::Text => self.change_look(|s| s.text = to([CHAT_TEXT_MIN, CHAT_TEXT_MAX], 1)),
                    Row::Width => sized(to(CHAT_WIDTH_MOST, 5), rows),
                    Row::Rows => sized(wide, to([3, CHAT_ROWS_MOST], 1)),
                    Row::Back => change(|c| c.chat_opacity = to([0, 100], 5)),
                    Row::Fade => change(|c| c.chat_fade_seconds = to([0, 120], 5)),
                    _ => {}
                }
                if was == self.chat_opts_line(row) {
                    return;
                }
            }
            Do::Channel(n) => self.floats.chat.channel = n,
            Do::Ink(n) => {
                let k = self.floats.chat.channel;
                change(|c| c.chat_inks[k] = n);
            }
            Do::Reset => {
                sound = 8;
                match self.floats.chat.tab {
                    0 => self.change_look(|s| *s = ChatStyle { text: CHAT_TEXT_GAME, ..Default::default() }),
                    1 => {
                        self.floats.chat.field.active = false;
                        self.floats.chat.typed = false;
                        change(|c| {
                            (c.chat_me, c.chat_ping, c.chat_words) = (false, false, Words::default());
                            c.tell_alert = Default::default();
                        });
                    }
                    _ => change(|c| c.chat_inks = Default::default()),
                }
            }
            Do::Done => {
                sound = 8;
                self.close_float(Win::Chat);
            }
        }
        self.cues.push(Cue::Ui(sound));
    }
}

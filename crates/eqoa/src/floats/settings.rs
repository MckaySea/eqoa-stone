//! The settings: what there is down the left, all of each on the right under its
//! pages' names, a line that searches every one. The settings themselves, what a step
//! does to each and what is kept are the Options window's (`options::WndOptions`).

use super::pane::{BRONZE, FOOT_BUTTON, LINE, MUTED, Pane};
use super::Act;
use crate::binds;
use crate::extras::field::{Field, keeps};
use crate::options::{Control, Group, Line};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Group(usize),
    Step(i32, i32),
    Press(i32),
    /// a slider, from here to there
    Slide(i32, [f32; 2]),
    /// a row of the controls, its key or its button
    Bind(usize, i32),
    Defaults,
    Macros,
    Save,
    Undo,
    Done,
}

#[derive(Default)]
pub struct Settings {
    pub field: Field,
    pub at: usize,
    pub top: i32,
    pub most: i32,
    /// what is asked of the settings, done as the window is next drawn
    pub due: Vec<(Do, f32)>,
    /// a setting looked for (Quick Search's): brought into view, and lit
    pub look: Option<i32>,
    pub lit: Option<i32>,
    /// the battle track is being chosen
    pub hearing: bool,
    /// up, and what it would put back kept
    pub begun: bool,
    /// the setting last under the pointer
    pub about: Option<i32>,
}

pub struct Said<'a> {
    pub groups: &'a [(&'static str, Group)],
    pub sections: &'a [(String, Vec<Line>)],
    pub changed: bool,
    pub note: &'a str,
    /// the controls: each row's words, its key, its button; the one waited for
    pub binds: &'a [Bind],
    pub waiting: Option<(usize, i32)>,
    pub now: i64,
}

pub struct Bind {
    pub row: usize,
    pub label: String,
    pub key: String,
    pub pad: String,
    /// its key and its button can be changed
    pub may: [bool; 2],
}

const SIDE: f32 = 112.0;
const ROW: f32 = 17.0;
const HEAD: f32 = 16.0;
const NOTE: f32 = 25.0;
/// A page's warning, a line of it, and its ink.
const WARN: f32 = 12.0;
const RED: [f32; 4] = [1.0, 0.44, 0.38, 1.0];

fn arrow(p: &mut Pane, at: [f32; 4], d: f32, act: Act) {
    let on = p.on(at);
    p.rect(at, if on { [BRONZE[0], BRONZE[1], BRONZE[2], 0.55] } else { [0.0, 0.0, 0.0, 0.45] });
    let (cx, cy) = (at[0] + at[2] / 2.0, at[1] + at[3] / 2.0);
    let c = if on { GOLD } else { DIM };
    p.poly([[cx - 1.5 * d, cy - 3.0], [cx + 1.9 * d, cy], [cx - 1.5 * d, cy + 3.0], [cx - 1.5 * d, cy + 3.0]], c);
    p.hit(at, act);
}

/// What changes setting `l`, over `at`; `act` what each part of it is asked as.
pub(super) fn control(p: &mut Pane, at: [f32; 4], l: &Line, act: &dyn Fn(Do) -> Act) {
    let [x, y, w, h] = at;
    let ink = if l.off { MUTED } else { WHITE };
    let stepper = |p: &mut Pane, at: [f32; 4], s: &str, paint: Option<[f32; 4]>| {
        let [x, y, w, h] = at;
        p.hollow(at, false, false);
        arrow(p, [x + 0.7, y + 0.7, 12.0, h - 1.4], -1.0, act(Do::Step(l.item, -1)));
        arrow(p, [x + w - 12.7, y + 0.7, 12.0, h - 1.4], 1.0, act(Do::Step(l.item, 1)));
        let mid = [x + 13.5, y, w - 27.0, h];
        let on = p.on(mid);
        let s = p.fit(0.52, s, mid[2] - 3.0);
        p.middle([mid[0] + 0.6, mid[1] + 0.7, mid[2], mid[3]], 0.52, [0.0, 0.0, 0.0, 0.8], &s);
        p.middle(mid, 0.52, paint.unwrap_or(if on { GOLD } else { ink }), &s);
        p.hit(mid, act(Do::Step(l.item, 1)));
    };
    match &l.control {
        Control::Tick(on) => {
            let r = [x + w - 34.0, y, 34.0, h];
            let lit = p.on(r);
            p.right(x + w - 14.0, y + h / 2.0 - 11.4 * 0.50, 0.50, if *on && !l.off { WHITE } else { MUTED }, if *on { "On" } else { "Off" });
            p.tick(x + w - 9.6, y + (h - 9.0) / 2.0, 9.0, *on, lit);
        }
        Control::Step(s, paint) => stepper(p, at, s, *paint),
        Control::Slide(t, s) => {
            let bar = [x, y + h / 2.0 - 2.2, w - 40.0, 4.4];
            p.rect([bar[0] - 0.7, bar[1] - 0.7, bar[2] + 1.4, bar[3] + 1.4], [0.0, 0.0, 0.0, 0.9]);
            let t = t.clamp(0.0, 1.0);
            p.rect([bar[0], bar[1], bar[2] * t, bar[3]], [0.82, 0.60, 0.20, 1.0]);
            p.rect([bar[0], bar[1], bar[2] * t, 1.4], [1.0, 1.0, 1.0, 0.22]);
            let kx = bar[0] + bar[2] * t;
            let hold = [bar[0] - 4.0, y, bar[2] + 8.0, h];
            let on = p.on(hold);
            p.shape(Shape::Round, [kx - 3.0, y + h / 2.0 - 5.0, 6.0, 10.0], 2.0, [0.0, 0.0, 0.0, 0.9]);
            p.shape(Shape::Round, [kx - 2.2, y + h / 2.0 - 4.2, 4.4, 8.4], 1.5, if on { GOLD } else { [BRONZE[0] * 1.5, BRONZE[1] * 1.5, BRONZE[2] * 1.5, 1.0] });
            p.right(x + w, y + h / 2.0 - 11.4 * 0.52, 0.52, ink, s);
            let m = p.across(bar[0], bar[0] + bar[2]);
            p.hit(hold, act(Do::Slide(l.item, m)));
        }
        Control::Press(s) => {
            let bw = (p.width(0.55, s) + 18.0).clamp(56.0, w);
            p.button([x + w - bw, y, bw, h], s, s == "Press Again", act(Do::Press(l.item)));
        }
        Control::Pick(s, verb) => {
            let bw = 40.0;
            stepper(p, [x, y, w - bw - 3.0, h], s, None);
            p.button([x + w - bw, y, bw, h], verb, false, act(Do::Press(l.item)));
        }
    }
}

impl Settings {
    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d * 17).clamp(0, self.most);
    }

    pub fn choose(&mut self, n: usize) {
        (self.at, self.top, self.lit) = (n, 0, None);
        self.field.clear();
        self.hearing = false;
    }

    pub fn step(&mut self, d: i32) {
        let n = crate::options::groups().len() as i32;
        self.choose((self.at as i32 + d).rem_euclid(n) as usize);
    }

    pub fn group(&self) -> Group {
        crate::options::groups().get(self.at).map_or(Group::Game, |g| g.1)
    }

    /// The controls are shown, and take the keys they wait for.
    pub fn controls(&self) -> bool {
        self.group() == Group::Controls
    }

    /// The controls' rows that the words searched for keep.
    pub fn keeps(&self, label: &str, key: &str) -> bool {
        keeps(&self.field.text, &format!("{label} {key}"))
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        let foot = p.h - FOOT_BUTTON;
        let controls = self.controls();
        let searching = self.field.on() && !controls;
        let h = foot - 8.0;
        p.well([0.0, 0.0, SIDE, h]);
        // as many as there are, closer together where the window is low
        let step = ((h - 4.0) / s.groups.len().max(1) as f32).min(ROW);
        for (i, (name, _)) in s.groups.iter().enumerate() {
            let at = [1.0, 2.0 + i as f32 * step, SIDE - 2.0, step];
            let up = i == self.at && !searching;
            p.row(at, i, up);
            let name = p.fit(0.57, name, SIDE - 14.0);
            p.text(8.0, at[1] + step / 2.0 - 6.6, 0.57, if up { GOLD } else { WHITE }, &name);
            p.hit(at, Act::Set(Do::Group(i)));
        }
        let (x, w) = (SIDE + 10.0, p.w - SIDE - 10.0);
        p.field(&mut self.field, [x, 0.0, w, LINE], if controls { "Search the controls" } else { "Search every setting" }, s.now);
        let y0 = LINE + 5.0;
        let view = foot - 8.0 - NOTE - y0;
        if controls && !searching {
            self.draw_binds(p, [x, y0, w, view], s);
        } else if self.group() == Group::Macros && !searching {
            let text = "A macro presses a controller's buttons for you, several at once or again and again, from one key or button. They are set up on a page of their own.";
            for (i, l) in p.wrap(0.56, text, w - 8.0).iter().enumerate() {
                p.text(x + 2.0, y0 + 6.0 + i as f32 * 13.0, 0.56, WHITE, l);
            }
            p.button([x + 2.0, y0 + 56.0, 96.0, FOOT_BUTTON], "Open Macros", true, Act::Set(Do::Macros));
            self.most = 0;
        } else {
            self.draw_lines(p, [x, y0, w, view], s);
        }
        // what is said of the one under the pointer
        let ny = foot - 8.0 - NOTE + 3.0;
        for (i, l) in p.wrap(0.50, s.note, w - 6.0).iter().take(2).enumerate() {
            p.text(x + 2.0, ny + i as f32 * 11.0, 0.50, DIM, l);
        }
        p.rule(0.0, foot - 4.0, p.w);
        let b = |w: &str, first: bool, may: bool, d: Do| (w.to_string(), first, may.then_some(Act::Set(d)));
        let mut left = vec![b("Undo Changes", false, s.changed, Do::Undo)];
        if controls {
            left.push(b("Reset All Keys", false, true, Do::Defaults));
        }
        p.buttons(foot, &left, &[b(if s.changed { "Save" } else { "Saved" }, true, s.changed, Do::Save), b("Done", false, true, Do::Done)]);
    }

    fn bar(&mut self, p: &mut Pane, tall: f32, y0: f32, view: f32) {
        self.most = (tall - view).ceil().max(0.0) as i32;
        self.top = self.top.clamp(0, self.most);
        p.scroll(p.w - 4.0, y0, view, view as i32, view as i32 + self.most, self.top);
    }

    fn draw_lines(&mut self, p: &mut Pane, [x, y0, w, view]: [f32; 4], s: &Said) {
        let w = w - 9.0;
        // what a page warns of, over its rows, and how much room it takes
        let warned: Vec<Vec<String>> = s.sections.iter().map(|s| crate::options::warning_over(&s.1).map_or_else(Vec::new, |t| p.wrap(0.52, t, w - 12.0))).collect();
        let room = |k: usize| if warned[k].is_empty() { 0.0 } else { warned[k].len() as f32 * WARN + 6.0 };
        let tall: f32 = s.sections.iter().enumerate().map(|(k, s)| HEAD + room(k) + s.1.len() as f32 * ROW + 6.0).sum::<f32>() - 6.0;
        // one looked for comes to the middle
        if let Some(item) = self.look.take() {
            let mut y = 0.0;
            for (n, (_, lines)) in s.sections.iter().enumerate() {
                y += room(n);
                if let Some(k) = lines.iter().position(|l| l.item == item) {
                    self.top = (y + HEAD + k as f32 * ROW - view / 2.0).max(0.0) as i32;
                    self.lit = Some(item);
                }
                y += HEAD + lines.len() as f32 * ROW + 6.0;
            }
        }
        self.bar(p, tall, y0, view);
        if s.sections.is_empty() {
            return p.empty([x, y0, w, view], "No setting by that name");
        }
        let mut y = y0 - self.top as f32;
        let fits = |y: f32, h: f32| y > y0 - 0.5 && y + h < y0 + view + 0.5;
        // the names half the way across, the rest what changes them
        let cw = (w * 0.44).clamp(104.0, 170.0);
        for (k, (name, lines)) in s.sections.iter().enumerate() {
            if fits(y, HEAD) {
                p.section(x, y, w, name);
            }
            y += HEAD;
            for (i, l) in warned[k].iter().enumerate() {
                let at = y + 2.0 + i as f32 * WARN;
                if fits(at, WARN) {
                    p.text(x + 6.0, at, 0.52, RED, l);
                }
            }
            y += room(k);
            for (n, l) in lines.iter().enumerate() {
                if fits(y, ROW) {
                    let at = [x, y, w, ROW];
                    let on = p.row(at, n, self.lit == Some(l.item));
                    if on {
                        self.about = Some(l.item);
                    }
                    if matches!(l.control, Control::Tick(_)) {
                        // all of its row turns it
                        p.hit(at, Act::Set(Do::Step(l.item, 1)));
                    }
                    let label = p.fit(0.55, &l.label, w - cw - 12.0);
                    p.text(x + 6.0, y + ROW / 2.0 - 6.4, 0.55, if l.off { MUTED } else if on { GOLD } else { WHITE }, &label);
                    control(p, [x + w - cw - 3.0, y + 1.3, cw, ROW - 2.6], l, &Act::Set);
                }
                y += ROW;
            }
            y += 6.0;
        }
    }

    fn draw_binds(&mut self, p: &mut Pane, [x, y0, w, view]: [f32; 4], s: &Said) {
        let w = w - 9.0;
        let (kw, pw) = (92.0_f32.min(w * 0.27), 74.0_f32.min(w * 0.22));
        let lw = w - kw - pw - 6.0;
        p.text(x + 6.0, y0, 0.50, DIM, "What it does");
        p.center(x + lw + kw / 2.0, y0, 0.50, DIM, "Key");
        p.center(x + lw + kw + 3.0 + pw / 2.0, y0, 0.50, DIM, "Controller");
        let (y1, view) = (y0 + 13.0, view - 13.0);
        p.rule(x, y1 - 1.5, w);
        self.bar(p, s.binds.len() as f32 * ROW, y1, view);
        if s.binds.is_empty() {
            p.empty([x, y1, w, view], "Nothing by that name");
        }
        for (n, b) in s.binds.iter().enumerate() {
            let y = y1 + n as f32 * ROW - self.top as f32;
            if y < y1 - 0.5 || y + ROW > y1 + view + 0.5 {
                continue;
            }
            let waiting = s.waiting.filter(|w| w.0 == b.row).map(|w| w.1);
            let on = p.row([x, y, w, ROW], n, waiting.is_some());
            if on {
                self.about = Some(b.row as i32);
            }
            let label = p.fit(0.54, &b.label, lw - 10.0);
            p.text(x + 6.0, y + ROW / 2.0 - 6.3, 0.54, if on { GOLD } else { WHITE }, &label);
            for (col, cx, cw, word) in [(0, x + lw, kw, &b.key), (1, x + lw + kw + 3.0, pw, &b.pad)] {
                let at = [cx, y + 1.5, cw, ROW - 3.0];
                let may = b.may[col as usize];
                let lit = may && p.on(at);
                p.hollow(at, lit, waiting == Some(col));
                let (word, ink) = if waiting == Some(col) {
                    (if col == 0 { "Press a key..." } else { "Press..." }, GOLD)
                } else if word.is_empty() {
                    ("-", MUTED)
                } else {
                    (word.as_str(), if !may { MUTED } else if lit { GOLD } else { WHITE })
                };
                let t = p.fit(0.52, word, cw - 6.0);
                p.middle(at, 0.52, ink, &t);
                if may {
                    p.hit(at, Act::Set(Do::Bind(b.row, col)));
                }
            }
        }
    }
}

/// The controls as they are now, those the search keeps.
pub fn rows(vui: &vi::ui::Vui, s: &Settings) -> Vec<Bind> {
    let b = crate::settings::binds();
    let pc = binds::pc_shortcuts();
    // (a menu window's row that one of `play::SHORTCUTS` is already: only with a key on it)
    let twin = |row: usize| binds::menu_of(row).is_some_and(|m| m == 0x0302_0000 || crate::play::SHORTCUTS.iter().any(|s| s.2 == m));
    (0..binds::ROWS.len())
        .filter(|&row| !twin(row) || b.profile_key(row, pc).is_some_and(|k| !k.is_empty()))
        .filter_map(|row| {
            let label = crate::bindpage::label(vui, row);
            let key = b.profile_key(row, pc).filter(|k| !k.is_empty() && !crate::onehand::inner(k)).map(binds::display).unwrap_or_default();
            // the arrows in words: not every face has them
            let key = [('\u{2191}', "Up"), ('\u{2193}', "Down"), ('\u{2190}', "Left"), ('\u{2192}', "Right")].into_iter().fold(key, |k, (a, w)| k.replace(a, w)).replace("||", "|");
            let pad = crate::bindpage::pad_word(&b, row);
            s.keeps(&label, &key).then(|| Bind { row, label, key, pad, may: [0, 1].map(|c| crate::bindpage::ControlsPage::may(row, c)) })
        })
        .collect()
}

//! The quests: each with how far it has come, on the tracker or off it, dropped
//! where it is asked for twice.

use super::pane::{FOOT, FOOT_BUTTON, Pane};
use super::Act;
use crate::skin::paint::{DIM, GOLD, WHITE};
use net::session::TrackedQuest;

#[derive(Default)]
pub struct Quests {
    pub top: i32,
    pub most: i32,
    /// how many lines there were
    pub lines: i32,
}

enum Line {
    Head(usize),
    /// a step's words, how far along it is (on its first line), its ink
    Words(String, String, [f32; 4]),
    /// a step that says nothing more
    Gap,
}

const LINE: f32 = 13.0;
/// Round the words on the sheet.
const IN: f32 = 9.0;

/// The inks, of the parchment's and of the flat theme's.
pub(super) struct Inks {
    pub(super) name: [f32; 4],
    pub(super) words: [f32; 4],
    pub(super) faint: [f32; 4],
    pub(super) done: [f32; 4],
}

pub(super) fn inks() -> Inks {
    if crate::skin::stone::on() {
        Inks { name: [0.46, 0.09, 0.05, 1.0], words: [0.15, 0.10, 0.05, 1.0], faint: [0.38, 0.28, 0.16, 1.0], done: [0.10, 0.33, 0.12, 1.0] }
    } else {
        Inks { name: GOLD, words: WHITE, faint: DIM, done: [0.50, 0.90, 0.55, 1.0] }
    }
}

impl Quests {
    /// `titles`: the journal's; `progress`: what the server says of the same ones,
    /// where it does.
    pub fn draw(&mut self, p: &mut Pane, titles: &[String], progress: &[TrackedQuest], tracked: &dyn Fn(&str) -> bool) {
        let ink = inks();
        let foot = if progress.is_empty() { 0.0 } else { FOOT };
        let sheet = [0.0, 0.0, p.w, p.h - foot];
        p.parchment(sheet);
        let mut lines = Vec::new();
        for (i, t) in titles.iter().enumerate() {
            lines.push(Line::Head(i));
            let q = progress.get(i);
            // the journal's words where they say more than the name
            if q.is_none_or(|q| q.name.trim() != t.trim()) {
                for l in p.wrap(0.56, t, p.w - 2.0 * IN - 24.0) {
                    lines.push(Line::Words(l, String::new(), ink.words));
                }
            }
            for g in q.map_or(&[][..], |q| &q.goals) {
                let done = g.need > 0 && g.have >= g.need;
                let far = if g.need > 0 { format!("{} / {}", g.have, g.need) } else { String::new() };
                let c = if done { ink.done } else { ink.words };
                for (k, l) in p.wrap(0.56, &g.text, p.w - 2.0 * IN - 52.0).into_iter().enumerate() {
                    lines.push(Line::Words(l, if k == 0 { far.clone() } else { String::new() }, c));
                }
            }
            lines.push(Line::Gap);
        }
        lines.pop();
        self.lines = lines.len() as i32;
        let rows = ((sheet[3] - 2.0 * IN + 3.0) / LINE).floor().max(1.0) as i32;
        self.most = (self.lines - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let right = p.w - IN - if self.most > 0 { 4.0 } else { 0.0 };
        for (r, l) in lines.iter().skip(self.top as usize).take(rows as usize).enumerate() {
            let y = IN - 1.0 + r as f32 * LINE;
            match l {
                Line::Head(i) => {
                    let q = progress.get(*i);
                    let name = q.map_or("Quest", |q| q.name.as_str());
                    let at = [IN - 3.0, y, right - IN + 5.0, LINE];
                    let on = p.on(at);
                    p.hit(at, Act::Quest(*i));
                    let mut x = IN;
                    // the box: on the HUD's scroll
                    if let Some(q) = q {
                        let r = [at[0], y, 15.0, LINE];
                        let lit = p.on(r);
                        if crate::skin::stone::on() {
                            let (b, c) = ([IN, y + 2.4, 8.0, 8.0], if lit { ink.name } else { ink.faint });
                            for e in [[b[0], b[1], b[2], 0.8], [b[0], b[1] + b[3] - 0.8, b[2], 0.8], [b[0], b[1], 0.8, b[3]], [b[0] + b[2] - 0.8, b[1], 0.8, b[3]]] {
                                p.rect(e, c);
                            }
                            if tracked(&q.name) {
                                let t = |u: f32, v: f32| [b[0] + 8.0 * u, b[1] + 8.0 * v];
                                p.poly([t(0.12, 0.46), t(0.30, 0.34), t(0.50, 0.62), t(0.42, 0.92)], ink.name);
                                p.poly([t(0.42, 0.92), t(0.40, 0.60), t(0.92, -0.18), t(1.08, -0.02)], ink.name);
                            }
                        } else {
                            p.tick(IN, y + 2.4, 8.0, tracked(&q.name), lit);
                        }
                        p.hit(r, Act::Track(*i));
                        x += 12.5;
                    }
                    let drop = 30.0;
                    let s = p.fit_bold(0.62, name, right - x - if on { drop + 4.0 } else { 0.0 });
                    p.bold(x, y - 1.2, 0.62, ink.name, &s);
                    if on {
                        p.button([right - drop, y - 0.4, drop, LINE - 0.4], "Drop", false, Act::Drop(*i));
                    } else {
                        let w = p.bold_width(0.62, &s) + 6.0;
                        p.rect([x + w, y + LINE / 2.0, (right - x - w).max(0.0), 0.6], [ink.faint[0], ink.faint[1], ink.faint[2], 0.35]);
                    }
                }
                Line::Words(s, far, c) => {
                    p.text(IN + 13.0, y, 0.56, *c, s);
                    if !far.is_empty() {
                        p.right(right, y, 0.56, *c, far);
                    }
                }
                Line::Gap => {}
            }
        }
        if titles.is_empty() {
            for (i, s) in ["You have no quests.", "Talk to the people you meet."].into_iter().enumerate() {
                p.center(p.w / 2.0, sheet[3] * 0.36 + i as f32 * 13.0, 0.58, ink.faint, s);
            }
        }
        p.scroll(p.w - 8.0, IN - 1.0, sheet[3] - 2.0 * IN + 2.0, rows, self.lines, self.top);
        if foot > 0.0 {
            let on = progress.iter().filter(|q| tracked(&q.name)).count();
            let all = on == progress.len();
            let y = p.h - FOOT_BUTTON;
            p.buttons(y, &[], &[(if all { "Hide All" } else { "Show All" }.to_string(), on == 0, Some(Act::TrackAll(!all)))]);
            let s = if on == 0 { "None on your screen's scroll".to_string() } else { format!("{on} of {} on your screen", progress.len()) };
            let s = p.fit(0.54, &s, p.w - 66.0);
            p.text(1.0, y + 2.0, 0.54, if on == 0 { GOLD } else { DIM }, &s);
        }
    }

    /// As tall as what there is, until it is sized.
    pub fn room(&self) -> [f32; 2] {
        [236.0, (self.lines.max(5) as f32 * LINE + 2.0 * IN + 4.0 + FOOT).min(250.0)]
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }
}

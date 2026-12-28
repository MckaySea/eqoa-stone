//! Find a Guild as a pop-up (`guildfinder` has the list and what is asked of the server;
//! its own page is ten at a time): the guilds looking for members, found by a word and
//! sorted by a heading, and beside them the notice the one chosen has put up. An officer
//! has a second tab: who has applied, and the guild's own notice, which is written there.

use super::pane::{FOOT, FOOT_BUTTON, HEAD, LINE, Pane, TAB};
use super::quests::{Inks, inks};
use super::Act;
use crate::extras::field::Field;
use crate::guildfinder::{Applicant, Finder, FinderUp, Guild, IN_GUILD, OFFICER};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a guild, by its row; someone who applied, by theirs
    Pick(usize),
    One(usize),
    /// the chosen guild asked to take the player, and that taken back
    Apply,
    TakeBack,
    /// the chosen applicant's
    Accept,
    TurnDown,
    Message,
    /// the guild's notice taken up to write in, kept, and left as it was
    Edit,
    Save,
    Cancel,
    /// applications taken, or not
    Open,
    Refresh,
}

/// The longest notice (the server's), and how many letters are left before it is said.
pub const NOTICE_MOST: usize = 200;
const NEAR_FULL: usize = 40;

const ROW: f32 = 16.5;
/// Round the words on the sheet.
const IN: f32 = 10.0;
const WORDS: f32 = 12.6;
/// An answer not here by then is not waited for any more (ms).
const WAIT: i64 = 5000;

pub struct Guilds {
    pub field: Field,
    /// the guild's notice as it is written
    pub note: Field,
    pub editing: bool,
    /// 0 the guilds, 1 the player's own
    pub tab: usize,
    /// to its own tab, once it is known to have one
    pub own_first: bool,
    pub top: i32,
    pub most: i32,
    pub sort: usize,
    pub down: bool,
    /// the guild chosen, and the applicant
    pub guild: Option<u32>,
    pub one: Option<u32>,
    /// something was asked, when; until the list comes again
    pub asked: Option<i64>,
    /// as drawn: the guilds' ids in the list's order, and the applicants'
    pub shown: Vec<u32>,
}

impl Default for Guilds {
    fn default() -> Self {
        // the ones with the most people on first
        Guilds { field: Field::default(), note: Field { most: NOTICE_MOST, ..Default::default() }, editing: false, tab: 0, own_first: false, top: 0, most: 0, sort: 2, down: true, guild: None, one: None, asked: None, shown: Vec::new() }
    }
}

/// What the window is drawn from.
pub struct Said<'a> {
    pub list: &'a Finder,
    /// this server keeps such a list
    pub offered: bool,
    pub now: i64,
}

impl Guilds {
    /// Put away: as it first was, but for its order.
    pub fn rest(&mut self) {
        *self = Guilds { sort: self.sort, down: self.down, ..Default::default() };
    }

    pub fn go(&mut self, tab: usize) {
        if tab != self.tab {
            (self.tab, self.top) = (tab, 0);
            self.cancel();
            self.field.active = false;
        }
    }

    /// The line typed in now: the notice's while it is written, else the search's.
    pub fn line(&mut self) -> &mut Field {
        if self.editing { &mut self.note } else { &mut self.field }
    }

    pub fn typing(&self) -> bool {
        if self.editing { self.note.active } else { self.field.active }
    }

    pub fn edit(&mut self, list: &Finder) {
        self.editing = true;
        self.field.active = false;
        self.note.text = list.head.message.chars().take(NOTICE_MOST).collect();
        self.note.active = true;
    }

    pub fn cancel(&mut self) {
        self.editing = false;
        self.note.clear();
    }

    pub fn sort_by(&mut self, n: usize) {
        // a number's largest first
        (self.sort, self.down) = if self.sort == n { (n, !self.down) } else { (n, matches!(n, 1 | 2)) };
        self.top = 0;
    }

    /// Something asked for is still on its way.
    pub fn busy(&self, now: i64) -> bool {
        self.asked.is_some_and(|t| (0..WAIT).contains(&(now - t)))
    }

    /// The guilds that have the words typed in their name, their leader's or their
    /// notice, in order.
    pub fn sorted<'a>(&self, list: &'a Finder) -> Vec<&'a Guild> {
        let mut v: Vec<&Guild> = list.guilds.iter().filter(|g| self.field.keeps(&format!("{} {} {}", g.name, g.leader, g.message))).collect();
        v.sort_by(|a, b| {
            let name = a.name.to_lowercase().cmp(&b.name.to_lowercase());
            let by = match self.sort {
                1 => a.members.cmp(&b.members),
                2 => a.online.cmp(&b.online),
                3 => a.leader.to_lowercase().cmp(&b.leader.to_lowercase()),
                _ => name,
            };
            (if self.down { by.reverse() } else { by }).then(name)
        });
        v
    }

    /// The guild chosen, if it is still on the list; the applicant.
    pub fn chosen<'a>(&self, list: &'a Finder) -> Option<&'a Guild> {
        list.guilds.iter().find(|g| Some(g.id) == self.guild)
    }

    pub fn applicant<'a>(&self, list: &'a Finder) -> Option<&'a Applicant> {
        list.applicants.iter().find(|a| Some(a.id) == self.one)
    }

    /// What applying to the chosen guild, or taking it back, asks; none where the
    /// player may not.
    pub fn deed(&self, list: &Finder) -> Option<FinderUp> {
        let g = self.chosen(list)?;
        if g.applied {
            Some(FinderUp::Unapply(g.id))
        } else {
            (list.head.standing & IN_GUILD == 0).then_some(FinderUp::Apply(g.id))
        }
    }

    /// The next one chosen, `d` on.
    pub fn step(&mut self, d: i32) {
        let n = self.shown.len() as i32;
        if n == 0 {
            return;
        }
        let of = if self.tab == 1 { self.one } else { self.guild };
        let at = self.shown.iter().position(|&i| Some(i) == of).map_or(if d > 0 { -1 } else { n }, |i| i as i32);
        let to = (at + d).clamp(0, n - 1);
        let id = Some(self.shown[to as usize]);
        if self.tab == 1 { self.one = id } else { self.guild = id }
        let rows = n - self.most;
        self.top = self.top.clamp((to - rows + 1).max(0), to).min(self.most);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        let officer = s.list.head.standing & OFFICER != 0;
        if officer && std::mem::take(&mut self.own_first) {
            self.go(1);
        }
        if !officer && self.tab == 1 {
            self.go(0);
        }
        let mut y = 0.0;
        if officer {
            let n = s.list.applicants.len();
            let own = if n > 0 { format!("Our Guild ({n})") } else { "Our Guild".to_string() };
            // on a course of their own, a line under them
            p.tabs(0.0, p.w, &["Looking for Members".to_string(), own], self.tab);
            p.rule(0.0, TAB, p.w);
            y = TAB + 6.0;
        }
        let foot = p.h - FOOT_BUTTON;
        let side = (p.w * 0.40).clamp(150.0, 232.0);
        let left = p.w - side - 9.0;
        let h = p.h - FOOT - y;
        if self.tab == 1 {
            self.applicants(&mut p.part([0.0, y, left, h]), s);
            self.ours(&mut p.part([left + 9.0, y, side, h]), s);
        } else {
            self.guilds(&mut p.part([0.0, y, left, h]), s);
            self.notice(&mut p.part([left + 9.0, y, side, h]), s);
        }
        self.foot(p, foot, s);
    }

    /// The list's rows: where each is, and which it is.
    fn rows(&mut self, p: &mut Pane, well: [f32; 4], n: usize) -> (Vec<(usize, [f32; 4])>, f32) {
        p.well(well);
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / ROW).floor().max(1.0) as i32;
        self.most = (n as i32 - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let side = if self.most > 0 { 7.0 } else { 1.0 };
        let at = (self.top..(n as i32).min(self.top + rows)).enumerate().map(|(r, i)| (i as usize, [1.5, y0 + r as f32 * ROW, p.w - 2.0 - side, ROW])).collect();
        p.scroll(p.w - 5.5, y0, room, rows, n as i32, self.top);
        (at, side)
    }

    fn guilds(&mut self, p: &mut Pane, s: &Said) {
        p.field(&mut self.field, [0.0, 0.0, p.w, LINE], "Search guilds", s.now);
        let all = self.sorted(s.list);
        self.shown = all.iter().map(|g| g.id).collect();
        // one is always chosen, so there is a notice to read
        if self.guild.is_none_or(|id| !self.shown.contains(&id)) {
            self.guild = self.shown.first().copied();
        }
        let y = LINE + 4.0;
        // (the leader is on the notice, where there is no room for them here)
        let (size, here, who) = (57.0, 50.0, if p.w < 262.0 { 0.0 } else { p.w * 0.25 });
        let first = p.w - size - here - who;
        let cols = [("Guild", 0.0, first), ("\tMembers", first, size), ("\tOnline", first + size, here), ("Leader", first + size + here, who)];
        p.heads([0.0, y, p.w, HEAD], &cols[..if who > 0.0 { 4 } else { 3 }], self.sort, self.down);
        let well = [0.0, y + HEAD, p.w, p.h - y - HEAD];
        let (rows, side) = self.rows(p, well, all.len());
        for (i, at) in rows {
            let (g, ry) = (all[i], at[1]);
            let chosen = Some(g.id) == self.guild;
            let on = p.row(at, i, chosen);
            let mut x1 = first - 5.0;
            if g.applied {
                // asked already
                check(p, x1 - 8.5, ry + 4.2, [0.52, 0.86, 0.54, 1.0]);
                x1 -= 13.0;
            }
            let name = p.fit(0.57, &g.name, x1 - 6.5);
            p.text(6.5, ry + 1.7, 0.57, if on || chosen { GOLD } else { WHITE }, &name);
            p.right(cols[2].1 - 5.0, ry + 2.0, 0.54, DIM, &g.members.to_string());
            let some = [0.52, 0.86, 0.54, 1.0];
            p.right(first + size + here - 5.0 - if who > 0.0 { 0.0 } else { side - 1.0 }, ry + 2.0, 0.54, if g.online > 0 { some } else { DIM }, &g.online.to_string());
            if who > 0.0 {
                let leader = p.fit(0.54, &g.leader, p.w - side - cols[3].1 - 9.0);
                p.text(cols[3].1 + 5.0, ry + 2.0, 0.54, DIM, &leader);
            }
            p.hit(at, Act::Guild(Do::Pick(i)));
        }
        if all.is_empty() {
            p.empty(well, if !s.offered {
                "This server does not keep a list of guilds."
            } else if self.field.on() {
                "No guild with that in its name or notice."
            } else if s.list.waiting {
                "Asking who is looking..."
            } else {
                "No guild is looking for members yet."
            });
        }
    }

    /// The chosen guild's notice, on its sheet.
    fn notice(&self, p: &mut Pane, s: &Said) {
        let ink = inks();
        let sheet = [0.0, 0.0, p.w, p.h];
        p.parchment(sheet);
        let Some(g) = self.chosen(s.list) else {
            p.center(p.w / 2.0, p.h * 0.40, 0.56, ink.faint, "No notice to read");
            return;
        };
        let mut y = heading(p, &g.name, &ink);
        let led = p.fit(0.54, &format!("Led by {}", g.leader), p.w - 2.0 * IN);
        p.text(IN, y, 0.54, ink.faint, &led);
        let n = |k: i64| if k == 1 { "1 member".to_string() } else { format!("{k} members") };
        p.text(IN, y + 12.0, 0.54, ink.faint, &format!("{}, {} online", n(g.members), g.online));
        y += 27.0;
        line(p, y, &ink);
        y += 5.0;
        let foot = if g.applied { 20.0 } else { 4.0 };
        let said = if g.message.trim().is_empty() { ("They have not written a notice.", ink.faint) } else { (g.message.trim(), ink.words) };
        body(p, y, p.h - foot, said.0, said.1);
        if g.applied {
            let y = p.h - 19.0;
            check(p, IN, y + 2.6, ink.done);
            let w = p.fit(0.54, "You applied. They will answer.", p.w - 2.0 * IN - 12.0);
            p.text(IN + 12.0, y, 0.54, ink.done, &w);
        }
    }

    fn applicants(&mut self, p: &mut Pane, s: &Said) {
        let all = &s.list.applicants;
        self.shown = all.iter().map(|a| a.id).collect();
        if self.one.is_none_or(|id| !self.shown.contains(&id)) {
            self.one = self.shown.first().copied();
        }
        let (lv, class, race, when) = (24.0, p.w * 0.245, p.w * 0.175, p.w * 0.235);
        let first = p.w - lv - class - race - when;
        let cols = [("Name", 0.0, first), ("\tLv", first, lv), ("Class", first + lv, class), ("Race", first + lv + class, race), ("Applied", first + lv + class + race, when)];
        // (the server's order, the first to ask first)
        p.heads([0.0, 0.0, p.w, HEAD], &cols, usize::MAX, false);
        let well = [0.0, HEAD, p.w, p.h - HEAD];
        let (rows, side) = self.rows(p, well, all.len());
        for (i, at) in rows {
            let (a, ry) = (&all[i], at[1]);
            let chosen = Some(a.id) == self.one;
            let on = p.row(at, i, chosen);
            p.shape(Shape::Round, [6.0, ry + 5.7, 5.0, 5.0], 2.5, [0.0, 0.0, 0.0, 0.8]);
            p.shape(Shape::Round, [6.7, ry + 6.4, 3.6, 3.6], 1.8, if a.online { [0.35, 0.85, 0.40, 1.0] } else { [0.34, 0.34, 0.33, 1.0] });
            let name = p.fit(0.57, &a.name, first - 18.0);
            p.text(14.0, ry + 1.7, 0.57, if on || chosen { GOLD } else if a.online { WHITE } else { [0.62, 0.61, 0.58, 1.0] }, &name);
            p.right(cols[2].1 - 5.0, ry + 2.0, 0.54, DIM, &a.level.to_string());
            for (k, word) in [(2, &a.class), (3, &a.race), (4, &a.ago)] {
                let (_, x, w) = cols[k];
                let w = p.fit(0.54, word, w - 7.0 - if k == 4 { side - 1.0 } else { 0.0 });
                p.text(x + 5.0, ry + 2.0, 0.54, DIM, &w);
            }
            p.hit(at, Act::Guild(Do::One(i)));
        }
        if all.is_empty() {
            p.empty(well, if s.list.waiting {
                "Asking who has applied..."
            } else if s.list.head.closed {
                "Your guild is not taking applications."
            } else {
                "No one has applied yet."
            });
        }
    }

    /// The guild's own notice: as it stands, or as it is written; and whether it takes
    /// applications.
    fn ours(&mut self, p: &mut Pane, s: &Said) {
        let ink = inks();
        let head = &s.list.head;
        let under = FOOT_BUTTON + 20.0;
        let sheet = [0.0, 0.0, p.w, p.h - under];
        p.parchment(sheet);
        let y = heading(p, if head.own.trim().is_empty() { "Your guild" } else { &head.own }, &ink) + 3.0;
        line(p, y, &ink);
        let y = y + 5.0;
        let end = sheet[3] - 4.0;
        if self.editing {
            let left = NOTICE_MOST.saturating_sub(self.note.text.chars().count());
            let end = if left <= NEAR_FULL { end - 12.0 } else { end };
            let at = [IN - 4.0, y - 2.0, p.w - 2.0 * IN + 8.0, end - y + 2.0];
            if self.note.active {
                // the light the caret is in
                p.rect(at, [1.0, 1.0, 1.0, if crate::skin::stone::on() { 0.16 } else { 0.05 }]);
            }
            if self.note.text.is_empty() && !self.note.active {
                body(p, y, end, "Say who you are looking for...", ink.faint);
            } else {
                self.written(p, y, end, &ink, s.now);
            }
            p.hit(at, Act::Field);
            if left <= NEAR_FULL {
                p.right(p.w - IN, sheet[3] - 15.0, 0.46, if left == 0 { ink.name } else { ink.faint }, &format!("{left} left"));
            }
        } else {
            let said = if head.message.trim().is_empty() { ("Nothing yet. Say who you are looking for, and when you play.", ink.faint) } else { (head.message.trim(), ink.words) };
            body(p, y, end, said.0, said.1);
        }
        // taking applications, or not
        let ty = sheet[3] + 4.0;
        let at = [0.0, ty, p.w, 14.0];
        let lit = p.on(at);
        p.tick(1.0, ty + 2.0, 9.6, !head.closed, lit);
        let word = p.fit(0.55, "Taking applications", p.w - 18.0);
        p.text(15.5, ty + 0.9, 0.55, if lit { GOLD } else { WHITE }, &word);
        if !self.busy(s.now) {
            p.hit(at, Act::Guild(Do::Open));
        }
        let by = p.h - FOOT_BUTTON;
        if self.editing {
            let half = (p.w - 4.0) / 2.0;
            let changed = self.note.text.trim() != head.message.trim();
            if changed && !self.busy(s.now) {
                p.button([0.0, by, half, FOOT_BUTTON], "Save", true, Act::Guild(Do::Save));
            } else {
                p.idle([0.0, by, half, FOOT_BUTTON], "Save");
            }
            p.button([half + 4.0, by, half, FOOT_BUTTON], "Cancel", false, Act::Guild(Do::Cancel));
        } else {
            p.button([0.0, by, p.w, FOOT_BUTTON], if head.message.trim().is_empty() { "Write a Notice" } else { "Edit Notice" }, head.message.trim().is_empty(), Act::Guild(Do::Edit));
        }
    }

    /// The notice as it is typed: its end shown where there is not room for all, and the
    /// caret after it.
    fn written(&self, p: &mut Pane, y: f32, end: f32, ink: &Inks, now: i64) {
        let mut lines = p.wrap(0.56, &self.note.text, p.w - 2.0 * IN);
        // (a space at the end is not lost with the line)
        if self.note.text.ends_with(' ') && let Some(l) = lines.last_mut() {
            l.push(' ');
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        let rows = ((end - y) / WORDS).floor().max(1.0) as usize;
        let from = lines.len().saturating_sub(rows);
        for (r, l) in lines[from..].iter().enumerate() {
            p.text(IN, y + r as f32 * WORDS, 0.56, ink.words, l);
        }
        if self.note.active && now.rem_euclid(1000) < 560 {
            let r = lines.len() - 1 - from;
            let x = IN + lines.last().map_or(0.0, |l| p.width(0.56, l)) + 0.8;
            p.rect([x.min(p.w - IN + 3.0), y + r as f32 * WORDS + 1.6, 0.9, WORDS - 3.0], ink.name);
        }
    }

    fn foot(&self, p: &mut Pane, y: f32, s: &Said) {
        let busy = self.busy(s.now);
        let b = |w: &str, first: bool, may: bool, d: Do| (w.to_string(), first, (may && !busy).then_some(Act::Guild(d)));
        let again = [b("Refresh", false, s.offered, Do::Refresh)];
        if self.tab == 1 {
            let one = self.applicant(s.list);
            let some = one.is_some();
            p.buttons(y, &[b("Accept", some, some, Do::Accept), b("Turn Down", false, some, Do::TurnDown), b("Message", false, one.is_some_and(|a| a.online), Do::Message)], &again);
            return;
        }
        let member = s.list.head.standing & IN_GUILD != 0;
        match self.chosen(s.list) {
            Some(g) if g.applied => p.buttons(y, &[b("Take Back Application", false, true, Do::TakeBack)], &again),
            Some(_) if !member => p.buttons(y, &[b("Apply to Join", true, true, Do::Apply)], &again),
            _ => {
                p.buttons(y, &[], &again);
                if member {
                    let own = if s.list.head.own.trim().is_empty() { "You are in a guild already.".to_string() } else { format!("You are in {}.", s.list.head.own.trim()) };
                    let w = p.fit(0.54, &own, p.w - 70.0);
                    p.text(1.0, y + 2.0, 0.54, DIM, &w);
                }
            }
        }
    }
}

/// A name across the top of a sheet, over two lines where it needs them; what is under it.
fn heading(p: &mut Pane, name: &str, ink: &Inks) -> f32 {
    let w = p.w - 2.0 * IN;
    let mut lines = super::pane::wrap(name.trim(), w, |s| p.bold_width(0.72, s));
    if lines.len() > 2 {
        let rest = lines.split_off(1).join(" ");
        lines.push(rest);
    }
    let mut y = 7.0;
    for l in &lines {
        let s = p.fit_bold(0.72, l, w);
        p.bold(IN, y, 0.72, ink.name, &s);
        y += 15.0;
    }
    y + 1.0
}

fn line(p: &mut Pane, y: f32, ink: &Inks) {
    p.rect([IN, y, p.w - 2.0 * IN, 0.7], [ink.faint[0], ink.faint[1], ink.faint[2], 0.45]);
}

/// Words down to `end`, the last line cut where there are more.
fn body(p: &mut Pane, y: f32, end: f32, s: &str, c: [f32; 4]) {
    let w = p.w - 2.0 * IN;
    let lines = p.wrap(0.56, s, w);
    let rows = ((end - y) / WORDS).floor().max(1.0) as usize;
    for (r, l) in lines.iter().take(rows).enumerate() {
        let cut = r + 1 == rows && lines.len() > rows;
        let l = if cut { p.fit(0.56, &format!("{l} {}", lines[r + 1..].join(" ")), w) } else { l.clone() };
        p.text(IN, y + r as f32 * WORDS, 0.56, c, &l);
    }
}

/// A tick in ink.
pub fn check(p: &mut Pane, x: f32, y: f32, c: [f32; 4]) {
    let t = |u: f32, v: f32| [x + 8.0 * u, y + 8.0 * v];
    p.poly([t(0.02, 0.50), t(0.18, 0.36), t(0.42, 0.62), t(0.36, 0.94)], c);
    p.poly([t(0.36, 0.94), t(0.34, 0.62), t(0.88, 0.02), t(1.02, 0.18)], c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guildfinder::Head;

    fn guild(id: u32, name: &str, members: i64, online: i64, applied: bool) -> Guild {
        Guild { id, name: name.into(), members, online, leader: "Dab".into(), message: format!("{name} raids"), applied }
    }

    fn list(standing: u8) -> Finder {
        let mut l = Finder::default();
        l.head = Head { standing, own: "Ours".into(), message: "Come play".into(), closed: false };
        l.guilds = vec![guild(1, "Beta", 9, 1, false), guild(2, "alpha", 5, 4, true), guild(3, "Gamma", 30, 0, false)];
        l
    }

    fn names(g: &Guilds, l: &Finder) -> Vec<String> {
        g.sorted(l).iter().map(|g| g.name.clone()).collect()
    }

    /// The most people on first, a heading's order and the other way about, and the words
    /// typed looked for in the notices too.
    #[test]
    fn the_liveliest_guild_is_first() {
        let (mut g, l) = (Guilds::default(), list(0));
        assert_eq!(names(&g, &l), ["alpha", "Beta", "Gamma"]);
        g.sort_by(1);
        assert_eq!(names(&g, &l), ["Gamma", "Beta", "alpha"]);
        g.sort_by(1);
        assert_eq!(names(&g, &l), ["alpha", "Beta", "Gamma"]);
        g.sort_by(0);
        assert_eq!(names(&g, &l), ["alpha", "Beta", "Gamma"], "by name, whatever its capitals");
        g.field.text = "gamma raid".into();
        assert_eq!(names(&g, &l), ["Gamma"]);
        g.field.text = "dab".into();
        assert_eq!(names(&g, &l).len(), 3, "their leader");
    }

    /// Applying, and taking it back where that was done; nothing for one in a guild.
    #[test]
    fn what_may_be_asked_of_a_guild() {
        let mut g = Guilds::default();
        assert_eq!(g.deed(&list(0)), None, "none chosen");
        g.guild = Some(1);
        assert_eq!(g.deed(&list(0)), Some(FinderUp::Apply(1)));
        assert_eq!(g.deed(&list(IN_GUILD)), None);
        g.guild = Some(2);
        assert_eq!(g.deed(&list(0)), Some(FinderUp::Unapply(2)));
        g.guild = Some(9);
        assert_eq!(g.deed(&list(0)), None, "off the list since");
    }

    /// The notice is written from what it was, to the server's length and no further, and
    /// let go of it is the search's line again.
    #[test]
    fn the_notice_is_written_and_let_go() {
        use crate::extras::field::Typed;
        let (mut g, l) = (Guilds { tab: 1, ..Default::default() }, list(IN_GUILD | OFFICER));
        assert!(!g.typing());
        g.edit(&l);
        assert!(g.typing() && g.line().text == "Come play");
        g.line().key(&Typed::Text(" ".to_string() + &"x".repeat(500)));
        assert_eq!(g.note.text.chars().count(), NOTICE_MOST);
        g.cancel();
        assert!(!g.typing() && g.note.text.is_empty() && g.note.most == NOTICE_MOST);
        g.edit(&l);
        g.go(0);
        assert!(!g.editing && g.tab == 0);
    }

    /// Something asked is waited for, but not for ever.
    #[test]
    fn an_answer_is_not_waited_for_for_ever() {
        let mut g = Guilds::default();
        assert!(!g.busy(100));
        g.asked = Some(100);
        assert!(g.busy(100) && g.busy(100 + WAIT - 1) && !g.busy(100 + WAIT));
    }

    #[test]
    fn the_arrows_go_down_the_list() {
        let mut g = Guilds { shown: vec![5, 6, 7], ..Default::default() };
        g.step(1);
        assert_eq!(g.guild, Some(5));
        g.step(1);
        g.step(1);
        g.step(1);
        assert_eq!(g.guild, Some(7));
        g.tab = 1;
        g.step(-1);
        assert_eq!((g.one, g.guild), (Some(7), Some(7)));
    }
}

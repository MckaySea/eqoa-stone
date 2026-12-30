//! The Group Finder as a pop-up (`groupfinder` has the lists and what is asked of the
//! server; its own page is a window in place of play): the groups that want someone, the
//! players looking for a group, and the player's own, set up at the left with who asks to
//! join it at the right. What can be done with a row is a button on it.

use super::pane::{FOOT, FOOT_BUTTON, HEAD, LINE, MUTED, Pane, TAB};
use super::Act;
use crate::extras::field::Field;
use crate::groupfinder::{ANY, Finder, FinderUp, Group, Listing, Looker, NOTE_MOST, ROLES, SEATS, Standing, seating};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// on the list of those looking or off it, and whether a group may take the player in
    /// at once
    Look,
    Auto,
    /// only the groups that would take the player
    Only,
    /// a row, by whose it is
    Pick(u32),
    Join(u32),
    TakeBack(u32),
    Invite(u32),
    LetIn(u32),
    TurnDown(u32),
    /// a tell to the one chosen, a group of one's own, the game's own search
    Message,
    Own,
    Search,
    /// a seat's list down, a role or a class in it picked, and its own ground
    Seat(usize),
    Role(usize),
    Class(i32),
    Card,
    Note,
    Level(usize),
    Step(usize, i32),
    Levels,
    AtOnce,
    List,
    Unlist,
}

/// The line typed in now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Line {
    #[default]
    Search,
    Note,
    Level(usize),
}

pub const FIND: usize = 0;
pub const PLAYERS: usize = 1;
pub const MINE: usize = 2;

const ROW: f32 = 19.0;
const ASKER: f32 = 27.0;
const SEAT_H: f32 = 56.0;
const PICK: f32 = 13.4;
/// Someone online, an ask that stands.
const GOOD: [f32; 4] = [0.52, 0.86, 0.54, 1.0];
/// The rows turned under the pointer: a press on them this soon after was for what was
/// there before (ms).
const SETTLE: i64 = 400;
/// A change to a listing that is up goes out this long after the last one (ms).
const AFTER: i64 = 600;

pub struct Grouper {
    pub tab: usize,
    pub field: Field,
    note: Field,
    num: Field,
    line: Line,
    /// auto join, as the player last had it for itself: on till it is turned off
    auto: bool,
    only: bool,
    pub top: i32,
    pub most: i32,
    /// what the list is sorted by, and which way (`first` until a heading is pressed)
    sort: usize,
    down: bool,
    chosen: Option<u32>,
    /// the rows as drawn last, and when they last changed by themselves
    rows: Vec<u32>,
    turned: bool,
    /// the words searched for then
    searched: String,
    moved: Option<i64>,
    /// the group as it is set up
    draft: Listing,
    /// its levels are the player's own choice, not those near its own
    levels: bool,
    seat: Option<usize>,
    /// a change that has not gone out yet, since when
    due: Option<i64>,
    /// the server was told the window is up
    pub told: bool,
}

impl Default for Grouper {
    fn default() -> Self {
        let note = Field { most: NOTE_MOST, ..Default::default() };
        Grouper { tab: FIND, field: Field::default(), note, num: Field::default(), line: Line::Search, auto: true, only: true, top: 0, most: 0, sort: first(FIND), down: false, chosen: None, rows: Vec::new(), turned: true, searched: String::new(), moved: None, draft: Listing::default(), levels: false, seat: None, due: None, told: false }
    }
}

/// What the window is drawn from.
pub struct Said<'a> {
    pub list: &'a Finder,
    /// this server has a finder
    pub offered: bool,
    pub level: i32,
    /// the classes, by number and name
    pub classes: &'a [(i32, String)],
    pub now: i64,
}

impl Said<'_> {
    fn class(&self, c: i32) -> &str {
        self.classes.iter().find(|k| k.0 == c).map_or("", |k| &k.1)
    }

    fn who(&self, level: u8, class: u8) -> String {
        format!("Level {level} {}", self.class(class.into()))
    }
}

/// What tab `tab` is sorted by as it comes up: the groups by their levels, the lowest
/// first; the players by how near they are to the player's own.
fn first(tab: usize) -> usize {
    if tab == FIND { 1 } else { usize::MAX }
}

/// In a group already, so there is none to join.
fn grouped(s: &Standing) -> bool {
    !s.mates.is_empty()
}

/// The levels a group takes, in words.
fn levels(min: u8, max: u8) -> String {
    match (min, max) {
        (..=1, 60..) => "Any".to_string(),
        (a, b) if a == b => a.to_string(),
        (a, b) => format!("{a} - {b}"),
    }
}

impl Grouper {
    /// Brought up: on the player's own group where there is one to see to, else on those
    /// looking for someone.
    pub fn open(&mut self, f: &Finder, range: (i32, i32)) {
        let s = &f.standing;
        self.go(if !s.asking.is_empty() || s.listed.is_some() || grouped(s) && s.may { MINE } else { FIND });
        (self.chosen, self.moved) = (None, None);
        self.take(f, range);
    }

    /// Put away: what the player set stays.
    pub fn rest(&mut self) {
        (self.seat, self.chosen, self.line, self.due) = (None, None, Line::Search, None);
        self.field = Field::default();
        self.num.clear();
        self.note.active = false;
        self.turn();
    }

    pub fn go(&mut self, tab: usize) {
        if tab != self.tab {
            (self.tab, self.sort, self.down, self.chosen, self.seat) = (tab, first(tab), false, None, None);
            self.field.clear();
        }
        self.turn();
    }

    /// Another part of a list, or another list, by the player's own hand.
    fn turn(&mut self) {
        (self.top, self.turned) = (0, true);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
        self.turned = true;
    }

    pub fn scroll_to(&mut self, top: i32) {
        self.top = top;
        self.turned = true;
    }

    pub fn sort_by(&mut self, n: usize) {
        (self.sort, self.down) = if self.sort == n { (n, !self.down) } else { (n, false) };
        self.turn();
    }

    /// The next row chosen, `d` on.
    pub fn step(&mut self, d: i32) {
        let n = self.rows.len() as i32;
        if n == 0 {
            return;
        }
        let at = self.rows.iter().position(|&i| Some(i) == self.chosen).map_or(if d > 0 { -1 } else { n }, |i| i as i32);
        let to = (at + d).clamp(0, n - 1);
        self.chosen = Some(self.rows[to as usize]);
        let rows = n - self.most;
        self.top = self.top.clamp((to - rows + 1).max(0), to).min(self.most.max(0));
        self.turned = true;
    }

    /// The line typed in now.
    pub fn field_now(&mut self) -> &mut Field {
        // (there is nothing to search on the player's own group)
        if self.tab == MINE && self.line == Line::Search {
            self.write();
        }
        match self.line {
            Line::Search => &mut self.field,
            Line::Note => &mut self.note,
            Line::Level(_) => &mut self.num,
        }
    }

    pub fn typing(&self) -> bool {
        self.field.active || self.note.active || self.num.active
    }

    /// The note taken up to write in.
    pub fn write(&mut self) {
        self.line = Line::Note;
        if !self.note.active {
            self.note.text = self.draft.note.clone();
        }
    }

    pub fn type_level(&mut self, n: usize) {
        self.line = Line::Level(n);
        self.num.clear();
    }

    /// Escape on a line: it is let go of, what it was for as it stood. False on the
    /// search's, which has its own.
    pub fn leave_line(&mut self) -> bool {
        match self.line {
            Line::Search => return false,
            Line::Note => self.note.text = self.draft.note.clone(),
            Line::Level(_) => self.num.text.clear(),
        }
        (self.note.active, self.num.active) = (false, false);
        true
    }

    /// A line let go of: what was typed in it taken.
    fn settle(&mut self, now: i64) {
        match self.line {
            Line::Note if !self.note.active => {
                self.line = Line::Search;
                let said: String = self.note.text.trim().chars().take(NOTE_MOST).collect();
                if said != self.draft.note {
                    self.draft.note = said;
                    self.due = Some(now - AFTER);
                }
            }
            Line::Level(n) if !self.num.active => {
                self.line = Line::Search;
                if let Ok(v) = self.num.text.trim().parse::<i32>() {
                    self.set_level(n, v, now);
                }
                self.num.clear();
            }
            _ => {}
        }
    }

    fn set_level(&mut self, n: usize, to: i32, now: i64) {
        let to = to.clamp(1, 60) as u8;
        let d = &mut self.draft;
        if n == 0 {
            (d.min, d.max) = (to, d.max.max(to));
        } else {
            (d.min, d.max) = (d.min.min(to), to);
        }
        (self.levels, self.due) = (true, Some(now));
    }

    pub fn step_level(&mut self, n: usize, d: i32, now: i64) {
        let at = if n == 0 { self.draft.min } else { self.draft.max };
        self.set_level(n, i32::from(at) + d, now);
    }

    fn every_level(&self) -> bool {
        (self.draft.min, self.draft.max) == (1, 60)
    }

    /// Any level, or from that those near the player's own.
    pub fn any_level(&mut self, range: (i32, i32), now: i64) {
        self.levels = !self.every_level();
        (self.draft.min, self.draft.max) = if self.levels { (1, 60) } else { (range.0 as u8, range.1 as u8) };
        self.due = Some(now);
    }

    pub fn at_once(&mut self, now: i64) {
        self.draft.at_once = !self.draft.at_once;
        self.due = Some(now);
    }

    pub fn only(&mut self) {
        self.only = !self.only;
        self.turn();
    }

    /// Auto join turned; what the server is told of it, on its list already.
    pub fn auto(&mut self, f: &Finder) -> Option<FinderUp> {
        self.auto = !self.auto;
        f.standing.looking.is_some().then_some(FinderUp::Look(self.auto))
    }

    pub fn look(&self, f: &Finder) -> FinderUp {
        if f.standing.looking.is_some() { FinderUp::LookOff } else { FinderUp::Look(self.auto) }
    }

    pub fn listing(&self) -> Listing {
        self.draft.clone()
    }

    // ---- a seat's list ----

    pub fn picking(&self) -> bool {
        self.seat.is_some()
    }

    /// Seat `n`'s list down, or up again; put away, what was picked goes out.
    pub fn pick(&mut self, n: Option<usize>, now: i64) {
        if self.seat.is_some() && self.due.is_some() {
            self.due = Some(now - AFTER);
        }
        self.seat = if self.seat == n { None } else { n };
    }

    pub fn role(&mut self, n: usize, now: i64) {
        if let (Some(i), Some(r)) = (self.seat, ROLES.get(n)) {
            self.draft.seats[i] = r.0;
            self.due = Some(now);
            self.pick(None, now);
        }
    }

    /// A class wanted there or not: the first in place of a role, the last one out
    /// anyone again.
    pub fn class(&mut self, c: i32, now: i64) {
        let Some(i) = self.seat else { return };
        let m = &mut self.draft.seats[i];
        let c = 1u32 << c.clamp(0, 14);
        *m = if ROLES.iter().any(|r| r.0 == *m) { c } else if *m == c { ANY } else { *m ^ c };
        self.due = Some(now);
    }

    // ---- what the server keeps ----

    /// What the server has is what is shown, but for what is being changed.
    pub fn take(&mut self, f: &Finder, range: (i32, i32)) {
        if let Some(a) = f.standing.looking {
            self.auto = a;
        }
        if self.seat.is_some() || self.due.is_some() || self.note.active || self.num.active {
            return;
        }
        if let Some(l) = &f.standing.listed {
            (self.draft, self.levels) = (l.clone(), true);
        } else if !self.levels {
            (self.draft.min, self.draft.max) = (range.0 as u8, range.1 as u8);
        }
    }

    /// A change to the listing that is up, once the player is done with it.
    pub fn owed(&mut self, f: &Finder, now: i64) -> Option<FinderUp> {
        if self.seat.is_some() || self.typing() || now - self.due? < AFTER {
            return None;
        }
        self.due = None;
        f.standing.listed.as_ref().filter(|l| **l != self.draft).map(|_| FinderUp::List(self.draft.clone()))
    }

    /// A press on a row counts: they have not just turned under it.
    pub fn steady(&self, now: i64) -> bool {
        self.moved.is_none_or(|at| !(0..SETTLE).contains(&(now - at)))
    }

    pub fn choose(&mut self, id: u32) {
        self.chosen = Some(id);
    }

    /// The name on row `id`, as the tab has it.
    pub fn name_of<'a>(&self, f: &'a Finder, id: u32) -> Option<&'a str> {
        match self.tab {
            FIND => f.groups.iter().find(|g| g.id == id).map(|g| g.name.as_str()),
            PLAYERS => f.players.iter().find(|l| l.id == id).map(|l| l.name.as_str()),
            _ => f.standing.asking.iter().find(|a| a.id == id).map(|a| a.name.as_str()),
        }
    }

    pub fn chosen_name<'a>(&self, f: &'a Finder) -> Option<&'a str> {
        self.name_of(f, self.chosen?)
    }

    /// What Enter does with the row chosen: join it, ask, invite. Never what would undo.
    pub fn deed(&self, f: &Finder) -> Option<FinderUp> {
        let id = self.chosen?;
        match self.tab {
            FIND => f.groups.iter().find(|g| g.id == id && g.fits && !g.asked && !grouped(&f.standing)).map(|g| FinderUp::Join(g.id)),
            PLAYERS => f.players.iter().find(|l| l.id == id && f.standing.may && !l.invited && !l.refused).map(|l| FinderUp::Invite(l.id)),
            _ => None,
        }
    }

    fn groups<'a>(&self, f: &'a Finder) -> Vec<&'a Group> {
        let mut v: Vec<&Group> = f.groups.iter().filter(|g| (!self.only || g.fits || g.asked) && self.field.keeps(&format!("{} {}", g.name, g.note))).collect();
        match self.sort {
            0 => v.sort_by_key(|g| g.name.to_lowercase()),
            1 => v.sort_by_key(|g| (g.min, g.max)),
            2 => v.sort_by_key(|g| (g.note.is_empty(), g.note.to_lowercase())),
            _ => {}
        }
        if self.down {
            v.reverse();
        }
        v
    }

    fn players<'a>(&self, s: &Said<'a>) -> Vec<&'a Looker> {
        let mut v: Vec<&Looker> = s.list.players.iter().filter(|l| self.field.keeps(&format!("{} {}", l.name, s.class(l.class.into())))).collect();
        match self.sort {
            0 => v.sort_by_key(|l| l.name.to_lowercase()),
            1 => v.sort_by_key(|l| l.level),
            2 => v.sort_by_key(|l| s.class(l.class.into()).to_lowercase()),
            3 => v.sort_by_key(|l| !l.auto),
            // the nearest in level first
            _ => v.sort_by_key(|l| (i32::from(l.level) - s.level).abs()),
        }
        if self.down {
            v.reverse();
        }
        v
    }

    // ---- drawn ----

    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        self.settle(s.now);
        let st = &s.list.standing;
        let count = |w: &str, n: usize| if n > 0 { format!("{w} ({n})") } else { w.to_string() };
        p.tabs(0.0, p.w, &["Find a Group".to_string(), count("Players", s.list.players.len()), count("My Group", st.asking.len())], self.tab);
        p.rule(0.0, TAB, p.w);
        let y = TAB + 7.0;
        if !s.offered {
            let at = [0.0, y, p.w, p.h - y];
            p.well(at);
            return p.empty(at, "This server does not have a Group Finder.");
        }
        match self.tab {
            FIND => self.draw_groups(p, y, s),
            PLAYERS => self.draw_players(p, y, s),
            _ if !st.may && st.listed.is_none() => self.draw_follower(p, y, s),
            _ => self.draw_mine(p, y, s),
        }
    }

    /// The rows' ids as drawn now: whether they turned by themselves.
    fn note_rows(&mut self, ids: Vec<u32>, now: i64) {
        // (what is typed narrows it: the player's own doing too)
        self.turned |= self.searched != self.field.text;
        if ids != self.rows && !self.turned {
            self.moved = Some(now);
        }
        self.turned = false;
        self.searched.clone_from(&self.field.text);
        if self.chosen.is_some_and(|c| !ids.contains(&c)) {
            self.chosen = None;
        }
        self.rows = ids;
    }

    /// A list's rows, each `h` high: which, and where.
    fn rows_in(&mut self, p: &mut Pane, well: [f32; 4], h: f32, n: usize) -> (Vec<(usize, [f32; 4])>, f32) {
        p.well(well);
        let (y0, room) = (well[1] + 1.4, well[3] - 2.8);
        let rows = (room / h).floor().max(1.0) as i32;
        self.most = (n as i32 - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let side = if self.most > 0 { 7.0 } else { 1.0 };
        let at = (self.top..(n as i32).min(self.top + rows)).enumerate().map(|(r, i)| (i as usize, [well[0] + 1.5, y0 + r as f32 * h, well[2] - 2.0 - side, h])).collect();
        p.scroll(well[0] + well[2] - 5.5, y0, room, rows, n as i32, self.top);
        (at, side)
    }

    /// Something to tick with its word beside it, from `x`: where it ends.
    fn tick(p: &mut Pane, x: f32, y: f32, on: bool, word: &str, d: Do) -> f32 {
        let w = 15.0 + p.width(0.55, word);
        let at = [x, y, w + 2.0, 14.0];
        let lit = p.on(at);
        p.tick(x + 1.0, y + 2.2, 9.6, on, lit);
        p.text(x + 15.0, y + 0.9, 0.55, if lit { GOLD } else { WHITE }, word);
        p.hit(at, Act::Finder(d));
        x + w
    }

    fn draw_groups(&mut self, p: &mut Pane, y: f32, s: &Said) {
        let st = &s.list.standing;
        // the player's own word that it looks for one
        let mut y = y;
        let mut x = 0.0;
        let (said, good) = if st.looking.is_some() {
            (if self.auto { "You are listed. The first group that fits takes you in." } else { "You are listed. Groups can invite you." }, true)
        } else if st.listed.is_some() {
            ("Your group is listed. Players can find it.", true)
        } else if grouped(st) {
            ("You are in a group. Leave it to join another.", false)
        } else if self.auto {
            ("The first group that fits will take you in.", false)
        } else {
            ("Get listed, and groups can invite you.", false)
        };
        if st.alone() {
            p.button([0.0, y, 106.0, 17.0], if st.looking.is_some() { "Stop Looking" } else { "Look for a Group" }, st.looking.is_none(), Act::Finder(Do::Look));
            x = Self::tick(p, 115.0, y + 1.4, self.auto, "Auto join", Do::Auto) + 12.0;
        }
        if good {
            p.shape(Shape::Round, [x, y + 5.8, 5.4, 5.4], 2.7, [0.0, 0.0, 0.0, 0.8]);
            p.shape(Shape::Round, [x + 0.8, y + 6.6, 3.8, 3.8], 1.9, GOOD);
            x += 9.0;
        }
        let word = p.fit(0.54, said, p.w - x);
        p.text(x, y + 2.4, 0.54, if good { GOOD } else { DIM }, &word);
        y += 22.0;
        p.rule(0.0, y, p.w);
        y += 6.0;
        let only = 15.0 + p.width(0.55, "Only ones I can join") + 4.0;
        p.field(&mut self.field, [0.0, y, p.w - only - 6.0, LINE], "Search groups", s.now);
        Self::tick(p, p.w - only, y + 0.6, self.only, "Only ones I can join", Do::Only);
        y += LINE + 4.0;
        let all = self.groups(s.list);
        self.note_rows(all.iter().map(|g| g.id).collect(), s.now);
        let (lead, lv) = ((p.w * 0.25).clamp(84.0, 130.0), 54.0);
        let cols = [("Leader", 0.0, lead), ("Levels", lead, lv), ("Note", lead + lv, p.w - lead - lv)];
        p.heads([0.0, y, p.w, HEAD], &cols, self.sort, self.down);
        let foot = p.h - FOOT_BUTTON;
        let well = [0.0, y + HEAD, p.w, p.h - FOOT - y - HEAD];
        let (rows, side) = self.rows_in(p, well, ROW, all.len());
        for (i, at) in rows {
            let (g, ry) = (all[i], at[1]);
            let chosen = self.chosen == Some(g.id);
            let on = p.row(at, i, chosen);
            p.hit(at, Act::Finder(Do::Pick(g.id)));
            let ty = ry + ROW / 2.0 - 6.5;
            let name = p.fit(0.57, &g.name, lead - 10.0);
            p.text(6.5, ty, 0.57, if on || chosen { GOLD } else { WHITE }, &name);
            p.text(lead + 5.0, ty + 0.3, 0.54, DIM, &levels(g.min, g.max));
            let b = [p.w - side - 52.0, ry + 2.3, 49.0, ROW - 4.6];
            let end = if g.asked {
                p.button(b, "Cancel", false, Act::Finder(Do::TakeBack(g.id)));
                b[0]
            } else if grouped(st) {
                p.w - side
            } else if g.fits {
                p.button(b, if g.at_once { "Join" } else { "Ask" }, true, Act::Finder(Do::Join(g.id)));
                b[0]
            } else {
                let why = if (i32::from(g.min)..=i32::from(g.max)).contains(&s.level) { "Not your class" } else { "Not your level" };
                p.right(p.w - side - 4.0, ty + 0.8, 0.50, MUTED, why);
                p.w - side - 4.0 - p.width(0.50, why)
            };
            let note = p.fit(0.54, &g.note, end - lead - lv - 10.0);
            p.text(lead + lv + 5.0, ty + 0.3, 0.54, if on { WHITE } else { DIM }, &note);
        }
        if all.is_empty() {
            let more = s.list.groups.len();
            let said = if s.list.waiting {
                "Asking who needs someone...".to_string()
            } else if self.field.on() {
                "No group with that in its leader's name or its note.".to_string()
            } else if more == 1 {
                "The one group looking wants another class or level.".to_string()
            } else if more > 1 {
                format!("The {more} groups looking want other classes or levels.")
            } else {
                "No group is looking for anyone yet.".to_string()
            };
            p.empty(well, &said);
        }
        self.foot(p, foot, s);
    }

    fn draw_players(&mut self, p: &mut Pane, y: f32, s: &Said) {
        let st = &s.list.standing;
        let mut y = y;
        p.field(&mut self.field, [0.0, y, p.w, LINE], "Search players", s.now);
        y += LINE + 4.0;
        let all = self.players(s);
        self.note_rows(all.iter().map(|l| l.id).collect(), s.now);
        let name = (p.w * 0.34).clamp(120.0, 190.0);
        let (lv, auto, last) = (28.0, 52.0, 62.0);
        let class = p.w - name - lv - auto - last;
        let cols = [("Name", 0.0, name), ("\tLv", name, lv), ("Class", name + lv, class), ("Auto join", name + lv + class, auto + last)];
        p.heads([0.0, y, p.w, HEAD], &cols, self.sort, self.down);
        let well = [0.0, y + HEAD, p.w, p.h - FOOT - y - HEAD];
        let (rows, side) = self.rows_in(p, well, ROW, all.len());
        for (i, at) in rows {
            let (l, ry) = (all[i], at[1]);
            let chosen = self.chosen == Some(l.id);
            let on = p.row(at, i, chosen);
            p.hit(at, Act::Finder(Do::Pick(l.id)));
            let ty = ry + ROW / 2.0 - 6.5;
            p.crest(l.class.into(), [4.0, ry + 1.8, 25.0, ROW - 3.6]);
            let word = p.fit(0.57, &l.name, name - 36.0);
            p.text(33.0, ty, 0.57, if on || chosen { GOLD } else { WHITE }, &word);
            p.right(name + lv - 5.0, ty + 0.3, 0.54, DIM, &l.level.to_string());
            let word = p.fit(0.54, s.class(l.class.into()), class - 7.0);
            p.text(name + lv + 5.0, ty + 0.3, 0.54, DIM, &word);
            if l.auto {
                super::guilds::check(p, name + lv + class + 5.0, ry + ROW / 2.0 - 4.0, GOOD);
            }
            let b = [p.w - side - 52.0, ry + 2.3, 49.0, ROW - 4.6];
            if l.invited || l.refused {
                p.middle(b, 0.54, if l.invited { GOOD } else { MUTED }, if l.invited { "Invited" } else { "Said no" });
            } else if st.may {
                p.button(b, "Invite", true, Act::Finder(Do::Invite(l.id)));
            }
        }
        if all.is_empty() {
            p.empty(well, if s.list.waiting {
                "Asking who is looking..."
            } else if self.field.on() {
                "No one by that name or class is looking."
            } else {
                "No one else is looking for a group."
            });
        }
        self.foot(p, p.h - FOOT_BUTTON, s);
    }

    /// The buttons under a list, and beside them why one cannot be pressed.
    fn foot(&self, p: &mut Pane, y: f32, s: &Said) {
        let st = &s.list.standing;
        let b = |w: &str, may: bool, d: Do| (w.to_string(), false, may.then_some(Act::Finder(d)));
        let mut left = vec![b("Message", self.chosen.is_some(), Do::Message)];
        if self.tab == FIND && st.alone() && st.looking.is_none() {
            left.push(b("Start My Own Group", true, Do::Own));
        }
        p.buttons(y, &left, &[b("Group Search", true, Do::Search)]);
        if self.tab == PLAYERS && !st.may {
            let why = if st.mates.len() >= SEATS { "Your group is full." } else { "Only your group's leader can invite." };
            let x = p.width(0.55, "Message") + 26.0;
            let w = p.fit(0.54, why, p.w - x - 90.0);
            p.text(x, y + 2.0, 0.54, DIM, &w);
        }
    }

    /// In a group that is another's to list, or full: who is in it.
    fn draw_follower(&mut self, p: &mut Pane, y: f32, s: &Said) {
        let st = &s.list.standing;
        let full = st.mates.len() >= SEATS;
        p.section(0.0, y, p.w, "Your Group");
        let y = y + 15.5;
        let well = [0.0, y, p.w, p.h - y - 20.0];
        let (rows, _) = self.rows_in(p, well, ASKER, st.mates.len());
        for (i, at) in rows {
            let m = &st.mates[i];
            p.row(at, i, false);
            Self::person(p, at, m.class, &m.name, &s.who(m.level, m.class), p.w - 60.0, WHITE);
        }
        let said = if full { "Your group is full." } else { "Only your group's leader can list it here." };
        p.center(p.w / 2.0, p.h - 14.0, 0.56, DIM, said);
    }

    /// Someone on a row: their class's emblem, their name, and what they are under it.
    fn person(p: &mut Pane, at: [f32; 4], class: u8, name: &str, what: &str, room: f32, ink: [f32; 4]) {
        let [x, y, ..] = at;
        p.crest(class.into(), [x + 3.0, y + 3.0, 34.0, ASKER - 6.0]);
        let w = p.fit(0.58, name, room - 44.0);
        p.text(x + 42.0, y + 1.6, 0.58, ink, &w);
        let w = p.fit(0.50, what, room - 44.0);
        p.text(x + 42.0, y + 13.2, 0.50, DIM, &w);
    }

    fn draw_mine(&mut self, p: &mut Pane, y: f32, s: &Said) {
        let st = &s.list.standing;
        let foot = p.h - FOOT_BUTTON;
        let lw = (p.w * 0.50).clamp(214.0, 268.0);
        let top = y;
        // who is wanted: a seat for each of the group's but its leader's
        p.section(0.0, y, lw, "Who Do You Want?");
        let mut y = y + 15.5;
        let seats_at = y;
        let classes: Vec<u8> = st.mates.iter().map(|m| m.class).collect();
        let taken = seating(self.draft.seats, &classes);
        let sw = (lw - 10.0) / SEATS as f32;
        for i in 0..SEATS {
            let at = [i as f32 * (sw + 5.0), y, sw, SEAT_H];
            let mate = taken.iter().position(|&t| t == i).and_then(|k| st.mates.get(k));
            let lit = mate.is_none() && p.on(at);
            p.hollow(at, lit, self.seat == Some(i));
            let art = [at[0] + 4.0, y + 4.0, sw - 8.0, 32.0];
            let name = match mate {
                Some(m) => {
                    p.rect([at[0] + 0.7, y + 0.7, sw - 1.4, SEAT_H - 1.4], [0.62, 0.46, 0.21, 0.24]);
                    p.crest(m.class.into(), art);
                    m.name.clone()
                }
                None => {
                    wanted(p, self.draft.seats[i], art);
                    seat_name(self.draft.seats[i], s.classes)
                }
            };
            let word = p.fit(0.54, &name, sw - if mate.is_some() { 6.0 } else { 16.0 });
            let ink = if mate.is_some() || lit { GOLD } else { WHITE };
            p.center(at[0] + sw / 2.0 - if mate.is_some() { 0.0 } else { 4.0 }, y + SEAT_H - 17.0, 0.54, ink, &word);
            if mate.is_none() {
                p.wedge([at[0] + sw - 8.0, y + SEAT_H - 10.0], 2.5, self.seat != Some(i));
                p.hit(at, Act::Finder(Do::Seat(i)));
            }
        }
        y += SEAT_H + 7.0;
        // the levels taken
        let every = self.every_level();
        let word = if every { "Near Mine" } else { "Any" };
        let ww = p.width(0.50, word) + 4.0;
        p.section(0.0, y, lw - ww - 4.0, "Levels");
        let r = [lw - ww, y, ww, 13.0];
        let lit = p.on(r);
        p.right(lw - 1.0, y + 0.8, 0.50, if lit { GOLD } else { WHITE }, word);
        p.hit(r, Act::Finder(Do::Levels));
        y += 15.5;
        let bw = (lw - 14.0) / 2.0;
        for n in 0..2 {
            let x = n as f32 * (bw + 14.0);
            let r = [x + 14.0, y, bw - 28.0, 15.0];
            p.stepper([x, y, 13.0, 15.0], false, Act::Finder(Do::Step(n, -1)));
            p.stepper([x + bw - 13.0, y, 13.0, 15.0], true, Act::Finder(Do::Step(n, 1)));
            let typing = self.line == Line::Level(n) && self.num.active;
            let lit = p.on(r);
            p.hollow(r, lit, typing);
            if typing {
                p.typed(&self.num, r, r[0] + 5.0, "", s.now);
            } else {
                p.middle(r, 0.58, if lit { GOLD } else { WHITE }, &(if n == 0 { self.draft.min } else { self.draft.max }).to_string());
            }
            p.hit(r, Act::Finder(Do::Level(n)));
        }
        p.middle([bw, y, 14.0, 15.0], 0.50, DIM, "to");
        y += 21.0;
        // a note to those who read the list
        let left = NOTE_MOST.saturating_sub(self.note.text.chars().count());
        let typing = self.note.active;
        p.section(0.0, y, lw - if typing { 44.0 } else { 0.0 }, "Note");
        if typing {
            p.right(lw - 1.0, y + 0.8, 0.50, if left == 0 { GOLD } else { MUTED }, &format!("{left} left"));
        }
        y += 15.5;
        let r = [0.0, y, lw, LINE];
        let lit = p.on(r);
        p.hollow(r, lit, typing);
        if typing {
            p.typed(&self.note, r, 5.0, "", s.now);
        } else if self.draft.note.is_empty() {
            p.text(5.0, y + 1.2, 0.55, MUTED, "Where you are, what you need...");
        } else {
            let word = p.fit(0.55, &self.draft.note, lw - 10.0);
            p.text(5.0, y + 1.2, 0.55, if lit { GOLD } else { WHITE }, &word);
        }
        p.hit(r, Act::Finder(Do::Note));
        y += LINE + 6.0;
        if y + 14.0 <= foot - 2.0 {
            let x = Self::tick(p, 0.0, y, self.draft.at_once, "Auto join", Do::AtOnce) + 9.0;
            let word = p.fit(0.50, if self.draft.at_once { "Players who fit join at once." } else { "You say yes or no to each." }, lw - x);
            p.text(x, y + 1.5, 0.50, DIM, &word);
        }
        if st.listed.is_some() {
            p.button([0.0, foot, lw, FOOT_BUTTON], "Stop Listing", false, Act::Finder(Do::Unlist));
        } else {
            p.button([0.0, foot, lw, FOOT_BUTTON], "List My Group", true, Act::Finder(Do::List));
        }
        // who wants to join it
        let (rx, rw) = (lw + 10.0, p.w - lw - 10.0);
        let listed = st.listed.is_some();
        let word = if listed { "Listed" } else { "Not Listed" };
        let ww = p.width(0.50, word) + if listed { 10.0 } else { 2.0 };
        p.section(rx, top, rw - ww - 4.0, "Want to Join");
        p.right(p.w - 1.0, top + 0.8, 0.50, if listed { GOOD } else { MUTED }, word);
        if listed {
            p.shape(Shape::Round, [p.w - ww, top + 4.6, 4.4, 4.4], 2.2, GOOD);
        }
        let well = [rx, top + 15.5, rw, p.h - top - 15.5 - 6.0];
        let asking = &st.asking;
        self.note_rows(asking.iter().map(|a| a.id).collect(), s.now);
        let (rows, side) = self.rows_in(p, well, ASKER, asking.len());
        for (i, at) in rows {
            let a = &asking[i];
            let chosen = self.chosen == Some(a.id);
            let on = p.row(at, i, chosen);
            p.hit(at, Act::Finder(Do::Pick(a.id)));
            let bx = p.w - side - 68.0;
            Self::person(p, at, a.class, &a.name, &s.who(a.level, a.class), bx - at[0], if on || chosen { GOLD } else { WHITE });
            p.button([bx, at[1] + 6.0, 31.0, 15.0], "Yes", true, Act::Finder(Do::LetIn(a.id)));
            p.button([bx + 34.0, at[1] + 6.0, 31.0, 15.0], "No", false, Act::Finder(Do::TurnDown(a.id)));
        }
        if asking.is_empty() {
            p.empty(well, if !listed {
                "List your group, and the players who ask to join show up here."
            } else if self.draft.at_once {
                "Players who fit will join without asking."
            } else {
                "No one has asked yet."
            });
        }
        if let Some(i) = self.seat {
            self.picker(p, i as f32 * (sw + 5.0), seats_at + SEAT_H + 2.0, self.draft.seats[i], s);
        }
    }

    /// A seat's list: the roles at the left, the classes beside them.
    fn picker(&self, p: &mut Pane, x: f32, y: f32, mask: u32, s: &Said) {
        let down = s.classes.len().div_ceil(2).max(ROLES.len());
        let (rw, cw) = (64.0, 84.0);
        let (w, h) = (rw + 2.0 * cw + 13.0, down as f32 * PICK + 8.0);
        let x = x.min(p.w - w).max(0.0);
        let y = y.min(p.h - h + 4.0);
        p.over_card([x, y, w, h]);
        p.hit([x, y, w, h], Act::Finder(Do::Card));
        p.rect([x + rw + 6.0, y + 6.0, 0.7, h - 12.0], [0.0, 0.0, 0.0, 0.6]);
        let role = ROLES.iter().position(|r| r.0 == mask);
        for (i, r) in ROLES.iter().enumerate() {
            let at = [x + 4.0, y + 4.0 + i as f32 * PICK, rw, PICK];
            let chosen = role == Some(i);
            let on = p.row(at, 0, chosen);
            p.text(at[0] + 6.0, at[1] + 0.7, 0.54, if on || chosen { GOLD } else { WHITE }, r.1);
            p.hit(at, Act::Finder(Do::Role(i)));
        }
        for (i, (c, name)) in s.classes.iter().enumerate() {
            let at = [x + rw + 9.0 + (i / down) as f32 * cw, y + 4.0 + (i % down) as f32 * PICK, cw - 1.0, PICK];
            // (a role's are in it, but none of them was picked)
            let on = p.on(at);
            let wants = mask & (1 << c) != 0;
            if on {
                p.rect(at, [0.62, 0.46, 0.21, 0.27]);
            }
            p.tick(at[0] + 2.0, at[1] + 2.8, 7.8, wants && role.is_none(), on);
            let ink = if on || wants && role.is_none() { GOLD } else if wants { WHITE } else { DIM };
            let word = p.fit(0.52, name, cw - 16.0);
            p.text(at[0] + 13.0, at[1] + 0.9, 0.52, ink, &word);
            p.hit(at, Act::Finder(Do::Class(*c)));
        }
    }
}

/// What a seat is for, in words.
fn seat_name(mask: u32, classes: &[(i32, String)]) -> String {
    if let Some(r) = ROLES.iter().find(|r| r.0 == mask) {
        return r.1.to_string();
    }
    match mask.count_ones() {
        1 => classes.iter().find(|c| mask == 1 << c.0).map_or_else(String::new, |c| c.1.clone()),
        n => format!("{n} classes"),
    }
}

/// A seat's picture: a class known for the role, the classes picked (three of them), or
/// for anyone, people.
fn wanted(p: &mut Pane, mask: u32, at: [f32; 4]) {
    let [x, y, w, h] = at;
    let role = ROLES.iter().position(|r| r.0 == mask);
    let show: Vec<i32> = match role {
        Some(0) => {
            crate::skin::finder::people([x + w / 2.0 - 17.0, y + 2.0, 34.0, h - 4.0], &mut |s, at, r, c| p.shape(s, at, r, c), [[0.93, 0.88, 0.76, 1.0], [0.60, 0.56, 0.48, 1.0], [0.0, 0.0, 0.0, 0.9]]);
            return;
        }
        Some(6) => {
            // no one: the seat closed
            let r = [x + w / 2.0 - 10.0, y + h / 2.0 - 10.0, 20.0, 20.0];
            p.shape(Shape::Ring, r, 10.0, [0.50, 0.49, 0.46, 1.0]);
            p.rect([r[0] + 5.0, r[1] + 9.2, 10.0, 1.6], [0.50, 0.49, 0.46, 1.0]);
            return;
        }
        // warrior, cleric, ranger, rogue, wizard
        Some(n) => vec![[0, 0, 9, 1, 6, 13, 0][n.min(6)]],
        None => (0..15).filter(|c| mask & (1 << c) != 0).take(3).collect(),
    };
    let each = w / show.len().max(1) as f32;
    for (k, c) in show.into_iter().enumerate() {
        p.crest(c, [x + k as f32 * each + 0.8, y, each - 1.6, h]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::groupfinder::tests::group;

    fn finder() -> Finder {
        let mut f = Finder::default();
        f.standing.may = true;
        f.groups = vec![group(5, "Ann", (1, 60), "Crushbone"), group(6, "Bob", (20, 30), ""), group(7, "Cid", (10, 12), "castle")];
        (f.groups[0].fits, f.groups[1].fits, f.groups[2].asked) = (true, false, true);
        f
    }

    /// Those that would take the player and those asked, until all of them are wanted; a
    /// word finds a leader or a note; a heading sorts and turns.
    #[test]
    fn the_groups_that_fit_are_shown() {
        let f = finder();
        let mut g = Grouper::default();
        let ids = |g: &Grouper| g.groups(&f).iter().map(|g| g.id).collect::<Vec<_>>();
        assert_eq!(ids(&g), [5, 7]);
        g.only();
        assert_eq!(ids(&g), [5, 7, 6], "the lowest levels first, as it comes up");
        g.sort_by(1);
        assert_eq!(ids(&g), [6, 7, 5], "the highest");
        g.sort_by(0);
        assert_eq!(ids(&g), [5, 6, 7]);
        // back from another tab it is as it was at first
        g.sort_by(0);
        g.go(PLAYERS);
        g.go(FIND);
        assert_eq!(ids(&g), [5, 7, 6]);
        g.field.text = "cast".into();
        assert_eq!(ids(&g), [7]);
        g.choose(5);
        assert_eq!(g.deed(&f), Some(FinderUp::Join(5)));
        g.choose(7);
        assert_eq!(g.deed(&f), None, "Enter takes no ask back");
    }

    /// Auto join is on for the player and for its group till it is turned off, and stays off
    /// as the window comes and goes; what the server keeps wins.
    #[test]
    fn auto_join_starts_on() {
        let mut f = finder();
        let mut g = Grouper::default();
        g.open(&f, (30, 40));
        assert!(g.listing().at_once);
        assert_eq!(g.look(&f), FinderUp::Look(true));
        assert_eq!(g.auto(&f), None, "not on the list yet: nothing to tell");
        g.rest();
        g.open(&f, (30, 40));
        assert_eq!(g.look(&f), FinderUp::Look(false));
        f.standing.looking = Some(true);
        g.take(&f, (30, 40));
        assert_eq!(g.auto(&f), Some(FinderUp::Look(false)));
    }

    /// A seat: a role is the whole of it, a class takes its place, the last one out is
    /// anyone. What is changed on a group that is listed goes out once its list is away.
    #[test]
    fn a_seat_is_picked_and_goes_out() {
        let mut f = finder();
        let mut g = Grouper::default();
        g.open(&f, (30, 40));
        assert_eq!((g.tab, g.draft.min, g.draft.max), (FIND, 30, 40));
        g.pick(Some(1), 0);
        g.class(9, 0);
        assert_eq!(g.draft.seats[1], 1 << 9);
        g.class(7, 0);
        assert_eq!(g.draft.seats[1], 1 << 9 | 1 << 7);
        g.class(7, 0);
        g.class(9, 0);
        assert_eq!(g.draft.seats[1], ANY);
        g.role(1, 0);
        assert!(!g.picking() && g.draft.seats[1] == ROLES[1].0);
        assert_eq!(g.owed(&f, 10_000), None, "not listed: nothing to change");
        f.standing.listed = Some(g.listing());
        g.take(&f, (30, 40));
        g.pick(Some(0), 10_000);
        g.class(9, 10_000);
        assert_eq!(g.owed(&f, 20_000), None, "still picking");
        // what the server says meanwhile does not undo it
        g.take(&f, (30, 40));
        g.pick(None, 20_000);
        assert!(matches!(g.owed(&f, 20_000), Some(FinderUp::List(l)) if l.seats[0] == 1 << 9));
        assert_eq!(g.owed(&f, 30_000), None, "once");
        g.step_level(1, 1, 30_000);
        assert_eq!(g.owed(&f, 30_100), None, "more may come");
        assert!(matches!(g.owed(&f, 30_700), Some(FinderUp::List(l)) if l.max == 41));
    }

    /// The note is taken when its line is let go of, and not by Escape.
    #[test]
    fn the_note_is_written_or_left() {
        let mut g = Grouper::default();
        g.tab = MINE;
        g.write();
        (g.note.active, g.note.text) = (true, "  Crushbone, need a healer ".into());
        g.settle(0);
        assert_eq!(g.draft.note, "", "still written");
        g.note.active = false;
        g.settle(0);
        assert_eq!(g.draft.note, "Crushbone, need a healer");
        g.write();
        (g.note.active, g.note.text) = (true, "x".into());
        assert!(g.leave_line());
        g.settle(0);
        assert_eq!(g.draft.note, "Crushbone, need a healer");
        g.type_level(0);
        (g.num.active, g.num.text) = (false, "50".into());
        g.settle(0);
        assert_eq!((g.draft.min, g.draft.max), (50, 60));
    }

    /// A press as the rows turn by themselves is for what was there before; the player's
    /// own turning them is no such thing.
    #[test]
    fn rows_that_just_turned_are_not_pressed() {
        let mut g = Grouper::default();
        g.note_rows(vec![1, 2], 0);
        assert!(g.steady(0));
        g.note_rows(vec![1, 2, 3], 1000);
        assert!(!g.steady(1100) && g.steady(1400));
        g.scroll(1);
        g.note_rows(vec![2, 3], 5000);
        assert!(g.steady(5000));
    }
}

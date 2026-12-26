//! The experience tracker as it is seen (`extras::xp` works it out): the small piece on the
//! HUD, and the window with all of it: how long and how many kills are left, the pace as it
//! has gone, the session, and beside them the best places, the monsters and the levels.

use super::pane::{BRONZE, FOOT_BUTTON, MUTED, Pane, TAB};
use super::Act;
use crate::extras::xp::{self, BAR, BARS, Tracker, long, percent, short};
use crate::skin::paint::{self, DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::ui::UiRaster;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// a place in the list: the waypoint put there
    Spot(usize),
    /// a monster in it: only pointed at
    Foe(usize),
    Reset,
    /// on the HUD, or off it
    Show,
}

pub const TABS: [&str; 3] = ["Places", "Monsters", "Levels"];

#[derive(Default)]
pub struct XpWnd {
    pub tab: usize,
    pub top: i32,
    pub most: i32,
}

/// What a level leads to, in words.
fn goal(level: i64) -> String {
    if level >= 60 { "until it fills".into() } else { format!("to level {}", level + 1) }
}

/// The piece's own size and place, off the HUD's right and foot; and its height folded to
/// a line. Its foot stays where it is, and the arrow with it, so the same spot folds it and
/// opens it again.
const PIECE: [f32; 4] = [482.0, 283.0, 150.0, 55.0];
const FOLDED: f32 = 21.0;

/// What the pointer has of the piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// all of it but the arrow: its window
    Body,
    Arrow,
}

/// The piece's rectangle: its corner, its width and height.
pub fn piece_rect(small: bool) -> [f32; 4] {
    let [x, y, w, h] = PIECE;
    if small { [x, y + h - FOLDED, w, FOLDED] } else { PIECE }
}

/// The arrow's.
pub fn arrow_rect() -> [f32; 4] {
    let [x, y, w, h] = PIECE;
    [x + w - 18.5, y + h - 17.0, 13.0, 13.0]
}

/// What is at `p`, in the piece's own drawing's points.
pub fn part_at(p: [f32; 2], small: bool) -> Option<Part> {
    let on = |[x, y, w, h]: [f32; 4], by: f32| p[0] >= x - by && p[0] < x + w + by && p[1] >= y - by && p[1] < y + h + by;
    if on(arrow_rect(), 1.5) {
        return Some(Part::Arrow);
    }
    on(piece_rect(small), 0.0).then_some(Part::Body)
}

/// The piece on the HUD, whole or folded.
pub fn draw_piece(r: &mut UiRaster, t: &Tracker, now: i64, small: bool, lit: Option<Part>) {
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let [x, y, w, h] = piece_rect(small);
    paint::panel(r, white, x, y, w, h);
    if lit == Some(Part::Body) {
        paint::shape(r, white, Shape::Ring, [x, y, w, h], 4.0, [GOLD[0], GOLD[1], GOLD[2], 0.7]);
    }
    // the arrow: down folds it, up opens it
    let [ax, ay, aw, ah] = arrow_rect();
    let held = lit == Some(Part::Arrow);
    if held {
        paint::shape(r, white, Shape::Round, [ax, ay, aw, ah], 2.5, [GOLD[0], GOLD[1], GOLD[2], 0.20]);
        paint::shape(r, white, Shape::Ring, [ax, ay, aw, ah], 2.5, [GOLD[0], GOLD[1], GOLD[2], 0.75]);
    }
    crate::skin::window::arrow(r, white, ax, ay, aw, ah, if small { 3 } else { 2 }, if held { GOLD } else { [GOLD[0], GOLD[1], GOLD[2], 0.72] });
    let left = t.time_left();
    let head = left.map_or(if small { format!("Lv {}", t.level()) } else { "Measuring".to_string() }, long);
    let mut name = |r: &mut UiRaster, x: f32, y: f32, k: f32, ink: [f32; 4]| {
        if crate::skin::stone::on() { paint::name(r, x, y, k, ink, &head) } else { paint::text(r, font, x, y, k, ink, &head) }
    };
    let paused = !t.at_it(now);
    if small {
        name(r, x + 8.0, y + 2.6, 0.64, if paused { DIM } else { GOLD });
        // (its width does not jump with every minute)
        let from = match left.unwrap_or(0) / 3_600_000 {
            0 => if left.is_some() { 40.0 } else { 45.0 },
            1..=9 => 56.0,
            _ => 64.0,
        };
        bar(r, t, [x + from, y + 5.4, ax - x - from - 5.0, 10.2]);
        return;
    }
    let k = if left.is_some() { 0.84 } else { 0.70 };
    name(r, x + 8.0, y + 3.0 + (0.84 - k) * 8.0, k, GOLD);
    paint::text_right(r, font, x + w - 8.0, y + 5.4, 0.56, WHITE, &goal(t.level()));
    bar(r, t, [x + 7.0, y + 22.4, w - 14.0, 10.6]);
    let need = xp::need(t.level());
    let pace = t.pace().map_or("Keep going...".to_string(), |p| format!("{} an hour", percent(p, need)));
    paint::text(r, font, x + 8.0, y + 37.2, 0.54, WHITE, &pace);
    let (word, ink) = if paused {
        ("Paused".to_string(), DIM)
    } else {
        (t.kills_left().map_or(String::new(), |k| format!("{} kill{}", short(k), if k == 1 { "" } else { "s" })), GOLD)
    };
    paint::text_right(r, font, ax - 3.0, y + 37.2, 0.54, ink, &word);
}

/// The level's bar at `at`, what this session has added in its own light.
fn bar(r: &mut UiRaster, t: &Tracker, [x, y, w, h]: [f32; 4]) {
    let Some((font, white, _)) = paint::fonts(r) else { return };
    let [at, from] = t.through();
    paint::bar(r, white, x, y, w, h, at, paint::XP);
    if at > from + 0.002 {
        paint::rect(r, white, x + w * from, y + 0.6, w * (at - from), h - 1.2, [1.0, 0.96, 0.80, 0.24]);
        paint::rect(r, white, x + w * from, y + 0.2, 0.9, h - 0.4, [1.0, 0.96, 0.80, 0.8]);
    }
    paint::bar_text(r, font, x, y, w, h, 0.54, WHITE, &percent((at * 100_000.0) as i64, 100_000));
}

impl XpWnd {
    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }

    pub fn go(&mut self, tab: usize) {
        (self.tab, self.top) = (tab, 0);
    }

    /// `shown`: it is on the HUD too.
    pub fn draw(&mut self, p: &mut Pane, t: &Tracker, now: i64, shown: bool) {
        let foot = p.h - FOOT_BUTTON;
        let side = (p.w * 0.46).clamp(168.0, 260.0);
        let left = p.w - side - 12.0;
        self.left(&mut p.part([0.0, 0.0, left, foot - 8.0]), t, now);
        self.lists(&mut p.part([left + 12.0, 0.0, side, foot - 8.0]), t);
        p.rule(0.0, foot - 4.0, p.w);
        let b = |w: &str, first: bool, d: Option<Do>| (w.to_string(), first, d.map(Act::Xp));
        p.buttons(foot, &[b("Start Over", false, t.going().then_some(Do::Reset))], &[b(if shown { "Take Off Screen" } else { "Show on Screen" }, !shown, Some(Do::Show))]);
    }

    fn left(&self, p: &mut Pane, t: &Tracker, now: i64) {
        let w = p.w;
        let need = xp::need(t.level());
        let (head, more) = match t.time_left() {
            Some(ms) => (long(ms), goal(t.level())),
            None if t.going() => ("Measuring".to_string(), "a few more kills".to_string()),
            None => (format!("Level {}", t.level()), "earn XP to begin".to_string()),
        };
        p.bold(0.0, -3.0, 0.98, GOLD, &head);
        let hw = p.bold_width(0.98, &head);
        let s = p.fit(0.56, &more, w - hw - 54.0);
        p.text(hw + 7.0, 5.2, 0.56, WHITE, &s);
        if t.going() && !t.at_it(now) {
            p.right(w, 5.2, 0.52, MUTED, "Paused");
        }
        // the level, what the session added in its own light
        let [at, from] = t.through();
        let bar = [0.0, 22.0, w, 13.0];
        let m = p.placed(bar);
        p.c.gauge([m[0], m[1], m[2] - m[0], m[3] - m[1]], at, paint::XP);
        if at > from {
            p.rect([w * from, 22.6, w * (at - from), 11.8], [1.0, 0.96, 0.80, 0.24]);
            p.rect([w * from, 22.0, 0.9, 13.0], [1.0, 0.96, 0.80, 0.8]);
        }
        p.middle([bar[0] + 0.6, bar[1] + 0.7, w, 13.0], 0.58, [0.0, 0.0, 0.0, 0.8], &percent(t.exp(), need));
        p.middle(bar, 0.58, WHITE, &percent(t.exp(), need));
        p.text(0.0, 37.6, 0.54, DIM, &format!("{} XP to go", short(t.left())));
        if let Some(k) = t.kills_left() {
            p.right(w, 37.6, 0.54, WHITE, &format!("{} more kill{}", short(k), if k == 1 { "" } else { "s" }));
        }
        // the course of it
        let y = 55.0;
        p.section(0.0, y, w * 0.27, "Pace");
        let rows = 4.0;
        let stats = 14.0 + rows * 13.2;
        let well = [0.0, y + 14.0, w, (p.h - y - 14.0 - stats - 7.0).max(24.0)];
        p.well(well);
        let course = t.course();
        let top = course.iter().copied().max().unwrap_or(0).max(1) as f32 * 1.12;
        let mut said = t.pace().map(|v| (format!("{} XP an hour", short(v)), format!("{} of a level", percent(v, need))));
        let inner = [well[0] + 4.0, well[1] + 4.0, w - 8.0, well[3] - 8.0];
        let bw = inner[2] / BARS as f32;
        for (i, v) in course.iter().enumerate() {
            let back = course.len() - 1 - i;
            let x = inner[0] + (BARS - 1 - back) as f32 * bw;
            let lit = p.on([x, well[1], bw, well[3]]);
            if lit {
                p.rect([x, inner[1], bw, inner[3]], [BRONZE[0], BRONZE[1], BRONZE[2], 0.30]);
                let when = if back == 0 { "Just now".to_string() } else { format!("{} ago", long(back as i64 * BAR)) };
                said = Some((format!("{} XP an hour", short(*v)), when));
            }
            let h = (inner[3] * *v as f32 / top).max(if *v > 0 { 1.5 } else { 0.0 });
            if h > 0.0 {
                // a plain column with a lit top: the stone's own gem is made to lie down
                let y = inner[1] + inner[3] - h;
                let c = if lit { [0.96, 0.78, 0.30, 1.0] } else { [0.70, 0.51, 0.13, 1.0] };
                p.rect([x + 0.7, y, bw - 1.4, h], c);
                p.rect([x + 0.7, y, (bw - 1.4) * 0.34, h], [1.0, 0.93, 0.66, 0.22]);
                p.rect([x + 0.7, y, bw - 1.4, 1.1_f32.min(h)], [1.0, 0.90, 0.56, 1.0]);
            }
        }
        if let Some(mean) = t.mean() {
            let ly = inner[1] + inner[3] * (1.0 - mean as f32 / top);
            for i in 0..(inner[2] / 6.0) as i32 {
                p.rect([inner[0] + i as f32 * 6.0, ly, 3.4, 0.8], [1.0, 0.98, 0.90, 0.55]);
            }
        }
        if course.len() < 2 {
            p.empty(well, if t.going() { "It fills in as you go" } else { "Nothing yet" });
        }
        if let Some((a, b)) = said {
            let aw = p.width(0.52, &b);
            p.right(w, y + 0.4, 0.52, DIM, &b);
            p.right(w - aw - 7.0, y + 0.4, 0.52, GOLD, &a);
        }
        // the session
        let y = well[1] + well[3] + 7.0;
        p.section(0.0, y, w, "This session");
        let best = t.best.as_ref().map_or("None yet".to_string(), |b| format!("{} from {}", short(b.0), b.1));
        let level = if t.level_ms > 0 { long(t.level_ms) } else { "None yet".into() };
        let rows: [(&str, String, &str, String); 3] = [
            ("Time", if t.ms > 0 { long(t.ms) } else { "None yet".into() }, "Kills", crate::extras::shelf::thousands(t.kills)),
            ("XP", format!("{} ({})", short(t.xp), percent(t.xp, need)), "Each kill", t.each().map_or("None yet".into(), |e| format!("{} XP", short(e)))),
            ("This level", level, "An hour", t.mean().map_or("None yet".into(), |m| format!("{} XP", short(m)))),
        ];
        let half = w * 0.52;
        for (n, (a, b, c, d)) in rows.into_iter().enumerate() {
            let ry = y + 14.0 + n as f32 * 13.2;
            for (x, x1, k, v) in [(0.0, half - 6.0, a, b), (half, w, c, d)] {
                p.text(x, ry, 0.53, DIM, k);
                let v = p.fit(0.53, &v, x1 - x - p.width(0.53, k) - 5.0);
                p.right(x1, ry, 0.53, WHITE, &v);
            }
        }
        let ry = y + 14.0 + 3.0 * 13.2;
        p.text(0.0, ry, 0.53, DIM, "Best kill");
        let v = p.fit(0.53, &best, w - p.width(0.53, "Best kill") - 6.0);
        p.right(w, ry, 0.53, if t.best.is_some() { GOLD } else { WHITE }, &v);
    }

    fn lists(&mut self, p: &mut Pane, t: &Tracker) {
        let w = p.w;
        p.tabs(0.0, w, &TABS.map(String::from), self.tab);
        let well = [0.0, TAB, w, p.h - TAB];
        p.well(well);
        let row = if self.tab == 0 { 27.0 } else { 17.0 };
        let (spots, foes) = (t.best_spots(), t.best_foes());
        let need = xp::need(t.level());
        let n = [spots.len(), foes.len(), t.levels.len()][self.tab.min(2)] as i32;
        let fits = ((well[3] - 2.4) / row).floor().max(1.0) as i32;
        self.most = (n - fits).max(0);
        self.top = self.top.clamp(0, self.most);
        let edge = if self.most > 0 { 7.0 } else { 1.0 };
        for (r, i) in (self.top..n.min(self.top + fits)).enumerate() {
            let i = i as usize;
            let at = [1.2, well[1] + 1.2 + r as f32 * row, w - 1.6 - edge, row];
            let (x, y, x1) = (8.0, at[1], w - edge - 6.0);
            match self.tab {
                0 => {
                    let s = spots[i];
                    let on = p.row(at, i, false);
                    let mut x = x;
                    if t.is_here(s) {
                        // where the player is at it now
                        p.shape(Shape::Round, [x, y + 6.8, 5.0, 5.0], 2.5, GOLD);
                        x += 8.0;
                    }
                    let (rate, ink) = s.rate().map_or(("New".to_string(), MUTED), |v| (format!("{} an hour", percent(v, need)), if i == 0 { GOLD } else { WHITE }));
                    let rw = p.width(0.54, &rate);
                    let name = p.fit(0.58, &s.name, x1 - x - rw - 6.0);
                    p.text(x, y + 1.6, 0.58, if on || t.is_here(s) { GOLD } else { WHITE }, &name);
                    p.right(x1, y + 2.0, 0.54, ink, &rate);
                    let what = format!("{} kill{} at level {}", s.kills, if s.kills == 1 { "" } else { "s" }, s.level);
                    let ww = p.width(0.48, &what);
                    p.right(x1, y + 14.2, 0.48, DIM, &what);
                    let area = p.fit(0.48, &s.area, x1 - 8.0 - ww - 6.0);
                    p.text(8.0, y + 14.2, 0.48, DIM, &area);
                    p.hit(at, Act::Xp(Do::Spot(i)));
                }
                1 => {
                    let f = foes[i];
                    let on = p.row(at, i, false);
                    let each = format!("{} XP", short(f.each()));
                    let ew = p.width(0.54, &each);
                    p.right(x1, y + 2.2, 0.54, if i == 0 { GOLD } else { WHITE }, &each);
                    let name = p.fit(0.56, &f.name, x1 - x - ew - 8.0);
                    p.text(x, y + 1.9, 0.56, if on { GOLD } else { WHITE }, &name);
                    p.hit(at, Act::Xp(Do::Foe(i)));
                }
                _ => {
                    let l = t.levels[i];
                    p.row(at, i, false);
                    p.text(x, y + 1.9, 0.56, WHITE, &format!("Level {}", l.0));
                    p.right(x1, y + 2.2, 0.54, GOLD, &long(l.1));
                }
            }
        }
        if n == 0 {
            p.empty(well, ["Where you level best will be here", "What you kill will be here", "How long each level took will be here"][self.tab.min(2)]);
        }
        p.scroll(w - 5.0, well[1] + 1.0, well[3] - 2.0, fits, n, self.top);
    }
}

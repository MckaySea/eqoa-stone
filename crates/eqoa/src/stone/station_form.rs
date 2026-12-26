//! The Stone UI: the pages before the world (the login, a new account, a password) as a
//! PC's: one panel of stone with boxes typed in where they stand. A click or Tab goes to a
//! box, Enter goes on to the next empty one and then presses the first button, Escape goes
//! back. What is typed goes through the game's own editor (`EditBox`), and what a button
//! does is the page's own, so a server's pages do as they always did. A controller keeps
//! the arrows and its letter board; the Controller interface keeps the game's pages.

use super::*;
use crate::pregame::station::page::stone_ui::Kind;
use crate::skin::paint::{GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::skin::stone::{self, Slab};

/// The panel's width, and where its middle is between the logo and the lower bar.
const WIDE: f32 = 252.0;
pub const MIDDLE: f32 = 238.0;
const PAD: f32 = 15.0;
const TITLE: f32 = 25.0;
const FIELD: f32 = 19.0;
const LABEL: f32 = 11.5;
pub const BUTTON: f32 = 21.0;
/// A button's on a page of nothing else, and the room beside its word.
const ALONE: f32 = 25.0;
const SIDES: f32 = 20.0;
/// The widest the panel is made, and the lowest its foot may be.
const MOST: f32 = 420.0;
const FOOT: f32 = 370.0;
const GAP: f32 = 5.0;
/// The font's own line.
const LINE: f32 = 21.0;
/// A star, as a dot, and the next one's place.
const DOT: [f32; 2] = [3.6, 5.6];

const BRONZE: [f32; 3] = [0.62, 0.46, 0.21];
const CREAM: [f32; 4] = [1.0, 0.95, 0.80, 1.0];
pub const SOFT: [f32; 4] = [0.74, 0.71, 0.64, 1.0];
const MISSING: [f32; 4] = [1.0, 0.45, 0.36, 1.0];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Item(usize),
    /// a password shown or not
    Show,
    /// a key of the legend's
    Key(i32),
    Next,
}

/// What the form keeps beside the page.
#[derive(Default)]
pub struct FormUp {
    /// drawn, so its keys and its clicks are its
    up: bool,
    pub pointer: Option<[f32; 2]>,
    hits: Vec<([f32; 4], Act)>,
    clicks: Vec<(Act, [f32; 2])>,
    /// a box typed in where it stands, the game's editor holding its words
    inline: bool,
    show: bool,
    /// the page it was last at (how deep, its name), and whether a message was over it
    page: Option<(usize, String)>,
    covered: bool,
    /// when a key last did something, for the caret
    touched: i64,
    /// a click in the box, for the caret's place
    caret_at: Option<f32>,
}

pub fn on(at: [f32; 4], p: Option<[f32; 2]>) -> bool {
    p.is_some_and(|p| p[0] >= at[0] && p[0] < at[0] + at[2] && p[1] >= at[1] && p[1] < at[1] + at[3])
}

fn tint(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

impl Renderer {
    /// Page `name` as if it had been gone on to, for a picture.
    #[cfg(test)]
    pub fn testing_page(&mut self, name: &str) {
        self.load_page(name);
    }

    /// The form is what the player sees and nothing is over it.
    pub fn form_up(&self) -> bool {
        self.form.up && crate::settings::pc_mode() && self.result == 0 && !self.dialog.is_open() && (self.focus == Focus::Renderer || self.form_inline())
    }

    /// A box is being typed in where it stands: the editor's own window is not drawn.
    pub fn form_inline(&self) -> bool {
        self.form.up && self.form.inline && self.focus == Focus::Editor && self.editor_visible
    }

    pub fn form_click(&mut self, p: [f32; 2]) {
        if let Some(&(_, act)) = self.form.hits.iter().rev().find(|h| on(h.0, Some(p))) {
            self.form.clicks.push((act, p));
        }
    }

    /// Before a frame's keys: the clicks, and the first box of a page just come to.
    pub fn form_step(&mut self, now: i64, cues: &mut Vec<i32>) {
        if !self.form.up || !crate::settings::pc_mode() || self.result != 0 {
            self.form.clicks.clear();
            return;
        }
        if self.dialog.is_open() {
            self.form_leave();
            self.form.covered = true;
            self.form.clicks.clear();
            return;
        }
        let here = Some((self.pages.len(), self.page_name()));
        if self.form.page != here {
            self.form_leave();
            self.form.page = here;
            self.form.show = false;
            self.form.covered = false;
            self.form_take(now);
        } else if std::mem::take(&mut self.form.covered) {
            self.form_take(now);
        }
        for (act, p) in std::mem::take(&mut self.form.clicks) {
            self.form.touched = now;
            match act {
                Act::Item(i) => {
                    let Some(form) = self.page().and_then(|p| p.form()) else { return };
                    match form.items[i].kind {
                        Kind::Field { .. } => {
                            if !(self.form_inline() && self.page().and_then(|p| p.grid.selected()) == Some(form.items[i].obj)) {
                                cues.push(11);
                                self.form_go(form.items[i].obj, now);
                            }
                            self.form.caret_at = Some(p[0]);
                        }
                        _ => self.form_press(form.items[i].obj, now, cues),
                    }
                }
                Act::Show => {
                    cues.push(11);
                    self.form.show = !self.form.show;
                }
                Act::Next => self.form_move(1, now, cues),
                Act::Key(k) => {
                    self.form_leave();
                    self.key_down(k, now, cues);
                }
            }
        }
    }

    /// The selection's box taken up, where it is a box.
    fn form_take(&mut self, now: i64) {
        let Some(page) = self.page() else { return };
        let (Some(i), Some(form)) = (page.grid.selected(), page.form()) else { return };
        if form.at(i).is_some_and(|k| matches!(form.items[k].kind, Kind::Field { .. })) {
            self.form_go(i, now);
        }
    }

    /// What is typed kept, the box let go.
    fn form_leave(&mut self) {
        if !std::mem::take(&mut self.form.inline) || self.focus != Focus::Editor {
            return;
        }
        if self.dialog.is_open() {
            // (a message is up over it: `edit_done` leaves the editor to it)
            self.editor_visible = false;
            self.focus = Focus::Renderer;
        } else {
            self.edit_done(true);
        }
    }

    /// The selection on object `obj`, its box taken up if it is one.
    fn form_go(&mut self, obj: usize, now: i64) {
        self.form_leave();
        let mut out = Vec::new();
        if let Some(p) = self.pages.last_mut() {
            p.select_obj(obj);
            if p.objs[obj].class == page::Class::Text {
                p.press(obj, 134, &mut out);
            }
        }
        if !out.is_empty() {
            self.outs(out, now, &mut Vec::new());
            self.form.inline = self.focus == Focus::Editor;
            self.editor.put_caret(usize::MAX >> 1);
        }
        self.form.touched = now;
    }

    /// A button or a tick pressed, the box typed in kept as the one gone back to.
    fn form_press(&mut self, obj: usize, now: i64, cues: &mut Vec<i32>) {
        self.form_leave();
        let toggle = self.page().is_some_and(|p| p.objs[obj].class == page::Class::Toggle);
        let mut out = Vec::new();
        if let Some(p) = self.pages.last_mut() {
            p.press(obj, 134, &mut out);
        }
        if toggle {
            cues.push(11);
        }
        self.outs(out, now, cues);
        self.flush(now);
        if !self.dialog.is_open() && self.form.page == Some((self.pages.len(), self.page_name())) {
            self.form_take(now);
        }
    }

    /// One on or back, round the ends.
    fn form_move(&mut self, d: i32, now: i64, cues: &mut Vec<i32>) {
        let Some(page) = self.page() else { return };
        let (Some(form), at) = (page.form(), page.grid.selected()) else { return };
        let n = form.items.len() as i32;
        let k = at.and_then(|i| form.at(i)).map_or(0, |k| (k as i32 + d).rem_euclid(n));
        cues.push(11);
        self.form_go(form.items[k as usize].obj, now);
    }

    /// Enter in a box: on to the next one that is empty, else the first button.
    fn form_enter(&mut self, now: i64, cues: &mut Vec<i32>) {
        self.form_leave();
        let Some(page) = self.page() else { return };
        let Some(form) = page.form() else { return };
        let at = page.grid.selected().and_then(|i| form.at(i)).unwrap_or(0);
        let n = form.items.len();
        let empty = (1..n).map(|d| (at + d) % n).find(|&k| matches!(form.items[k].kind, Kind::Field { .. }) && page.objs[form.items[k].obj].text.as_deref().is_none_or(|s| s.is_empty()));
        match (empty, form.first()) {
            (Some(k), _) => {
                cues.push(11);
                self.form_go(form.items[k].obj, now);
            }
            (None, Some(b)) => self.form_press(b.obj, now, cues),
            _ => {}
        }
    }

    /// Key `k`, the game's code: true when it was the form's.
    pub fn form_key(&mut self, vui: &Vui, r: &dyn vi::ui::Raster, k: i32, down: bool, now: i64, cues: &mut Vec<i32>) -> bool {
        if !self.form_up() {
            return false;
        }
        let inline = self.form_inline();
        if !down {
            if inline {
                self.editor.key_up(k);
            }
            return inline;
        }
        self.form.touched = now;
        match k {
            9 | 20 | 139 => self.form_move(1, now, cues),
            SHIFT_TAB | 19 | 138 => self.form_move(-1, now, cues),
            27 | 132 => {
                self.form_leave();
                self.key_down(k, now, cues);
            }
            // a controller's ✕: its letter board, on what is typed already
            134 if inline => self.form.inline = false,
            13 if inline => self.form_enter(now, cues),
            24 if inline => self.editor.put_caret(0),
            23 if inline => self.editor.put_caret(usize::MAX >> 1),
            _ if inline => {
                self.editor.key(vui, r, k, now, cues);
            }
            18 | 137 => self.form_move(1, now, cues),
            17 | 136 => self.form_move(-1, now, cues),
            13 | 32 | 134 => {
                let sel = self.page().and_then(|p| p.grid.selected());
                match sel.and_then(|i| Some((i, self.page()?.objs[i].class))) {
                    // Enter on the tick goes on as in a box; Space turns it
                    Some((_, page::Class::Toggle)) if k == 13 => self.form_enter(now, cues),
                    Some((_, page::Class::Text)) => return false,
                    Some((i, _)) => self.form_press(i, now, cues),
                    None => {}
                }
            }
            _ => return k < 128,
        }
        true
    }

    /// The page on top as a form, over its painting; false where it is not one, or the
    /// raster is not the PC interface's.
    pub fn form_draw(&mut self, vui: &Vui, r: &mut dyn Layout, now: i64) -> bool {
        if !r.skinned() {
            return false;
        }
        self.form.hits.clear();
        if self.dialog.is_open() {
            // a message has the painting to itself
            if let Some(p) = self.pages.last_mut() {
                p.draw_backdrop(vui, r);
            }
            return true;
        }
        self.form.up = false;
        let Some(form) = self.page().and_then(|p| p.form()) else { return false };
        let login = self.page_name().to_ascii_lowercase().contains("login");
        let fields = form.items.iter().any(|i| i.kind != Kind::Button);
        // the first button alone, and the rest of a form's two by two
        let buttons: Vec<usize> = (0..form.items.len()).filter(|&i| form.items[i].kind == Kind::Button).collect();
        let mut rows: Vec<Vec<usize>> = Vec::new();
        for (n, &b) in buttons.iter().enumerate() {
            match rows.last_mut() {
                Some(row) if fields && n > 1 && row.len() < 2 && rows_open(n) => row.push(b),
                _ => rows.push(vec![b]),
            }
        }
        // as wide as its longest button's word needs, with room at both its sides
        let wide = rows.iter().enumerate().map(|(n, row)| {
            let room = if row.len() > 1 { 8.0 } else { SIDES };
            let most = row.iter().map(|&i| width(r, button_k(n == 0), &form.items[i].label)).fold(0.0, f32::max) + 2.0 * room;
            most * row.len() as f32 + GAP * (row.len() as f32 - 1.0) + 2.0 * PAD
        }).fold(WIDE, f32::max).min(MOST);
        let bh = if fields { BUTTON } else { ALONE };
        // (the login's own words are its buttons' again)
        let help = if login { Vec::new() } else { wrap(r, &form.help, 0.50, wide - 2.0 * PAD) };
        let notes: Vec<String> = form.notes.iter().flat_map(|n| wrap(r, n, 0.50, wide - 2.0 * PAD)).collect();
        let words = |n: usize| if n == 0 { 0.0 } else { n as f32 * 10.6 + GAP };
        let tall = PAD + TITLE
            + words(help.len())
            + form.items.iter().map(|i| match i.kind {
                Kind::Field { .. } => LABEL + FIELD + GAP,
                Kind::Toggle => 14.0 + GAP + 2.0,
                Kind::Button => 0.0,
            }).sum::<f32>()
            + if fields { 2.0 } else { 0.0 }
            + rows.len() as f32 * (bh + GAP) - GAP
            + if notes.is_empty() { 0.0 } else { words(notes.len()) + 2.0 }
            + PAD;
        if tall > 290.0 {
            return false;
        }
        self.form.up = true;
        if self.form_inline() {
            let mut cues = Vec::new();
            // the clipboard's
            self.editor.take_asks(now, &mut cues);
            if !cues.is_empty() {
                self.form.touched = now;
            }
        }
        if let Some(p) = self.pages.last_mut() {
            p.draw_backdrop(vui, r);
        }
        let p = self.form.pointer;
        let logo = self.page().map_or(0.0, |p| p.logo_foot());
        let (x, top) = (320.0 - wide / 2.0, (MIDDLE - tall / 2.0).max(logo.min(FOOT - tall)).max(100.0));
        let mut hits = Vec::new();
        card(r, [x, top, wide, tall]);
        let (x, w) = (x + PAD, wide - 2.0 * PAD);
        let mut y = top + PAD - 5.0;
        heading(r, x, w, y, if form.title.is_empty() { "Account" } else { &form.title });
        y += TITLE + 5.0;
        for s in &help {
            middle(r, [x, y - 1.0, w, 10.6], 0.50, SOFT, s);
            y += 10.6;
        }
        if !help.is_empty() {
            y += GAP;
        }
        let selected = self.page().and_then(|p| p.grid.selected());
        for (k, it) in form.items.iter().enumerate() {
            let chosen = selected == Some(it.obj);
            match it.kind {
                Kind::Field { password } => {
                    let ink = if it.missing { MISSING } else { GOLD };
                    text(r, x + 0.5, y - 1.5, 0.52, ink, &it.label);
                    if password {
                        let word = if self.form.show { "Hide" } else { "Show" };
                        let ww = width(r, 0.48, word);
                        let at = [x + w - ww - 5.0, y - 1.5, ww + 8.0, LABEL];
                        text(r, x + w - ww - 1.0, y - 1.0, 0.48, if on(at, p) { GOLD } else { SOFT }, word);
                        hits.push((at, Act::Show));
                    }
                    y += LABEL;
                    let at = [x, y, w, FIELD];
                    self.form_box(r, at, it.obj, password, chosen, on(at, p), now);
                    hits.push((at, Act::Item(k)));
                    y += FIELD + GAP;
                }
                Kind::Toggle => {
                    y += 1.0;
                    let at = [x, y - 1.0, 18.0 + width(r, 0.54, &it.label), 15.0];
                    let lit = on(at, p) || chosen;
                    let set = self.page().is_some_and(|p| p.objs[it.obj].value);
                    tick(r, x + 0.5, y + 1.0, 11.0, set, lit);
                    text(r, x + 17.0, y + 0.6, 0.54, if lit { GOLD } else { WHITE }, &it.label);
                    hits.push((at, Act::Item(k)));
                    y += 14.0 + GAP + 1.0;
                }
                Kind::Button => {}
            }
        }
        if fields {
            y += 2.0;
        }
        for (n, row) in rows.iter().enumerate() {
            let bw = (w - GAP * (row.len() as f32 - 1.0)) / row.len() as f32;
            for (c, &k) in row.iter().enumerate() {
                let at = [x + c as f32 * (bw + GAP), y, bw, bh];
                let it = &form.items[k];
                button(r, at, &it.label, n == 0, on(at, p) || selected == Some(it.obj));
                hits.push((at, Act::Item(k)));
            }
            y += bh + GAP;
        }
        y += 2.0;
        for s in &notes {
            middle(r, [x, y - 1.0, w, 10.6], 0.50, SOFT, s);
            y += 10.6;
        }
        // the keys, on the bar under the painting: Enter is the button chosen, else the first
        let enter = form.items.iter().find(|i| i.kind == Kind::Button && selected == Some(i.obj)).or(form.first());
        // (a long name is the button's to say)
        let go = enter.map_or("", |b| b.label.as_str());
        let go = if width(r, 0.56, go) > 84.0 { "Select" } else { go };
        let mut keys = vec![("Enter", go), ("Esc", if self.pages.len() < 2 { "Disconnect" } else { "Back" })];
        if form.items.len() > 1 {
            keys.insert(0, ("Tab", "Next"));
        }
        for (at, key) in legend(r, &keys, |at| on(at, p)) {
            let act = match key {
                "Tab" => Act::Next,
                "Enter" => enter.and_then(|b| form.at(b.obj)).map_or(Act::Key(13), Act::Item),
                _ => Act::Key(27),
            };
            hits.push((at, act));
        }
        self.form.hits = hits;
        true
    }

    /// The box of field `obj`: its words, or dots for a password's, and the caret where it
    /// is the one typed in.
    #[allow(clippy::too_many_arguments)]
    fn form_box(&mut self, r: &mut dyn Layout, at: [f32; 4], obj: usize, password: bool, chosen: bool, lit: bool, now: i64) {
        let typing = chosen && self.form_inline();
        hollow(r, at, lit, chosen);
        const K: f32 = 0.62;
        let [x, y, w, h] = at;
        let (x0, room) = (x + 6.0, w - 12.0);
        let kept: Vec<u16> = vi::ui::wide(self.page().and_then(|p| p.objs[obj].text.as_deref()).unwrap_or(""));
        let kept: Vec<u16> = kept.into_iter().filter(|&c| c != 0).collect();
        // a password's box opens empty; what it had stays until something is typed
        let old = typing && password && self.editor.text.is_empty() && !kept.is_empty();
        let s: Vec<u16> = if typing && !old { self.editor.text.iter().copied().filter(|&c| c != 0).collect() } else { kept };
        let dots = password && !(self.form.show && !old);
        let wide_of = |r: &dyn Layout, a: usize, b: usize| if a >= b { 0.0 } else if dots { (b - a) as f32 * DOT[1] } else { r.full_width(&s[a..b]).max(0) as f32 * K };
        let caret = if typing && !old { self.editor.caret().min(s.len()) } else { 0 };
        // the part of it there is room for, round the caret
        let mut from = 0;
        while from < caret && wide_of(r, from, caret) > room {
            from += 1;
        }
        let mut to = s.len();
        while to > from.max(caret) && wide_of(r, from, to) > room {
            to -= 1;
        }
        if let Some(px) = self.form.caret_at.take_if(|_| typing) {
            let near = (from..=to).min_by(|&a, &b| (x0 + wide_of(r, from, a) - px).abs().total_cmp(&(x0 + wide_of(r, from, b) - px).abs()));
            if !old && let Some(n) = near {
                self.editor.put_caret(n);
            }
        }
        let ink = if old { [0.52, 0.49, 0.43, 1.0] } else { WHITE };
        if dots {
            for n in 0..to - from {
                r.shape(Shape::Round, [x0 + n as f32 * DOT[1], y + (h - DOT[0]) / 2.0, DOT[0], DOT[0]], DOT[0] / 2.0, ink);
            }
        } else if from < to {
            r.draw_string_scaled([x0, y + (h - LINE * K) / 2.0], ink, &s[from..to], K);
        }
        if typing && (now - self.form.touched).rem_euclid(1060) < 530 {
            let caret = if old { 0 } else { self.editor.caret().min(s.len()) };
            let cx = x0 + wide_of(r, from.min(caret), caret) - 0.2;
            rect(r, [cx, y + 3.6, 0.9, h - 7.2], CREAM);
        }
    }
}

/// Shift and Tab (`viewer`: a code the game's keyboard has no key for).
pub const SHIFT_TAB: i32 = 25;

/// Whether button `n` goes beside the one before it: the second and the third, the fourth
/// and the fifth.
fn rows_open(n: usize) -> bool {
    n % 2 == 0
}

// ---- its pieces, as the windows in the world have them (`floats::pane`) ----------

pub fn rect(r: &mut dyn Layout, [x, y, w, h]: [f32; 4], c: [f32; 4]) {
    r.solid(3, c, [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
}

fn edges(r: &mut dyn Layout, [x, y, w, h]: [f32; 4], t: f32, hi: [f32; 4], lo: [f32; 4]) {
    rect(r, [x, y, w, t], hi);
    rect(r, [x, y + t, t, h - 2.0 * t], hi);
    rect(r, [x, y + h - t, w, t], lo);
    rect(r, [x + w - t, y + t, t, h - 2.0 * t], lo);
}

fn width(r: &dyn Layout, k: f32, s: &str) -> f32 {
    r.full_width(&vi::ui::wide(s)).max(0) as f32 * k
}

pub fn text(r: &mut dyn Layout, x: f32, y: f32, k: f32, c: [f32; 4], s: &str) {
    r.draw_string_scaled([x, y], c, &vi::ui::wide(s), k);
}

pub fn middle(r: &mut dyn Layout, [x, y, w, h]: [f32; 4], k: f32, c: [f32; 4], s: &str) {
    let k = k.min(k * (w - 4.0) / width(r, k, s).max(1.0));
    let tw = width(r, k, s);
    text(r, x + (w - tw) / 2.0, y + (h - LINE * k) / 2.0, k, c, s);
}

pub fn wrap(r: &dyn Layout, s: &str, k: f32, w: f32) -> Vec<String> {
    if s.is_empty() { Vec::new() } else { crate::floats::pane::wrap(s, w, |s| width(r, k, s)) }
}

/// A panel of the theme's, raised off the painting.
pub fn card(r: &mut dyn Layout, at: [f32; 4]) {
    let [x, y, w, h] = at;
    r.shape(Shape::Soft, [x - 18.0, y - 12.0, w + 36.0, h + 36.0], 28.0, [0.0, 0.0, 0.0, 0.72]);
    r.shape(Shape::Round, at, 8.0, [0.043, 0.052, 0.076, 0.985]);
    if stone::on() {
        edges(r, [x + 5.0, y + 5.0, w - 10.0, h - 10.0], 0.7, tint(BRONZE, 0.80), tint(BRONZE, 0.48));
    } else {
        r.shape(Shape::Ring, at, 8.0, [0.36, 0.41, 0.52, 0.62]);
    }
}

/// A title between two lines.
pub fn heading(r: &mut dyn Layout, x: f32, w: f32, y: f32, s: &str) {
    let title = vi::ui::wide(s);
    let tw = r.bold_width(&title) as f32 * 0.80;
    r.draw_bold([320.0 - tw / 2.0, y], GOLD, &title, 0.80);
    for (x0, x1) in [(x + 4.0, 320.0 - tw / 2.0 - 9.0), (320.0 + tw / 2.0 + 9.0, x + w - 4.0)] {
        rule(r, x0, x1, y + 8.6);
    }
}

fn rule(r: &mut dyn Layout, x0: f32, x1: f32, y: f32) {
    if x1 - x0 < 8.0 {
        return;
    }
    rect(r, [x0, y, x1 - x0, 0.8], tint(BRONZE, 0.85));
    let mid = if x0 < 320.0 { x1 } else { x0 };
    r.solid(3, tint(BRONZE, 1.0), [[mid - 2.2, y + 0.4], [mid, y - 1.8], [mid + 2.2, y + 0.4], [mid, y + 2.6]]);
}

fn hollow(r: &mut dyn Layout, at: [f32; 4], lit: bool, active: bool) {
    let [x, y, w, _] = at;
    rect(r, at, [0.040, 0.037, 0.032, 1.0]);
    r.shape(Shape::Down, [x, y, w, 4.5], 0.0, [0.0, 0.0, 0.0, 0.7]);
    edges(r, at, 0.7, [0.0, 0.0, 0.0, 0.95], [0.80, 0.77, 0.68, 0.30]);
    if active {
        edges(r, at, 0.9, GOLD, GOLD);
    } else if lit {
        edges(r, at, 0.7, tint(BRONZE, 0.95), tint(BRONZE, 0.95));
    }
}

fn tick(r: &mut dyn Layout, x: f32, y: f32, side: f32, set: bool, lit: bool) {
    let rim = if lit { GOLD } else { [0.62, 0.58, 0.48, 0.85] };
    rect(r, [x, y, side, side], [0.03, 0.028, 0.024, 1.0]);
    edges(r, [x, y, side, side], 0.8, rim, rim);
    if set {
        let t = |u: f32, v: f32| [x + side * u, y + side * v];
        r.solid(3, GOLD, [t(0.18, 0.50), t(0.30, 0.38), t(0.46, 0.60), t(0.42, 0.80)]);
        r.solid(3, GOLD, [t(0.42, 0.80), t(0.40, 0.58), t(0.78, 0.14), t(0.90, 0.26)]);
    }
}

/// The size of a button's word.
fn button_k(first: bool) -> f32 {
    if first { 0.66 } else { 0.58 }
}

/// A dressed block with its word; `first`: the one the page is there for.
pub fn button(r: &mut dyn Layout, at: [f32; 4], word: &str, first: bool, lit: bool) {
    let [x, y, w, h] = at;
    if stone::on() {
        let c = match (first, lit) {
            (true, true) => [1.46, 1.08, 0.58, 1.0],
            (true, false) => [1.16, 0.85, 0.45, 1.0],
            (false, true) => [1.10, 0.98, 0.78, 1.0],
            _ => [0.78, 0.76, 0.72, 1.0],
        };
        r.shape(Shape::Block(Slab::Light), at, 0.0, c);
        r.shape(Shape::Up, [x + 0.7, y + h * 0.42, w - 1.4, h * 0.58 - 0.7], 0.0, [0.0, 0.0, 0.0, 0.36]);
    } else {
        let c = match (first, lit) {
            (true, true) => [0.40, 0.32, 0.16, 1.0],
            (true, false) => [0.31, 0.25, 0.125, 1.0],
            (false, true) => [0.17, 0.20, 0.29, 1.0],
            _ => [0.10, 0.12, 0.17, 1.0],
        };
        r.shape(Shape::Round, at, 4.0, c);
        r.shape(Shape::Ring, at, 4.0, if lit || first { tint([GOLD[0], GOLD[1], GOLD[2]], 0.7) } else { [0.36, 0.41, 0.52, 0.5] });
    }
    if lit {
        edges(r, [x + 0.7, y + 0.7, w - 1.4, h - 1.4], 0.8, tint([GOLD[0], GOLD[1], GOLD[2]], 0.9), tint([GOLD[0], GOLD[1], GOLD[2]], 0.5));
    }
    let k = button_k(first);
    middle(r, [x + 6.6, y + 0.7, w - 12.0, h], k, [0.0, 0.0, 0.0, 0.8], word);
    middle(r, [x + 6.0, y, w - 12.0, h], k, if first { CREAM } else if lit { GOLD } else { WHITE }, word);
}

/// The keys and what they do, on the bar under the painting: where each is.
pub fn legend<'a>(r: &mut dyn Layout, keys: &[(&'a str, &str)], lit: impl Fn([f32; 4]) -> bool) -> Vec<([f32; 4], &'a str)> {
    let caps: Vec<[f32; 2]> = keys.iter().map(|(k, w)| [width(r, 0.46, k) + 9.0, width(r, 0.56, w) + 5.0]).collect();
    let all = caps.iter().map(|c| c[0] + c[1]).sum::<f32>() + 20.0 * (caps.len() as f32 - 1.0);
    let mut x = 320.0 - all / 2.0;
    let mut out = Vec::new();
    for ((k, w), [cap, word]) in keys.iter().zip(caps) {
        let at = [x - 3.0, 379.5, cap + word + 6.0, 18.0];
        let lit = lit(at);
        key_cap(r, [x, 382.0, cap, 13.0], k, lit);
        text(r, x + cap + 5.0, 382.2, 0.56, if lit { GOLD } else { WHITE }, w);
        out.push((at, *k));
        x += cap + word + 20.0;
    }
    out
}

fn key_cap(r: &mut dyn Layout, at: [f32; 4], word: &str, lit: bool) {
    let [x, y, w, h] = at;
    rect(r, [x, y + 1.2, w, h], [0.0, 0.0, 0.0, 0.5]);
    if stone::on() {
        r.shape(Shape::Block(Slab::Light), at, 0.0, if lit { [1.10, 0.98, 0.78, 1.0] } else { [0.72, 0.70, 0.67, 1.0] });
    } else {
        r.shape(Shape::Round, at, 3.0, [0.150, 0.172, 0.225, 1.0]);
        r.shape(Shape::Ring, at, 3.0, [0.42, 0.47, 0.58, 1.0]);
    }
    middle(r, at, 0.46, if lit { GOLD } else { WHITE }, word);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pointer::testing::NullRaster;
    use vi::ui::Raster;

    /// The null raster as the PC interface's.
    struct Skinned(NullRaster);

    impl Raster for Skinned {
        fn skinned(&self) -> bool { true }
        fn blit(&mut self, _: u32, _: u32, _: [i32; 2], _: [i32; 2], _: [i32; 2], _: i32, _: f32) {}
        fn stretch_blit(&mut self, _: u32, _: u32, _: [i32; 2], _: [i32; 2], _: [i32; 2], _: [i32; 2], _: i32, _: f32) {}
        fn fill_fan(&mut self, _: [f32; 4], _: [[i32; 2]; 4]) {}
        fn blit_full(&mut self, _: u32, _: u32, _: [i32; 2], _: i32, _: f32) {}
        fn draw_string(&mut self, _: [i32; 2], _: [f32; 4], _: &[u16]) {}
        fn draw_centered_string(&mut self, _: [i32; 2], _: [f32; 4], _: &[u16], _: u32) {}
        fn string_width(&self, s: &[u16]) -> i32 { self.0.string_width(s) }
        fn point_size(&self) -> i32 { self.0.point_size() }
        fn viewport(&self) -> [i32; 4] { self.0.viewport() }
        fn set_viewport(&mut self, _: [i32; 4]) {}
    }

    impl Layout for Skinned {}

    const LOGIN: &str = r#"<PS2GUIPage gridWidth="1" gridHeight="5">
<Text val="User Name"><Position x="65" y="103"/></Text>
<Text name="StationName" val=""><ButtonPos x="0" y="0"/><Position x="230" y="100"/><Size width="162" height="25"/><EditLabel title="User Name"/></Text>
<Text val="Password"><Position x="65" y="140"/></Text>
<Text name="StationPassword" val=""><ButtonPos x="0" y="1"/><Position x="230" y="139"/><Size width="162" height="25"/><Password mode="true"/><EditLabel title="Password"/></Text>
<Text val="Save Account"><Position x="65" y="177"/></Text>
<Toggle name="SaveAccountToggle"><ButtonPos x="0" y="2"/><Position x="230" y="177"/></Toggle>
<Button name="LogInButton" val="Log In" action="SubmitStationLogin"><ButtonPos x="0" y="3"/><Position x="65" y="214"/><Size width="180" height="28"/></Button>
<Button val="Create User Name" nextPage="data/ui/Other.xml"><ButtonPos x="0" y="4"/><Position x="65" y="257"/><Size width="180" height="28"/></Button>
<Text val="Login" alignment="center"><Position x="440" y="87"/><Size width="190" height="32"/></Text>
<Text val="Enter your user name."><Position x="450" y="100"/><Size width="187" height="300"/><Wrap mode="true"/></Text>
</PS2GUIPage>"#;
    const OTHER: &str = r#"<PS2GUIPage gridWidth="1" gridHeight="2">
<Text name="Email" val=""><ButtonPos x="0" y="0"/><Position x="230" y="100"/><Size width="162" height="25"/><EditLabel title="E-mail"/></Text>
<Button val="Go" action="Nothing"><ButtonPos x="0" y="1"/><Position x="65" y="214"/><Size width="180" height="28"/></Button>
</PS2GUIPage>"#;

    struct T {
        r: Renderer,
        vui: Vui,
        now: i64,
        cues: Vec<i32>,
    }

    impl T {
        fn new(saved: (&str, &str, bool)) -> T {
            crate::settings::testing::reset(false);
            crate::settings::set_ui_mode(true).unwrap();
            let mut pak = Vec::new();
            for (n, d) in [("data/ui/login.xml", LOGIN), ("data/ui/Other.xml", OTHER)] {
                for b in [n.as_bytes(), d.as_bytes()] {
                    pak.extend((b.len() as u32).to_be_bytes());
                    pak.extend(b);
                }
            }
            let words = StringTable::parse(b"").unwrap_or_default();
            let mut r = Renderer::new(0, words.clone(), 0);
            r.load(&pak, (saved.0.into(), saved.1.into(), saved.2), "192.0.2.1", 9735);
            let mut t = T { r, vui: Vui::new(words, Default::default(), Vec::new()), now: 0, cues: Vec::new() };
            t.frame();
            t.frame();
            t
        }

        fn frame(&mut self) {
            self.now += 33;
            self.r.form_step(self.now, &mut self.cues);
            self.r.form_draw(&self.vui, &mut Skinned(NullRaster), self.now);
        }

        fn key(&mut self, k: i32) {
            for down in [true, false] {
                if !self.r.form_key(&self.vui, &NullRaster, k, down, self.now, &mut self.cues) && down {
                    self.r.key_down(k, self.now, &mut self.cues);
                }
            }
            self.frame();
        }

        fn typed(&mut self, s: &str) {
            s.chars().for_each(|c| self.key(c as i32));
        }

        fn click(&mut self, act: Act) {
            let at = self.r.form.hits.iter().find(|h| h.1 == act).expect("drawn").0;
            self.r.form_click([at[0] + at[2] / 2.0, at[1] + at[3] / 2.0]);
            self.frame();
        }

        fn text(&self, n: &str) -> String {
            self.r.text_of(n).unwrap()
        }
    }

    /// The page read as a form: its title, its fields by the words beside them, its
    /// buttons in order; the login's help is its own.
    #[test]
    fn a_page_is_a_form() {
        let p = page::load(LOGIN.as_bytes(), "data/ui/login.xml", &|_| Vec::new()).unwrap();
        let f = p.form().unwrap();
        assert_eq!((f.title.as_str(), f.help.as_str()), ("Login", "Enter your user name."));
        let items: Vec<_> = f.items.iter().map(|i| (i.label.as_str(), i.kind.clone())).collect();
        assert_eq!(items, [("User Name", Kind::Field { password: false }), ("Password", Kind::Field { password: true }), ("Save Account", Kind::Toggle), ("Log In", Kind::Button), ("Create User Name", Kind::Button)]);
        assert_eq!(f.first().unwrap().label, "Log In");
    }

    /// The first box is typed in at once; Enter goes on to the empty password and then
    /// logs in; Tab and Shift+Tab go round; a letter is never a menu's key.
    #[test]
    fn a_login_by_the_keyboard_alone() {
        let mut t = T::new(("", "", false));
        assert!(t.r.form_inline(), "the name's box is ready");
        t.typed("tarin w");
        t.key(8);
        t.key(8);
        t.key(13);
        assert_eq!((t.text("StationName").as_str(), t.r.form_inline()), ("tarin", true), "on to the password");
        t.typed("se");
        t.key(24);
        t.typed("x");
        t.key(9);
        assert_eq!(t.text("StationPassword"), "xse", "Home, then a letter before the rest");
        assert!(!t.r.form_inline(), "on the tick");
        t.key(32);
        assert!(t.r.page().unwrap().toggle("SaveAccountToggle"), "Space ticks it");
        t.key(SHIFT_TAB);
        assert!(t.r.form_inline(), "back in the password");
        t.key(13);
        assert!(t.r.dialog.is_open(), "sent");
        assert_eq!((t.text("StationName"), t.text("StationPassword")), ("tarin".into(), "xse".into()), "its box opened empty and kept what it had");
        // the message closed, the same box is there to type in again
        t.r.dialog.close();
        t.frame();
        t.frame();
        assert!(t.r.form_inline());
        crate::settings::testing::reset(false);
    }

    /// One click is enough: a box is typed in, the tick turned, a button pressed, a
    /// password shown; Escape on the next page comes back; and with a message up the form
    /// has no clicks.
    #[test]
    fn a_login_by_the_mouse() {
        let mut t = T::new(("tarin", "old", true));
        assert!(!t.r.form_inline() && t.r.page().unwrap().toggle("SaveAccountToggle"), "all filled in: Log In is ready");
        t.click(Act::Item(1));
        assert!(t.r.form_inline());
        t.click(Act::Item(2));
        assert!(!t.r.page().unwrap().toggle("SaveAccountToggle"));
        assert_eq!(t.text("StationPassword"), "old", "clicked and left, it is what it was");
        t.click(Act::Show);
        assert!(t.r.form.show);
        t.click(Act::Item(4));
        assert_eq!((t.r.pages.len(), t.r.page_name().as_str()), (2, "data/ui/Other.xml"));
        t.frame();
        assert!(t.r.form_inline() && !t.r.form.show, "its first box, no password shown");
        t.typed("a@b");
        t.key(27);
        assert_eq!(t.r.pages.len(), 1);
        t.click(Act::Item(3));
        assert!(t.r.dialog.is_open() && !t.r.form_up());
        crate::settings::testing::reset(false);
    }

    /// On the Controller interface the game's page is as it was: no form, no key taken.
    #[test]
    fn the_controller_interface_keeps_the_games_page() {
        let mut t = T::new(("", "", false));
        crate::settings::set_ui_mode(false).unwrap();
        assert!(!t.r.form_up() && !t.r.form_key(&t.vui, &NullRaster, 9, true, 0, &mut Vec::new()));
        assert!(!t.r.form_draw(&t.vui, &mut NullRaster, 0));
        crate::settings::testing::reset(false);
    }
}

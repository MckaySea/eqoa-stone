//! A search field in a list's header: "/" or Ctrl+F (or a click on it) puts the
//! keyboard in it, each letter narrows the list at once, Enter goes back to the
//! list with it narrowed, Escape clears it (a second one is the window's again).

use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::ui::Layout;
use vi::ui::wide;

/// What a key did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    /// not the field's
    Nothing,
    /// taken, the words as they were
    Taken,
    /// the words changed
    Changed,
}

/// A key as the field takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Typed {
    Text(String),
    Backspace,
    Escape,
    Enter,
    Up,
    Down,
    Tab,
    Other,
}

/// The letters it takes, where it does not say otherwise.
const MOST: usize = 24;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    pub text: String,
    pub active: bool,
    /// how many letters it takes; 0: `MOST`
    pub most: usize,
    /// Where it was drawn (x0 y0 x1 y1), for a click.
    pub at: [f32; 4],
}

impl Field {
    pub fn key(&mut self, k: &Typed) -> Did {
        if !self.active {
            return Did::Nothing;
        }
        match k {
            Typed::Text(t) => {
                let most = if self.most == 0 { MOST } else { self.most };
                let before = self.text.len();
                for c in t.chars().filter(|c| !c.is_control()) {
                    if self.text.chars().count() < most && !(self.text.is_empty() && c == ' ') {
                        self.text.push(c);
                    }
                }
                if self.text.len() == before { Did::Taken } else { Did::Changed }
            }
            Typed::Backspace => if self.text.pop().is_some() { Did::Changed } else { Did::Taken },
            Typed::Escape => {
                self.active = false;
                if std::mem::take(&mut self.text).is_empty() { Did::Taken } else { Did::Changed }
            }
            Typed::Enter => {
                self.active = false;
                Did::Taken
            }
            // the list's own, with the field left as it is
            Typed::Up | Typed::Down => Did::Nothing,
            Typed::Tab | Typed::Other => Did::Taken,
        }
    }

    /// The words let go, as the window opens.
    pub fn clear(&mut self) {
        *self = Field { at: self.at, most: self.most, ..Default::default() };
    }

    /// Whether `name` holds the words typed (any case, each word anywhere).
    pub fn keeps(&self, name: &str) -> bool {
        keeps(&self.text, name)
    }

    pub fn on(&self) -> bool {
        !self.text.trim().is_empty()
    }

    /// A press at `p`: the field taken up, or let go of by one elsewhere.
    pub fn press(&mut self, p: [f32; 2]) -> bool {
        let on = super::canvas::inside(self.at, p);
        // its ✕ clears it
        if on && self.on() && p[0] > self.at[2] - 18.0 {
            self.text.clear();
            self.active = false;
            return true;
        }
        self.active = on;
        on
    }

    /// Drawn over `at` (x, y, width, height).
    pub fn draw(&mut self, r: &mut dyn Layout, at: [f32; 4], now: i64) {
        // clear of the Stone theme's frame
        let at = if crate::skin::stone::on() { [at[0], at[1] + 2.2, at[2], at[3] - 1.2] } else { at };
        let [x, y, w, h] = at;
        self.at = [x, y, x + w, y + h];
        r.shape(Shape::Round, at, 4.5, [0.022, 0.027, 0.042, 0.95]);
        r.shape(Shape::Ring, at, 4.5, if self.active { [GOLD[0], GOLD[1], GOLD[2], 0.9] } else { [0.36, 0.41, 0.52, 0.55] });
        // the glass
        let c = if self.active || self.on() { GOLD } else { crate::skin::paint::ink([0.46, 0.50, 0.58, 1.0]) };
        r.shape(Shape::Ring, [x + 5.0, y + h / 2.0 - 4.4, 7.2, 7.2], 3.6, c);
        let (gx, gy) = (x + 11.0, y + h / 2.0 + 1.6);
        r.solid(3, c, [[gx, gy], [gx + 0.9, gy - 0.9], [gx + 3.4, gy + 1.8], [gx + 2.5, gy + 2.7]]);
        let scale = 0.60;
        let ty = y + (h - 21.0 * scale) / 2.0;
        let tx = x + 18.0;
        if self.text.is_empty() && !self.active {
            r.draw_string_scaled([tx, ty], crate::skin::paint::ink([0.46, 0.50, 0.58, 1.0]), &wide("Search"), scale);
            let key = wide("/");
            let kw = r.full_width(&key) as f32 * scale;
            r.draw_string_scaled([x + w - 7.0 - kw, ty], crate::skin::paint::ink([0.40, 0.44, 0.52, 1.0]), &key, scale);
            return;
        }
        // the end of the words, as much as fits
        let room = w - 18.0 - if self.on() { 18.0 } else { 7.0 };
        let mut s: Vec<char> = self.text.chars().collect();
        let width = |r: &dyn Layout, s: &[char]| r.full_width(&wide(&s.iter().collect::<String>())) as f32 * scale;
        while !s.is_empty() && width(r, &s) > room {
            s.remove(0);
        }
        let shown: String = s.iter().collect();
        r.draw_string_scaled([tx, ty], if self.active { WHITE } else { GOLD }, &wide(&shown), scale);
        if self.active && now.rem_euclid(1000) < 560 {
            let cx = tx + width(r, &s) + 0.8;
            r.solid(3, GOLD, [[cx, y + 4.0], [cx + 1.0, y + 4.0], [cx + 1.0, y + h - 4.0], [cx, y + h - 4.0]]);
        }
        if self.on() {
            let ex = wide("x");
            r.draw_string_scaled([x + w - 13.0, ty], DIM, &ex, scale);
        }
    }
}

/// Whether `name` holds every word of `words`, in any case.
pub fn keeps(words: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    words.split_whitespace().all(|w| name.contains(&w.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Typed {
        Typed::Text(s.into())
    }

    /// Letters narrow at once, Enter keeps them, Escape clears them, and the
    /// field takes nothing it was not given the keyboard for.
    #[test]
    fn a_field_types_keeps_and_clears() {
        let mut f = Field::default();
        assert_eq!(f.key(&t("a")), Did::Nothing, "not taken up");
        f.at = [10.0, 10.0, 90.0, 26.0];
        assert!(f.press([20.0, 15.0]) && f.active);
        assert_eq!(f.key(&t(" ")), Did::Taken, "no space first");
        assert_eq!(f.key(&t("Ru")), Did::Changed);
        assert_eq!(f.key(&t("x")), Did::Changed);
        assert_eq!(f.key(&Typed::Backspace), Did::Changed);
        assert!(f.keeps("Rusty Sword") && f.keeps("a truncheon") && !f.keeps("Cloth Cap"));
        assert_eq!(f.key(&Typed::Down), Did::Nothing, "the list's");
        assert_eq!(f.key(&Typed::Enter), Did::Taken);
        assert_eq!((f.text.as_str(), f.active), ("Ru", false));
        assert_eq!(f.key(&t("b")), Did::Nothing);
        f.active = true;
        assert_eq!(f.key(&Typed::Escape), Did::Changed);
        assert!(!f.active && !f.on());
        // its cross
        f.text = "ore".into();
        assert!(f.press([85.0, 15.0]) && !f.on());
        assert!(!f.press([200.0, 15.0]));
        f.active = true;
        assert_eq!(f.key(&t(&"y".repeat(80))), Did::Changed);
        assert_eq!(f.text.len(), MOST);
        assert!(keeps("swo rus", "Rusty Sword") && keeps("", "anything"));
    }
}

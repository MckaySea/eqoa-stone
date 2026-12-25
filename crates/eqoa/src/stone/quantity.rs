//! The Stone UI: what it adds to `quantity.rs`, kept out of the official file.

use super::*;

/// What the PC interface's picker has to press (`Quantity::hits`), from 100.
pub(super) const LESS: i32 = 100;

pub(super) const MORE: i32 = 101;

pub(super) const LESS_10: i32 = 102;

pub(super) const MORE_10: i32 = 103;

pub(super) const ONE: i32 = 104;

pub(super) const HALF: i32 = 105;

pub(super) const ALL: i32 = 106;

pub(super) const YES: i32 = 107;

pub(super) const NO: i32 = 108;

/// Its card: x, y, width, height.
pub(super) const CARD: [i32; 4] = [215, 132, 210, 142];

impl Quantity {
    /// Opened for the whole of a stack, its answer `verb`.
    pub fn all(&mut self, verb: &'static str) {
        self.verb = verb;
        self.set_max();
    }

    /// The number, kept from 1 to the most there can be.
    pub(super) fn set(&mut self, v: i32) {
        let v = v.clamp(1, self.max.clamp(1, 9999));
        self.digits = [v / 1000, v / 100 % 10, v / 10 % 10, v % 10];
        self.fresh = true;
    }

    pub fn step(&mut self, d: i32) {
        self.set(self.value() + d);
    }

    /// A number key: the digits typed one after another are the number.
    pub fn digit(&mut self, d: i32) {
        let v = if self.fresh { d } else { self.value() * 10 + d };
        self.set(v);
        self.fresh = false;
    }

    pub fn hover(&mut self, p: [f32; 2]) {
        self.pointer = Some(p);
    }

    /// The picker in the PC interface's skin.
    pub(super) fn draw_pc(&mut self, vui: &Vui, r: &mut dyn Raster, cues: &mut Vec<i32>) {
        let [x, y, w, h] = CARD;
        r.skin(Skin::Panel(101), [x, y], [w, h], 0.75);
        self.hits.clear();
        let mid = x + w / 2;
        let (white, gold, dim) = ([1.0; 4], [1.0, 1.0, 0.0, 1.0], [0.72, 0.69, 0.61, 1.0]);
        let pointer = self.pointer;
        let mut hits = Vec::new();
        let mut button = |r: &mut dyn Raster, label: &str, id: i32, at: [i32; 4], first: bool| {
            let rr = [at[0], at[1], at[0] + at[2], at[1] + at[3]];
            let lit = pointer.is_some_and(|p| (rr[0]..rr[2]).contains(&(p[0] as i32)) && (rr[1]..rr[3]).contains(&(p[1] as i32)));
            r.skin(if first || lit { Skin::Bar(crate::skin::window::LIT) } else { Skin::Plate }, [at[0], at[1]], [at[2], at[3]], 1.0);
            vui.draw_centered_string_ex(r, &wide(label), at[0] + at[2] / 2, at[1] + at[3] / 2, if first || lit { gold } else { white }, 0, false);
            hits.push((rr, id));
        };
        vui.draw_centered_string_ex(r, &wide("How many?"), mid, y + 18, gold, 0, false);
        let row = y + 32;
        button(r, "-10", LESS_10, [x + 12, row, 32, 24], false);
        button(r, "-", LESS, [x + 47, row, 24, 24], false);
        button(r, "+", MORE, [x + w - 71, row, 24, 24], false);
        button(r, "+10", MORE_10, [x + w - 44, row, 32, 24], false);
        vui.draw_centered_string_ex(r, &wide(&self.value().to_string()), mid, row + 12, white, 0, false);
        let third = (w - 24 - 10) / 3;
        for (k, (label, id)) in [("One", ONE), ("Half", HALF), ("All", ALL)].into_iter().enumerate() {
            let label = if id == ALL { format!("All {}", self.max) } else { label.to_string() };
            button(r, &label, id, [x + 12 + k as i32 * (third + 5), row + 30, third, 21], false);
        }
        if self.price >= 0 {
            let total = crate::extras::shelf::thousands(self.price as i64 * self.value() as i64);
            vui.draw_centered_string_ex(r, &wide(&format!("{total} tunar")), mid, row + 62, dim, 0, false);
        }
        let half = (w - 24 - 6) / 2;
        button(r, self.verb, YES, [x + 12, y + h - 34, half, 23], true);
        button(r, "Cancel", NO, [x + 18 + half, y + h - 34, half, 23], false);
        for (rr, id) in hits {
            self.hits.push(rr, id);
        }
        for (k, d) in [(136, -10), (137, 10), (138, 1), (139, -1)] {
            if self.keys.pulse(k) {
                let v = self.value();
                self.step(d);
                cues.push(if v == self.value() { 9 } else { 11 });
            }
        }
    }
}

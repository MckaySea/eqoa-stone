//! The group search as a pop-up (the game's own page is `groupsearch`): the
//! classes, the races and the levels wanted picked at the left, each a click;
//! whom the server found at the right (`roster`). Nothing picked is anyone.

use super::pane::{FOOT_BUTTON, MUTED, Pane};
use super::Act;
use crate::extras::field::Field;
use crate::groupsearch::Query;
use crate::skin::paint::{DIM, GOLD, WHITE};

#[derive(Default)]
pub struct Groups {
    /// a group's leader looks for players (0), a player for a group (1)
    pub kind: u8,
    /// those picked, a bit each: 0 the classes, 1 the races
    pub picked: [i32; 2],
    pub levels: [i32; 2],
    /// the level being typed, and what of it is
    pub typing: Option<usize>,
    pub field: Field,
    /// something has been searched for
    pub asked: bool,
    /// where each of those found is, by their id
    pub places: Vec<(u32, String)>,
}

/// What it says besides what is picked.
pub struct Said<'a> {
    /// the classes and the races, by number and name
    pub names: [&'a [(i32, String)]; 2],
    pub busy: bool,
    /// registered, and anyone in the group may invite; none where the server does
    /// not say
    pub standing: Option<[bool; 2]>,
    pub now: i64,
}

/// The left side's room.
pub const SIDE: f32 = 150.0;
const PICK: f32 = 11.8;

impl Groups {
    pub fn open(&mut self, leader: bool, range: (i32, i32)) {
        *self = Groups { kind: if leader { 0 } else { 1 }, levels: [range.0, range.1], ..Default::default() };
    }

    /// One picked, or no more. All of them picked is anyone, as none is.
    pub fn pick(&mut self, which: usize, id: i32, all: &[(i32, String)]) {
        let m = &mut self.picked[which];
        *m ^= 1 << id;
        if all.iter().all(|(id, _)| *m & (1 << id) != 0) {
            *m = 0;
        }
    }

    /// A level a step up or down, the lowest no higher than the highest.
    pub fn step(&mut self, which: usize, d: i32) {
        let to = (self.levels[which] + d).clamp(1, 60);
        self.set(which, to);
    }

    fn set(&mut self, which: usize, to: i32) {
        self.levels[which] = to.clamp(1, 60);
        if self.levels[0] > self.levels[1] {
            self.levels[1 - which] = self.levels[which];
        }
    }

    /// A level typed in, taken once its line is let go of; nothing typed is as it
    /// was.
    pub fn settle(&mut self) {
        let Some(which) = self.typing.filter(|_| !self.field.active) else { return };
        self.typing = None;
        if let Ok(n) = self.field.text.trim().parse::<i32>() {
            self.set(which, n);
        }
        self.field.text.clear();
    }

    pub fn query(&self) -> Query {
        let any = |m: i32| if m == 0 { -1 } else { m };
        Query { kind: self.kind, races: any(self.picked[1]), classes: any(self.picked[0]), min: self.levels[0] as u8, max: self.levels[1] as u8 }
    }

    /// What is said where no one is listed.
    pub fn empty(&self, busy: bool) -> &'static str {
        match (busy, self.asked) {
            (true, _) => "Searching...",
            (_, true) => "No one found. Try more classes or levels.",
            _ if self.kind == 0 => "Pick who you need for your group, then Search.",
            _ => "Pick who you want to group with, then Search.",
        }
    }

    /// The left side, `p` its room.
    pub fn draw(&mut self, p: &mut Pane, s: &Said) {
        self.settle();
        let mut y = 0.0;
        for (which, title) in ["Class", "Race"].into_iter().enumerate() {
            let any = self.picked[which] == 0;
            p.section(0.0, y, p.w - 32.0, title);
            // what lets them all go
            let r = [p.w - 28.0, y + 0.6, 28.0, 12.0];
            let on = p.on(r);
            let word = if any { "Any" } else { "Clear" };
            p.right(p.w - 1.0, y + 0.8, 0.50, if any { MUTED } else if on { GOLD } else { WHITE }, word);
            if !any {
                p.hit(r, Act::AnyOf(which));
            }
            y += 14.0;
            let all = s.names[which];
            let down = all.len().div_ceil(2);
            let cw = p.w / 2.0;
            for (i, (id, name)) in all.iter().enumerate() {
                let at = [(i / down) as f32 * cw, y + (i % down) as f32 * PICK, cw - 1.0, PICK];
                let ticked = self.picked[which] & (1 << id) != 0;
                let on = p.on(at);
                if on {
                    p.rect(at, [0.62, 0.46, 0.21, 0.25]);
                }
                p.tick(at[0] + 2.0, at[1] + 2.3, 7.2, ticked, on);
                let ink = if ticked { GOLD } else if on { WHITE } else { DIM };
                let s = p.fit(0.50, name, cw - 14.0);
                p.text(at[0] + 12.0, at[1] + 0.2, 0.50, ink, &s);
                p.hit(at, Act::Pick(which, *id));
            }
            y += down as f32 * PICK + 6.0;
        }
        p.section(0.0, y, p.w, "Level");
        y += 15.5;
        let bw = (p.w - 14.0) / 2.0;
        for which in 0..2 {
            let x = which as f32 * (bw + 14.0);
            let r = [x + 14.0, y, bw - 28.0, 15.0];
            p.stepper([x, y, 13.0, 15.0], false, Act::Step(which, -1));
            p.stepper([x + bw - 13.0, y, 13.0, 15.0], true, Act::Step(which, 1));
            let typing = self.typing == Some(which);
            let lit = p.on(r);
            p.hollow(r, lit, typing);
            if typing {
                p.typed(&self.field, r, r[0] + 5.0, "", s.now);
            } else {
                p.middle(r, 0.58, if lit { GOLD } else { WHITE }, &self.levels[which].to_string());
            }
            p.hit(r, Act::Level(which));
        }
        p.middle([bw, y, 14.0, 15.0], 0.50, DIM, "to");
        let foot = p.h - FOOT_BUTTON;
        // where the server says how the player stands with it
        if let Some(standing) = s.standing {
            let y0 = (y + 20.0).min(foot - 28.0);
            for (i, (word, on)) in ["List me as looking", "My group may invite"].into_iter().zip(standing).enumerate() {
                let at = [0.0, y0 + i as f32 * 12.4, p.w, 12.4];
                let lit = p.on(at);
                p.tick(2.0, at[1] + 2.4, 7.2, on, lit);
                let s = p.fit(0.50, word, p.w - 14.0);
                p.text(12.5, at[1] + 0.5, 0.50, if lit { GOLD } else { WHITE }, &s);
                p.hit(at, Act::Standing(i));
            }
        }
        if s.busy {
            p.idle([0.0, foot, p.w, FOOT_BUTTON], "Searching...");
        } else {
            p.button([0.0, foot, p.w, FOOT_BUTTON], "Search", true, Act::Go);
        }
    }

    /// How tall the left side is with so many to pick from.
    pub fn room(names: [&[(i32, String)]; 2], standing: bool) -> f32 {
        let rows: usize = names.iter().map(|n| n.len().div_ceil(2)).sum();
        rows as f32 * PICK + 2.0 * 20.0 + 31.0 + if standing { 29.0 } else { 0.0 } + FOOT_BUTTON + 8.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing picked is anyone, and so is everything; a level typed is taken when
    /// its line is let go of, and the two keep their order.
    #[test]
    fn what_is_picked_is_what_is_asked_for() {
        let all: Vec<(i32, String)> = (0..3).map(|i| (i, i.to_string())).collect();
        let mut g = Groups::default();
        g.open(false, (17, 31));
        assert_eq!(g.query(), Query { kind: 1, races: -1, classes: -1, min: 17, max: 31 });
        g.pick(0, 2, &all);
        g.pick(1, 1, &all);
        assert_eq!((g.query().classes, g.query().races), (4, 2));
        g.pick(1, 1, &all);
        g.pick(0, 0, &all);
        g.pick(0, 1, &all);
        assert_eq!((g.query().classes, g.query().races), (-1, -1), "all of them is anyone");
        (g.typing, g.field.active, g.field.text) = (Some(0), true, "40".into());
        g.settle();
        assert_eq!(g.levels, [17, 31], "still being typed");
        g.field.active = false;
        g.settle();
        assert_eq!((g.levels, g.typing), ([40, 40], None), "the highest goes up with it");
        g.step(1, -1);
        assert_eq!(g.levels, [39, 39]);
        (0..99).for_each(|_| g.step(1, 1));
        assert_eq!(g.levels, [39, 60]);
        g.typing = Some(1);
        g.settle();
        assert_eq!(g.levels, [39, 60], "nothing typed");
    }
}

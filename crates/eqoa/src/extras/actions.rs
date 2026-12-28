//! A player's menu: a right click on a name in the chat, on a group member's
//! card, on the target's or on the player in the world... each row what a command
//! or the start menu already does, done to that player (`extrasplay`).

use super::canvas::{Canvas, inside};
use super::field::Typed;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Target,
    Message,
    Mail,
    Invite,
    Trade,
    Follow,
    Inspect,
    Buddy,
    Ignore,
}

impl Act {
    fn name(self) -> &'static str {
        match self {
            Act::Target => "Target",
            Act::Message => "Message",
            Act::Mail => "Send Mail",
            Act::Invite => "Invite to Group",
            Act::Trade => "Trade",
            Act::Follow => "Follow",
            Act::Inspect => "Inspect",
            Act::Buddy => "Add Buddy",
            Act::Ignore => "Ignore",
        }
    }
}

pub struct Menu {
    pub name: String,
    /// The player in the scene, when it is there.
    pub id: Option<u32>,
    rows: Vec<(Act, bool)>,
    sel: Option<usize>,
    at: [f32; 2],
    /// Where the card and its rows were drawn.
    card: [f32; 4],
    hits: Vec<[f32; 4]>,
}

const W: f32 = 134.0;
const ROW: f32 = 21.0;
const HEAD: f32 = 34.0;

impl Menu {
    /// `buddy`: not one yet; `grouped`: in the player's group already; `inspect`:
    /// the server offers it.
    pub fn new(name: &str, id: Option<u32>, at: [f32; 2], grouped: bool, buddy: bool, inspect: bool) -> Menu {
        let here = id.is_some();
        let mut rows = vec![(Act::Message, true), (Act::Mail, true), (Act::Target, here)];
        if !grouped {
            rows.push((Act::Invite, here));
        }
        rows.push((Act::Trade, here));
        rows.push((Act::Follow, here));
        if inspect {
            rows.push((Act::Inspect, here));
        }
        if buddy {
            rows.push((Act::Buddy, true));
        }
        rows.push((Act::Ignore, true));
        Menu { name: name.to_string(), id, rows, sel: None, at, card: [0.0; 4], hits: Vec::new() }
    }

    pub fn hover(&mut self, p: Option<[f32; 2]>) {
        if let Some(p) = p {
            self.sel = self.row_at(p).filter(|&i| self.rows[i].1);
        }
    }

    fn row_at(&self, p: [f32; 2]) -> Option<usize> {
        self.hits.iter().position(|&r| inside(r, p))
    }

    /// A click at `p`: a row's act, nothing on the rest of the card
    /// (`Some(None)`), `None` off it (the menu goes).
    pub fn click(&self, p: [f32; 2]) -> Option<Option<Act>> {
        if !inside(self.card, p) {
            return None;
        }
        Some(self.row_at(p).map(|i| self.rows[i]).filter(|r| r.1).map(|r| r.0))
    }

    /// The arrows over the rows that can be used, Enter one; `Some(None)` puts
    /// the menu away.
    pub fn key(&mut self, k: &Typed) -> Option<Option<Act>> {
        let n = self.rows.len();
        let mut go = |d: usize| {
            let mut i = self.sel.unwrap_or(if d == 1 { n - 1 } else { 0 });
            for _ in 0..n {
                i = (i + d) % n;
                if self.rows[i].1 {
                    break;
                }
            }
            self.sel = Some(i);
        };
        match k {
            Typed::Down => go(1),
            Typed::Up => go(n - 1),
            Typed::Enter => return self.sel.map(|i| Some(self.rows[i].0)),
            Typed::Escape => return Some(None),
            _ => {}
        }
        None
    }

    pub fn draw(&mut self, c: &mut Canvas) {
        let h = HEAD + self.rows.len() as f32 * ROW + 6.0;
        let [x0, y0, x1, y1] = c.screen();
        // beside the pointer, all of it on the screen
        let x = if self.at[0] + 4.0 + W > x1 - 4.0 { self.at[0] - 4.0 - W } else { self.at[0] + 4.0 }.max(x0 + 4.0);
        let y = (self.at[1] - 8.0).min(y1 - 4.0 - h).max(y0 + 4.0);
        self.card = [x, y, x + W, y + h];
        c.card([x, y, W, h], 7.0);
        let s = c.fit_bold(0.74, &self.name, W - 20.0);
        c.bold(x + 10.0, y + 3.5, 0.74, WHITE, &s);
        c.text(x + 10.0, y + 18.0, 0.48, DIM, if self.id.is_some() { "Nearby" } else { "Not in view" });
        c.rect([x + 8.0, y + HEAD - 3.0, W - 16.0, 0.8], [1.0, 1.0, 1.0, 0.09]);
        self.hits.clear();
        for (i, &(act, on)) in self.rows.iter().enumerate() {
            let r = [x + 4.0, y + HEAD + i as f32 * ROW, W - 8.0, ROW - 1.0];
            let lit = on && self.sel == Some(i);
            if lit {
                c.lit_row(r);
                c.shape(Shape::Round, [r[0] + 2.0, r[1] + 4.5, 2.4, r[3] - 9.0], 1.2, GOLD);
            }
            let color = if !on { [0.40, 0.43, 0.50, 1.0] } else if lit { GOLD } else { WHITE };
            c.text(r[0] + 9.0, r[1] + 2.6, 0.68, color, act.name());
            self.hits.push([r[0], r[1], r[0] + r[2], r[1] + r[3]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows a player out of sight cannot have are passed over, by the arrows
    /// and by a click; a click off the card puts it away.
    #[test]
    fn a_players_menu_offers_what_can_be_done() {
        let mut m = Menu::new("Ann", None, [10.0, 10.0], false, true, true);
        assert_eq!(m.key(&Typed::Enter), None, "nothing chosen");
        m.key(&Typed::Down);
        assert_eq!(m.key(&Typed::Enter), Some(Some(Act::Message)));
        m.key(&Typed::Down);
        assert_eq!(m.key(&Typed::Enter), Some(Some(Act::Mail)));
        m.key(&Typed::Down);
        assert_eq!(m.key(&Typed::Enter), Some(Some(Act::Buddy)), "the rest need Ann here");
        m.key(&Typed::Up);
        m.key(&Typed::Up);
        assert_eq!(m.key(&Typed::Enter), Some(Some(Act::Message)));
        m.key(&Typed::Up);
        assert_eq!(m.key(&Typed::Enter), Some(Some(Act::Ignore)));
        assert_eq!(m.key(&Typed::Escape), Some(None));
        m.card = [0.0, 0.0, 100.0, 200.0];
        m.hits = (0..m.rows.len()).map(|i| [0.0, 20.0 * i as f32, 100.0, 20.0 * i as f32 + 19.0]).collect();
        assert_eq!(m.click([50.0, 5.0]), Some(Some(Act::Message)));
        assert_eq!(m.click([50.0, 25.0]), Some(Some(Act::Mail)));
        assert_eq!(m.click([50.0, 45.0]), Some(None), "Target, out of sight");
        assert_eq!(m.click([150.0, 25.0]), None);
        m.sel = None;
        m.hover(Some([50.0, 45.0]));
        assert_eq!(m.sel, None);
        let grouped = Menu::new("Ann", Some(7), [0.0; 2], true, false, false);
        assert!(!grouped.rows.iter().any(|r| matches!(r.0, Act::Invite | Act::Buddy | Act::Inspect)) && grouped.rows.iter().all(|r| r.1));
    }
}

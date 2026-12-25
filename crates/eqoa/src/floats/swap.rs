//! A trade with another player: what each puts in, side by side, their tunar, and
//! who has said yes to it. What is put in comes out of the bags beside it.

use super::pane::{FOOT, FOOT_BUTTON, MUTED, Pane};
use super::Act;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::NetItem;

const READY: [f32; 4] = [0.45, 0.86, 0.46, 1.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// something of the player's own taken back
    Mine(usize),
    /// something of theirs (looked at)
    Theirs(usize),
    /// an empty place, to drop on
    Hole,
    Tunar,
    /// yes to it, or no longer
    Accept(bool),
    Cancel,
}

pub struct Half<'a> {
    pub name: &'a str,
    pub items: Vec<&'a NetItem>,
    pub tunar: i64,
    pub ready: bool,
}

pub struct Said<'a> {
    /// the player's, then the other's
    pub halves: [Half<'a>; 2],
    pub icon: &'a dyn Fn(&NetItem) -> i64,
    pub can_use: &'a dyn Fn(&NetItem) -> bool,
}

const PLACES: usize = 4;
const ROW: f32 = 27.0;
const GAP: f32 = 3.0;

pub fn draw(p: &mut Pane, s: &Said) {
    let w = (p.w - 12.0) / 2.0;
    let foot = p.h - FOOT_BUTTON;
    for (side, half) in s.halves.iter().enumerate() {
        let mine = side == 0;
        let x = side as f32 * (w + 12.0);
        let tail = if half.ready { p.width(0.52, "Ready") + 6.0 } else { 0.0 };
        p.section(x, 0.0, w - tail, half.name);
        if half.ready {
            p.right(x + w, 1.0, 0.52, READY, "Ready");
        }
        let h = PLACES as f32 * (ROW + GAP) + GAP;
        let well = [x, 15.5, w, h];
        p.well(well);
        if half.ready {
            // who has said yes is lit round
            p.rect(well, [0.20, 0.55, 0.22, 0.16]);
            p.shape(Shape::Ring, [x + 0.4, 15.9, w - 0.8, h - 0.8], 3.0, READY);
        }
        for n in 0..PLACES {
            let at = [x + GAP, 15.5 + GAP + n as f32 * (ROW + GAP), w - 2.0 * GAP, ROW];
            let hole = [at[0] + 1.0, at[1] + 2.0, 46.0, 23.0];
            let on = p.on(at);
            match half.items.get(n) {
                Some(it) => {
                    if on {
                        p.rect(at, [0.62, 0.46, 0.21, 0.27]);
                    }
                    p.slot(hole, on);
                    p.item((s.icon)(it), [hole[0] + 2.5, hole[1] + 3.6, 41.0, 15.8], 1.0);
                    if it.item.wear_slot >= 0 && !(s.can_use)(it) {
                        p.rect([hole[0] + 1.0, hole[1] + 1.0, hole[2] - 2.0, hole[3] - 2.0], [0.75, 0.08, 0.05, 0.30]);
                    }
                    if it.quantity > 1 {
                        let q = it.quantity.to_string();
                        let qw = p.width(0.50, &q);
                        p.rect([hole[0] + hole[2] - qw - 5.4, hole[1] + hole[3] - 11.8, qw + 3.4, 9.6], [0.0, 0.0, 0.0, 0.70]);
                        p.right(hole[0] + hole[2] - 3.8, hole[1] + hole[3] - 12.8, 0.50, GOLD, &q);
                    }
                    let lines = p.wrap(0.52, &it.item.name, at[2] - 53.0);
                    let y = at[1] + if lines.len() > 1 { 1.0 } else { 7.0 };
                    for (k, l) in lines.iter().take(2).enumerate() {
                        let l = p.fit(0.52, l, at[2] - 52.0);
                        p.text(at[0] + 51.0, y + k as f32 * 11.6, 0.52, if on { GOLD } else { WHITE }, &l);
                    }
                    p.hit(at, Act::Swap(if mine { Do::Mine(n) } else { Do::Theirs(n) }));
                }
                None => {
                    p.slot(hole, mine && on);
                    p.hit(at, Act::Swap(Do::Hole));
                }
            }
        }
        // their tunar
        let y = 15.5 + h + 5.0;
        let r = [x, y, w, 17.0];
        let lit = mine && p.on(r);
        p.hollow(r, lit, false);
        p.text(x + 5.0, y + 2.1, 0.54, DIM, "Tunar");
        if mine && half.tunar == 0 {
            p.right(x + w - 6.0, y + 2.1, 0.54, if lit { GOLD } else { MUTED }, "click to add");
        } else {
            p.coins(x + w - 6.0, y + 1.5, 0.60, half.tunar);
        }
        if mine {
            p.hit(r, Act::Swap(Do::Tunar));
        }
        if mine && half.items.is_empty() && foot - 6.0 - y > 34.0 {
            p.text(x + 1.0, y + 20.0, 0.50, MUTED, "Right-click things in your bags");
        }
    }
    p.rule(0.0, p.h - FOOT + 4.0, p.w);
    let yes = s.halves[0].ready;
    p.buttons(foot, &[("Cancel Trade".into(), false, Some(Act::Swap(Do::Cancel)))], &[((if yes { "Take Back Accept" } else { "Accept" }).into(), !yes, Some(Act::Swap(Do::Accept(!yes))))]);
}

/// Its room: as much as is in it, and no more.
pub const ROOM: [f32; 2] = [330.0, 15.5 + PLACES as f32 * (ROW + GAP) + GAP + 5.0 + 17.0 + 16.0 + FOOT];

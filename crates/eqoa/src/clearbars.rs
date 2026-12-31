//! Remove All on the spell bars, the client's own: a small x at each bar's end
//! (the PC interface's ten-wide rows, the standard interface's stacked bars),
//! and `/clearbar`. The first click asks, a second one within `ASK_MS` takes
//! everything off that bar: the spells one 0x0033 at a time, each after the
//! server has confirmed the last (`spellgems`), and the macro gems.
//!
//! And the bars' lock, over the first x (`/lockbars` too): while it is closed
//! the mouse moves no gem, drops none on a bar and has no x to click. What is
//! typed or chosen in a menu still changes the bars.

use super::Play;
use crate::hudlayout::{self, Beyond, Piece};
use render::ui::frame_from_window;

/// How long the first click waits for the second.
const ASK_MS: u32 = 4000;
const RED: [f32; 4] = [1.0, 0.25, 0.25, 1.0];

#[derive(Default)]
pub(super) struct ClearBars {
    /// the bar whose x was clicked once, and when
    asked: Option<(usize, u32)>,
    /// the spells still to come off: (ability, the slot it was on)
    pub(super) queue: Vec<(i64, i64)>,
}

/// What `/clearbar` was given.
#[derive(Debug, PartialEq)]
enum Which {
    All,
    Bar(usize),
    Help,
}

fn which(arg: &str, bars: usize) -> Which {
    let arg = arg.trim();
    if arg.eq_ignore_ascii_case("all") {
        return Which::All;
    }
    match arg.parse::<usize>() {
        Ok(n) if (1..=bars).contains(&n) => Which::Bar(n - 1),
        _ => Which::Help,
    }
}

impl Play {
    /// How many bars there are to clear, and a bar's slots.
    fn clear_bars_shown(&self) -> (usize, i64) {
        match self.pc_slot_capacity() {
            Some(slots) => ((slots as usize).div_ceil(10), 10),
            None => (self.ability_bars().max(1) as usize, 5),
        }
    }

    fn clear_bars_pointed(&self) -> bool {
        self.mode == 0 && self.hud_menus.stacked && self.typing.is_none() && !self.search.open && !self.map.open
            && !self.loading.up() && !crate::hideui::hidden() && !self.hud_moving()
    }

    /// The bar whose x is at `at`, a window's point.
    fn clear_bar_at(&self, at: [f32; 2], size: (u32, u32)) -> Option<usize> {
        let p = hudlayout::local_point(Piece::SpellBars, frame_from_window(size, at), Beyond::of(size));
        self.clear_bars_pointed().then(|| self.hud_menus.clear_at(p)).flatten()
    }

    /// Whether the bars' lock is at `at`, a window's point.
    fn bars_lock_at(&self, at: [f32; 2], size: (u32, u32)) -> bool {
        let p = hudlayout::local_point(Piece::SpellBars, frame_from_window(size, at), Beyond::of(size));
        self.clear_bars_pointed() && self.hud_menus.lock_at(p)
    }

    /// The bars locked, or unlocked: by the lock, or `/lockbars`.
    pub(super) fn turn_bars_lock(&mut self) {
        if self.carried_gem().is_some() || self.macro_gems.held.is_some() || self.spell_gem_waiting() {
            self.add_chat("Put down the gem you are holding first.".into(), RED);
            return;
        }
        let on = !crate::settings::bars_locked();
        self.clear_bars.asked = None;
        if let Err(e) = crate::settings::set_bars_locked(on) {
            crate::say(&format!("the hotbars' lock was not kept: {e}"));
        }
        self.cues.push(crate::sound::Cue::Ui(6));
        self.add_chat(if on { if crate::settings::pc_mode() { "Hotbars locked in place: you can still add or replace gems." } else { "Hotbars locked: new gems can still go on empty slots." } } else { if crate::settings::pc_mode() { "Hotbars unlocked: drag a gem to move it, right-click one to remove it. The bars can be moved and resized." } else { "Hotbars unlocked: drag a gem to move it." } }.into(), [1.0; 4]);
    }

    pub(super) fn clear_bar_hover(&mut self, at: Option<[f32; 2]>, size: (u32, u32)) {
        self.hud_menus.clear_hover = at.and_then(|at| self.clear_bar_at(at, size));
        self.hud_menus.lock_hover = at.is_some_and(|at| self.bars_lock_at(at, size));
    }

    /// A press on the lock, or on a bar's x: the first asks, the second clears.
    pub(super) fn clear_bar_press(&mut self, at: [f32; 2], size: (u32, u32), now: u32) -> bool {
        if self.bars_lock_at(at, size) {
            self.turn_bars_lock();
            return true;
        }
        let Some(bar) = self.clear_bar_at(at, size) else { return false };
        match self.clear_bars.asked.take() {
            Some((asked, since)) if asked == bar && now.wrapping_sub(since) < ASK_MS => self.clear_bar(bar),
            _ => self.clear_bars.asked = Some((bar, now)),
        }
        true
    }

    /// Everything off bar `bar`.
    pub(super) fn clear_bar(&mut self, bar: usize) {
        if self.carried_gem().is_some() || self.macro_gems.held.is_some() || self.spell_gem_waiting() {
            self.add_chat("Put down the gem you are holding first.".into(), RED);
            return;
        }
        let per = self.clear_bars_shown().1;
        let slots = bar as i64 * per..(bar as i64 + 1) * per;
        let mut spells: Vec<(i64, i64)> = self.abilities.values()
            .filter(|a| a.valid != 0 && slots.contains(&a.slot))
            .map(|a| (a.id, a.slot))
            .collect();
        // taken from the end
        spells.sort_by_key(|&(_, slot)| std::cmp::Reverse(slot));
        spells.retain(|s| !self.clear_bars.queue.contains(s));
        let macros = slots.filter(|&slot| self.macro_gems.take(slot).is_some()).count();
        let n = spells.len() + macros;
        self.clear_bars.queue.splice(0..0, spells);
        self.add_chat(match n {
            0 => format!("Bar {} is empty already.", bar + 1),
            1 => format!("Removing 1 gem from bar {}.", bar + 1),
            _ => format!("Removing {n} gems from bar {}.", bar + 1),
        }, [1.0; 4]);
    }

    /// A right click on slot `slot` of Stone's bars: what is on it comes off. False with
    /// the bars locked, where a right click turns an ability's auto (`auto_point`).
    pub(super) fn clear_slot(&mut self, slot: i64) -> bool {
        if !crate::settings::pc_mode() || crate::settings::bars_locked() {
            return false;
        }
        self.macro_who();
        if let Some(g) = self.macro_gems.take(slot) {
            self.cues.push(crate::sound::Cue::Ui(6));
            self.add_chat(format!("{} taken off your hotbar.", g.title()), [1.0; 4]);
        } else if let Some(gem) = self.gem_in_slot(slot).map(|a| (a.id, a.slot)) {
            // after any still coming off (`clear_bars_frame`)
            if !self.clear_bars.queue.contains(&gem) {
                self.clear_bars.queue.insert(0, gem);
            }
        }
        true
    }

    /// Each frame: the question let go when its time is over, and the next
    /// spell taken off once the last one is confirmed.
    pub(super) fn clear_bars_frame(&mut self, now: u32) {
        if self.clear_bars.asked.is_some_and(|(_, since)| now.wrapping_sub(since) >= ASK_MS) {
            self.clear_bars.asked = None;
        }
        self.hud_menus.clear_asked = self.clear_bars.asked.map(|(bar, _)| bar);
        while !self.spell_gem_waiting() && let Some((id, slot)) = self.clear_bars.queue.pop() {
            // moved or taken off meanwhile: left as it is
            if self.gem_in_slot(slot).is_some_and(|a| a.id == id) {
                self.take_gem_off(id, slot);
            }
        }
    }

    /// `/clearbar 2`, `/clearbar all`
    pub(super) fn clearbar_command(&mut self, arg: &str) {
        let bars = self.clear_bars_shown().0;
        let what = which(arg, bars);
        if !matches!(what, Which::Help) && !self.bars_open() {
            return;
        }
        match what {
            Which::All => (0..bars).for_each(|bar| self.clear_bar(bar)),
            Which::Bar(bar) => self.clear_bar(bar),
            Which::Help => self.add_chat(format!("/clearbar <1-{bars}> removes everything from that spell bar; /clearbar all clears every bar."), [1.0; 4]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_names_a_bar_shown_or_all() {
        assert_eq!(which(" 1", 4), Which::Bar(0));
        assert_eq!(which("4", 4), Which::Bar(3));
        assert_eq!(which("ALL", 2), Which::All);
        for bad in ["", "0", "5", "x"] {
            assert_eq!(which(bad, 4), Which::Help, "{bad:?}");
        }
    }
}

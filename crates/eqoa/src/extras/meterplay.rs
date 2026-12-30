//! The PC interface's DPS meter in play (`stone/dpsmeter.rs`): what the server says and whom
//! the group is fighting given to it, its panel, and what its buttons do.

use super::Play;
use crate::dpsmeter::{Do, Foe, Look, Metric, Own, clock, percent, rate};
use crate::extras::shelf::thousands;
use crate::floats::Tip;
use crate::hud::Pick;
use crate::hudlayout::{self, Beyond, Piece};
use crate::settings::ClientOptions;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;

/// Kept free under the panel for the buttons and bars at the screen's foot (the HUD's
/// pixels).
const FOOT: f32 = 128.0;

impl Play {
    pub(super) fn heard_meter(&mut self, m: &net::session::DpsMeter) {
        self.extras.tally.take(m, self.session.now() as i64);
    }

    /// Each frame: the creatures that have one of the group as their target, or that one of
    /// them is on, once they are hurt; and those just killed.
    pub(super) fn step_meter(&mut self) {
        if !crate::settings::dps_meter() {
            self.extras.tally = Default::default();
            return;
        }
        let now = self.session.now() as i64;
        let t = &mut self.extras.tally;
        t.heals = self.session.dps_meter_layout >= 2;
        t.takes = self.session.dps_meter_layout >= net::session::DPS_METER_TAKEN;
        let mut tally = std::mem::take(&mut self.extras.tally);
        let me = self.self_id32();
        let near = || self.entities.slots.iter().flatten();
        // the group's side, and whom each of them is on
        let mut side: Vec<u32> = me.into_iter().collect();
        let mut on: Vec<u32> = vec![self.target];
        for e in near().filter(|e| Some(e.id) != me && self.own_side(e)) {
            side.push(e.id);
            on.extend(e.creature.as_ref().map(|c| c.target));
        }
        let foes = near().filter_map(|e| {
            let c = e.creature.as_ref()?;
            if c.p256 == 2 || e.p19 == 255 || side.contains(&e.id) || c.name.trim().is_empty() {
                return None;
            }
            let alive = e.p19 != 0 && e.p18 & 2 == 0;
            let ours = on.contains(&e.id) || alive && side.contains(&c.target);
            (ours && c.npc_flags & 0x80 == 0).then_some(Foe { id: e.id, name: c.name.trim(), level: c.level, alive })
        });
        tally.step(now, foes);
        self.extras.tally = tally;
    }

    /// The panel's own, where the PC interface has it (`Shown::own`).
    pub(super) fn meter_own(&self) -> Option<Box<Own>> {
        if !crate::settings::pc_mode() {
            return None;
        }
        let c = crate::settings::client();
        let layout = self.session.dps_meter_layout;
        let look = Look {
            overall: c.dps_view == crate::dpsmeter::View::Overall,
            sort: c.dps_sort,
            hide_mercs: c.dps_hide_mercenary && layout >= net::session::DPS_METER_MERC_LINES,
            merc_rows: c.dps_merc_rows && layout >= net::session::DPS_METER_MERC_ROWS,
        };
        // at its own place it may use what the HUD's size leaves under it
        let b = Beyond::of(self.hud_size);
        let under = if hudlayout::layout().get(Piece::Meter).is_none() {
            let foot = b.screen()[3] - FOOT * c.hud_scale as f32 / 100.0;
            (hudlayout::local_point(Piece::Meter, [0.0, foot], b)[1] as i32 - crate::dpsmeter::COLUMN[3]).max(0)
        } else {
            0
        };
        Some(Box::new(Own { sheet: self.extras.tally.sheet(look, self.session.now() as i64), columns: c.dps_columns, under, lit: self.extras.pointer.and_then(|f| self.on_meter(f)) }))
    }

    /// What of the panel frame point `f` is on, with nothing over it.
    fn on_meter(&self, f: [f32; 2]) -> Option<Do> {
        self.meter_at(f, self.hud.as_ref()?.2.pick(f))
    }

    fn meter_at(&self, f: [f32; 2], pick: Option<Pick>) -> Option<Do> {
        if self.mode != 0 || self.hud_moving() || self.extras_over() || self.floats.covers(f) || self.links.covers(f) || crate::hideui::hidden() {
            return None;
        }
        match pick? {
            Pick::Meter(crate::dpsmeter::Hit::Own(d)) => Some(d),
            _ => None,
        }
    }

    pub(super) fn meter_do(&mut self, d: Do) {
        let set = |f: &dyn Fn(&mut ClientOptions)| {
            let mut c = crate::settings::client();
            f(&mut c);
            crate::settings::set_client(c);
            if let Err(e) = crate::settings::save_client() {
                crate::say(&format!("the DPS meter's setting was not kept: {e}"));
            }
        };
        match d {
            Do::Sort(m) => set(&|c| c.dps_sort = m),
            Do::View(v) => set(&|c| c.dps_view = v),
            Do::Mercs => set(&|c| c.dps_hide_mercenary = !c.dps_hide_mercenary),
            Do::Turn(by) => self.extras.tally.turn(by),
            Do::Reset => self.extras.tally.reset(),
            // a longer list's next page
            Do::Row(_) => {
                let first = self.meter.first;
                let to = self.hud.as_ref().map_or(0, |h| h.2.meter_page(first));
                if to == first {
                    return;
                }
                self.meter.first = to;
                self.cues.push(Cue::Ui(8));
                return;
            }
        }
        self.meter.first = 0;
        self.cues.push(Cue::Ui(8));
    }

    /// The card of the line or the button the mouse rests on; `hud` as it was just drawn.
    pub(super) fn draw_meter_tip(&mut self, hud: &crate::hud::Hud, r: &mut crate::ui::UiRaster, now: i64) {
        let over = self.extras.pointer.and_then(|f| self.meter_at(f, hud.pick(f)));
        let key = over.map(|d| match d {
            Do::Row(i) => i as i64,
            Do::Sort(m) => 1000 + m as i64,
            Do::View(v) => 1100 + v as i64,
            Do::Turn(by) => 1200 + i64::from(by),
            Do::Mercs => 1300,
            Do::Reset => 1301,
        });
        self.extras.meter_rest.step(now, key, false);
        let Some(d) = over.filter(|_| self.extras.meter_rest.up) else { return };
        let Some(own) = self.meter_own() else { return };
        let Some(t) = tip(&own, d) else { return };
        let b = Beyond::of(self.hud_size);
        let Some(of) = hudlayout::drawn(Piece::Meter) else { return };
        // level with the line
        let y = self.extras.pointer.map_or(of[1], |f| f[1] - 24.0).clamp(of[1], of[3]);
        super::floatsplay::tip_beside(r, &t, [of[0], y, of[2], of[3]], b.screen());
    }
}

fn tip(own: &Own, d: Do) -> Option<Tip> {
    let s = &own.sheet;
    let one = |title: &str, line: &str| Some(Tip { title: title.into(), ink: GOLD, lines: vec![(line.into(), WHITE)], ..Default::default() });
    let Do::Row(i) = d else {
        return match d {
            Do::Turn(1) => one("Older Fight", "Look back at the last fights, one by one."),
            Do::Turn(_) => one("Newer Fight", "Back toward the fight you are in."),
            Do::Mercs if s.mercs == Some(false) => one("Mercs", "Mercenaries are counted. Click to leave them out."),
            Do::Mercs => one("Mercs", "Mercenaries are left out. Click to count them."),
            Do::Reset => one("Reset", "Clears every fight. One you are in is counted from now on."),
            Do::View(crate::dpsmeter::View::Overall) => one("Overall", &format!("All your fights put together: {} so far. Walks between them are not counted.", thousands(i64::from(s.fights)))),
            _ => None,
        };
    };
    let e = s.rows.get(i)?;
    let words = [("Damage", Metric::Damage), ("Healing", Metric::Healing), ("Damage taken", Metric::Taken), ("Power given", Metric::Power)];
    let mut lines = vec![];
    // what it is ranked by first
    let mut all: Vec<_> = words.into_iter().filter(|w| w.1 == s.sort || e.all[w.1 as usize] > 0).collect();
    all.sort_by_key(|w| w.1 != s.sort);
    for (n, (word, m)) in all.into_iter().enumerate() {
        let v = e.all[m as usize];
        lines.push((format!("{word}: {} ({} {})", thousands(v as i64), rate(e.rates[m as usize]), m.unit()), if n == 0 { GOLD } else { WHITE }));
        if n == 0 {
            lines.push((format!("{} of the group's total", percent(e.share)), WHITE));
            if let Some(l) = e.lately {
                lines.push((format!("{} {} in the last 10 seconds", rate(l), m.unit()), WHITE));
            }
            let part = |v: u64| format!("{} ({})", thousands(v as i64), percent(v as f64 / e.all[m as usize].max(1) as f64));
            if e.pet > 0 {
                lines.push((format!("Pet: {}", part(e.pet)), WHITE));
            }
            if e.merc > 0 {
                lines.push((format!("Mercs: {}", part(e.merc)), WHITE));
            }
        }
    }
    lines.push((format!("Fighting for {} of {}", clock(e.time / 1000), clock(s.ms / 1000)), DIM));
    if e.left {
        lines.push(("No longer in your group".into(), DIM));
    }
    let title = e.owner.as_ref().map_or(e.name.clone(), |o| format!("{}, {o}'s merc", e.name));
    Some(Tip { title, ink: GOLD, lines, ..Default::default() })
}

//! The abilities: every one the character has, in the order it keeps them, with
//! where each is on the bars. One is dragged onto a bar, put on or taken off by a
//! right click, and moved among the others by dropping it on one.

use super::pane::{LINE, MUTED, Pane, TAB};
use super::{Act, Carry};
use crate::extras::field::Field;
use crate::abilitysort::Sort;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use net::dump::Ability;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Book {
    pub field: Field,
    pub top: i32,
    pub most: i32,
    /// 0 every one, 1 those on the bars
    pub tab: usize,
}

const TABS: [&str; 2] = ["All", "On My Bars"];
const ROW: f32 = 28.0;
/// The order's button, beside the search.
const SORT: f32 = 74.0;
/// The tabs, under the search.
const TOP: f32 = 20.0;
/// A second column where there is room for one as wide.
const WIDE: f32 = 186.0;

/// The ones shown, in the list's order (`SpellBook::build`'s; the bars' own on their tab),
/// or by level.
pub fn list(all: &BTreeMap<i64, Ability>, tab: usize, field: &Field, sort: Sort) -> Vec<i64> {
    let mut v: Vec<&Ability> = all.values().filter(|a| a.display_index < 252 && a.p14 != 0 && field.keeps(&a.name) && (tab == 0 || a.valid != 0)).collect();
    if tab == 1 && sort == Sort::Own {
        v.sort_by_key(|a| a.slot);
    } else {
        v.sort_by_key(|a| sort.place(a));
    }
    v.into_iter().map(|a| a.id).collect()
}

/// So many seconds, short: two of its parts at most.
pub fn time(s: i64) -> String {
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    match (h, m, s) {
        (0, 0, s) => format!("{s} sec"),
        (0, m, 0) => format!("{m} min"),
        (0, m, s) => format!("{m}m {s}s"),
        (h, 0, _) => format!("{h} hr"),
        (h, m, _) => format!("{h}h {m}m"),
    }
}

/// What a card says of an ability under its name, its figures two to a line (`tip_lines`);
/// `key`: the one that uses it. (The game's own words for its target and its weapons.)
pub fn facts(vui: &vi::ui::Vui, a: &Ability, key: Option<&str>) -> Vec<(String, [f32; 4])> {
    let mut f = vec![
        ("Cast", if a.cast_time > 0 { time(a.cast_time) } else { "Instant".into() }),
        ("Recast", if a.cooldown > 0 { time(a.cooldown) } else { "None".into() }),
        ("Power", if a.power_cost > 0 { a.power_cost.to_string() } else { "None".into() }),
    ];
    if a.range > 0.0 {
        f.push(("Range", if a.range.fract() == 0.0 { format!("{:.0}", a.range) } else { format!("{:.1}", a.range) }));
    }
    f.push(("Level", a.level.to_string()));
    if let Some(k) = key {
        f.push(("Key", k.to_string()));
    }
    f.push(("Affects", crate::spellbook::target_word(vui, a)));
    let mut lines: Vec<(String, [f32; 4])> = f.chunks(2).map(|c| (c.iter().map(|(n, v)| format!("{n}: {v}")).collect::<Vec<_>>().join("\t") + if c.len() == 1 { "\t" } else { "" }, WHITE)).collect();
    // (a line of its own; one longer than the card is broken over as many as it takes)
    let mut more = |n: &str, v: String| lines.push((format!("{n}: {v}") + if v.chars().count() < 24 { "\t" } else { "" }, WHITE));
    if let Some(w) = crate::spellbook::weapon_words(vui, a) {
        more("Needs", w);
    }
    if !a.parts.is_empty() {
        more("Uses", a.parts.iter().map(|p| p.name.trim()).collect::<Vec<_>>().join(", "));
    }
    lines
}

/// Where a memorized one is, said.
pub fn place(a: &Ability) -> Option<String> {
    (a.valid != 0 && a.slot >= 0).then(|| format!("Bar {} slot {}", a.slot / 10 + 1, a.slot % 10 + 1))
}

impl Book {
    pub fn draw(&mut self, p: &mut Pane, all: &BTreeMap<i64, Ability>, level: i64, carry: Option<Carry>, now: i64) {
        let sort = crate::settings::ability_sort();
        p.field(&mut self.field, [0.0, 0.0, p.w - SORT - 4.0, LINE], "Search your abilities", now);
        p.button([p.w - SORT, 0.0, SORT, LINE], sort.name(), false, Act::SpellOrder);
        let ids = list(all, self.tab, &self.field, sort);
        let on_bars = all.values().filter(|a| a.valid != 0 && a.p14 != 0 && a.display_index < 252).count();
        p.right(p.w - 1.0, TOP + 3.0, 0.52, MUTED, &match (self.field.on(), ids.len()) {
            (true, n) => format!("{n} found"),
            (_, 1) => "1 ability".to_string(),
            (_, n) => format!("{n} abilities"),
        });
        let well = [0.0, TOP + TAB, p.w, p.h - TOP - TAB];
        p.well(well);
        p.tabs(TOP, p.w * 0.72, &[TABS[0].to_string(), format!("{} ({on_bars})", TABS[1])], self.tab);
        let (y0, room) = (well[1] + 2.0, well[3] - 4.0);
        let cols = ((p.w / WIDE).floor() as i32).max(1);
        let rows = ((room / ROW).floor() as i32).max(1);
        let n = (ids.len() as i32 + cols - 1) / cols;
        self.most = (n - rows).max(0);
        self.top = self.top.clamp(0, self.most);
        let bar = if self.most > 0 { 6.0 } else { 0.0 };
        let cw = (p.w - 3.0 - bar) / cols as f32;
        for r in 0..rows {
            for c in 0..cols {
                let i = (self.top + r) * cols + c;
                let Some(a) = ids.get(i as usize).and_then(|id| all.get(id)) else { continue };
                let at = [1.5 + c as f32 * cw, y0 + r as f32 * ROW, cw, ROW];
                let on = p.row(at, (self.top + r) as usize, false);
                let held = carry == Some(Carry::Ability(a.id));
                p.rect([at[0] + 4.6, at[1] + 2.8, 32.2, ROW - 5.0], [0.0, 0.0, 0.0, 0.85]);
                p.gem(a.icon_back, a.icon_front, [at[0] + 5.6, at[1] + 3.6, 30.2, ROW - 6.8], if held { 0.35 } else { 1.0 });
                let hard = a.level > level;
                let ink = if hard { [0.92, 0.42, 0.40, 1.0] } else if on { GOLD } else { WHITE };
                // where it is on the bars, a stone of its own at the side
                let there = (a.valid != 0 && a.slot >= 0).then(|| format!("Bar {} - {}", a.slot / 10 + 1, (a.slot % 10 + 1) % 10));
                let tag = there.as_ref().map_or(0.0, |s| p.width(0.46, s) + 9.0);
                if let Some(s) = &there {
                    let r = [at[0] + cw - tag - 5.0, at[1] + ROW / 2.0 - 5.8, tag, 11.6];
                    p.shape(Shape::Round, r, 2.0, [0.085, 0.100, 0.142, 1.0]);
                    p.middle(r, 0.46, [0.92, 0.80, 0.52, 1.0], s);
                }
                let s = p.fit(0.62, &a.name, cw - 48.0 - tag);
                p.text(at[0] + 41.0, at[1] + 1.4, 0.62, ink, &s);
                p.text(at[0] + 41.0, at[1] + 13.8, 0.48, if hard { [0.80, 0.46, 0.42, 1.0] } else { DIM }, &format!("Level {}", a.level));
                p.hit(at, Act::Ability(a.id));
            }
        }
        if ids.is_empty() {
            let s = match (self.field.on(), self.tab) {
                (true, _) => "Nothing by that name.",
                (_, 1) => "Nothing on your bars. Click an ability under All to put it on one.",
                _ => "You have no abilities yet.",
            };
            p.empty(well, s);
        }
        p.scroll(p.w - 5.5, y0, room, rows, n, self.top);
    }

    pub fn scroll(&mut self, d: i32) {
        self.top = (self.top + d).clamp(0, self.most);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_the_characters_order_and_the_bars_is_the_bars() {
        let a = |id, name: &str, index, slot, on: i64| (id, Ability { id, name: name.into(), display_index: index, slot, valid: on, p14: 1, ..Default::default() });
        let all: BTreeMap<i64, Ability> = [a(1, "Smite", 2, 11, 1), a(2, "Minor Heal", 0, -1, 0), a(3, "Heal", 1, 3, 1), a(4, "Gone", 252, 0, 0)].into();
        let mut f = Field::default();
        assert_eq!(list(&all, 0, &f, Sort::Own), [2, 3, 1]);
        assert_eq!(list(&all, 1, &f, Sort::Own), [3, 1]);
        let mut leveled = all.clone();
        for (id, level) in [(1, 9), (2, 20), (3, 4)] {
            leveled.get_mut(&id).unwrap().level = level;
        }
        assert_eq!(list(&leveled, 0, &f, Sort::Low), [3, 1, 2]);
        assert_eq!(list(&leveled, 0, &f, Sort::High), [2, 1, 3]);
        assert_eq!(list(&leveled, 1, &f, Sort::High), [1, 3]);
        f.text = "heal".into();
        assert_eq!(list(&all, 0, &f, Sort::Own), [2, 3]);
        assert_eq!(place(&all[&1]).as_deref(), Some("Bar 2 slot 2"));
        assert_eq!(place(&all[&2]), None);
    }
}

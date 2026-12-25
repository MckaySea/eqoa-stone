//! The modern PC ability page (`spellbook::SpellBook`): the level tabs in
//! the top bar, the tab's abilities as named rows with their icons on the
//! left, the memorized bars in the middle, and the selected spell's stats
//! and description on the right with its own wheel scrolling. The rows,
//! tabs, slots and description box are noted in the book's own `hits`, so
//! the book keeps its window tree, keys and server requests (`spellbook`).
//!
//! Hovering a spell row selects it and fills the detail pane (as the modern
//! inventory's hover does); one click opens its action menu beside the row.
//! In the slot-choosing mode the middle card lists the bar's ten slots, one
//! click selects a slot and a second click (or Enter) memorizes the spell
//! there. Controller mode and a frame without the dense font stay on the
//! stock PS2 book.

use super::menus::{self, DETAIL, IROWS, LEFT, PREVIEW};
use super::paint::{DIM, GOLD, WHITE};
use super::shape::Shape;
use crate::client_image::Menus;
use crate::spellbook::{DESC, Out, PC_PAGE, SLOT, SpellBook, TAB};
use crate::ui::Layout;
use net::dump::Ability;
use render::ui::Anchor;
use std::collections::BTreeMap;
use vi::ui::Vui;

/// The ability rows shown at once in the left card.
pub const ROWS: i32 = IROWS;

/// The middle card (the inventory's character-preview hole), its slot rows
/// and their geometry.
const MID: [f32; 4] = PREVIEW;
const SLOT_Y: f32 = 72.0;
const SLOT_H: f32 = 28.0;
const SLOT_STEP: f32 = 31.0;

fn hit(r: [f32; 4]) -> [i32; 4] {
    [r[0].round() as i32, r[1].round() as i32, r[2].round() as i32, r[3].round() as i32]
}

/// The left card's row `i` from the top of the visible list (the same
/// geometry as the modern inventory's rows).
pub fn row_rect(i: i32) -> [f32; 4] {
    menus::inv_row_rect(i)
}

/// The ability row under frame point `p`, if one is shown.
pub fn row_at(p: [f32; 2], count: i32, top: i32) -> Option<i32> {
    menus::inv_row_at(p, count, top)
}

/// The middle card's row `i` (0 to 9) from the top of the bar page.
pub fn slot_row_rect(i: i32) -> [f32; 4] {
    let y = SLOT_Y + i as f32 * SLOT_STEP;
    [MID[0] + 8.0, y, MID[2] - 8.0, y + SLOT_H]
}

/// The slot row under frame point `p` on the bar page starting at `first`.
pub fn slot_at(p: [f32; 2], first: i32, count: i32) -> Option<i32> {
    let x0 = MID[0] + 8.0;
    let x1 = MID[2] - 8.0;
    if p[0] < x0 || p[0] > x1 || p[1] < SLOT_Y {
        return None;
    }
    let rel = p[1] - SLOT_Y;
    let i = (rel / SLOT_STEP).floor() as i32;
    if !(0..10).contains(&i) || rel - i as f32 * SLOT_STEP > SLOT_H {
        return None;
    }
    let slot = first + i;
    (slot >= 0 && slot < count).then_some(slot)
}

/// The bar page chip `k` of `pages` in the middle card's header.
pub fn page_rect(k: i32, pages: i32) -> [f32; 4] {
    let (w, gap) = (22.0, 3.0);
    let total = pages as f32 * (w + gap) - gap;
    let x = (MID[2] - 8.0) - total + k as f32 * (w + gap);
    [x, 53.0, x + w, 66.0]
}

/// Where an ability row's name starts, past its icon slot.
pub const NAME_DX: f32 = 51.0;

/// The icon slot of ability row `rr`: the slot box, then the gem art's
/// destination (position and size) and the front pictogram's. The disc
/// stores the art in the top-left 46x34 of a 64x64 surface (the HUD's spell
/// gems use the same crop), so the slot takes that shape and the art fills
/// it with a 2 px inset; the 22x22 pictogram sits over it in proportion, as
/// the stock book's `draw_icon` places it.
pub fn icon_slot(rr: [f32; 4]) -> ([f32; 4], [i32; 2], [i32; 2], [i32; 2], [i32; 2]) {
    let slot_box = [rr[0] + 3.0, rr[1] + 2.0, rr[0] + 45.0, rr[3] - 2.0];
    let tile = [slot_box[0] + 2.0, slot_box[1] + 2.0, slot_box[2] - 2.0, slot_box[3] - 2.0];
    let (tw, th) = (tile[2] - tile[0], tile[3] - tile[1]);
    let back_at = [tile[0].round() as i32, tile[1].round() as i32];
    let back_size = [tw.round() as i32, th.round() as i32];
    let front_at = [(tile[0] + 13.0 * tw / 46.0).round() as i32, (tile[1] + 6.0 * th / 34.0).round() as i32];
    let front_size = [(22.0 * tw / 46.0).round() as i32, (22.0 * th / 34.0).round() as i32];
    (slot_box, back_at, back_size, front_at, front_size)
}

/// Draw the modern PC ability page in place of the stock book, returning
/// what it asks of the client (the held keys' steps and any sounds).
pub fn draw(book: &mut SpellBook, vui: &Vui, r: &mut dyn Layout, abilities: &BTreeMap<i64, Ability>, class: i32, bars: i32, now: i64) -> Vec<Out> {
    let mut out = Vec::new();
    let count = book.rows.len() as i32;
    let popup_open = book.popup.visible;
    let inspect_open = book.inspect.visible || book.inspect_due;
    // hovering a spell row selects it, as the modern inventory's hover does
    if !popup_open && !inspect_open && (book.mode == 0 || book.mode == 1) {
        if let Some(row) = book.pointer.and_then(|p| row_at(p, count, book.top)) {
            if row != book.sel {
                book.sel = row;
                book.reset_fade(now);
            }
        }
    }
    // the wheel may have scrolled the list away from the selection; the
    // view follows the selection only when the selection itself moved
    let max_top = (count - ROWS).max(0);
    book.top = book.top.clamp(0, max_top);
    if book.sel != book.pc_last_sel {
        if book.sel >= 0 && book.sel < count {
            if book.sel < book.top {
                book.top = book.sel;
            }
            if book.sel >= book.top + ROWS {
                book.top = book.sel - (ROWS - 1);
            }
        }
        book.pc_last_sel = book.sel;
    }
    book.build_text(vui, abilities);
    let sel_row = (book.sel >= 0).then(|| book.rows.get(book.sel as usize)).flatten().copied();
    let sel_ability = sel_row.and_then(|row| abilities.get(&row.id));
    let sel_slot = sel_ability.map(|a| a.slot).unwrap_or(-1);
    let held_name = abilities.get(&book.held.id).map_or("", |a| a.name.as_str());

    menus::draw_backdrop(r);
    r.anchor(Anchor::Middle);

    // Top bar: the title, the level tabs and the memorized count.
    let tab_count = book.tab_count.max(1);
    let tabs: Vec<String> = (0..tab_count).map(|k| vui.words.get(1729 + k, vui.language).to_string()).collect();
    let tab = book.tab.clamp(0, tab_count - 1) as usize;
    let summary = format!("{} memorized", book.slots.len());
    let tab_hits = menus::top_bar(r, "Abilities", &tabs, (!book.field.on()).then_some(tab), book.pointer, &summary);
    for (k, rr) in tab_hits.iter().enumerate() {
        book.hits.push(hit(*rr), TAB + k as i32);
    }

    // Left card: the tab's abilities as named rows with their icons.
    menus::card(r, LEFT);
    menus::heading(r, 19.0, 54.5, "ABILITIES");
    if book.mode == 1 {
        let s = menus::fit(r, 0.56, &format!("Placing: {held_name}"), 142.0);
        menus::text_right(r, LEFT[2] - 10.0, 55.0, 0.56, GOLD, &s);
    }
    if count == 0 {
        menus::text_center(r, (LEFT[0] + LEFT[2]) / 2.0, 220.0, 0.72, DIM, if book.field.on() { "Nothing matches" } else { "No abilities" });
    }
    if book.mode == 0 {
        book.field.draw(r, [LEFT[2] - 126.0, 51.5, 118.0, 15.0], now);
    }
    let list_hover = book.pointer.is_some_and(|p| menus::in_rect(LEFT, p));
    for i in 0..ROWS {
        let row = book.top + i;
        let rr = row_rect(i);
        let (w, h) = (rr[2] - rr[0], rr[3] - rr[1]);
        if row < 0 || row >= count {
            menus::tile(r, rr[0], rr[1], w, h, menus::ROW_OFF);
            continue;
        }
        let Some(data) = book.rows.get(row as usize).copied() else { continue };
        let Some(a) = abilities.get(&data.id) else { continue };
        let active = row == book.sel;
        menus::row_ground(r, rr, active);
        let (slot_box, back_at, back_size, front_at, front_size) = icon_slot(rr);
        let (sw, sh) = (slot_box[2] - slot_box[0], slot_box[3] - slot_box[1]);
        menus::tile(r, slot_box[0], slot_box[1], sw, sh, [0.14, 0.155, 0.19, 0.95]);
        menus::rim(r, slot_box[0], slot_box[1], sw, sh, if active { GOLD } else { menus::FAINT });
        if data.back != -1 && r.has(data.back as u32) {
            r.stretch_blit(data.back as u32, 0, back_at, back_size, [0, 0], [46, 34], 3, 1.0);
        }
        if data.front != -1 && data.front != 0 && r.has(data.front as u32) {
            r.stretch_blit(data.front as u32, 0, front_at, front_size, [0, 0], [22, 22], 3, 1.0);
        }
        let slot = book.slots.iter().find(|s| s.0 == data.id).map(|s| s.1);
        let badge = slot.map(|sl| menus::fit(r, 0.52, &format!("Bar {} #{}", sl / 10 + 1, sl % 10 + 1), 78.0));
        let name_w = if badge.is_some() { 104.0 } else { 162.0 };
        let name = menus::fit(r, 0.72, &a.name, name_w);
        menus::text(r, rr[0] + NAME_DX, rr[1] + 4.0, 0.72, if active { GOLD } else { WHITE }, &name);
        menus::text(r, rr[0] + NAME_DX, rr[1] + 20.2, 0.54, menus::MUTED, &format!("Level {}", a.level));
        if let Some(b) = badge.as_deref() {
            menus::text_right(r, rr[0] + 214.0, rr[1] + 20.4, 0.52, if active { GOLD } else { [0.82, 0.74, 0.50, 1.0] }, b);
        }
        book.hits.push(hit(rr), row);
    }
    menus::scrollbar(r, LEFT[2] - 5.0, menus::IROW_Y, IROWS as f32 * menus::IROW_STEP - 2.0, ROWS, count, book.top, list_hover);

    // Right card: the selected spell's stats and description, scrolling
    // with the wheel when it runs past the pane.
    menus::card(r, DETAIL);
    let x0 = DETAIL[0] + 12.0;
    let tw = 178.0;
    let right = DETAIL[2] - 12.0;
    let detail_hover = book.pointer.is_some_and(|p| menus::in_rect(DETAIL, p));
    if let Some(a) = sel_ability {
        let mut y = 56.0;
        for line in menus::wrap(r, 0.82, &a.name, tw).iter().take(2) {
            menus::bold(r, x0, y, 0.82, GOLD, line);
            y += 19.0;
        }
        y += 2.0;
        menus::divider(r, x0, y, tw);
        y += 7.0;
        let mut body: Vec<(String, [f32; 4], f32)> = Vec::new();
        let stats_full = String::from_utf16_lossy(&book.text);
        for line in stats_full.split('\n').skip(1) {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            for w in menus::wrap(r, 0.64, line, tw) {
                body.push((w, DIM, 0.64));
            }
        }
        if let Some(sl) = book.slots.iter().find(|s| s.0 == a.id).map(|s| s.1) {
            body.push((format!("Memorized: Bar {} slot {}", sl / 10 + 1, sl % 10 + 1), GOLD, 0.64));
        }
        if !body.is_empty() {
            body.push((String::new(), WHITE, 0.64));
        }
        let desc = String::from_utf16_lossy(&book.desc);
        for line in menus::wrap(r, 0.68, &desc, tw) {
            body.push((line, WHITE, 0.68));
        }
        if a.id != book.desc_of {
            book.desc_of = a.id;
            book.desc_top = 0;
        }
        let line_h = 14.5;
        let avail = (DETAIL[3] - 12.0) - y;
        let visible = (avail / line_h).floor().max(1.0) as i32;
        let total = body.len() as i32;
        let max_scroll = (total - visible).max(0);
        book.pc_desc_max = max_scroll;
        book.desc_top = book.desc_top.clamp(0, max_scroll);
        book.more = max_scroll > 0 && book.mode == 0;
        for k in 0..visible {
            if let Some((line, color, scale)) = body.get((book.desc_top + k) as usize) {
                if !line.is_empty() {
                    menus::text(r, x0, y + k as f32 * line_h, *scale, *color, line);
                }
            }
        }
        if max_scroll > 0 {
            let sx = right - 8.0;
            let (sy, sh) = (y, (DETAIL[3] - 12.0) - 2.0 - y);
            r.shape(Shape::Round, [sx + 0.5, sy, 3.0, sh], 1.5, [0.13, 0.15, 0.20, 0.9]);
            let track = sh - 2.0;
            let thumb = (track * visible as f32 / total as f32).max(20.0);
            let t = book.desc_top as f32 / max_scroll as f32;
            r.shape(Shape::Round, [sx + 0.25, sy + 1.0 + (track - thumb) * t, 3.5, thumb], 1.75, if detail_hover { [0.62, 0.68, 0.80, 1.0] } else { [0.36, 0.40, 0.49, 1.0] });
        }
        if book.mode == 0 {
            book.hits.push(hit(DETAIL), DESC);
        }
    } else {
        menus::text_center(r, (DETAIL[0] + DETAIL[2]) / 2.0, 214.0, 0.74, DIM, "Hover a spell");
        menus::text_center(r, (DETAIL[0] + DETAIL[2]) / 2.0, 233.0, 0.64, menus::MUTED, "to inspect it");
    }

    // Middle card: the memorized bar (or the slot chooser while memorizing).
    menus::card(r, MID);
    let slot_count = book.slot_count_for(bars).max(1);
    book.pc_slot_count = slot_count;
    let pages = ((slot_count + 9) / 10).max(1);
    let page = if book.mode == 2 {
        (book.slot / 10).clamp(0, pages - 1)
    } else if sel_slot >= 0 && sel_slot < slot_count as i64 {
        (sel_slot / 10) as i32
    } else {
        0
    };
    let first = page * 10;
    let mx0 = MID[0] + 10.0;
    if super::stone::on() {
        menus::heading(r, mx0, 54.5, if book.mode == 2 { "SLOT" } else { "MEMORIZED" });
    } else {
        menus::text(r, mx0, 55.0, 0.58, if book.mode == 2 { GOLD } else { menus::MUTED }, if book.mode == 2 { "SLOT" } else { "MEMORIZED" });
    }
    if book.mode == 2 && pages > 1 {
        for k in 0..pages {
            let rr = page_rect(k, pages);
            let active = k == page;
            let hovered = book.pointer.is_some_and(|p| menus::in_rect(rr, p));
            menus::tile(r, rr[0], rr[1], rr[2] - rr[0], rr[3] - rr[1], if active { menus::ROW_SEL } else if hovered { menus::CHIP } else { menus::ROW_OFF });
            menus::rim(r, rr[0], rr[1], rr[2] - rr[0], rr[3] - rr[1], if active { menus::GOLD_LINE } else { menus::CHIP_EDGE });
            menus::text_center(r, (rr[0] + rr[2]) / 2.0, rr[1] + 0.4, 0.56, if active || hovered { GOLD } else { menus::MUTED }, &(k + 1).to_string());
            book.hits.push(hit(rr), PC_PAGE + k);
        }
    } else if pages > 1 {
        menus::text_right(r, MID[2] - 10.0, 55.0, 0.56, menus::MUTED, &format!("Bar {}/{}", page + 1, pages));
    }
    let hovered_slot = if book.mode == 2 { book.pointer.and_then(|p| slot_at(p, first, slot_count)) } else { None };
    for i in 0..10 {
        let slot_idx = first + i;
        if slot_idx >= slot_count {
            break;
        }
        let rr = slot_row_rect(i);
        let name = book.slots.iter().find(|s| s.1 == slot_idx as i64).and_then(|s| abilities.get(&s.0)).map_or("", |a| a.name.as_str());
        if book.mode == 2 {
            let selected = slot_idx == book.slot;
            let hovered = hovered_slot == Some(slot_idx);
            menus::tile(r, rr[0], rr[1], rr[2] - rr[0], rr[3] - rr[1], if selected { menus::ROW_SEL } else if hovered { menus::CHIP } else { menus::ROW });
            menus::rim(r, rr[0], rr[1], rr[2] - rr[0], rr[3] - rr[1], if selected { menus::GOLD_LINE } else if hovered { menus::CHIP_EDGE } else { menus::FAINT });
            if selected {
                r.shape(Shape::Round, [rr[0] + 2.2, rr[1] + 7.0, 2.4, rr[3] - rr[1] - 14.0], 1.2, GOLD);
            }
            menus::text(r, rr[0] + 6.0, rr[1] + 7.6, 0.58, if selected { GOLD } else { menus::MUTED }, &(slot_idx + 1).to_string());
            let n = menus::fit(r, 0.66, if name.is_empty() { "Empty" } else { name }, rr[2] - rr[0] - 34.0);
            menus::text(r, rr[0] + 28.0, rr[1] + 6.8, 0.66, if name.is_empty() { menus::MUTED } else if selected { GOLD } else { WHITE }, &n);
            book.hits.push(hit(rr), SLOT + slot_idx);
        } else {
            let mine = name.is_empty() == false && book.slots.iter().any(|s| s.1 == slot_idx as i64 && sel_row.is_some_and(|r| r.id == s.0));
            menus::tile(r, rr[0], rr[1], rr[2] - rr[0], rr[3] - rr[1], menus::ROW_OFF);
            menus::rim(r, rr[0], rr[1], rr[2] - rr[0], rr[3] - rr[1], if mine { menus::GOLD_LINE } else { menus::FAINT });
            menus::text(r, rr[0] + 6.0, rr[1] + 7.6, 0.58, if mine { GOLD } else { menus::MUTED }, &(slot_idx + 1).to_string());
            let n = menus::fit(r, 0.66, if name.is_empty() { "Empty" } else { name }, rr[2] - rr[0] - 34.0);
            menus::text(r, rr[0] + 28.0, rr[1] + 6.8, 0.66, if name.is_empty() { menus::MUTED } else if mine { GOLD } else { WHITE }, &n);
        }
    }
    if book.mode == 2 {
        let s = menus::fit(r, 0.5, "Wheel picks  Enter memorizes", 146.0);
        menus::text_center(r, (MID[0] + MID[2]) / 2.0, MID[3] - 18.0, 0.5, menus::MUTED, &s);
    } else if book.mode == 1 {
        let s = menus::fit(r, 0.52, "Click a spell row to place it", 144.0);
        menus::text_center(r, (MID[0] + MID[2]) / 2.0, MID[3] - 18.0, 0.52, GOLD, &s);
    }

    // Footer hints.
    match book.mode {
        0 if book.more => menus::footer(r, &[("Click", "Actions"), ("Q", "Read more"), ("Wheel", "Scroll"), ("Esc", "Back")]),
        0 => menus::footer(r, &[("Click", "Actions"), ("/", "Search"), ("Wheel", "Scroll"), ("Esc", "Back")]),
        1 => menus::footer(r, &[("Click", "Place"), ("Esc", "Cancel")]),
        _ => menus::footer(r, &[("Click", "Pick slot"), ("Enter", "Memorize"), ("Esc", "Back")]),
    }
    let _ = class;

    // The held up/down keys step the selection (`WndList`'s pulses).
    if book.flash.pulse(138) {
        book.up(now, &mut out);
    }
    if book.flash.pulse(139) {
        book.down(now, &mut out);
    }

    // The action menu beside the selected row.
    if book.popup.visible {
        let labels = book.popup.labels(vui, &Menus::default());
        if !labels.is_empty() {
            let row = (book.sel - book.top).clamp(0, ROWS - 1);
            let pos = menus::popup_pos(row, labels.len() as i32);
            book.popup.list.pos = pos;
            if let Some(p) = book.pointer {
                if let Some(h) = menus::popup_hover(r, pos, &labels, p) {
                    book.popup.list.sel = h;
                }
            }
            if book.popup.list.sel as usize >= labels.len() {
                book.popup.list.sel = labels.len() as i32 - 1;
            }
            let hits = menus::popup(r, pos, &labels, book.popup.list.sel);
            book.popup.list.hits.clear();
            for (i, rr) in hits.into_iter().enumerate() {
                book.popup.list.hits.push(hit(rr), i as i32);
            }
            let mut cues = Vec::new();
            if book.popup.list.flash.pulse(138) {
                book.popup.list.scroll(-1, now, &mut cues);
            }
            if book.popup.list.flash.pulse(139) {
                book.popup.list.scroll(1, now, &mut cues);
            }
            out.extend(cues.into_iter().map(Out::Sound));
        }
    }
    // The description whole, over the page.
    if std::mem::take(&mut book.inspect_due) {
        book.open_whole(vui, r);
    }
    if book.inspect.visible {
        let mut cues = Vec::new();
        book.inspect.draw(vui, r, &mut cues);
        out.extend(cues.into_iter().map(Out::Sound));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ability rows and slot rows hit where they are drawn: the middle
    /// card's ten slots are a row apart, the bar page chips sit inside the
    /// header, and points between rows hit nothing.
    #[test]
    fn ability_and_slot_rows_hit_where_they_are_drawn() {
        let p = |x: f32, y: f32| [x, y];
        assert_eq!(row_at(p(100.0, 68.0 + 38.0 * 2.0 + 12.0), 8, 0), Some(2));
        assert_eq!(row_at(p(100.0, 68.0 + 38.0 * 5.0 + 12.0), 12, 4), Some(9));
        assert_eq!(row_at(p(100.0, 68.0 + 36.5), 8, 0), None, "the gap between rows");
        assert_eq!(row_at(p(100.0, 68.0 + 38.0 * 3.0 + 12.0), 3, 0), None, "past the last ability");
        let center = |i: i32| {
            let r = slot_row_rect(i);
            [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]
        };
        assert_eq!(slot_at(center(0), 0, 10), Some(0));
        assert_eq!(slot_at(center(9), 10, 30), Some(19));
        assert_eq!(slot_at(center(5), 10, 12), None, "past the slots there are");
        assert_eq!(slot_at([center(0)[0], SLOT_Y + SLOT_H + 0.5], 0, 10), None, "between rows");
        for k in 0..4 {
            let r = page_rect(k, 4);
            assert!(r[0] >= MID[0] + 8.0 && r[2] <= MID[2] - 8.0, "page chip {k} inside the card: {r:?}");
            assert!(r[1] >= MID[1] + 4.0 && r[3] <= SLOT_Y, "page chip {k} above the rows: {r:?}");
        }
        let first = page_rect(0, 4);
        let last = page_rect(3, 4);
        assert!(first[2] + 2.0 <= last[0], "page chips do not overlap");
    }

    /// The ability rows' icons take up their whole slot: the 46x34 gem art
    /// fills the inset tile at its own shape, the pictogram sits over it in
    /// proportion, and the name starts clear of the wider slot.
    #[test]
    fn ability_icons_fill_their_slot() {
        for i in 0..ROWS {
            let rr = row_rect(i);
            let (slot_box, back_at, back_size, front_at, front_size) = icon_slot(rr);
            assert!(slot_box[0] >= rr[0] && slot_box[2] <= rr[2] && slot_box[1] >= rr[1] && slot_box[3] <= rr[3], "slot inside row {i}");
            assert_eq!(back_at, [(slot_box[0] + 2.0) as i32, (slot_box[1] + 2.0) as i32], "art inset 2 px");
            assert_eq!(back_at[0] + back_size[0], (slot_box[2] - 2.0) as i32, "art fills the slot across");
            assert_eq!(back_at[1] + back_size[1], (slot_box[3] - 2.0) as i32, "art fills the slot down");
            let aspect = back_size[0] as f32 / back_size[1] as f32;
            assert!((aspect - 46.0 / 34.0).abs() < 0.05, "the gem keeps its 46:34 shape: {back_size:?}");
            assert!(front_at[0] >= back_at[0] && front_at[1] >= back_at[1], "pictogram inside the art");
            assert!(front_at[0] + front_size[0] <= back_at[0] + back_size[0], "pictogram inside the art");
            assert!(front_at[1] + front_size[1] <= back_at[1] + back_size[1], "pictogram inside the art");
            assert!(rr[0] + NAME_DX >= slot_box[2] + 4.0, "name starts clear of the slot");
        }
    }
}

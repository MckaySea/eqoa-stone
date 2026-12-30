//! The Stone UI: what it adds to `itemmenu.rs`, kept out of the official file.

use super::*;

/// A float frame rectangle as a `pointer::Hits` box (`skin::menus`).
pub(super) fn hit_rect(r: [f32; 4]) -> [i32; 4] {
    [r[0].round() as i32, r[1].round() as i32, r[2].round() as i32, r[3].round() as i32]
}

impl ItemMenu {
    /// Whether the last draw used the modern PC inventory (`skin`).
    pub fn pc_skinned(&self) -> bool {
        self.pc_skin
    }

    /// The quantity picker, while it is asking.
    pub fn picker(&mut self) -> Option<&mut crate::quantity::Quantity> {
        (self.visible && self.focus == Focus::Quantity && self.quantity.visible).then_some(&mut self.quantity)
    }

    /// The PC inventory's search field, while its list has the keys.
    pub fn searchable(&self) -> bool {
        self.visible && self.pc_skin && self.focus == Focus::Menu && self.menu >= 0 && !self.bags_on() && self.tabs.is_none()
    }

    /// The item the inspect pane shows marked, or no longer: its place in the
    /// pack.
    pub fn mark(&mut self, mark: crate::extras::marks::Mark, inv: &ItemList, cues: &mut Vec<i32>) {
        let at = usize::try_from(self.detail_last_item).ok().and_then(|k| inv.items.get(k));
        match at {
            Some(it) if self.searchable() => {
                crate::extras::marks::toggle(&it.item.name, mark);
                cues.push(11);
            }
            _ => cues.push(9),
        }
    }

    /// The tabs' labels: the player's four game words, or a merc window's.
    pub(super) fn tab_labels(&self, vui: &Vui) -> Vec<String> {
        match &self.tabs {
            Some(t) => t.clone(),
            None => [437, 438, 1473, 439].iter().map(|&w| vui.words.get(w, vui.language).to_string()).collect(),
        }
    }

    /// An item's full inspect text without its name line: the tab's
    /// description, and for a wearable its stats and flavour text too (`skin`).
    pub(super) fn detail_body(&self, item: i32, info: &Info) -> String {
        let after_name = |text: String| {
            text.split_once('\n').map_or_else(String::new, |(_, body)| body.trim_start_matches(['\n', ' ']).to_string())
        };
        let equipment = || {
            let a = after_name(info.inv_equipment(item));
            let b = after_name(info.inv_stats(item));
            match (a.trim().is_empty(), b.trim().is_empty()) {
                (true, true) => String::new(),
                (true, false) => b,
                (false, true) => a,
                (false, false) => format!("{a}\n\n{b}"),
            }
        };
        let Some(it) = info.inv.items.get(item.max(0) as usize).filter(|_| item >= 0) else { return String::new() };
        if self.tabs.is_some() {
            return if infotext::is_wearable(it) { equipment() } else { after_name(info.inv_misc(item)) };
        }
        match self.menu {
            0 => after_name(info.inv_usable(item)),
            1 => equipment(),
            3 => after_name(info.inv_misc(item)),
            _ => after_name(info.inv_charged(item)),
        }
    }

    /// The modern PC inventory (`skin::menus`): tabs, item rows, the
    /// right-hand inspect pane, the item's action menu, then any windows the
    /// actions opened.
    pub(super) fn draw_pc(&mut self, vui: &Vui, r: &mut dyn Layout, info: &Info, cues: &mut Vec<i32>, now: i64, dt: f32) {
        if self.menu < 0 {
            self.draw_pc_picker(vui, r, info);
            if self.inspect.visible {
                self.inspect.draw(vui, r, cues);
            }
            if self.quantity.visible {
                self.quantity.draw(vui, r, cues);
            }
            if self.focus == Focus::MBox {
                self.mbox.draw(vui, r, now);
            }
            if self.focus == Focus::Edit {
                self.edit.draw(vui, r, now, cues);
            }
            let _ = dt;
            return;
        }
        // opened, or a search changed, with nothing on this tab: to the first that
        // has something
        if std::mem::take(&mut self.searched) && self.focus == Focus::Menu {
            let found = |k: usize| self.built.0.list.get(self.built.1[k]).is_some_and(|m| m.entries.iter().any(|e| e.sub.is_some()));
            let here = self.menu.clamp(0, 3) as usize;
            if !found(here)
                && let Some(t) = (0..self.tab_count() as usize).find(|&t| found(t))
            {
                (self.tab, self.menu) = (t as i32, t as i32);
                self.show_menu(true, now);
            }
        }
        let tab = self.menu.clamp(0, 3) as usize;
        let mut labels = self.tab_labels(vui);
        if self.field.on() && self.tabs.is_none() {
            for (k, l) in labels.iter_mut().enumerate().take(4) {
                let n = self.built.0.list.get(self.built.1[k]).map_or(0, |m| m.entries.iter().filter(|e| e.sub.is_some()).count());
                l.push_str(&format!("  {n}"));
            }
        }
        let (menu_idx, list_sel, list_top) = {
            let m = &self.menus[tab];
            (m.menu, m.list.sel, m.list.top)
        };
        let entries = self.built.0.list.get(menu_idx).map(|m| m.entries.clone()).unwrap_or_default();
        let rows_data: Vec<(i32, i32, i32, i32, i32)> = entries
            .iter()
            .filter(|e| e.id >= 0 && e.sub.is_some())
            .map(|e| (e.icon, e.id, e.number as i32, e.icon2, e.x08))
            .collect();
        let count = rows_data.len() as i32;
        let popup_open = self.menus[tab].sub.as_ref().is_some_and(|s| s.visible);
        // the list's rows too (the move action and the arrow keys count them)
        {
            let list = &mut self.menus[tab].list;
            list.items = entries
                .iter()
                .map(|e| {
                    if e.id < 0 || e.sub.is_none() {
                        return crate::wndlist::Row::default();
                    }
                    let mut flags = 1u32;
                    if e.word != -1 {
                        flags |= 2;
                    }
                    if e.icon2 != -1 {
                        flags |= if e.msg == 0x0805_0000 { 0x10 } else { 8 };
                    }
                    if e.number >= 2 {
                        flags |= 4;
                    }
                    if e.x08 != -1 {
                        flags |= 0x20;
                    }
                    crate::wndlist::Row { flags, icon: e.icon, icon2: e.icon2, x0c: e.x08, word: e.word, number: e.number }
                })
                .collect();
            list.sel = list_sel;
            list.top = list_top;
            if count == 0 {
                list.sel = 0;
                list.top = 0;
            } else {
                list.sel = list.sel.clamp(0, count - 1);
                list.top = list.top.clamp(0, (count - crate::skin::menus::IROWS).max(0));
                // in the modern PC list the wheel's scrolled view stays put
                // until the selection itself moves; the selection is then
                // kept in the rows shown
                if !self.pc_skin || self.pc_list_seen != Some((tab as i32, list.sel, count)) {
                    if list.sel < list.top {
                        list.top = list.sel;
                    }
                    if list.sel >= list.top + crate::skin::menus::IROWS {
                        list.top = list.sel - crate::skin::menus::IROWS + 1;
                    }
                }
            }
            // the arrow keys' held/repeated presses (`WndList::draw`'s pulses);
            // `scroll` keeps the console's six rows in view, the list here more
            let (at, view) = (list.sel, list.top);
            if list.flash.pulse(138) {
                list.scroll(-1, now, cues);
            }
            if list.flash.pulse(139) {
                list.scroll(1, now, cues);
            }
            if list.sel != at {
                list.top = view.min(list.sel).max(list.sel - crate::skin::menus::IROWS + 1);
            }
        }
        let (mut sel, top) = {
            let list = &self.menus[tab].list;
            (list.sel, list.top)
        };
        let moved = std::mem::take(&mut self.hover_dirty);
        if moved {
            if !popup_open && self.focus == Focus::Menu {
                self.hover_row = self.pointer.at().and_then(|p| crate::skin::menus::inv_row_at(p, count, top));
                if let Some(row) = self.hover_row {
                    sel = row;
                }
            } else {
                self.hover_row = None;
            }
        }
        let hover_row = if !popup_open && self.focus == Focus::Menu {
            self.hover_row.filter(|&row| row >= top && row < top + crate::skin::menus::IROWS && row < count)
        } else {
            None
        };
        self.menus[tab].list.sel = sel;
        self.menus[tab].list.top = top;
        self.pc_list_seen = Some((tab as i32, sel, count));

        let rows: Vec<crate::skin::menus::InvRow> = rows_data
            .iter()
            .map(|&(icon, id, number, icon2, x08)| {
                let it = info.inv.items.get(id.max(0) as usize);
                let badge = if icon2 == 140 { Some("unusable") } else if icon2 == 138 { Some("worn") } else if x08 == 1 { Some("!") } else { None };
                let mark = it.filter(|_| self.tabs.is_none()).and_then(|it| crate::extras::marks::of(&it.item.name));
                crate::skin::menus::InvRow { icon, name: it.map_or("", |it| it.item.name.as_str()), qty: number as i64, badge, mark }
            })
            .collect();
        let shown = rows_data.get(sel.max(0) as usize).map_or(-1, |&(_, id, ..)| id);
        if shown != self.detail_last_item {
            self.detail_last_item = shown;
            self.detail_scroll = 0;
        }
        let title = info.inv.items.get(shown.max(0) as usize).filter(|_| shown >= 0).map_or("", |it| it.item.name.as_str());
        let body = if shown >= 0 { self.detail_body(shown, info) } else { String::new() };
        let detail = (shown >= 0 && !title.is_empty()).then_some((title, body.as_str()));
        let summary = if self.tabs.is_none() { format!("{} / {} items", info.inv.items.len(), crate::inventory::pack_cap()) } else { String::new() };
        let detail_hover = self.pointer.at().is_some_and(|p| crate::skin::menus::in_rect(crate::skin::menus::DETAIL, p));
        let moving_name: Option<String> = if self.menus[tab].list.x60 {
            let row = self.menus[tab].list.sel_row;
            entries
                .get(row.max(0) as usize)
                .and_then(|e| info.inv.items.get(e.id.max(0) as usize).filter(|_| e.id >= 0))
                .map(|it| it.item.name.clone())
        } else {
            None
        };
        let mut scroll = self.detail_scroll;
        let layout = {
            let view = crate::skin::menus::InvView {
                title: if self.tabs.is_some() { "Mercenary" } else { "Inventory" },
                tabs: &labels,
                active_tab: tab,
                summary: &summary,
                rows: &rows,
                sel,
                top,
                hover: hover_row,
                pointer: self.pointer.at(),
                detail,
                detail_hover,
                moving: moving_name.as_deref(),
                searching: self.field.on(),
                marks: self.tabs.is_none(),
            };
            crate::skin::menus::inventory(r, &view, &mut scroll)
        };
        if self.tabs.is_none() && moving_name.is_none() {
            let l = crate::skin::menus::LEFT;
            self.field.draw(r, [l[2] - 126.0, 51.5, 118.0, 15.0], now);
        }
        self.detail_scroll = scroll;
        self.detail_max = layout.detail_max;
        self.tab_hits.clear();
        for (i, rr) in layout.tabs.iter().enumerate() {
            self.tab_hits.push(hit_rect(*rr), i as i32);
        }
        for m in &mut self.menus {
            m.list.hits.clear();
        }
        for (rr, row) in &layout.rows {
            self.menus[tab].list.hits.push(hit_rect(*rr), *row);
        }

        // The item's action menu, beside its row.
        if let Some(s) = self.menus[tab].sub.as_mut().filter(|s| s.visible) {
            let labels = s.labels(vui, &self.built.0);
            if moved
                && let Some(p) = self.pointer.at()
                && let Some(row) = crate::skin::menus::popup_hover(r, s.list.pos, &labels, p)
            {
                s.list.sel = row;
            }
            s.list.items = labels
                .iter()
                .map(|_| crate::wndlist::Row { flags: u32::MAX, icon: -1, icon2: -1, x0c: -1, word: -1, number: -1 })
                .collect();
            if s.list.sel as usize >= labels.len() {
                s.list.sel = labels.len().saturating_sub(1) as i32;
            }
            let hits = crate::skin::menus::popup(r, s.list.pos, &labels, s.list.sel);
            s.list.hits.clear();
            for (i, rr) in hits.into_iter().enumerate() {
                s.list.hits.push(hit_rect(rr), i as i32);
            }
            if s.list.flash.pulse(138) {
                s.list.scroll(-1, now, cues);
            }
            if s.list.flash.pulse(139) {
                s.list.scroll(1, now, cues);
            }
        }

        if self.inspect.visible {
            self.inspect.draw(vui, r, cues);
        }
        if self.quantity.visible {
            self.quantity.draw(vui, r, cues);
        }
        if self.focus == Focus::MBox {
            self.mbox.draw(vui, r, now);
        }
        if self.focus == Focus::Edit {
            self.edit.draw(vui, r, now, cues);
        }
        let _ = dt;
    }

    /// The quick-slot / weapon-set chooser in the modern skin (`skin::menus`).
    pub(super) fn draw_pc_picker(&mut self, vui: &Vui, r: &mut dyn Layout, info: &Info) {
        let labels = self.tab_labels(vui);
        let active = self.tab.clamp(0, labels.len().max(1) as i32 - 1) as usize;
        let item_name = info.inv.items.get(self.item.max(0) as usize).filter(|_| self.item >= 0).map(|it| it.item.name.as_str());
        let mut rows = Vec::new();
        let mut slots: Vec<i32> = Vec::new();
        let (heading, note);
        if self.menu == -1 {
            heading = "Quick Slot";
            note = "Choose a quick slot for this item, then press Enter.";
            let second = self.second_item_slots.is_some();
            let bars = if second { 2 } else { 1 };
            for bar in 0..bars {
                for i in 0..4usize {
                    let slot = (bar * 4 + i) as i32;
                    let current = if bar == 0 {
                        crate::inventory::find_by_quick_slot(info.inv, i as i64).and_then(|k| info.inv.items.get(k)).map(|it| it.item.name.clone())
                    } else {
                        self.second_item_slots.as_ref().and_then(|s| s.get(i).copied().flatten()).and_then(|k| info.inv.items.get(k)).map(|it| it.item.name.clone())
                    };
                    let fits = info.inv.items.get(self.item.max(0) as usize).filter(|_| self.item >= 0).is_some_and(|it| inventory::fits_quick_slot(it, i, self.gear.on));
                    let label = if second { format!("Bar {} Slot {}", bar + 1, i + 1) } else { format!("Slot {}", i + 1) };
                    rows.push(crate::skin::menus::PickRow { label, value: current.unwrap_or_else(|| "Empty".into()), enabled: fits });
                    slots.push(slot);
                }
            }
        } else {
            heading = "Weapon Set";
            note = "Choose a set, then press Enter to name it.";
            for i in 0..crate::gear::ENTRIES {
                let label = if i < crate::gear::SETS { format!("Set {}", i + 1) } else { "Bare hands".into() };
                let value = self.gear.names.get(i).cloned().unwrap_or_default();
                rows.push(crate::skin::menus::PickRow { label, value: if i < crate::gear::SETS { value } else { String::new() }, enabled: i < crate::gear::SETS });
                if i < crate::gear::SETS {
                    slots.push(i as i32);
                }
            }
        }
        let view = crate::skin::menus::PickerView {
            title: if self.tabs.is_some() { "Mercenary" } else { "Inventory" },
            tabs: &labels,
            active_tab: active,
            heading,
            item: item_name,
            note,
            rows: &rows,
            selected: self.slot,
        };
        let layout = crate::skin::menus::picker(r, &view);
        self.slot_hits.clear();
        for (rr, i) in &layout.rows {
            if let Some(&slot) = slots.get(*i as usize) {
                self.slot_hits.push(hit_rect(*rr), slot);
            }
        }
    }
}

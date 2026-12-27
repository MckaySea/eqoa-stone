//! The Stone UI: what it adds to `chat.rs`, kept out of the official file.

use super::*;

/// Whether what `copy_text` has is lines the player picked.
pub fn copy_picked() -> bool {
    FOR_COPY.with_borrow(|c| c.picked)
}

/// Every tab besides Main: those, and a channel's each (`CHANNEL_TABS`).
pub const PANES: usize = TABS + CHANNEL_TABS.len();

impl ChatSize {
    /// The same box in the PC skin (`chatlook`).
    pub fn tight(self) -> Self {
        Self { tight: true, ..self }
    }
}

impl Tabs {
    /// The tab LFG's lines go to, 0 for Main or none (closed).
    pub(super) fn lfg_at(&self) -> usize {
        match self.channels {
            true if self.alert.lfg_off => 0,
            true => channel_tab(Kind::Lfg),
            false => self.routes[Kind::Lfg.index()] as usize,
        }
    }
}

impl WndChat {
    /// LFG is what this window shows: its tab, or its own window.
    pub(super) fn lfg_shown(&self) -> bool {
        if self.pane_title.is_some() { self.lfg_pane } else { self.tabs.active > 0 && self.tabs.lfg_at() == self.tabs.active }
    }

    /// Channel Tabs on or off (`CHANNEL_TABS`): on, the player's own routes wait.
    /// `lfg`: the LFG channel is open (`settings::lfg_open`), and has its tab.
    pub fn set_channels(&mut self, on: bool, lfg: bool) {
        self.tabs.channels = on;
        self.tabs.alert.lfg_off = !lfg;
        self.tabs_changed();
    }

    pub(super) fn tabs_changed(&mut self) {
        for t in 1..=PANES {
            // Keep an orphaned tab's history parked if its last route is removed.
            // Its saved detach preference can take effect again when rerouted.
            if !self.tabs.exists(t) { self.set_detached(t, false); }
            let name = self.tabs.name(t);
            let lfg = self.tabs.lfg_at() == t;
            if let Some(pane) = self.panes[t - 1].as_mut() {
                pane.pane_title = Some(name);
                pane.lfg_pane = lfg;
            }
        }
        if !self.tabs.exists(self.tabs.active) {
            self.show_tab(0);
        }
    }

    /// A line into tab `t`; `seen`: the tab shown has it too.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_to_tab(&mut self, t: usize, text: &str, c: [f32; 4], now: u32, width: &impl Fn(&[u16]) -> i32, links: &[net::itemlink::ChatLink], name: Option<(u16, u16)>, kind: Kind, seen: bool) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        if t > 0 && let Some(pane) = self.panes[t - 1].as_mut() {
            if self.wake_on_message { pane.activity(now); }
            let at_end = pane.scroll == 1 && pane.bottom == pane.text.end();
            let seq = pane.text.seq;
            pane.text.add_channel(&wide, c, now, width, links, name, kind);
            if at_end && !pane.selecting() { pane.set_scroll(1); }
            else if pane.scroll == 1 { pane.arrived += (pane.text.seq - seq) as usize; }
        } else if t == self.tabs.active {
            if self.wake_on_message { self.activity(now); }
            let seq = self.text.seq;
            self.text.add_channel(&wide, c, now, width, links, name, kind);
            if self.scroll == 1 { self.arrived += (self.text.seq - seq) as usize; }
        } else {
            // a tab not shown is marked unread; only Any Tab wakes Main for
            // it (Heirloom petition 2953)
            if self.wake_on_message && self.wake_any_tab && !seen { self.activity(now); }
            let ring = self.tabs.parked[t].get_or_insert_with(|| ChatText::new(self.size.wrap_width()));
            ring.add_channel(&wide, c, now, width, links, name, kind);
            self.tabs.unread[t] |= !seen;
            if (t > 0 || !self.tabs.channels) && kind == Kind::Tells && tell_to_player(text) {
                self.tabs.told[t] = true;
                self.tabs.alert.due = true;
            }
        }
    }
}

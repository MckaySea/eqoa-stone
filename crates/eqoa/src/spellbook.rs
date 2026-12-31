//! The spell book (CLIENT `viwndspellbook.cpp`, `VIWndSpellBook`): the
//! start menu's "Ability" entry (0x8010000, `VIWndGame` mode 5). A tab per
//! ten levels, six rows of the abilities shown on the tab (by display
//! index), the selected one's stats and description, a popup per ability
//! (Memorize, Arrange, Unmemorize, Unmemorize All, Exit: Unmemorize is
//! vanilla's, the selected ability alone off its slot) and the hot-bar slots it is
//! put on (five, ten with the expansion's bit 1, and five more a bar of the
//! client's with the Extended page's Ability Bars: slots 10-19, the list's
//! ten rows showing them ten at a time, `draw_slots10`). PC mode numbers the
//! equipped gems and offers up to four ten-slot pages, within the character's
//! and server's limits. Each choice uses the same memorization request.
//!
//! What it asks of the server: `Send0033` (an ability's display index onto
//! a slot; the answer is 0x00B4), `Send003A` (Arrange: one display index
//! moved to another's place; 0x00B6), `Send00FE` (Unmemorize All).
//!
//! The popup is `wndlist::MiniMenu` (`VIWndMiniMenu`, drawn plain) over the
//! book's own four rows.
//!
//! A pointer (`pointer`) selects an ability and opens the selected one's
//! popup (or places the one held), steps the level tabs round to the one
//! clicked, and chooses a slot when the book asks for one.
//!
//! In a window wider than 4:3 (the client's own, `ui::Layout`) it stays the
//! 4:3 picture the game draws, as the start menu does: its side panels and
//! rails run off a TV's sides, and there posts close them at the picture's
//! edges (`startmenu::close_sides`). Its top is the start menu's band
//! (`startmenu::band`), where the game's own backdrop (atlas 32, which the
//! client leaves out) shows round the tabs, and the posts run up through it
//! from the screen's top, as the start menu's do (F3 20261023-075225).
#![allow(clippy::too_many_arguments)]

use crate::client_image::Menus;
use crate::pointer::{Hits, MOVED, key};
use crate::startmenu::KeyFlash;
use crate::ui::{Cut, Layout};
use crate::wndlist::{ListUp, MiniMenu};
use net::dump::Ability;
use render::ui::Anchor;
use std::collections::BTreeMap;
use vi::ui::{FrameParam, Raster, Vui, Window, icon_id, wide};

/// `sClassIcons`: a class's crest.
const CLASS_ICONS: [(i32, i32); 15] = [(0, 23), (1, 19), (2, 18), (3, 21), (4, 16), (5, 11), (6, 20), (7, 13), (8, 22), (9, 12), (10, 15), (11, 17), (12, 14), (13, 24), (14, 251)];

/// `sTargetWords` (`FindTargetWord`): a scope's word.
const TARGET_WORDS: [(i32, i64); 5] = [(144, 0), (145, 1), (79, 2), (469, 3), (470, 4)];

/// `gWeaponTypeWords` (`FindWeaponTypeWord`): an equip-mask bit's word.
const WEAPON_WORDS: [(i32, i32); 8] = [(342, 0), (343, 1), (344, 2), (345, 3), (346, 4), (348, 5), (347, 6), (339, 7)];

/// The popup's entries (`Init`'s four, and vanilla's Unmemorize before
/// Unmemorize All, Move, Clear a Bar and Ability Sort, our own): word and message.
const POPUP: [(i32, u32); 8] =
    [(1016, 0x0804_0000), (200, 0x0808_0000), (crate::wndlist::WORD_UNMEMORIZE, UNMEMORIZE_ONE), (WORD_MOVE, MOVE), (1800, 0x0809_0000), (WORD_CLEAR, CLEAR), (crate::abilitysort::WORD_SORT, SORT), (161, 0x0802_0000)];

/// Unmemorize's message (ours; the game's popup has none).
const UNMEMORIZE_ONE: u32 = 0x080A_0000;
/// Ability Sort's (ours).
const SORT: u32 = 0x080B_0000;
/// Move's, Clear a Bar's, a bar's chosen for it and its yes (ours): what the
/// mouse does on the bars themselves (`spellgems`, `clearbars`), for a controller.
const MOVE: u32 = 0x080C_0000;
const CLEAR: u32 = 0x080D_0000;
const CLEAR_BAR: u32 = 0x080E_0000;
const CLEAR_YES: u32 = 0x080F_0000;
const CLEAR_NO: u32 = 0x0810_0000;
const WORD_MOVE: i32 = -1001;
const WORD_CLEAR: i32 = -1002;
const WORD_NO: i32 = -1003;
/// "Bar 1" and "Yes, clear bar 1", each less the bar.
const WORD_BAR: i32 = -1100;
const WORD_YES: i32 = -1200;

/// The words of these rows, which the game's own have none for.
pub fn word(w: i32) -> Option<String> {
    Some(match w {
        WORD_MOVE => "Move".to_string(),
        WORD_CLEAR => "Clear a Bar".to_string(),
        WORD_NO => "No".to_string(),
        -1199..=WORD_BAR => format!("Bar {}", WORD_BAR - w + 1),
        -1299..=WORD_YES => format!("Yes, clear bar {}", WORD_YES - w + 1),
        _ => return None,
    })
}

/// What the book notes where it is drawn, for a pointer: the rows by
/// index, a tab by its place from the left (`TAB` + place), a slot (`SLOT`
/// + slot).
pub(crate) const TAB: i32 = 1000;
pub(crate) const SLOT: i32 = 2000;
pub(crate) const PC_PAGE: i32 = 3000;
/// The description's box, for the wheel (`wheel`): no row, tab or slot.
pub(crate) const DESC: i32 = -2;

/// `VIRec32_C97888`: a row.
#[derive(Clone, Copy, Debug, Default)]
pub struct Row {
    /// the ability (the map's key here, its node in the game)
    pub id: i64,
    pub flags: u32,
    pub back: i64,
    pub front: i64,
    pub valid: bool,
    pub index: i64,
}

/// What the book asks of the client.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// `PlaySound`
    Sound(i32),
    /// `Send0033(index, slot)`
    Send0033(i64, i64),
    /// `Send003A(from, to)`
    Send003A(i64, i64),
    /// `Send00FE`
    Send00FE,
    /// the ability moved to a slot, one there changing places with it
    Move(i64, i64),
    /// everything off a bar
    ClearBar(usize),
    /// a line of our own to the chat box
    Say(&'static str),
    /// a word to the chat box (`LootOption`)
    Word(i32),
    /// a word to the chat box in red (`AddText`)
    Red(i32),
    /// 260 to `VIWndGame`: back to the start menu
    Close,
}

/// `VIWndSpellBook`.
pub struct SpellBook {
    pub visible: bool,
    /// 0 the list, 1 arranging (one held), 2 choosing a slot
    pub mode: i32,
    pub sel: i32,
    pub(crate) top: i32,
    pub tab: i32,
    pub(crate) tab_count: i32,
    /// `m_x2C`: the row held for Arrange
    pub(crate) held_at: i32,
    /// `m_x34`: the slot chosen in mode 2
    pub slot: i32,
    /// The slot is chosen for Move, not Memorize.
    pub(crate) moving: bool,
    /// Another's book (a mercenary's): the player's bars are not its to change.
    pub(crate) anothers: bool,
    /// Available real memorization slots in PC mode. Controller uses its own bar count.
    pub(crate) pc_slots: Option<i32>,
    /// `m_x3C`: the selection drawn
    x3c: bool,
    /// `m_x44`: it has the focus (the pointer blinks)
    x44: bool,
    fade: f32,
    fade_dir: i32,
    time: i64,
    pub(crate) held: Row,
    pub rows: Vec<Row>,
    /// (id, slot, index), by slot
    pub(crate) slots: Vec<(i64, i64, i64)>,
    pub(crate) text: Vec<u16>,
    pub(crate) desc: Vec<u16>,
    /// The description's first line shown, and the ability it is of: R1 and R2
    /// scroll a description longer than its four rows (a GM's petition
    /// 1250: "R1 moved the text up and r2 moved the text down on live"), back to
    /// its top when another ability is selected
    pub(crate) desc_top: i32,
    pub(crate) desc_of: i64,
    /// The description, as last drawn, longer than its four rows: □ (the
    /// keyboard's Q), a click or a tap on it opens it whole (`inspect`; a
    /// player's petition 2107, "open the discription for spells in
    /// a new window if its bigger than what we can read")
    pub(crate) more: bool,
    /// The ability's name and its whole description, for `inspect`
    pub(crate) whole: String,
    /// The window it is read whole in: the item menu's `VIWndInspect`, the
    /// game's own (Triangle closes it, the arrows scroll it)
    pub(crate) inspect: crate::itemmenu::Inspect,
    /// □ pressed: the window opened at the next draw (where the font is)
    pub(crate) inspect_due: bool,
    window: Window,
    pub(crate) flash: KeyFlash,
    pub(crate) popup: MiniMenu,
    pub(crate) hits: Hits,
    /// the draw's time (a slot's tick pulse starts over then)
    pub(crate) drawn: i64,
    /// the last draw used the modern PC ability page (`skin`)
    pub(crate) pc_skin: bool,
    /// the pointer over the window (frame points), for the PC page's hover
    pub(crate) pointer: Option<[f32; 2]>,
    /// the PC detail pane's last scroll limit, the selection it was last
    /// drawn for, and the slot count of the last PC draw (for the wheel)
    pub(crate) pc_desc_max: i32,
    pub(crate) pc_last_sel: i32,
    pub(crate) pc_slot_count: i32,
    /// the PC page's search (`extras::field`): every level's abilities by name
    pub field: crate::extras::field::Field,
}

impl Default for SpellBook {
    fn default() -> Self {
        SpellBook {
            visible: false,
            mode: 0,
            sel: 0,
            top: 0,
            tab: 0,
            tab_count: 0,
            held_at: -1,
            slot: 0,
            pc_slots: None,
            x3c: true,
            x44: false,
            fade: 1.0,
            fade_dir: 1,
            time: 0,
            held: Row::default(),
            rows: Vec::new(),
            slots: Vec::new(),
            text: Vec::new(),
            desc: Vec::new(),
            desc_top: 0,
            desc_of: -1,
            more: false,
            whole: String::new(),
            inspect: Default::default(),
            inspect_due: false,
            window: Window::default(),
            flash: KeyFlash::default(),
            moving: false,
            anothers: false,
            popup: MiniMenu::fixed(&POPUP.map(|(w, m)| (w, m, 0))),
            hits: Hits::default(),
            drawn: 0,
            pc_skin: false,
            pointer: None,
            pc_desc_max: 0,
            pc_last_sel: -1,
            pc_slot_count: 0,
            field: Default::default(),
        }
    }
}

impl SpellBook {
    pub fn set_pc_slot_capacity(&mut self, capacity: Option<i32>) {
        let slots = capacity.map(|n| n.clamp(5, 40));
        if self.pc_slots != slots {
            self.pc_slots = slots;
            self.hits.clear();
            // A newly restricted server or profile must not repurpose the
            // pending selection for a different slot when the player confirms.
            if self.mode == 2 { self.show_list(self.drawn); }
        }
    }

    fn slot_count(&self, bars: i32) -> i32 {
        self.pc_slots.unwrap_or(5 * bars.max(1))
    }

    /// A pointer at frame point `p` (`pointer`), as the keys reach the
    /// book: the popup's row used at once, a click off the popup closing it
    /// (△); in the list (and while arranging) an ability selected
    /// (`MOVED`), the selected one's popup opened or the held one placed
    /// (✕); a level tab, the right steps round to it (the list only); while
    /// choosing a slot, one chosen, the chosen one taken (✕). The keys to
    /// press.
    pub fn point(&mut self, p: [f32; 2]) -> Vec<i32> {
        if self.inspect.visible {
            // its legend's △ is a glyph; off the window, △
            return if self.inspect.at(p) { Vec::new() } else { vec![key::TRIANGLE] };
        }
        if self.popup.visible {
            return match self.popup.point(p) {
                Some(k) => k.into_iter().collect(),
                None => vec![key::TRIANGLE],
            };
        }
        if self.searchable() && self.field.press(p) {
            return vec![MOVED];
        }
        match self.hits.at(p) {
            // a description that is cut off: opened whole (□); else the wheel's
            Some(DESC) if self.more && self.mode == 0 => vec![key::SQUARE],
            Some(DESC) => Vec::new(),
            Some(h) if h >= PC_PAGE => {
                if self.mode != 2 { return Vec::new(); }
                crate::pointer::steps(self.slot / 10, h - PC_PAGE, key::LEFT, key::RIGHT)
            }
            Some(h) if h >= SLOT => {
                let j = h - SLOT;
                if self.mode != 2 {
                    Vec::new()
                } else if j == self.slot {
                    vec![key::CROSS]
                } else {
                    // Slot: the fade and the tick's pulse start over
                    self.slot = j;
                    self.fade_dir = 1;
                    self.fade = 1.0;
                    self.window.reset_tick_pulse(self.drawn);
                    vec![MOVED]
                }
            }
            Some(h) if h >= TAB => {
                if self.mode == 0 {
                    if self.pc_skin {
                        let tab = h - TAB;
                        crate::pointer::steps(self.tab, tab, key::LEFT, key::RIGHT)
                    } else {
                        vec![key::RIGHT; (h - TAB) as usize]
                    }
                } else {
                    Vec::new()
                }
            }
            Some(i) if self.mode == 0 || self.mode == 1 => {
                if self.pc_skin {
                    // the modern PC page: hover already selected the row,
                    // so a click on it uses it at once (its action menu in
                    // the list, or places the held one while arranging)
                    if i != self.sel {
                        self.sel = i;
                        self.fade_dir = 1;
                        self.fade = 1.0;
                    }
                    vec![key::CROSS]
                } else if i == self.sel {
                    vec![key::CROSS]
                } else {
                    // Up / Down: the fade starts over
                    self.sel = i;
                    self.fade_dir = 1;
                    self.fade = 1.0;
                    vec![MOVED]
                }
            }
            _ => Vec::new(),
        }
    }
    /// `Open`, and the focus arriving from another window (295): the tab
    /// count for the expansion, the popup down, the fade, the window.
    pub fn open(&mut self, vui: &Vui, r: &dyn Raster, expansion: u32, now: i64) {
        self.popup.visible = false;
        self.inspect.visible = false;
        self.inspect_due = false;
        self.mode = 0;
        self.sel = 0;
        self.top = 0;
        self.tab = 0;
        self.visible = true;
        self.x3c = true;
        self.pointer = None;
        self.pc_desc_max = 0;
        self.pc_last_sel = -1;
        self.field.clear();
        self.tab_count = if expansion & 2 != 0 { 6 } else { 5 };
        self.flash.reset();
        self.focus(vui, r, now);
    }

    /// 295 with the book as the new focus.
    fn focus(&mut self, vui: &Vui, r: &dyn Raster, now: i64) {
        self.fade = 1.0;
        self.x44 = true;
        self.fade_dir = 1;
        self.time = now;
        self.window.init(vui, r, [320, 180], 300, 1, 0);
        self.window.open(true);
    }

    /// The focus back from the popup (`SetActiveWindow(this)`).
    fn refocus(&mut self, now: i64) {
        self.popup.visible = false;
        self.fade = 1.0;
        self.x44 = true;
        self.fade_dir = 1;
        self.time = now;
        self.window.open(true);
    }

    /// `ResetFade`.
    pub(crate) fn reset_fade(&mut self, now: i64) {
        self.fade_dir = 1;
        self.fade = 1.0;
        self.time = now;
    }

    /// `Shown`: on this tab's ten levels, not an item, usable (`m_p14`).
    fn shown(&self, a: &Ability) -> bool {
        let (lo, hi) = (self.tab as i64 * 10 + 1, self.tab as i64 * 10 + 10);
        a.display_index < 252 && a.p14 != 0 && if self.field.on() { self.field.keeps(&a.name) } else { (lo..=hi).contains(&a.level) }
    }

    /// `BuildSpells` (by display index, -1 last) and `BuildSlots` (the
    /// memorized ones, by slot).
    pub fn build(&mut self, abilities: &BTreeMap<i64, Ability>) {
        let sort = crate::settings::ability_sort();
        let mut shown: Vec<&Ability> = abilities.values().filter(|a| self.shown(a)).collect();
        // CompareSpells, or by level (`abilitysort`)
        shown.sort_by_key(|a| sort.place(a));
        self.rows = shown
            .into_iter()
            .map(|a| Row { id: a.id, flags: 17, back: a.icon_back, front: a.icon_front, valid: a.valid != 0, index: a.display_index })
            .collect();
        self.slots = abilities.values().filter(|a| a.valid != 0 && a.display_index < 252).map(|a| (a.id, a.slot, a.display_index)).collect();
        self.slots.sort_by_key(|s| s.1);
    }

    /// Ability Sort chosen: the same ability stays the selected one.
    fn sort(&mut self, abilities: &BTreeMap<i64, Ability>, sort: crate::abilitysort::Sort) {
        let id = self.rows.get(self.sel.max(0) as usize).map(|r| r.id);
        crate::abilitysort::choose(sort);
        self.build(abilities);
        if let Some(i) = self.rows.iter().position(|r| Some(r.id) == id) {
            self.sel = i as i32;
        }
    }

    /// `BuildText`: the selected one's name and stats, and its description.
    pub(crate) fn build_text(&mut self, vui: &Vui, abilities: &BTreeMap<i64, Ability>) {
        self.text.clear();
        self.desc.clear();
        self.whole.clear();
        let Some(a) = self.rows.get(self.sel.max(0) as usize).filter(|_| self.sel >= 0).and_then(|r| abilities.get(&r.id)) else { return };
        self.text = wide(&ability_header(vui, a));
        self.desc = wide(&a.desc);
        self.whole = format!("{}\n \n{}", lang::server(&a.name), a.desc);
    }

    /// A key, down or up (the game's codes): the popup's while it is up;
    /// a slot is chosen of `bars` bars' (`slot_by`).
    pub fn key(&mut self, abilities: &BTreeMap<i64, Ability>, bars: i32, key: i32, down: bool, now: i64) -> Vec<Out> {
        let mut out = Vec::new();
        if self.inspect.visible || self.inspect_due {
            let mut cues = Vec::new();
            if self.inspect.key(key, down, &mut cues) {
                self.inspect.visible = false;
                self.inspect_due = false;
                self.refocus(now);
            }
            out.extend(cues.into_iter().map(Out::Sound));
            return out;
        }
        if self.popup.visible {
            let per = if self.pc_slots.is_some() { 10 } else { 5 };
            let bars = (self.slot_count(bars) + per - 1) / per;
            self.popup_key(abilities, bars, key, down, now, &mut out);
            return out;
        }
        if !down {
            match key {
                19 | 138 => self.flash.release(138),
                20 | 139 => self.flash.release(139),
                _ => {}
            }
            return out;
        }
        match key {
            27 | 132 => {
                self.reset_fade(now);
                out.push(Out::Sound(8));
                match self.mode {
                    0 => out.push(Out::Close),
                    2 => self.show_list(now),
                    1 => {
                        self.x3c = true;
                        self.mode = 0;
                    }
                    _ => {}
                }
            }
            // □ (the keyboard's Q): a description cut off, whole in a window
            81 | 113 | 133 if self.mode == 0 && self.more => {
                out.push(Out::Sound(13));
                self.flash.reset();
                self.inspect_due = true;
            }
            // R1 and R2: the description up and down a line (`desc_top`)
            142 if self.mode == 0 => self.desc_top = (self.desc_top - 1).max(0),
            143 if self.mode == 0 => self.desc_top += 1,
            17 | 136 if self.mode == 0 => self.tab_by(-1, now, &mut out),
            18 | 137 if self.mode == 0 => self.tab_by(1, now, &mut out),
            17 | 136 | 18 | 137 if self.mode == 2 && self.pc_slots.is_some() => {
                let count = self.slot_count(bars);
                let direction = if matches!(key, 17 | 136) { -1 } else { 1 };
                let page = self.slot / 10 + direction;
                if (0..=(count - 1) / 10).contains(&page) {
                    let next = (page * 10 + self.slot % 10).min(count - 1);
                    self.slot_by(next - self.slot, bars, now, &mut out);
                } else {
                    out.push(Out::Sound(9));
                }
            }
            19 | 138 => match self.mode {
                0 | 1 => self.flash.press(138),
                2 => self.slot_by(-1, bars, now, &mut out),
                _ => {}
            },
            20 | 139 => match self.mode {
                0 | 1 => self.flash.press(139),
                2 => self.slot_by(1, bars, now, &mut out),
                _ => {}
            },
            13 | 134 => match self.mode {
                0 => {
                    out.push(Out::Sound(13));
                    self.pick(now);
                }
                1 => {
                    out.push(Out::Sound(13));
                    self.place(now, &mut out);
                }
                2 if (0..self.slot_count(bars)).contains(&self.slot) => self.assign(now, &mut out),
                2 => { self.show_list(now); out.push(Out::Sound(9)); }
                _ => {}
            },
            _ => {}
        }
        out
    }

    /// The popup's keys (`VIWndMiniMenu::OnKeyDown`/`OnKeyUp`) and what
    /// they send up (`VIWndSpellBook::OnMessage` 261 and 260).
    fn popup_key(&mut self, abilities: &BTreeMap<i64, Ability>, bars: i32, key: i32, down: bool, now: i64, out: &mut Vec<Out>) {
        let mut cues = Vec::new();
        let up = self.popup.key(&Menus::default(), key, down, &mut cues);
        out.extend(cues.into_iter().map(Out::Sound));
        match up {
            // Clear a Bar: which, then whether
            ListUp::Action(CLEAR, _) => {
                let rows: Vec<_> = (0..bars).map(|n| (WORD_BAR - n, CLEAR_BAR, n)).collect();
                out.push(Out::Sound(13));
                self.popup.show_fixed(&rows, now);
            }
            ListUp::Action(CLEAR_BAR, n) => {
                out.push(Out::Sound(13));
                self.popup.show_fixed(&[(WORD_NO, CLEAR_NO, 0), (WORD_YES - n, CLEAR_YES, n)], now);
            }
            ListUp::Action(CLEAR_YES, n) => {
                self.popup.visible = false;
                out.push(Out::ClearBar(n as usize));
                self.refocus(now);
            }
            ListUp::Action(msg, _) => {
                let id = self.rows.get(self.sel.max(0) as usize).map_or(-1, |r| r.id);
                self.popup_message(abilities, msg, id, now, out);
            }
            ListUp::Back => self.refocus(now),
            _ => {}
        }
    }

    /// `OnMessage` 261: the popup's entry.
    fn popup_message(&mut self, abilities: &BTreeMap<i64, Ability>, msg: u32, id: i64, now: i64, out: &mut Vec<Out>) {
        let row = (self.sel >= 0).then(|| self.rows.get(self.sel as usize).copied()).flatten();
        match msg {
            0x0808_0000 => {
                // Arrange: in the character's own order, which it changes
                if crate::settings::ability_sort() != crate::abilitysort::Sort::Own {
                    self.sort(abilities, crate::abilitysort::Sort::Own);
                }
                self.hold();
                self.x3c = false;
                self.refocus(now);
                self.mode = 1;
            }
            0x0804_0000 => {
                // Memorize
                self.popup.visible = false;
                if let Some(r) = row {
                    if r.valid {
                        // 272: LootOption(912)
                        out.push(Out::Word(912));
                        self.refocus(now);
                    } else if abilities.get(&id).is_none_or(|a| a.p14 == 0) {
                        out.push(Out::Red(1629));
                        self.refocus(now);
                    } else {
                        self.equip(now);
                    }
                } else {
                    self.refocus(now);
                }
            }
            MOVE => {
                self.popup.visible = false;
                match row.and_then(|r| abilities.get(&r.id)).filter(|a| a.valid != 0 && a.slot >= 0) {
                    Some(a) => {
                        self.equip(now);
                        self.moving = true;
                        self.slot = a.slot as i32;
                    }
                    None => {
                        out.push(Out::Say("That ability is on no bar yet: choose Memorize to put it on one."));
                        self.refocus(now);
                    }
                }
            }
            UNMEMORIZE_ONE => {
                // Unmemorize (vanilla's; the user, 2026-11-08: "lets allow players
                // unmemorize one spell not just all"): the selected ability off its
                // slot, as 0x0033 at the slot it is on, which the server and CLIENT's
                // Msg00B4 both take as its toggle off; one not memorized, nothing
                self.popup.visible = false;
                if let Some(a) = row.and_then(|r| abilities.get(&r.id)).filter(|a| a.valid != 0 && a.slot >= 0) {
                    out.push(Out::Send0033(a.display_index, a.slot));
                    out.push(Out::Sound(13));
                }
                self.refocus(now);
            }
            SORT => {
                self.sort(abilities, crate::settings::ability_sort().next());
                out.push(Out::Sound(13));
                self.refocus(now);
            }
            0x0809_0000 => {
                // Unmemorize All
                if row.is_some() {
                    out.push(Out::Send00FE);
                    out.push(Out::Sound(13));
                }
                self.refocus(now);
            }
            _ => self.refocus(now),
        }
    }

    /// The wheel's `lines` (up positive) at frame point `p`: over the
    /// description's box in the stock book, it a line up or down for each
    /// whole line (a player's report: only a pad's R1/R2 reached it; the
    /// keyboard has PageUp/PageDown), held within its text as it is drawn.
    /// False off the box (the wheel then the list's up and down). In the
    /// modern PC ability page (`skin`) the wheel scrolls the detail pane,
    /// the spell list or the slots under the pointer and is always taken,
    /// so it never moves the selection as the d-pad would.
    pub fn wheel(&mut self, p: [f32; 2], lines: f32) -> bool {
        if self.pc_skin {
            if self.popup.visible || self.inspect.visible || self.inspect_due {
                return true;
            }
            let rows = if lines > 0.0 { lines.ceil() } else { lines.floor() } as i32;
            if crate::skin::menus::in_rect(crate::skin::menus::DETAIL, p) && self.mode == 0 {
                self.desc_top = (self.desc_top - lines.round() as i32).clamp(0, self.pc_desc_max);
            } else if crate::skin::menus::in_rect(crate::skin::menus::LEFT, p) {
                let max = (self.rows.len() as i32 - crate::skin::book::ROWS).max(0);
                self.top = (self.top - rows).clamp(0, max);
            } else if self.mode == 2 && crate::skin::menus::in_rect(crate::skin::menus::PREVIEW, p) {
                let count = self.pc_slot_count.max(1);
                self.slot = (self.slot - rows).clamp(0, count - 1);
                self.fade_dir = 1;
                self.fade = 1.0;
            }
            return true;
        }
        if self.mode != 0 || self.popup.visible || self.inspect.visible || self.hits.at(p) != Some(DESC) {
            return false;
        }
        self.desc_top = (self.desc_top - lines.round() as i32).max(0);
        true
    }

    /// The book up with the second ability's popup, Clear a Bar's list, or its question.
    #[cfg(test)]
    pub(crate) fn popup_for_test(&mut self, abilities: &BTreeMap<i64, Ability>, step: usize) {
        (self.visible, self.tab_count) = (true, 6);
        self.build(abilities);
        self.sel = 1;
        self.pick(0);
        self.popup.list.sel = 3;
        match step {
            1 => self.popup.show_fixed(&[0, 1, 2, 3].map(|n| (WORD_BAR - n, CLEAR_BAR, n)), 0),
            2 => self.popup.show_fixed(&[(WORD_NO, CLEAR_NO, 0), (WORD_YES - 1, CLEAR_YES, 1)], 0),
            _ => {}
        }
    }

    fn popup_rows(&self) -> Vec<(i32, u32, i32)> {
        POPUP.iter().filter(|r| !self.anothers || !matches!(r.1, MOVE | CLEAR)).map(|&(w, m)| (w, m, 0)).collect()
    }

    /// `Pick`: the popup beside the selected row.
    fn pick(&mut self, now: i64) {
        self.reset_fade(now);
        if self.sel >= 0 && (self.sel as usize) < self.rows.len() {
            self.popup.list.pos = if self.pc_skin {
                crate::skin::menus::popup_pos((self.sel - self.top).clamp(0, crate::skin::book::ROWS - 1), self.popup_rows().len() as i32)
            } else {
                [150, (self.sel - self.top) * 44 + 45]
            };
            self.popup.show_fixed(&self.popup_rows(), now);
            self.popup.visible = true;
            self.x44 = false;
            self.flash.reset();
            self.popup.focus(now);
        }
    }

    /// `Hold`: the row to move.
    fn hold(&mut self) {
        self.held_at = self.sel;
        if let Some(r) = (self.sel >= 0).then(|| self.rows.get(self.sel as usize)).flatten() {
            self.held = *r;
        }
    }

    /// `Place`: the held row onto the selected one's display index.
    fn place(&mut self, now: i64, out: &mut Vec<Out>) {
        let n = self.rows.len() as i32;
        if self.held_at != self.sel && (0..n).contains(&self.held_at) && (0..n).contains(&self.sel) {
            out.push(Out::Send003A(self.rows[self.held_at as usize].index, self.rows[self.sel as usize].index));
        }
        self.mode = 0;
        self.x3c = true;
        self.reset_fade(now);
    }

    /// `Equip`: choose its slot.
    fn equip(&mut self, now: i64) {
        self.reset_fade(now);
        self.x3c = false;
        self.slot = 0;
        self.moving = false;
        self.mode = 2;
        self.refocus(now);
    }

    /// `Assign`: 273 up (`Send0033(index, slot)`).
    fn assign(&mut self, now: i64, out: &mut Vec<Out>) {
        if self.sel >= 0
            && let Some(r) = self.rows.get_mut(self.sel as usize)
        {
            if std::mem::take(&mut self.moving) {
                out.push(Out::Move(r.id, self.slot as i64));
            } else {
                out.push(Out::Send0033(r.index, self.slot as i64));
            }
            r.valid = true;
            self.show_list(now);
        }
    }

    /// `ShowList`.
    fn show_list(&mut self, now: i64) {
        self.reset_fade(now);
        self.x3c = true;
        self.slot = 0;
        self.moving = false;
        self.mode = 0;
    }

    /// `Down`.
    pub(crate) fn down(&mut self, now: i64, out: &mut Vec<Out>) {
        let last = self.rows.len() as i32 - 1;
        if self.sel >= last {
            self.sel = 0;
        } else {
            self.sel += 1;
            if self.sel == last {
                self.flash.reset();
            }
        }
        out.push(Out::Sound(11));
        self.reset_fade(now);
    }

    /// `Up`.
    pub(crate) fn up(&mut self, now: i64, out: &mut Vec<Out>) {
        if self.sel <= 0 {
            self.sel = (self.rows.len() as i32 - 1).max(0);
        } else {
            self.sel -= 1;
            if self.sel == 0 {
                self.flash.reset();
            }
        }
        out.push(Out::Sound(11));
        self.reset_fade(now);
    }

    /// `Slot`: the slot chosen, five or ten (the expansion's bit 1), or five
    /// a bar of the client's more.
    fn slot_by(&mut self, d: i32, bars: i32, now: i64, out: &mut Vec<Out>) {
        let count = self.slot_count(bars);
        if self.slot + d >= count {
            out.push(Out::Sound(9));
            self.slot = count - 1;
        } else if self.slot + d < 0 {
            out.push(Out::Sound(9));
            self.slot = 0;
        } else {
            out.push(Out::Sound(11));
            self.slot += d;
        }
        self.reset_fade(now);
        self.window.reset_tick_pulse(now);
    }

    /// `Tab`.
    fn tab_by(&mut self, d: i32, now: i64, out: &mut Vec<Out>) {
        self.sel = 0;
        self.top = 0;
        self.tab += d;
        if self.tab < 0 {
            self.tab = self.tab_count - 1;
        } else if self.tab >= self.tab_count {
            self.tab = 0;
        }
        out.push(Out::Sound(11));
        self.reset_fade(now);
    }

    /// `OnDrawSelf`, then the popup over it: the slots of `bars` bars (one,
    /// the game's two with the expansion's bit 1, or the client's more).
    pub fn draw(&mut self, vui: &Vui, r: &mut dyn Layout, abilities: &BTreeMap<i64, Ability>, class: i32, bars: i32, now: i64) -> Vec<Out> {
        let mut out = Vec::new();
        if !self.visible {
            return out;
        }
        self.build(abilities);
        self.build_text(vui, abilities);
        let dt = (now - self.time) as f32 * 0.001;
        self.time = now;
        self.drawn = now;
        self.hits.clear();
        self.pc_skin = crate::settings::pc_mode() && crate::skin::menus::ready(r);
        if self.pc_skin {
            return crate::skin::book::draw(self, vui, r, abilities, class, bars, now);
        }
        let white = [1.0; 4];
        let black = [0.0, 0.0, 0.0, 1.0];
        let right = [449, 0];
        crate::ui::window_backdrop(vui, r, 642);
        let fp = FrameParam { tl: (44, 0), top: (45, 0), tr: (46, 0), right: (52, 0), br: (50, 0), bottom: (49, 0), bl: (48, 0), left: (47, 0) };
        r.anchor(Anchor::Frame);
        {
            // ended at the bottom rails' bar, as the start menu is
            let r = &mut Cut::new(r, BOTTOM_RAIL + crate::startmenu::RAIL_BAR);
            // the backdrop's top as the start menu's band, the tabs on it
            crate::startmenu::band(vui, r);
            vui.blit_fill_frame(r, [150, 50], [300, 177], &fp, 35, 0, 1.0, true);
            vui.blit_fill_frame(r, [150, 227], [300, 88], &fp, 35, 0, 1.0, true);
            let fp = FrameParam { tl: (36, 0), top: (37, 0), tr: (36, 1), right: (42, 1), br: (39, 1), bottom: (40, 0), bl: (39, 0), left: (42, 0) };
            let studs = FrameParam { tl: (0, 0), top: (38, 0), tr: (0, 0), right: (43, 1), br: (0, 0), bottom: (41, 0), bl: (0, 0), left: (43, 0) };
            vui.blit_rect(r, 51, [-1, 50], [140, 265], 0, 1.0);
            vui.blit_rect(r, 51, [461, 50], [189, 265], 0, 1.0);
            vui.blit_studded_horz(r, [-1, 39], 37, 38, 140, 1, 0, 1.0, 0);
            vui.blit_studded_horz(r, [-1, BOTTOM_RAIL], 40, 41, 140, 1, 0, 1.0, 0);
            vui.blit_studded_horz(r, [461, 39], 37, 38, 190, 1, 0, 1.0, 0);
            vui.blit_studded_horz(r, [461, BOTTOM_RAIL], 40, 41, 190, 1, 0, 1.0, 0);
            vui.blit_studded_frame(r, [139, 39], [322, 294], &fp, &studs, 2, 3, 0, 1.0, false);
        }
        r.anchor(Anchor::Middle);
        if self.sel - self.top >= 6 {
            self.top = self.sel - 5;
        } else if self.sel < self.top {
            self.top = self.sel;
        }
        let n = self.rows.len() as i32;
        let t = if n >= 7 { self.top as f32 / (n - 6) as f32 } else { 0.0 };
        self.window.draw_vscroll(vui, r, [137, 47], 270, t);
        if self.pc_slots.is_some() || bars >= 2 {
            self.draw_slots10(vui, r, abilities, self.slot_count(bars));
        } else {
            self.draw_slots(vui, r, abilities);
        }
        self.draw_tabs(vui, r);
        // the tabs' places: the left end's piece, then 73 a tab
        for k in 0..self.tab_count {
            self.hits.push([if k == 0 { 0 } else { 37 + 73 * k }, 5, 110 + 73 * k, 39], TAB + k);
        }
        self.window.init(vui, r, [300, 135], 280, 9, 0);
        let text = self.text.clone();
        self.window.text_box(vui, r, &text, 0, 0, 280, 9, black, 2);
        self.window.init(vui, r, [300, 270], 280, 4, 0);
        if self.mode == 0 {
            let desc = self.desc.clone();
            // from `desc_top` (R1/R2), held within the text: its lines counted
            // by the same wrap undrawn (flags all set), four rows shown
            let of = self.rows.get(self.sel.max(0) as usize).filter(|_| self.sel >= 0).map_or(-1, |row| row.id);
            if of != self.desc_of {
                (self.desc_of, self.desc_top) = (of, 0);
            }
            let (tl, br) = (self.window.top_left(), self.window.bottom_right());
            self.hits.push([tl[0], tl[1], br[0], br[1]], DESC);
            let mut lines = self.window.text_box(vui, r, &desc, 0, 0, 280, 1000, black, 0xFFFF_FFFF);
            // cut off: its last row ends in □, the glyph that opens it whole
            // (narrowed by the glyph, it wraps again); one that fits is drawn
            // as the game draws it
            self.more = lines > 4;
            let mut w = 280;
            if self.more {
                let glyph = wide("|s");
                let gw = self.window.text_width(vui, r, &glyph);
                w = 280 - gw - 4;
                lines = self.window.text_box(vui, r, &desc, 0, 0, w, 1000, black, 0xFFFF_FFFF);
                self.window.text(vui, r, &glyph, 280 - gw, 3, black, 0);
            }
            self.desc_top = self.desc_top.clamp(0, (lines - 4).max(0));
            self.window.text_box(vui, r, &desc, 0, 0, w, 4, black, 2 | ((self.desc_top as u32) << 24));
        } else if self.mode == 2 {
            let s = wide(&format!("|x {}", vui.words.get(268, vui.language)));
            self.window.text_box(vui, r, &s, 0, 0, 280, 4, black, 2);
        }
        let mut p = [4, 50];
        let mut i = self.top;
        let mut k = 0;
        while i < n && k < 6 {
            let lit = self.x3c && i == self.sel && self.mode == 0;
            let row = self.rows[i as usize];
            self.hits.push([p[0], p[1], p[0] + 132, p[1] + 44], i);
            self.draw_icon(vui, r, &row, p, lit, 1.0);
            if i == self.sel && self.mode == 1 {
                let held = self.held;
                self.draw_icon(vui, r, &held, [p[0] + 150, p[1]], false, 0.5);
            }
            p[1] += 44;
            i += 1;
            k += 1;
        }
        while i < 6 {
            let empty = Row { back: -1, flags: 1, ..Default::default() };
            self.draw_icon(vui, r, &empty, p, false, 1.0);
            p[1] += 44;
            i += 1;
        }
        let mut p = [right[0] + 60, right[1] + 262];
        for &(c, id) in &CLASS_ICONS {
            if c != class {
                continue;
            }
            let tex = vui.entry(id);
            vui.blit(r, 130, p);
            p[0] += 57 - tex.uv1[0] / 2;
            if class == 14 {
                if net::session::EXPANSION_FLAGS & 2 == 0 {
                    break;
                }
                p[1] += 1;
            }
            vui.blit(r, id, p);
        }
        let mut p = [right[0] + 25, right[1] + 260];
        vui.blit(r, 73, p);
        p = [p[0] + 10, p[1] + 34];
        vui.draw_centered_string_ex(r, &wide(vui.words.get(161, vui.language)), p[0], p[1], white, 0, true);
        // over the rows and the slots, which reach the picture's edges (the
        // plates from x 4, the slots to 639): a TV's edge hides those ends;
        // from the screen's top, through the band, as the start menu's
        r.anchor(Anchor::Frame);
        crate::startmenu::close_sides(vui, &mut Cut::new(r, BOTTOM_RAIL + crate::startmenu::RAIL_BAR), MIDDLE, true);
        r.anchor(Anchor::Middle);
        if self.x44 {
            if self.fade_dir == -1 {
                self.fade = (self.fade - dt * 2.0).max(0.0);
                if self.fade == 0.0 {
                    self.fade_dir = 1;
                }
            } else {
                self.fade = (self.fade + dt * 3.0).min(1.0);
                if self.fade == 1.0 {
                    self.fade_dir = -1;
                }
            }
        } else {
            self.fade = 1.0;
        }
        if self.flash.pulse(138) {
            self.up(now, &mut out);
        }
        if self.flash.pulse(139) {
            self.down(now, &mut out);
        }
        if self.popup.visible {
            let mut cues = Vec::new();
            self.popup.draw(vui, r, &Menus::default(), now, &mut cues);
            out.extend(cues.into_iter().map(Out::Sound));
        }
        // the description whole (□), over the book
        if std::mem::take(&mut self.inspect_due) {
            self.inspect.set(1, -1, &self.whole);
            self.inspect.visible = true;
            self.inspect.focus(vui, r);
            self.x44 = false;
        }
        if self.inspect.visible {
            let mut cues = Vec::new();
            self.inspect.draw(vui, r, &mut cues);
            out.extend(cues.into_iter().map(Out::Sound));
        }
        out
    }

    /// `DrawIcon`: the plate (with the icon's back), the icon, the pointer.
    fn draw_icon(&self, vui: &Vui, r: &mut dyn Raster, row: &Row, pos: [i32; 2], lit: bool, alpha: f32) {
        let mode = if alpha == 1.0 { 0 } else { 3 };
        if row.flags & 1 != 0 {
            if row.back == -1 {
                vui.blit_ability_icon(r, pos, 1, mode, alpha);
            } else {
                vui.blit_ability_icon(r, pos, 0, mode, alpha);
                vui.blit_id(r, row.back as u32, [pos[0] + 49, pos[1] + 6], mode, alpha, 0);
            }
        }
        if row.flags & 0x10 != 0 {
            // VIUI::Blit(id, at, size, zero)
            r.blit(row.front as u32, 0, [pos[0] + 62, pos[1] + 12], [0, 0], [22, 22], mode, alpha);
        }
        // (flag 0x20, the arrow bar, is never set on a row)
        if lit {
            vui.blit_ex(r, 86, [pos[0] + 111, pos[1] + 14], 3, self.fade, 0);
        }
    }

    /// `DrawTabs`: the bar of level tabs, darker to the right, the names
    /// starting at the tab shown.
    fn draw_tabs(&self, vui: &Vui, r: &mut dyn Raster) {
        let mut p = [0, 5];
        vui.blit(r, 62, p);
        p[0] += 37;
        let mut t = 0.0f32;
        for _ in 0..self.tab_count {
            vui.blit_ex(r, 63, p, 0, 1.0, 0);
            vui.stretch_blit_ex(r, 61, p, [73, 34], 3, t);
            p[0] += 73;
            t += 0.35 / (self.tab_count - 1) as f32;
        }
        p[0] -= 12;
        vui.blit_ex(r, 64, p, 0, 1.0, 0);
        let mut q = [0, 0];
        let mut tab = self.tab;
        for _ in 0..self.tab_count {
            if tab >= self.tab_count {
                break;
            }
            vui.draw_centered_string_ex(r, &wide(vui.words.get(1729 + tab, vui.language)), q[0] + 45, q[1] + 27, [1.0; 4], 1, true);
            tab = (tab + 1) % self.tab_count;
            q[0] += 72;
        }
    }

    /// `DrawSlots`: five bars, the chosen one yellow with the pointer, and
    /// the memorized names on theirs.
    fn draw_slots(&mut self, vui: &Vui, r: &mut dyn Raster, abilities: &BTreeMap<i64, Ability>) {
        let mut p = [464, 60];
        for i in 0..5 {
            let lit = self.mode == 2 && i == self.slot;
            self.hits.push([p[0], p[1] - 6, p[0] + 175, p[1] + 33], SLOT + i);
            let c = if lit { [1.0, 1.0, 0.0, 1.0] } else { [1.0; 4] };
            if lit {
                vui.blit_bar3(r, &[], c, p, 56, 58, 57, 175, 0, 1.0, 0, true);
                self.window.init(vui, r, [p[0] + 87, p[1] + 13], 175, 1, 0);
                self.window.tick_r(vui, r, 17, 0, true);
            } else {
                vui.blit_bar3(r, &[], c, p, 53, 55, 54, 175, 0, 1.0, 0, true);
            }
            p[1] += 39;
        }
        for &(id, slot, _) in &self.slots.clone() {
            let name = abilities.get(&id).map_or_else(Vec::new, |a| wide(&lang::server(&a.name)));
            if slot < 5 {
                let lit = self.mode == 2 && slot == self.slot as i64;
                let c = if lit { [1.0, 1.0, 0.0, 1.0] } else { [1.0; 4] };
                let p = [464, 60 + slot as i32 * 39];
                self.window.init(vui, r, [p[0] + 87, p[1] + 13], 175, 1, 0);
                self.window.text_box(vui, r, &name, 5, 0, 165, 1, c, 11);
                if lit {
                    self.window.tick_r(vui, r, 17, 0, true);
                }
            }
        }
    }

    /// `DrawSlots10`: ten rows in a window, the names on theirs, the
    /// pointer at the chosen one. With the client's bars 3 and 4 (`bars`,
    /// the Extended page's Ability Bars) there are more slots than its rows:
    /// ten show at a time, bars 1 and 2 then bars 3 and 4 (`slot_page`), a
    /// row only for a slot there is, and a scroll bar beside them says which.
    fn draw_slots10(&mut self, vui: &Vui, r: &mut dyn Raster, abilities: &BTreeMap<i64, Ability>, count: i32) {
        self.window.init(vui, r, [545, 155], 190, 10, 1);
        self.window.open(true);
        let w = self.window.size[0] - 40;
        let first = self.slot_page(abilities, count) * 10;
        let pc = self.pc_slots.is_some();
        if pc {
            let pages = (count + 9) / 10;
            if self.mode == 2 && pages > 1 {
                self.window.text(vui, r, &wide(&lang::meaning("Bar", "spell bar")), 16, -1, [1.0; 4], 1);
                for page in 0..pages {
                    let x = 52 + 31 * page;
                    let c = if page == first / 10 { [1.0, 1.0, 0.0, 1.0] } else { [1.0; 4] };
                    self.window.text_box(vui, r, &wide(&(page + 1).to_string()), x, -1, 28, 1, c, 13);
                    let mut hit = crate::pointer::rows_rect(&self.window, vui, r, x, -1, 28, 1);
                    hit[0] = self.window.top_left()[0] + x;
                    self.hits.push(hit, PC_PAGE + page);
                }
            } else {
                self.window.text_box(vui, r, &wide(&format!("Bar {}", first / 10 + 1)), 20, -1, w, 1, [1.0; 4], 9);
            }
        }
        for i in 0..(count - first).min(10) {
            self.window.text_box(vui, r, &[], 20, i, w, 1, [0.0, 0.0, 0.0, 1.0], 4);
            self.hits.push(crate::pointer::rows_rect(&self.window, vui, r, 20, i, w, 1), SLOT + first + i);
            if pc {
                let c = if self.mode == 2 && self.slot == first + i { [1.0, 1.0, 0.0, 1.0] } else { [1.0; 4] };
                self.window.text_box(vui, r, &wide(&(first + i + 1).to_string()), 34, i, 27, 1, c, 1);
            }
        }
        for &(id, slot, _) in &self.slots.clone() {
            let name = abilities.get(&id).map_or_else(Vec::new, |a| wide(&lang::server(&a.name)));
            if (first as i64..(first + 10).min(count) as i64).contains(&slot) {
                let lit = self.mode == 2 && slot == self.slot as i64;
                let c = if lit { [1.0, 1.0, 0.0, 1.0] } else { [1.0; 4] };
                let (x, width, flags) = if pc { (64, w - 44, 3) } else { (20, w, 11) };
                self.window.text_box(vui, r, &name, x, slot as i32 - first, width, 1, c, flags);
            }
        }
        if self.mode == 2 {
            self.window.tick_r(vui, r, 32, self.slot - first, true);
        }
        if count > 10 {
            let (top, bottom) = (self.window.row_center(vui, r, 0)[1], self.window.row_center(vui, r, 9)[1]);
            let h = vui.font_height(r);
            let pages = (count + 9) / 10;
            self.window.draw_vscroll(vui, r, [self.window.top_left()[0] + 6, top - h / 2], bottom - top + h, first as f32 / (10 * (pages - 1)) as f32);
        }
    }

    /// Which ten slots `draw_slots10` shows, by the first's tens: the chosen
    /// slot's while one is chosen, else the selected ability's where it is
    /// memorized, else the first ten.
    fn slot_page(&self, abilities: &BTreeMap<i64, Ability>, count: i32) -> i32 {
        let slot = if self.mode == 2 {
            self.slot as i64
        } else {
            let row = (self.sel >= 0).then(|| self.rows.get(self.sel as usize)).flatten();
            row.and_then(|r| abilities.get(&r.id)).filter(|a| a.valid != 0).map_or(0, |a| a.slot)
        };
        if (0..count as i64).contains(&slot) { (slot / 10) as i32 } else { 0 }
    }
}

/// The book's middle frame (`SpellBook::draw`): its top and height.
const MIDDLE: [i32; 2] = [39, 294];

/// The book's bottom rails' line (two below the start menu's, as its whole
/// frame is): the middle frame's bottom edge and the side panels' rails.
const BOTTOM_RAIL: i32 = 315;

/// An ability's name and what the book says of it over its description:
/// target, cast and recast times, power, weapon, level, range and parts.
pub(crate) fn ability_header(vui: &Vui, a: &Ability) -> String {
    let word = |id: i32| vui.words.get(id, vui.language).to_string();
    let mut s = format!("{}\n", lang::server(&a.name));
    // AddScope
    let scope = TARGET_WORDS.iter().rev().find(|t| t.1 == a.scope).map_or_else(|| a.scope.to_string(), |t| word(t.0));
    s += &format!("{}: {scope} ", word(465));
    s += &format!("{}: {} ", word(463), a.cast_time);
    s += "\n";
    s += &format!("{}: {} ", word(464), a.cooldown);
    s += &format!("{}: {} ", word(466), a.power_cost);
    s += "\n";
    // AddEquipReq
    s += &format!("{}: ", word(467));
    if a.equip_req == 0 {
        s += &format!("{} ", word(302));
    } else if a.equip_req & 0xFF == 255 {
        s += &format!("{} ", word(471));
    } else {
        for i in 0..8 {
            if (a.equip_req >> i) & 1 != 0
                && let Some(w) = WEAPON_WORDS.iter().rev().find(|w| w.1 == i)
            {
                s += &format!("{} ", word(w.0));
            }
        }
    }
    s += "\n";
    s += &format!("{}: {} ", word(503), a.level);
    s += &format!("{}: {:.1}", word(457), a.range);
    s += "\n";
    // AddRecords
    if !a.parts.is_empty() {
        s += &format!("{}: ", word(468));
        s += &a.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
    }
    s
}

/// The widest a tooltip's text runs before it wraps, frame pixels.
const TIP_WRAP: i32 = 300;

/// A spell's tooltip laid out: its heading's lines, its description's, the
/// gap between and the box round them (frame pixels, at its own size).
pub(crate) struct AbilityTip {
    head: Vec<Vec<u16>>,
    desc: Vec<Vec<u16>>,
    gap: i32,
    pub size: [i32; 2],
}

impl AbilityTip {
    /// What the book says of `a` and its whole description.
    pub fn of(vui: &Vui, r: &dyn Raster, a: &Ability) -> Self {
        let header = ability_header(vui, a);
        let head = wrap(vui, r, header.trim_end(), TIP_WRAP);
        let desc = if a.desc.trim().is_empty() { Vec::new() } else { wrap(vui, r, &lang::server(a.desc.trim_end()), TIP_WRAP) };
        Self::laid(vui, r, head, desc)
    }

    /// Move HUD's sample. Its first line is empty: the piece's name is there.
    pub fn sample(vui: &Vui, r: &dyn Raster) -> Self {
        let mut head = vec![Vec::new()];
        head.extend(wrap(vui, r, &lang::text("Spell details appear here."), TIP_WRAP));
        let desc = wrap(vui, r, &lang::text("Drag to move or drag a corner to resize."), TIP_WRAP);
        Self::laid(vui, r, head, desc)
    }

    fn laid(vui: &Vui, r: &dyn Raster, head: Vec<Vec<u16>>, desc: Vec<Vec<u16>>) -> Self {
        let _keep = lang::keep(); // the lines are the translation's already
        let fh = vui.font_height(r);
        let gap = if desc.is_empty() { 0 } else { fh / 2 };
        let w = head.iter().chain(&desc).map(|l| vui.string_width(r, l)).max().unwrap_or(0) + 20;
        let h = (head.len() + desc.len()) as i32 * fh + gap + 10;
        Self { head, desc, gap, size: [w, h] }
    }

    /// Drawn with its top left at `at`, in the box that names a buff
    /// (`buffwnd`).
    pub fn draw(&self, vui: &Vui, r: &mut dyn Raster, at: [i32; 2]) {
        let _keep = lang::keep();
        let fh = vui.font_height(r);
        r.blit(icon_id("black"), 0, at, [0, 0], self.size, 3, 0.85);
        let fp = FrameParam { tl: (101, 0), top: (102, 0), tr: (103, 0), right: (104, 1), br: (106, 0), bottom: (102, 2), bl: (105, 0), left: (104, 0) };
        vui.blit_frame(r, at, self.size, &fp, 3, 1.0, true);
        let mut y = at[1] + 5;
        for (k, line) in self.head.iter().enumerate() {
            let colour = if k == 0 { [1.0, 1.0, 0.0, 1.0] } else { [0.75, 0.85, 1.0, 1.0] };
            vui.draw_string_ex(r, line, at[0] + 10, y, colour, true);
            y += fh;
        }
        y += self.gap;
        for line in &self.desc {
            vui.draw_string_ex(r, line, at[0] + 10, y, [1.0; 4], true);
            y += fh;
        }
    }
}

/// `text`'s lines no wider than `w`: broken at spaces, its own newlines
/// kept, a word wider than `w` on a line of its own.
fn wrap(vui: &Vui, r: &dyn Raster, text: &str, w: i32) -> Vec<Vec<u16>> {
    let mut lines = Vec::new();
    for part in text.split('\n') {
        if let Some(rows) = crate::language::wrap(part, w, |s| vui.string_width(r, &wide(s))) {
            // (an empty part is a line too)
            lines.extend(if rows.is_empty() { vec![Vec::new()] } else { rows.iter().map(|l| wide(l)).collect() });
            continue;
        }
        let mut line = String::new();
        for word in part.split_whitespace() {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && vui.string_width(r, &wide(&next)) > w {
                lines.push(wide(&std::mem::replace(&mut line, word.to_string())));
            } else {
                line = next;
            }
        }
        lines.push(wide(&line));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ability(id: i64, index: i64, level: i64, valid: bool, slot: i64) -> Ability {
        Ability { id, display_index: index, level, valid: valid as i64, slot, p14: 1, icon_back: -1, ..Default::default() }
    }

    /// In a window wider than 4:3 the book is the 4:3 picture the game draws,
    /// as the start menu is: every piece at the game's place, nothing at a
    /// side, the start menu's band across its top (in a 4:3 window too), and
    /// its open edges closed, a post at each from the screen's top through
    /// the band down to the bottom rail, as the start menu's (until
    /// 2026-10-23 from the middle frame's top corner, the world round the
    /// tabs: F3 20261023-075253). A 4:3 window draws no post (the control);
    /// what else either draws is the same. A pointer meets the rows, the tabs
    /// and the slots at their places in the picture; where a wide window had
    /// them, out at its sides until 2026-10-23, is off them.
    #[test]
    fn the_book_stays_four_by_three_closed_at_its_edges() {
        use crate::startmenu::posts;
        use Anchor::{Frame, Middle};
        let vui = posts::vui();
        let drawn = |side: i32, mode: i32| {
            let (mut b, map) = book(&[ability(1, 3, 1, false, -1), ability(2, 4, 1, false, -1), ability(3, 8, 1, false, -1)]);
            let mut r = crate::pointer::testing::Wide::new(side);
            b.open(&vui, &r, 0, 0);
            b.mode = mode;
            b.draw(&vui, &mut r, &map, 0, 1, 0);
            (b, r)
        };
        let (_, tv) = drawn(0, 0);
        let (mut b, wide) = drawn(106, 0);
        assert!(wide.2.iter().all(|b| b.0 == Frame || b.0 == Middle), "nothing at a side");
        assert!(wide.2.contains(&(Frame, [-1, 50], [140, 265])), "the left panel");
        assert!(wide.2.contains(&(Frame, [461, 50], [189, 265])), "the right panel");
        for at in [[-1, 39], [-1, 315], [461, 39], [461, 315], [139, 39], [150, 50]] {
            assert!(wide.2.iter().any(|b| b.0 == Frame && b.1 == at), "{at:?}");
        }
        assert!(wide.2.iter().any(|b| b.0 == Middle && b.1 == [4, 50]), "the first row");
        // the start menu's band, the first piece, in either window
        for drawn in [&tv.2, &wide.2] {
            assert_eq!(drawn.first(), Some(&(Frame, [-1, -1], [642, 48])), "the band");
        }
        let added: Vec<_> = wide.2.iter().filter(|b| !tv.2.contains(b)).copied().collect();
        assert_eq!(added, posts::made_below(Frame, MIDDLE[0], true, BOTTOM_RAIL + crate::startmenu::RAIL_BAR));
        let rest: Vec<_> = wide.2.iter().filter(|b| !added.contains(b)).copied().collect();
        assert_eq!(rest, tv.2);
        // the pointer: the third row and the third tab at their places
        assert!(b.point([40.0 - 106.0, (50 + 44 * 2 + 20) as f32]).is_empty(), "where the row went");
        assert_eq!(b.point([40.0, (50 + 44 * 2 + 20) as f32]), vec![MOVED]);
        assert_eq!(b.sel, 2);
        assert_eq!(b.point([37.0 + 73.0 * 2.0 + 30.0, 20.0]), vec![key::RIGHT, key::RIGHT]);
        // the slots (464 to 639; they went out to 570 to 745)
        let (mut s2, _) = drawn(106, 2);
        assert!(s2.point([700.0, (60 + 39 + 10) as f32]).is_empty(), "where the slot went");
        assert_eq!(s2.point([500.0, (60 + 39 * 3 + 10) as f32]), vec![MOVED]);
        assert_eq!(s2.slot, 3);
    }

    fn book(list: &[Ability]) -> (SpellBook, BTreeMap<i64, Ability>) {
        let map: BTreeMap<i64, Ability> = list.iter().map(|a| (a.id, a.clone())).collect();
        let mut b = SpellBook { visible: true, tab_count: 6, ..Default::default() };
        b.build(&map);
        (b, map)
    }

    #[test]
    fn a_long_description_is_shown_whole_in_the_tooltip() {
        let words: Vec<String> = (0..30).map(|k| format!("word{k}")).collect();
        let a = Ability { name: "Frost Orb".into(), desc: words.join(" "), ..Ability::default() };
        let mut said = crate::pointer::testing::Said::default();
        let vui = crate::pointer::testing::vui();
        AbilityTip::of(&vui, &said, &a).draw(&vui, &mut said, [100, 100]);
        assert_eq!(said.0[0], "Frost Orb");
        let all = said.0.join(" ");
        assert!(words.iter().all(|w| all.split_whitespace().any(|s| s == w)), "{all}");
        // no line wider than the wrap (8 px a character in this font)
        assert!(said.0.iter().all(|l| l.chars().count() * 8 <= TIP_WRAP as usize), "{:?}", said.0);
    }

    /// `Shown` and `CompareSpells`: this tab's levels, items (252 up) and
    /// unusable ones out, by display index with -1 last.
    #[test]
    fn rows_are_the_tabs_abilities_by_display_index() {
        let mut list = vec![ability(1, 5, 3, false, -1), ability(2, -1, 1, false, -1), ability(3, 2, 10, true, 4), ability(4, 1, 11, false, -1), ability(5, 252, 1, false, -1)];
        list.push(Ability { p14: 0, ..ability(6, 0, 1, false, -1) });
        let (mut b, map) = book(&list);
        assert_eq!(b.rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![3, 1, 2]);
        b.tab = 1;
        b.build(&map);
        assert_eq!(b.rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![4]);
        // the memorized, by slot, whatever the tab
        assert_eq!(b.slots, vec![(3, 4, 2)]);
    }

    /// Memorize on an unmemorized row opens slot choice; X sends 0x0033
    /// with its display index and the slot; one already memorized says 912.
    #[test]
    fn memorize_sends_0033_with_index_and_slot() {
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1), ability(2, 9, 2, true, 0)]);
        b.key(&map, 2, 134, true, 0);
        assert!(b.popup.visible);
        b.key(&map, 2, 134, true, 0);
        assert_eq!(b.mode, 2, "Memorize: Equip");
        for _ in 0..12 {
            b.key(&map, 2, 139, true, 0);
        }
        assert_eq!(b.slot, 9, "ten slots with the expansion, clamped");
        let out = b.key(&map, 2, 134, true, 0);
        assert_eq!(out, vec![Out::Send0033(7, 9)]);
        assert_eq!(b.mode, 0);
        // the memorized one
        b.sel = 1;
        b.key(&map, 1, 134, true, 0);
        let out = b.key(&map, 1, 134, true, 0);
        assert_eq!(out, vec![Out::Word(912)]);
        assert_ne!(b.mode, 2);
    }

    /// Unmemorize (the popup's third, vanilla's): a memorized ability off its
    /// own slot alone, as 0x0033 with its display index and that slot (the
    /// toggle the server answers with 0x00B4); on one not memorized, nothing
    /// (the control).
    #[test]
    fn unmemorize_sends_0033_for_its_own_slot() {
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1), ability(2, 9, 2, true, 3)]);
        let unmemorize = |b: &mut SpellBook| {
            b.key(&map, 2, 134, true, 0);
            assert!(b.popup.visible);
            for _ in 0..2 {
                b.key(&map, 2, 139, true, 0);
                if b.popup.list.flash.pulse(139) {
                    b.popup.list.scroll(1, 0, &mut Vec::new());
                }
            }
            assert_eq!(b.popup.list.sel, 2, "the popup down to Unmemorize");
            b.key(&map, 2, 134, true, 0)
        };
        b.sel = 1; // the memorized one, on slot 3
        assert_eq!(unmemorize(&mut b), vec![Out::Send0033(9, 3), Out::Sound(13)]);
        b.sel = 0;
        assert_eq!(unmemorize(&mut b), vec![], "not memorized: nothing");
    }

    /// Move: the ability's own slot first, and the one chosen; Clear a Bar: the bar, and
    /// No before Yes. A mercenary's book has neither.
    #[test]
    fn a_gem_moved_and_a_bar_cleared_from_the_popup() {
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1), ability(2, 9, 2, true, 3)]);
        let choose = |b: &mut SpellBook, msg: u32, id: i32| {
            let n = b.popup.rows(&Menus::default()).iter().position(|r| (r.1, r.2) == (msg, id)).unwrap();
            b.popup.list.sel = n as i32;
            b.key(&map, 2, 134, true, 0)
        };
        b.sel = 1;
        b.key(&map, 2, 134, true, 0);
        choose(&mut b, MOVE, 0);
        assert_eq!((b.mode, b.slot, b.moving), (2, 3, true));
        b.key(&map, 2, 139, true, 0);
        assert_eq!(b.key(&map, 2, 134, true, 0), vec![Out::Move(2, 4)]);
        assert!(!b.moving && b.mode == 0);
        // backed out of, the next Memorize is one
        b.key(&map, 2, 134, true, 0);
        choose(&mut b, MOVE, 0);
        b.key(&map, 2, 132, true, 0);
        b.sel = 0;
        b.key(&map, 2, 134, true, 0);
        assert!(matches!(choose(&mut b, MOVE, 0)[..], [Out::Say(_)]), "on no bar");
        b.key(&map, 2, 134, true, 0);
        choose(&mut b, 0x0804_0000, 0);
        assert_eq!(b.key(&map, 2, 134, true, 0), vec![Out::Send0033(7, 0)]);

        b.key(&map, 4, 134, true, 0);
        b.popup.list.sel = 5;
        b.key(&map, 4, 134, true, 0);
        assert_eq!(b.popup.rows(&Menus::default()).iter().map(|r| word(r.0).unwrap()).collect::<Vec<_>>(), ["Bar 1", "Bar 2", "Bar 3", "Bar 4"]);
        choose(&mut b, CLEAR_BAR, 1);
        assert_eq!(b.popup.rows(&Menus::default()).iter().map(|r| word(r.0).unwrap()).collect::<Vec<_>>(), ["No", "Yes, clear bar 2"]);
        assert_eq!((b.key(&map, 4, 134, true, 0), b.popup.visible), (vec![], false), "No");
        b.key(&map, 4, 134, true, 0);
        b.popup.list.sel = 5;
        b.key(&map, 4, 134, true, 0);
        choose(&mut b, CLEAR_BAR, 1);
        assert_eq!(choose(&mut b, CLEAR_YES, 1), vec![Out::ClearBar(1)]);
        b.anothers = true;
        assert!(b.popup_rows().iter().all(|r| !matches!(r.1, MOVE | CLEAR)));
    }

    /// R1 and R2 scroll a long description a line at a time (petition 1250),
    /// held within its lines (ten lines, four rows: six down at most) and back
    /// to its top on another ability; the control: a short one does not move.
    #[test]
    fn r1_and_r2_scroll_a_long_description() {
        use crate::pointer::testing::{NullRaster, vui};
        let (vui, mut r) = (vui(), NullRaster);
        let long = (1..=10).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n");
        let mut a = ability(1, 7, 1, false, -1);
        a.desc = long;
        let mut b2 = ability(2, 8, 1, false, -1);
        b2.desc = "short".into();
        let (mut b, map) = book(&[a, b2]);
        b.sel = 0;
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        for _ in 0..3 {
            b.key(&map, 1, 143, true, 0);
        }
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 3, "three down");
        b.key(&map, 1, 142, true, 0);
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 2, "one up");
        for _ in 0..20 {
            b.key(&map, 1, 143, true, 0);
        }
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 6, "held to its last four lines");
        // the wheel over the box: down a line (up negative), back up; off it, nothing
        b.desc_top = 0;
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert!(b.wheel([300.0, 270.0], -2.0), "the wheel over the description");
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 2, "two down on the wheel");
        assert!(b.wheel([300.0, 270.0], 1.0));
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 1, "one up on the wheel");
        assert!(!b.wheel([60.0, 70.0], -1.0), "off the box the wheel is the list's");
        b.sel = 1;
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 0, "another ability: its top");
        b.key(&map, 1, 143, true, 0);
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert_eq!(b.desc_top, 0, "the control: a short one stays");
    }

    /// A description longer than its four rows (petition 2107) ends its last
    /// row in □ and wraps short of it; □ (the keyboard's Q too), a click or a
    /// tap on the box opens the game's inspect window over the book with the
    /// name and the whole description, which the arrows scroll to its end,
    /// every word drawn, and △ (or a click off it) closes, back to the list;
    /// the list's keys meanwhile move nothing. The control: one that fits is
    /// drawn as before (the full width, no glyph) and □ and a click on it do
    /// nothing.
    #[test]
    fn a_cut_off_description_opens_whole() {
        use crate::pointer::testing::{NullRaster, Said, vui};
        let vui = vui();
        let long: String = (0..120).map(|i| format!("word{i} ")).collect();
        let mut a = ability(1, 7, 1, false, -1);
        a.name = "Gift of Health".into();
        a.desc = long.trim_end().into();
        let mut b2 = ability(2, 8, 1, false, -1);
        b2.desc = "short".into();
        let (mut b, map) = book(&[a, b2]);
        let mut r = Said::default();
        b.open(&vui, &r, 0, 0);
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        assert!(b.more, "cut off");
        assert!(r.0.iter().any(|s| s.ends_with("...")), "its last row ends as the game cuts it");
        assert!(!r.0.iter().any(|s| s.contains("word119")), "the end is not in the box");
        assert_eq!(b.point([300.0, 270.0]), vec![key::SQUARE], "a click on the box: □");
        assert_eq!(b.key(&map, 1, 133, true, 0), vec![Out::Sound(13)]);
        assert!(b.key(&map, 1, 133, false, 0).is_empty());
        let mut r = Said::default();
        b.draw(&vui, &mut r, &map, 0, 1, 10);
        assert!(b.inspect.visible, "the window, over the book");
        let (lines, shown) = b.inspect.lines_shown();
        assert!(lines > shown, "longer than the window: it scrolls ({lines} lines, {shown} shown)");
        assert!(r.0.iter().any(|s| s == "Gift of Health"), "its name first");
        // the list's keys go to the window: down scrolls it, the book's row stays
        b.key(&map, 1, 139, true, 20);
        for t in 0..400 {
            b.draw(&vui, &mut r, &map, 0, 1, 30 + t);
        }
        b.key(&map, 1, 139, false, 500);
        assert_eq!(b.sel, 0, "the book's selection did not move");
        let said = r.0.join(" ");
        for i in 0..120 {
            assert!(said.split_whitespace().any(|w| w == format!("word{i}")), "word{i} drawn in the window");
        }
        // a click off the window is △, which closes it
        assert_eq!(b.point([20.0, 20.0]), vec![key::TRIANGLE]);
        assert!(b.point([320.0, 170.0]).is_empty(), "on the window: its glyphs'");
        assert_eq!(b.key(&map, 1, 132, true, 600), vec![Out::Sound(8)]);
        assert!(!b.inspect.visible && b.mode == 0, "back to the list");
        assert!(b.key(&map, 1, 132, false, 600).is_empty());
        // the control: one that fits
        b.sel = 1;
        let mut fits = Said::default();
        b.draw(&vui, &mut fits, &map, 0, 1, 700);
        assert!(!b.more);
        assert!(fits.0.iter().any(|s| s == "short"));
        assert!(b.point([300.0, 270.0]).is_empty(), "a click on a box that fits: nothing");
        assert!(b.key(&map, 1, 133, true, 800).is_empty(), "□: nothing");
        b.draw(&vui, &mut NullRaster, &map, 0, 1, 900);
        assert!(!b.inspect.visible);
    }

    /// Arrange: hold one, move, X sends 0x003A (held index, target index);
    /// on itself nothing is sent.
    /// Ability Sort: the rows by level, the selection kept on its ability;
    /// Arrange goes back to the character's own order, which it changes.
    #[test]
    fn the_book_sorts_by_level_and_arrange_goes_back() {
        use crate::abilitysort::Sort;
        crate::settings::testing::reset(false);
        let (mut b, map) = book(&[ability(1, 3, 9, false, -1), ability(2, 4, 2, false, -1), ability(3, 8, 5, false, -1), ability(4, 1, 5, false, -1)]);
        let ids = |b: &SpellBook| b.rows.iter().map(|r| r.id).collect::<Vec<_>>();
        assert_eq!(ids(&b), [4, 1, 2, 3]);
        b.sel = 1;
        for want in [[2, 4, 3, 1], [1, 4, 3, 2], [4, 1, 2, 3]] {
            b.popup_message(&map, SORT, 0, 0, &mut Vec::new());
            assert_eq!((ids(&b), b.rows[b.sel as usize].id), (want.to_vec(), 1));
        }
        b.popup_message(&map, SORT, 0, 0, &mut Vec::new());
        b.popup_message(&map, 0x0808_0000, 0, 0, &mut Vec::new());
        assert_eq!((crate::settings::ability_sort(), ids(&b)), (Sort::Own, vec![4, 1, 2, 3]));
        assert_eq!((b.mode, b.held.id, b.held_at), (1, 1, 1));
        crate::settings::testing::reset(false);
    }

    #[test]
    fn arrange_sends_003a() {
        let (mut b, map) = book(&[ability(1, 3, 1, false, -1), ability(2, 4, 1, false, -1), ability(3, 8, 1, false, -1)]);
        b.key(&map, 1, 134, true, 0);
        b.key(&map, 1, 139, true, 0); // the popup down to Arrange
        // the auto-repeat's first pulse, without drawing
        if b.popup.list.flash.pulse(139) {
            b.popup.list.scroll(1, 0, &mut Vec::new());
        }
        b.key(&map, 1, 134, true, 0);
        assert_eq!(b.mode, 1);
        b.sel = 2;
        let out = b.key(&map, 1, 134, true, 0);
        assert_eq!(out, vec![Out::Sound(13), Out::Send003A(3, 8)]);
        b.mode = 1;
        b.held_at = 2;
        let out = b.key(&map, 1, 134, true, 0);
        assert_eq!(out, vec![Out::Sound(13)], "placed on itself: nothing sent");
    }

    /// A click selects an ability, a second opens its popup, whose row a
    /// click uses and off which a click closes it; a level tab is the right
    /// steps round to it (the list only); while a slot is chosen the slots
    /// take the clicks (five, or ten with the expansion), not the rows.
    #[test]
    fn a_pointer_takes_the_book() {
        use crate::pointer::testing::{NullRaster, mid, vui};
        let (vui, mut r) = (vui(), NullRaster);
        let (mut b, map) = book(&[ability(1, 3, 1, false, -1), ability(2, 4, 1, false, -1), ability(3, 8, 1, false, -1)]);
        b.open(&vui, &r, 0, 0);
        b.draw(&vui, &mut r, &map, 0, 1, 0);
        let row = |k: i32| [40.0, (50 + 44 * k + 20) as f32];
        assert_eq!(b.point(row(2)), vec![MOVED]);
        assert_eq!(b.sel, 2);
        assert!(b.point(row(3)).is_empty(), "past the three abilities");
        assert!(b.point([300.0, 200.0]).is_empty(), "the description");
        assert_eq!(b.point(row(2)), vec![key::CROSS], "the selection: its popup");
        // the tabs: the third place from the left is two steps right
        assert_eq!(b.point([37.0 + 73.0 * 2.0 + 30.0, 20.0]), vec![key::RIGHT, key::RIGHT]);
        assert!(b.point([20.0, 20.0]).is_empty(), "the tab shown");
        // ✕: the popup, grown, then its rows
        b.key(&map, 1, 134, true, 0);
        assert!(b.popup.visible);
        for t in [100, 200, 300, 400, 500] {
            b.draw(&vui, &mut r, &map, 0, 1, t);
        }
        let at = b.popup.list.pos;
        assert_eq!(b.point([(at[0] + 40) as f32, (at[1] + 20 + 19) as f32]), vec![key::CROSS]);
        assert_eq!(b.popup.list.sel, 1, "Arrange");
        assert_eq!(b.point(row(0)), vec![key::TRIANGLE], "off the popup: closed");
        assert_eq!(b.sel, 2, "nothing selected under it");
        // choosing a slot: the slots take the clicks, the rows and the tabs none
        b.popup.visible = false;
        b.mode = 2;
        b.draw(&vui, &mut r, &map, 0, 1, 600);
        assert!(b.point(row(1)).is_empty());
        assert!(b.point([37.0 + 73.0 + 30.0, 20.0]).is_empty());
        let slot = |j: i32| [500.0, (60 + 39 * j + 10) as f32];
        assert_eq!(b.point(slot(3)), vec![MOVED]);
        assert_eq!(b.slot, 3);
        assert_eq!(b.point(slot(3)), vec![key::CROSS]);
        assert!(b.point(slot(5)).is_empty(), "five slots without the expansion");
        // ten with it, rows of a window
        b.draw(&vui, &mut r, &map, 0, 2, 700);
        let mut slots = Window::default();
        slots.init(&vui, &NullRaster, [545, 155], 190, 10, 1);
        let w10 = crate::pointer::rows_rect(&slots, &vui, &NullRaster, 20, 7, 150, 1);
        assert_eq!(b.point(mid(w10)), vec![MOVED]);
        assert_eq!(b.slot, 7);
        // in the list, a slot is not chosen
        b.mode = 0;
        assert!(b.point(mid(w10)).is_empty());
    }

    /// Escape: back from slot choice, then out of the book.
    #[test]
    fn escape_backs_out() {
        let (mut b, map) = book(&[ability(1, 3, 1, false, -1)]);
        b.mode = 2;
        assert_eq!(b.key(&map, 1, 27, true, 0), vec![Out::Sound(8)]);
        assert_eq!(b.mode, 0);
        assert_eq!(b.key(&map, 1, 27, true, 0), vec![Out::Sound(8), Out::Close]);
    }

    /// The client's bars (the Extended page's Ability Bars): Memorize offers
    /// five slots a bar, twenty with four (clamped at 19), and X sends
    /// 0x0033 with the slot as for any; the ten rows show the chosen slot's
    /// ten, a click there that slot, and with three bars the second ten is
    /// five rows; in the list the ten shown are the selected ability's, where
    /// it is memorized, else the first (the control). Two bars stop at slot
    /// 9 (`memorize_sends_0033_with_index_and_slot`).
    #[test]
    fn more_bars_offer_more_slots_ten_at_a_time() {
        use crate::pointer::testing::{NullRaster, mid, vui};
        let (vui, mut r) = (vui(), NullRaster);
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1), ability(2, 9, 2, true, 12)]);
        b.open(&vui, &r, 0, 0);
        b.key(&map, 4, 134, true, 0);
        b.key(&map, 4, 134, true, 0);
        assert_eq!(b.mode, 2, "Memorize: Equip");
        for _ in 0..25 {
            b.key(&map, 4, 139, true, 0);
        }
        assert_eq!(b.slot, 19, "twenty slots with four bars, clamped");
        let mut slots = Window::default();
        slots.init(&vui, &NullRaster, [545, 155], 190, 10, 1);
        let row = |i: i32| mid(crate::pointer::rows_rect(&slots, &vui, &NullRaster, 20, i, 150, 1));
        b.draw(&vui, &mut r, &map, 0, 4, 100);
        assert_eq!(b.point(row(3)), vec![MOVED]);
        assert_eq!(b.slot, 13, "the second ten's fourth row");
        assert_eq!(b.key(&map, 4, 134, true, 0), vec![Out::Send0033(7, 13)]);
        b.mode = 2;
        b.slot = 12;
        b.draw(&vui, &mut r, &map, 0, 3, 200);
        assert_eq!(b.point(row(4)), vec![MOVED]);
        assert_eq!(b.slot, 14);
        assert!(b.point(row(5)).is_empty(), "no slot 15 with three bars");
        // the list: the selected ability's ten, else the first
        b.mode = 0;
        b.sel = 1;
        b.draw(&vui, &mut r, &map, 0, 4, 300);
        assert_eq!(b.hits.at(row(2)), Some(SLOT + 12), "ability 2 is on slot 12");
        b.sel = 0;
        b.draw(&vui, &mut r, &map, 0, 4, 400);
        assert_eq!(b.hits.at(row(2)), Some(SLOT + 2), "ability 1 is on none");
    }

    #[test]
    fn pc_memorizes_the_selected_gem_on_each_ten_slot_bar() {
        use crate::pointer::testing::{Said, mid, vui};
        let (vui, mut r) = (vui(), Said::default());
        let mut known = ability(2, 9, 2, true, 39);
        known.name = "Last Spell".into();
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1), known]);
        b.set_pc_slot_capacity(Some(40));
        b.open(&vui, &r, 2, 0);
        for (page, slot) in [(0, 0), (1, 19), (2, 25), (3, 39)] {
            b.build(&map); // next frame uses the last server update
            b.key(&map, 2, 13, true, 0); // selected spell
            b.key(&map, 2, 13, true, 0); // Memorize
            assert_eq!(b.mode, 2);
            let mut grid = Window::default();
            grid.init(&vui, &r, [545, 155], 190, 10, 1);
            let button = [grid.top_left()[0] as f32 + (52 + 31 * page + 14) as f32, grid.row_center(&vui, &r, -1)[1] as f32];
            b.draw(&vui, &mut r, &map, 0, 2, 10);
            let keys = b.point(button);
            assert_eq!(keys, vec![key::RIGHT; page as usize]);
            for k in keys { b.key(&map, 2, k, true, 20); }
            assert_eq!(b.slot, page * 10);
            r.0.clear();
            b.draw(&vui, &mut r, &map, 0, 2, 30);
            for number in (page * 10 + 1)..=(page * 10 + 10) {
                assert!(r.0.contains(&number.to_string()), "gem number {number} is on the page");
            }
            if page == 3 { assert!(r.0.contains(&"Last Spell".into())); }
            let at = mid(crate::pointer::rows_rect(&grid, &vui, &r, 20, slot % 10, 150, 1));
            if slot != b.slot { assert_eq!(b.point(at), [MOVED]); }
            assert_eq!(b.point(at), [key::CROSS]);
            assert_eq!(b.key(&map, 2, key::CROSS, true, 40), [Out::Send0033(7, i64::from(slot))]);
            assert_eq!(map[&1].slot, -1, "only the server reply changes a memorized slot");
        }
        b.sel = 1;
        r.0.clear();
        b.draw(&vui, &mut r, &map, 0, 2, 50);
        assert!(r.0.contains(&"Bar 4".into()) && r.0.contains(&"Last Spell".into()), "the learned spell shows its equipped bar");
    }

    #[test]
    fn pc_slot_pages_obey_server_and_profile_capacity() {
        use crate::pointer::testing::{NullRaster, vui};
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1)]);
        let vui = vui();
        b.open(&vui, &NullRaster, 2, 0);
        for capacity in [5, 10, 20, 30, 40] {
            b.set_pc_slot_capacity(Some(capacity));
            b.build(&map);
            b.key(&map, 2, 13, true, 0);
            b.key(&map, 2, 13, true, 0);
            for _ in 0..3 { b.key(&map, 2, 18, true, 0); }
            for _ in 0..9 { b.key(&map, 2, key::DOWN, true, 0); }
            assert_eq!(b.slot, capacity - 1);
            assert_eq!(b.key(&map, 2, key::RIGHT, true, 0), [Out::Sound(9)]);
            assert_eq!(b.key(&map, 2, key::DOWN, true, 0), [Out::Sound(9)]);
            assert_eq!(b.key(&map, 2, 13, true, 0), [Out::Send0033(7, i64::from(capacity - 1))]);
        }
        b.build(&map);
        b.key(&map, 2, 13, true, 0);
        b.key(&map, 2, 13, true, 0);
        b.key(&map, 2, key::RIGHT, true, 0);
        assert_eq!(b.slot, 10);
        b.set_pc_slot_capacity(Some(5));
        assert_eq!((b.mode, b.slot), (0, 0), "a lower limit cancels an outstanding slot selection");
        b.set_pc_slot_capacity(None);
        b.key(&map, 2, 13, true, 0);
        b.key(&map, 2, 13, true, 0);
        assert!(b.key(&map, 2, key::RIGHT, true, 0).is_empty());
        assert_eq!(b.slot, 0, "the Controller book retains its original input");
    }

    /// A PC ability-page raster: 21 px text (the dense font), 8 px glyphs,
    /// no surfaces, recording the strings drawn.
    #[derive(Default)]
    struct Dense {
        texts: Vec<String>,
    }

    impl Layout for Dense {}

    impl Raster for Dense {
        fn blit(&mut self, _: u32, _: u32, _: [i32; 2], _: [i32; 2], _: [i32; 2], _: i32, _: f32) {}
        fn stretch_blit(&mut self, _: u32, _: u32, _: [i32; 2], _: [i32; 2], _: [i32; 2], _: [i32; 2], _: i32, _: f32) {}
        fn fill_fan(&mut self, _: [f32; 4], _: [[i32; 2]; 4]) {}
        fn blit_full(&mut self, _: u32, _: u32, _: [i32; 2], _: i32, _: f32) {}
        fn draw_string(&mut self, _: [i32; 2], _: [f32; 4], s: &[u16]) {
            self.texts.push(String::from_utf16_lossy(s));
        }
        fn draw_centered_string(&mut self, at: [i32; 2], color: [f32; 4], s: &[u16], mode: u32) {
            self.draw_string(at, color, s);
            let _ = mode;
        }
        fn string_width(&self, s: &[u16]) -> i32 {
            s.len() as i32 * 8
        }
        fn point_size(&self) -> i32 {
            21
        }
        fn viewport(&self) -> [i32; 4] {
            [0, 0, 640, 448]
        }
        fn set_viewport(&mut self, _: [i32; 4]) {}
        fn has(&self, _: u32) -> bool {
            false
        }
    }

    /// The modern PC ability page: hovering a spell row selects it and fills
    /// the detail pane, the wheel over the detail pane scrolls a long
    /// description, the wheel over the left list scrolls the rows shown
    /// without moving the selection, one click on a row opens its action
    /// menu in the modern style with hover highlighting, and a level tab is
    /// one click away.
    #[test]
    fn the_pc_ability_page_hovers_inspects_scrolls_and_opens_actions() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let lines: Vec<String> = (1..=1900)
            .map(|n| match n {
                1016 => "Memorize".to_string(),
                200 => "Arrange".to_string(),
                1800 => "Unmemorize All".to_string(),
                161 => "Exit".to_string(),
                1729..=1734 => format!("{}-{}", (n - 1729) * 10 + 1, (n - 1729) * 10 + 10),
                _ => format!("word {n}"),
            })
            .collect();
        let mut vui = Vui::new(vi::strtab::StringTable::parse(lines.join("\n").as_bytes()).unwrap(), Default::default(), Vec::new());
        vui.time = 1_000;
        let long: String = (0..240).map(|i| format!("word{i} ")).collect();
        let mut list = Vec::new();
        for k in 0..12i64 {
            let mut a = ability(k + 1, k, 1, k == 0, if k == 0 { 2 } else { -1 });
            a.name = format!("Spell {k}");
            a.desc = if k == 2 { long.trim_end().to_string() } else { format!("Desc {k}.") };
            list.push(a);
        }
        let (mut b, map) = book(&list);
        b.open(&vui, &Dense::default(), 2, 0);
        let row = |i: i32| [130.0, 68.0 + 38.0 * i as f32 + 18.0];
        b.hover(Some(row(2)));
        let mut r = Dense::default();
        let out = b.draw(&vui, &mut r, &map, 0, 2, 10);
        assert!(out.is_empty());
        assert!(b.pc_skin);
        assert_eq!(b.sel, 2, "hover selects the third spell");
        assert!(r.texts.iter().any(|t| t == "Spell 2"), "the hovered spell's name is drawn: {:?}", r.texts);
        assert!(r.texts.iter().any(|t| t.contains("word0")), "its description is drawn");
        assert!(b.pc_desc_max > 0, "the long description overflows the pane");

        // the wheel over the right detail pane scrolls the description text
        assert!(b.wheel([500.0, 180.0], -2.0));
        assert_eq!(b.desc_top, 2.min(b.pc_desc_max));
        assert!(b.wheel([500.0, 180.0], 1.0));
        assert_eq!(b.desc_top, 1.min(b.pc_desc_max));
        // the wheel over the left list scrolls the view; the selection stays
        b.hover(None);
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 20);
        assert!(b.wheel([130.0, 180.0], -1.0), "the wheel over the list");
        assert_eq!(b.top, 1, "the list scrolls a row");
        assert_eq!(b.sel, 2, "the selection stays on the hovered spell");
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 30);
        assert_eq!(b.top, 1, "the draw keeps the scrolled view");
        assert_eq!(b.sel, 2);
        assert!(b.wheel([130.0, 180.0], 5.0));
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 40);
        assert_eq!(b.top, 0, "clamped at the top");
        // the selection moving makes the view follow it again
        assert!(b.wheel([130.0, 180.0], -2.0));
        b.draw(&vui, &mut r, &map, 0, 2, 45);
        assert_eq!(b.top, 2);
        b.sel = 0;
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 50);
        assert_eq!(b.top, 0, "the selection moved: the view shows it again");

        // one click on a hovered row opens its action menu beside the row
        b.hover(Some(row(3)));
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 60);
        assert_eq!(b.sel, 3);
        assert_eq!(b.point(row(3)), vec![key::CROSS], "one click opens the selected row's actions");
        b.key(&map, 2, key::CROSS, true, 70);
        assert!(b.popup.visible, "the action menu opened");
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 80);
        let pos = b.popup.list.pos;
        assert_eq!(pos, crate::skin::menus::popup_pos(3, 5));
        assert!(r.texts.iter().any(|t| t == "Memorize"), "the action menu's rows are drawn: {:?}", r.texts);
        let popup_row = [pos[0] as f32 + 30.0, pos[1] as f32 + 6.0 + 26.0 + 10.0];
        b.hover(Some(popup_row));
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 90);
        assert_eq!(b.popup.list.sel, 1, "hovering the menu's second row highlights it");
        assert_eq!(b.point(popup_row), vec![key::CROSS]);
        b.key(&map, 2, key::CROSS, true, 100);
        assert_eq!(b.mode, 1, "the second action, Arrange, was chosen");
        assert_eq!(b.held_at, 3);

        // a level tab is a click away: the second tab asks for one step right
        b.popup.visible = false;
        b.mode = 0;
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 110);
        let tab = b.hits.middle_of(TAB + 1).expect("the second tab's hit box");
        assert_eq!(b.point(tab), vec![key::RIGHT]);
        crate::settings::testing::reset(false);
    }

    /// The modern PC ability page while memorizing: the middle card lists
    /// the chosen bar's ten slots, its page chips step the bars, a click
    /// picks a slot and a second click (or Enter) sends 0x0033; the wheel
    /// over the slot list steps the chosen slot without using it.
    #[test]
    fn the_pc_ability_page_chooses_a_slot_from_the_middle_card() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let mut vui = crate::pointer::testing::vui();
        vui.time = 1_000;
        let (mut b, map) = book(&[ability(1, 7, 1, false, -1)]);
        b.set_pc_slot_capacity(Some(40));
        b.open(&vui, &Dense::default(), 2, 0);
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 10);
        assert!(b.pc_skin);
        b.key(&map, 2, key::CROSS, true, 20);
        assert!(b.popup.visible);
        b.key(&map, 2, key::CROSS, true, 20);
        assert_eq!(b.mode, 2, "Memorize: choosing a slot");
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 30);
        assert_eq!(b.pc_slot_count, 40);
        // the bar page chips: the second bar is one step right
        let chip = crate::skin::book::page_rect(1, 4);
        let chip_at = [(chip[0] + chip[2]) / 2.0, (chip[1] + chip[3]) / 2.0];
        assert_eq!(b.point(chip_at), vec![key::RIGHT]);
        b.key(&map, 2, key::RIGHT, true, 40);
        assert_eq!(b.slot, 10, "Bar 2's first slot");
        let mut r = Dense::default();
        b.draw(&vui, &mut r, &map, 0, 2, 50);
        assert!(r.texts.iter().any(|t| t == "11"), "the second bar's slot numbers are drawn: {:?}", r.texts);
        // the wheel over the slot card steps the chosen slot
        assert!(b.wheel([330.0, 200.0], -1.0));
        assert_eq!(b.slot, 11, "the wheel moved the chosen slot, not the bar page");
        // a click picks the fifth slot; a second click (Cross) memorizes it
        let row = crate::skin::book::slot_row_rect(5);
        let at = [(row[0] + row[2]) / 2.0, (row[1] + row[3]) / 2.0];
        assert_eq!(b.point(at), vec![MOVED]);
        assert_eq!(b.slot, 15);
        assert_eq!(b.point(at), vec![key::CROSS]);
        assert_eq!(b.key(&map, 2, key::CROSS, true, 60), vec![Out::Send0033(7, 15)]);
        assert_eq!(b.mode, 0, "memorized: back to the list");
        crate::settings::testing::reset(false);
    }
}

// Stone UI (hook)
#[path = "stone/spellbook.rs"]
mod stone_ui;
#[allow(unused_imports)]
pub use stone_ui::*;

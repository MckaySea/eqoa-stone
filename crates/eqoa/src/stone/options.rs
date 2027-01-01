//! The Stone UI: what it adds to `options.rs`, kept out of the official file.

use super::*;

/// Every row there is a page for here, once: its page, its item, its label and
/// where it is (Quick Search's, `extras::palette`).
pub fn all_rows() -> Vec<(usize, i32, String, String)> {
    let mut out: Vec<(usize, i32, String, String)> = Vec::new();
    for c in (0..CATEGORIES.len()).filter(|&c| page_shown(c)) {
        let cat = category(c);
        let place = format!("{} \u{203a} {}", CATEGORIES[c].folder.join(" \u{203a} "), cat.name);
        for &item in cat.items {
            let label = label_of(item);
            if !label.is_empty() && !out.iter().any(|o| o.1 == item) {
                out.push((c, item, label.to_string(), place.clone()));
            }
        }
    }
    out
}

/// The modern skin's whole lit row `row` of a menu whose words are centred.
pub(super) fn lit_row(w: &Window, vui: &Vui, r: &mut dyn Raster, row: i32) -> bool {
    let y = w.row_center(vui, r, row)[1];
    r.skin(vi::ui::Skin::Row(true), [w.top_left()[0] + 30, y - 8], [w.size[0] - 60, 16], 1.0)
}

/// Look & Alerts' rows, the PC interface's own (`extras`). The Stone UI's rows are
/// numbered from 910, well past the official ones, which go up as they add to them.
pub(crate) const THEME: i32 = 918;

pub(crate) const ACCENT: i32 = 910;

pub(crate) const NOTICES: i32 = 911;

pub(crate) const LOW_HEALTH: i32 = 912;

pub(crate) const LOW_HEALTH_SOUND: i32 = 913;

pub(crate) const SPELL_CUES: i32 = 914;

pub(crate) const SMOOTH_BARS: i32 = 915;

pub(crate) const HUD_HANDLES: i32 = 916;

pub(crate) const POPUPS: i32 = 919;

/// The corpse's pop-up under the pointer (the PC interface's).
pub(crate) const LOOT_AT_MOUSE: i32 = 922;

/// Loot Notices: Pop-up Notices' for loot alone.
pub(crate) const LOOT_NOTICES: i32 = 923;

/// Hover Card Size (`skin::world::card_scale`).
pub(crate) const HOVER_CARD: i32 = 924;
pub(crate) const XP_TRACKER: i32 = 925;
/// Tell Alert (`chat::TellAlert`).
pub(crate) const TELL_ALERT: i32 = 926;

/// Pet Buttons (`extras::petbar`).
pub(crate) const PET_BUTTONS: i32 = 927;
/// Class Emblems (`settings::Emblems`).
pub(crate) const CLASS_EMBLEMS: i32 = 928;

/// Spell Icon Size (`settings::SpellIcons`).
pub(crate) const SPELL_ICONS: i32 = 929;

/// Target Box (`skin::world`): the gold brackets round the target.
pub(crate) const TARGET_BOX: i32 = 930;

/// Channel Tabs' item, the PC interface's (`chat::CHANNEL_TABS`).
pub(crate) const CHANNEL_TABS: i32 = 917;

pub(super) const CHAT_TABS_PC: [i32; crate::chat::KINDS + 2] = [CHANNEL_TABS, TELL_ALERT, CHAT_TAB_LFG, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, CHAT_TAB_RAID];

/// Heals and buffs on the player with an enemy targeted (`Play::self_cast`).
pub(crate) const SELF_CAST: i32 = 920;

/// A teammate picked with an enemy targeted is whom heals go to (`allyplay`).
pub(crate) const ALLY_TARGET: i32 = 921;

/// Loot & Inventory's: Loot at the Mouse the mouse's, and Loot Notices.
pub(super) const LOOT_INVENTORY: &[i32] = &{ const N: usize = LOOT_INVENTORY_PAD.len() + 2; with::<N>(LOOT_INVENTORY_PAD, INVENTORY_STYLE, &[LOOT_AT_MOUSE, LOOT_NOTICES]) };

/// ... and the official page's rows, which a controller has.
pub(super) const LOOT_INVENTORY_PAD: &[i32] = page_of("Loot & Inventory");

/// How a setting is changed there.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Tick(bool),
    /// one of several, a step either way, in its own colour where it has one
    Step(String, Option<[f32; 4]>),
    /// how far along, and what is said beside it
    Slide(f32, String),
    /// something done
    Press(String),
    /// one of several, and something done with it
    Pick(String, &'static str),
}

/// A setting as it is listed there.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub item: i32,
    pub label: String,
    pub control: Control,
    /// this server turns it off
    pub off: bool,
}

/// One of the left side's: the game's own pages, a folder of Extended's, and the two
/// with pages of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Game,
    Sound,
    Folder(&'static str),
    Controls,
    Macros,
}

/// The interface's own row (`choose_ui`), no page's item.
pub(super) const MODE_ITEM: i32 = -100;

/// The game's three pages' rows, and the interface's before them.
pub(super) const GAME_ITEMS: [i32; 4] = [MODE_ITEM, 8, 9, 7];

pub(super) const INTERFACE_ITEMS: [i32; 6] = [10, 0, 1, 6, 11, PROFANITY];

pub(super) const SOUND_ITEMS: [i32; 4] = [2, 3, 4, 5];

/// The left side's, with their names.
pub fn groups() -> Vec<(&'static str, Group)> {
    let mut out = vec![("Game", Group::Game), (SOUND_PAGE, Group::Sound)];
    out.extend(top_folders().into_iter().map(|f| (f, Group::Folder(f))));
    out.push((CONTROLS, Group::Controls));
    out.push((MACROS_PAGE, Group::Macros));
    out
}

/// What stands in red over a page's rows: the official texture packs' warning.
pub fn warning_over(lines: &[Line]) -> Option<&'static str> {
    lines.iter().any(|l| TEXTURES.contains(&l.item)).then_some(PACK_WARNING)
}

impl WndOptions {
    /// The pointer over the window (the PC interface's hover, `Play::window_hover`):
    /// what is under it lit and selected, so one click uses it; nothing pressed.
    pub fn hover(&mut self, p: [f32; 2]) {
        if self.message.visible || self.save_count != 0 || matches!(self.page, 4 | 5) || self.typing() {
            return;
        }
        // the menus' rows; a page's rows step their values, so a click there
        // still chooses the row first
        let Some(h) = self.hits.at(p).filter(|&h| (0..LABEL).contains(&h)) else { return };
        if self.page == -1 && matches!(h, MODE_PC_HIT | MODE_PAD_HIT) {
            return;
        }
        let k = h % HIT_ROWS;
        let sel = if self.page == 3 && self.search.open {
            &mut self.search.sel
        } else if self.page == 3 && self.grp.is_none() {
            &mut self.grp_sel
        } else if self.page == 3 && self.sub.is_some() {
            &mut self.sub_sel
        } else if self.page == 3 {
            &mut self.cat_sel
        } else {
            &mut self.sel
        };
        if *sel != k {
            *sel = k;
            self.window.reset_tick_pulse(self.now);
        }
    }

    /// The window opened on Extended's row `item` of page `c` (Quick Search's).
    pub fn open_at(&mut self, vui: &Vui, r: &dyn Raster, o: &GameOptions, c: usize, item: i32) {
        self.open(vui, r, o);
        self.sel = 3;
        self.select(vui, r, &mut Vec::new(), &mut Vec::new());
        if c < CATEGORIES.len() && page_shown(c) {
            self.go_to_row(vui, r, c, item);
        }
    }

    /// Everything as it was when the window opened.
    pub(super) fn put_back(&mut self, o: &mut GameOptions, ups: &mut Vec<OptionsUp>) {
        let s = self.saved;
        o.follow = s.follow;
        o.inverted = s.inverted;
        o.battle = s.battle;
        o.stereo = s.stereo;
        o.fx_volume = s.fx_volume;
        o.music_volume = s.music_volume;
        o.compact = s.compact;
        o.no_damage = s.no_damage;
        crate::settings::set_client(self.saved_client);
        crate::settings::drop_one_hand_changes();
        crate::settings::set_binds(self.saved_binds.clone());
        if self.spell_bar_scale_edited {
            crate::hudlayout::set_piece_scale_percent(crate::hudlayout::Piece::SpellBars, self.saved_spell_bar_scale);
            self.spell_bar_scale_edited = false;
        }
        ups.push(OptionsUp::Volume(0, o.fx_volume));
        ups.push(OptionsUp::Volume(1, o.music_volume));
    }

    /// `open` for the pop-up: what is to be put back kept, nothing drawn yet.
    pub fn begin_pop(&mut self, o: &GameOptions) {
        self.message.visible = false;
        self.settle_pop(o);
        (self.page, self.grp, self.sub, self.cat) = (-1, None, None, None);
        (self.armed, self.item, self.save_count) = (None, -1, 0);
        self.controls.reset();
        self.transfer.disarm();
        self.transfer.said = None;
    }

    /// What the settings are now is what they go back to.
    pub(super) fn settle_pop(&mut self, o: &GameOptions) {
        self.loaded(o);
    }

    /// Something was changed since the window opened, or was last saved.
    pub fn changed_pop(&self, o: &GameOptions) -> bool {
        let mut now = *o;
        self.take_held(&mut now);
        now != self.saved || crate::settings::client() != self.saved_client || crate::settings::binds() != self.saved_binds || self.spell_bar_scale_edited
    }

    /// Save Changes, done at once.
    pub fn save_pop(&mut self, o: &mut GameOptions, ups: &mut Vec<OptionsUp>) {
        self.take_held(o);
        crate::settings::save(o);
        self.settle_pop(o);
        ups.push(OptionsUp::Apply);
    }

    /// Everything as it was when the window opened, or was last saved.
    pub fn undo_pop(&mut self, o: &mut GameOptions, ups: &mut Vec<OptionsUp>) {
        self.put_back(o, ups);
        self.edit = [(o.no_faction == 0) as u8, (o.no_loot == 0) as u8, o.auto_attack, o.vibration];
        self.armed = None;
    }

    pub(super) fn line_of(&self, vui: &Vui, o: &GameOptions, item: i32) -> Line {
        let word = |id: i32| vui.words.get(id, vui.language).trim_end_matches('\0').to_string();
        let step = |s: String| Control::Step(s, None);
        let percent = |v: F<Ee>| Control::Slide(v.0, format!("{}%", (v.0 * 100.0).round()));
        let off = item >= 0 && crate::settings::qol::item_off(item, TARGET_LEVEL);
        let (label, control) = match item {
            MODE_ITEM => ("Interface".to_string(), step(if crate::settings::pc_mode() { "PC" } else { "Controller" }.into())),
            8 => (word(738), Control::Tick(self.edit[0] != 0)),
            9 => (word(739), Control::Tick(self.edit[1] != 0)),
            7 => (word(759), Control::Tick(o.no_damage == 0)),
            10 => (word(1792), Control::Tick(self.edit[2] != 0)),
            0 => (word(747), step(word(if o.follow != 0 { 68 } else { 805 }))),
            1 => (word(752), step(word(if o.inverted != 0 { 779 } else { 784 }))),
            6 => (word(794), step(word(if o.compact != 0 { 755 } else { 802 }))),
            11 => (word(1604), Control::Tick(self.edit[3] != 0)),
            PROFANITY => (PROFANITY_LABEL.to_string(), step(crate::settings::profanity_filter().label().to_string())),
            2 => (word(751), step(word([517, 795, 796, 797, 798, 799, 1576, 1577, 1578, 1630].get(o.battle as usize).copied().unwrap_or(517)))),
            3 => (word(772), percent(o.fx_volume)),
            4 => (word(782), percent(o.music_volume)),
            5 => (word(801), step(word(if o.stereo != 0 { 804 } else { 781 }))),
            item => {
                let label = if item == 22 && crate::settings::pc_mode() { "Spell Bar Rows" } else { label_of(item) }.to_string();
                (label, self.control_of(vui, item))
            }
        };
        Line { item, label, control, off }
    }

    pub(super) fn control_of(&self, vui: &Vui, item: i32) -> Control {
        if let Some((t, n)) = slider_at(item) {
            return Control::Slide(t, n.map_or_else(|| format!("{}%", (t * 100.0).round()), |n| format!("{n}{}", slider_unit(item))));
        }
        let armed = |s: &str| Control::Press(if self.armed == Some(item) { "Press Again".into() } else { s.to_string() });
        if let Some(row) = transfer_row(item) {
            let v = self.transfer.value(row);
            return match item {
                TRANSFER_LOAD => Control::Pick(v, "Load"),
                TRANSFER_SAVE => Control::Pick(v, "Save"),
                _ => Control::Press(v),
            };
        }
        let text = value_text(vui, item).map_or_else(String::new, |t| String::from_utf16_lossy(&t).trim_end_matches('\0').to_string());
        match item {
            // Off, On or Ultra: an On that is not the last of them
            ADVANCED_WEATHER => return Control::Step(text, None),
            HUD_PROFILE => return Control::Pick(text, "Load"),
            HUD_SAVE => return Control::Pick(text, "Save"),
            PACK_REBUILD | 72 | 77 | RESET_TOUCH | 55 | pc_cursor::SYSTEM..=pc_cursor::ARROW => return armed(&text),
            i if preset_of_row(i).is_some() => return armed(&text),
            _ => {}
        }
        let word = |id: i32| vui.words.get(id, vui.language).trim_end_matches('\0').to_string();
        if text == word(551) {
            Control::Tick(true)
        } else if text == word(552) && self.two_ways(vui, item) {
            Control::Tick(false)
        } else {
            Control::Step(text, value_paint(item))
        }
    }

    /// An "Off" that has only an "On" beside it; one of several has other names.
    pub(super) fn two_ways(&self, _: &Vui, item: i32) -> bool {
        !matches!(item, crate::onehand::LAYOUT | VR_HAND | 16 | NPC_DEBUFFS | TEXTURE_FILTERING | GLOW | TRACED_LIGHT | PACK_COMPRESS | CHAT_FADE_DELAY | CHAT_WAKE_ON_MESSAGE | COMPARE_GEAR | ITEM_QUICKBARS | SPELL_BAR_LAYOUT | UTILITY_LAYOUT | COMBAT_TEXT | MOUSEOVER_CAST) && !crate::accessibility::Vision::item(item) && value_paint(item).is_none()
    }

    /// What group `g` lists: its pages under their names.
    pub fn sections(&self, vui: &Vui, o: &GameOptions, g: Group) -> Vec<(String, Vec<Line>)> {
        let lines = |items: &[i32]| -> Vec<Line> { items.iter().map(|&i| self.line_of(vui, o, i)).filter(|l| !l.label.is_empty()).collect() };
        match g {
            Group::Game => vec![("Game".into(), lines(&GAME_ITEMS)), ("Interface".into(), lines(&INTERFACE_ITEMS))],
            Group::Sound => vec![(SOUND_PAGE.into(), lines(&SOUND_ITEMS)), ("Output".into(), lines(SOUND_ROWS))],
            Group::Folder(f) => (0..CATEGORIES.len())
                .filter(|&i| page_shown(i) && CATEGORIES[i].folder[0] == f)
                .map(|i| {
                    let name = match CATEGORIES[i].folder {
                        [_, inner, ..] => format!("{inner} \u{203a} {}", CATEGORIES[i].name),
                        _ => CATEGORIES[i].name.to_string(),
                    };
                    (name, lines(category(i).items))
                })
                .collect(),
            Group::Controls | Group::Macros => Vec::new(),
        }
    }

    /// Every setting whose words hold those of `query`, under where it is.
    pub fn found(&self, vui: &Vui, o: &GameOptions, query: &str) -> Vec<(String, Vec<Line>)> {
        let mut out: Vec<(String, Vec<Line>)> = Vec::new();
        for g in [Group::Game, Group::Sound] {
            for (name, lines) in self.sections(vui, o, g) {
                let lines: Vec<Line> = lines.into_iter().filter(|l| crate::extras::field::keeps(query, &format!("{} {name}", l.label))).collect();
                if !lines.is_empty() {
                    out.push((name, lines));
                }
            }
        }
        for (c, item) in search_rows(query) {
            let name = format!("{} \u{203a} {}", CATEGORIES[c].folder.join(" \u{203a} "), CATEGORIES[c].name);
            let line = self.line_of(vui, o, item);
            match out.iter_mut().find(|s| s.0 == name) {
                Some(s) => s.1.push(line),
                None => out.push((name, vec![line])),
            }
        }
        out
    }

    /// The group a row of page `c` (`all_rows`) is in.
    pub fn group_of(c: usize) -> Option<Group> {
        CATEGORIES.get(c).map(|c| Group::Folder(c.folder[0]))
    }

    /// The page and the row `item` is on made the ones chosen, as the full page's
    /// keys would have them.
    pub(super) fn choose_pop(&mut self, item: i32) -> Option<usize> {
        self.search.open = false;
        if self.armed.is_some_and(|a| a != item) {
            self.armed = None;
        }
        if item != TRANSFER_LOAD {
            self.transfer.disarm();
        }
        self.item = item;
        self.page = match item {
            MODE_ITEM => -1,
            7..=9 => 0,
            10 | 0 | 1 | 6 | 11 | PROFANITY => 1,
            2..=5 => 2,
            i if SOUND_ROWS.contains(&i) => 2,
            _ => 3,
        };
        (self.grp, self.sub, self.cat) = (None, None, None);
        if self.page == -1 {
            self.sel = MODE_ROW;
        }
        if self.page != 3 {
            return None;
        }
        let c = (0..CATEGORIES.len()).find(|&c| page_shown(c) && category(c).items.contains(&item))?;
        self.grp = top_folders().iter().position(|&f| f == CATEGORIES[c].folder[0]);
        self.cat = Some(c);
        self.row = category(c).items.iter().position(|&i| i == item)? as i32;
        Some(c)
    }

    /// `item` a step on or back.
    pub fn step_pop(&mut self, o: &mut GameOptions, item: i32, d: i32, cues: &mut Vec<i32>, ups: &mut Vec<OptionsUp>) {
        self.choose_pop(item);
        self.change(o, d, cues, ups);
    }

    /// What is asked before `item` is turned on, for one that is a risk to turn on: the
    /// question, and its yes.
    pub fn warned(item: i32) -> Option<(String, &'static str)> {
        let c = crate::settings::client();
        match item {
            VR_HEADSET if !c.vr_headset => Some((format!("VR is an early alpha. {VR_WARNING}"), "Turn It On")),
            VR_LOCK if !c.vr_lock => Some(("View Lock holds the picture to your head: moving it moves nothing, which can make you feel sick. Turn it off at once if it does.".to_string(), "Turn It On")),
            _ => None,
        }
    }

    /// `item` turned on, its warning taken.
    pub fn accept_pop(&mut self, o: &mut GameOptions, item: i32, cues: &mut Vec<i32>, ups: &mut Vec<OptionsUp>) {
        // (the full page's own way: once for the warning, once for yes)
        while Self::warned(item).is_some() {
            self.step_pop(o, item, 1, cues, ups);
        }
    }

    /// `item` done, as ✕ does it.
    pub fn press_pop(&mut self, vui: &Vui, r: &dyn Raster, o: &mut GameOptions, item: i32, cues: &mut Vec<i32>, ups: &mut Vec<OptionsUp>) {
        if self.choose_pop(item).is_none() {
            return self.change(o, 1, cues, ups);
        }
        self.select(vui, r, cues, ups);
    }

    /// `item`'s slider at `t` of its length, as near as its steps go.
    pub fn slide_pop(&mut self, vui: &Vui, o: &mut GameOptions, item: i32, t: f32, cues: &mut Vec<i32>, ups: &mut Vec<OptionsUp>) {
        self.choose_pop(item);
        let at = |w: &Self, o: &GameOptions| match w.line_of(vui, o, item).control {
            Control::Slide(t, _) => t,
            _ => t,
        };
        let (mut now, mut moved) = (at(self, o), false);
        for _ in 0..1000 {
            let d = if t > now { 1 } else { -1 };
            let mut heard = Vec::new();
            self.change(o, d, &mut heard, ups);
            let next = at(self, o);
            if next == now {
                break;
            }
            if (next - t).abs() >= (now - t).abs() {
                // past it: the step before was nearer
                self.change(o, -d, &mut heard, ups);
                break;
            }
            (now, moved) = (next, true);
        }
        if moved {
            cues.push(11);
        }
    }

    /// What is said of `item`: what its page says while it is chosen.
    pub fn note_pop(&mut self, item: i32) -> Option<String> {
        if item == 32 {
            return Some(output_note());
        }
        let was = (self.item, self.page, self.grp, self.sub, self.cat, self.row, self.armed);
        let c = (0..CATEGORIES.len()).find(|&c| page_shown(c) && category(c).items.contains(&item))?;
        self.item = item;
        let s = self.page_note(c);
        (self.item, self.page, self.grp, self.sub, self.cat, self.row, self.armed) = was;
        s
    }

    /// The battle track heard while it is chosen (`draw`'s preview): `on` while the
    /// player is choosing.
    pub fn preview_pop(&mut self, o: &GameOptions, on: bool, ups: &mut Vec<OptionsUp>) {
        let want = on.then_some(if o.battle < 9 { o.battle as i32 } else { 0 });
        if want != self.preview {
            ups.push(match want {
                Some(t) => OptionsUp::Preview(t),
                None => OptionsUp::PreviewEnd,
            });
            self.preview = want;
        }
    }

    /// The Controls page's model, its keys taken while it is the one shown.
    pub fn controls_pop(&mut self, shown: bool) -> &mut ControlsPage {
        if shown {
            self.page = 4;
        } else if self.page == 4 {
            self.page = -1;
            self.controls.capture = None;
        }
        &mut self.controls
    }

    /// The control whose key (0) or button (1) is waited for.
    pub fn waiting_pop(&self) -> Option<(usize, i32)> {
        (self.page == 4 && self.controls.capture.is_some()).then_some((self.controls.row.max(0) as usize, self.controls.col))
    }

    /// The Macros page as a page of its own, what the pop-up would put back kept.
    pub fn open_macros(&mut self, vui: &Vui, r: &dyn Raster, o: &GameOptions) {
        let was = (self.saved, self.saved_client, self.saved_binds.clone(), self.saved_spell_bar_scale, self.spell_bar_scale_edited, self.edit);
        self.open(vui, r, o);
        (self.saved, self.saved_client, self.saved_binds, self.saved_spell_bar_scale, self.spell_bar_scale_edited, self.edit) = was;
        self.sel = 5;
        self.select(vui, r, &mut Vec::new(), &mut Vec::new());
    }

    /// Its keys were let go of: back at the window's menu.
    pub fn at_menu(&self) -> bool {
        self.page == -1
    }
}

// ---- the Stone UI's rows on the official pages -----------------------------------
//
// A new setting: its number above, its name in `STONE_ITEMS`, its step and its value
// below, and the page it is on. (Its field is `stone/settings.rs`'.)

/// Its rows' names, beside the official ones (`EXTENDED_ITEMS`).
const STONE_ITEMS: &[(i32, &str)] = &[
    (THEME, "Theme"),
    (ACCENT, "Accent Color"),
    (NOTICES, "Pop-up Notices"),
    (LOOT_NOTICES, "Loot Notices"),
    (LOW_HEALTH, "Low Health Warning"),
    (LOW_HEALTH_SOUND, "Low Health Sound"),
    (SPELL_CUES, "Spell Slot Cues"),
    (SMOOTH_BARS, "Smooth Health Bars"),
    (HOVER_CARD, "Hover Card Size"),
    (XP_TRACKER, "XP Tracker"),
    (TELL_ALERT, "Tell Alert"),
    (HUD_HANDLES, "Drag to Move & Resize"),
    (POPUPS, "Pop-up Windows"),
    (LOOT_AT_MOUSE, "Loot at the Mouse"),
    (CHANNEL_TABS, "Channel Tabs"),
    (ALLY_TARGET, "Ally Target"),
    (SELF_CAST, "Self Cast"),
    (PET_BUTTONS, "Pet Buttons"),
    (SPELL_ICONS, "Spell Icon Size"),
    (CLASS_EMBLEMS, "Class Emblems"),
    (TARGET_BOX, "Target Box"),
];

/// The PC interface's look and its warnings (`extras`): a page of its own, after
/// Size & Sharpness.
const LOOK: Category = Category { name: "Look & Alerts", items: &[THEME, ACCENT, NOTICES, LOW_HEALTH, LOW_HEALTH_SOUND, SPELL_CUES, SMOOTH_BARS, HUD_HANDLES, POPUPS], note: Note::None, folder: F_HUD };

/// Size & Sharpness' rows with the hover card's and the spell pictures'.
const SIZES: &[i32] = &{ const N: usize = page_of("Size & Sharpness").len() + 2; with::<N>(page_of("Size & Sharpness"), 40, &[HOVER_CARD, SPELL_ICONS]) };

/// Status Windows' rows with the experience tracker's.
const STATUS: &[i32] = &{ const N: usize = page_of("Status Windows").len() + 1; with::<N>(page_of("Status Windows"), FACTION_TRACK, &[XP_TRACKER]) };

/// Group & Raid's rows with the pet's buttons' after its buffs', and the emblems'.
const GROUP: &[i32] = &{ const N: usize = page_of("Group & Raid").len() + 2; with::<N>(page_of("Group & Raid"), 49, &[PET_BUTTONS, CLASS_EMBLEMS]) };

/// Target's rows, the box round it first.
const TARGET: &[i32] = &{ const N: usize = page_of("Target").len() + 1; with::<N>(page_of("Target"), TARGET_OF_TARGET, &[TARGET_BOX]) };

/// Casting & Targeting's rows with its two.
const AUTO_CAST_STONE: &[i32] = &{ const N: usize = AUTO_CAST_PAGE.len() + 2; with::<N>(AUTO_CAST_PAGE, MOUSEOVER_CAST, &[ALLY_TARGET, SELF_CAST]) };

pub(super) const EXTENDED_ITEMS: &[(i32, &str)] = &{
    const N: usize = THEIR_ITEMS.len() + STONE_ITEMS.len();
    let mut out = [(0, ""); N];
    let mut i = 0;
    while i < N {
        out[i] = if i < THEIR_ITEMS.len() { THEIR_ITEMS[i] } else { STONE_ITEMS[i - THEIR_ITEMS.len()] };
        i += 1;
    }
    out
};

/// The official pages with its rows on them and its own page among them.
pub(super) const STONE_CATEGORIES: [Category; ALL_CATEGORIES.len() + 1] = {
    let mut out = [LOOK; ALL_CATEGORIES.len() + 1];
    let (mut i, mut j) = (0, 0);
    while i < ALL_CATEGORIES.len() {
        let mut c = ALL_CATEGORIES[i];
        if same(c.name, "Loot & Inventory") {
            c.items = LOOT_INVENTORY;
        } else if same(c.name, "Size & Sharpness") {
            c.items = SIZES;
        } else if same(c.name, "Status Windows") {
            c.items = STATUS;
        } else if same(c.name, "Group & Raid") {
            c.items = GROUP;
        } else if same(c.name, "Target") {
            c.items = TARGET;
        } else if same(c.name, "Casting & Targeting") {
            c.items = AUTO_CAST_STONE;
        } else if same(c.name, "Chat Tabs") {
            c.items = &CHAT_TABS_PC;
        }
        out[j] = c;
        j += 1;
        if same(c.name, "Size & Sharpness") {
            // (its own is what every place starts as)
            j += 1;
        }
        i += 1;
    }
    out
};

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The official page's rows.
const fn page_of(name: &str) -> &'static [i32] {
    let mut i = 0;
    while i < ALL_CATEGORIES.len() {
        if same(ALL_CATEGORIES[i].name, name) {
            return ALL_CATEGORIES[i].items;
        }
        i += 1;
    }
    panic!("the official client has no such page now")
}

/// `theirs` with `own` put in before `before`, or at the end where that is gone.
const fn with<const N: usize>(theirs: &[i32], before: i32, own: &[i32]) -> [i32; N] {
    let mut out = [0; N];
    let (mut i, mut j, mut put) = (0, 0, false);
    while i <= theirs.len() {
        if !put && (i == theirs.len() || theirs[i] == before) {
            let mut k = 0;
            while k < own.len() {
                out[j] = own[k];
                j += 1;
                k += 1;
            }
            put = true;
        }
        if i < theirs.len() {
            out[j] = theirs[i];
            j += 1;
        }
        i += 1;
    }
    out
}

/// A page's rows on this interface where they are not the official ones.
pub(super) fn stone_page(name: &str, pc: bool) -> Option<&'static [i32]> {
    Some(match name {
        "Look & Alerts" if !pc => &[],
        "Loot & Inventory" if !pc => LOOT_INVENTORY_PAD,
        "Size & Sharpness" if !pc => page_of("Size & Sharpness"),
        "Group & Raid" if !pc => page_of("Group & Raid"),
        "Target" if !pc => page_of("Target"),
        "Chat Tabs" if !pc => page_of("Chat Tabs"),
        _ if pc && !cfg!(test) => return shown_page(name),
        _ => return None,
    })
}

/// The official rows the PC interface shows (`stone/official-rows.txt`, their numbers).
/// A row the official client adds is not in the list, so it is left out here until its
/// number is put there; a controller has them all.
fn official_row_shown(item: i32) -> bool {
    static ROWS: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();
    let rows = ROWS.get_or_init(|| include_str!("../../../../stone/official-rows.txt").lines().filter_map(|l| l.split_whitespace().next()?.parse().ok()).collect());
    rows.contains(&item) || !THEIR_ITEMS.iter().any(|r| r.0 == item)
}

/// Page `name`'s rows on the PC interface less the official ones left out, where it has
/// any of those.
fn shown_page(name: &str) -> Option<&'static [i32]> {
    static PAGES: std::sync::OnceLock<Vec<(&'static str, Vec<i32>)>> = std::sync::OnceLock::new();
    let pages = PAGES.get_or_init(|| {
        let all = |n: &str| match n {
            "Action Bars" => ACTION_BARS_PC,
            "Chat Window" => CHAT_WINDOW_PC,
            _ => CATEGORIES.iter().find(|c| c.name == n).map_or(&[][..], |c| c.items),
        };
        CATEGORIES.iter().filter(|c| all(c.name).iter().any(|&i| !official_row_shown(i))).map(|c| (c.name, all(c.name).iter().copied().filter(|&i| official_row_shown(i)).collect())).collect()
    });
    pages.iter().find(|p| p.0 == name).map(|p| &p.1[..])
}

/// Row `item` stepped by `d`, if it is one of its own: each is seen from the next frame.
pub(super) fn stone_step(item: i32, d: i32, c: &mut crate::settings::ClientOptions) -> bool {
    match item {
        CHAT_TAB_LFG if lfg_opens(c) => {
            let t = &mut c.chat_tabs[crate::chat::Kind::Lfg.index()];
            *t = if *t == crate::chat::LFG_CLOSED { crate::chat::LFG_TAB } else { crate::chat::LFG_CLOSED };
        }
        THEME => c.theme = c.theme.other(),
        ACCENT => c.accent = c.accent.step(d),
        NOTICES => c.notices = !c.notices,
        LOOT_NOTICES => c.loot_notices = !c.loot_notices,
        LOW_HEALTH => c.low_health = crate::extras::vitals::step(c.low_health, d),
        LOW_HEALTH_SOUND => c.low_health_sound = !c.low_health_sound,
        SPELL_CUES => c.spell_cues = !c.spell_cues,
        SMOOTH_BARS => c.smooth_bars = !c.smooth_bars,
        XP_TRACKER => c.xp_tracker = !c.xp_tracker,
        TELL_ALERT => c.tell_alert = c.tell_alert.step(d),
        HOVER_CARD => {
            let [least, most] = crate::settings::HOVER_CARD.map(i32::from);
            c.hover_card = (c.hover_card as i32 + 5 * d.signum()).clamp(least, most) as u8;
        }
        HUD_HANDLES => c.hud_handles = !c.hud_handles,
        POPUPS => c.popups = !c.popups,
        LOOT_AT_MOUSE => c.loot_at_mouse = !c.loot_at_mouse,
        CHANNEL_TABS => c.chat_channels = !c.chat_channels,
        ALLY_TARGET => c.ally_target = !c.ally_target,
        SELF_CAST => c.self_cast = !c.self_cast,
        PET_BUTTONS => c.pet_buttons = !c.pet_buttons,
        SPELL_ICONS => c.spell_icons = c.spell_icons.step(d),
        CLASS_EMBLEMS => c.emblems = c.emblems.step(d),
        TARGET_BOX => c.target_box = !c.target_box,
        _ => return false,
    }
    true
}

/// Row `item`'s slider, percent of a size, if it is one of its own.
pub(super) fn stone_slider(item: i32) -> Option<(f32, Option<u16>)> {
    let [least, most] = crate::settings::HOVER_CARD.map(f32::from);
    let v = crate::settings::client().hover_card;
    (item == HOVER_CARD).then(|| ((v as f32 - least) / (most - least), Some(v as u16)))
}

/// With Channel Tabs on LFG has its own tab, and its row opens or closes it.
fn lfg_opens(c: &crate::settings::ClientOptions) -> bool {
    c.pc_mode && c.chat_channels
}

/// What row `item` says it is at, if it is one of its own.
pub(super) fn stone_value(vui: &Vui, item: i32) -> Option<Vec<u16>> {
    let c = crate::settings::client();
    let on_off = |on: bool| wide(vui.words.get(if on { 551 } else { 552 }, vui.language));
    Some(match item {
        CHAT_TAB_LFG if lfg_opens(&c) => wide(if crate::settings::lfg_open() { "Open" } else { "Closed" }),
        THEME => wide(c.theme.name()),
        ACCENT => wide(c.accent.name()),
        NOTICES => on_off(c.notices),
        LOOT_NOTICES => on_off(c.loot_notices),
        LOW_HEALTH => wide(&crate::extras::vitals::name(c.low_health)),
        LOW_HEALTH_SOUND => on_off(c.low_health_sound),
        SPELL_CUES => on_off(c.spell_cues),
        SMOOTH_BARS => on_off(c.smooth_bars),
        XP_TRACKER => on_off(c.xp_tracker),
        TELL_ALERT => wide(c.tell_alert.name()),
        HUD_HANDLES => on_off(c.hud_handles),
        POPUPS => on_off(c.popups),
        LOOT_AT_MOUSE => on_off(c.loot_at_mouse),
        CHANNEL_TABS => on_off(c.chat_channels),
        ALLY_TARGET => on_off(c.ally_target),
        SELF_CAST => on_off(c.self_cast),
        PET_BUTTONS => on_off(c.pet_buttons),
        SPELL_ICONS => wide(c.spell_icons.name()),
        CLASS_EMBLEMS => wide(c.emblems.name()),
        TARGET_BOX => on_off(c.target_box),
        _ => return None,
    })
}

/// What is said of row `item` while it is chosen, if it is one of its own.
pub(super) fn stone_note(item: i32) -> Option<String> {
    (item == HOVER_CARD).then(|| "100% fits your screen".to_string())
}

/// What the Chat Tabs page says under its rows in the PC interface.
pub(super) fn stone_chat_note(item: i32) -> Option<String> {
    if item == CHANNEL_TABS {
        return Some("A tab for each channel: Say, Party, Guild...".to_string());
    }
    if item == CHAT_TAB_LFG && lfg_opens(&crate::settings::client()) {
        return Some("Everyone hears it. Closed takes its tab away".to_string());
    }
    if item == TELL_ALERT {
        return Some("For a tell in a tab you are not on".to_string());
    }
    (crate::settings::pc_mode() && crate::settings::client().chat_channels).then(|| "Used with Channel Tabs off".to_string())
}

#[cfg(test)]
mod pop_tests {
    use super::*;
    use crate::pointer::testing::vui;

    /// What the official client's rows are now, for `stone/official-rows.txt`: a new one
    /// is written in target/official-rows-new.txt and left out until it is listed.
    #[test]
    fn a_new_official_row_is_left_out() {
        let new: String = THEIR_ITEMS.iter().filter(|r| !official_row_shown(r.0)).map(|(i, n)| format!("{i} {n}\n")).collect();
        let _ = std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/official-rows-new.txt"), &new);
        assert!(!official_row_shown(STAT_MAXES), "Stat Maximums is left out");
        assert!(STONE_ITEMS.iter().all(|r| official_row_shown(r.0)), "its own are all there");
        let page = shown_page("Status Windows").expect("a page less a row");
        assert!(page.contains(&STAT_WINDOW) && !page.contains(&STAT_MAXES));
    }

    /// Robe Length is a row of the standard window's page and of the PC interface's, under
    /// one name.
    #[test]
    fn robe_length_is_in_both_menus() {
        assert!(page_of("Characters").contains(&ROBE_LENGTH) && THEIR_ITEMS.contains(&(ROBE_LENGTH, "Robe Length")));
        assert!(CATEGORIES.iter().any(|c| c.name == "Characters" && c.items.contains(&ROBE_LENGTH)) && official_row_shown(ROBE_LENGTH));
        assert!(shown_page("Characters").is_none_or(|p| p.contains(&ROBE_LENGTH)));
    }

    /// The Original look is put on as the others are, Item Art is one of three; and of VR,
    /// which goes out of the Stone UI, no page and no row is left.
    #[test]
    fn original_and_item_art_are_there_and_vr_is_not() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let (vui, mut o, mut w) = (vui(), GameOptions::default(), WndOptions::default());
        w.begin_pop(&o);
        let all: Vec<Line> = groups().iter().flat_map(|g| w.sections(&vui, &o, g.1)).flat_map(|s| s.1).collect();
        let line = |i: i32| all.iter().find(|l| l.item == i).unwrap_or_else(|| panic!("{i} is not there")).control.clone();
        assert_eq!(line(PRESET_ORIGINAL), line(PRESET_ULTRA));
        assert_eq!(line(ITEM_ART), Control::Step("Match World".into(), None));
        let (mut cues, mut ups) = (Vec::new(), Vec::new());
        w.step_pop(&mut o, ITEM_ART, 1, &mut cues, &mut ups);
        assert_eq!(w.line_of(&vui, &o, ITEM_ART).control, Control::Step("Frontiers".into(), None));
        let vr = [VR_HEADSET, SNAP_TURN, VR_HAND, VR_FILL, VR_LOCK, VR_VOICE, VR_RING, VR_TURN];
        assert!(cfg!(feature = "vr") || !all.iter().any(|l| vr.contains(&l.item)));
        assert!(cfg!(feature = "vr") || (0..CATEGORIES.len()).filter(|&c| page_shown(c)).all(|c| !CATEGORIES[c].name.starts_with("VR")));
        crate::settings::testing::reset(false);
    }

    /// Advanced Weather is one of three, its On no tick; the Group Finder's button is one.
    /// The texture packs' page alone has a warning over it.
    #[test]
    fn the_newer_official_rows_read_right() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let (vui, mut o, mut w) = (vui(), GameOptions::default(), WndOptions::default());
        w.begin_pop(&o);
        let (mut cues, mut ups) = (Vec::new(), Vec::new());
        let mut read = Vec::new();
        for _ in 0..3 {
            read.push(w.line_of(&vui, &o, ADVANCED_WEATHER).control);
            w.step_pop(&mut o, ADVANCED_WEATHER, 1, &mut cues, &mut ups);
        }
        assert_eq!(read, ["Off", "On", "Ultra"].map(|s| Control::Step(s.into(), None)));
        assert!(crate::settings::client().finder_button && matches!(w.line_of(&vui, &o, FINDER_BUTTON).control, Control::Tick(_)));
        w.step_pop(&mut o, FINDER_BUTTON, 1, &mut cues, &mut ups);
        assert!(!crate::settings::client().finder_button);
        w.undo_pop(&mut o, &mut ups);
        let warned: Vec<String> = groups().iter().flat_map(|g| w.sections(&vui, &o, g.1)).filter(|s| warning_over(&s.1).is_some()).map(|s| s.0).collect();
        assert!(warned.len() == 1 && warned[0].contains("Texture Packs"), "{warned:?}");
        crate::settings::testing::reset(false);
    }

    /// Hover Card Size slides from 50 to 200 by fives, stops at its ends, and is put back
    /// with the rest.
    #[test]
    fn the_hover_cards_size_slides() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let (vui, mut o, mut w) = (vui(), GameOptions::default(), WndOptions::default());
        w.begin_pop(&o);
        let now = || crate::settings::client().hover_card;
        let (mut cues, mut ups) = (Vec::new(), Vec::new());
        assert!(matches!(w.line_of(&vui, &o, HOVER_CARD).control, Control::Slide(_, s) if s == "100%"));
        w.step_pop(&mut o, HOVER_CARD, -1, &mut cues, &mut ups);
        assert_eq!(now(), 95);
        w.slide_pop(&vui, &mut o, HOVER_CARD, 1.0, &mut cues, &mut ups);
        assert_eq!(now(), 200);
        w.step_pop(&mut o, HOVER_CARD, 1, &mut cues, &mut ups);
        assert_eq!(now(), 200);
        w.slide_pop(&vui, &mut o, HOVER_CARD, 0.0, &mut cues, &mut ups);
        assert_eq!((now(), w.note_pop(HOVER_CARD).as_deref()), (50, Some("100% fits your screen")));
        w.undo_pop(&mut o, &mut ups);
        assert_eq!(now(), 100);
        crate::settings::testing::reset(false);
    }

    /// Every setting of the full window is in the pop-up once, under a name, and in no
    /// other group.
    #[test]
    fn the_pop_up_leaves_no_setting_out() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let (vui, o, mut w) = (vui(), GameOptions::default(), WndOptions::default());
        w.begin_pop(&o);
        let mut seen: Vec<i32> = Vec::new();
        for (_, g) in groups() {
            for (name, lines) in w.sections(&vui, &o, g) {
                assert!(!name.is_empty());
                for l in lines {
                    assert!(!seen.contains(&l.item), "{} twice", l.label);
                    seen.push(l.item);
                }
            }
        }
        for (_, item, label, _) in all_rows() {
            assert!(seen.contains(&item), "{label} is in it");
        }
        for item in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, PROFANITY].into_iter().chain(SOUND_ROWS.iter().copied()) {
            assert!(seen.contains(&item), "the game's {item}");
        }
        crate::settings::testing::reset(false);
    }

    /// Changed, put back and saved as the full window does; a slider goes where it is
    /// put.
    #[test]
    fn it_changes_puts_back_and_saves() {
        crate::settings::testing::reset(false);
        crate::settings::set_ui_mode(true).unwrap();
        let (vui, mut o, mut w) = (vui(), GameOptions::default(), WndOptions::default());
        let (mut cues, mut ups) = (Vec::new(), Vec::new());
        w.begin_pop(&o);
        assert!(!w.changed_pop(&o));
        let shake = crate::settings::client().screen_shake;
        w.step_pop(&mut o, 18, 1, &mut cues, &mut ups);
        w.step_pop(&mut o, 8, 1, &mut cues, &mut ups);
        w.step_pop(&mut o, 0, 1, &mut cues, &mut ups);
        assert_eq!((crate::settings::client().screen_shake, o.follow, w.edit[0]), (!shake, 1, 0));
        assert!(w.changed_pop(&o));
        w.undo_pop(&mut o, &mut ups);
        assert_eq!((crate::settings::client().screen_shake, o.follow, w.edit[0]), (shake, 0, 1));
        assert!(!w.changed_pop(&o));
        w.slide_pop(&vui, &mut o, 13, 1.0, &mut cues, &mut ups);
        assert_eq!(slider_at(13).unwrap().0, 1.0);
        w.slide_pop(&vui, &mut o, 13, 0.0, &mut cues, &mut ups);
        assert_eq!(slider_at(13).unwrap().0, 0.0);
        w.slide_pop(&vui, &mut o, 13, 0.52, &mut cues, &mut ups);
        assert!((slider_at(13).unwrap().0 - 0.52).abs() < 0.12);
        w.step_pop(&mut o, 9, 1, &mut cues, &mut ups);
        w.save_pop(&mut o, &mut ups);
        assert!(!w.changed_pop(&o) && o.no_loot == 1 && ups.contains(&OptionsUp::Apply));
        crate::settings::testing::reset(false);
    }
}

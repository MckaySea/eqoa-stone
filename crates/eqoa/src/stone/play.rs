//! The Stone UI: what it adds to `play.rs`, kept out of the official file.

use super::*;

/// Left out of the PC interface: the official client's mail icon on the HUD. (Its own
/// tests have it.)
pub(super) fn official_mail_icon() -> bool {
    cfg!(test) || !crate::settings::pc_mode()
}

/// The windows a key opens straight from play and closes again (`open_window`):
/// the letter, with Ctrl in the PC interface; the window's name; and the start
/// menu's message for it (0: the inventory's own, the item menu).
pub const SHORTCUTS: [(char, &str, u32); 13] = [
    ('B', "Inventory", 0x0200_0000),
    ('I', "Abilities", 0x0801_0000),
    ('J', "Quests", 0x0B0A_0000),
    ('O', "Buddy List", 0x0B05_0000),
    ('G', "Guild", 0x0B05_1001),
    ('L', "Who", 0x0B03_0004),
    ('K', "Group Search", 0x0209_0000),
    ('C', "Character", CHARACTER),
    ('P', "Auction House", 0xA801_0000),
    (MASTERY, "Class Mastery", 0x0208_0000),
    (FACTIONS, "Factions", 0xAA00_0001),
    (EXPERIENCE, "Experience", 0xAA00_0002),
    (CRAFTING, "Crafting", 0xAA00_0F02),
];

/// The four of `SHORTCUTS` with no letter to go with Ctrl: what stands for theirs.
pub const MASTERY: char = '\u{1}';

pub const FACTIONS: char = '\u{2}';

pub const EXPERIENCE: char = '\u{3}';

pub const CRAFTING: char = '\u{4}';

pub use bartip::Rest;

/// The guild list's mode (`guildfinderplay`), for its pop-up.
pub const GUILD_LIST: i32 = guildfinderplay::MODE;

/// The Group Finder's (`groupfinderplay`), for its pop-up.
pub const GROUP_FINDER: i32 = groupfinderplay::MODE;

/// Not a start menu's: the character's own window (`floats`), or the inventory
/// where the windows are full pages.
pub const CHARACTER: u32 = 0x020F_00C0;

/// The letter that opens the start menu's entry of message `msg` from play
/// (none where the player put that key on something else).
pub fn shortcut_key(msg: u32) -> Option<char> {
    let key = SHORTCUTS.iter().find(|s| s.2 == msg && s.0.is_ascii_uppercase())?.0;
    (!crate::settings::with_binds(|b| b.combo_bound(&format!("ctrl+{}", key.to_ascii_lowercase())))).then_some(key)
}

/// The key that opens window `n` of `SHORTCUTS`, as it is said: its row's own, or
/// its letter with Ctrl.
pub fn window_key_name(n: usize) -> Option<String> {
    let row = crate::binds::row_named(&format!("win_slot{}", n + 1));
    let own = row.and_then(|r| crate::settings::with_binds(|b| b.profile_key(r, true).filter(|k| !k.is_empty()).map(crate::binds::display)));
    own.or_else(|| shortcut_key(SHORTCUTS.get(n)?.2).map(|k| format!("Ctrl {k}")))
}

/// The key of row `id` (`binds::ROWS`) as this interface has it, in the words the
/// Controls page shows it in; none with no key on it.
pub(super) fn row_key(id: &str) -> Option<String> {
    let row = crate::binds::row_named(id)?;
    crate::settings::binds().profile_key(row, crate::binds::pc_shortcuts()).map(crate::binds::display)
}

impl Play {
    /// Self Cast: ability `a`, one for a friend (`autocast::self_cast`: a heal, a
    /// buff, a cure at a target), used with nobody targeted who could have it is
    /// the player's own (`helps_target`); the target and the auto-attack stay as
    /// they are. The PC interface's.
    pub(super) fn self_cast(&self, a: &net::dump::Ability) -> Option<u32> {
        (crate::settings::self_cast() && crate::autocast::self_cast(a) && !self.helps_target()).then(|| self.self_id32()).flatten()
    }

    /// Whether the target may be one to help: a player, one of the player's side
    /// (in view or not), anyone's living pet or merc, or a living NPC no one may
    /// attack (0x80: a raid's queen to keep healed and a siege's King to his
    /// defenders are shown so). Not an enemy, its corpse, a duel's opponent, one
    /// gone from the scene, nor no target at all: the server refuses each.
    pub(super) fn helps_target(&self) -> bool {
        let id = self.target;
        if id == u32::MAX || self.is_dueling(id) {
            return false;
        }
        if Some(id) == self.self_id32() || self.group_member(id) || self.group.raid.iter().any(|m| m.id == id) {
            return true;
        }
        let Some(e) = self.entities.slots.iter().flatten().find(|e| e.id == id) else { return false };
        let Some(c) = e.creature.as_ref() else { return false };
        let alive = e.p18 & 2 == 0 && e.p19 != 0;
        c.p256 == 2 || (alive && (c.p256 == 3 || c.npc_flags & 0x80 != 0 || self.own_side(e)))
    }

    /// The pointer moved over a list window in the PC interface: the row under
    /// it lit and selected, as the start menu's is, so one click uses it. Not
    /// while a click's keys are still going in (they are for the row clicked),
    /// nor in the windows where a selection buys, sells or trades (the bank, a
    /// merchant, a trade): there the first click still only selects.
    pub(super) fn window_hover(&mut self, at: Option<[f32; 2]>, size: (u32, u32)) {
        if !crate::settings::pc_mode() || self.map.open || self.held.is_some() || !self.key_queue.is_empty() {
            return;
        }
        let Some(key) = self.pc_window().map(|(id, _)| id) else { return };
        let Some(p) = at.and_then(|at| self.pc_windows.input(Some(key), render::ui::frame_from_window(size, at))) else { return };
        if self.search.open {
            return;
        }
        if self.lfg_owns() {
            return self.live.wnd.hover(p);
        }
        if let Some(q) = self.picker() {
            return q.hover(p);
        }
        match self.mode {
            6 => self.recipe_wnd.hover(p),
            10 => self.merchant_hover(p),
            7 => {
                self.response.point(p);
            }
            14 => {
                self.mbox.point(p);
            }
            17 | 18 => self.buddy_wnd.hover(p),
            20 | 21 => self.guild_wnd.hover(p),
            22 => self.quest_log.hover(p),
            26 => self.ignore_wnd.hover(p),
            34 => self.options_wnd.hover(p),
            35 => self.who_wnd.hover(p),
            40 => self.cm_wnd.hover(p),
            41 => self.faction_wnd.hover(p),
            _ => {}
        }
    }

    /// A window is up that takes the keyboard's menu keys (`viewer`: W, A, S and
    /// D as the arrows): one of the PC interface's, nothing being typed.
    pub fn menu_keys(&mut self) -> bool {
        crate::settings::pc_mode() && !self.map.open && self.pc_window().is_some() && self.mode != 30 && !self.keyboard_typing() && !self.items_typing() && self.capturing().is_none()
    }

    /// Window `n` of `SHORTCUTS` opened from play, or closed when it is the one
    /// up; from another of them, that one first. False when it did nothing.
    pub fn open_window(&mut self, n: usize) -> bool {
        let Some(&(letter, _, msg)) = SHORTCUTS.get(n) else { return false };
        if self.start.is_none() || !self.hud_ready() || self.is_dead() || self.map.open || self.search.open || self.keyboard_typing() || self.items_typing() {
            return false;
        }
        let up = self.shortcut_up();
        // only from play, the start menu and the windows here: never out of a
        // trade, a merchant, a question or a conversation
        if self.mode != 0 && self.mode != 13 && up.is_none() {
            return false;
        }
        // only where this server has one
        if letter == 'P' && !self.has_auctions() {
            self.add_chat("There is no auction house here.".to_string(), [1.0, 0.25, 0.25, 1.0]);
            self.cues.push(crate::sound::Cue::Ui(9));
            return true;
        }
        // the experience, where the windows are full pages: told in the chat
        if letter == EXPERIENCE && !self.floats_on() {
            self.tell_xp();
            return true;
        }
        // as a pop-up, or that one away (`floats`)
        if let Some(did) = self.float_shortcut(letter) {
            return did;
        }
        let (n, msg) = if msg == CHARACTER { (0, SHORTCUTS[0].2) } else { (n, msg) };
        if up.is_some() || self.mode == 13 {
            self.close_shortcut_window();
            if up == Some(n) {
                self.cues.push(crate::sound::Cue::Ui(8));
                return true;
            }
        }
        self.cues.push(crate::sound::Cue::Ui(13));
        if n == 0 {
            self.open_start_menu(true);
            self.items_due = true;
        } else {
            // the crafting is the menu's jewelry book where the windows are full pages
            self.start_actions(vec![if letter == CRAFTING { (0xA701_0000, 3) } else { (msg, 0) }]);
        }
        // its close is to the world, where it was opened from
        self.from_menu = None;
        true
    }

    /// The key of one of the start menu's windows (`binds::menu_of`) where the windows
    /// are pop-ups: the one that is that window here, as its own key has it; the inbox,
    /// which is none of them, as its menu entry has it. False where they are full pages.
    pub(super) fn popup_key(&mut self, msg: u32) -> bool {
        const SUMMARY: u32 = 0x0302_0000;
        const INBOX: u32 = 0x0B0B_0002;
        if !self.floats_on() {
            return false;
        }
        if msg == INBOX {
            if self.mode == 24 {
                self.set_mode_zero();
            } else if self.mode == 0 && self.start.is_some() && !self.is_dead() && !self.map.open && !self.search.open && !self.keyboard_typing() {
                self.start_actions(vec![(msg, 0)]);
                self.from_menu = None;
            }
            return true;
        }
        let msg = if msg == SUMMARY { CHARACTER } else { msg };
        let Some(n) = SHORTCUTS.iter().position(|s| s.2 == msg) else { return false };
        self.open_window(n);
        true
    }

    /// `/craft`: the crafting window, or the game's own page of it.
    pub(super) fn open_crafting(&mut self) {
        if let Some(n) = SHORTCUTS.iter().position(|s| s.0 == CRAFTING) {
            self.open_window(n);
        }
    }

    /// Which of `SHORTCUTS`' windows is up.
    pub(super) fn shortcut_up(&self) -> Option<usize> {
        match self.mode {
            13 if self.items.visible => Some(0),
            5 => Some(1),
            22 => Some(2),
            18 => Some(3),
            21 => Some(4),
            35 => Some(5),
            _ if self.lfg_owns() => Some(6),
            39 => Some(8),
            40 => Some(9),
            41 => Some(10),
            6 | 37 => Some(12),
            _ => None,
        }
    }

    /// The window of `SHORTCUTS` up put away as its own Escape does, to the
    /// world.
    pub(super) fn close_shortcut_window(&mut self) {
        self.from_menu = None;
        self.key_queue.clear();
        match self.mode {
            5 => self.book.visible = false,
            18 => self.buddy_wnd.hide(),
            21 => {
                self.guild_wnd.reset();
                self.guild_cmds.inviter = u32::MAX;
            }
            35 => {
                self.who.close();
                self.search_mode = false;
            }
            39 => {
                self.bank.auction.clear_results();
                self.bank.auction.clear_saved();
            }
            42 => self.live.part.found.clear(),
            40 => self.cm.close(),
            41 => self.factions.reset(),
            _ => {}
        }
        self.items.visible = false;
        self.items_alone = false;
        self.set_mode_zero();
    }

    /// The start menu itself has the keys (not its inventory).
    pub fn in_start_menu(&self) -> bool {
        self.mode == 13 && !self.items.visible && !self.map.open
    }

    /// The mouse's back button in a window: △, as a right click. False in play.
    pub fn window_back(&mut self) -> bool {
        if !crate::settings::pc_mode() || (self.pc_window().is_none() && !self.map.open) {
            return false;
        }
        self.press(&[crate::pointer::key::TRIANGLE]);
        true
    }

    /// The chat line opened for the tab clicked (`None`: the box's own shown).
    pub(super) fn open_talk(&mut self, pane: Option<usize>) {
        if crate::settings::pc_mode() && crate::settings::client().inline_chat && self.mode == 0 {
            let reply = self.tab_talk(pane);
            self.keyboard = true;
            // (the tab's channel is set: Enter's own look at it changes nothing)
            self.keyboard_chat_key(if reply { "/r " } else { "" });
        } else {
            self.open_chat_line();
        }
    }

    /// With Channel Tabs, a line typed in a channel's tab goes to that channel:
    /// Say, Party, Shout or Guild, where the player can. True on Tells with
    /// someone to answer: the line is a reply.
    pub(super) fn tab_talk(&mut self, pane: Option<usize>) -> bool {
        if !crate::settings::pc_mode() || !crate::settings::client().chat_channels {
            return false;
        }
        let Some(t) = pane.or_else(|| self.wnd_chat.as_ref().map(|c| c.tab())) else { return false };
        if t == crate::chat::channel_tab(crate::chat::Kind::Tells) {
            return !self.reply_name.is_empty();
        }
        let Some(to) = crate::chat::tab_channel(t) else { return false };
        let can = match to {
            2 => self.group.count() >= 2,
            4 => self.guild.in_guild,
            _ => true,
        };
        if can && self.channel != to {
            self.group_changed(to);
        }
        false
    }

    /// One of the PC interface's full pages is up: the start menu, its inventory
    /// or the abilities.
    pub(super) fn page_up(&self) -> bool {
        crate::settings::pc_mode() && matches!(self.mode, 5 | 13) && !self.map.open
    }

    /// The windows the world is dimmed behind: the lists and pages read on their
    /// own. Not a conversation, a merchant, a trade or a loot window, where the
    /// world and the chat beside them are still followed.
    pub(super) fn dims_world(&self) -> bool {
        matches!(self.mode, 5 | 6 | 12 | 14 | 17 | 18 | 20 | 21 | 22 | 26 | 34 | 35 | 37 | 40 | 41 | recordplay::MODE | bestiaryplay::MODE) || self.lfg_owns()
    }

    /// The HUD's pieces are the mouse's to move and size as they are, without
    /// Move HUD: the PC interface in play, nothing over the world.
    pub(super) fn handles_up(&self) -> bool {
        crate::settings::pc_mode() && crate::settings::client().hud_handles && matches!(self.mode, 0 | 33) && !self.search.open && !self.map.open
            && !crate::hideui::hidden() && !self.loading.up() && !self.is_dead() && !self.extras_over() && !crate::hudlayout::unlocked()
    }

    /// A mastery or training point is a card among the notices, not the game's window
    /// that waits for a key: the PC interface, played with a keyboard.
    pub(super) fn point_cards(&self) -> bool {
        crate::settings::pc_mode() && self.keyboard && !self.touched
    }

    /// `n` more points of a `kind`, and the game's words for it, which the chat keeps
    /// beside the card. With Point Popups off the chat has them alone.
    pub(super) fn point_come(&mut self, kind: &str, n: i64, text: String) {
        if !self.point_cards() {
            return self.point_notice(text);
        }
        if n > 0 && crate::settings::point_popups() {
            self.notice(crate::extras::toast::Kind::Point, "You have earned", &format!("{n} {kind} point{}", if n == 1 { "" } else { "s" }));
        }
        self.add_chat(text, [1.0; 4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::commands;
    use crate::settings::{self, testing};

    /// A mastery point and training points in the PC interface: a card and the chat's
    /// line, play going on, a window or the manual camera left as it is; the same again
    /// is counted on the card. Point Popups off, or Pop-up Notices: the line alone. The
    /// controls: the classic interface and a controller have the game's window.
    #[test]
    fn a_point_is_a_card_in_the_pc_interface() {
        testing::reset(false);
        settings::set_ui_mode(true).unwrap();
        let mastery = |total: u32| [&[3u8][..], &total.to_le_bytes(), &0u32.to_le_bytes()].concat();
        let vui = crate::pointer::testing::vui();
        let mut r = crate::pointer::testing::NullRaster;
        let sevens = |p: &Play| p.cues.iter().filter(|c| matches!(c, crate::sound::Cue::Ui(7))).count();
        let (mut cam, mut room) = (WalkCamera::<Ee>::default(), crate::camreach::testing::Room { t: 0, wall: f32::INFINITY });
        let training = |p: &mut Play, cam: &mut WalkCamera<Ee>, room: &mut crate::camreach::testing::Room, total: i64| {
            let mut w = net::stream::Writer::op(0x0036);
            w.u8(1).signed(total);
            p.msg_0036(&w.data[2..], cam, room);
        };
        let card = |s: &str, n: i64| (s.to_string(), n);
        let mut p = Box::new(commands::play());
        for total in 1..=3 {
            p.cm_msgs.push(mastery(total));
            p.run_class_mastery(&vui, &mut r);
        }
        assert_eq!((p.mode, p.dialogs.len(), sevens(&p), p.chat_pending.len()), (0, 0, 3, 3), "nothing to close");
        assert_eq!(p.extras.toasts.shown(), [card("1 mastery point", 3)]);
        p.cm_msgs.push(mastery(5));
        p.run_class_mastery(&vui, &mut r);
        // the manual camera stays, and a window the player has up
        for (mode, total) in [(38, 4), (12, 5)] {
            p.mode = mode;
            p.dump.player.p40 = 0;
            training(&mut p, &mut cam, &mut room, total);
            assert_eq!((p.mode, p.dialogs.len()), (mode, 0));
        }
        assert_eq!(p.extras.toasts.shown()[1..], [card("2 mastery points", 1), card("4 training points", 1), card("5 training points", 1)]);
        // fewer: no card of it
        training(&mut p, &mut cam, &mut room, 1);
        assert_eq!(p.extras.toasts.shown().len(), 4);
        // turned off: the chat's line alone
        let on = settings::client();
        for off in [settings::ClientOptions { point_popups: false, ..on.clone() }, on.clone().stone_with(|s| s.notices = false)] {
            settings::set_client(off);
            let mut p = Box::new(commands::play());
            p.cm_msgs.push(mastery(1));
            p.run_class_mastery(&vui, &mut r);
            assert_eq!((p.mode, p.extras.toasts.shown().len(), sevens(&p), p.chat_pending.len()), (0, 0, 1, 1));
        }
        settings::set_client(on);
        // the controls
        for pad in [true, false] {
            settings::set_ui_mode(pad).unwrap();
            let mut p = Box::new(commands::play());
            p.keyboard = !pad;
            p.cm_msgs.push(mastery(1));
            p.run_class_mastery(&vui, &mut r);
            assert_eq!((p.mode, p.extras.toasts.shown().len(), p.chat_pending.len()), (9, 0, 0), "the game's window");
        }
        testing::reset(false);
    }
}

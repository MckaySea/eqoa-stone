//! The Stone UI: what it adds to `settings.rs`, kept out of the official file.

use super::*;

/// The least and most a chat window's width (percent) and rows can be.
pub const CHAT_WIDTH_MOST: [u8; 2] = [40, 200];

pub const CHAT_ROWS_MOST: u8 = 30;

/// The least and most Hover Card Size can be, percent.
pub const HOVER_CARD: [u8; 2] = [50, 200];

/// Ally Target, in the PC interface (`allyplay`).
pub fn ally_target() -> bool {
    pc_mode() && client().ally_target
}

/// Self Cast, in the PC interface (`Play::self_cast`).
pub fn self_cast() -> bool {
    pc_mode() && client().self_cast
}

/// The PC interface's font is made for a screen, not a television: chat reads at
/// this much of the game's size there, and its box holds more.
pub const PC_CHAT_TEXT: f32 = 0.86;

/// How tab `t`'s messages look (0 Main): its own way, or all of the chat's; its text's
/// size told.
pub fn chat_look(t: usize) -> crate::chat::style::ChatStyle {
    let c = client();
    let mut s = c.chat_looks.get(t).copied().flatten().unwrap_or(c.chat_look);
    if s.text == 0 {
        s.text = chat_text_size();
    }
    s
}

/// Tab `t`'s name in the file: a channel's is its own, wherever its tab comes.
fn look_key(t: usize) -> String {
    match t {
        0 => "main".to_string(),
        t => crate::chat::CHANNEL_TABS.get(t.wrapping_sub(crate::chat::TABS + 1)).map_or_else(|| format!("tab{t}"), |c| c.0.to_lowercase()),
    }
}

/// What Chat Options changes kept, and nothing that waits for Save Changes with it.
pub(crate) fn save_chat() -> Result<(), String> {
    let (live, mut c) = (kept_client(), read_client());
    (c.chat_width, c.chat_rows, c.chat_pane_sizes) = (live.chat_width, live.chat_rows, live.chat_pane_sizes);
    (c.chat_opacity, c.chat_fade_seconds, c.chat_text_size) = (live.chat_opacity, live.chat_fade_seconds, live.chat_text_size);
    (c.chat_look, c.chat_looks, c.chat_inks) = (live.chat_look, live.chat_looks, live.chat_inks);
    (c.chat_me, c.chat_ping, c.chat_words, c.tell_alert) = (live.chat_me, live.chat_ping, live.chat_words, live.tell_alert);
    write_client(c)
}

/// The Stone UI's settings, in the same file as the client's own. `ClientOptions`
/// stands for it (`Deref`), so `client().theme` reads one of these. A new one: a
/// field here, its default, its line in `save` and `read`, and its row in
/// `stone/options.rs`. Nothing of the official file changes for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoneOptions {
    /// Channel Tabs (the PC interface's): a chat tab to a channel, Main with
    /// all but the fight's lines; off, Chat Tabs' own routes.
    pub chat_channels: bool,
    /// Drag to Move & Resize: the PC HUD's pieces have their handles under the
    /// mouse in play, without Move HUD.
    pub hud_handles: bool,
    /// Pop-up Windows (`floats`): the PC interface's bags, character, abilities,
    /// quests and lists over the game, not in place of it.
    pub popups: bool,
    /// Loot at the Mouse: a corpse's pop-up comes up under the pointer; off, where it
    /// was put.
    pub loot_at_mouse: bool,
    /// Look & Alerts (`extras`): the colour its lit rows, titles and marks take.
    pub accent: crate::extras::look::Accent,
    /// Theme (`skin::stone`): the PC interface in carved stone, or flat slate.
    pub theme: crate::skin::stone::Theme,
    /// Pop-up Notices (`extras::toast`): a small card for what is picked up, a
    /// level, mail and the quests.
    pub notices: bool,
    /// Loot Notices: one of them for what is looted or handed over, too.
    pub loot_notices: bool,
    /// Low Health Warning (`extras::vitals`): the percent of the player's
    /// health under which the screen's edges glow red, 0 never.
    pub low_health: u8,
    /// ... and a sound as it goes under it.
    pub low_health_sound: bool,
    /// Spell Slot Cues: an ability out of reach of the target washed red, one
    /// there is no power for blue, one come ready flashed (`hudmenu`).
    pub spell_cues: bool,
    /// Smooth Health Bars: what a health bar just lost fades off it.
    pub smooth_bars: bool,
    /// Hover Card Size: the card at the pointer over a creature (`skin::world`), percent
    /// of the size fitted to the screen.
    pub hover_card: u8,
    /// XP Tracker (`extras::xp`): its piece on the HUD.
    pub xp_tracker: bool,
    /// ... folded to one line, by the arrow on it.
    pub xp_small: bool,
    /// Tell Alert (`chatlook`): what someone's tell into a tab not shown does.
    pub tell_alert: crate::chat::TellAlert,
    /// Ally Target (`allyplay`): with an enemy targeted a teammate picked is whom
    /// heals and buffs go to, the enemy still the target.
    pub ally_target: bool,
    /// Self Cast: a heal or buff used with an enemy targeted goes on the player
    /// (`Play::self_cast`; the PC interface's).
    pub self_cast: bool,
    /// Pet Buttons (`extras::petbar`): the pet's orders beside its card.
    pub pet_buttons: bool,
    /// Target Box: the gold brackets round the target in the world. Its health bar stays.
    pub target_box: bool,
    /// Shop Prices (`floats::worth`): what a merchant pays, on a thing's card wherever it
    /// is pointed at; the coin over the bags and the bank turns it.
    pub shop_prices: bool,
    /// Chat Options (`chat::style`, the cog on the chat): how the messages look, and the
    /// tabs that look their own way, Main first.
    pub chat_look: crate::chat::style::ChatStyle,
    pub chat_looks: [Option<crate::chat::style::ChatStyle>; crate::chat::PANES + 1],
    /// ... each channel's colour, of `INKS`; 0 the game's own.
    pub chat_inks: [u8; crate::chat::KINDS],
    /// ... a message with the player's name in it lit, or with one of these words, and a
    /// sound for it.
    pub chat_me: bool,
    pub chat_ping: bool,
    pub chat_words: crate::chat::style::Words,
    /// Spell Icon Size: how large the pictures are on the hotbars' gems.
    pub spell_icons: SpellIcons,
    /// Class Emblems: whose are on the player's and the group's cards.
    pub emblems: Emblems,
}

/// How large a gem's picture is drawn on a computer's bars, inside the same gem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpellIcons {
    /// as the spell book's
    #[default]
    Small,
    Medium,
    Large,
}

impl SpellIcons {
    const ALL: [(SpellIcons, &str, &str); 3] = [(SpellIcons::Small, "small", "Small"), (SpellIcons::Medium, "medium", "Medium"), (SpellIcons::Large, "large", "Large")];

    pub fn step(self, d: i32) -> SpellIcons {
        Self::ALL[(self as i32 + d.signum()).rem_euclid(3) as usize].0
    }

    pub fn key(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    pub fn name(self) -> &'static str {
        Self::ALL[self as usize].2
    }

    pub fn from_key(k: &str) -> Option<SpellIcons> {
        Self::ALL.iter().find(|e| e.1 == k).map(|e| e.0)
    }

    /// Times the spell book's.
    pub fn scale(self) -> f32 {
        [1.0, 1.22, 1.45][self as usize]
    }
}

/// Whose class emblems are shown: beside the player's own bars, and on the group's cards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Emblems {
    #[default]
    Everyone,
    Mine,
    Off,
}

impl Emblems {
    const ALL: [(Emblems, &str, &str); 3] = [(Emblems::Everyone, "everyone", "Everyone"), (Emblems::Mine, "mine", "Mine Only"), (Emblems::Off, "off", "Off")];

    pub fn step(self, d: i32) -> Emblems {
        Self::ALL[(self as i32 + d.signum()).rem_euclid(3) as usize].0
    }

    pub fn key(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    pub fn name(self) -> &'static str {
        Self::ALL[self as usize].2
    }

    pub fn from_key(k: &str) -> Option<Emblems> {
        Self::ALL.iter().find(|e| e.1 == k).map(|e| e.0)
    }
}

impl Default for StoneOptions {
    fn default() -> Self {
        StoneOptions {
            chat_channels: true,
            hud_handles: true,
            popups: true,
            loot_at_mouse: true,
            accent: Default::default(),
            theme: Default::default(),
            notices: true,
            loot_notices: true,
            low_health: 30,
            low_health_sound: false,
            spell_cues: true,
            smooth_bars: true,
            hover_card: 100,
            xp_tracker: true,
            xp_small: false,
            tell_alert: Default::default(),
            ally_target: true,
            self_cast: true,
            pet_buttons: true,
            target_box: true,
            shop_prices: false,
            chat_look: Default::default(),
            chat_looks: [None; crate::chat::PANES + 1],
            chat_inks: [0; crate::chat::KINDS],
            chat_me: false,
            chat_ping: false,
            chat_words: Default::default(),
            spell_icons: SpellIcons::Small,
            emblems: Emblems::Everyone,
        }
    }
}

impl std::ops::Deref for ClientOptions {
    type Target = StoneOptions;
    fn deref(&self) -> &StoneOptions {
        &self.stone
    }
}

impl std::ops::DerefMut for ClientOptions {
    fn deref_mut(&mut self) -> &mut StoneOptions {
        &mut self.stone
    }
}

impl ClientOptions {
    /// These with some of the Stone UI's own changed.
    pub fn stone_with(mut self, f: impl FnOnce(&mut StoneOptions)) -> ClientOptions {
        f(&mut self.stone);
        self
    }

    /// The channels' own windows (`chat::CHANNEL_TABS`), by name: those out, and the
    /// sizes they have. The official lines beside them are the four tabs' alone.
    pub(super) fn save_channels(&self, s: &mut String) {
        let names = || crate::chat::CHANNEL_TABS.iter().enumerate().map(|(k, c)| (crate::chat::TABS + k, c.0.to_lowercase()));
        let out: Vec<String> = names().filter(|n| self.chat_detached[n.0]).map(|n| n.1).collect();
        if !out.is_empty() {
            s.push_str(&format!("channel_windows={}\n", out.join(",")));
        }
        for (i, name) in names() {
            if let Some([w, rows]) = self.chat_pane_sizes[i] {
                s.push_str(&format!("channel_size.{name}={w},{rows}\n"));
            }
        }
    }

    /// Takes the line `k=v` if it is one of `save_channels`', or was: until LFG came the
    /// channels had the official lines' numbers 4 to 10. 4 is the official fourth tab's
    /// too; it is Say's where a number past it says who wrote the file.
    pub(super) fn channel_line(&mut self, k: &str, v: &str) -> bool {
        use crate::chat::{CHANNEL_TABS, TABS, old_channel};
        let named = |n: &str| CHANNEL_TABS.iter().position(|c| c.0.eq_ignore_ascii_case(n)).map(|k| TABS + k);
        let size = || {
            let (w, r) = v.split_once(',')?;
            let within = |s: &str, [least, most]: [u8; 2]| s.trim().parse::<u8>().ok().filter(|n| (least..=most).contains(n));
            Some([within(w, CHAT_WIDTH_MOST)?, within(r, [3, CHAT_ROWS_MOST])?])
        };
        if k == "channel_windows" {
            for i in v.split(',').filter_map(|n| named(n.trim())) {
                self.chat_detached[i] = true;
            }
            return true;
        }
        if let Some(name) = k.strip_prefix("channel_size.") {
            if let (Some(i), Some(size)) = (named(name), size()) {
                self.chat_pane_sizes[i] = Some(size);
            }
            return true;
        }
        if k == "chat_detached" && let Some(mask) = v.parse::<u16>().ok().filter(|m| *m < 1 << 10) {
            let before = mask >= 1 << TABS;
            for t in (0..10).filter(|t| mask & (1 << t) != 0) {
                let i = if before && t == 3 { TABS } else { old_channel(t + 1).map_or(t, |k| TABS + k) };
                self.chat_detached[i] = true;
            }
            return true;
        }
        if let Some(t) = k.strip_prefix("chat_pane_").and_then(|t| t.parse::<usize>().ok()) {
            let i = if t == 4 && self.chat_detached[TABS] && self.chat_pane_sizes[TABS].is_none() { Some(TABS) } else { old_channel(t).map(|k| TABS + k) };
            if let (Some(i), Some(size)) = (i, size()) {
                self.chat_pane_sizes[i] = Some(size);
                return true;
            }
        }
        false
    }
}

impl StoneOptions {
    /// Its lines of the settings file: only what is not the default.
    pub(super) fn save(&self, s: &mut String) {
        let d = StoneOptions::default();
        let on_off = |on: bool| if on { "on" } else { "off" };
        for (name, on, usual) in [
            ("channel_tabs", self.chat_channels, d.chat_channels),
            ("hud_handles", self.hud_handles, d.hud_handles),
            ("popup_windows", self.popups, d.popups),
            ("loot_at_mouse", self.loot_at_mouse, d.loot_at_mouse),
            ("notices", self.notices, d.notices),
            ("loot_notices", self.loot_notices, d.loot_notices),
            ("low_health_sound", self.low_health_sound, d.low_health_sound),
            ("spell_cues", self.spell_cues, d.spell_cues),
            ("smooth_bars", self.smooth_bars, d.smooth_bars),
            ("xp_tracker", self.xp_tracker, d.xp_tracker),
            ("xp_small", self.xp_small, d.xp_small),
            ("self_cast", self.self_cast, d.self_cast),
            ("ally_target", self.ally_target, d.ally_target),
            ("pet_buttons", self.pet_buttons, d.pet_buttons),
            ("target_box", self.target_box, d.target_box),
            ("shop_prices", self.shop_prices, d.shop_prices),
            ("chat_light_name", self.chat_me, d.chat_me),
            ("chat_light_sound", self.chat_ping, d.chat_ping),
        ] {
            if on != usual {
                s.push_str(&format!("{name}={}\n", on_off(on)));
            }
        }
        if self.theme != d.theme {
            s.push_str(&format!("theme={}\n", self.theme.key()));
        }
        if self.spell_icons != d.spell_icons {
            s.push_str(&format!("spell_icons={}\n", self.spell_icons.key()));
        }
        if self.emblems != d.emblems {
            s.push_str(&format!("class_emblems={}\n", self.emblems.key()));
        }
        if self.accent != d.accent {
            s.push_str(&format!("accent={}\n", self.accent.key()));
        }
        if self.tell_alert != d.tell_alert {
            s.push_str(&format!("tell_alert={}\n", self.tell_alert.key()));
        }
        if self.low_health != d.low_health {
            s.push_str(&format!("low_health={}\n", self.low_health));
        }
        if self.hover_card != d.hover_card {
            s.push_str(&format!("hover_card={}\n", self.hover_card));
        }
        if self.chat_look != d.chat_look {
            s.push_str(&format!("chat_look={}\n", self.chat_look.text()));
        }
        for (t, look) in self.chat_looks.iter().enumerate() {
            if let Some(look) = look {
                s.push_str(&format!("chat_look.{}={}\n", look_key(t), look.text()));
            }
        }
        for (k, &n) in crate::chat::Kind::ALL.iter().zip(&self.chat_inks) {
            if let Some(ink) = usize::from(n).checked_sub(1).and_then(|n| crate::chat::style::INKS.get(n)) {
                s.push_str(&format!("chat_color.{}={}\n", k.key(), ink.0));
            }
        }
        if self.chat_words != d.chat_words {
            s.push_str(&format!("chat_light_words={}\n", self.chat_words.text()));
        }
    }

    /// Takes the line `k=v` if it is one of its own; one that does not read
    /// leaves the setting as it was.
    pub(super) fn read(&mut self, k: &str, v: &str) -> bool {
        use crate::chat::style::{ChatStyle, INKS, Words};
        if let Some(name) = k.strip_prefix("chat_look.") {
            if let (Some(t), Some(look)) = ((0..=crate::chat::PANES).find(|&t| look_key(t) == name), ChatStyle::from_text(v)) {
                self.chat_looks[t] = Some(look);
            }
            return true;
        }
        if let Some(name) = k.strip_prefix("chat_color.") {
            if let (Some(k), Some(n)) = (crate::chat::Kind::ALL.iter().position(|k| k.key() == name), INKS.iter().position(|i| i.0 == v)) {
                self.chat_inks[k] = n as u8 + 1;
            }
            return true;
        }
        let flag = match k {
            "channel_tabs" => &mut self.chat_channels,
            "hud_handles" => &mut self.hud_handles,
            "popup_windows" => &mut self.popups,
            "loot_at_mouse" => &mut self.loot_at_mouse,
            "notices" => &mut self.notices,
            "loot_notices" => &mut self.loot_notices,
            "low_health_sound" => &mut self.low_health_sound,
            "spell_cues" => &mut self.spell_cues,
            "smooth_bars" => &mut self.smooth_bars,
            "xp_tracker" => &mut self.xp_tracker,
            "xp_small" => &mut self.xp_small,
            "self_cast" => &mut self.self_cast,
            "ally_target" => &mut self.ally_target,
            "pet_buttons" => &mut self.pet_buttons,
            "target_box" => &mut self.target_box,
            "shop_prices" => &mut self.shop_prices,
            "chat_light_name" => &mut self.chat_me,
            "chat_light_sound" => &mut self.chat_ping,
            "chat_light_words" => {
                self.chat_words = Words::of(v);
                return true;
            }
            "chat_look" => {
                self.chat_look = ChatStyle::from_text(v).unwrap_or(self.chat_look);
                return true;
            }
            "spell_icons" => {
                self.spell_icons = SpellIcons::from_key(v).unwrap_or(self.spell_icons);
                return true;
            }
            "class_emblems" => {
                self.emblems = Emblems::from_key(v).unwrap_or(self.emblems);
                return true;
            }
            "theme" => {
                self.theme = crate::skin::stone::Theme::from_key(v).unwrap_or(self.theme);
                return true;
            }
            "accent" => {
                self.accent = crate::extras::look::Accent::from_key(v).unwrap_or(self.accent);
                return true;
            }
            "tell_alert" => {
                self.tell_alert = crate::chat::TellAlert::from_key(v).unwrap_or(self.tell_alert);
                return true;
            }
            "low_health" => {
                self.low_health = v.parse().ok().filter(|n| crate::extras::vitals::STEPS.contains(n)).unwrap_or(self.low_health);
                return true;
            }
            "hover_card" => {
                self.hover_card = v.parse().ok().filter(|n| (HOVER_CARD[0]..=HOVER_CARD[1]).contains(n)).unwrap_or(self.hover_card);
                return true;
            }
            _ => return false,
        };
        match v {
            "on" => *flag = true,
            "off" => *flag = false,
            _ => {}
        }
        true
    }

    /// The choices that go with the interface `ui` was saved for; the rest stay.
    pub(super) fn with_interface(self, ui: Self) -> Self {
        StoneOptions { chat_channels: ui.chat_channels, hud_handles: ui.hud_handles, popups: ui.popups, loot_at_mouse: ui.loot_at_mouse, ..self }
    }

    /// Whether the server turns options row `item` off: with its Auto-Cast bit whom a
    /// heal goes to by itself, on an [OG] account the client's own warnings.
    pub(super) fn item_off(item: i32) -> bool {
        use crate::options as o;
        (qol::off(qol::AUTO_CAST) && matches!(item, o::SELF_CAST | o::ALLY_TARGET))
            || (qol::off(qol::LOCKED) && matches!(item, o::NOTICES | o::LOOT_NOTICES | o::LOW_HEALTH | o::LOW_HEALTH_SOUND | o::SPELL_CUES | o::SMOOTH_BARS))
    }

    /// As the server leaves them (`qol::masked`).
    pub(super) fn mask(&mut self) {
        if qol::off(qol::AUTO_CAST) {
            (self.self_cast, self.ally_target) = (false, false);
        }
        if qol::off(qol::LOCKED) {
            (self.notices, self.low_health, self.spell_cues, self.smooth_bars) = (false, 0, false, false);
        }
    }

    /// What the server turns off put back as `kept` has it (`qol::unmasked`).
    pub(super) fn unmask(&mut self, kept: &Self) {
        if qol::off(qol::AUTO_CAST) {
            (self.self_cast, self.ally_target) = (kept.self_cast, kept.ally_target);
        }
        if qol::off(qol::LOCKED) {
            (self.notices, self.low_health, self.spell_cues, self.smooth_bars) = (kept.notices, kept.low_health, kept.spell_cues, kept.smooth_bars);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every setting of its own is kept in the file and read back, and none is
    /// written at its default.
    /// The channels' own windows by name, and a file from before LFG came: each window is
    /// the channel's it was, and one the official client wrote is the official tabs'.
    #[test]
    fn a_channels_window_is_its_own_before_and_after_lfg() {
        use crate::chat::{CHANNEL_TABS, Kind, TABS, channel_tab};
        let at = |k: Kind| channel_tab(k) - 1;
        let mut c = ClientOptions::default();
        assert!(!c.to_text().contains("channel_"));
        for k in [Kind::Say, Kind::Lfg, Kind::System] {
            c.chat_detached[at(k)] = true;
            c.chat_pane_sizes[at(k)] = Some([70, 6]);
        }
        (c.chat_detached[3], c.chat_pane_sizes[3]) = (true, Some([80, 5]));
        let t = c.to_text();
        assert!(t.contains("channel_windows=say,lfg,system\n") && t.contains("channel_size.lfg=70,6\n") && t.contains("chat_detached=8\n") && t.contains("chat_pane_4=80,5\n"), "{t}");
        assert_eq!(ClientOptions::from_text(&t), c);
        // Say, Party, Tells and System out, as this client wrote it before
        let old = ClientOptions::from_text("chat_detached=600\nchat_pane_4=60,4\nchat_pane_5=61,4\nchat_pane_7=62,4\nchat_pane_10=63,4\n");
        let out: Vec<&str> = (0..CHANNEL_TABS.len()).filter(|&k| old.chat_detached[TABS + k]).map(|k| CHANNEL_TABS[k].0).collect();
        assert_eq!(out, ["Say", "Party", "Tells", "System"]);
        assert!(!old.chat_detached[..TABS].contains(&true));
        assert_eq!([Kind::Say, Kind::Group, Kind::Tells, Kind::System].map(|k| old.chat_pane_sizes[at(k)].map(|s| s[0])), [Some(60), Some(61), Some(62), Some(63)]);
        assert_eq!(ClientOptions::from_text(&old.to_text()), old);
        // the official client's, its fourth tab out
        let theirs = ClientOptions::from_text("chat_detached=9\nchat_pane_4=60,4\n");
        assert_eq!((theirs.chat_detached[..TABS].to_vec(), theirs.chat_detached[TABS..].contains(&true), theirs.chat_pane_sizes[3]), (vec![true, false, false, true], false, Some([60, 4])));
    }

    #[test]
    fn each_is_kept_and_read_back() {
        use crate::chat::style::{ChatStyle, Stamps, Words};
        let mut s = String::new();
        StoneOptions::default().save(&mut s);
        assert_eq!(s, "");
        let all = StoneOptions {
            chat_channels: false, hud_handles: false, popups: false, loot_at_mouse: false, accent: crate::extras::look::Accent::default().step(1),
            theme: crate::skin::stone::Theme::Slate, notices: false, loot_notices: false, low_health: crate::extras::vitals::step(30, 1), low_health_sound: true, spell_cues: false,
            smooth_bars: false, hover_card: 145, xp_tracker: false, xp_small: true, tell_alert: crate::chat::TellAlert::Off, ally_target: false, self_cast: false, pet_buttons: false, target_box: false, emblems: Emblems::Mine, spell_icons: SpellIcons::Medium, shop_prices: true,
            chat_look: ChatStyle { gap: 2, stamps: Stamps::Full, ..Default::default() },
            chat_looks: std::array::from_fn(|t| (t % 2 == 0).then(|| ChatStyle { gap: (t % 4) as u8, strip: Some(false), text: 20 + t as u8, ..Default::default() })),
            chat_inks: std::array::from_fn(|k| k as u8), chat_me: true, chat_ping: true, chat_words: Words::of("dragon, LFG cleric = 35")
        };
        let c = ClientOptions { stone: all, ..Default::default() };
        assert_eq!(ClientOptions::from_text(&c.to_text()).stone, all);
        let mut d = StoneOptions::default();
        assert!(!d.read("lod", "off") && d.read("theme", "nothing") && d.read("notices", "maybe") && d.read("tell_alert", "loud") && d.read("spell_icons", "huge") && d.read("hover_card", "9") && d.read("chat_look", "9,9") && d.read("chat_look.raid", "0,1,0,0,1,0,0") && d.read("chat_color.say", "puce"));
        assert_eq!(d, StoneOptions::default(), "a line that does not read leaves it");
    }
}

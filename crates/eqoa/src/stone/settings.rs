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
        ] {
            if on != usual {
                s.push_str(&format!("{name}={}\n", on_off(on)));
            }
        }
        if self.theme != d.theme {
            s.push_str(&format!("theme={}\n", self.theme.key()));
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
    }

    /// Takes the line `k=v` if it is one of its own; one that does not read
    /// leaves the setting as it was.
    pub(super) fn read(&mut self, k: &str, v: &str) -> bool {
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
    #[test]
    fn each_is_kept_and_read_back() {
        let mut s = String::new();
        StoneOptions::default().save(&mut s);
        assert_eq!(s, "");
        let all = StoneOptions {
            chat_channels: false, hud_handles: false, popups: false, loot_at_mouse: false, accent: crate::extras::look::Accent::default().step(1),
            theme: crate::skin::stone::Theme::Slate, notices: false, loot_notices: false, low_health: crate::extras::vitals::step(30, 1), low_health_sound: true, spell_cues: false,
            smooth_bars: false, hover_card: 145, xp_tracker: false, xp_small: true, tell_alert: crate::chat::TellAlert::Off, ally_target: false, self_cast: false,
        };
        let c = ClientOptions { stone: all, ..Default::default() };
        assert_eq!(ClientOptions::from_text(&c.to_text()).stone, all);
        let mut d = StoneOptions::default();
        assert!(!d.read("lod", "off") && d.read("theme", "nothing") && d.read("notices", "maybe") && d.read("tell_alert", "loud") && d.read("hover_card", "9"));
        assert_eq!(d, StoneOptions::default(), "a line that does not read leaves it");
    }
}

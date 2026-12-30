//! What the PC interface has past the game's own windows, the client's own: the accent colour
//! (`look`), junk and lock marks on items (`marks`), a search field in a list
//! (`field`), the two-sided page a merchant and the bank share (`shelf`), the
//! low health glow and the health bars' trails (`vitals`), the notices at the
//! top of the screen (`toast`), a player's menu (`actions`), Quick Search
//! (`palette`) and Find a Place and Nearby (`finder`). What floats over every window is drawn with `canvas`; `play`'s
//! half is `extras/play.rs`.
//!
//! Nothing here changes what a server is asked: a sale, a move to the bank, an
//! invitation go out as the window or the command that was there sends them.

pub mod actions;
pub mod canvas;
pub mod database;
pub mod field;
pub mod finder;
pub mod look;
pub mod loot;
pub mod marks;
pub mod mods;
pub mod palette;
pub mod party;
pub mod petbar;
pub mod ping;
pub mod places;
pub mod prices;
pub mod shelf;
pub mod strokes;
pub mod temper;
pub mod toast;
pub mod vitals;
pub mod welcome;
pub mod wheel;
pub mod xp;

/// The extras' state, in `Play::extras`.
#[derive(Default)]
pub struct Extras {
    pub toasts: toast::Toasts,
    pub vitals: vitals::Vitals,
    /// The card over the bars (`floats/bartip.rs`).
    pub rest: crate::play::Rest,
    /// The fights the DPS meter shows, and its cards.
    pub tally: crate::dpsmeter::Tally,
    pub meter_rest: crate::play::Rest,
    /// How the player's experience goes.
    pub xp: xp::Tracker,
    /// What things go for at the auction house, and the reading of it.
    pub prices: prices::Book,
    pub scan: prices::Scan,
    /// the bank's thing last looked up to be put up for auction
    pub priced: Option<u32>,
    /// Which creatures attack on sight.
    pub tempers: temper::Known,
    pub palette: palette::Palette,
    /// The quick chat's wheel.
    pub wheel: wheel::Wheel,
    pub menu: Option<actions::Menu>,
    /// The welcome, brought up again.
    pub welcome: Option<Box<welcome::Welcome>>,
    /// ... asked for, to come up once nothing else has the keyboard.
    pub welcome_due: bool,
    /// The pointer (frame points), for what floats.
    pub pointer: Option<[f32; 2]>,
    /// The junk on its way to the merchant (`extrasplay`).
    pub sale: marks::Sale,
    /// What a fixture types in Quick Search once the HUD is up.
    #[cfg(test)]
    pub typed: Option<String>,
    /// The same in Find a Place or Nearby.
    #[cfg(test)]
    pub finds: Option<(finder::Which, &'static str)>,
    /// Where a fixture's pointer is on the two-sided page, and its right button
    /// goes down.
    #[cfg(test)]
    pub pick_at: Option<([f32; 2], bool)>,
    /// Where a fixture's pointer is over the pop-up windows.
    #[cfg(test)]
    pub float_at: Option<[f32; 2]>,
    /// When the slots' cues were last worked, and what each ability is for.
    pub cued: i64,
    pub kinds: std::collections::HashMap<i64, Option<crate::autocast::Kind>>,
}

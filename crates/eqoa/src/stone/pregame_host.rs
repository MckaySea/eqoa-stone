//! The Stone UI: what it adds to `pregame/host.rs`, kept out of the official file: the
//! welcome over the title, a player's first time (`extras::welcome`).

use super::*;
use crate::extras::welcome::Welcome;

/// The welcome over what the pregame drew, once the title waits on the player
/// (`quiet`), until it is done.
pub(super) fn draw_welcome(w: &mut Option<Box<Welcome>>, quiet: bool, r: &mut crate::ui::UiRaster, now: i64, cues: &mut Vec<crate::sound::Cue>) {
    let Some(it) = w.as_mut() else { return };
    it.up |= quiet && it.left.is_none();
    cues.extend(it.cues.drain(..).map(crate::sound::Cue::Ui));
    if it.left.is_some() {
        *w = None;
        return;
    }
    if it.up && let Some(mut c) = crate::extras::canvas::Canvas::new(r) {
        it.draw(&mut c, now);
    }
}

impl Host {
    /// A player's first time, for a fixture.
    #[cfg(test)]
    pub fn testing_welcome(&mut self) -> &mut Option<Box<Welcome>> {
        &mut self.welcome
    }

    /// The welcome has the pointer and the keys.
    pub(super) fn welcome_up(&self) -> bool {
        self.welcome.as_ref().is_some_and(|w| w.up)
    }

    fn welcomed(&mut self) -> Option<&mut Welcome> {
        self.welcome.as_deref_mut().filter(|w| w.up)
    }

    pub(super) fn welcome_key(&mut self, key: i32, down: bool) -> bool {
        self.welcomed().map(|w| if down { w.key(key) }).is_some()
    }

    pub(super) fn welcome_click(&mut self, p: [f32; 2]) -> bool {
        self.welcomed().map(|w| w.press(p)).is_some()
    }

    pub(super) fn welcome_drag(&mut self, p: [f32; 2]) -> bool {
        self.welcomed().map(|w| w.drag(p)).is_some()
    }

    pub(super) fn welcome_release(&mut self) -> bool {
        self.welcomed().map(|w| w.release()).is_some()
    }

    /// The pointer moved to frame point `p`.
    pub fn hover(&mut self, p: [f32; 2]) {
        match self.welcomed() {
            Some(w) => w.hover(Some(p)),
            None => self.pre.hover(p),
        }
    }
}

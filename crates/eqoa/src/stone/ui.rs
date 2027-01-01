//! The Stone UI: what it adds to `ui.rs`, kept out of the official file.

use super::*;

/// The size of a window's words in the modern skin, of the font's: the game's
/// rows are four pixels closer than its line, and need the air.
pub(super) const WINDOW_TEXT: f32 = 0.9;

/// A window's title's, in the Stone theme.
pub(super) const TITLE_TEXT: f32 = 0.92;

impl UiAssets {
    /// The Stone theme's pictures out of a UI file, once, into the shapes'
    /// texture (`skin::stone`).
    pub(super) fn take_art(&mut self, ui: &mut Ui, device: &wgpu::Device, queue: &wgpu::Queue, c: &esf::Container) {
        if self.art.is_some() {
            return;
        }
        let Some(art) = crate::skin::stone::Art::of(c) else { return };
        if let Some(t) = self.white {
            let n = crate::skin::shape::SIZE;
            ui.replace_texture(device, queue, t, n, n, &crate::skin::shape::atlas(&art));
        }
        self.art = Some(Box::new(art));
    }

    /// The skin's faces (`skin::font`), or the disc's `font` where they cannot
    /// be built.
    pub fn add_font(&mut self, ui: &mut Ui, device: &wgpu::Device, queue: &wgpu::Queue, font: &esf::font::Font) {
        self.face = Some(crate::skin::stone::sync());
        crate::language::start();
        self.disc = Some(std::sync::Arc::new(font.clone()));
        if !self.wear(ui, device, queue) {
            let f = crate::skin::font::disc(ui, device, queue, font);
            (self.font, self.bold, self.gilt) = (Some(f.font), f.bold, f.gilt);
        }
    }

    /// The theme's faces, made the first time it is worn.
    pub(super) fn wear(&mut self, ui: &mut Ui, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let stone = self.face == Some(true);
        let at = &mut self.faces[usize::from(stone)];
        if at.is_none() {
            *at = crate::skin::font::faces(ui, device, queue, stone);
            // the letters they lack come as the disc's own would (`letters`)
            if let (Some(f), Some(disc)) = (*at, &self.disc) {
                for (i, of) in [Some(f.font), f.bold, f.gilt].into_iter().flatten().enumerate() {
                    crate::letters::follow_face(ui, of, disc, i == 0);
                }
            }
        }
        let Some(f) = *at else { return false };
        (self.font, self.bold, self.gilt) = (Some(f.font), f.bold, f.gilt);
        true
    }

    /// The options' theme taken before a frame is drawn (`skin::stone::sync`).
    pub fn dress(&mut self, ui: &mut Ui, device: &wgpu::Device, queue: &wgpu::Queue) {
        let stone = crate::skin::stone::sync();
        if self.face.is_some_and(|f| f != stone) {
            self.face = Some(stone);
            self.wear(ui, device, queue);
        }
    }

    /// The face a title in `color` is in, and the colour it is drawn: gold is
    /// the gilded one's own.
    pub fn title(&self, color: [f32; 4]) -> (Option<usize>, [f32; 4]) {
        let gold = color[..3] == crate::skin::paint::GOLD[..3];
        match self.gilt.filter(|_| gold && crate::settings::client().accent == Default::default()) {
            Some(g) => (Some(g), [1.0, 1.0, 1.0, color[3]]),
            None => (self.bold.or(self.font), crate::skin::paint::ink(color)),
        }
    }
}

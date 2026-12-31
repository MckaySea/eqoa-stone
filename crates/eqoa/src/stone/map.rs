//! The Stone UI: what it adds to `map/mod.rs`, kept out of the official file: the map as
//! one of the pop-up windows (`floats::chart`), beside the game's own full page of it.
//!
//! The window's part of the map is a small screen of its own to the map: it is laid out,
//! zoomed and pointed at as ever, in that part's pixels, and drawn into a picture the
//! window lays down (`Sheet`). While it is, `Map::open` stands only as long as the map is
//! at work (`at_work`): to the rest of the client no page is up, and play goes on.

use super::*;
use std::cell::RefCell;

thread_local! {
    /// What the chrome would have said, while the map is a window's (`take_chrome`).
    static SAID: RefCell<Option<Said>> = const { RefCell::new(None) };
}

/// The map's words, for the window to say in its own way.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub title: String,
    /// so many areas drawn, of how many
    pub progress: Option<(usize, usize)>,
    /// the place under the pointer
    pub pointer: Option<String>,
    pub notice: Option<String>,
    /// quest marks are to be had: whether they are shown
    pub quests: Option<bool>,
}

/// The chrome's own drawing left out while the map is a window's, its words kept
/// (`chrome::draw`, a hook). None on the full page.
pub fn take_chrome(c: &chrome::Chrome) -> Option<Vec<chrome::Button>> {
    SAID.with(|s| {
        let mut s = s.borrow_mut();
        let said = s.as_mut()?;
        *said = Said { title: c.title.clone(), progress: c.progress, pointer: c.pointer.clone(), notice: c.notice.clone(), quests: c.quests };
        Some(Vec::new())
    })
}

/// A marker's card in the window as the other windows' cards are, stone with its bronze
/// trim; false on the full page, which has its own (`markers::draw_lines_card`, a hook).
pub fn card_back(ui: &mut Ui, white: usize, [x, y, w, h]: [f32; 4]) -> bool {
    use crate::skin::shape::{Shape, drawn};
    if !SAID.with(|s| s.borrow().is_some()) {
        return false;
    }
    let mut put = |s: Shape, at: [f32; 4], round: f32, c: [f32; 4]| {
        for (pos, uv, color) in drawn(s, at, round, c) {
            ui.push(Quad { tex: white, blend: 3, pos, uv, color, clip: None });
        }
    };
    let [x, y, w, h] = [x - 4.0, y - 4.0, w + 8.0, h + 8.0];
    put(Shape::Soft, [x - 14.0, y - 9.0, w + 28.0, h + 28.0], 20.0, [0.0, 0.0, 0.0, 0.7]);
    put(Shape::Round, [x, y, w, h], 8.0, [0.050, 0.060, 0.088, 0.985]);
    put(Shape::Ring, [x, y, w, h], 8.0, [0.36, 0.41, 0.52, 0.75]);
    if crate::skin::stone::on() {
        let (bronze, t) = ([0.62, 0.46, 0.21, 0.8], 5.0);
        let (x0, y0, x1, y1) = (x + t, y + t, x + w - t, y + h - t);
        for [a, b, c, d] in [[x0, y0, x1, y0 + 0.9], [x0, y1 - 0.9, x1, y1], [x0, y0, x0 + 0.9, y1], [x1 - 0.9, y0, x1, y1]] {
            ui.push(Quad { tex: white, blend: 3, pos: [[a, b], [c, b], [c, d], [a, d]], uv: [[0.5, 0.5]; 4], color: bronze, clip: None });
        }
    }
    true
}

/// The picture the map is drawn in, as large as it has had to be.
struct Target {
    view: wgpu::TextureView,
    depth: wgpu::TextureView,
    size: (u32, u32),
    /// the 2D layer it is in, and its place there
    layer: u64,
    tex: usize,
}

/// The map as a window's.
#[derive(Default)]
pub struct Sheet {
    /// the window is up
    pub on: bool,
    /// it was drawn in the last HUD: where (frame points), and how many pixels that is
    pub at: Option<([f32; 4], (u32, u32))>,
    /// the pointer over it, in its pixels
    pub pointer: Option<[f32; 2]>,
    pub said: Said,
    /// where it was last held by, for a drag
    held: Option<[f32; 2]>,
    format: Option<wgpu::TextureFormat>,
    target: Option<Target>,
}

impl Sheet {
    /// Frame point `f` in the sheet's own pixels.
    pub fn pixel(&self, f: [f32; 2]) -> Option<[f32; 2]> {
        let (at, size) = self.at?;
        Some([(f[0] - at[0]) / (at[2] - at[0]) * size.0 as f32, (f[1] - at[1]) / (at[3] - at[1]) * size.1 as f32])
    }

    /// The picture's place in the 2D layer, and how much of it the map takes.
    pub fn picture(&self, size: (u32, u32)) -> Option<(usize, [f32; 2])> {
        let t = self.target.as_ref()?;
        Some((t.tex, [(size.0 as f32 / t.size.0 as f32).min(1.0), (size.1 as f32 / t.size.1 as f32).min(1.0)]))
    }

    /// The picture made, or made again where the window has outgrown it: in steps, so
    /// that a window being sized does not ask for one a frame.
    pub fn ready(&mut self, ui: &mut Ui, device: &wgpu::Device) {
        const STEP: u32 = 512;
        let (Some(format), Some((_, size))) = (self.format, self.at) else { return };
        if self.target.as_ref().is_some_and(|t| t.layer == ui.serial() && t.size.0 >= size.0 && t.size.1 >= size.1) {
            return;
        }
        let most = device.limits().max_texture_dimension_2d;
        let had = self.target.take().map_or((0, 0), |t| t.size);
        let size = (size.0.max(had.0).next_multiple_of(STEP).min(most), size.1.max(had.1).next_multiple_of(STEP).min(most));
        let (tex, view) = ui.add_target(device, size, format);
        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("map window depth"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: render::DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        self.target = Some(Target { view, depth: depth.create_view(&Default::default()), size, layer: ui.serial(), tex });
    }
}

impl Map {
    /// Find a Place's pick (`extras::finder`): world `world`'s waypoint put at
    /// `at`, as a click on the map puts it, and the map brought to it while
    /// that world's map is up.
    pub fn put_waypoint(&mut self, world: i32, at: [f32; 2]) {
        self.set_waypoint(world, Some(at));
        self.world_next = !(self.open || self.stone.on);
        if (self.open || self.stone.on) && self.world.as_ref().is_some_and(|w| w.index == world) {
            self.leave_dungeon();
            self.follow = false;
            let v = self.view.get_or_insert(View { center: at, scale: places::TOWN_SCALE });
            v.center = at;
            let view = self.view;
            if let Some(w) = self.world.as_mut() {
                w.view = view;
            }
        }
    }

    /// The map just opened as a page (`show`, `resume`) taken for the window: the page
    /// is down again, the map as it was opened.
    pub fn to_window(&mut self) {
        self.open = false;
        self.stone.on = true;
    }

    /// The window put away: what the page lets go of as it closes.
    pub fn close_window(&mut self) {
        (self.stone.on, self.stone.at, self.stone.pointer, self.stone.held) = (false, None, None, None);
        self.close();
    }

    /// `f` done as with the map up.
    fn at_work<R>(&mut self, f: impl FnOnce(&mut Map) -> R) -> R {
        let was = std::mem::replace(&mut self.open, true);
        let r = f(self);
        self.open = was;
        r
    }

    /// The frame (`frame`): the page's, or the window's, laid out on its own part of the
    /// screen and drawn into its picture. Before the minimap's, which has the same layers.
    pub fn stone_frame(&mut self, cx: &Context) {
        self.stone.format = Some(cx.format);
        let Some((_, size)) = self.stone.at.filter(|_| self.stone.on && !self.open) else { return self.frame(cx) };
        let part = Context { size, sticks: [0.0; 4], keyboard: true, group: cx.group.clone(), ..*cx };
        self.pointer_seen = self.stone.pointer.is_some();
        if let Some(p) = self.stone.pointer {
            self.cursor = p;
        }
        SAID.with(|s| *s.borrow_mut() = Some(Said::default()));
        self.at_work(|m| m.frame(&part));
        self.stone.said = SAID.with(|s| s.borrow_mut().take()).unwrap_or_default();
        let (Some(l), Some(t)) = (self.layers.as_ref(), self.stone.target.as_ref()) else { return };
        if t.size.0 < size.0 || t.size.1 < size.1 {
            return;
        }
        let mut enc = cx.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("map window"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &t.view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.012, g: 0.014, b: 0.020, a: 1.0 }), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &t.depth, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_viewport(0.0, 0.0, size.0 as f32, size.1 as f32, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, size.0, size.1);
            l.map.draw(cx.device, &mut pass, size);
            l.ui.draw(cx.device, &mut pass, size);
        }
        cx.queue.submit([enc.finish()]);
    }

    // ---- what is done in the window -------------------------------------------

    /// Pressed at frame point `f`: a drag's start.
    pub fn sheet_hold(&mut self, f: [f32; 2]) {
        self.stone.held = Some(f);
    }

    pub fn sheet_drag(&mut self, f: [f32; 2]) {
        let Some((from, to)) = self.stone.held.replace(f).and_then(|h| Some((self.stone.pixel(h)?, self.stone.pixel(f)?))) else { return };
        self.at_work(|m| m.drag([to[0] - from[0], to[1] - from[1]]));
    }

    /// Clicked at frame point `f`: a waypoint put or taken away, as on the page.
    pub fn sheet_click(&mut self, f: [f32; 2]) -> bool {
        let Some(s) = self.stone.pixel(f) else { return false };
        self.at_work(|m| m.click(s, false))
    }

    /// The wheel over frame point `f`: nearer or farther about it; about the player's own
    /// place while the map goes with them.
    pub fn sheet_wheel(&mut self, f: Option<[f32; 2]>, lines: f32) {
        let at = f.and_then(|f| self.stone.pixel(f)).filter(|_| !self.follow);
        self.at_work(|m| m.wheel(lines, at));
    }

    /// The player's place again, and the map going with them.
    pub fn sheet_here(&mut self) {
        self.at_work(|m| {
            m.unpick();
            m.world_view();
            m.follow = true;
        });
    }

    pub fn sheet_markers(&mut self) {
        self.toggle_markers();
    }

    pub fn sheet_towns(&mut self) {
        self.toggle_towns();
    }

    /// The quest marks shown or not; false where there is a list of them to choose from.
    pub fn sheet_quests(&mut self) -> bool {
        let list = self.quest_filters && crate::settings::quest_helper();
        if !list {
            self.toggle_quests();
        }
        !list
    }

    pub fn has_quest_list(&self) -> bool {
        self.quest_filters && crate::settings::quest_helper()
    }

    pub fn sheet_quest_row(&mut self, i: usize) {
        self.take_quest_row(i);
    }

    pub fn sheet_place(&mut self, i: usize) {
        self.at_work(|m| m.take_place(i));
    }

    /// The place the player looks at, for the community's list (`suggest`).
    pub fn sheet_suggest(&mut self) {
        self.pointer_seen = false;
        self.at_work(|m| m.suggest());
    }

    /// The world shown: its number, and whether it is the player's.
    pub fn sheet_world(&self) -> Option<(i32, bool)> {
        Some((self.shown_index()?, self.shown.is_none()))
    }

    /// This world's waypoint, if there is one, taken away.
    pub fn sheet_clear(&mut self) {
        if let Some(w) = self.world.as_ref().map(|w| w.index) {
            self.set_waypoint(w, None);
        }
    }

    /// The view, and it so many steps farther, for a test.
    #[cfg(test)]
    pub fn view_for_test(&self) -> View {
        self.view.expect("a view")
    }

    #[cfg(test)]
    pub fn zoom_for_test(&mut self, steps: i32) {
        (self.town, self.town_back, self.view) = (None, None, None);
        self.steps += steps;
    }
}

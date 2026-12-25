//! The player as others see it, standing in the character window: the body the
//! world has with its armour, its weapons and its cape, turned by dragging it.
//! Drawn into a picture of its own while that window is up, then laid in the
//! window as any picture is.

use crate::play::Gpu;
use crate::pregame::figure::Figure;
use render::wgpu;

/// Texels to a point of the window at its own size, and so the picture's: twice
/// what a large screen shows, which smooths its edges.
const FINE: f32 = 5.0;

type Key = (u32, vi::cust::Look, Option<net::raceopts::Look>, [u32; 3]);

#[derive(Default)]
pub struct Portrait {
    figure: Option<Figure>,
    key: Option<Key>,
    height: f32,
    views: Option<(wgpu::TextureView, wgpu::TextureView)>,
    /// the picture's place in the 2D layer, and the layer it is in
    tex: Option<(u64, usize)>,
    /// something is drawn in it
    pub ready: bool,
}

pub struct Wearing {
    pub key: Key,
    pub cape: Option<net::cape::Cape>,
}

impl Portrait {
    /// Let go: the window is closed.
    pub fn rest(&mut self) {
        (self.figure, self.key, self.ready) = (None, None, false);
    }

    pub fn texture(&self) -> Option<usize> {
        self.tex.filter(|_| self.ready).map(|t| t.1)
    }

    /// `w` drawn as it stands at `now`, turned `turn` round.
    pub fn frame(&mut self, lib: &esf::Library, g: &mut Gpu, w: Wearing, turn: f32, now: i64, step: bool) {
        let size = super::doll::BODY.map(|v| (v * FINE) as u32);
        let format = g.renderer.format();
        let Some(ui) = g.renderer.ui.as_mut() else { return };
        if self.tex.map(|t| t.0) != Some(ui.serial()) {
            let (tex, view) = ui.add_target(g.device, size.into(), format);
            let depth = g.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("portrait depth"),
                size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: render::DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.views = Some((view, depth.create_view(&Default::default())));
            self.tex = Some((ui.serial(), tex));
            // another graphics card's, or the same one's made again: the body too
            (self.ready, self.figure, self.key) = (false, None, None);
        }
        if self.key.as_ref() != Some(&w.key) {
            let (model, look, race, items) = w.key.clone();
            // an art still coming in is asked for again, the one there left up
            if let Some(f) = Figure::new_dressed(lib, g, model, look, race, items, [0.0; 3], [0.0; 3], now) {
                self.figure = Some(f);
                self.key = Some(w.key);
                self.height = crate::pregame::figure::sprite_height(lib, model).unwrap_or(1.8);
            }
        }
        let Some(figure) = self.figure.as_mut() else { return };
        let turned = figure.hpr[0] != turn;
        figure.hpr[0] = turn;
        let rebuilt = figure.refresh(lib, g, now);
        figure.wear_cape(lib, g, w.cape);
        if !(step || rebuilt || turned) && self.ready {
            return;
        }
        figure.pose(g, now);
        let Some((color, depth)) = self.views.as_ref() else { return };
        // the whole of it, feet to helm, a little from above
        let h = (self.height * figure.scale).max(0.5);
        let eye = glam::Vec3::new(0.0, h * 0.74, h * 2.22);
        let at = glam::Vec3::new(0.0, h * 0.545, 0.0);
        let view = glam::camera::rh::view::look_at_mat4(eye, at, glam::Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(33.0_f32.to_radians(), size[0] as f32 / size[1] as f32, 0.01, 100.0);
        let mut camera = render::View::daylight(proj * view);
        camera.eye = eye;
        // from over the watcher's shoulder, a little warm
        camera.sun_dir = glam::Vec3::new(0.45, -0.75, -0.62);
        camera.sun = glam::Vec3::new(0.74, 0.70, 0.62);
        camera.ambient = glam::Vec3::new(0.44, 0.44, 0.47);
        let models: Vec<_> = figure.models().map(render::Draw::Model).collect();
        let mut enc = g.device.create_command_encoder(&Default::default());
        enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("portrait"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.200, g: 0.190, b: 0.172, a: 1.0 }), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        g.renderer.draw_viewport(g.queue, &mut enc, color, depth, &camera, &models, [0, 0, size[0], size[1]]);
        g.queue.submit([enc.finish()]);
        self.ready = true;
    }
}

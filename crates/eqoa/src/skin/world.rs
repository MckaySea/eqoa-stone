//! The skin's world markers: brackets round the target and the hovered
//! creature, a small health bar over the target, and a hover card at the
//! pointer. Drawn over the HUD in frame pixels (cut only to the target), as
//! what floats over it is.

use super::paint::{self, raw};
use crate::extras::temper::Temper;
use crate::play::Play;
use crate::walker::Walker;
use glam::Mat4;
use render::ui::{frame_from_ndc, frame_from_window, Ui};

/// A world point through `view_proj`, in frame pixels; None behind the camera.
fn project(view_proj: Mat4, size: (u32, u32), p: [f32; 3]) -> Option<[f32; 2]> {
    let h = view_proj * glam::Vec4::new(p[0], p[1], p[2], 1.0);
    if h.w <= 0.0 {
        return None;
    }
    Some(frame_from_ndc(size, [h.x / h.w, h.y / h.w]))
}

/// The brackets' rectangle round a creature standing at `pos`: its feet and a
/// point 2.3 units up, a little wider than its height.
pub fn bracket_rect(view_proj: Mat4, size: (u32, u32), pos: [f32; 3]) -> Option<[f32; 4]> {
    let a = project(view_proj, size, pos)?;
    let b = project(view_proj, size, [pos[0], pos[1] + 2.3, pos[2]])?;
    let (top, bottom) = (a[1].min(b[1]) - 2.0, a[1].max(b[1]) + 2.0);
    let cx = (a[0] + b[0]) * 0.5;
    let half = ((bottom - top) * 0.32).clamp(8.0, 52.0);
    Some([cx - half, top, cx + half, bottom])
}

/// The hovered creature's card: name, level, distance, health bar and what
/// the mouse buttons do. `x`/`y` are the pointer's frame point; the card
/// flips to the pointer's left or above near the frame's edges.
#[allow(clippy::too_many_arguments)]
fn hover_card(out: &mut Vec<render::ui::Quad>, ui: &Ui, font: usize, white: usize, e: &net::entity::Entity, pointer: [f32; 2], self_pos: [f32; 3], target: bool, temper: Option<Temper>) {
    let Some(c) = e.creature.as_ref() else { return };
    let kind = if e.p18 & 2 != 0 || e.p19 == 0 {
        3
    } else {
        match c.p256 {
            2 => 0,
            3 => 1,
            _ => 2,
        }
    };
    let kind_name = ["Player", "Pet", "NPC", "Corpse"][kind];
    let accent = if target {
        paint::GOLD
    } else {
        match kind {
            0 => [0.52, 0.76, 1.0, 1.0],
            1 => [0.5, 0.9, 0.82, 1.0],
            2 => [1.0, 0.82, 0.48, 1.0],
            _ => paint::DIM,
        }
    };
    let name = c.name.trim();
    let dist = ((e.actor_pos[0] - self_pos[0]).powi(2) + (e.actor_pos[1] - self_pos[1]).powi(2) + (e.actor_pos[2] - self_pos[2]).powi(2)).sqrt();
    let tag = target.then_some("TARGET");
    let (w, h) = (178.0, 56.0);
    let mut x = pointer[0] + 14.0;
    let mut y = pointer[1] + 14.0;
    if x + w > 636.0 {
        x = (pointer[0] - w - 10.0).max(4.0);
    }
    if y + h > 444.0 {
        y = (pointer[1] - h - 10.0).max(4.0);
    }
    raw::panel(out, white, x, y, w, h);
    raw::stripe(out, white, x, y, h, accent);
    let right = super::unit::hover_right(c.level as i32, dist);
    let rw = paint::width(ui, font, 0.68, &right);
    let shown = paint::fit(ui, font, 0.86, name, w - 18.0 - rw);
    raw::text(out, ui, font, x + 9.0, y + 3.0, 0.86, accent, &shown);
    raw::text_right(out, ui, font, x + w - 7.0, y + 4.2, 0.68, paint::DIM, &right);
    let pct = format!("{}%", crate::hud::health_percent(e.p19));
    raw::bar(out, white, x + 9.0, y + 21.0, w - 18.0, 13.0, e.p19 as f32 / 255.0, if kind == 3 { paint::DIM } else { paint::FOE });
    raw::bar_text(out, ui, font, x + 9.0, y + 21.0, w - 18.0, 13.0, 0.6, paint::WHITE, &pct);
    let left = match tag {
        Some(t) => format!("{t}  {kind_name}"),
        None => kind_name.to_string(),
    };
    // whether it attacks who comes near; one it can be asked of, how to know
    let (left, ink) = match temper {
        Some(t) => (t.word().to_string(), t.color()),
        None if kind == 2 && !target && c.npc_flags & 0x80 == 0 => ("Click to see if it attacks".to_string(), paint::DIM),
        None => (left, paint::WHITE),
    };
    let hint = match kind {
        3 => "Right-click: loot",
        2 => "Right-click: talk",
        _ => "Right-click: inspect",
    };
    raw::text(out, ui, font, x + 9.0, y + 39.0, 0.64, ink, &left);
    let hw = paint::width(ui, font, 0.58, hint);
    if paint::width(ui, font, 0.64, &left) + hw + 12.0 < w - 12.0 {
        raw::text_right(out, ui, font, x + w - 7.0, y + 39.8, 0.58, paint::DIM, hint);
    }
}

/// The world markers hook (called from `Play::hud` over the HUD's quads):
/// the target's gold brackets and health bar, and the hovered creature's
/// brackets and card. Nothing while the map covers the world or the UI is
/// hidden.
pub fn world(play: &mut Play, walker: &Walker, ui: &mut Ui, view_proj: Mat4, size: (u32, u32)) {
    if !crate::settings::pc_mode() || play.map.open || crate::hideui::hidden() {
        return;
    }
    let Some((_, assets, _)) = play.hud.as_ref() else { return };
    let (Some(font), Some(white)) = (assets.font, assets.white) else { return };
    let raw_ptr = play.pointer;
    let pointer = raw_ptr.map(|(x, y)| frame_from_window(size, [x as f32, y as f32]));
    let on_world = raw_ptr.is_some_and(|at| play.mouse_binds_at(at, size));
    let over_hud = pointer.is_some_and(|p| crate::hudlayout::drawn_all().into_iter().any(|(_, r)| paint::inside(r, p)));
    let pointer_view = play.pointer_view;
    let hover_id = raw_ptr.zip(pointer_view).filter(|_| on_world && !over_hud).and_then(|(at, (vp, sz))| play.creature_at(at, sz, vp));
    let me = play.session.self_id.map(|s| s as u32);
    let world = play.player.world;
    let target_id = play.target;
    let slots = &play.entities.slots;
    let find = |id: u32| slots.iter().flatten().find(|e| e.id == id && e.world as i64 == world && e.creature.is_some());
    let target = find(target_id).filter(|e| Some(e.id) != me);
    let mut out: Vec<render::ui::Quad> = Vec::new();
    if let Some(e) = target {
        if let Some(r) = bracket_rect(view_proj, size, e.actor_pos) {
            raw::brackets(&mut out, white, r, 6.0, 1.6, paint::GOLD);
            let cx = (r[0] + r[2]) * 0.5;
            let (bw, bh) = (46.0, 4.0);
            raw::bar(&mut out, white, cx - bw / 2.0, r[1] - 7.0, bw, bh, e.p19 as f32 / 255.0, if e.p19 == 0 { paint::DIM } else { paint::FOE });
        }
    }
    // the ally (`allyplay`), marked beside the target
    if let Some(e) = play.ally_id().filter(|&id| Some(id) != me && id != target_id).and_then(find)
        && let Some(r) = bracket_rect(view_proj, size, e.actor_pos)
    {
        raw::brackets(&mut out, white, r, 6.0, 1.6, paint::FRIEND);
    }
    let self_pos = walker.cam.walk.phys.smooth_location().to_array();
    if let (Some(p), Some(e)) = (pointer, hover_id.and_then(find)) {
        let target_id = target.map(|t| t.id);
        if Some(e.id) != target_id && Some(e.id) != me {
            if let Some(r) = bracket_rect(view_proj, size, e.actor_pos) {
                raw::brackets(&mut out, white, r, 5.0, 1.4, paint::HOVER);
            }
        }
        hover_card(&mut out, ui, font, white, e, p, self_pos, Some(e.id) == target_id, play.temper(e));
    }
    ui.quads.extend(out);
}

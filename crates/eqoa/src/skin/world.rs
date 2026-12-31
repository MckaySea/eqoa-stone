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

/// The hover card's own size, before its scale.
const CARD: [f32; 2] = [178.0, 58.5];

/// The card's scale on a window of `size` at `percent` (Hover Card Size). The frame
/// grows with the window, and the card with it took as much of a large screen as of a
/// small one: at 100 it grows with the screen, but slower, and its small print is never
/// under what can be read.
pub fn card_scale(size: (u32, u32), percent: u8) -> f32 {
    let a_pixel = frame_from_window(size, [0.0, 1.0])[1] - frame_from_window(size, [0.0, 0.0])[1];
    let pixels = 1.0 / a_pixel.max(1e-4);
    let fitted = 0.68 * (1080.0 / size.1.max(1) as f32).powf(0.35);
    fitted.max(1.4 / pixels).min(1.0) * percent as f32 / 100.0
}

/// Where a card of scale `k` has its corner: below and right of the pointer, on its
/// other side where the window ends.
pub fn card_at(size: (u32, u32), pointer: [f32; 2], k: f32) -> [f32; 2] {
    let (least, most) = (frame_from_window(size, [0.0, 0.0]), frame_from_window(size, [size.0 as f32, size.1 as f32]));
    let off = 6.0 + 8.0 * k;
    std::array::from_fn(|i| {
        let long = CARD[i] * k;
        let after = pointer[i] + off;
        let at = if after + long > most[i] - 4.0 { pointer[i] - long - off * 0.7 } else { after };
        at.min(most[i] - long - 4.0).max(least[i] + 4.0)
    })
}

/// The hovered creature's card: name, level, distance, health bar and what
/// the mouse buttons do, at its own size with its corner at 0, 0 (`card_at`
/// and `card_scale` put it by the pointer).
#[allow(clippy::too_many_arguments)]
fn hover_card(out: &mut Vec<render::ui::Quad>, ui: &Ui, font: usize, white: usize, e: &net::entity::Entity, self_pos: [f32; 3], target: bool, temper: Option<Temper>, class: Option<String>) {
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
    let ([w, h], x, y) = (CARD, 0.0, 0.0);
    raw::panel(out, white, x, y, w, h);
    raw::stripe(out, white, x, y, h, accent);
    let right = super::unit::hover_right(c.level as i32, dist);
    let rw = paint::width(ui, font, 0.68, &right);
    let shown = paint::fit(ui, font, 0.86, name, w - 18.0 - rw);
    raw::text(out, ui, font, x + 9.0, y + 3.0, 0.86, accent, &shown);
    raw::text_right(out, ui, font, x + w - 7.0, y + 4.2, 0.68, paint::DIM, &right);
    let pct = format!("{}%", crate::hud::health_percent(e.p19));
    raw::bar(out, white, x + 9.0, y + 23.5, w - 18.0, 13.0, e.p19 as f32 / 255.0, if kind == 3 { paint::DIM } else { paint::FOE });
    raw::bar_text(out, ui, font, x + 9.0, y + 23.5, w - 18.0, 13.0, 0.6, paint::WHITE, &pct);
    // a player by their class, and so a mercenary
    let class = class.filter(|_| kind != 3);
    let known = class.is_some();
    let kind_name = class.unwrap_or_else(|| kind_name.to_string());
    let left = match tag {
        Some(t) => format!("{t}  {kind_name}"),
        None => kind_name,
    };
    // whether it attacks who comes near; one it can be asked of, how to know
    let (left, ink) = match temper {
        Some(t) => (t.word().to_string(), t.color()),
        None if kind == 2 && !known && !target && c.npc_flags & 0x80 == 0 => ("Click to see if it attacks".to_string(), paint::DIM),
        None => (left, paint::WHITE),
    };
    let hint = match kind {
        3 => "Right-click: loot",
        2 => "Right-click: talk",
        _ => "Right-click: inspect",
    };
    raw::text(out, ui, font, x + 9.0, y + 41.5, 0.64, ink, &left);
    let hw = paint::width(ui, font, 0.58, hint);
    if paint::width(ui, font, 0.64, &left) + hw + 12.0 < w - 12.0 {
        raw::text_right(out, ui, font, x + w - 7.0, y + 42.3, 0.58, paint::DIM, hint);
    }
}

/// The world markers hook (called from `Play::hud` once the HUD is drawn):
/// the target's gold brackets and health bar and the hovered creature's
/// brackets, which are the world's and lie under every window and piece of the
/// HUD, and the hovered creature's card over them. Nothing while the map covers
/// the world or the UI is hidden.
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
            if crate::settings::client().target_box {
                raw::brackets(&mut out, white, r, 6.0, 1.6, paint::GOLD);
            }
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
        let mut card = Vec::new();
        hover_card(&mut card, ui, font, white, e, self_pos, Some(e.id) == target_id, play.temper(e), play.class_shown(e));
        let k = card_scale(size, crate::settings::client().hover_card);
        let at = card_at(size, p, k);
        for q in &mut card {
            q.pos = q.pos.map(|c| [at[0] + c[0] * k, at[1] + c[1] * k]);
        }
        ui.quads.extend(card);
    }
    ui.under(out);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fitted, the card takes less of a larger screen and is still more pixels there, and
    /// at any size of either it is whole on the window, never under the pointer.
    #[test]
    fn the_card_fits_the_screen() {
        let wide = |s: (u32, u32), p| card_scale(s, p) * CARD[0] * s.1 as f32 / 448.0;
        let screens = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440), (3440, 1440), (3840, 2160)];
        for w in screens.windows(2).filter(|w| w[0].1 != w[1].1) {
            assert!(wide(w[0], 100) < wide(w[1], 100) && wide(w[0], 100) / w[0].1 as f32 > wide(w[1], 100) / w[1].1 as f32, "{w:?}");
        }
        assert!((wide((1920, 1080), 200) / wide((1920, 1080), 50) - 4.0).abs() < 0.01);
        for s in screens.into_iter().chain([(640, 448), (800, 1200)]) {
            for p in [50, 100, 200] {
                let k = card_scale(s, p);
                for at in [[0, 0], [s.0 / 2, s.1 / 2], [s.0 - 1, 0], [0, s.1 - 1], [s.0 - 1, s.1 - 1]] {
                    let f = frame_from_window(s, [at[0] as f32, at[1] as f32]);
                    let c = card_at(s, f, k);
                    let end = [c[0] + CARD[0] * k, c[1] + CARD[1] * k];
                    let (a, b) = (frame_from_window(s, [0.0, 0.0]), frame_from_window(s, [s.0 as f32, s.1 as f32]));
                    assert!(c[0] >= a[0] && c[1] >= a[1] && end[0] <= b[0] && end[1] <= b[1], "{s:?} {p}% {at:?}: {c:?}");
                    assert!(f[0] < c[0] || f[0] > end[0] || f[1] < c[1] || f[1] > end[1], "{s:?} {p}% {at:?}: under the pointer");
                }
            }
        }
    }
}

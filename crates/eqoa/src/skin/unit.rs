//! The modern unit frames, in the HUD's own 640x448 frame pixels: the
//! player's compass plate and unit frame, the target frame, the group's rows
//! and the pet's row. Each replaces its stock PS2 counterpart in the PC
//! interface (`settings::pc_mode`); the Controller interface and any frame
//! drawn without the disc's font/white texture stay stock.

use super::paint::*;
use crate::extras::temper::Temper;
use crate::extras::vitals::{Whose, trail};
use crate::hud::{Hud, HudState, Pick, TARGET_AT};
use crate::ui::{icon_id, UiRaster};
use render::ui::Quad;
use std::sync::Mutex;

/// The colour of the target's face (`target_info`: 0 the angriest, 6 an ally), as the
/// game's own box draws it: red for one that attacks, white, and green for a friend; gold
/// while the server has not said.
pub fn con_color(info: Option<u8>) -> [f32; 4] {
    info.map_or(GOLD, |f| Temper::of(f, None).color())
}

/// A bar's reading: the actual numbers and the whole percent, the values
/// kept inside the bar's range.
pub(super) fn value_label(cur: i32, max: i32) -> String {
    if max <= 0 {
        return "0 / 0".to_string();
    }
    let cur = cur.clamp(0, max);
    let pct = ((cur as f64 * 100.0 / max as f64).round() as i32).clamp(0, 100);
    format!("{cur} / {max}  {pct}%")
}

/// The experience bar's label: the level's progress to a tenth of a percent.
pub(super) fn exp_label(v: f32) -> String {
    let pct = if v.is_finite() { (v.clamp(0.0, 1.0) * 1000.0).round() / 10.0 } else { 0.0 };
    format!("XP {pct:.1}%")
}

/// The hover card's right-hand label: the level, when the server gave one,
/// and the distance.
pub(super) fn hover_right(level: i32, dist: f32) -> String {
    if level > 0 {
        format!("Lv {level}  {dist:.0}m")
    } else {
        format!("{dist:.0}m")
    }
}

/// The player's frame's height: the name's own line, the foot of a g and a p in it, over
/// the three bars.
const PLAYER_H: f32 = 67.0;

/// The player frame: a compact compass plate at the stock compass's place and
/// a unit frame beside it (name, level, health, power, experience). The bars
/// carry their readings centred in them: health and power as the stat
/// channel's actual numbers with their percent, the experience bar as its
/// progress to the next level.
pub fn player(hud: &mut Hud, r: &mut UiRaster, s: &HudState) -> bool {
    if !crate::settings::pc_mode() {
        return false;
    }
    let Some((font, white, _)) = fonts(r) else { return false };
    // the class's emblem is in the compass's place while that is elsewhere
    // (`skin::compass`), and with no emblem the bars are
    let in_frame = compass_in_frame(s);
    let bare = !in_frame && crate::settings::client().emblems == crate::settings::Emblems::Off;
    crate::hudlayout::set_bare(bare);
    let x = if bare { 12.0 } else { 62.0 };
    hud.note(r, [10, 13, x as i32 + 140, 83], Pick::Me);
    if in_frame {
        crate::hudlayout::compass_rides(None);
        compass(hud, r, s, white, false);
    } else if !bare {
        emblem(r, white, s.self_class);
    }
    let (y, w, h) = (14.0, 138.0, PLAYER_H);
    panel(r, white, x, y, w, h);
    if s.ally.is_some() && s.ally == s.self_id {
        rim(r, white, x, y, w, h, super::paint::FRIEND);
    }
    let name = s.self_name.trim();
    let lvl = format!("Lv {}", s.level);
    let lw = width(&r.ui, font, 0.78, &lvl);
    let face = name_face(r, font);
    if !name.is_empty() {
        let shown = fit(&r.ui, face, 0.86, name, w - 16.0 - lw);
        if super::stone::on() {
            super::paint::name(r, x + 8.0, y + 2.7, 0.84, GOLD, &shown);
        } else {
            text(r, font, x + 7.0, y + 2.5, 0.86, WHITE, &shown);
        }
    }
    text_right(r, font, x + w - 8.0, y + 4.2, 0.74, if super::stone::on() { WHITE } else { GOLD }, &lvl);
    let (bx, bw) = (x + 7.0, w - 14.0);
    // health: the stat channel's numbers when they have arrived (`skin`),
    // else the entity's health of 255 as the stock gauge reads it
    let (hp_frac, hp_label) = if s.self_max_hp > 0 {
        let cur = s.self_health.clamp(0, s.self_max_hp);
        (cur as f32 / s.self_max_hp as f32, value_label(cur, s.self_max_hp))
    } else {
        let hp = s.self_hp.clamp(0, 255) as u8;
        (hp as f32 / 255.0, format!("{}%", crate::hud::health_percent(hp)))
    };
    bar_trail(r, white, bx, y + 23.4, bw, 13.4, hp_frac, trail(Whose::Me, hp_frac, s.time_ms), super::stone::health(HP));
    bar_text(r, font, bx, y + 23.4, bw, 13.4, 0.62, WHITE, &hp_label);
    let mf = if s.max_power > 0 { s.power.clamp(0, s.max_power) as f32 / s.max_power as f32 } else { 0.0 };
    bar(r, white, bx, y + 38.6, bw, 12.0, mf, MP);
    let ptxt = value_label(s.power, s.max_power);
    bar_text(r, font, bx, y + 38.6, bw, 12.0, 0.58, WHITE, &ptxt);
    let (v, _) = crate::hud::exp_gauges(s.level, s.exp);
    bar(r, white, bx, y + 52.2, bw, 9.4, v, XP);
    bar_text(r, font, bx, y + 52.2, bw, 9.4, 0.5, WHITE, &exp_label(v));
    true
}

/// A class's emblem in the frame beside the player's, off the UI's sheet
/// (`startmenu::class_emblem`).
fn emblem(r: &mut UiRaster, white: usize, class: Option<i32>) {
    let (x, y, w, h) = (12.0, 14.0, 47.0, PLAYER_H);
    panel(r, white, x, y, w, h);
    if let Some(at) = class.and_then(class_emblem) {
        crest(r, at, [x + w / 2.0, y + h / 2.0], [w - 7.0, h - 12.0]);
    }
}

/// Where a class's emblem is on the UI's sheet (texels x, y, w, h).
pub(crate) fn class_emblem(class: i32) -> Option<[f32; 4]> {
    // warrior, ranger, paladin, shadowknight, monk, bard, rogue, druid,
    // shaman, cleric, magician, necromancer, enchanter, wizard, alchemist
    Some(match class {
        0 => [371.0, 284.0, 67.0, 42.0],
        1 => [323.0, 239.0, 90.0, 45.0],
        2 => [381.0, 198.0, 69.0, 40.0],
        3 => [421.0, 243.0, 80.0, 40.0],
        4 => [455.0, 152.0, 49.0, 43.0],
        5 => [321.0, 108.0, 64.0, 42.0],
        6 => [453.0, 195.0, 56.0, 43.0],
        7 => [450.0, 109.0, 47.0, 40.0],
        8 => [323.0, 286.0, 45.0, 39.0],
        9 => [392.0, 109.0, 54.0, 40.0],
        10 => [381.0, 152.0, 69.0, 43.0],
        11 => [323.0, 198.0, 54.0, 41.0],
        12 => [326.0, 151.0, 50.0, 44.0],
        13 => [440.0, 284.0, 72.0, 41.0],
        _ => return None,
    })
}

/// The sheet's texels `t` centred on `c`, as large as `most` lets them be.
pub(crate) fn crest(r: &mut UiRaster, t: [f32; 4], c: [f32; 2], most: [f32; 2]) {
    let Some(tex) = r.assets.surface(icon_id("sheet1")) else { return };
    let k = (most[0] / t[2]).min(most[1] / t[3]);
    let (w, h) = (t[2] * k, t[3] * k);
    let (x, y) = (c[0] - w / 2.0, c[1] - h / 2.0);
    let (u0, v0, u1, v1) = (t[0] / 512.0, t[1] / 512.0, (t[0] + t[2]) / 512.0, (t[1] + t[3]) / 512.0);
    r.ui.push(Quad { tex, blend: 3, pos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], color: [1.0; 4], clip: None });
}

/// Whether the compass rides on the minimap's corner while it has no place of its own: in
/// either theme, with a minimap to ride on.
pub(super) fn compass_on_map(s: &HudState) -> bool {
    s.minimap && s.self_class.is_some()
}

/// Whether it is in the player's frame.
pub(super) fn compass_in_frame(s: &HudState) -> bool {
    !compass_on_map(s) && (s.self_class.is_none() || !crate::hudlayout::placed(crate::hudlayout::Piece::Compass))
}

/// The compass, the piece of the HUD it is: as large as its plate whichever way the rose is
/// turned. `alone` it is a dial in a rim of its own, else on a plate beside the player's bars.
pub(super) fn compass(hud: &mut Hud, r: &mut UiRaster, s: &HudState, white: usize, alone: bool) {
    use crate::hudlayout::{self as layout, Piece};
    let m = layout::begin(r.ui, Piece::Compass);
    // (its quads are not what it covers: the rose's corners go round)
    let m = layout::seal(r.ui, m);
    let (a, z) = (r.ui.placed([PLATE[0], PLATE[1]]), r.ui.placed([PLATE[0] + PLATE[2], PLATE[1] + PLATE[3]]));
    layout::note(Piece::Compass, [a[0], a[1], z[0], z[1]], r.ui.shift);
    dial(hud, r, s, white, alone);
    layout::end(r.ui, m);
}

/// The compass's plate (x, y, w, h), its middle `hudlayout::COMPASS`.
const PLATE: [f32; 4] = [12.0, 16.0, 46.0, 46.0];
/// How far out the rose is drawn in its rim: the game's picture of it, a little smaller, so
/// that its ragged edge is under the rim and its letters are not.
const ROSE: f32 = 21.5;

/// The rim round the dial by itself, of the minimap's stone, or slate: under the rose what
/// is outside it (`over` false), then over the rose's edge the lip it lies in.
fn dial_rim(r: &mut UiRaster, white: usize, over: bool) {
    let [x, y, w, h] = PLATE;
    let c = [x + w / 2.0, y + h / 2.0];
    let (edge, rim, lit) = if super::stone::on() {
        ([0.03, 0.028, 0.024, 1.0], [0.40, 0.395, 0.38, 1.0], [0.60, 0.59, 0.56, 1.0])
    } else {
        ([0.02, 0.025, 0.04, 1.0], [0.20, 0.235, 0.33, 1.0], [0.36, 0.41, 0.52, 1.0])
    };
    if !over {
        // (the last the rose's own ground, where its edge is ragged)
        for (out, color) in [(23.4, edge), (23.0, lit), (22.6, rim), (21.3, [0.70, 0.67, 0.60, 1.0])] {
            shape(r, white, super::shape::Shape::Round, [c[0] - out, c[1] - out, 2.0 * out, 2.0 * out], out, color);
        }
        return;
    }
    const PARTS: usize = 64;
    for (from, to, color) in [(20.65, 21.15, edge), (21.1, 22.2, rim)] {
        for k in 0..PARTS {
            let lies = |k: usize, out: f32| {
                let (sn, cs) = (k as f32 * std::f32::consts::TAU / PARTS as f32).sin_cos();
                [c[0] + out * cs, c[1] + out * sn]
            };
            let pos = [lies(k, from), lies(k + 1, from), lies(k + 1, to), lies(k, to)];
            r.ui.push(Quad { tex: white, blend: 3, pos, uv: [[0.5, 0.5]; 4], color, clip: None });
        }
    }
}

/// The compass's rose and the group's patches, waypoints and duel mark round its rim, in
/// the style of the stock wheel frame's compass.
fn dial(hud: &mut Hud, r: &mut UiRaster, s: &HudState, white: usize, alone: bool) {
    let [x, y, w, h] = PLATE;
    if alone {
        shape(r, white, super::shape::Shape::Soft, [x - 3.0, y - 1.0, w + 6.0, h + 8.0], 24.0, [0.0, 0.0, SHADE, 0.75]);
        dial_rim(r, white, false);
    } else {
        panel(r, white, x, y, w, h);
    }
    if !s.has_self {
        return;
    }
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    if let Some(tex) = r.assets.surface(icon_id("sheet1")) {
        let a = s.heading + std::f32::consts::PI;
        let (sn, cs) = (a.sin(), a.cos());
        let at = |dx: f32, dy: f32| [dx * cs - dy * sn + cx, dx * sn + dy * cs + cy];
        let (u0, v0, u1, v1) = match hud.region {
            2 => (0.775_390_6, 0.861_328_1, 0.859_375, 0.945_312_5),
            3 => (0.863_281_25, 0.861_328_1, 0.947_265_6, 0.945_312_5),
            _ => (0.046_875, 0.474_609_4, 0.130_859_4, 0.558_593_75),
        };
        let k = if alone { ROSE } else { 22.0 };
        let out = [at(-k, k), at(-k, -k), at(k, -k), at(k, k)];
        r.ui.push(Quad { tex, blend: 0, pos: out, uv: [[u0, v1], [u0, v0], [u1, v0], [u1, v1]], color: [1.0; 4], clip: None });
        if alone {
            dial_rim(r, white, true);
        }
    }
    let point = |d: [f32; 3]| -> [f32; 2] {
        use std::f32::consts::PI;
        let h = d[0].atan2(d[2]);
        let mut a = h;
        if a - s.heading > PI {
            a -= 2.0 * PI;
        }
        if a - s.heading < -PI {
            a += 2.0 * PI;
        }
        a -= s.heading;
        [cx - a.sin() * 18.0, cy - a.cos() * 18.0]
    };
    let dot = |r: &mut UiRaster, p: [f32; 2], color: [f32; 4]| {
        shape(r, white, super::shape::Shape::Round, [p[0] - 2.7, p[1] - 2.7, 5.4, 5.4], 2.7, [0.0, 0.0, 0.0, 0.7]);
        shape(r, white, super::shape::Shape::Round, [p[0] - 2.0, p[1] - 2.0, 4.0, 4.0], 2.0, color);
    };
    for m in &s.patches {
        if Some(m.id) == s.self_id {
            continue;
        }
        let Some(at) = m.pos else { continue };
        let d = [at[0] - s.camera[0], at[1] - s.camera[1], at[2] - s.camera[2]];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 2000.0 * 2000.0 {
            continue;
        }
        let color = match m.index {
            1 => [0.0, 1.0, 0.0, 1.0],
            2 => [0.0, 0.0, 1.0, 1.0],
            3 => [0.0, 1.0, 1.0, 1.0],
            _ => [1.0, 1.0, 0.0, 1.0],
        };
        dot(r, point(d), color);
    }
    for (wpt, color) in [(s.group_waypoint, crate::map::group_waypoint::COLOR), (s.waypoint, crate::map::WAYPOINT)] {
        if let Some(w) = wpt {
            let d = [w[0] - s.camera[0], 0.0, w[1] - s.camera[2]];
            dot(r, point(d), color);
        }
    }
    if let Some(c) = s.duel {
        let d = [c[0] - s.camera[0], 0.0, c[2] - s.camera[2]];
        dot(r, point(d), crate::duel::ORANGE);
    }
}

/// The strip under the target's frame: what the player has on the creature, each
/// `TARGET_FX` square, eight to a row, the frame's width: two rows hold a creature's
/// most (twelve, and the King's sacrifices).
const TARGET_FX: f32 = 22.0;
const TARGET_FX_ROW: usize = 8;
const TARGET_FX_GAP: f32 = 2.4;
const TARGET_FX_DOWN: f32 = 3.0;
/// The last of an effect's time, its tile told apart: cast it again.
const TARGET_FX_SOON: u32 = 5_000;
/// A harm's rim, and the rim and the time of one about to end.
const HARM_EDGE: [f32; 4] = [0.66, 0.17, 0.13, 1.0];
const HARM_SOON: [f32; 4] = [1.0, 0.36, 0.26, 1.0];

/// The strip's tiles for `n` effects under the frame `[x, y, _, h]`, left to right, then
/// down; `over` it and up where the screen ends under it.
pub(super) fn target_fx_cells([x, y, _, h]: [f32; 4], n: usize, over: bool) -> Vec<[f32; 4]> {
    let step = TARGET_FX + TARGET_FX_GAP;
    let row = |i: usize| (i / TARGET_FX_ROW) as f32 * step;
    let top = |i| if over { y - TARGET_FX_DOWN - TARGET_FX - row(i) } else { y + h + TARGET_FX_DOWN + row(i) };
    (0..n).map(|i| [x + (i % TARGET_FX_ROW) as f32 * step, top(i), TARGET_FX, TARGET_FX]).collect()
}

/// The time a harm's tile carries: to the second up to ten minutes ("45s",
/// "1:32"), as a harm is timed to be cast again, then as a buff's ("12m").
pub(super) fn target_fx_time(left_ms: u32, timers: bool) -> Option<String> {
    let t = party_buff_time(left_ms, timers)?;
    Some(if (60_000 - 999..600_000).contains(&left_ms) { crate::buffwnd::time_text(left_ms) } else { t })
}

/// What the player, their pet and their mercenaries have on the target, under its
/// frame: each its icon, its time left on it (Buff Timers) and its name and time
/// under the pointer. The Frozen King's sacrifices, everyone's to see, first.
fn target_fx(hud: &mut Hud, r: &mut UiRaster, s: &HudState, frame: [f32; 4], font: usize, white: usize) {
    let timers = crate::settings::buff_timers();
    let king = (s.sacrifice_stacks > 0).then(|| crate::hud::MemberFx { icon: crate::hud::SACRIFICE_ICON, name: format!("Sacrifice ({}/15)", s.sacrifice_stacks), left_ms: net::buffs::NO_END });
    let n = s.target_effects.len() + usize::from(king.is_some());
    // the frame stays where the player put it: at the screen's foot they go over it
    let foot = crate::hudlayout::Beyond { side: r.ui.side(), top: r.ui.top() }.screen()[3];
    let over = target_fx_cells(frame, n, false).last().is_some_and(|c| r.ui.placed([c[0], c[1] + c[3]])[1] > foot);
    let cells = target_fx_cells(frame, n, over);
    for (cell, fx) in cells.iter().zip(king.iter().chain(&s.target_effects)) {
        let [cx, cy, size, _] = *cell;
        let hovered = hud.fx_point.is_some_and(|p| {
            let (a, b) = (r.ui.placed([cx, cy]), r.ui.placed([cx + size, cy + size]));
            p[0] >= a[0] && p[0] < b[0] && p[1] >= a[1] && p[1] < b[1]
        });
        if hovered && !fx.name.is_empty() {
            hud.fx_named = Some((crate::hudlayout::Piece::Target, *cell, fx.name.clone(), fx.left_ms));
        }
        let soon = fx.left_ms <= TARGET_FX_SOON;
        // a slow beat, not a flicker
        let beat = if soon { 0.5 + 0.5 * (s.time_ms as f32 * std::f32::consts::TAU / 900.0).sin() } else { 0.0 };
        let timer = target_fx_time(fx.left_ms, timers);
        let sacrifice = king.as_ref().is_some_and(|k| std::ptr::eq(k, fx));
        let edge = if hovered || sacrifice { GOLD } else if soon { HARM_SOON } else { HARM_EDGE };
        fx_tile(r, font, white, [cx, cy, size], fx, hovered, edge, timer.as_deref(), soon.then_some(HARM_SOON));
        if soon {
            shape(r, white, super::shape::Shape::Round, [cx + 1.0, cy + 1.0, size - 2.0, size - 2.0], 2.0, [1.0, 0.24, 0.16, 0.30 * beat]);
        }
        if sacrifice {
            crate::hud::draw_icon_stacks(r, &[([cx + 1.0, cy, size - 2.0, size], s.sacrifice_stacks.to_string())]);
        }
        crate::hud::draw_effect_marks(r, std::iter::once((*cell, if sacrifice { crate::accessibility::Effect::Other } else { crate::accessibility::Effect::Debuff })));
    }
}

/// The target's frame's height: its name, its health and its temper.
pub(super) const TARGET_H: f32 = 58.0;

/// A face as the game's target box has one, round `at`, `d` across: scowling, plain or
/// smiling.
fn face(r: &mut UiRaster, white: usize, [x, y]: [f32; 2], d: f32, t: Temper) {
    use super::shape::Shape;
    let color = t.color();
    shape(r, white, Shape::Round, [x - 0.7, y - 0.7, d + 1.4, d + 1.4], d / 2.0 + 0.7, [0.0, 0.0, 0.0, 0.75]);
    shape(r, white, Shape::Round, [x, y, d, d], d / 2.0, color);
    let ink = [0.07, 0.05, 0.04, 1.0];
    let mut line = |a: [f32; 2], b: [f32; 2]| {
        let (a, b) = ([x + a[0] * d, y + a[1] * d], [x + b[0] * d, y + b[1] * d]);
        let half = 0.055 * d;
        r.ui.push(Quad { tex: white, blend: 3, pos: [[a[0], a[1] - half], [b[0], b[1] - half], [b[0], b[1] + half], [a[0], a[1] + half]], uv: [[0.5, 0.5]; 4], color: ink, clip: None });
    };
    // the mouth's middle against its ends, and the brows' slant
    let (mouth, brow) = match t {
        Temper::Aggressive | Temper::Low => (-0.10, 0.10),
        Temper::Neutral => (0.0, 0.0),
        Temper::Friendly => (0.12, 0.0),
    };
    let base = 0.71 - mouth / 2.0;
    line([0.27, base], [0.42, base + mouth]);
    line([0.42, base + mouth], [0.58, base + mouth]);
    line([0.58, base + mouth], [0.73, base]);
    if brow != 0.0 {
        line([0.20, 0.26], [0.42, 0.26 + brow]);
        line([0.80, 0.26], [0.58, 0.26 + brow]);
    }
    for ex in [0.33, 0.67] {
        let w = 0.15 * d;
        shape(r, white, Shape::Round, [x + ex * d - w / 2.0, y + 0.43 * d - w / 2.0, w, w], w / 2.0, ink);
    }
}

/// The target frame: name, level, a stripe in its temper's colour and a large health
/// bar with its percentage centred in it, whether it attacks on sight, and what the
/// player has on it under that.
pub fn target(hud: &mut Hud, r: &mut UiRaster, s: &HudState) -> bool {
    if !crate::settings::pc_mode() {
        return false;
    }
    let Some((font, white, _)) = fonts(r) else { return false };
    let Some(name) = s.target_name.as_deref() else { return true };
    let (x, y, w, h) = (TARGET_AT[0] as f32, TARGET_AT[1] as f32, 194.0, TARGET_H);
    let con = s.target_info.map_or_else(|| con_color(None), |f| Temper::of(f, s.target_con).color());
    panel(r, white, x, y, w, h);
    stripe(r, white, x, y, h, con);
    let lvl = s.target_level.map(|l| format!("Lv {l}"));
    let lw = lvl.as_deref().map_or(0.0, |l| width(&r.ui, font, 0.78, l) + 6.0);
    if super::stone::on() {
        // the con's colour in the name itself
        let shown = fit(&r.ui, name_face(r, font), 0.82, name, w - 20.0 - lw);
        super::paint::name(r, x + 9.0, y + 3.0, 0.82, if con == GOLD { WHITE } else { con }, &shown);
    } else {
        let shown = fit(&r.ui, font, 0.86, name, w - 20.0 - lw);
        text(r, font, x + 9.0, y + 2.5, 0.86, WHITE, &shown);
    }
    if let Some(l) = lvl.as_deref() {
        text_right(r, font, x + w - 9.0, y + 4.2, 0.74, GOLD, l);
    }
    let hp = s.target_hp.clamp(0, 255) as u8;
    let frac = s.target_hp as f32 / 255.0;
    bar_trail(r, white, x + 9.0, y + 24.0, w - 18.0, 13.0, frac, trail(Whose::Target(s.target), frac, s.time_ms), if hp == 0 { DIM } else { FOE });
    let pct = format!("{}%", crate::hud::health_percent(hp));
    bar_text(r, font, x + 9.0, y + 24.0, w - 18.0, 13.0, 0.62, WHITE, &pct);
    if let Some(t) = s.target_info.filter(|_| hp > 0).map(|f| Temper::of(f, s.target_con)) {
        face(r, white, [x + 9.5, y + 41.0], 9.4, t);
        text(r, font, x + 22.5, y + 38.9, 0.62, t.color(), t.word());
        text_right(r, font, x + w - 9.0, y + 39.6, 0.56, DIM, t.note());
    }
    target_fx(hud, r, s, [x, y, w, h], font, white);
    true
}

/// The party column's card: its width, its header (name, health and power)
/// and its height with the buff strip under the bars, with `PARTY_GAP`
/// between cards. Five buffed members at the stock group origin (93) end by
/// 93 + 4 * 46 + 43 = 320, clear of the chat box's top (331).
/// A pinned pet's name (`petpins`), and the height of the button that pins one.
const PIN_NAME: [f32; 4] = [0.62, 0.84, 1.0, 1.0];
const PIN_H: f32 = 16.0;
const PARTY_W: f32 = 188.0;
const PARTY_HEAD: f32 = 26.0;
const PARTY_BUFFED: f32 = 43.0;
const PARTY_GAP: f32 = 3.0;
/// The buff strip: one 15-pixel cell (a 13-pixel icon inside a dark tile with
/// a rim) every 16 pixels, starting 6 in from the card's left, between
/// the bars and the stone's own rim (3 wide). Ten cells fit the card's 174 pixels; past ten effects the strip
/// shows nine icons and a "+N" cell for the rest.
const BUFF_INSET: f32 = 6.0;
const BUFF_CELL: f32 = 15.0;
const BUFF_STEP: f32 = 16.0;
const BUFF_AT: f32 = 24.8;
const BUFF_COLUMNS: usize = 10;
const BUFF_ICON: f32 = 13.0;
const TILE: [f32; 4] = [0.026, 0.032, 0.046, 0.96];
const TILE_HOVER: [f32; 4] = [0.12, 0.145, 0.195, 0.98];
const TILE_EDGE: [f32; 4] = [0.31, 0.33, 0.38, 0.9];

/// A party card's height with one buff row, or without any buffs.
pub(super) fn party_card_h(buffs: bool) -> f32 {
    if buffs { PARTY_BUFFED } else { PARTY_HEAD }
}

/// A party card's height for `rows` rows of buff cells: the header alone
/// (26), or the buffed card (43) plus one `BUFF_STEP` for each row past
/// the first (59 for two, 75 for three).
pub(super) fn party_card_h_rows(rows: usize) -> f32 {
    if rows == 0 { PARTY_HEAD } else { party_card_h(true) + (rows - 1) as f32 * BUFF_STEP }
}

/// How many effect icons the strip shows and how many it hides behind the
/// last cell's "+N": up to ten all of them; past ten, collapsed shows nine
/// icons and the count left over, expanded shows every effect (its toggle
/// is then the "-" cell after them, which `party_buff_slots` does not
/// count).
pub(super) fn party_buff_slots(n: usize, expanded: bool) -> (usize, usize) {
    if n > BUFF_COLUMNS && !expanded { (BUFF_COLUMNS - 1, n - (BUFF_COLUMNS - 1)) } else { (n, 0) }
}

/// The rows a member's buff strip takes: none without effects, one up to ten
/// or while collapsed, and the full grid of ten to a row when expanded
/// (with the toggle cell after the last icon).
pub(super) fn party_buff_rows(n: usize, expanded: bool) -> usize {
    if n == 0 {
        0
    } else if expanded && n > BUFF_COLUMNS {
        (n + 1).div_ceil(BUFF_COLUMNS)
    } else {
        1
    }
}

/// The cell for column `i` of a member's buff strip at card origin `(x, y)`,
/// as the frame rectangle (x, y, w, h). Cells past a row's ten wrap onto
/// the next row, `BUFF_STEP` down.
pub(super) fn party_buff_cell(x: f32, y: f32, i: usize) -> [f32; 4] {
    let (col, row) = (i % BUFF_COLUMNS, i / BUFF_COLUMNS);
    [x + BUFF_INSET + col as f32 * BUFF_STEP, y + BUFF_AT + row as f32 * BUFF_STEP, BUFF_CELL, BUFF_CELL]
}

/// The timer text a member's buff icon carries when Buff Timers is on and the
/// effect has an end ("45s", "12m", "2h"); none otherwise.
pub(super) fn party_buff_time(left_ms: u32, timers: bool) -> Option<String> {
    if !timers {
        return None;
    }
    let t = crate::buffwnd::short_time(left_ms);
    (!t.is_empty()).then_some(t)
}

/// Every card's top y from `top`, in order, each `PARTY_GAP` under the last
/// card's card (its height from its effect count and whether its strip is
/// expanded): the party column's stack.
pub(super) fn party_tops(top: f32, members: impl IntoIterator<Item = (usize, bool)>) -> Vec<f32> {
    let mut y = top;
    let mut out = Vec::new();
    for (n, expanded) in members {
        out.push(y);
        let rows = party_buff_rows(n, expanded);
        y += party_card_h_rows(rows) + PARTY_GAP;
    }
    out
}

/// Which party members have their buff strip expanded, and where the "+N"
/// and "-" toggle cells were last drawn (`group`, `click`). Frame-owned,
/// like the HUD's own hit notes.
struct PartyBuffUi {
    expanded: Vec<u32>,
    toggles: Vec<(u32, [f32; 4])>,
}

static PARTY_BUFF_UI: Mutex<PartyBuffUi> = Mutex::new(PartyBuffUi { expanded: Vec::new(), toggles: Vec::new() });

fn party_ui() -> std::sync::MutexGuard<'static, PartyBuffUi> {
    PARTY_BUFF_UI.lock().unwrap_or_else(|e| e.into_inner())
}

/// A click at frame point `p` on a party member's "+N" toggle cell expands
/// its buff strip into more rows, and on the "-" cell folds it again. True
/// when it was one of those cells (the cell was last drawn by `group`).
pub fn click(p: [f32; 2]) -> bool {
    let mut ui = party_ui();
    let Some(id) = ui.toggles.iter().rev().find(|(_, r)| p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3]).map(|(id, _)| *id) else {
        return false;
    };
    if let Some(k) = ui.expanded.iter().position(|&m| m == id) {
        ui.expanded.remove(k);
    } else {
        ui.expanded.push(id);
    }
    true
}

/// One buff cell: dark tile, rim (gold under the pointer), the effect's icon
/// or its name's first letter when the icon's surface is missing, and the
/// time left at the icon's foot when Buff Timers is on.
fn buff_tile(r: &mut UiRaster, font: usize, white: usize, cx: f32, cy: f32, fx: &crate::hud::MemberFx, hovered: bool, timer: Option<&str>) {
    fx_tile(r, font, white, [cx, cy, BUFF_CELL], fx, hovered, if hovered { GOLD } else { TILE_EDGE }, timer, None);
}

/// `buff_tile` at `[x, y, size]` with a rim of `edge`; `ink`: the time's colour, where
/// not a buff's.
#[allow(clippy::too_many_arguments)]
fn fx_tile(r: &mut UiRaster, font: usize, white: usize, [cx, cy, size]: [f32; 3], fx: &crate::hud::MemberFx, hovered: bool, edge: [f32; 4], timer: Option<&str>, ink: Option<[f32; 4]>) {
    let k = size / BUFF_CELL;
    let icon = size - (BUFF_CELL - BUFF_ICON);
    shape(r, white, super::shape::Shape::Round, [cx, cy, size, size], 2.5, if hovered { TILE_HOVER } else { TILE });
    shape(r, white, super::shape::Shape::Ring, [cx, cy, size, size], 2.5, edge);
    let (ix, iy) = (cx + 1.0, cy + 1.0);
    if let Some(tex) = r.assets.surface(fx.icon) {
        r.ui.push(Quad {
            tex,
            blend: 0,
            pos: [[ix, iy], [ix + icon, iy], [ix + icon, iy + icon], [ix, iy + icon]],
            uv: [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            color: [1.0; 4],
            clip: None,
        });
        r.glyphs.other();
    } else if let Some(ch) = fx.name.chars().next() {
        let s = ch.to_string();
        let w = width(&r.ui, font, 0.62 * k, &s);
        text(r, font, ix + (icon - w) * 0.5, iy + 1.4 * k, 0.62 * k, DIM, &s);
    }
    if let Some(t) = timer {
        let fh = r.ui.fonts[font].height.max(1) as f32;
        let scale = (0.36 * k).min((icon - 1.0) / width(&r.ui, font, 1.0, t).max(1.0));
        let tw = width(&r.ui, font, scale, t);
        let (tx, ty) = (ix + icon - tw - 1.0, iy + icon - fh * scale - 0.4);
        for (dx, dy) in [(-0.8, 0.0), (0.8, 0.0), (0.0, -0.8), (0.0, 0.8)] {
            text(r, font, tx + dx, ty + dy, scale, [0.0, 0.0, 0.0, 0.9], t);
        }
        let color = ink.unwrap_or(if t.ends_with('s') { [1.0, 0.9, 0.3, 1.0] } else { WHITE });
        text(r, font, tx, ty, scale, color, t);
    }
}

/// The "+N" cell of a member's buff strip when more effects are hidden than
/// the ten cells hold, or the "-" cell of an expanded strip when clicked
/// again folds it back.
fn buff_toggle_tile(r: &mut UiRaster, font: usize, white: usize, cx: f32, cy: f32, hidden: usize, expanded: bool, hovered: bool) {
    shape(r, white, super::shape::Shape::Round, [cx, cy, BUFF_CELL, BUFF_CELL], 2.5, if hovered { TILE_HOVER } else { TILE });
    rim(r, white, cx, cy, BUFF_CELL, BUFF_CELL, if hovered { GOLD } else { TILE_EDGE });
    let s = if expanded { "-".to_string() } else { format!("+{hidden}") };
    let scale = 0.5_f32.min((BUFF_CELL - 2.0) / width(&r.ui, font, 1.0, &s).max(1.0));
    let fh = r.ui.fonts[font].height.max(1) as f32;
    let w = width(&r.ui, font, scale, &s);
    text(r, font, cx + (BUFF_CELL - w) * 0.5, cy + (BUFF_CELL - fh * scale) * 0.5, scale, if hovered { WHITE } else { GOLD }, &s);
}

/// The hollow a member's emblem lies in: its size.
const BADGE: [f32; 2] = [25.0, 19.0];

/// A class's emblem in its hollow, its corner at `x`, `y`; `dim`: they are dead. False for
/// a class that has none.
fn badge(r: &mut UiRaster, white: usize, [x, y]: [f32; 2], class: u8, dim: bool) -> bool {
    use super::shape::Shape;
    let Some(t) = class_emblem(i32::from(class)) else { return false };
    let [w, h] = BADGE;
    if super::stone::on() {
        shape(r, white, Shape::Socket, [x, y, w, h], 0.0, [1.0; 4]);
    } else {
        shape(r, white, Shape::Round, [x, y, w, h], 3.0, [0.018, 0.022, 0.034, 0.95]);
        shape(r, white, Shape::Ring, [x, y, w, h], 3.0, [0.36, 0.41, 0.52, 0.45]);
    }
    let from = r.ui.quads.len();
    crest(r, t, [x + w / 2.0, y + h / 2.0], [w - 4.0, h - 4.0]);
    if dim {
        r.ui.quads[from..].iter_mut().for_each(|q| q.color = [0.45, 0.45, 0.45, 1.0]);
    }
    true
}

/// Whether the mouse is on `at` (x, y, width, height) as it is placed.
fn pointed(hud: &Hud, r: &UiRaster, at: [f32; 4]) -> bool {
    let (a, b) = (r.ui.placed([at[0], at[1]]), r.ui.placed([at[0] + at[2], at[1] + at[3]]));
    hud.fx_point.is_some_and(|p| p[0] >= a[0] && p[0] < b[0] && p[1] >= a[1] && p[1] < b[1])
}

/// One compact party card: name, health percentage clear of the health bar,
/// and health and power bars; a member with effects gets the buff strip
/// under them, each effect its icon with its time left (Buff
/// Timers) and its name and time on hover. The card grows for the strip, so
/// the next member moves down.
pub fn group(hud: &mut Hud, r: &mut UiRaster, s: &HudState, at: [i32; 2]) -> bool {
    if !crate::settings::pc_mode() {
        party_ui().toggles.clear();
        return false;
    }
    let Some((font, white, _)) = fonts(r) else {
        party_ui().toggles.clear();
        return false;
    };
    let timers = crate::settings::buff_timers();
    let x = at[0] as f32;
    let expanded_ids = party_ui().expanded.clone();
    let plans: Vec<(usize, bool)> = s.group.iter().map(|m| {
        let n = m.effects.len();
        (n, n > BUFF_COLUMNS && expanded_ids.contains(&m.id))
    }).collect();
    let tops = party_tops(at[1] as f32, plans.iter().copied());
    let mut toggles = Vec::new();
    for (k, m) in s.group.iter().enumerate() {
        let y = tops[k];
        let (n, expanded) = plans[k];
        let buffs = n > 0;
        let rows = party_buff_rows(n, expanded);
        let h = party_card_h_rows(rows);
        hud.note(r, [x.floor() as i32, y.floor() as i32, (x + PARTY_W) as i32, (y + h).ceil() as i32], Pick::Member(m.id));
        panel(r, white, x, y, PARTY_W, h);
        let ally = s.ally == Some(m.id);
        if m.is_target || ally {
            rim(r, white, x, y, PARTY_W, h, if ally { super::paint::FRIEND } else { GOLD });
        }
        let dead = m.hp.is_some_and(|(hp, _, _)| hp == 0);
        let pct = m.hp.map(|(hp, _, _)| format!("{}%", crate::hud::health_percent(hp)));
        let pw = pct.as_deref().map_or(0.0, |t| width(&r.ui, font, 0.64, t));
        let face = name_face(r, font);
        // their class's emblem at the left, the name and the bars beside it
        let known = crate::extras::party::of(m.id);
        let from = 6.0 + if known.as_ref().filter(|_| crate::settings::client().emblems == crate::settings::Emblems::Everyone).is_some_and(|k| badge(r, white, [x + 4.5, y + 3.6], k.class, dead)) { BADGE[0] + 2.0 } else { 0.0 };
        let name = fit(&r.ui, face, 0.70, &m.name, (PARTY_W - 6.0 - from - pw - 5.0).max(20.0));
        let head = [x, y, PARTY_W, PARTY_HEAD - 1.4];
        if let Some(k) = known.filter(|_| pointed(hud, r, head)) {
            hud.fx_named = Some((crate::hudlayout::Piece::Group, [x, y, PARTY_W, PARTY_HEAD], format!("{}: {}", m.name, k.said()), net::buffs::NO_END));
        }
        // clear of the bar with the foot of a g or a y
        super::paint::name(r, x + from, y - 0.5, 0.70, if m.is_target { GOLD } else if ally { super::paint::FRIEND } else if dead { DIM } else if m.pin { PIN_NAME } else { WHITE }, &name);
        match &pct {
            Some(t) => text_right(r, font, x + PARTY_W - 6.0, y + 1.4, 0.64, DIM, t),
            None => text_right(r, font, x + PARTY_W - 6.0, y + 1.4, 0.64, DIM, "-"),
        }
        let bw = PARTY_W - 6.0 - from;
        if let Some((hp, _, _)) = m.hp {
            let frac = hp as f32 / 255.0;
            bar_trail(r, white, x + from, y + 15.5, bw, 5.6, frac, trail(Whose::Member(m.id), frac, s.time_ms), super::stone::health(HP));
        }
        if let Some(p) = m.power {
            bar(r, white, x + from, y + 21.6, bw, 2.8, p as f32 / 255.0, MP);
        }
        if buffs {
            let (shown, hidden) = party_buff_slots(n, expanded);
            for i in 0..shown {
                let cell = party_buff_cell(x, y, i);
                let hovered = hud.fx_point.is_some_and(|p| {
                    let (a, b) = (r.ui.placed([cell[0], cell[1]]), r.ui.placed([cell[0] + cell[2], cell[1] + cell[3]]));
                    p[0] >= a[0] && p[0] < b[0] && p[1] >= a[1] && p[1] < b[1]
                });
                let fx = &m.effects[i];
                if hovered && !fx.name.is_empty() {
                    hud.fx_named = Some((crate::hudlayout::Piece::Group, cell, fx.name.clone(), fx.left_ms));
                }
                let timer = party_buff_time(fx.left_ms, timers);
                buff_tile(r, font, white, cell[0], cell[1], fx, hovered, timer.as_deref());
            }
            if n > BUFF_COLUMNS {
                let cell = party_buff_cell(x, y, shown);
                let (a, b) = (r.ui.placed([cell[0], cell[1]]), r.ui.placed([cell[0] + cell[2], cell[1] + cell[3]]));
                let rect = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
                let hovered = hud.fx_point.is_some_and(|p| p[0] >= rect[0] && p[0] < rect[2] && p[1] >= rect[1] && p[1] < rect[3]);
                if hovered {
                    let tip = if expanded { "Click to collapse".to_string() } else { format!("{hidden} more - click to expand") };
                    hud.fx_named = Some((crate::hudlayout::Piece::Group, cell, tip, net::buffs::NO_END));
                }
                buff_toggle_tile(r, font, white, cell[0], cell[1], hidden, expanded, hovered);
                toggles.push((m.id, rect));
            }
        }
    }
    party_ui().toggles = toggles;
    if let Some(pet) = &s.pin_offer {
        // under the last card
        let y = tops.last().zip(plans.last()).map_or(at[1] as f32, |(y, &(n, e))| y + party_card_h_rows(party_buff_rows(n, e)) + PARTY_GAP);
        let words = fit(&r.ui, font, 0.62, &format!("Pin {pet}"), PARTY_W - 12.0);
        let w = width(&r.ui, font, 0.62, &words) + 12.0;
        hud.note(r, [x.floor() as i32, y.floor() as i32, (x + w) as i32, (y + PIN_H) as i32], Pick::PinPet);
        panel(r, white, x, y, w, PIN_H);
        text(r, font, x + 6.0, y + 2.0, 0.62, PIN_NAME, &words);
    }
    true
}

#[cfg(test)]
pub(super) fn test_set_party(expanded: &[u32], toggles: &[(u32, [f32; 4])]) {
    let mut ui = party_ui();
    ui.expanded = expanded.to_vec();
    ui.toggles = toggles.to_vec();
}

#[cfg(test)]
pub(super) fn test_party_expanded() -> Vec<u32> {
    party_ui().expanded.clone()
}

#[cfg(test)]
pub(super) fn test_clear_party() {
    let mut ui = party_ui();
    ui.expanded.clear();
    ui.toggles.clear();
}

/// Expands member `id`'s buff strip as a click on its "+N" cell does, for
/// the offline fixture's picture of an expanded card (`skin` tests only).
#[cfg(test)]
pub fn expand_party_buffs(id: u32) {
    let mut ui = party_ui();
    if !ui.expanded.contains(&id) {
        ui.expanded.push(id);
    }
}

/// The most the pet's card widens for a long name.
const WIDEST_PET: f32 = 230.0;

/// The pet's row, the group row's shape in its own piece.
pub fn pet(hud: &mut Hud, r: &mut UiRaster, s: &HudState, at: [i32; 2]) -> bool {
    if !crate::settings::pc_mode() {
        return false;
    }
    let Some(pet) = &s.pet else { return true };
    let Some((font, white, _)) = fonts(r) else { return false };
    let (x, y) = (at[0] as f32, at[1] as f32);
    // a little smaller than the player's own frame, which it hangs under
    // and as much wider as its name needs; no narrower as its health falls
    let full = width(&r.ui, name_face(r, font), 0.66, &pet.name) + width(&r.ui, font, 0.6, "100%") + 12.0 + 5.0 + 1.0;
    let (w, h) = (full.clamp(crate::extras::petbar::CARD, WIDEST_PET).ceil(), PARTY_HEAD);
    crate::extras::petbar::card_is(w);
    hud.note(r, [x as i32, y as i32, (x + w) as i32, (y + h) as i32], Pick::Pet);
    // the whole name under the mouse
    let (a, z) = (r.ui.placed([x, y]), r.ui.placed([x + w, y + h]));
    if hud.fx_point.is_some_and(|p| crate::floats::has([a[0], a[1], z[0], z[1]], p)) && !pet.name.is_empty() {
        hud.fx_named = Some((crate::hudlayout::Piece::Pet, [x, y, w, h], pet.name.clone(), net::buffs::NO_END));
    }
    panel(r, white, x, y, w, h);
    let ally = pet.is_ally;
    if pet.is_target || ally {
        rim(r, white, x, y, w, h, if ally { super::paint::FRIEND } else { GOLD });
    }
    let pct = pet.creature.map(|(hp, _, _)| format!("{}%", crate::hud::health_percent(hp as u8)));
    let pw = pct.as_deref().map_or(0.0, |t| width(&r.ui, font, 0.6, t));
    let name = fit(&r.ui, name_face(r, font), 0.66, &pet.name, (w - 12.0 - pw - 5.0).max(20.0));
    super::paint::name(r, x + 6.0, y - 0.1, 0.66, if pet.is_target { GOLD } else if ally { super::paint::FRIEND } else { WHITE }, &name);
    if let Some(t) = pct.as_deref() {
        text_right(r, font, x + w - 6.0, y + 1.8, 0.6, DIM, t);
    }
    let mut bw = w - 12.0;
    // a charm's time left, at the end of the bars
    if let Some(t) = pet.charm.as_deref() {
        text_right(r, font, x + w - 6.0, y + 13.0, 0.52, GOLD, t);
        bw -= width(&r.ui, font, 0.52, t) + 4.0;
    }
    if let Some((hp, _, _)) = pet.creature {
        let frac = hp as f32 / 255.0;
        bar_trail(r, white, x + 6.0, y + 15.2, bw, 5.7, frac, trail(Whose::Pet, frac, s.time_ms), super::stone::health(HP));
    }
    if let Some(p) = pet.power {
        bar(r, white, x + 6.0, y + 21.6, bw, 2.6, p as f32 / 255.0, MP);
    }
    true
}

/// The pet's orders (`extras::petbar`), beside its card while they are not put elsewhere.
pub fn pet_orders(hud: &mut Hud, r: &mut UiRaster, s: &HudState, at: [i32; 2]) {
    use crate::extras::petbar;
    petbar::away();
    if s.pet.is_none() || !crate::settings::pc_mode() || !crate::settings::client().pet_buttons {
        return;
    }
    if let Some((_, white, _)) = fonts(r) {
        petbar::draw(hud, r, white, [petbar::beside(), at[1] as f32], PARTY_HEAD);
    }
}

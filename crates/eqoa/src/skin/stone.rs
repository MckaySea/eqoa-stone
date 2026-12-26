//! The Stone theme (Options > Extended > HUD > Look & Alerts > Theme), the PC
//! interface's own look: the disc's carved stone, cut gems and slot sockets in
//! place of flat panels. Everything the skin draws goes through one door
//! (`shape::drawn`), and here each of its shapes is made of the game's art: a
//! card is a dark slab in a frame of lighter stone, a row or a button a dressed
//! block, an outline its chiselled edges; a gauge is a gem (`gem`).
//!
//! The art is read off the player's own disc as the 2D layer takes its
//! surfaces (`Art::of`) and laid in the shapes' texture beside them, so none of
//! it is in the client. A disc without a piece leaves plain grey there.

use super::shape::{self, Shape, Tinted};
use std::sync::atomic::{AtomicBool, Ordering};

/// The PC interface's look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Stone,
    /// The flat, rounded one.
    Slate,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Theme::Stone => "Stone",
            Theme::Slate => "Slate",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Theme::Stone => "stone",
            Theme::Slate => "slate",
        }
    }

    pub fn from_key(s: &str) -> Option<Theme> {
        [Theme::Stone, Theme::Slate].into_iter().find(|t| t.key() == s)
    }

    pub fn other(self) -> Theme {
        if self == Theme::Stone { Theme::Slate } else { Theme::Stone }
    }
}

static ON: AtomicBool = AtomicBool::new(false);

/// Whether the skin is drawn in stone this frame.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// What `f` draws in stone or not (`stone`), whichever the skin is: a theme shown beside
/// the other.
pub fn as_if(stone: bool, f: impl FnOnce()) {
    let was = ON.swap(stone, Ordering::Relaxed);
    f();
    ON.store(was, Ordering::Relaxed);
}

/// Taken from the options, before a frame is drawn (`UiAssets::poll`).
pub fn sync() -> bool {
    let on = crate::settings::pc_mode() && crate::settings::client().theme == Theme::Stone;
    ON.store(on, Ordering::Relaxed);
    on
}

/// The stones, each a square that repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slab {
    Dark,
    Mid,
    Light,
    Parchment,
    Wood,
}

/// The surfaces they are (DictIDs), in `Slab`'s order.
const SLABS: [u32; 5] = [0x5e72_d8c2, 0x6d51_22f1, 0xe65a_a20c, 0xf382_8ce0, 0xdbec_f591];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gem {
    Red,
    Blue,
    Yellow,
    Green,
    Orange,
    Purple,
    Silver,
}

const GEMS: [u32; 7] = [0x1d05_0f5f, 0xc3fa_806c, 0x942b_153a, 0xa1ce_9ce1, 0xc396_1a78, 0x235c_fe6a, 0x1a37_e69a];
/// A gem's picture in its surface, and how much of its width is each end's cut.
const GEM: [usize; 2] = [46, 34];
const GEM_END: f32 = 13.0;

/// The slot's socket and the corner's stud on the UI's sheet: x, y, w, h.
const SOCKET: [usize; 4] = [69, 206, 52, 42];
const STUD: [usize; 4] = [12, 338, 11, 11];
/// How much of a socket's side is its corner.
const SOCKET_CORNER: f32 = 9.0;

/// A picture's texels, RGBA.
#[derive(Clone, Debug)]
struct Px {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}

impl Px {
    fn plain(w: usize, h: usize, c: [u8; 4]) -> Px {
        Px { w, h, rgba: c.repeat(w * h) }
    }

    fn cut(&self, [x, y, w, h]: [usize; 4]) -> Option<Px> {
        if x + w > self.w || y + h > self.h {
            return None;
        }
        let rgba = (y..y + h).flat_map(|j| self.rgba[(j * self.w + x) * 4..(j * self.w + x + w) * 4].iter().copied()).collect();
        Some(Px { w, h, rgba })
    }

    /// The texel past an edge: the other side's if it repeats, else the edge's.
    fn at(&self, x: i32, y: i32, wrap: bool) -> [f32; 4] {
        let (w, h) = (self.w as i32, self.h as i32);
        let (x, y) = if wrap { (x.rem_euclid(w), y.rem_euclid(h)) } else { (x.clamp(0, w - 1), y.clamp(0, h - 1)) };
        let i = ((y * w + x) * 4) as usize;
        std::array::from_fn(|k| self.rgba[i + k] as f32)
    }

    /// Twice the size, smoothly (Catmull-Rom).
    fn twice(&self, wrap: bool) -> Px {
        let k = |t: f32| {
            let t = t.abs();
            if t < 1.0 { 1.5 * t * t * t - 2.5 * t * t + 1.0 } else if t < 2.0 { -0.5 * t * t * t + 2.5 * t * t - 4.0 * t + 2.0 } else { 0.0 }
        };
        let (w, h) = (self.w * 2, self.h * 2);
        let mut rgba = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = ((x as f32 + 0.5) / 2.0 - 0.5, (y as f32 + 0.5) / 2.0 - 0.5);
                let (fx, fy) = (sx.floor(), sy.floor());
                let mut c = [0f32; 4];
                for j in -1..=2 {
                    let wy = k(sy - fy - j as f32);
                    for i in -1..=2 {
                        let m = wy * k(sx - fx - i as f32);
                        let t = self.at(fx as i32 + i, fy as i32 + j, wrap);
                        for n in 0..4 {
                            c[n] += t[n] * m;
                        }
                    }
                }
                rgba.extend(c.map(|v| v.round().clamp(0.0, 255.0) as u8));
            }
        }
        Px { w, h, rgba }
    }
}

/// The theme's pictures, off the disc.
#[derive(Clone, Debug)]
pub struct Art {
    slabs: [Px; 5],
    gems: [Px; 7],
    socket: Px,
    stud: Px,
}

impl Art {
    /// Plain grey for every piece: what a disc without it leaves.
    pub fn plain() -> Art {
        let grey = |v: u8| [v, v, v, 255];
        Art {
            slabs: [grey(48), grey(78), grey(122), [168, 156, 128, 255], [92, 60, 28, 255]].map(|c| Px::plain(64, 64, c)),
            gems: [[176, 26, 22, 255], [18, 110, 190, 255], [206, 176, 12, 255], [22, 140, 40, 255], [206, 96, 12, 255], [120, 22, 160, 255], [170, 170, 170, 255]].map(|c| Px::plain(GEM[0], GEM[1], c)),
            socket: Px::plain(SOCKET[2], SOCKET[3], grey(28)),
            stud: Px::plain(STUD[2], STUD[3], grey(120)),
        }
    }

    /// The pictures in a UI file; `None` in one without the stone.
    pub fn of(c: &esf::Container) -> Option<Art> {
        let read = |id: u32| {
            let s = c.surfaces.iter().find(|s| s.dict_id as u32 == id)?;
            let i = s.decode(&c.data)?;
            Some(Px { w: i.width as usize, h: i.height as usize, rgba: i.rgba })
        };
        let mut art = Art::plain();
        art.slabs[0] = read(SLABS[0])?;
        for (at, id) in art.slabs.iter_mut().zip(SLABS) {
            if let Some(p) = read(id).filter(|p| p.w == 64 && p.h == 64) {
                *at = p;
            }
        }
        for (at, id) in art.gems.iter_mut().zip(GEMS) {
            if let Some(p) = read(id).and_then(|p| p.cut([0, 0, GEM[0], GEM[1]])) {
                *at = p;
            }
        }
        // the red one is a pink beside a health bar: its blue taken down
        for t in art.gems[0].rgba.chunks_exact_mut(4) {
            t[0] = (t[0] as f32 * 1.14).min(255.0) as u8;
            t[1] = (t[1] as f32 * 0.8) as u8;
            t[2] = (t[2] as f32 * 0.42) as u8;
        }
        if let Some(sheet) = read(vi::ui::icon_id("sheet1")) {
            if let Some(p) = sheet.cut(SOCKET) {
                art.socket = p;
            }
            if let Some(p) = sheet.cut(STUD) {
                art.stud = p;
            }
        }
        Some(art)
    }
}

/// Where each picture is in the shapes' texture (its first texel): the slabs
/// and the gems down its left, the socket and the stud at its right, each with
/// `PAD` texels of its own edge (a slab's other side's) round it.
const PAD: usize = 3;
const fn slab_at(k: usize) -> [usize; 2] {
    [4, 4 + k * 140]
}
const fn gem_at(k: usize) -> [usize; 2] {
    [146, 4 + k * 80]
}
const SOCKET_AT: [usize; 2] = [780, 4];
const STUD_AT: [usize; 2] = [900, 4];

/// `art` into the shapes' texture, `side` texels a side.
pub fn lay(art: &Art, rgba: &mut [u8], side: usize) {
    let mut put = |p: &Px, [x0, y0]: [usize; 2], wrap: bool| {
        let p = p.twice(wrap);
        let pad = PAD as i32;
        for j in -pad..p.h as i32 + pad {
            for i in -pad..p.w as i32 + pad {
                let at = ((y0 as i32 + j) as usize * side + (x0 as i32 + i) as usize) * 4;
                rgba[at..at + 4].copy_from_slice(&p.at(i, j, wrap).map(|v| v as u8));
            }
        }
    };
    for (k, p) in art.slabs.iter().enumerate() {
        put(p, slab_at(k), true);
    }
    for (k, p) in art.gems.iter().enumerate() {
        put(p, gem_at(k), false);
    }
    put(&art.socket, SOCKET_AT, false);
    put(&art.stud, STUD_AT, false);
}

// ------------------------------------------------------------ the pieces

fn lum(c: [f32; 4]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn grey(v: f32, a: f32) -> [f32; 4] {
    [v, v, v, a]
}

/// A picture's texels `t` (x0, y0, x1, y1) over `p` (the same).
fn quad(out: &mut Vec<Tinted>, p: [f32; 4], t: [f32; 4], color: [f32; 4]) {
    if p[2] - p[0] < 0.001 || p[3] - p[1] < 0.001 {
        return;
    }
    let (pos, uv) = shape::piece(p, t);
    out.push((pos, uv, color));
}

/// A plain fill, (x, y, w, h).
fn solid(out: &mut Vec<Tinted>, [x, y, w, h]: [f32; 4], color: [f32; 4]) {
    if w > 0.0 && h > 0.0 && color[3] > 0.0 {
        out.push(([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], [[0.5; 2]; 4], color));
    }
}

/// A slab's stone over (x, y, w, h), a texel to the frame pixel as the game
/// lays it; the blocks of one wall go on from each other.
pub fn stone(out: &mut Vec<Tinted>, k: Slab, [x, y, w, h]: [f32; 4], color: [f32; 4]) {
    const T: f32 = 64.0;
    let [u, v] = slab_at(k as usize).map(|v| v as f32);
    let (x1, y1) = (x + w, y + h);
    if ![x, y, x1, y1].iter().all(|v| v.is_finite()) || w * h > 4.0e6 {
        return;
    }
    let mut ty = (y / T).floor() * T;
    while ty < y1 {
        let mut tx = (x / T).floor() * T;
        while tx < x1 {
            let p = [tx.max(x), ty.max(y), (tx + T).min(x1), (ty + T).min(y1)];
            quad(out, p, [u + (p[0] - tx) * 2.0, v + (p[1] - ty) * 2.0, u + (p[2] - tx) * 2.0, v + (p[3] - ty) * 2.0], color);
            tx += T;
        }
        ty += T;
    }
}

/// Lines round the inside of a rectangle: `hi` along its top and left, `lo`
/// along its foot and right.
fn edges(out: &mut Vec<Tinted>, [x, y, w, h]: [f32; 4], t: f32, hi: [f32; 4], lo: [f32; 4]) {
    if w <= 2.0 * t || h <= 2.0 * t {
        return;
    }
    solid(out, [x, y, w, t], hi);
    solid(out, [x, y + t, t, h - 2.0 * t], hi);
    solid(out, [x, y + h - t, w, t], lo);
    solid(out, [x + w - t, y + t, t, h - 2.0 * t], lo);
}

const LIGHT: [f32; 3] = [0.84, 0.82, 0.75];
const LINE: f32 = 0.7;

fn light(a: f32) -> [f32; 4] {
    [LIGHT[0], LIGHT[1], LIGHT[2], a]
}

/// A frame of lighter stone, `t` wide, round nothing.
pub fn frame(out: &mut Vec<Tinted>, at: [f32; 4], t: f32, a: f32) {
    let [x, y, w, h] = at;
    let c = grey(0.86, a);
    stone(out, Slab::Light, [x, y, w, t], c);
    stone(out, Slab::Light, [x, y + h - t, w, t], c);
    stone(out, Slab::Light, [x, y + t, t, h - 2.0 * t], c);
    stone(out, Slab::Light, [x + w - t, y + t, t, h - 2.0 * t], c);
    edges(out, at, LINE, grey(0.0, 0.95 * a), grey(0.0, 0.95 * a));
    edges(out, inset(at, LINE), LINE, light(0.60 * a), grey(0.0, 0.45 * a));
    edges(out, inset(at, t - LINE), LINE, grey(0.02, 0.95 * a), light(0.42 * a));
}

fn inset([x, y, w, h]: [f32; 4], d: f32) -> [f32; 4] {
    [x + d, y + d, w - 2.0 * d, h - 2.0 * d]
}

/// A card: a dark slab let into a frame of lighter stone, the frame's shade
/// falling into it.
fn card(out: &mut Vec<Tinted>, at: [f32; 4], t: f32, tint: f32, a: f32) {
    let well = inset(at, t);
    stone(out, Slab::Dark, well, grey(tint, a));
    let [x, y, w, h] = well;
    for (s, r, c) in [(Shape::Down, [x, y, w, (h * 0.4).min(7.0)], 0.55), (Shape::Right, [x, y, (w * 0.3).min(5.0), h], 0.42)] {
        out.extend(shape::quads(s, r, 0.0).into_iter().map(|(p, uv)| (p, uv, grey(0.0, c * a))));
    }
    frame(out, at, t, (a * 1.2).min(1.0));
    // a stud at each corner of a window
    if t >= 5.0 && at[2] > 150.0 && at[3] > 60.0 {
        let s = t + 2.6;
        for (cx, cy) in [(at[0], at[1]), (at[0] + at[2], at[1]), (at[0], at[1] + at[3]), (at[0] + at[2], at[1] + at[3])] {
            let m = |v: f32, lo: f32, len: f32| if v > lo + len / 2.0 { v - s + 0.8 } else { v - 0.8 };
            stud(out, [m(cx, at[0], at[2]), m(cy, at[1], at[3]), s, s], (a * 1.2).min(1.0));
        }
    }
}

fn stud(out: &mut Vec<Tinted>, at: [f32; 4], a: f32) {
    let [x, y, w, h] = at;
    solid(out, [x - LINE, y - LINE, w + 2.0 * LINE, h + 2.0 * LINE], grey(0.0, 0.9 * a));
    let [u, v] = STUD_AT.map(|v| v as f32);
    quad(out, [x, y, x + w, y + h], [u, v, u + STUD[2] as f32 * 2.0, v + STUD[3] as f32 * 2.0], grey(1.25, a));
}

/// A dressed block standing up off what it is on: a row, a button, a tab.
pub fn block(out: &mut Vec<Tinted>, k: Slab, at: [f32; 4], tint: [f32; 3], a: f32) {
    stone(out, k, at, [tint[0], tint[1], tint[2], a]);
    edges(out, at, LINE, grey(0.0, 0.85 * a), grey(0.0, 0.85 * a));
    if at[3] >= 8.0 {
        edges(out, inset(at, LINE), LINE * 0.9, light(0.34 * a), grey(0.0, 0.38 * a));
    }
}

/// A hollow cut into the stone: a field, a count's box.
fn hollow(out: &mut Vec<Tinted>, at: [f32; 4], a: f32) {
    solid(out, at, [0.052, 0.048, 0.042, a]);
    edges(out, at, LINE, grey(0.0, 0.95 * a), light(0.36 * a));
}

/// The game's own slot, at any size, its corners kept.
pub fn socket(out: &mut Vec<Tinted>, [x, y, w, h]: [f32; 4], a: f32) {
    let c = (w.min(h) * 0.20).min(SOCKET_CORNER);
    let [u, v] = SOCKET_AT.map(|v| v as f32);
    let (sw, sh, sc) = (SOCKET[2] as f32 * 2.0, SOCKET[3] as f32 * 2.0, SOCKET_CORNER * 2.0);
    let (xs, ys) = ([x, x + c, x + w - c, x + w], [y, y + c, y + h - c, y + h]);
    let (us, vs) = ([u, u + sc, u + sw - sc, u + sw], [v, v + sc, v + sh - sc, v + sh]);
    for j in 0..3 {
        for i in 0..3 {
            quad(out, [xs[i], ys[j], xs[i + 1], ys[j + 1]], [us[i], vs[j], us[i + 1], vs[j + 1]], grey(1.0, a));
        }
    }
}

/// A sheet of parchment, its edges torn and darkened.
pub fn sheet(out: &mut Vec<Tinted>, [x, y, w, h]: [f32; 4], a: f32) {
    const DEEP: f32 = 2.6;
    const STEP: f32 = 4.0;
    let paper = grey(0.98, a);
    let [u, v] = slab_at(Slab::Parchment as usize).map(|v| v as f32);
    // how far in the edge is at its `k`th step, the same every frame
    let bite = |side: u32, k: u32| {
        let n = (k.wrapping_mul(2_654_435_761) ^ side.wrapping_mul(40_503) ^ (k * k * 31)).wrapping_mul(2_246_822_519) >> 16;
        (n % 100) as f32 / 100.0 * (DEEP - 0.5)
    };
    let mut torn = |pos: [[f32; 2]; 4]| {
        let uv = pos.map(|p| [(u + ((p[0] - x).rem_euclid(56.0)) * 2.0) / shape::SIZE as f32, (v + ((p[1] - y).rem_euclid(56.0)) * 2.0) / shape::SIZE as f32]);
        // a piece the stone's own edge falls in takes one place in it whole
        let across = uv.iter().any(|t| (t[0] - uv[0][0]).abs() > 0.02 || (t[1] - uv[0][1]).abs() > 0.02);
        out.push((pos, if across { [uv[0]; 4] } else { uv }, paper));
    };
    for (side, y0, y1) in [(0u32, y, y + DEEP), (1, y + h, y + h - DEEP)] {
        let n = (w / STEP).ceil().max(1.0) as u32;
        for k in 0..n {
            let (a, b) = (x + w * k as f32 / n as f32, x + w * (k + 1) as f32 / n as f32);
            let s = (y1 - y0).signum();
            torn([[a, y0 + s * bite(side, k)], [b, y0 + s * bite(side, k + 1)], [b, y1], [a, y1]]);
        }
    }
    for (side, x0, x1) in [(2u32, x, x + DEEP), (3, x + w, x + w - DEEP)] {
        let n = ((h - 2.0 * DEEP) / STEP).ceil().max(1.0) as u32;
        for k in 0..n {
            let at = |k: u32| y + DEEP + (h - 2.0 * DEEP) * k as f32 / n as f32;
            let s = (x1 - x0).signum();
            torn([[x0 + s * bite(side, k), at(k)], [x1, at(k)], [x1, at(k + 1)], [x0 + s * bite(side, k + 1), at(k + 1)]]);
        }
    }
    stone(out, Slab::Parchment, inset([x, y, w, h], DEEP), paper);
    let burn = [0.34, 0.19, 0.06, 0.50 * a];
    let (dx, dy) = ((w * 0.3).min(13.0), (h * 0.4).min(11.0));
    for (s, r) in [(Shape::Down, [x + 1.0, y + 1.6, w - 2.0, dy]), (Shape::Up, [x + 1.0, y + h - dy - 1.6, w - 2.0, dy]), (Shape::Right, [x + 1.6, y + 1.0, dx, h - 2.0])] {
        out.extend(shape::quads(s, r, 0.0).into_iter().map(|(p, uv)| (p, uv, burn)));
    }
    out.extend(shape::quads(Shape::Right, [x + w - dx - 1.6, y + 1.0, dx, h - 2.0], 0.0).into_iter().map(|(p, uv)| (p, [uv[1], uv[0], uv[3], uv[2]], burn)));
}

/// The gem a gauge of `color` is cut from.
pub fn gem_of(c: [f32; 4]) -> Gem {
    let [r, g, b, _] = c;
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    if max - min < 0.12 {
        return Gem::Silver;
    }
    let d = max - min;
    let hue = 60.0 * if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    match hue as i32 {
        0..=14 | 330..=360 => Gem::Red,
        15..=33 => Gem::Orange,
        34..=70 => Gem::Yellow,
        71..=170 => Gem::Green,
        171..=250 => Gem::Blue,
        _ => Gem::Purple,
    }
}

/// A gem as long as asked, its cut ends as they are.
pub fn gem(out: &mut Vec<Tinted>, k: Gem, [x, y, w, h]: [f32; 4], a: f32) {
    let [u, v] = gem_at(k as usize).map(|v| v as f32);
    let (gw, gh, ge) = (GEM[0] as f32 * 2.0, GEM[1] as f32 * 2.0, GEM_END * 2.0);
    let e = (GEM_END / GEM[1] as f32 * h).min(w / 2.0);
    let c = grey(1.12, a);
    for (p, t) in [([x, x + e], [u, u + ge]), ([x + e, x + w - e], [u + ge, u + gw - ge]), ([x + w - e, x + w], [u + gw - ge, u + gw])] {
        quad(out, [p[0], y, p[1], y + h], [t[0], v, t[1], v + gh], c);
    }
}

/// A gauge (x, y, w, h): its groove, what it just lost out to `trail`, and the
/// gem in it.
pub fn gauge(out: &mut Vec<Tinted>, [x, y, w, h]: [f32; 4], frac: f32, trail: f32, color: [f32; 4]) {
    let a = color[3];
    let m = if h > 5.0 { 0.9 } else { 0.6 };
    solid(out, [x - m, y - m, w + 2.0 * m, h + 2.0 * m], grey(0.0, 0.95 * a));
    solid(out, [x - m, y + h + m, w + 2.0 * m + LINE, LINE], light(0.42 * a));
    solid(out, [x + w + m, y - m, LINE, h + 2.0 * m], light(0.42 * a));
    solid(out, [x, y, w, h], [0.075, 0.070, 0.064, a]);
    let unit = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
    let (f, t) = (unit(frac), unit(trail));
    if t > f + 0.001 {
        solid(out, [x, y + h * 0.12, w * t, h * 0.76], [0.93, 0.80, 0.52, 0.75 * a]);
    }
    if f > 0.0 {
        gem(out, gem_of(color), [x, y, (w * f).max((h * 0.76).min(w)), h], a);
    }
}

// ------------------------------------------------------------ the skin's shapes

/// A cool grey, the flat skin's own ground, line or ink; not a colour that says
/// something.
fn cool([r, g, b, _]: [f32; 4]) -> bool {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    b > r + 0.004 && g >= r - 0.004 && b >= g && max > 0.005 && (max - min) / max < if max < 0.3 { 0.62 } else { 0.32 }
}

/// A flat fill's colour in this theme: the cool darks warm, as dark.
pub fn tone(c: [f32; 4]) -> [f32; 4] {
    if !cool(c) {
        return c;
    }
    let l = lum(c);
    [l * 1.05, l, l * 0.90, c[3]]
}

/// A line of text's: the cool greys parchment, as light.
pub fn ink(c: [f32; 4]) -> [f32; 4] {
    if lum(c) < 0.2 || !cool(c) {
        return c;
    }
    let l = lum(c);
    [(l * 1.08).min(1.0), l, l * 0.84, c[3]]
}

/// A health bar's colour: blood in this theme, whoever's it is.
pub fn health(c: [f32; 4]) -> [f32; 4] {
    if on() { super::paint::FOE } else { c }
}

fn is_gold(c: [f32; 4]) -> bool {
    c[0] > 0.7 && c[0] >= c[1] && c[1] > c[2] + 0.12 && c[1] > 0.5
}

/// `shape` as the theme draws it.
pub fn drawn(s: Shape, at: [f32; 4], r: f32, c: [f32; 4]) -> Vec<Tinted> {
    let [x, y, w, h] = at;
    let mut out = Vec::new();
    if w <= 0.0 || h <= 0.0 || c[3] <= 0.0 || ![x, y, w, h, r].iter().all(|v| v.is_finite()) {
        return out;
    }
    let (least, most, a) = (w.min(h), w.max(h), c[3]);
    let as_made = |c: [f32; 4]| shape::quads(s, at, r).into_iter().map(|(p, uv)| (p, uv, c)).collect::<Vec<_>>();
    let round = most / least < 1.35 && r >= least / 2.0 - 0.75;
    let big = r >= 5.0 && w >= 40.0 && h >= 20.0;
    match s {
        Shape::Round if round => return as_made(tone(c)),
        // a line for its colour alone: the flat skin's stripes and underlines
        Shape::Round if most >= 8.0 && least <= if cool(c) { 2.6 } else { 3.0 } => {
            if a < 0.3 {
                rule(&mut out, at, a);
            }
        }
        Shape::Round if cool(c) => {
            let l = lum(c);
            if big && l < 0.12 {
                card(&mut out, at, if r >= 7.5 { 5.0 } else if h < 34.0 { 2.7 } else { 3.5 }, 0.74 + l * 2.6, a);
            } else if least <= 4.6 {
                if l < 0.25 { solid(&mut out, at, grey(0.0, 0.6 * a)) } else { block(&mut out, Slab::Light, at, [1.1; 3], a) }
            } else if l < 0.035 {
                hollow(&mut out, at, a);
            } else if l < 0.105 {
                block(&mut out, Slab::Mid, at, [0.86, 0.85, 0.83], a);
            } else if l < 0.25 {
                block(&mut out, Slab::Light, at, [0.80, 0.78, 0.74], a);
            } else {
                block(&mut out, Slab::Light, at, [1.05, 1.03, 0.98], a);
            }
        }
        // a lit button's bronze
        Shape::Round if c[0] < 0.4 && c[0] > c[1] && c[1] > c[2] + 0.03 && a > 0.5 => block(&mut out, Slab::Light, at, [1.22, 0.96, 0.56], a),
        Shape::Round => solid(&mut out, at, c),
        Shape::Ring if round => return as_made(tone(c)),
        Shape::Ring if cool(c) || (c[0] == c[1] && c[1] == c[2]) => {
            // a card has its frame already, a block its edges
            if !big && a >= 0.05 && c[0] < 0.9 && c[0] > 0.0 {
                edges(&mut out, at, LINE, grey(0.0, 0.7 * a), grey(0.0, 0.7 * a));
            } else if c[0] >= 0.9 {
                edges(&mut out, at, 0.9, c, c);
            }
        }
        Shape::Ring => edges(&mut out, at, 1.0, c, c),
        // a shadow keeps its colour: the HUD's pieces are measured without it
        Shape::Soft => return as_made([c[0], c[1], c[2], (a * 1.15).min(1.0)]),
        // the flat skin's lights
        Shape::Down | Shape::Up if lum(c) > 0.3 && a < 0.35 => {}
        Shape::Right if a < 0.35 && lum(c) > 0.12 && h < 60.0 => {}
        Shape::Right if h <= 1.6 => rule(&mut out, at, a),
        Shape::Down | Shape::Up | Shape::Right => return as_made(tone(c)),
        Shape::Glow => return as_made(c),
        Shape::Corner(_) => {}
        Shape::Frame => frame(&mut out, at, r, a),
        Shape::Socket => socket(&mut out, at, a),
        Shape::Stud => stud(&mut out, at, a),
        Shape::Slab(k) => stone(&mut out, k, at, c),
        Shape::Block(k) => block(&mut out, k, at, [c[0], c[1], c[2]], a),
    }
    if is_gold(c) && matches!(s, Shape::Ring) && !round && least > 14.0 {
        // bronze let into a black line
        edges(&mut out, inset(at, 1.0), LINE, grey(0.0, 0.6 * a), grey(0.0, 0.6 * a));
    }
    out
}

/// A line cut across the stone.
fn rule(out: &mut Vec<Tinted>, [x, y, w, h]: [f32; 4], a: f32) {
    let a = a.max(0.6);
    if w >= h {
        solid(out, [x, y, w, LINE], grey(0.0, 0.8 * a));
        solid(out, [x, y + LINE, w, LINE], light(0.25 * a));
    } else {
        solid(out, [x, y, LINE, h], grey(0.0, 0.8 * a));
        solid(out, [x + LINE, y, LINE, h], light(0.25 * a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The art's rectangles lie clear of each other, of the shapes and of the
    /// white middle.
    #[test]
    fn the_art_lies_clear_of_the_shapes() {
        let n = shape::SIZE as usize;
        let mut rects: Vec<[usize; 4]> = Vec::new();
        for k in 0..5 {
            rects.push([slab_at(k)[0], slab_at(k)[1], 128, 128]);
        }
        for k in 0..7 {
            rects.push([gem_at(k)[0], gem_at(k)[1], GEM[0] * 2, GEM[1] * 2]);
        }
        rects.push([SOCKET_AT[0], SOCKET_AT[1], SOCKET[2] * 2, SOCKET[3] * 2]);
        rects.push([STUD_AT[0], STUD_AT[1], STUD[2] * 2, STUD[3] * 2]);
        let (lo, hi) = (shape::OFF as usize, shape::OFF as usize + 512);
        for (i, a) in rects.iter().enumerate() {
            let a = [a[0] - PAD, a[1] - PAD, a[0] + a[2] + PAD, a[1] + a[3] + PAD];
            assert!(a[2] <= n && a[3] <= n, "{i} in the texture");
            assert!(a[2] <= lo || a[0] >= hi || a[3] <= lo || a[1] >= hi, "{i} clear of the shapes");
            for b in &rects[i + 1..] {
                let b = [b[0] - PAD, b[1] - PAD, b[0] + b[2] + PAD, b[1] + b[3] + PAD];
                assert!(a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1], "{i}: {a:?} {b:?}");
            }
        }
    }

    /// A gauge's colour finds its gem.
    #[test]
    fn each_gauge_has_its_gem() {
        use super::super::paint::{DIM, FOE, FRIEND, MP, XP};
        assert_eq!([FOE, MP, XP, FRIEND, DIM].map(gem_of), [Gem::Red, Gem::Blue, Gem::Yellow, Gem::Green, Gem::Silver]);
    }

    /// A card stays inside its rectangle, a repeating stone covers it once, and
    /// nothing is made of a broken one.
    #[test]
    fn stone_covers_what_it_is_given() {
        let at = [30.0, 40.0, 200.0, 90.0];
        let mut out = Vec::new();
        stone(&mut out, Slab::Dark, at, [1.0; 4]);
        let area: f32 = out.iter().map(|(p, _, _)| (p[1][0] - p[0][0]) * (p[3][1] - p[0][1])).sum();
        assert!((area - 200.0 * 90.0).abs() < 0.5, "{area}");
        let card = drawn(Shape::Round, at, 5.0, super::super::paint::PANEL);
        assert!(card.iter().flat_map(|q| q.0).all(|p| p[0] >= 29.9 && p[0] <= 230.1 && p[1] >= 39.9 && p[1] <= 130.1));
        assert!(drawn(Shape::Round, [0.0, f32::NAN, 9.0, 9.0], 2.0, [1.0; 4]).is_empty());
        // the flat skin's stripe is not drawn, its gold outline is
        let gold = super::super::paint::GOLD;
        assert!(drawn(Shape::Round, [0.0, 0.0, 2.4, 20.0], 1.2, gold).is_empty());
        assert!(!drawn(Shape::Ring, at, 5.0, gold).is_empty());
    }

    #[test]
    fn the_cool_greys_are_warm_and_colours_are_left() {
        let d = ink(super::super::paint::DIM);
        assert!(d[0] > d[2] && (lum(d) - lum(super::super::paint::DIM)).abs() < 0.03);
        for c in [super::super::paint::GOLD, [1.0, 0.5, 1.0, 1.0], [0.52, 0.76, 1.0, 1.0], [1.0; 4], [0.0, 0.0, 0.0, 1.0]] {
            assert_eq!(ink(c), c);
            assert_eq!(tone(c), c);
        }
        assert_eq!(Theme::from_key(Theme::Slate.key()), Some(Theme::Slate));
    }
}

//! What the launcher's window looks like: a slab of carved stone, lit by two torches,
//! its letters cut in and laid with gold, a gem for what it is doing and one for how
//! far. All of it is worked out here from noise and light; none of it is the game's art.
//!
//! The stone is made once (`Scene::new`): a height for every pixel, and from its slopes
//! how each light falls on it. A frame is that light mixed (the torches flicker), with
//! the gems, the bar and the words that change on top.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};

/// The window in its own units, and the room round the slab for its shadow.
pub const W: f32 = 660.0;
pub const H: f32 = 420.0;
const EDGE: f32 = 24.0;
const FRAME: f32 = 24.0;

const TITLE: &[u8] = include_bytes!("../assets/Caudex-Bold.ttf");
const TEXT: &[u8] = include_bytes!("../assets/AlegreyaSans-Medium.ttf");

/// The progress bar, the gem, the two buttons and the close mark.
const BAR: [f32; 4] = [88.0, 262.0, 572.0, 290.0];
const GEM: [f32; 3] = [330.0, 88.0, 25.0];
const BUTTONS: [[f32; 4]; 2] = [[176.0, 316.0, 322.0, 350.0], [338.0, 316.0, 484.0, 350.0]];
const CLOSE: [f32; 4] = [585.0, 53.0, 609.0, 77.0];

const GOLD: [f32; 3] = [1.0, 0.80, 0.40];
const WORDS: [f32; 3] = [0.95, 0.92, 0.84];
const DIM: [f32; 3] = [0.66, 0.65, 0.62];

/// What the gem and the bar are cut from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gem {
    Sapphire,
    Emerald,
    Amber,
    Ruby,
}

impl Gem {
    fn color(self) -> [f32; 3] {
        match self {
            Gem::Sapphire => [0.16, 0.42, 0.98],
            Gem::Emerald => [0.12, 0.74, 0.34],
            Gem::Amber => [1.0, 0.58, 0.10],
            Gem::Ruby => [0.92, 0.13, 0.12],
        }
    }
}

/// How full the bar is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bar {
    /// None is known: a light goes along it.
    Seeking,
    /// From 0 to 1.
    At(f32),
    /// No bar: the buttons are in its place.
    Hidden,
}

/// One frame's words and marks.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub gem: Gem,
    pub head: String,
    /// under the bar: at its left end and its right
    pub left: String,
    pub right: String,
    pub bar: Bar,
    pub buttons: [&'static str; 2],
    pub foot: String,
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Close,
    Button(usize),
}

pub fn spot(look: &Look, x: f32, y: f32) -> Option<Spot> {
    let on = |r: [f32; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if on([CLOSE[0] - 6.0, CLOSE[1] - 6.0, CLOSE[2] + 6.0, CLOSE[3] + 6.0]) {
        return Some(Spot::Close);
    }
    (0..2).find(|&i| !look.buttons[i].is_empty() && on(BUTTONS[i])).map(Spot::Button)
}

// ---- small sums ------------------------------------------------------------------

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (fx, fy) = (fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0), fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0));
    let (ix, iy) = (ix as i32, iy as i32);
    mix(mix(hash(ix, iy, seed), hash(ix + 1, iy, seed), fx), mix(hash(ix, iy + 1, seed), hash(ix + 1, iy + 1, seed), fx), fy)
}

/// Noise over noise, from 0 to 1.
fn cloud(x: f32, y: f32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut all, mut k) = (0.0, 0.5, 0.0, 1.0);
    for o in 0..octaves {
        sum += amp * noise(x * k + o as f32 * 17.3, y * k - o as f32 * 9.1, seed + o);
        all += amp;
        amp *= 0.5;
        k *= 2.03;
    }
    sum / all
}

/// How far (x, y) is outside a box with cut corners; inside it is less than nothing.
fn cut_box(x: f32, y: f32, r: [f32; 4], cut: f32) -> f32 {
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let (hx, hy) = ((r[2] - r[0]) / 2.0, (r[3] - r[1]) / 2.0);
    let (dx, dy) = ((x - cx).abs() - hx, (y - cy).abs() - hy);
    let flat = if dx > 0.0 && dy > 0.0 { dx.hypot(dy) } else { dx.max(dy) };
    flat.max((dx + dy + cut) * std::f32::consts::FRAC_1_SQRT_2)
}

/// A groove's or a ledge's side: 0 at `d` = 0 to 1 at `d` = `w`.
fn slope(d: f32, w: f32) -> f32 {
    (d / w).clamp(0.0, 1.0)
}

// ---- a picture being drawn -------------------------------------------------------

/// Colours by what they are multiplied with, and how solid.
pub struct Frame {
    pub w: usize,
    pub h: usize,
    /// red, green, blue, alpha, premultiplied
    pub rgba: Vec<u8>,
}

struct Pen<'a> {
    k: f32,
    w: usize,
    h: usize,
    px: &'a mut [[f32; 4]],
}

impl Pen<'_> {
    fn over(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || a <= 0.0 {
            return;
        }
        let p = &mut self.px[y as usize * self.w + x as usize];
        for i in 0..3 {
            p[i] = mix(p[i], c[i], a);
        }
        p[3] = p[3].max(a.min(1.0));
    }

    fn add(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let p = &mut self.px[y as usize * self.w + x as usize];
        for i in 0..3 {
            p[i] += c[i] * a;
        }
    }

    /// Every pixel of box `r` in the window's own units, with its middle there.
    fn each(&mut self, r: [f32; 4], mut f: impl FnMut(&mut Self, i32, i32, f32, f32)) {
        let k = self.k;
        for y in (r[1] * k).floor() as i32..(r[3] * k).ceil() as i32 {
            for x in (r[0] * k).floor() as i32..(r[2] * k).ceil() as i32 {
                f(self, x, y, (x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
            }
        }
    }
}

/// `s`'s glyphs with the first at `x`, on the line `y`, handed over a pixel at a time;
/// how wide it is. All in pixels.
fn glyphs(font: &FontRef, size: f32, s: &str, x: f32, y: f32, track: f32, mut f: impl FnMut(i32, i32, f32)) -> f32 {
    let scaled = font.as_scaled(PxScale::from(size));
    let (mut at, mut last) = (x, None);
    for c in s.chars() {
        let id = scaled.glyph_id(c);
        if let Some(l) = last {
            at += scaled.kern(l, id) + track;
        }
        if let Some(o) = font.outline_glyph(id.with_scale_and_position(size, point(at, y))) {
            let b = o.px_bounds();
            o.draw(|gx, gy, v| f(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, v.min(1.0)));
        }
        at += scaled.h_advance(id);
        last = Some(id);
    }
    at - x
}

fn blur(a: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut out = a.to_vec();
    if r == 0 {
        return out;
    }
    for _ in 0..2 {
        let mut t = vec![0.0; a.len()];
        for y in 0..h {
            let row = &out[y * w..(y + 1) * w];
            let mut sum: f32 = row[..r.min(w)].iter().sum();
            for x in 0..w {
                if x + r < w {
                    sum += row[x + r];
                }
                if x > r {
                    sum -= row[x - r - 1];
                }
                t[y * w + x] = sum / (2 * r + 1) as f32;
            }
        }
        for x in 0..w {
            let mut sum: f32 = (0..r.min(h)).map(|y| t[y * w + x]).sum();
            for y in 0..h {
                if y + r < h {
                    sum += t[(y + r) * w + x];
                }
                if y > r {
                    sum -= t[(y - r - 1) * w + x];
                }
                out[y * w + x] = sum / (2 * r + 1) as f32;
            }
        }
    }
    out
}

// ---- the stone -------------------------------------------------------------------

pub struct Scene {
    k: f32,
    w: usize,
    h: usize,
    /// the stone by daylight, by the left torch and by the right
    day: Vec<[f32; 3]>,
    torch: [Vec<[f32; 3]>; 2],
    /// how solid each pixel is, and how dark its shadow
    solid: Vec<f32>,
    shade: Vec<f32>,
    title: FontRef<'static>,
    text: FontRef<'static>,
}

impl Scene {
    /// The window's stone at `k` pixels a unit, with the bar's socket in it or not.
    pub fn new(k: f32, socket: bool) -> Scene {
        let title = FontRef::try_from_slice(TITLE).expect("the title's font");
        let text = FontRef::try_from_slice(TEXT).expect("the text's font");
        let (w, h) = ((W * k).round() as usize, (H * k).round() as usize);
        let n = w * h;
        // the letters cut in it, and the marks that go with them
        let mut cut = vec![0.0f32; n];
        let mut carve = |s: &str, size: f32, y: f32, track: f32, font: &FontRef| {
            let wide = glyphs(font, size * k, s, 0.0, 0.0, track * k, |_, _, _| {});
            let x = (w as f32 - wide) / 2.0;
            glyphs(font, size * k, s, x, y * k, track * k, |x, y, v| {
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                    let p = &mut cut[y as usize * w + x as usize];
                    *p = p.max(v);
                }
            });
            (x / k, wide / k)
        };
        carve("EverQuest", 58.0, 163.0, 1.2, &title);
        let (x, wide) = carve("ONLINE ADVENTURES", 19.0, 190.0, 4.6, &title);
        // a line that tapers to each side of the smaller words
        for (from, to) in [(x - 16.0, x - 92.0), (x + wide + 16.0, x + wide + 92.0)] {
            let (a, b) = (from.min(to), from.max(to));
            for py in 0..h {
                let y = (py as f32 + 0.5) / k;
                if (y - 183.5).abs() > 4.0 {
                    continue;
                }
                for px in (a * k) as usize..(b * k) as usize {
                    let x = (px as f32 + 0.5) / k;
                    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
                    let half = 1.5 * (1.0 - t).powf(0.7);
                    let gem = 3.6 - (x - from - (to - from) * 0.09).abs() - (y - 183.5).abs();
                    let v = ((half - (y - 183.5).abs()) * k + 0.5).clamp(0.0, 1.0).max((gem * k).clamp(0.0, 1.0));
                    cut[py * w + px] = cut[py * w + px].max(v);
                }
            }
        }
        // cut with sloped sides: deeper in the middle of a stroke
        let soft = blur(&cut, w, h, (1.1 * k).round().max(1.0) as usize);
        let wide = blur(&cut, w, h, (2.6 * k).round() as usize);

        let slab = [EDGE, EDGE, W - EDGE, H - EDGE];
        let inner = [EDGE + FRAME, EDGE + FRAME, W - EDGE - FRAME, H - EDGE - FRAME];
        let studs = [[inner[0] - 7.5, inner[1] - 7.5], [inner[2] + 7.5, inner[1] - 7.5], [inner[0] - 7.5, inner[3] + 7.5], [inner[2] + 7.5, inner[3] + 7.5]];
        let mut high = vec![0.0f32; n];
        let mut base = vec![[0.0f32; 3]; n];
        let mut solid = vec![0.0f32; n];
        let mut metal = vec![0.0f32; n];
        let mut dark = vec![1.0f32; n];
        for py in 0..h {
            for px in 0..w {
                let i = py * w + px;
                let (x, y) = ((px as f32 + 0.5) / k, (py as f32 + 0.5) / k);
                // the slab's edge is chipped
                let chip = (cloud(x * 0.09, y * 0.09, 5, 4) - 0.5) * 5.0 + step(0.66, 0.80, cloud(x * 0.035, y * 0.035, 31, 2)) * 3.0;
                let out = cut_box(x, y, slab, 13.0) + chip.max(-1.0);
                solid[i] = (0.5 - out * k).clamp(0.0, 1.0);
                if solid[i] == 0.0 {
                    continue;
                }
                let inside = -cut_box(x, y, inner, 7.0) + (cloud(x * 0.16, y * 0.16, 8, 2) - 0.5) * 1.1;
                let framed = inside < 0.0;
                // the grain: broad swells, pits and fine tooth
                let swell = cloud(x * 0.028, y * 0.034, 11, 5);
                let tooth = cloud(x * 0.42, y * 0.42, 23, 3);
                let pit = step(0.63, 0.78, cloud(x * 0.19 + 40.0, y * 0.19, 47, 3));
                let vein = {
                    let (a, b) = (x + 26.0 * cloud(x * 0.02, y * 0.02, 71, 3), y + 26.0 * cloud(x * 0.02 + 9.0, y * 0.02, 73, 3));
                    let r = (cloud(a * 0.013, b * 0.013, 79, 4) - 0.5).abs();
                    1.0 - step(0.0, 0.010, r)
                };
                let mut z = swell * 7.0 + tooth * 0.95 - pit * 1.1;
                let mut c;
                if framed {
                    // dressed blocks, set round it
                    c = [0.335, 0.335, 0.340];
                    z += 7.0 * slope(-out, 4.5) - 5.5 * (1.0 - slope(-inside, 3.5));
                    let along = if x > inner[0] && x < inner[2] { (x - W / 2.0, 88.0) } else { (y - H / 2.0, 82.0) };
                    let corner = (x < inner[0] || x > inner[2]) && (y < inner[1] || y > inner[3]);
                    if !corner {
                        let at = along.0 / along.1 + 0.5 + (cloud(x * 0.3, y * 0.3, 53, 2) - 0.5) * 0.012;
                        let gap = (at - at.round()).abs() * along.1;
                        z -= 3.2 * (1.0 - slope(gap - 0.5, 1.7));
                        // each block its own stone
                        let block = hash(at.round() as i32 * 2 + at.fract().signum() as i32 + at.floor() as i32, (x > W / 2.0) as i32 * 2 + (y > H / 2.0) as i32, 97);
                        c = c.map(|v| v * (0.90 + 0.18 * block));
                        z += block * 1.2;
                    }
                } else {
                    // the slab let into it, darker, with worn cracks
                    c = [0.126, 0.127, 0.134];
                    z -= 5.0 * slope(inside, 3.0);
                    z -= vein * 1.9 * step(0.0, 16.0, inside);
                    dark[i] *= mix(0.42, 1.0, step(0.0, 15.0, inside));
                    c = c.map(|v| v * (0.82 + 0.42 * swell) * (1.0 - 0.30 * vein));
                }
                c = c.map(|v| v * (0.90 + 0.20 * tooth) * (1.0 - 0.25 * pit));
                // damp and warm patches
                let patch = cloud(x * 0.017 + 3.0, y * 0.021, 61, 3) - 0.5;
                c = [c[0] * (1.0 + 0.16 * patch), c[1], c[2] * (1.0 - 0.16 * patch)];
                // the bar's socket and the gem's
                let bar = if socket { -cut_box(x, y, [BAR[0] - 4.0, BAR[1] - 4.0, BAR[2] + 4.0, BAR[3] + 4.0], 5.0) } else { -99.0 };
                let rim = 1.0 - (bar + 3.6).abs() / 3.6;
                if rim > 0.0 {
                    z += 2.6 * rim.min(0.7);
                    c = [mix(c[0], 0.30, 0.55), mix(c[1], 0.30, 0.55), mix(c[2], 0.305, 0.55)];
                }
                if bar > 0.0 {
                    z -= 5.5 * slope(bar, 2.4);
                    let d = slope(bar, 4.0);
                    c = c.map(|v| v * mix(0.8, 0.16, d));
                }
                let far = (x - GEM[0]).hypot(y - GEM[1]) - GEM[2];
                let ring = 1.0 - (far - 6.5).abs() / 6.0;
                if ring > 0.0 {
                    z += 6.0 * (1.0 - (1.0 - ring).powi(2)).max(0.0);
                    metal[i] = metal[i].max((ring * 6.0 * k).clamp(0.0, 1.0));
                    // beads round it
                    let turn = (y - GEM[1]).atan2(x - GEM[0]) / std::f32::consts::TAU * 28.0;
                    let bead = ((turn - turn.round()) * 7.4).hypot(far - 6.5);
                    z += 1.7 * (1.0 - (bead / 2.6).powi(2)).max(0.0);
                } else if far < 1.0 {
                    z -= 5.0;
                    c = c.map(|v| v * 0.2);
                } else {
                    dark[i] *= mix(0.55, 1.0, step(12.0, 24.0, far));
                }
                for s in studs {
                    let r = (x - s[0]).hypot(y - s[1]);
                    if r < 6.4 {
                        z += 5.0 * (1.0 - (r / 6.4).powi(2)).sqrt() + 1.0;
                        metal[i] = metal[i].max(((6.4 - r) * k).clamp(0.0, 1.0));
                    } else {
                        dark[i] *= mix(0.5, 1.0, step(6.0, 10.5, r));
                    }
                }
                // the letters
                z -= 6.5 * soft[i];
                dark[i] *= 1.0 - 0.45 * (wide[i] - cut[i]).max(0.0);
                high[i] = z;
                base[i] = c;
            }
        }
        // the light on it
        let sun = unit([-0.35, -0.62, 0.70]);
        let mut day = vec![[0.0f32; 3]; n];
        let mut torch = [vec![[0.0f32; 3]; n], vec![[0.0f32; 3]; n]];
        for py in 0..h {
            for px in 0..w {
                let i = py * w + px;
                if solid[i] == 0.0 {
                    continue;
                }
                let at = |x: usize, y: usize| {
                    let j = y * w + x;
                    if solid[j] == 0.0 { high[i] - 1.0 } else { high[j] }
                };
                let gx = (at((px + 1).min(w - 1), py) - at(px.saturating_sub(1), py)) * 0.5 * k;
                let gy = (at(px, (py + 1).min(h - 1)) - at(px, py.saturating_sub(1))) * 0.5 * k;
                let nrm = unit([-gx, -gy, 1.55]);
                let (x, y) = ((px as f32 + 0.5) / k, (py as f32 + 0.5) / k);
                let gold = cut[i];
                let m = metal[i];
                let c: [f32; 3] = std::array::from_fn(|j| mix(mix(base[i][j], [0.86, 0.60, 0.22][j], gold), [0.42, 0.29, 0.14][j], m));
                let shine = (gold + m).min(1.0);
                let lit = |to: [f32; 3], power: f32, tint: [f32; 3]| -> [f32; 3] {
                    let d = dot(nrm, to).max(0.0);
                    let half = unit([to[0], to[1], to[2] + 1.0]);
                    let s = dot(nrm, half).max(0.0).powf(mix(18.0, 26.0, shine)) * mix(0.05, 0.85, shine);
                    std::array::from_fn(|j| (c[j] * d + s * mix(0.5, [1.0, 0.82, 0.48][j], shine)) * power * tint[j] * dark[i])
                };
                let d = lit(sun, 1.12, [0.88, 0.95, 1.08]);
                // what no light reaches is not black
                day[i] = std::array::from_fn(|j| d[j] + c[j] * [0.30, 0.31, 0.36][j] * dark[i] + c[j] * gold * 0.30);
                for (t, side) in torch.iter_mut().zip([-1.0f32, 1.0]) {
                    let from = [W / 2.0 + side * 292.0, 96.0, 74.0];
                    let v = [from[0] - x, from[1] - y, from[2]];
                    let r = dot(v, v).sqrt();
                    let power = 1.0 / (1.0 + (r / 105.0).powi(2)) * 2.5;
                    t[i] = lit(unit(v), power, [1.30, 0.70, 0.30]);
                }
            }
        }
        let fall = (7.0 * k) as usize;
        let mut shade = vec![0.0; n];
        for y in fall..h {
            shade[y * w..(y + 1) * w].copy_from_slice(&solid[(y - fall) * w..(y - fall + 1) * w]);
        }
        let shade = blur(&shade, w, h, (7.0 * k) as usize);
        Scene { k, w, h, day, torch, solid, shade, title, text }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    /// The window `t` seconds after it came up, with the pointer on `over`, held `down`.
    pub fn draw(&self, look: &Look, t: f32, over: Option<Spot>, down: bool) -> Frame {
        let flick = |seed: u32, base: f32| base * (0.80 + 0.24 * noise(t * 5.2, 0.5, seed) + 0.16 * noise(t * 13.0, 0.5, seed + 1));
        let (l, r) = (flick(301, 1.0), flick(401, 1.0));
        let mut px = vec![[0.0f32; 4]; self.w * self.h];
        let part = px.len().div_ceil(4);
        std::thread::scope(|t| {
            for (n, px) in px.chunks_mut(part).enumerate() {
                t.spawn(move || {
                    for (i, p) in px.iter_mut().enumerate() {
                        let i = n * part + i;
                        let (d, a, b) = (self.day[i], self.torch[0][i], self.torch[1][i]);
                        *p = [d[0] + a[0] * l + b[0] * r, d[1] + a[1] * l + b[1] * r, d[2] + a[2] * l + b[2] * r, self.solid[i]];
                    }
                });
            }
        });
        let mut pen = Pen { k: self.k, w: self.w, h: self.h, px: &mut px };
        self.gem(&mut pen, look.gem, t);
        if look.bar != Bar::Hidden {
            self.bar(&mut pen, look, t);
        }
        let mid = W / 2.0;
        self.words(&mut pen, &self.title, 25.0, &look.head, mid, 243.0, 0.5, if look.gem == Gem::Ruby { [1.0, 0.62, 0.50] } else { GOLD });
        if look.bar == Bar::Hidden {
            self.words(&mut pen, &self.text, 18.0, &look.left, mid, 272.0, 0.5, WORDS);
            self.words(&mut pen, &self.text, 18.0, &look.right, mid, 294.0, 0.5, WORDS);
        } else if look.right.is_empty() {
            self.words(&mut pen, &self.text, 18.0, &look.left, mid, 319.0, 0.5, WORDS);
        } else {
            self.words(&mut pen, &self.text, 18.0, &look.left, BAR[0], 319.0, 0.0, WORDS);
            self.words(&mut pen, &self.text, 18.0, &look.right, BAR[2], 319.0, 1.0, WORDS);
        }
        self.words(&mut pen, &self.text, 14.5, &look.foot, mid, 365.0, 0.5, DIM);
        for (i, s) in look.buttons.iter().enumerate() {
            if !s.is_empty() {
                let on = over == Some(Spot::Button(i));
                self.button(&mut pen, BUTTONS[i], s, on, on && down);
            }
        }
        self.close(&mut pen, over == Some(Spot::Close));
        self.done(&px)
    }

    fn done(&self, px: &[[f32; 4]]) -> Frame {
        let mut rgba = vec![0u8; px.len() * 4];
        let part = px.len().div_ceil(4);
        std::thread::scope(|t| {
            for ((out, px), shade) in rgba.chunks_mut(part * 4).zip(px.chunks(part)).zip(self.shade.chunks(part)) {
                t.spawn(move || {
                    for ((o, p), &shade) in out.as_chunks_mut::<4>().0.iter_mut().zip(px).zip(shade) {
                        *o = finish(*p, shade * 0.62);
                    }
                });
            }
        });
        Frame { w: self.w, h: self.h, rgba }
    }

    /// The cut gem in its ring: facets round a table, lit from within.
    fn gem(&self, pen: &mut Pen, gem: Gem, t: f32) {
        let [cx, cy, r] = GEM;
        let c = gem.color();
        let glow = 0.80 + 0.20 * (t * 2.4).sin();
        pen.each([cx - 90.0, cy - 60.0, cx + 90.0, cy + 90.0], |p, px, py, x, y| {
            let d = (x - cx).hypot(y - cy);
            let v = (1.0 - (d - r).max(0.0) / 62.0).max(0.0).powi(3) * 0.17 * glow;
            if d > r && p.px[py.max(0) as usize * p.w + px.max(0) as usize % p.w][3] > 0.5 {
                p.add(px, py, c, v);
            }
        });
        let k = pen.k;
        pen.each([cx - r - 1.0, cy - r - 1.0, cx + r + 1.0, cy + r + 1.0], |p, px, py, x, y| {
            let (dx, dy) = (x - cx, y - cy);
            let d = dx.hypot(dy);
            let solid = ((r - d) * k + 0.5).clamp(0.0, 1.0);
            if solid <= 0.0 {
                return;
            }
            // four looks at each pixel: the facets' edges are sharp
            let mut bright = 0.0;
            for (ox, oy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                bright += facet((dx + ox / k) / r, (dy + oy / k) / r) / 4.0;
            }
            let edge = 1.0 - 0.55 * step(r - 2.6, r, d);
            let deep = 0.62 + 0.55 * (1.0 - d / r) * glow;
            let white = (step(0.90, 1.08, bright) * 0.45 + (1.0 - ((dx + r * 0.30).hypot((dy + r * 0.40) * 1.5) / (r * 0.24))).clamp(0.0, 1.0) * 0.85).min(1.0);
            let col: [f32; 3] = std::array::from_fn(|i| mix(c[i] * bright * deep * 1.35 + 0.02, 1.0, white * 0.8) * edge);
            p.over(px, py, col, solid);
        });
    }

    fn bar(&self, pen: &mut Pen, look: &Look, t: f32) {
        let c = look.gem.color();
        let [x0, y0, x1, y1] = BAR;
        let k = pen.k;
        let (full, seeking) = match look.bar {
            Bar::At(v) => (x0 + (x1 - x0) * v.clamp(0.0, 1.0), false),
            _ => (x1, true),
        };
        let mid = (y0 + y1) / 2.0;
        pen.each([x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0], |p, px, py, x, y| {
            let solid = (-cut_box(x, y, [x0, y0, x1, y1], 4.0) * k + 0.5).clamp(0.0, 1.0);
            if solid <= 0.0 {
                return;
            }
            let v = (y - y0) / (y1 - y0);
            if seeking {
                let at = x0 - 90.0 + (x1 - x0 + 180.0) * ((t * 0.42) % 1.0);
                let near = (1.0 - (x - at).abs() / 88.0).max(0.0);
                p.add(px, py, c, near * near * solid * (0.95 - 1.2 * (v - 0.5).abs()));
                return;
            }
            // cut to a point where it ends
            let tip = full - (y - mid).abs() * 0.42;
            let on = ((tip - x) * k + 0.5).clamp(0.0, 1.0) * solid;
            if on > 0.0 {
                // a long gem: a bevel over and under, facets along it
                let light = if v < 0.22 {
                    1.24
                } else if v > 0.80 {
                    0.42
                } else {
                    // long lozenges, each half turned a little from the next
                    let (u, w) = ((x - x0) / 58.0, (v - 0.51) / 0.58);
                    let (a, b) = ((u + w).rem_euclid(1.0), (u - w).rem_euclid(1.0));
                    let turned = ((a < 0.5) as i32 + (b < 0.5) as i32) as f32;
                    0.84 + 0.13 * (turned - 1.0) - 0.16 * w
                };
                let run = (1.0 - ((x - (x0 - 60.0 + (x1 - x0 + 240.0) * ((t * 0.36) % 1.0))).abs() / 46.0)).max(0.0).powi(2) * 0.38;
                let line = (1.0 - ((v - 0.17) / 0.075).abs()).clamp(0.0, 1.0) * 0.50;
                let end = 1.0 - (tip - x).clamp(0.0, 5.0) / 5.0;
                let col: [f32; 3] = std::array::from_fn(|i| mix(c[i] * light + 0.02, 1.0, (line + run * 0.6 + end * 0.35).min(0.9)));
                p.over(px, py, col, on);
            }
            // its light on the socket before it
            let past = x - tip;
            if past > 0.0 && full > x0 + 1.0 {
                p.add(px, py, c, (1.0 - past / 34.0).max(0.0).powi(2) * 0.30 * solid);
            }
        });
    }

    /// `s` at `x` (its left, middle or right by `side`), a dark edge round it.
    #[allow(clippy::too_many_arguments)]
    fn words(&self, pen: &mut Pen, font: &FontRef, size: f32, s: &str, x: f32, y: f32, side: f32, c: [f32; 3]) {
        if s.is_empty() {
            return;
        }
        let k = pen.k;
        let wide = glyphs(font, size * k, s, 0.0, 0.0, 0.0, |_, _, _| {});
        let at = x * k - wide * side;
        let r = (1.3 * k).round().max(1.0) as i32;
        for dy in -r..=r + (0.8 * k) as i32 {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + r {
                    glyphs(font, size * k, s, at, y * k, 0.0, |px, py, v| pen.over(px + dx, py + dy, [0.02, 0.018, 0.015], v * 0.34));
                }
            }
        }
        glyphs(font, size * k, s, at, y * k, 0.0, |px, py, v| pen.over(px, py, c, v));
    }

    fn button(&self, pen: &mut Pen, r: [f32; 4], s: &str, on: bool, down: bool) {
        let k = pen.k;
        pen.each([r[0] - 2.0, r[1] - 2.0, r[2] + 2.0, r[3] + 3.0], |p, px, py, x, y| {
            let d = -cut_box(x, y, r, 5.0);
            let edge = ((d + 1.8) * k).clamp(0.0, 1.0);
            p.over(px, py, [0.015, 0.014, 0.013], edge * 0.85);
            let solid = (d * k + 0.5).clamp(0.0, 1.0);
            if solid <= 0.0 {
                return;
            }
            let grain = cloud(x * 0.06, y * 0.07, 131, 4) * 0.7 + cloud(x * 0.5, y * 0.5, 137, 2) * 0.3;
            let mut v = 0.205 + 0.16 * (grain - 0.5) + if on { 0.065 } else { 0.0 };
            if d < 3.0 {
                let up = (y - (r[1] + r[3]) / 2.0) / (r[3] - r[1]) + (x - (r[0] + r[2]) / 2.0) / (r[2] - r[0]) * 0.35;
                let lit = if up < 0.0 { 1.0 } else { -1.0 };
                v += 0.13 * lit * if down { -1.0 } else { 1.0 };
            }
            p.over(px, py, [v * 1.03, v, v * 0.97], solid);
        });
        let y = (r[1] + r[3]) / 2.0 + 6.4 + if down { 1.0 } else { 0.0 };
        self.words(pen, &self.title, 18.0, s, (r[0] + r[2]) / 2.0, y, 0.5, if on { [1.0, 0.90, 0.62] } else { GOLD });
    }

    fn close(&self, pen: &mut Pen, on: bool) {
        let k = pen.k;
        let (cx, cy) = ((CLOSE[0] + CLOSE[2]) / 2.0, (CLOSE[1] + CLOSE[3]) / 2.0);
        for (off, c, a) in [(0.9, [0.45, 0.45, 0.46], 0.35), (0.0, if on { GOLD } else { [0.60, 0.56, 0.48] }, if on { 1.0 } else { 0.75 })] {
            pen.each(CLOSE, |p, px, py, x, y| {
                let (dx, dy) = ((x - cx).abs(), (y - cy - off).abs());
                if dx.max(dy) < 5.6 {
                    let d = (dx - dy).abs() * std::f32::consts::FRAC_1_SQRT_2;
                    p.over(px, py, c, ((1.15 - d) * k + 0.5).clamp(0.0, 1.0) * a);
                }
            });
        }
    }
}

/// How bright a round cut gem's face is at (x, y) of a circle of 1: an eight-sided
/// table, eight points round it, and the kites and halves down to its girdle.
fn facet(x: f32, y: f32) -> f32 {
    use std::f32::consts::PI;
    let (d, turn) = (x.hypot(y), y.atan2(x));
    let part = (turn / (PI / 4.0)).floor();
    // from the middle of an eighth, and how far along its side
    let mid = (part + 0.5) * PI / 4.0;
    let off = turn - mid;
    let (along, across) = (d * off.cos(), d * off.sin());
    let table = 0.52;
    if along < table {
        // light through the table, off the back of the stone
        let back = ((turn + PI / 8.0) / (PI / 4.0)).floor();
        let star = (d * 3.1 + (off.abs() * 2.0)).fract();
        return 0.74 + 0.30 * step(-0.5, 0.55, -(x * 0.55 + y)) + 0.09 * (hash(back as i32, (star > 0.5) as i32, 3) - 0.5);
    }
    let face = |a: f32, tilt: f32| 0.56 - 0.50 * tilt * (a.cos() * 0.42 + a.sin() * 0.90);
    // a point's triangle stands on the table's side
    let point = 0.80;
    let half = 0.215 * (1.0 - (along - table) / (point - table));
    if along < point && across.abs() < half {
        return face(mid, 0.72) + 0.10;
    }
    // the kite at the corner between two, down to the girdle, then the halves by it
    let corner = if off > 0.0 { (part + 1.0) * PI / 4.0 } else { part * PI / 4.0 };
    let to = (turn - corner).abs();
    let low = 0.66 + 0.34 * (to / (PI / 8.0)).min(1.0);
    if d < 1.02 - 0.30 * (to / (PI / 8.0)) || d < low {
        face(corner, 1.0)
    } else {
        face(corner + (turn - corner).signum() * PI / 16.0, 1.18) - 0.08
    }
}

/// A pixel as the screen has it, over `under` of shadow: bright light rolls off.
fn finish(p: [f32; 4], under: f32) -> [u8; 4] {
    let a = p[3].min(1.0);
    let c = |v: f32| {
        let v = v.max(0.0);
        let v = if v > 0.72 { 0.72 + 0.28 * (1.0 - (-(v - 0.72) / 0.28).exp()) } else { v };
        (v.powf(0.92) * a * 255.0 + 0.5) as u8
    };
    [c(p[0]), c(p[1]), c(p[2]), ((a + (1.0 - a) * under) * 255.0 + 0.5) as u8]
}

/// The launcher's icon, `n` pixels a side: its gem in its ring.
pub fn icon(n: usize, gem: Gem) -> Frame {
    let far = 4;
    let size = n * far;
    let c = gem.color();
    let ring = if n < 32 { 0.15 } else { 0.19 };
    let (sun, r) = (unit([-0.45, -0.65, 0.62]), 1.0 - ring - 0.05);
    let mut sums = vec![[0.0f32; 4]; n * n];
    for py in 0..size {
        for px in 0..size {
            let (x, y) = ((px as f32 + 0.5) / size as f32 * 2.0 - 1.0, (py as f32 + 0.5) / size as f32 * 2.0 - 1.0);
            let d = x.hypot(y);
            let p = if d > 0.98 {
                continue;
            } else if d > r {
                // the ring: round across, with its beads
                let t = ((d - r) / (0.98 - r)) * 2.0 - 1.0;
                let turn = y.atan2(x) / std::f32::consts::TAU * 16.0;
                let bead = if n >= 48 { (1.0 - ((turn - turn.round()).abs() * 2.6).powi(2) - t * t).max(0.0) * 0.5 } else { 0.0 };
                let nrm = unit([x / d * t * 1.1, y / d * t * 1.1, 0.75 + bead]);
                let light = dot(nrm, sun).max(0.0);
                let s = light.powi(14) * 0.65;
                let dark = 1.0 - 0.75 * step(0.55, 1.0, t.abs());
                std::array::from_fn(|i| ([0.93, 0.66, 0.25][i] * (0.22 + 0.95 * light) + s * [1.0, 0.86, 0.55][i]) * dark)
            } else {
                let b = facet(x / r, y / r);
                let deep = 0.75 + 0.45 * (1.0 - d / r);
                let white = step(0.90, 1.08, b) * 0.4 + (1.0 - (x + r * 0.3).hypot((y + r * 0.42) * 1.5) / (r * 0.26)).clamp(0.0, 1.0) * 0.8;
                let edge = 1.0 - 0.6 * step(r * 0.90, r, d);
                std::array::from_fn::<f32, 3, _>(|i| mix(c[i] * b * deep * 1.45, 1.0, white.min(1.0) * 0.85) * edge)
            };
            let o = &mut sums[py / far * n + px / far];
            for i in 0..3 {
                o[i] += p[i];
            }
            o[3] += 1.0;
        }
    }
    let all = (far * far) as f32;
    let rgba = sums.iter().flat_map(|p| finish([p[0] / p[3].max(1.0), p[1] / p[3].max(1.0), p[2] / p[3].max(1.0), p[3] / all], 0.0)).collect();
    Frame { w: n, h: n, rgba }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-6);
    a.map(|v| v / l)
}

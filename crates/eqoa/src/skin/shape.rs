//! The modern skin's shapes: rounded panels, outlines, soft shadows, glows and
//! fades, antialiased at any window size. One small texture, made at start in
//! place of the layer's white texel, holds them all; its middle is the white
//! texel still, so a solid fill (uv 0.5, 0.5) is what it was, and everything
//! that can fill a rectangle can draw a shape from the same texture. A shape is
//! nine quads (`quads`): its corners at their own size, its sides and middle
//! stretched.

/// The atlas's side in texels.
pub const SIZE: u32 = 1024;
/// Where the shapes begin in it, both ways: they are its middle 512 texels, the
/// Stone theme's art (`stone::lay`) round them.
pub const OFF: f32 = 256.0;
/// The rounded shapes' corner radius in texels, and the clear margin round them
/// their edges fade into.
const R: f32 = 32.0;
const M: f32 = 4.0;
/// Half the width of an edge's fade: about a screen pixel either side at the
/// sizes windows are played at.
const AA: f32 = 1.4;
/// The soft shapes' corner, and the glow's radius.
const S: f32 = 70.0;

/// Where each shape is among them (its top left corner, texels). The solid
/// middle is 160..352 by 160..352.
const ROUND: [f32; 2] = [2.0, 2.0];
const RING: [f32; 2] = [82.0, 2.0];
const SOFT: [f32; 2] = [162.0, 2.0];
const GLOW: [f32; 2] = [312.0, 2.0];
const CORNER: [f32; 2] = [2.0, 90.0];
const ACROSS: [f32; 2] = [2.0, 370.0];
const DOWN: [f32; 2] = [420.0, 160.0];
const RAMP: f32 = 128.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// a filled rounded rectangle
    Round,
    /// its outline alone
    Ring,
    /// a rounded rectangle blurred to nothing at its edges (a shadow)
    Soft,
    /// an ellipse of light, full in the middle
    Glow,
    /// a fill full at the left (top, bottom) and gone at the other side
    Right,
    Down,
    Up,
    /// what a rounded corner leaves of its square: 0 top left, then clockwise
    Corner(u8),
    /// The Stone theme's own (`stone`): a frame of stone `r` wide round nothing,
    /// the game's slot, a corner's stud, plain stone, a dressed block.
    Frame,
    Socket,
    Stud,
    Slab(super::stone::Slab),
    Block(super::stone::Slab),
}

/// One quad's corners in frame pixels and in the atlas, in fan order.
pub type Piece = ([[f32; 2]; 4], [[f32; 2]; 4]);

/// A `Piece` and its colour.
pub type Tinted = ([[f32; 2]; 4], [[f32; 2]; 4], [f32; 4]);

/// `shape` over (x, y, w, h) as the theme has it (`stone::on`).
pub fn drawn(shape: Shape, at: [f32; 4], r: f32, color: [f32; 4]) -> Vec<Tinted> {
    if super::stone::on() {
        return super::stone::drawn(shape, at, r, color);
    }
    quads(shape, at, r).into_iter().map(|(p, uv)| (p, uv, color)).collect()
}

/// Texels `t` over `p`, both x0, y0, x1, y1.
pub fn piece(p: [f32; 4], t: [f32; 4]) -> Piece {
    let u = t.map(|v| v / SIZE as f32);
    ([[p[0], p[1]], [p[2], p[1]], [p[2], p[3]], [p[0], p[3]]], [[u[0], u[1]], [u[2], u[1]], [u[2], u[3]], [u[0], u[3]]])
}

/// `piece`, its texels among the shapes'.
fn inner(p: [f32; 4], t: [f32; 4]) -> Piece {
    piece(p, t.map(|v| v + OFF))
}

/// `shape` over the rectangle (x, y, w, h), its corners `r` round.
pub fn quads(shape: Shape, [x, y, w, h]: [f32; 4], r: f32) -> Vec<Piece> {
    if w <= 0.0 || h <= 0.0 || ![x, y, w, h, r].iter().all(|v| v.is_finite()) {
        return Vec::new();
    }
    let nine = |at: [f32; 2], corner: f32, margin: f32| {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.01);
        // the margin past the rectangle's edge, at the corner's own scale
        let m = margin * r / corner;
        let (xs, ys) = ([x - m, x + r, x + w - r, x + w + m], [y - m, y + r, y + h - r, y + h + m]);
        let span = corner + margin;
        let t = |o: f32| [o, o + span, o + span, o + 2.0 * span];
        let (us, vs) = (t(at[0]), t(at[1]));
        let mut out = Vec::with_capacity(9);
        for j in 0..3 {
            for i in 0..3 {
                if xs[i + 1] - xs[i] > 0.001 && ys[j + 1] - ys[j] > 0.001 {
                    out.push(inner([xs[i], ys[j], xs[i + 1], ys[j + 1]], [us[i], vs[j], us[i + 1], vs[j + 1]]));
                }
            }
        }
        out
    };
    let one = |at: [f32; 2], tw: f32, th: f32| vec![inner([x, y, x + w, y + h], [at[0], at[1], at[0] + tw, at[1] + th])];
    match shape {
        Shape::Round => nine(ROUND, R, M),
        Shape::Ring => nine(RING, R, M),
        Shape::Soft => nine(SOFT, S, 0.0),
        Shape::Glow => one(GLOW, 2.0 * S, 2.0 * S),
        Shape::Right => one(ACROSS, RAMP, 4.0),
        Shape::Down => one(DOWN, 4.0, RAMP),
        Shape::Up => vec![inner([x, y, x + w, y + h], [DOWN[0], DOWN[1] + RAMP, DOWN[0] + 4.0, DOWN[1]])],
        Shape::Corner(k) => {
            let [l, t] = CORNER;
            let (a, b, c, d) = (l, t, l + R, t + R);
            let uv = match k & 3 {
                0 => [a, b, c, d],
                1 => [c, b, a, d],
                2 => [c, d, a, b],
                _ => [a, d, c, b],
            };
            vec![inner([x, y, x + w, y + h], uv)]
        }
        // the flat skin has none of these but the frame, its outline
        Shape::Frame => nine(RING, R, M),
        Shape::Socket | Shape::Stud | Shape::Slab(_) | Shape::Block(_) => Vec::new(),
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The atlas: white everywhere, the shapes in its alpha, and `art` round them.
pub fn atlas(art: &super::stone::Art) -> Vec<u8> {
    let n = SIZE as usize;
    let mut a = vec![0f32; n * n];
    let mut put = |at: [f32; 2], w: f32, h: f32, f: &dyn Fn(f32, f32) -> f32| {
        for j in 0..h as usize {
            for i in 0..w as usize {
                a[((at[1] + OFF) as usize + j) * n + (at[0] + OFF) as usize + i] = f(i as f32 + 0.5, j as f32 + 0.5).clamp(0.0, 1.0);
            }
        }
    };
    let c = R + M;
    // how far inside the disc of radius `r` round the shape's middle
    let inside = move |x: f32, y: f32, r: f32| r - ((x - c).powi(2) + (y - c).powi(2)).sqrt();
    let edge = |d: f32| (d + AA) / (2.0 * AA);
    put(ROUND, 2.0 * c, 2.0 * c, &|x, y| edge(inside(x, y, R)));
    put(RING, 2.0 * c, 2.0 * c, &|x, y| edge(inside(x, y, R)).min(edge(-inside(x, y, R - 5.0))));
    put(SOFT, 2.0 * S, 2.0 * S, &|x, y| ease(1.0 - ((x - S).powi(2) + (y - S).powi(2)).sqrt() / S));
    put(GLOW, 2.0 * S, 2.0 * S, &|x, y| ease(1.0 - ((x - S).powi(2) + (y - S).powi(2)).sqrt() / S).powf(1.4));
    put(CORNER, R, R, &|x, y| 1.0 - edge(R - ((x - R).powi(2) + (y - R).powi(2)).sqrt()));
    put(ACROSS, RAMP + 1.0, 5.0, &|x, _| ease(1.0 - x / RAMP));
    put(DOWN, 5.0, RAMP + 1.0, &|_, y| ease(1.0 - y / RAMP));
    put([160.0, 160.0], 192.0, 192.0, &|_, _| 1.0);
    let mut out: Vec<u8> = a.iter().flat_map(|&v| [255, 255, 255, (v * 255.0).round() as u8]).collect();
    super::stone::lay(art, &mut out, n);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The atlas keeps the layer's white texel at its middle (a solid fill's
    /// uv), its shapes clear of it and of each other, and a rounded shape is
    /// full inside, half gone at its edge and clear past it.
    #[test]
    fn the_atlas_is_white_in_the_middle_and_round_at_the_corners() {
        let a = atlas(&super::super::stone::Art::plain());
        let at = |x: f32, y: f32| a[(((y + OFF) as u32 * SIZE + (x + OFF) as u32) * 4 + 3) as usize];
        for d in [-60.0, 0.0, 60.0] {
            assert_eq!(at(256.0 + d, 256.0 - d), 255);
        }
        for y in 0..512 {
            for x in 0..512 {
                let i = ((y + OFF as usize) * SIZE as usize + x + OFF as usize) * 4;
                assert!(a[i..i + 3] == [255; 3], "white under every alpha");
            }
        }
        let c = R + M;
        assert_eq!(at(ROUND[0] + c, ROUND[1] + c), 255);
        assert_eq!(at(ROUND[0], ROUND[1]), 0, "the corner is cut");
        let rim = at(ROUND[0] + c, ROUND[1] + M);
        assert!((90..=230).contains(&rim), "the edge fades: {rim}");
        assert_eq!(at(RING[0] + c, RING[1] + c), 0, "an outline is empty");
        assert_eq!(at(ACROSS[0] + 1.0, ACROSS[1] + 1.0), 255);
        assert!(at(ACROSS[0] + RAMP - 1.0, ACROSS[1] + 1.0) < 3);
    }

    /// Nine pieces cover the rectangle with no gap, the corners at their own
    /// size however long the sides; a radius past the half is the half; none for
    /// an empty or a broken rectangle.
    #[test]
    fn nine_pieces_make_a_rounded_rectangle() {
        let q = quads(Shape::Round, [10.0, 20.0, 200.0, 40.0], 6.0);
        assert_eq!(q.len(), 9);
        let area: f32 = q.iter().map(|(p, _)| (p[1][0] - p[0][0]) * (p[3][1] - p[0][1])).sum();
        let m = M * 6.0 / R;
        assert!((area - (200.0 + 2.0 * m) * (40.0 + 2.0 * m)).abs() < 0.1, "{area}");
        assert!((q[0].0[2][0] - 16.0).abs() < 0.001, "the corner ends at its radius");
        assert_eq!(quads(Shape::Round, [0.0, 0.0, 10.0, 4.0], 9.0).len(), 6, "a pill: no middle row");
        assert!(quads(Shape::Round, [0.0, 0.0, 0.0, 4.0], 2.0).is_empty());
        assert!(quads(Shape::Soft, [f32::NAN, 0.0, 9.0, 4.0], 2.0).is_empty());
        assert!(q.iter().all(|(_, uv)| uv.iter().flatten().all(|v| (0.0..=1.0).contains(v))));
    }
}

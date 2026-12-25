//! Accent Color (Options > Extended > HUD > Look & Alerts): the PC interface's
//! gold (its lit rows, titles and marks) in another colour. The skin names its
//! gold in a handful of shades; `dyes` gives each its place in the accent's hue,
//! as bright and as strong, and the 2D layer draws the one for the other
//! (`render::ui::Ui::dyes`), so nothing that draws knows of it.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Gold,
    Azure,
    Emerald,
    Crimson,
    Violet,
    Silver,
}

/// The shades the skin draws its gold in.
const SHADES: [[f32; 3]; 11] = [
    [1.0, 0.84, 0.45],
    [0.58, 0.49, 0.30],
    [1.0, 0.78, 0.36],
    [0.85, 0.70, 0.40],
    [0.75, 0.62, 0.36],
    [1.0, 0.80, 0.38],
    [0.29, 0.235, 0.115],
    [1.0, 0.85, 0.5],
    [0.62, 0.42, 0.16],
    [0.30, 0.24, 0.12],
    [0.95, 0.82, 0.45],
];

impl Accent {
    pub const ALL: [Accent; 6] = [Accent::Gold, Accent::Azure, Accent::Emerald, Accent::Crimson, Accent::Violet, Accent::Silver];

    pub fn name(self) -> &'static str {
        match self {
            Accent::Gold => "Gold",
            Accent::Azure => "Azure",
            Accent::Emerald => "Emerald",
            Accent::Crimson => "Crimson",
            Accent::Violet => "Violet",
            Accent::Silver => "Silver",
        }
    }

    /// Its word in the options' file.
    pub fn key(self) -> &'static str {
        match self {
            Accent::Gold => "gold",
            Accent::Azure => "azure",
            Accent::Emerald => "emerald",
            Accent::Crimson => "crimson",
            Accent::Violet => "violet",
            Accent::Silver => "silver",
        }
    }

    pub fn from_key(s: &str) -> Option<Accent> {
        Accent::ALL.into_iter().find(|a| a.key() == s)
    }

    /// The next (`d` > 0) or the one before, round.
    pub fn step(self, d: i32) -> Accent {
        let i = Accent::ALL.iter().position(|&a| a == self).unwrap_or(0) as i32;
        Accent::ALL[(i + d.signum()).rem_euclid(Accent::ALL.len() as i32) as usize]
    }

    /// Its hue (degrees) and how much of the gold's strength it keeps.
    fn hue(self) -> Option<(f32, f32)> {
        Some(match self {
            Accent::Gold => return None,
            Accent::Azure => (208.0, 1.0),
            Accent::Emerald => (152.0, 1.0),
            Accent::Crimson => (354.0, 0.95),
            Accent::Violet => (266.0, 0.85),
            Accent::Silver => (215.0, 0.16),
        })
    }

    /// Gold's shade `c` in this accent.
    pub fn shade(self, c: [f32; 3]) -> [f32; 3] {
        let Some((hue, keep)) = self.hue() else { return c };
        let (max, min) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        let s = if max > 0.0 { (max - min) / max * keep } else { 0.0 };
        hsv(hue, s, max)
    }

    /// The 2D layer's table (`Ui::dyes`): empty for Gold.
    pub fn dyes(self) -> Vec<([f32; 3], [f32; 3])> {
        if self == Accent::Gold { Vec::new() } else { SHADES.iter().map(|&c| (c, self.shade(c))).collect() }
    }
}

fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let c = v * s;
    let h = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let [r, g, b] = match h as i32 {
        0 => [c, x, 0.0],
        1 => [x, c, 0.0],
        2 => [0.0, c, x],
        3 => [0.0, x, c],
        4 => [x, 0.0, c],
        _ => [c, 0.0, x],
    };
    [r + v - c, g + v - c, b + v - c]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gold is the skin as it is; another accent keeps each shade's brightness,
    /// and every accent has a word that reads back.
    #[test]
    fn each_accent_keeps_the_shades_brightness() {
        assert!(Accent::Gold.dyes().is_empty());
        for a in Accent::ALL {
            assert_eq!(Accent::from_key(a.key()), Some(a));
            assert_eq!(a.step(1).step(-1), a);
            for c in SHADES {
                let to = a.shade(c);
                let max = |c: [f32; 3]| c[0].max(c[1]).max(c[2]);
                assert!((max(to) - max(c)).abs() < 1e-4, "{a:?} {c:?} {to:?}");
            }
        }
        let gold = SHADES[0];
        assert_eq!([gold[0], gold[1], gold[2], 1.0], crate::skin::paint::GOLD, "the skin's own gold is the first");
        assert!(Accent::Azure.shade(gold)[2] > 0.95 && Accent::Azure.shade(gold)[0] < 0.6);
        assert_eq!(Accent::from_key("puce"), None);
    }
}

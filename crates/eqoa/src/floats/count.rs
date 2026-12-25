//! How many: asked over the windows for a stack bought, sold, put away or offered,
//! and for tunar. A number typed, a step at a time, the wheel, a bar to drag, all of
//! it at one press.

use super::pane::{BRONZE, Pane};
use super::{Act, Hit};
use crate::extras::canvas::Canvas;
use crate::extras::field::Typed;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;

/// What so many are for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// the merchant's ware of that place
    Buy(usize),
    /// a thing carried, by its inventory id
    Sell(u32),
    Store(u32),
    Offer(u32),
    /// the bank's record with this id
    Take(u32),
    /// tunar into the bank, out of it, into the trade
    Deposit,
    Withdraw,
    Tunar,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Step(i32),
    All,
    /// the bar, from here to there
    Bar([f32; 2]),
    Yes,
    No,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    pub title: String,
    /// the item's picture, or 0
    pub icon: i64,
    pub verb: &'static str,
    pub what: What,
    pub n: i32,
    pub least: i32,
    pub most: i32,
    /// what one costs or fetches
    pub each: Option<i64>,
    /// nothing typed yet: the first digit starts the number
    fresh: bool,
}

impl Count {
    pub fn new(title: &str, icon: i64, verb: &'static str, what: What, n: i32, most: i32, each: Option<i64>) -> Count {
        let most = most.max(1);
        Count { title: title.into(), icon, verb, what, n: n.clamp(0, most), least: 1, most, each, fresh: true }
    }

    pub fn set(&mut self, n: i64) {
        self.n = n.clamp(i64::from(self.least), i64::from(self.most)) as i32;
    }

    /// The bar at `x` between its ends.
    pub fn slide(&mut self, x: f32, [x0, x1]: [f32; 2]) {
        let t = ((x - x0) / (x1 - x0).max(0.01)).clamp(0.0, 1.0);
        self.set((f64::from(self.least) + f64::from(t) * f64::from(self.most - self.least)).round() as i64);
        self.fresh = true;
    }

    /// A key: `Some(true)` to go ahead, `Some(false)` to let it be.
    pub fn key(&mut self, k: &Typed) -> Option<bool> {
        match k {
            Typed::Text(t) => {
                for d in t.chars().filter_map(|c| c.to_digit(10)) {
                    let was = if std::mem::take(&mut self.fresh) { 0 } else { i64::from(self.n) };
                    // (under the least while it is typed, put right when it is taken)
                    self.n = (was * 10 + i64::from(d)).min(i64::from(self.most)) as i32;
                }
                None
            }
            Typed::Backspace => {
                (self.n, self.fresh) = (self.n / 10, false);
                None
            }
            Typed::Up => {
                self.set(i64::from(self.n) + 1);
                None
            }
            Typed::Down => {
                self.set(i64::from(self.n) - 1);
                None
            }
            Typed::Enter => Some(true),
            Typed::Escape => Some(false),
            _ => None,
        }
    }
}

/// The card in the middle of the screen.
pub fn draw(c: &mut Canvas, hits: &mut Vec<Hit>, q: &Count, p: Option<[f32; 2]>, [x0, y0, x1, y1]: [f32; 4], now: i64) {
    const W: f32 = 236.0;
    c.rect([x0, y0, x1 - x0, y1 - y0], [0.0, 0.0, 0.0, 0.35]);
    let icon = if q.icon != 0 && q.icon != -1 { 58.0 } else { 0.0 };
    let title = crate::floats::pane::wrap(&q.title, W - 32.0 - icon, |s| c.bold_width(0.68, s));
    let title = &title[..title.len().min(2)];
    let top = (title.len() as f32 * 15.0).max(if icon > 0.0 { 24.0 } else { 0.0 }) + 14.0;
    let h = top + 8.0 + 19.0 + 18.0 + if q.each.is_some() { 19.0 } else { 0.0 } + 33.0;
    let (x, y) = (320.0 - W / 2.0, 196.0 - h / 2.0);
    c.shape(Shape::Soft, [x - 20.0, y - 12.0, W + 40.0, h + 40.0], 24.0, [0.0, 0.0, 0.0, 0.6]);
    crate::floats::pane::card(c, [x, y, W, h], 8.0);
    let mut p = Pane::over(c, hits, p);
    if icon > 0.0 {
        let at = [x + 15.0, y + 12.0, 50.0, 24.0];
        p.slot(at, false);
        p.item(q.icon, [at[0] + 2.5, at[1] + 3.3, 45.0, 17.4], 1.0);
    }
    for (i, l) in title.iter().enumerate() {
        let tx = if icon > 0.0 { x + 16.0 + icon } else { x + (W - p.bold_width(0.68, l)) / 2.0 };
        let down = if icon > 0.0 && title.len() == 1 { 16.0 } else { 11.0 };
        p.bold(tx, y + down + i as f32 * 15.0, 0.68, GOLD, l);
    }
    let mut at = y + top + 8.0;
    // less, the number, more, and all of it
    let (bx, bh) = (x + 16.0, 18.0);
    p.button([bx, at, 20.0, bh], "-", false, Act::Count(Do::Step(-1)));
    let line = [bx + 23.0, at, W - 32.0 - 23.0 - 23.0 - 48.0, bh];
    p.hollow(line, false, true);
    let s = crate::extras::shelf::thousands(i64::from(q.n));
    p.middle(line, 0.68, WHITE, &s);
    if now.rem_euclid(1000) < 560 {
        let tw = p.width(0.68, &s);
        p.rect([line[0] + (line[2] + tw) / 2.0 + 1.2, at + 3.4, 0.9, bh - 6.8], GOLD);
    }
    p.button([line[0] + line[2] + 3.0, at, 20.0, bh], "+", false, Act::Count(Do::Step(1)));
    p.button([x + W - 16.0 - 45.0, at, 45.0, bh], "All", q.n == q.most && q.most > 1, Act::Count(Do::All));
    at += bh + 8.0;
    // the bar
    let bar = [bx, at, W - 32.0, 5.0];
    p.rect([bar[0] - 0.7, bar[1] - 0.7, bar[2] + 1.4, bar[3] + 1.4], [0.0, 0.0, 0.0, 0.9]);
    let t = if q.most > q.least { ((q.n - q.least) as f32 / (q.most - q.least) as f32).clamp(0.0, 1.0) } else { 1.0 };
    p.rect([bar[0], bar[1], bar[2] * t, bar[3]], [0.82, 0.60, 0.20, 1.0]);
    p.rect([bar[0], bar[1], bar[2] * t, 1.6], [1.0, 1.0, 1.0, 0.22]);
    let kx = bar[0] + bar[2] * t;
    p.shape(Shape::Round, [kx - 3.2, at - 2.6, 6.4, 10.2], 2.0, [0.0, 0.0, 0.0, 0.9]);
    p.shape(Shape::Round, [kx - 2.4, at - 1.8, 4.8, 8.6], 1.6, [BRONZE[0] * 1.5, BRONZE[1] * 1.5, BRONZE[2] * 1.5, 1.0]);
    p.hit([bar[0] - 4.0, at - 5.0, bar[2] + 8.0, 15.0], Act::Count(Do::Bar([bar[0], bar[0] + bar[2]])));
    at += 12.0;
    if let Some(each) = q.each {
        let all = each * i64::from(q.n);
        p.text(bx, at + 0.4, 0.56, DIM, if q.verb == "Buy" { "It costs" } else { "You get" });
        p.coins(x + W - 16.0, at - 0.6, 0.62, all);
    }
    let bw = (W - 28.0 - 6.0) / 2.0;
    let foot = y + h - 31.0;
    if q.n >= q.least {
        p.button([x + 14.0, foot, bw, 18.0], q.verb, true, Act::Count(Do::Yes));
    } else {
        p.idle([x + 14.0, foot, bw, 18.0], q.verb);
    }
    p.button([x + 20.0 + bw, foot, bw, 18.0], "Never Mind", false, Act::Count(Do::No));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Typed {
        Typed::Text(s.into())
    }

    /// A number typed takes the place of the one that was there and goes no higher
    /// than there is; the bar's ends are the least and the most.
    #[test]
    fn a_number_is_typed_stepped_and_slid() {
        let mut q = Count::new("Arrow", 1, "Buy", What::Buy(0), 1, 40, Some(3));
        assert_eq!(q.key(&text("2")), None);
        assert_eq!(q.n, 2, "not 12");
        q.key(&text("5"));
        assert_eq!(q.n, 25);
        q.key(&text("0"));
        assert_eq!(q.n, 40, "all there are");
        q.key(&Typed::Backspace);
        assert_eq!(q.n, 4);
        q.key(&Typed::Backspace);
        assert_eq!(q.n, 0, "nothing yet, and nothing to press");
        q.key(&text("x7"));
        assert_eq!(q.n, 7);
        q.slide(0.0, [10.0, 110.0]);
        assert_eq!(q.n, 1);
        q.slide(500.0, [10.0, 110.0]);
        assert_eq!(q.n, 40);
        q.key(&Typed::Up);
        assert_eq!(q.n, 40);
        q.key(&Typed::Down);
        assert_eq!((q.n, q.key(&Typed::Enter), q.key(&Typed::Escape)), (39, Some(true), Some(false)));
    }
}

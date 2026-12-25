//! The player's own cast bar, above the ability bars: the cast the server
//! began for the player (its 0x00B1, the packet the walk's `cast_window`
//! keeps), its name from the cast the client asked for (0x0032), a gauge
//! filling to its cast time and the seconds left (`1.4s`), and a moment's
//! stop when the game ends the cast before its time (a death: the bar
//! holds where it got to, in red, and says Interrupted) or the cast lands
//! (the bar full, green, Done). It sits `GAP` above the spell bars' piece
//! (`hudlayout`'s `SpellBars`, where the last HUD frame drew it), so
//! moving or scaling the bars carries it.
//!
//! A child of `play`. What calls it: `play.rs`'s `mod castbar;` and the `cast_bar`
//! field (`Play::new`: `Default`); `begin` on the player's own 0x00B1;
//! `request` where a cast is asked for (`send_0032`, `use_item`, Auto-Cast's
//! `auto_send`); `interrupt` on death (`msg_005e`); `cancel` on a world change (`world_entered`) and a
//! disconnect; `draw_cast_bar` after the spell bars (`draw_hud`).

use super::Play;
use crate::ui::{Layout, UiRaster, wide};
use render::ui::{Anchor, Vertical};
use std::time::Duration;
use web_time::Instant;

/// How long a landed cast stays up full, and how long a stopped one stays
/// up in red.
const DONE_SHOW: Duration = Duration::from_millis(300);
const STOP_SHOW: Duration = Duration::from_millis(650);
/// How long an ability asked for (`request`) waits for its 0x00B1 before
/// the name is dropped (a cast another way, a meal, a stone: Casting).
const ASK_WAIT: Duration = Duration::from_millis(1500);

/// The bar's height and its gap above the ability bars, frame pixels.
pub const BAR_H: f32 = 18.0;
pub const GAP: f32 = 5.0;
/// The bar's widest, and the narrowest it keeps while narrower bars leave
/// that much room (never wider than the bars themselves).
pub const MAX_W: f32 = 300.0;
pub const MIN_W: f32 = 130.0;

const BACK: [f32; 4] = [0.050, 0.058, 0.080, 0.93];
const EDGE: [f32; 4] = [0.43, 0.38, 0.26, 0.95];
const TRACK: [f32; 4] = [0.105, 0.125, 0.165, 0.95];
const FILL: [f32; 4] = [0.80, 0.60, 0.22, 1.0];
const DONE: [f32; 4] = [0.30, 0.66, 0.38, 1.0];
const STOP: [f32; 4] = [0.78, 0.28, 0.24, 1.0];
const TEXT: [f32; 4] = [0.96, 0.95, 0.90, 1.0];
const DONE_TEXT: [f32; 4] = [0.72, 0.96, 0.74, 1.0];
const STOP_TEXT: [f32; 4] = [1.0, 0.64, 0.60, 1.0];
const SHADOW: [f32; 4] = [0.0, 0.0, 0.0, 0.55];
const OUTLINE: [f32; 4] = [0.0, 0.0, 0.0, 0.8];

/// Where the cast is: running, landed (full for a moment), or stopped
/// before its time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Casting,
    Landed,
    Interrupted,
}

/// What the bar shows now.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub name: String,
    pub frac: f32,
    pub left_ms: i64,
    pub phase: Phase,
}

impl View {
    /// The name in the bar: the ability's, or a plain word for a cast that
    /// came from no ability the client asked for (a meal, a stone).
    pub fn title(&self) -> &str {
        if self.name.is_empty() { "Casting" } else { &self.name }
    }

    /// What the right side says: the seconds left while casting, Done when
    /// landed, Interrupted when stopped.
    pub fn right(&self) -> String {
        match self.phase {
            Phase::Casting => time_label(self.left_ms),
            Phase::Landed => "Done".to_string(),
            Phase::Interrupted => "Interrupted".to_string(),
        }
    }
}

/// The seconds left, to a tenth: `1.4s` (never below zero).
pub fn time_label(left_ms: i64) -> String {
    format!("{:.1}s", left_ms.max(0) as f64 / 1000.0)
}

/// Where the bar goes over the ability bars' rectangle `bars` (frame pixels
/// as the last HUD frame drew them): centred on them, `GAP` above their top
/// and `BAR_H` tall, its width a little inside theirs (at most `MAX_W`).
/// With no room above (the bars moved to the top of the screen) it sits
/// `GAP` below them.
pub fn bar_rect(bars: [f32; 4]) -> [f32; 4] {
    let bw = (bars[2] - bars[0]).max(0.0);
    let w = (bw - 20.0).clamp(0.0, MAX_W).max(MIN_W.min(bw));
    let cx = (bars[0] + bars[2]) / 2.0;
    let mut y = bars[1] - GAP - BAR_H;
    if y < 2.0 {
        y = bars[3] + GAP;
    }
    [cx - w / 2.0, y, cx + w / 2.0, y + BAR_H]
}

struct Cast {
    name: String,
    started: Instant,
    ms: i64,
}

struct Flash {
    phase: Phase,
    name: String,
    started: Instant,
    frac: f32,
}

/// The cast bar's state, in `Play::cast_bar`.
#[derive(Default)]
pub struct CastBar {
    /// The cast running now: its name, when its 0x00B1 came, its time.
    cast: Option<Cast>,
    /// A cast that just ended, shown a moment longer: landed full, or
    /// stopped where it got to.
    flash: Option<Flash>,
    /// The ability the client asked for, waiting for its own cast's 0x00B1.
    asked: Option<(String, Instant)>,
    /// A view held for an offline shot (`hold`): the fixture's renderer
    /// starting outlasts a cast's own time.
    #[cfg(test)]
    held: Option<View>,
}

impl CastBar {
    /// The client asked for ability `name` (0x0032: a press, Auto-Cast, a
    /// box's own cast): the own 0x00B1's bar takes that name when it comes.
    pub fn request(&mut self, name: &str, now: Instant) {
        self.asked = Some((name.to_string(), now));
    }

    /// The server's cast packet (0x00B1) for the player: a cast of `ms`
    /// milliseconds begun `now`. The name is the ability asked for just
    /// before, if any. Instant effects (0 or less) have no bar.
    pub fn begin(&mut self, now: Instant, ms: i32) {
        if ms <= 0 {
            return;
        }
        let name = match self.asked.take() {
            Some((name, at)) if now.saturating_duration_since(at) <= ASK_WAIT => name,
            _ => String::new(),
        };
        self.cast = Some(Cast { name, started: now, ms: i64::from(ms) });
        self.flash = None;
    }

    /// The game ended the cast before its time (the player died): the bar
    /// stops where it got to and holds that in red for a moment. A cast
    /// that had already landed keeps its landed flash.
    pub fn interrupt(&mut self, now: Instant) {
        self.settle(now);
        let Some(c) = self.cast.take() else {
            self.asked = None;
            return;
        };
        let elapsed = now.saturating_duration_since(c.started).as_millis() as i64;
        let frac = (elapsed as f32 / c.ms.max(1) as f32).clamp(0.0, 1.0);
        self.flash = Some(Flash { phase: Phase::Interrupted, name: c.name, started: now, frac });
        self.asked = None;
    }

    /// Nothing to show: a new world or a disconnect.
    pub fn cancel(&mut self) {
        self.cast = None;
        self.flash = None;
        self.asked = None;
    }

    /// The cast's end passed (its 0x00B1 time came): the bar shows full,
    /// landed, for `DONE_SHOW`; a flash older than its time goes.
    fn settle(&mut self, now: Instant) {
        if let Some(c) = &self.cast {
            let end = c.started + Duration::from_millis(c.ms.max(0) as u64);
            if now >= end {
                let c = self.cast.take().expect("cast was there");
                self.flash = Some(Flash { phase: Phase::Landed, name: c.name, started: end, frac: 1.0 });
            }
        }
        if let Some(f) = &self.flash {
            let show = match f.phase {
                Phase::Interrupted => STOP_SHOW,
                _ => DONE_SHOW,
            };
            if now.saturating_duration_since(f.started) >= show {
                self.flash = None;
            }
        }
    }

    /// A fixed bar for an offline shot (`offline_hud_test`), where the
    /// renderer takes longer to start than the cast's own time.
    #[cfg(test)]
    pub fn hold(&mut self, name: &str, frac: f32, left_ms: i64, phase: Phase) {
        self.held = Some(View { name: name.to_string(), frac, left_ms, phase });
    }

    /// What the bar shows at `now`, if anything.
    pub fn view(&mut self, now: Instant) -> Option<View> {
        #[cfg(test)]
        if let Some(v) = &self.held {
            return Some(v.clone());
        }
        self.settle(now);
        if let Some(c) = &self.cast {
            let elapsed = now.saturating_duration_since(c.started).as_secs_f64() * 1000.0;
            let total = c.ms.max(1) as f64;
            return Some(View {
                name: c.name.clone(),
                frac: (elapsed / total).clamp(0.0, 1.0) as f32,
                left_ms: (c.ms - elapsed.round() as i64).max(0),
                phase: Phase::Casting,
            });
        }
        self.flash.as_ref().map(|f| View { name: f.name.clone(), frac: f.frac, left_ms: 0, phase: f.phase })
    }
}

fn quad(r: &mut UiRaster, color: [f32; 4], x: f32, y: f32, w: f32, h: f32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    r.solid(3, color, [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
}

fn text_w(r: &UiRaster, font: usize, scale: f32, s: &str) -> f32 {
    r.ui.fonts[font].string_width(&wide(s)).max(0) as f32 * scale
}

fn fit(r: &UiRaster, font: usize, scale: f32, s: &str, max_w: f32) -> String {
    if text_w(r, font, scale, s) <= max_w {
        return s.to_string();
    }
    let dots = text_w(r, font, scale, "..");
    let mut out = String::new();
    for ch in s.chars() {
        let mut next = out.clone();
        next.push(ch);
        if text_w(r, font, scale, &next) + dots > max_w {
            break;
        }
        out = next;
    }
    out.push_str("..");
    out
}

fn ink(r: &mut UiRaster, font: usize, x: f32, y: f32, scale: f32, color: [f32; 4], s: &str) {
    let w = wide(s);
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        r.ui.text_scaled(font, x + dx, y + dy, scale, OUTLINE, &w);
    }
    r.ui.text_scaled(font, x, y, scale, color, &w);
}

/// The bar in frame pixels `rect`: a dark panel with a bronze rim, the
/// gauge and its fill, the cast's name on the left and the seconds left (or
/// Done, or Interrupted) on the right.
fn draw(r: &mut UiRaster, v: &View, rect: [f32; 4]) {
    let [x0, y0, x1, y1] = rect;
    let (w, h) = (x1 - x0, y1 - y0);
    let fill = match v.phase {
        Phase::Casting => FILL,
        Phase::Landed => DONE,
        Phase::Interrupted => STOP,
    };
    let (anchor, vertical) = (r.ui.anchor, r.ui.vertical);
    r.ui.anchor = Anchor::Middle;
    r.ui.vertical = Vertical::Middle;
    let carved = crate::skin::stone::on();
    if carved {
        r.shape(crate::skin::shape::Shape::Round, [x0 - 2.0, y0 - 2.0, w + 4.0, h + 4.0], 5.0, crate::skin::paint::PANEL_SOLID);
        r.gauge([x0 + 2.2, y0 + 2.2, w - 4.4, h - 4.4], v.frac, fill);
    } else {
    quad(r, SHADOW, x0 + 1.0, y0 + 1.0, w, h);
    quad(r, BACK, x0, y0, w, h);
    quad(r, EDGE, x0 + 1.0, y0, w - 2.0, 1.0);
    quad(r, EDGE, x0 + 1.0, y1 - 1.0, w - 2.0, 1.0);
    quad(r, EDGE, x0, y0 + 1.0, 1.0, h - 2.0);
    quad(r, EDGE, x1 - 1.0, y0 + 1.0, 1.0, h - 2.0);
    let (ix, iy, iw, ih) = (x0 + 2.0, y0 + 2.0, w - 4.0, h - 4.0);
    quad(r, TRACK, ix, iy, iw, ih);
    let f = if v.frac.is_finite() { v.frac.clamp(0.0, 1.0) } else { 0.0 };
    if f > 0.0 {
        quad(r, fill, ix, iy, iw * f, ih);
        quad(r, [1.0, 1.0, 1.0, 0.17], ix, iy, iw * f, (ih * 0.36).max(0.7));
    }
    }
    if let Some(font) = r.assets.font {
        let fh = r.ui.fonts[font].height.max(1) as f32;
        let scale = 10.0 / fh;
        let ty = y0 + ((h - fh * scale) / 2.0).floor() - 0.5;
        let right = v.right();
        let rcolor = match v.phase {
            Phase::Casting => TEXT,
            Phase::Landed => DONE_TEXT,
            Phase::Interrupted => STOP_TEXT,
        };
        let rw = text_w(r, font, scale, &right);
        let rx = x1 - 6.0 - rw;
        let max_w = ((rx - 8.0) - (x0 + 6.0)).max(0.0);
        let title = fit(r, font, scale, v.title(), max_w);
        ink(r, font, x0 + 6.0, ty, scale, TEXT, &title);
        ink(r, font, rx, ty, scale, rcolor, &right);
    }
    (r.ui.anchor, r.ui.vertical) = (anchor, vertical);
}

impl Play {
    /// The cast bar above the ability bars, drawn after the SpellBars piece
    /// (`draw_hud`): the bars where the last HUD frame drew them (Move HUD's
    /// move or size kept), nothing with no cast or no bars.
    pub(super) fn draw_cast_bar(&mut self, r: &mut UiRaster) {
        let Some(v) = self.cast_bar.view(Instant::now()) else { return };
        let Some(bars) = crate::hudlayout::drawn(crate::hudlayout::Piece::SpellBars) else { return };
        let rect = bar_rect(bars);
        if rect[2] - rect[0] < 60.0 {
            return;
        }
        draw(r, &v, rect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cast asked for (`CastBar::request`) shows its name, fills as time
    /// goes and reads the seconds left to a tenth, then lands full for a
    /// moment and goes.
    #[test]
    fn a_cast_shows_its_name_progress_and_seconds_left_then_lands() {
        let t0 = Instant::now();
        let mut b = CastBar::default();
        assert!(b.view(t0).is_none(), "nothing to show before the cast");
        b.request("Light Healing", t0);
        b.begin(t0, 2000);
        let v = b.view(t0).expect("the cast's bar");
        assert_eq!(v.name, "Light Healing");
        assert_eq!(v.title(), "Light Healing");
        assert_eq!(v.phase, Phase::Casting);
        assert_eq!(v.left_ms, 2000);
        assert_eq!(v.frac, 0.0);
        assert_eq!(v.right(), "2.0s");
        let v = b.view(t0 + Duration::from_millis(600)).expect("still casting");
        assert!((v.frac - 0.3).abs() < 1e-4, "{}", v.frac);
        assert_eq!(v.left_ms, 1400);
        assert_eq!(v.right(), "1.4s");
        // landed: full for a moment, then gone
        let end = t0 + Duration::from_millis(2000);
        let v = b.view(end).expect("landed bar");
        assert_eq!((v.phase, v.frac, v.left_ms), (Phase::Landed, 1.0, 0));
        assert_eq!(v.right(), "Done");
        assert!(b.view(end + Duration::from_millis(299)).is_some());
        assert!(b.view(end + DONE_SHOW).is_none(), "gone after its moment");
    }

    /// Instant casts (0 ms or less) have no bar. A cast asked for too long
    /// before its 0x00B1 (another cast's request, say) has no name and
    /// reads Casting.
    #[test]
    fn instant_casts_show_nothing_and_a_stale_request_names_nothing() {
        let t0 = Instant::now();
        let mut b = CastBar::default();
        b.request("Smite", t0);
        b.begin(t0, 0);
        assert!(b.view(t0).is_none(), "an instant cast has no bar");
        b.begin(t0, -5);
        assert!(b.view(t0).is_none());
        b.request("Old Ask", t0);
        let late = t0 + ASK_WAIT + Duration::from_millis(1);
        b.begin(late, 1000);
        let v = b.view(late).expect("the bar still shows");
        assert_eq!(v.name, "");
        assert_eq!(v.title(), "Casting");
        assert_eq!(v.left_ms, 1000);
    }

    /// A cast the game ends early (the player's death) stops where it got
    /// to, in red, saying Interrupted, and holds that while it shows. The
    /// control: a cast that had already landed is not marked interrupted,
    /// and an interrupt with no cast shows nothing.
    #[test]
    fn an_interrupted_cast_stops_where_it_was_and_says_so() {
        let t0 = Instant::now();
        let mut b = CastBar::default();
        b.interrupt(t0);
        assert!(b.view(t0).is_none(), "no cast, no interrupted bar");
        b.request("Greater Healing", t0);
        b.begin(t0, 4000);
        assert!(b.view(t0 + Duration::from_millis(500)).is_some());
        b.interrupt(t0 + Duration::from_millis(1000));
        let v = b.view(t0 + Duration::from_millis(1000)).expect("stopped bar");
        assert_eq!(v.phase, Phase::Interrupted);
        assert!((v.frac - 0.25).abs() < 1e-4, "{}", v.frac);
        assert_eq!(v.name, "Greater Healing");
        assert_eq!(v.right(), "Interrupted");
        // held where it stopped while it shows
        let v = b.view(t0 + Duration::from_millis(1400)).expect("still shown");
        assert!((v.frac - 0.25).abs() < 1e-4);
        assert!(b.view(t0 + Duration::from_millis(1000) + STOP_SHOW).is_none(), "gone after its moment");
        b.request("Minor Healing", t0);
        b.begin(t0, 1000);
        b.interrupt(t0 + Duration::from_millis(1100));
        let v = b.view(t0 + Duration::from_millis(1100)).expect("landed bar");
        assert_eq!(v.phase, Phase::Landed);
    }

    /// The bar sits centred over the ability bars, GAP above their top and
    /// no wider than they are (at most MAX_W); with no room above it goes
    /// GAP below them.
    #[test]
    fn the_bar_sits_above_the_ability_bars_and_falls_below_with_no_room() {
        let bars = [150.0, 390.0, 490.0, 448.0];
        let r = bar_rect(bars);
        assert_eq!(r[0] + r[2], bars[0] + bars[2], "centred on the bars");
        assert_eq!(r[3], bars[1] - GAP, "GAP above their top");
        assert_eq!(r[3] - r[1], BAR_H);
        assert_eq!(r[2] - r[0], MAX_W);
        let narrow = bar_rect([0.0, 300.0, 170.0, 358.0]);
        assert_eq!(narrow[2] - narrow[0], 150.0);
        let tiny = bar_rect([0.0, 300.0, 90.0, 358.0]);
        assert_eq!(tiny[2] - tiny[0], 90.0, "no wider than the bars themselves");
        let top = bar_rect([150.0, 4.0, 490.0, 62.0]);
        assert_eq!(top[1], 62.0 + GAP);
    }

    /// The seconds left read to a tenth and never below zero.
    #[test]
    fn the_time_label_reads_seconds_to_a_tenth() {
        assert_eq!(time_label(1400), "1.4s");
        assert_eq!(time_label(0), "0.0s");
        assert_eq!(time_label(-250), "0.0s");
        assert_eq!(time_label(59), "0.1s");
        assert_eq!(time_label(3000), "3.0s");
    }
}

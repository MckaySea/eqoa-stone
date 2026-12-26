//! The experience tracker in play (`extras::xp`): what the server says and what lies dead
//! given to it, its piece on the HUD, and what its window's buttons do.

use super::Play;
use crate::extras::shelf::thousands;
use crate::extras::xp::{self, long, percent};
use crate::floats::xp::{Do, Part, part_at};
use crate::floats::{Tip, Win};
use crate::hudlayout::{self, Piece};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;

impl Play {
    /// 0x0020, before it is the player's: what is said of the level that is done, after
    /// "You are now level ...".
    pub(super) fn heard_xp(&mut self, level: i64, exp: i64) -> String {
        let now = self.session.now() as i64;
        let at = xp::place(self.player.world as i32, [self.last_pos[0], self.last_pos[2]]);
        let took = self.extras.xp.heard(level, exp, now, at);
        took.map_or(String::new(), |ms| format!(" after {}", long(ms)))
    }

    /// Each frame: whose it is, the clock, and the monsters that lie dead.
    pub(super) fn step_xp(&mut self) {
        let now = self.session.now() as i64;
        let pl = &self.dump.player;
        if pl.level > 0 {
            self.extras.xp.character(i64::from(self.player.server_id), pl.name.trim(), pl.level as i64, pl.exp as i64);
        }
        self.extras.xp.step(now);
        let from = glam::Vec3::from(self.last_pos);
        let near: Vec<(u32, &str, i64, f32)> = self
            .entities
            .slots
            .iter()
            .flatten()
            .filter(|e| e.p18 & 2 != 0 || e.p19 == 0)
            .filter_map(|e| {
                let c = e.creature.as_ref().filter(|c| c.p256 < 2 && !c.name.trim().is_empty())?;
                Some((e.id, c.name.as_str(), i64::from(c.level), from.distance(glam::Vec3::from(e.actor_pos))))
            })
            .collect();
        self.extras.xp.dead(now, &near);
    }

    /// The piece is on the HUD: some experience was had, or the HUD is being arranged.
    fn xp_shown(&self) -> bool {
        crate::settings::pc_mode()
            && crate::settings::client().xp_tracker
            && matches!(self.mode, 0 | 33 | 38)
            && !crate::hideui::hidden()
            && !self.is_dead()
            && (self.extras.xp.going() || self.hud_moving())
    }

    pub(super) fn draw_xp(&mut self, r: &mut crate::ui::UiRaster) {
        if !self.xp_shown() {
            return;
        }
        let now = self.session.now() as i64;
        let lit = self.extras.pointer.and_then(|p| self.on_xp(p));
        let was = (r.ui.anchor, r.ui.vertical);
        (r.ui.anchor, r.ui.vertical) = (render::ui::Anchor::Right, render::ui::Vertical::Bottom);
        let m = hudlayout::begin(r.ui, Piece::Xp);
        crate::floats::xp::draw_piece(r, &self.extras.xp, now, crate::settings::client().xp_small, lit);
        hudlayout::end(r.ui, m);
        (r.ui.anchor, r.ui.vertical) = was;
    }

    /// What of the piece frame point `f` is on, with nothing over it.
    fn on_xp(&self, f: [f32; 2]) -> Option<Part> {
        if self.mode != 0 || !self.xp_shown() || self.hud_moving() || self.extras_over() || self.floats.covers(f) {
            return None;
        }
        hudlayout::drawn(Piece::Xp)?;
        part_at(hudlayout::local_point(Piece::Xp, f, hudlayout::Beyond::of(self.hud_size)), crate::settings::client().xp_small)
    }

    /// The piece clicked: its arrow folds it to a line or opens it again, the rest of it has
    /// its window up, or away.
    pub(super) fn xp_click(&mut self, f: [f32; 2]) -> bool {
        match self.on_xp(f) {
            None => false,
            Some(Part::Arrow) => {
                self.set_xp(|s| s.xp_small = !s.xp_small);
                true
            }
            Some(Part::Body) => match super::SHORTCUTS.iter().position(|s| s.0 == super::EXPERIENCE) {
                Some(n) => self.open_window(n),
                None => false,
            },
        }
    }

    /// One of its settings changed, and kept.
    fn set_xp(&mut self, f: impl FnOnce(&mut crate::settings::StoneOptions)) {
        crate::settings::set_client(crate::settings::client().stone_with(f));
        if let Err(e) = crate::settings::save_client() {
            crate::say(&format!("the experience tracker's setting was not kept: {e}"));
        }
        self.cues.push(Cue::Ui(11));
    }

    /// What its window says, in a line of the chat: where windows are full pages.
    pub(super) fn tell_xp(&mut self) {
        let t = &self.extras.xp;
        let need = xp::need(t.level());
        let line = match (t.time_left(), t.pace()) {
            (Some(left), Some(p)) => format!("Experience: {} an hour, {} to go, {} kills this session.", percent(p, need), long(left), thousands(t.kills)),
            _ => format!("Experience: {} through level {}. Get a few kills to see how fast it goes.", percent(t.exp(), need), t.level()),
        };
        self.add_chat_here(line, WHITE);
        self.cues.push(Cue::Ui(13));
    }

    pub(super) fn xp_act(&mut self, d: Do) {
        match d {
            Do::Spot(i) => {
                let Some((world, at, name)) = self.extras.xp.best_spots().get(i).map(|s| (s.world, s.at, s.name.clone())) else { return };
                if crate::settings::map() {
                    self.waypoint(world, at, &name);
                }
            }
            Do::Foe(_) => {}
            Do::Reset => {
                self.extras.xp.reset();
                self.cues.push(Cue::Ui(11));
            }
            Do::Show => self.set_xp(|s| s.xp_tracker = !s.xp_tracker),
        }
    }

    pub(super) fn xp_tip(&self, d: Do) -> Option<Tip> {
        let t = &self.extras.xp;
        let one = |w: String| (w, WHITE);
        Some(match d {
            Do::Spot(i) => {
                let v = t.best_spots();
                let s = v.get(i)?;
                let need = xp::need(t.level());
                let mut lines = Vec::new();
                match s.rate() {
                    Some(r) => {
                        lines.push((format!("{} of level {} an hour", percent(r, need), t.level()), GOLD));
                        lines.push(one(format!("{} XP an hour", thousands(r))));
                    }
                    None => lines.push(one("A few more kills there and its pace is known.".into())),
                }
                lines.push((format!("{} kills in {}, at level {}", thousands(s.kills), long(s.ms), s.level), DIM));
                Tip { title: s.name.clone(), ink: GOLD, lines, foot: if crate::settings::map() { "Click for a waypoint there" } else { "" }, ..Default::default() }
            }
            Do::Foe(i) => {
                let v = t.best_foes();
                let f = v.get(i)?;
                let n = (t.left() + f.each() - 1) / f.each().max(1);
                let lines = vec![(format!("{} XP each", thousands(f.each())), GOLD), one(format!("{} more would level you", thousands(n))), (format!("Level {}, {} killed", f.level, thousands(f.kills)), DIM)];
                Tip { title: f.name.clone(), ink: GOLD, lines, ..Default::default() }
            }
            Do::Reset => Tip { title: "Start Over".into(), ink: GOLD, lines: vec![one("Counts this session afresh. Your places, monsters and levels are kept.".into())], ..Default::default() },
            Do::Show => return None,
        })
    }
}

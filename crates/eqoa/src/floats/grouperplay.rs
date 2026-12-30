//! The Group Finder's pop-up in play (`floats::grouper`): what its buttons and its keys
//! ask, what the server says to it (`groupfinderplay` keeps the lists), and its icon at the
//! minimap's corner.

use super::Play;
use crate::extras::field::Typed;
use crate::extras::toast::Kind;
use crate::floats::grouper::{Do, FIND, MINE};
use crate::floats::{Tip, Win};
use crate::groupfinder::{Asker, FinderUp, ask_open};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;

impl Play {
    /// The icon pressed, or the menu's entry chosen, where the windows are pop-ups: up,
    /// to the front, or away. False where the finder is a page.
    pub(super) fn finder_popup(&mut self) -> bool {
        if !self.floats_on() || !self.session.group_finder {
            return false;
        }
        if !self.floats.is_open(Win::Finder) {
            let range = self.lfg_range();
            self.floats.grouper.open(&self.group_finder.data, range);
            self.floats.raise(Win::Finder);
            self.floats.keyed = Some(Win::Finder);
            self.cues.push(Cue::Ui(13));
        } else if self.floats.open.last() != Some(&Win::Finder) && self.float_covered(Win::Finder) {
            self.floats.raise(Win::Finder);
            self.cues.push(Cue::Ui(13));
        } else {
            self.close_float(Win::Finder);
            self.cues.push(Cue::Ui(8));
        }
        true
    }

    /// `/lfg`: the window up on those who want someone, over which the player puts itself on
    /// the list. Never away, as the icon would have it.
    pub(super) fn finder_looking(&mut self) -> bool {
        if !self.floats_on() || !self.session.group_finder {
            return false;
        }
        if !self.floats.is_open(Win::Finder) {
            self.finder_popup();
        } else if self.floats.open.last() != Some(&Win::Finder) {
            self.floats.raise(Win::Finder);
            self.cues.push(Cue::Ui(13));
        }
        self.floats.grouper.go(FIND);
        true
    }

    /// Each frame: the server told as the window comes and goes, whatever took it away,
    /// and what was changed sent once the player is done with it.
    pub(super) fn step_grouper(&mut self) {
        let up = self.floats.is_open(Win::Finder);
        if up != self.floats.grouper.told {
            self.floats.grouper.told = up;
            self.group_finder.data.waiting = up;
            self.session.send(&ask_open(up));
        }
        if up {
            // its tab counts them
            self.extras.toasts.seen(Kind::Group);
        }
        let now = self.session.now() as i64;
        if up && let Some(u) = self.floats.grouper.owed(&self.group_finder.data, now) {
            self.ask_finder(&u);
        }
    }

    fn ask_finder(&mut self, up: &FinderUp) {
        if let Some(m) = up.ask() {
            self.session.send(&m);
        }
    }

    /// The server said how the player stands; `new` asks to join.
    pub(super) fn grouper_heard(&mut self, new: &[Asker]) {
        let range = self.lfg_range();
        self.floats.grouper.take(&self.group_finder.data, range);
        if !crate::settings::pc_mode() || self.floats.is_open(Win::Finder) {
            return;
        }
        for a in new {
            let class = self.words.as_ref().map_or_else(String::new, |w| w.get(165 + i32::from(a.class.min(14)), 0).trim_end_matches('\0').to_string());
            self.notice(Kind::Group, &format!("Wants to join: level {} {class}", a.level), &a.name);
        }
    }

    pub(super) fn grouper_act(&mut self, d: Do) {
        let now = self.session.now() as i64;
        let range = self.lfg_range();
        let g = &mut self.floats.grouper;
        let f = &self.group_finder.data;
        let mut cue = 11;
        let up = match d {
            Do::Look => Some(g.look(f)),
            Do::Auto => g.auto(f),
            Do::Join(_) | Do::TakeBack(_) | Do::Invite(_) | Do::LetIn(_) | Do::TurnDown(_) if !g.steady(now) => return,
            Do::Join(id) => Some(FinderUp::Join(id)),
            Do::TakeBack(id) => Some(FinderUp::TakeBack(id)),
            Do::Invite(id) => Some(FinderUp::Invite(id)),
            Do::LetIn(id) => Some(FinderUp::LetIn(id)),
            Do::TurnDown(id) => Some(FinderUp::TurnDown(id)),
            Do::List => Some(FinderUp::List(g.listing())),
            Do::Unlist => Some(FinderUp::Unlist),
            _ => None,
        };
        if up.is_some() {
            cue = 13;
        }
        match d {
            Do::Only => g.only(),
            Do::Pick(id) => g.choose(id),
            Do::Own => g.go(MINE),
            Do::Seat(n) => g.pick(Some(n), now),
            Do::Role(n) => g.role(n, now),
            Do::Class(c) => g.class(c, now),
            Do::Card => return,
            Do::Note => {
                g.write();
                self.floats.type_in(Some(Win::Finder));
            }
            Do::Level(n) => {
                g.type_level(n);
                self.floats.type_in(Some(Win::Finder));
            }
            Do::Step(n, by) => {
                let by = if self.shift { by * 5 } else { by };
                g.step_level(n, by, now);
            }
            Do::Levels => g.any_level(range, now),
            Do::AtOnce => g.at_once(now),
            Do::Message => {
                if let Some(name) = g.chosen_name(f).map(str::to_string) {
                    self.cues.push(Cue::Ui(13));
                    self.tell_to(&name);
                }
                return;
            }
            Do::Search => {
                let n = super::SHORTCUTS.iter().position(|s| s.0 == 'K');
                if let Some(n) = n.filter(|_| !self.floats.is_open(Win::Group)) {
                    self.open_window(n);
                }
                return;
            }
            _ => {}
        }
        self.cues.push(Cue::Ui(cue));
        if let Some(u) = up {
            self.ask_finder(&u);
        }
    }

    /// Row `id`'s name, the row chosen (a right click, a second click).
    pub(super) fn grouper_one(&mut self, id: u32) -> Option<String> {
        self.floats.grouper.choose(id);
        self.floats.grouper.chosen_name(&self.group_finder.data).map(str::to_string)
    }

    /// A key while the note or a level is typed: Escape leaves it as it was.
    pub(super) fn grouper_typed(&mut self, k: &Typed) -> bool {
        if *k != Typed::Escape || self.floats.typing_in() != Some(Win::Finder) || !self.floats.grouper.leave_line() {
            return false;
        }
        self.cues.push(Cue::Ui(8));
        true
    }

    /// The keys of the window: the arrows its rows, Tab its tabs, Enter joins or invites.
    pub(super) fn grouper_key(&mut self, down: i32, along: i32) -> bool {
        let g = &mut self.floats.grouper;
        if down != 0 {
            g.step(down);
        } else if along != 0 {
            g.go((g.tab as i32 + along).rem_euclid(3) as usize);
        } else {
            let Some(u) = g.deed(&self.group_finder.data) else { return false };
            self.cues.push(Cue::Ui(13));
            self.ask_finder(&u);
            return true;
        }
        self.cues.push(Cue::Ui(11));
        true
    }

    /// What is said of the icon at the minimap's corner under the pointer.
    pub(super) fn finder_tip(&self) -> Option<([f32; 4], String)> {
        let p = self.extras.pointer.filter(|_| self.mode == 0 && !self.map.open && !self.search.open && !crate::hideui::hidden() && !self.hud_moving())?;
        if self.floats.covers(p) && !self.floats.open.is_empty() || !matches!(self.hud.as_ref()?.2.pick(p), Some(crate::hud::Pick::GroupFinder)) {
            return None;
        }
        let s = &self.group_finder.data.standing;
        let said = match s.asking.len() {
            1 => "One player wants to join your group.".to_string(),
            n if n > 1 => format!("{n} players want to join your group."),
            _ if s.listed.is_some() => "Your group is listed.".to_string(),
            _ if s.looking.is_some() => "You are listed as looking for a group.".to_string(),
            _ => "Find a group, or players for yours.".to_string(),
        };
        Some((self.hud.as_ref()?.2.finder_at()?, said))
    }

    /// What is said of a row or a button under the pointer.
    pub(super) fn grouper_tip(&self, d: Do) -> Option<Tip> {
        let f = &self.group_finder.data;
        let line = |s: &str| (s.to_string(), WHITE);
        match d {
            Do::Pick(id) if self.floats.grouper.tab == FIND => {
                let g = f.groups.iter().find(|g| g.id == id)?;
                let mut lines = vec![(levels_said(g.min, g.max), DIM), if g.at_once { line("You join at once.") } else { line("Its leader says yes or no.") }];
                if !g.note.trim().is_empty() {
                    lines.extend([(String::new(), WHITE), line(g.note.trim())]);
                }
                Some(Tip { title: g.name.clone(), ink: GOLD, lines, foot: "Right-click for more", ..Default::default() })
            }
            Do::Auto => Some(Tip { title: "Auto join".into(), ink: GOLD, lines: vec![line("On: a group with room for you takes you in without asking."), line("Off: you say yes or no when one invites you.")], ..Default::default() }),
            Do::AtOnce => Some(Tip { title: "Auto join".into(), ink: GOLD, lines: vec![line("On: players who fit join your group without asking."), line("Off: they ask first, and you say yes or no.")], ..Default::default() }),
            _ => None,
        }
    }
}

fn levels_said(min: u8, max: u8) -> String {
    match (min, max) {
        (..=1, 60..) => "Any level".to_string(),
        (a, b) if a == b => format!("Level {a}"),
        (a, b) => format!("Levels {a} to {b}"),
    }
}

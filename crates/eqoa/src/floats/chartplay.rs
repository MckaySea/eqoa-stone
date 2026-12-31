//! `Play`'s half of the map as a pop-up (`floats::chart`): the map's own page taken in as
//! it opens, however it was opened, and what is done in the window.

use super::Play;
use crate::floats::chart::{self, Do};
use crate::floats::{Hit, Tip, Win};
use crate::skin::paint::{GOLD, WHITE};
use crate::sound::Cue;

impl Play {
    /// Each frame, before the map's: its page just opened (M, its icon, the minimap, the
    /// edit box gone back from) is the window's; opened again, the window goes, or comes
    /// to the front where another is over it. Nothing of it with the Map off.
    pub(super) fn adopt_map(&mut self) {
        let up = self.floats.is_open(Win::Map);
        if !crate::settings::map() {
            if up {
                self.close_float(Win::Map);
            }
            return;
        }
        if !self.map.open || !self.floats_on() || self.mode != 0 || self.is_dead() {
            return;
        }
        self.map.to_window();
        if up && self.floats.open.last() != Some(&Win::Map) && self.float_covered(Win::Map) {
            self.floats.raise(Win::Map);
            self.cues.push(Cue::Ui(13));
        } else {
            self.toggle_float(Win::Map);
        }
    }

    pub(super) fn chart_act(&mut self, d: Do) {
        if !matches!(d, Do::Quests | Do::Filter(_)) {
            self.floats.chart.quests = false;
        }
        match d {
            Do::Sheet => {
                if let Some(f) = self.floats.pointer {
                    self.map.sheet_hold(f);
                }
                return;
            }
            Do::Zoom(n) => self.map.sheet_wheel(None, n as f32),
            Do::Here => self.map.sheet_here(),
            Do::Markers => self.map.sheet_markers(),
            Do::Towns => self.map.sheet_towns(),
            Do::Quests => {
                if !self.map.sheet_quests() {
                    self.floats.chart.quests ^= true;
                }
            }
            Do::Filter(i) => {
                self.floats.chart.quests = false;
                self.map.sheet_quest_row(i);
            }
            Do::Places => self.floats.chart.places ^= true,
            Do::Place(i) => self.map.sheet_place(i),
            Do::Camps => self.map.camp_level = if self.map.camp_level.is_some() { None } else { Some(chart::step(None, self.dump.player.level as u8, 0)) },
            Do::Level(by) => self.map.camp_level = Some(chart::step(self.map.camp_level, self.dump.player.level as u8, by)),
            Do::Clear => self.map.sheet_clear(),
            Do::Dungeon(on) => self.map.choose_dungeon(on),
            Do::Mark => {
                if let Some((spot, target)) = self.mark_here() {
                    let d = self.map.mark_draft(spot, None);
                    self.close_float(Win::Map);
                    self.mark_ask(d, target);
                }
            }
            // the game's own box asks its name, and the map comes back after it
            Do::Suggest => {
                self.map.sheet_suggest();
                self.close_float(Win::Map);
            }
        }
        self.cues.push(Cue::Ui(11));
    }

    /// The map let go of where it was pressed: a waypoint.
    pub(super) fn chart_click(&mut self, f: [f32; 2]) {
        if self.map.sheet_click(f) {
            self.cues.push(Cue::Ui(13));
        }
    }

    /// The right button on the map: a marker of the player's own there, or the one there
    /// changed (`map::mine`).
    pub(super) fn chart_right(&mut self, f: [f32; 2]) {
        let Some((spot, old)) = self.map.stone.pixel(f).and_then(|s| self.map.mark_under(s)) else { return };
        let d = self.map.mark_draft(spot, old);
        self.close_float(Win::Map);
        self.mark_ask(d, false);
        self.cues.push(Cue::Ui(11));
    }

    pub(super) fn chart_tip(&self, d: Do) -> Option<Tip> {
        let (title, words) = match d {
            Do::Markers => ("Markers", "Coaches, and camps with their levels and drops. Point at one for more."),
            Do::Towns => ("Towns", "The names of the towns."),
            Do::Quests => ("Quests", "Who has a quest for you, and where your own quests take you."),
            Do::Places => ("Places", "The worlds and towns to look at."),
            Do::Dungeon(true) if self.map.in_city() => ("City", "The city you are in, close up as the minimap shows it, as far as it is loaded round you."),
            Do::Dungeon(false) if self.map.in_city() => ("World", "The map of the world."),
            Do::Dungeon(true) => ("Dungeon", "The place you are in, under its roof: the floor you are on, as far as it is loaded round you. The map opens on it from now on."),
            Do::Dungeon(false) => ("World", "The map of the world. The map opens on it from now on."),
            Do::Here => ("Find Me", "Back to where you are. The map then goes with you."),
            Do::Camps => ("Camps for a Level", "Lights the camps whose monsters are that level."),
            Do::Mark => ("Add Marker", "A marker of your own at your target, or where you stand. Right-click the map to put one anywhere, or on one of yours to change or delete it. Only you see them."),
            Do::Suggest => ("Suggest a Place", "Asks for a marker on everyone's map: at your new waypoint, or at your target while the map goes with you. A GM looks at it first."),
            _ => return None,
        };
        Some(Tip { title: title.into(), ink: GOLD, lines: vec![(words.into(), WHITE)], ..Default::default() })
    }

    /// The places there are to look at: their words, whether a town, and the one shown.
    pub(super) fn chart_places(&self) -> Vec<(String, bool, bool)> {
        use crate::map::places::Row;
        let (world, home) = self.map.sheet_world().unwrap_or((-1, true));
        self.map
            .place_rows()
            .into_iter()
            .map(|r| (self.map.place_label(r, self.words.as_ref()), matches!(r, Row::Town(_)), if home && self.map.following() { r == Row::Here } else { r == Row::World(world) }))
            .collect()
    }

    /// The map's part of the window as it was just drawn, for the map's own frame; none
    /// where it was not.
    pub(super) fn chart_drawn(&mut self, at: Option<([f32; 4], (u32, u32))>, hit: Option<Hit>) {
        let s = &mut self.map.stone;
        s.at = at;
        s.pointer = hit.filter(|h| matches!(h.act, crate::floats::Act::Chart(Do::Sheet))).and(self.floats.pointer).and_then(|p| s.pixel(p));
    }
}

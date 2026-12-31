//! The player's own markers on the map: a named creature's place, a door, a camp. They are
//! kept in this client's settings (`settings::map_marks`, `map-marks.opt`), one list for
//! every character and server, and never sent anywhere: the community's list
//! (`community`) is a different thing, asked for by its own button.
//!
//! They stand among the community's pins (`Community::marks`, of kind `Mine`), so that
//! they are drawn, named, pointed at and clicked as those are, in a colour of their own;
//! and on the minimap.
//!
//! A right click on the map puts one there, or on one of them changes it (an empty name
//! takes it away); Add Marker puts one at the target, or where the player stands;
//! `/marker <name>` does without the map (`play::minemark`).

use super::community::{Community, Kind, Mark, Spot, clip, NAME_MAX, NOTE_MAX, parse};
use super::*;

/// The edit box's purposes for a marker's name and note (`play::minemark`).
pub const NAME_PURPOSE: u32 = 0x7E30_0004;
pub const NOTE_PURPOSE: u32 = 0x7E30_0005;

/// A marker being typed: where, the one it changes, and how the map was.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub spot: Spot,
    pub old: Option<Mark>,
    pub name: Option<String>,
    /// how the map was, none for one it was not up for
    pub back: Option<Back>,
}

/// How the map was when the edit box came up (`Map::marked`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Back {
    follow: bool,
    view: Option<View>,
    dungeon: bool,
    town: bool,
}

/// The list out of its file's words: none for a file that is not one.
pub fn read(text: &str) -> Option<Vec<Mark>> {
    if text.trim().is_empty() {
        return Some(Vec::new());
    }
    let mut marks = parse(text)?.1;
    for (i, m) in marks.iter_mut().enumerate() {
        (m.id, m.kind) = (i as i64, Kind::Mine);
    }
    Some(marks)
}

pub fn write(marks: &[Mark]) -> String {
    let list: Vec<_> = marks.iter().map(|m| serde_json::json!({ "world": m.world, "x": m.at[0], "z": m.at[1], "name": m.name, "note": m.note })).collect();
    serde_json::json!({ "version": 1, "marks": list }).to_string()
}

fn same(a: &Mark, b: &Mark) -> bool {
    (a.world, a.at, &a.name) == (b.world, b.at, &b.name)
}

impl Community {
    pub fn mine(&self) -> impl Iterator<Item = &Mark> {
        self.marks.iter().filter(|m| m.kind == Kind::Mine)
    }

    /// The player's own put among the list's, after the list came or theirs changed.
    pub(super) fn join_mine(&mut self) {
        self.marks.retain(|m| m.kind != Kind::Mine);
        self.marks.extend(self.own.iter().flatten().cloned());
    }

    /// Theirs read, the first frame.
    pub(super) fn read_mine(&mut self) {
        if self.own.is_none() {
            self.own = Some(read(&crate::settings::map_marks()).unwrap_or_else(|| {
                crate::say("map: your markers' file does not read: left as it is");
                Vec::new()
            }));
            self.join_mine();
        }
    }

    /// `old` taken away and `new` put, and the list kept: read again first, so that another
    /// window's are not lost. The error says what went wrong; then nothing has changed.
    pub fn change_mine(&mut self, old: Option<&Mark>, new: Option<(Spot, &str, &str)>) -> Result<(), String> {
        let mut marks = read(&crate::settings::map_marks()).ok_or("your markers' file (map-marks.opt) does not read")?;
        if let Some(o) = old {
            marks.retain(|m| !same(m, o));
        }
        if let Some((spot, name, note)) = new {
            marks.push(Mark { id: 0, world: spot.world, at: spot.at, name: clip(name, NAME_MAX), note: clip(note, NOTE_MAX), kind: Kind::Mine });
        }
        for (i, m) in marks.iter_mut().enumerate() {
            m.id = i as i64;
        }
        crate::settings::save_map_marks(&write(&marks))?;
        self.pinned = None;
        self.own = Some(marks);
        self.join_mine();
        Ok(())
    }
}

impl Map {
    /// Where the player is on this frame's map.
    pub fn player_place(&self) -> Option<[f32; 2]> {
        self.player_at
    }

    /// The player's own marker under window pixel `s`, or the place there: what a right
    /// click changes or puts. Nothing off the world.
    pub fn mark_under(&self, s: [f32; 2]) -> Option<(Spot, Option<Mark>)> {
        let (v, w) = (self.view?, self.world.as_ref()?);
        if crate::settings::map_markers() {
            let (r, reach) = (self.pin_size(v), view::marker_reach(self.size, false));
            let far = |m: &Mark| {
                let p = community::head(v.to_window(self.size, m.at), r);
                (p[0] - s[0]).hypot(p[1] - s[1])
            };
            let near = self.community.mine().filter(|m| m.world == w.index && planes::shows(self.plane(), m.at) && far(m) <= reach).min_by(|a, b| far(a).total_cmp(&far(b)));
            if let Some(m) = near {
                return Some((Spot { world: m.world, at: m.at }, Some(m.clone())));
            }
        }
        let (at, e) = (v.to_world(self.size, s), self.extent()?);
        (at[0] >= e[0] && at[0] <= e[2] && at[1] >= e[1] && at[1] <= e[3]).then_some((Spot { world: w.index, at }, None))
    }

    /// How the map is now, for its return after the edit box (`marked`).
    pub fn mark_draft(&self, spot: Spot, old: Option<Mark>) -> Draft {
        Draft { spot, old, name: None, back: Some(Back { follow: self.follow, view: self.view, dungeon: self.dungeon, town: self.town.is_some() }) }
    }

    /// The map back as it was when the edit box came up; nothing for one it was not up for.
    pub fn marked(&mut self, d: &Draft) {
        let Some(b) = d.back else { return };
        self.resume(b.follow);
        if !b.town {
            // it had left the town's map for the world's, or never was on it
            self.world_view();
            self.follow = b.follow;
        }
        self.dungeon = b.dungeon;
        self.view = b.view;
        if let Some(w) = self.world.as_mut().filter(|_| !b.dungeon) {
            w.view = b.view;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(x: f32) -> Spot {
        Spot { world: 0, at: [x, 20.0] }
    }

    /// Kept, read back by a new start, changed and taken away; the community's list coming
    /// in leaves them.
    #[test]
    fn they_are_kept_changed_and_taken_away() {
        let mut c = Community::default();
        c.read_mine();
        assert_eq!(c.mine().count(), 0);
        c.change_mine(None, Some((spot(10.5), " Boss Boltug ", "bottom floor"))).unwrap();
        c.change_mine(None, Some((spot(30.0), "Dolby", ""))).unwrap();
        let mut again = Community::default();
        again.read_mine();
        let all: Vec<Mark> = again.mine().cloned().collect();
        assert_eq!(all.iter().map(|m| (m.name.as_str(), m.at, m.note.as_str())).collect::<Vec<_>>(), [("Boss Boltug", [10.5, 20.0], "bottom floor"), ("Dolby", [30.0, 20.0], "")]);
        again.take_for_test(vec![Mark { id: 9, world: 0, at: [1.0, 1.0], name: "Theirs".into(), note: String::new(), kind: Kind::Camp }]);
        assert_eq!((again.marks.len(), again.mine().count()), (3, 2));
        again.change_mine(Some(&all[0]), Some((spot(10.5), "Boltug", ""))).unwrap();
        assert!(again.mine().any(|m| m.name == "Boltug") && !again.mine().any(|m| m.name == "Boss Boltug"));
        again.change_mine(Some(&all[1]), None).unwrap();
        assert_eq!((again.marks.len(), again.mine().count()), (2, 1));
        // the other window, which has not seen that, puts one: none is lost or comes back
        c.change_mine(None, Some((spot(50.0), "Third", ""))).unwrap();
        assert_eq!(c.mine().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Boltug", "Third"]);
    }

    /// A file that does not read is never written over.
    #[test]
    fn a_file_that_does_not_read_is_left() {
        crate::settings::save_map_marks("{ half a fi").unwrap();
        let mut c = Community::default();
        c.read_mine();
        assert!(c.change_mine(None, Some((spot(1.0), "Mob", ""))).is_err());
        assert_eq!((crate::settings::map_marks().as_str(), c.mine().count()), ("{ half a fi", 0));
    }
}

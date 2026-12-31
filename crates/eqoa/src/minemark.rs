//! The player's own map markers typed (`map::mine`): the edit box asks a name, then a note;
//! an empty name on one that is there takes it away. Nothing is sent to any server.

use super::Play;
use crate::map::community::{NAME_MAX, NOTE_MAX, Spot, clip};
use crate::map::mine::{Draft, NAME_PURPOSE, NOTE_PURPOSE};

const NEW_TITLE: &str = "Name your marker";
const OLD_TITLE: &str = "Your marker's name (empty deletes it)";
const NOTE_TITLE: &str = "A note on it, or none";

impl Play {
    /// The edit box up for the marker `d`: its name typed already where it has one, the
    /// target's where it is put on the target (`target`).
    pub(super) fn mark_ask(&mut self, d: Draft, target: bool) {
        self.open_edit(NAME_PURPOSE, NAME_MAX, -1, target);
        if let Some(m) = &d.old {
            self.edit.set_text(&crate::ui::wide(&m.name));
        }
        self.edit.title = crate::ui::wide(if d.old.is_some() { OLD_TITLE } else { NEW_TITLE });
        self.map.community.mark = Some(d);
    }

    /// Where a marker goes without a place pointed at: the target, else the player, where the
    /// walk has them (their own actor stays where the server last put it); and whether it is
    /// the target's.
    pub(super) fn mark_here(&self) -> Option<(Spot, bool)> {
        let (world, me) = (self.world_id(), self.self_id32());
        let target = self.actor_pos(self.target).filter(|_| Some(self.target) != me);
        let at = target.map(|t| [t[0], t[2]]).or(self.map.player_place()).or_else(|| self.actor_pos(me?).map(|p| [p[0], p[2]]))?;
        Some((Spot { world, at }, target.is_some()))
    }

    /// `/marker <name>`: a marker at the target, or where the player stands; without a
    /// name the target's, else it is asked.
    pub(super) fn marker_command(&mut self, arg: &str) {
        let Some((spot, target)) = self.mark_here() else {
            self.add_chat("Marker: your place is not known yet.".into(), [1.0; 4]);
            return;
        };
        let name = Some(clip(arg, NAME_MAX)).filter(|n| !n.is_empty()).or_else(|| self.target_name().filter(|_| target).map(|n| clip(n.trim_end_matches('\0'), NAME_MAX)).filter(|n| !n.is_empty()));
        match name {
            Some(n) => {
                let line = self.mark_keep(&Draft { spot, old: None, name: None, back: None }, &n, "");
                self.add_chat(line, [1.0; 4]);
            }
            None => self.mark_ask(Draft { spot, old: None, name: None, back: None }, false),
        }
    }

    /// The marker kept; what to say of it.
    fn mark_keep(&mut self, d: &Draft, name: &str, note: &str) -> String {
        match self.map.community.change_mine(d.old.as_ref(), Some((d.spot, name, note))) {
            Err(e) => format!("Marker not kept: {e}."),
            Ok(()) if !crate::settings::map_markers() => format!("Marker kept: {name}. Turn Markers on to see it."),
            Ok(()) => format!("Marker kept: {name}."),
        }
    }

    /// The edit box went down for a marker's name or note (`done`: with its text, else
    /// cancelled): true when it was one of these.
    pub(super) fn mark_edit_done(&mut self, purpose: u32, done: bool) -> bool {
        if purpose != NAME_PURPOSE && purpose != NOTE_PURPOSE {
            return false;
        }
        let text = String::from_utf16_lossy(&std::mem::take(&mut self.edit.text));
        self.edit.title.clear();
        self.mode = 0;
        let Some(mut d) = self.map.community.mark.take() else { return true };
        let line = match (done, d.name.take()) {
            (false, _) => None,
            (true, None) => {
                let name = clip(&text, NAME_MAX);
                if !name.is_empty() {
                    let note = d.old.as_ref().map(|m| m.note.clone()).unwrap_or_default();
                    d.name = Some(name);
                    self.map.community.mark = Some(d);
                    self.open_edit(NOTE_PURPOSE, NOTE_MAX, -1, false);
                    self.edit.set_text(&crate::ui::wide(&note));
                    self.edit.title = crate::ui::wide(NOTE_TITLE);
                    return true;
                }
                d.old.as_ref().map(|m| match self.map.community.change_mine(Some(m), None) {
                    Ok(()) => format!("Marker deleted: {}.", m.name),
                    Err(e) => format!("Marker not deleted: {e}."),
                })
            }
            (true, Some(name)) => Some(self.mark_keep(&d, &name, &text)),
        };
        if let Some(l) = line {
            if d.back.is_some() { self.map.community.notice(&l) } else { self.add_chat(l, [1.0; 4]) }
        }
        self.map.marked(&d);
        true
    }
}

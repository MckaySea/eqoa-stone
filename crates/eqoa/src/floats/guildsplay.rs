//! Find a Guild in play (`floats::guilds`): what its buttons and its keys ask, and the list
//! the server sends in answer (`guildfinderplay` keeps it).

use super::Play;
use crate::extras::field::Typed;
use crate::floats::guilds::{Do, NOTICE_MOST};
use crate::floats::{Answer, Ask, Win};
use crate::guildfinder::{FinderUp, MSG_GUILD_LIST, OFFICER};
use crate::sound::Cue;

impl Play {
    /// The window brought up with the list asked for afresh; `ours`: on the player's own
    /// guild, where they are an officer of it.
    pub(super) fn open_guilds(&mut self, ours: bool) {
        if !self.floats_on() {
            self.guild_list_action(MSG_GUILD_LIST);
            return;
        }
        self.floats.guilds.own_first = ours;
        self.guild_list_action(MSG_GUILD_LIST);
        self.adopt_window();
        self.cues.push(Cue::Ui(13));
    }

    /// The list came: what was asked is answered.
    pub(super) fn guilds_heard(&mut self) {
        self.floats.guilds.asked = None;
    }

    fn ask_guilds(&mut self, up: &FinderUp) {
        let now = self.session.now() as i64;
        if self.floats.guilds.busy(now) {
            return;
        }
        if let Some(m) = up.ask() {
            self.session.send(&m);
            self.floats.guilds.asked = Some(now);
            self.cues.push(Cue::Ui(13));
        }
    }

    pub(super) fn guilds_act(&mut self, d: Do) {
        let g = &mut self.floats.guilds;
        let list = &self.guild_list.data;
        match d {
            Do::Pick(i) => {
                g.guild = g.shown.get(i).copied();
                self.cues.push(Cue::Ui(11));
            }
            Do::One(i) => {
                g.one = g.shown.get(i).copied();
                self.cues.push(Cue::Ui(11));
            }
            Do::Apply | Do::TakeBack => {
                if let Some(up) = g.deed(list) {
                    self.ask_guilds(&up);
                }
            }
            Do::Accept => {
                if let Some(a) = g.applicant(list) {
                    let up = FinderUp::Accept(a.id);
                    self.ask_guilds(&up);
                }
            }
            Do::TurnDown => {
                let Some(a) = g.applicant(list) else { return };
                let (words, id) = (format!("Turn down {}? They can apply again.", a.name), a.id);
                self.floats.ask = Some(Ask { words, answers: vec![("Turn Down".into(), Answer::TurnDown(id)), ("Never Mind".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(15));
            }
            Do::Message => {
                if let Some(name) = g.applicant(list).map(|a| a.name.clone()) {
                    self.cues.push(Cue::Ui(13));
                    self.tell_to(&name);
                }
            }
            Do::Edit => {
                g.edit(list);
                self.cues.push(Cue::Ui(11));
            }
            Do::Save => {
                let text: String = g.note.text.trim().chars().take(NOTICE_MOST).collect();
                if text == list.head.message.trim() {
                    g.cancel();
                    self.cues.push(Cue::Ui(8));
                } else if !g.busy(self.session.now() as i64) {
                    g.cancel();
                    // (said at once: the list has it a moment later)
                    self.guild_list.data.head.message = text.clone();
                    self.ask_guilds(&FinderUp::Message(text));
                }
            }
            Do::Cancel => {
                g.cancel();
                self.cues.push(Cue::Ui(8));
            }
            Do::Open => {
                let up = FinderUp::Open(list.head.closed);
                self.ask_guilds(&up);
            }
            Do::Refresh => {
                self.guild_list.data.waiting = true;
                self.ask_guilds(&FinderUp::Refresh);
            }
        }
    }

    /// Someone who asked to join answered no, once that is sure.
    pub(super) fn guilds_turned_down(&mut self, id: u32) {
        self.ask_guilds(&FinderUp::Decline(id));
    }

    /// Someone who applied, by their row: chosen, and their name.
    pub(super) fn guilds_one(&mut self, i: usize) -> Option<String> {
        let id = self.floats.guilds.shown.get(i).copied()?;
        self.floats.guilds.one = Some(id);
        self.floats.guilds.applicant(&self.guild_list.data).map(|a| a.name.clone())
    }

    /// A key while the notice is written: Enter keeps it, Escape leaves it as it was.
    pub(super) fn guilds_typed(&mut self, k: &Typed) -> bool {
        if self.floats.typing_in() != Some(Win::Guilds) || !self.floats.guilds.editing {
            return false;
        }
        match k {
            Typed::Enter => self.guilds_act(Do::Save),
            Typed::Escape => self.guilds_act(Do::Cancel),
            _ => return false,
        }
        true
    }

    /// The keys of the window: the arrows its list, Tab its tabs, Enter applies.
    pub(super) fn guilds_key(&mut self, down: i32, along: i32) -> bool {
        let g = &mut self.floats.guilds;
        if down != 0 {
            g.step(down);
        } else if along != 0 {
            if self.guild_list.data.head.standing & OFFICER == 0 {
                return false;
            }
            g.go(1 - g.tab.min(1));
        } else {
            // (only that: a slip would let someone in, or take back what was asked)
            if g.tab == 1 || !matches!(g.deed(&self.guild_list.data), Some(FinderUp::Apply(_))) {
                return false;
            }
            self.guilds_act(Do::Apply);
            return true;
        }
        self.cues.push(Cue::Ui(11));
        true
    }

    /// The player is an officer of their guild, by its roster.
    pub(super) fn guild_officer(&self) -> bool {
        self.guild.in_guild && self.guild.rank(self.dump.player.id as i32) >= 1
    }
}

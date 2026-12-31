//! `Play`'s half of the settings (`floats::settings`, over `options::WndOptions`) and
//! of training (`floats::training`, over `trainer`).

use super::Play;
use crate::floats::settings::{self as pop, Do};
use crate::floats::training;
use crate::floats::{Answer, Ask, Tip, Win};
use crate::options::{Group, OptionsUp, WndOptions};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;
use crate::trainer::{self, Data};

/// Points sent and never answered are waited for no longer than this.
const WAIT: i64 = 8_000;
/// Move HUD's row.
const MOVE_HUD: i32 = 76;
/// Battle Music's.
const BATTLE: i32 = 2;

impl Play {
    // ---- the settings -------------------------------------------------------

    /// The Options window as it comes up, taken in: at the row or the page it was
    /// asked for.
    pub(super) fn adopt_settings(&mut self) {
        self.panel_open = false;
        let s = &mut self.floats.settings;
        if !s.begun {
            s.begun = true;
            s.field.clear();
            (s.lit, s.about, s.hearing) = (None, None, false);
            self.options_wnd.begin_pop(&self.options);
        }
        // the game's menu is the tab Escape turns to, not one the settings come back to
        s.tab(0);
        let to = |g: Group| crate::options::groups().iter().position(|x| x.1 == g);
        if std::mem::take(&mut self.controls_open) {
            s.choose(to(Group::Controls).unwrap_or(0));
        } else if let Some((page, item)) = self.option_due.take() {
            s.choose(WndOptions::group_of(page).and_then(to).unwrap_or(0));
            s.look = Some(item);
        }
        self.cues.push(Cue::Ui(13));
    }

    /// What the settings ask of the game, done with the window still up.
    fn option_ups(&mut self, ups: Vec<OptionsUp>) {
        for up in ups {
            match up {
                OptionsUp::Apply => {
                    self.apply_camera = true;
                    self.sound_ops.push(OptionsUp::PreviewEnd);
                }
                OptionsUp::Transfer(row) => self.account_settings_up(row),
                up => self.sound_ops.push(up),
            }
        }
    }

    /// The settings about to be put away: kept, or asked about first (false then).
    pub(super) fn leave_settings(&mut self) -> bool {
        if !self.floats.settings.begun {
            return true;
        }
        if self.options_wnd.changed_pop(&self.options) {
            if !crate::settings::auto_save() {
                let mut words = "Save the changes you made?".to_string();
                if crate::settings::account_notice_due() {
                    words = format!("{words} {}", crate::settings::ACCOUNT_NOTICE);
                }
                self.floats.ask = Some(Ask { words, answers: vec![("Save".into(), Answer::Settings(true)), ("Undo Them".into(), Answer::Settings(false)), ("Go Back".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(15));
                return false;
            }
            self.keep_settings(true);
        }
        self.settings_gone();
        true
    }

    pub(super) fn settings_gone(&mut self) {
        self.floats.settings.begun = false;
        self.floats.settings.due.clear();
        self.options_wnd.controls_pop(false);
        let mut ups = Vec::new();
        self.options_wnd.preview_pop(&self.options, false, &mut ups);
        self.option_ups(ups);
    }

    /// The changes saved, or put back.
    pub(super) fn keep_settings(&mut self, yes: bool) {
        let mut ups = Vec::new();
        if yes {
            if crate::settings::account_notice_due() {
                crate::settings::account_notice_seen();
            }
            self.options_wnd.save_pop(&mut self.options, &mut ups);
        } else {
            self.options_wnd.undo_pop(&mut self.options, &mut ups);
        }
        self.option_ups(ups);
    }

    /// What was asked of the settings since the last frame, done.
    pub(super) fn run_settings(&mut self, vui: &vi::ui::Vui, r: &mut dyn vi::ui::Raster) {
        if !self.floats.is_open(Win::Options) {
            return;
        }
        self.options_wnd.controls_pop(self.floats.settings.binds_up());
        let (mut cues, mut ups) = (Vec::new(), Vec::new());
        for (d, x) in std::mem::take(&mut self.floats.settings.due) {
            // a key waited for, and something else pressed: it is no longer
            let waited = self.options_wnd.controls_pop(self.floats.settings.binds_up()).capture.take().is_some();
            let (w, o) = (&mut self.options_wnd, &mut self.options);
            match d {
                Do::Tab(n) => {
                    self.floats.settings.tab(n);
                    cues.push(11);
                }
                Do::Group(n) => {
                    self.floats.settings.choose(n);
                    cues.push(11);
                }
                Do::Step(item, _) if crate::options::WndOptions::warned(item).is_some() => {
                    let Some((words, yes)) = crate::options::WndOptions::warned(item) else { continue };
                    self.floats.ask = Some(Ask { words, answers: vec![(yes.into(), Answer::Accept(item)), ("Never Mind".into(), Answer::Keep)] });
                    cues.push(15);
                }
                Do::Step(item, by) => {
                    w.step_pop(o, item, by, &mut cues, &mut ups);
                    self.floats.settings.hearing = item == BATTLE;
                }
                Do::Press(item) => w.press_pop(vui, &*r, o, item, &mut cues, &mut ups),
                Do::Slide(item, [x0, x1]) => w.slide_pop(vui, o, item, ((x - x0) / (x1 - x0).max(0.01)).clamp(0.0, 1.0), &mut cues, &mut ups),
                Do::Bind(row, col) => {
                    if !waited {
                        w.controls_pop(true).wait_for(row, col, &mut cues);
                    }
                }
                Do::Defaults => {
                    self.floats.ask = Some(Ask { words: "Put every key and button back where it began?".into(), answers: vec![("Reset Them".into(), Answer::ResetKeys), ("Never Mind".into(), Answer::Keep)] });
                    cues.push(15);
                }
                Do::Macros => {
                    w.open_macros(vui, &*r, o);
                    self.floats.full_options = true;
                    self.mode = 34;
                    self.panel_open = false;
                    self.panel_keys.clear();
                    cues.push(13);
                }
                Do::Save => {
                    cues.push(13);
                    self.keep_settings(true);
                }
                Do::Undo => {
                    cues.push(8);
                    self.keep_settings(false);
                }
                Do::Done => {
                    cues.push(8);
                    self.close_float(Win::Options);
                }
            }
            // the HUD's pieces to be moved: the window out of their way
            if matches!(d, Do::Step(MOVE_HUD, _) | Do::Press(MOVE_HUD)) && crate::hudlayout::unlocked() {
                self.keep_settings(true);
                self.settings_gone();
                self.floats.close(Win::Options);
            }
        }
        if self.floats.is_open(Win::Options) {
            let hearing = self.floats.settings.hearing && self.floats.settings.group() == Group::Sound;
            self.options_wnd.preview_pop(&self.options, hearing, &mut ups);
        }
        self.option_ups(ups);
        self.cues.extend(cues.into_iter().map(Cue::Ui));
    }

    /// The control of row `row`: its key put away.
    pub(super) fn clear_bind(&mut self, row: usize) {
        let mut cues = Vec::new();
        self.options_wnd.controls_pop(true).unbind(row, &mut cues);
        self.cues.extend(cues.into_iter().map(Cue::Ui));
    }

    pub(super) fn accept_setting(&mut self, item: i32) {
        let (mut cues, mut ups) = (Vec::new(), Vec::new());
        self.options_wnd.accept_pop(&mut self.options, item, &mut cues, &mut ups);
        self.option_ups(ups);
        self.cues.extend(cues.into_iter().map(Cue::Ui));
    }

    pub(super) fn reset_keys(&mut self) {
        let mut cues = Vec::new();
        self.options_wnd.controls_pop(true).put_back(&mut cues);
        self.cues.extend(cues.into_iter().map(Cue::Ui));
    }

    /// What is said at the foot of the settings.
    pub(super) fn settings_note(&mut self, vui: &vi::ui::Vui) -> String {
        let s = &self.floats.settings;
        let (searching, about, bind) = (s.field.on(), s.about, s.about_bind);
        if s.in_menu && !searching {
            let pl = &self.dump.player;
            return format!("{}, level {}. {}", pl.name, pl.level, self.floats.settings.place);
        }
        if if searching { bind.is_some() || self.options_wnd.waiting_pop().is_some() } else { s.controls() } {
            let c = self.options_wnd.controls_pop(true);
            if let Some(s) = c.said(vui) {
                return s;
            }
            return match bind.and_then(|r| crate::binds::ROWS.get(r)) {
                Some(row) if !row.help.is_empty() => crate::bindpage::expand(vui, row.help),
                _ => "Click a key to change it, right-click it to clear it.".into(),
            };
        }
        about.and_then(|i| self.options_wnd.note_pop(i)).unwrap_or_default()
    }

    /// The settings the window shows now.
    pub(super) fn settings_shown(&self, vui: &vi::ui::Vui) -> Vec<(String, Vec<crate::options::Line>)> {
        let s = &self.floats.settings;
        if s.field.on() {
            self.options_wnd.found(vui, &self.options, &s.field.text)
        } else if s.controls() || s.in_menu {
            Vec::new()
        } else {
            self.options_wnd.sections(vui, &self.options, s.group())
        }
    }

    pub(super) fn binds_shown(&self, vui: &vi::ui::Vui) -> Vec<pop::Bind> {
        if self.floats.settings.binds_up() { pop::rows(vui, &self.floats.settings) } else { Vec::new() }
    }

    // ---- training -----------------------------------------------------------

    /// What the trainer reads off the player.
    pub(super) fn trainer_data(&self) -> Data<'_> {
        let pl = &self.dump.player;
        Data {
            name: &pl.name,
            class: pl.class as i32,
            race: pl.race as i32,
            level: pl.level as i32,
            base: &self.stats.base,
            cur: &self.stats.stat,
            p40: pl.p40 as i32,
            p44: pl.p44 as i32,
            mastery: &self.cm.m.stats,
            bonuses: &self.cm.m.bonuses,
            inv: &self.dump.inventory,
            slot_words: self.start.as_ref().map_or(&[][..], |s| &s.slot_words),
        }
    }

    pub(super) fn step_training(&mut self) {
        if !self.floats.is_open(Win::Training) {
            return;
        }
        let now = self.session.now() as i64;
        let p40 = self.dump.player.p40 as i32;
        let t = &mut self.floats.training;
        if self.trainer_refresh || t.spent() > p40.max(0) || t.sent.is_some_and(|at| now - at > WAIT) {
            t.begin();
        }
    }

    pub(super) fn train_act(&mut self, d: training::Do) {
        use training::Do;
        match d {
            Do::Look(_) => {}
            Do::Add(i, by) => {
                let by = if self.shift { by * 5 } else { by };
                let mut t = std::mem::take(&mut self.floats.training);
                let did = t.put(&self.trainer_data(), i, by);
                self.floats.training = t;
                self.cues.push(Cue::Ui(if did { 11 } else { 9 }));
            }
            Do::Clear => {
                self.floats.training.begin();
                self.cues.push(Cue::Ui(8));
            }
            Do::Train => {
                let now = self.session.now() as i64;
                match trainer::train_stats(&self.floats.training.add, self.dump.player.p40 as i32) {
                    Some(m) => {
                        self.session.send(&m);
                        self.floats.training.sent = Some(now);
                        self.cues.push(Cue::Ui(13));
                    }
                    None => self.cues.push(Cue::Ui(9)),
                }
            }
        }
    }

    /// Where a stat comes from.
    pub(super) fn train_tip(&self, vui: &vi::ui::Vui, d: training::Do) -> Option<Tip> {
        let training::Do::Look(i) = d else { return None };
        let d = self.trainer_data();
        let (stat, caption) = if i >= 10 { *trainer::DETAILS.get(i - 10)? } else { *trainer::STATS.get(i)? };
        let word = |id: i32| vui.words.get(id, vui.language).trim_end_matches('\0').to_string();
        // health and power are the most of each
        let of = match stat {
            7 => 8,
            9 => 10,
            s => s,
        };
        let now = Data::derived(d.cur, stat);
        let base = Data::derived(d.base, of) + trainer::mastery_stat(d.mastery, of);
        let mut lines = vec![(format!("Now: {now}"), WHITE), (format!("Without gear: {base}"), WHITE)];
        if i < 7 {
            lines.push((format!("Can reach: {}", d.cap(stat)), WHITE));
            if d.highlighted(stat) {
                lines.push(("Your class lives by this one.".into(), GOLD));
            }
        }
        let mut from: Vec<(String, i64)> = (0..d.inv.items.len()).filter_map(|k| Some((d.inv.items[k].item.name.clone(), d.find_stat(k, of)?))).collect();
        from.sort_by_key(|f| -f.1);
        if !from.is_empty() {
            lines.push((String::new(), WHITE));
        }
        for (name, v) in from.into_iter().take(10) {
            lines.push((format!("{v:+} {name}"), if v < 0 { [1.0, 0.45, 0.38, 1.0] } else { DIM }));
        }
        Some(Tip { title: word(caption), ink: GOLD, lines, foot: if i < 7 { "Hold Shift to place five at a time" } else { "" }, ..Default::default() })
    }
}

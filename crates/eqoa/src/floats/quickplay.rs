//! Quick Actions in play: its key (`Z` as the game has it), tapped for the window
//! (`floats::quick`) and held for the wheel (`extras::wheel`), what a click on either does,
//! and the pet's buttons beside its card (`extras::petbar`).

use super::Play;
use crate::extras::field::Typed;
use crate::extras::{petbar, wheel};
use crate::floats::quick::{Do, Edit, One, Place};
use crate::floats::{Act, Answer, Ask, Hold, Tip, Win};
use crate::macrogems::Gem;
use crate::mouse::Click;
use crate::quickchat::{Out, send_006c};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;
use vi::textset::Record;
use vi::ui::wide;

impl Play {
    // ---- the key ------------------------------------------------------------

    /// The quick chat's key down in play. False where the menus are to open, as they do
    /// with the windows full pages.
    pub fn quick_down(&mut self, repeat: bool) -> bool {
        if !self.quick_may() {
            return false;
        }
        if !repeat {
            self.quick_who();
            self.extras.wheel.down = Some(self.session.now() as i64);
        }
        true
    }

    /// ... let go: the wheel's choice done, or, tapped, the window up or away. False where
    /// it was not down.
    pub fn quick_up(&mut self) -> bool {
        if self.extras.wheel.down.take().is_none() {
            return false;
        }
        if self.extras.wheel.up.is_some() {
            self.wheel_done();
        } else if self.floats.is_open(Win::Quick) && self.floats.open.last() != Some(&Win::Quick) && self.float_covered(Win::Quick) {
            self.floats.raise(Win::Quick);
            self.cues.push(Cue::Ui(13));
        } else {
            self.toggle_float(Win::Quick);
        }
        true
    }

    /// The window lost the keys: nothing is done by a key that is only let go of.
    pub fn quick_cancel(&mut self) -> bool {
        self.extras.wheel.cancel()
    }

    fn quick_may(&self) -> bool {
        self.floats_on() && self.mode == 0 && !self.map.open && !self.search.open && !self.loading.up() && !self.is_dead() && !self.cutscene.active() && !self.hud_moving() && !crate::hideui::hidden()
    }

    /// Whose the wheel and the lines are: the character played.
    pub(super) fn quick_who(&mut self) {
        let (id, name) = (self.player.server_id, &self.dump.player.name);
        self.extras.wheel.character(id, name);
        self.floats.quick.character(id, name);
    }

    /// Each frame: the key held long enough brings the wheel up; how the pet stands.
    pub(super) fn step_quick(&mut self) {
        let now = self.session.now() as i64;
        if self.floats.is_open(Win::Quick) {
            self.quick_who();
        }
        if self.extras.wheel.down.is_some() || self.extras.wheel.up.is_some() {
            if !self.quick_may() || self.floats.typing() || self.extras_over() {
                self.extras.wheel.cancel();
            } else if self.extras.wheel.up.is_none() && self.extras.wheel.down.is_some_and(|t| now - t >= wheel::HOLD) {
                let b = crate::hudlayout::Beyond::of(self.hud_size);
                self.extras.wheel.open(self.extras.pointer, b.screen());
                (self.floats.menu, self.floats.picker, self.extras.menu) = (None, None, None);
                self.cues.push(Cue::Ui(11));
            }
        }
        if let Some(p) = self.extras.pointer {
            self.extras.wheel.point(p);
        }
        let pet = (self.pet_id != u32::MAX).then(|| self.pet_said().map_or_else(String::new, |p| p.0));
        petbar::step(pet.as_deref(), self.loading.up(), now);
    }

    // ---- the wheel ----------------------------------------------------------

    pub(super) fn wheel_up(&self) -> bool {
        self.extras.wheel.up.is_some()
    }

    /// What it is on done, and it away.
    fn wheel_done(&mut self) {
        let Some(g) = self.extras.wheel.take() else { return self.cues.push(Cue::Ui(8)) };
        self.cues.push(Cue::Ui(13));
        self.quick_run(&g.line);
    }

    /// The left button down with the wheel up: what is under it, at once.
    pub(super) fn wheel_press(&mut self, f: [f32; 2]) -> bool {
        if !self.wheel_up() {
            return false;
        }
        self.extras.wheel.point(f);
        self.extras.wheel.down = None;
        self.wheel_done();
        // the button let go is this one's still
        let place = crate::floats::Place { at: [0.0; 2], percent: 100, size: None };
        self.floats.hold = Some(Hold { win: None, act: Act::Ground, from: f, shown: None, place, start: 0.0, moved: false });
        true
    }

    /// The mouse moved by `d` pixels while it turns the view: with the wheel up it is the
    /// wheel's.
    pub fn wheel_motion(&mut self, d: (f64, f64)) -> bool {
        let k = 448.0 / self.hud_size.1.max(1) as f32;
        self.extras.wheel.motion([d.0 as f32 * k, d.1 as f32 * k])
    }

    pub(super) fn draw_wheel(&self, c: &mut crate::extras::canvas::Canvas) {
        if self.wheel_up() {
            let key = super::stone_ui::row_key("quick_chat").unwrap_or_else(|| "the key".into());
            self.extras.wheel.draw(c, self.pet_id != u32::MAX, &key);
        }
    }

    // ---- the pet's buttons ----------------------------------------------------

    /// A click on one of the pet's buttons. True when it is on them.
    pub(super) fn petbar_click(&mut self, c: &Click, f: [f32; 2]) -> bool {
        if self.mode != 0 || self.pet_id == u32::MAX || crate::hideui::hidden() {
            return false;
        }
        let Some(n) = petbar::at(f) else { return false };
        if !matches!(c, Click::Right(..)) {
            self.cues.push(Cue::Ui(13));
            self.do_action(crate::quickchat::COMMANDS[petbar::ORDERS[n].command as usize].0, 0);
        } else if self.floats_on() {
            let words = "Hide the pet's buttons? They come back in Settings, HUD, Group & Raid, Pet Buttons.".into();
            self.floats.ask = Some(Ask { words, answers: vec![("Hide Them".into(), Answer::HidePetButtons), ("Never Mind".into(), Answer::Keep)] });
            self.cues.push(Cue::Ui(13));
        }
        true
    }

    /// Pet Buttons off, and kept so.
    pub(super) fn hide_pet_buttons(&mut self) {
        crate::settings::set_client(crate::settings::client().stone_with(|s| s.pet_buttons = false));
        if let Err(e) = crate::settings::save_client() {
            crate::say(&format!("the pet buttons' setting was not kept: {e}"));
        }
    }

    /// The pet's name, and its health of a hundred.
    pub(super) fn pet_said(&self) -> Option<(String, i32)> {
        let e = self.entities.slots.iter().flatten().find(|e| e.id == self.pet_id && self.pet_id != u32::MAX);
        let own = e.and_then(|e| e.creature.as_ref()).map(|c| c.name.trim().to_string()).filter(|n| !n.is_empty());
        let name = own.unwrap_or_else(|| self.pet_name.trim().to_string());
        (self.pet_id != u32::MAX).then(|| (name, e.map_or(100, |e| crate::hud::health_percent(e.p19) as i32)))
    }

    // ---- the window -----------------------------------------------------------

    /// A line done as a tap on its choice does it.
    fn quick_run(&mut self, line: &[u16]) {
        match (Gem { name: Vec::new(), line: line.to_vec() }).run() {
            crate::macrogems::Run::Command(msg, arg) => self.do_action(msg, arg),
            crate::macrogems::Run::Say(line) => self.say_choice(&line),
            crate::macrogems::Run::Nothing => self.cues.push(Cue::Ui(9)),
        }
    }

    /// The channel a line said goes to.
    pub(super) fn quick_channel(&self) -> &'static str {
        match self.channel {
            2 => "Group",
            3 => "Shout",
            4 => "Guild",
            crate::chat::LFG_MODE => "LFG",
            _ => "Say",
        }
    }

    pub(super) fn quick_act(&mut self, d: Do) {
        let mut cue = 11;
        self.floats.quick.note.clear();
        match d {
            Do::Use(n) => {
                let Some(one) = self.floats.quick.acts.get(n).cloned() else { return };
                if self.floats.quick.setup {
                    return self.quick_wheel(&one);
                }
                self.cues.push(Cue::Ui(13));
                return self.quick_run(&one.line);
            }
            Do::Channel => self.chat_channel_step(1),
            Do::Setup => self.floats.quick.setup = !self.floats.quick.setup,
            Do::New => self.quick_open(None),
            Do::Name | Do::Text => {
                self.floats.quick.second(d == Do::Text);
                self.floats.type_in(Some(Win::Quick));
            }
            Do::Put(n) => {
                self.floats.quick.put(n);
                self.floats.type_in(Some(Win::Quick));
            }
            Do::Cancel => {
                self.floats.quick.edit = None;
                cue = 8;
            }
            Do::Save => {
                self.quick_save();
                cue = 13;
            }
            Do::Bar => {
                if let Some(one) = self.floats.quick.edit.as_ref().and_then(Edit::made) {
                    self.floats.quick.edit = None;
                    self.hold_macro(wide(&one.name), one.line);
                }
                return;
            }
            Do::Delete => {
                if let Some(one) = self.floats.quick.edit.as_ref().and_then(|e| e.was.as_ref()) {
                    self.floats.ask = Some(Ask { words: format!("Delete {}? It is gone from your quick chat for good.", one.name), answers: vec![("Delete It".into(), Answer::DropLine), ("Keep It".into(), Answer::Keep)] });
                    cue = 13;
                }
            }
        }
        self.cues.push(Cue::Ui(cue));
    }

    /// `one` put on the wheel or taken off, and said.
    fn quick_wheel(&mut self, one: &One) {
        let g = one.gem();
        let did = self.extras.wheel.turn(&g);
        let name = wheel::label(&g);
        self.floats.quick.note = match did {
            wheel::Did::On => format!("{name} is on your wheel."),
            wheel::Did::Off => format!("{name} is off your wheel."),
            wheel::Did::Full => "Your wheel is full. Take one off first.".to_string(),
        };
        self.cues.push(Cue::Ui(if did == wheel::Did::Full { 9 } else { 11 }));
    }

    fn quick_open(&mut self, one: Option<One>) {
        self.floats.quick.setup = false;
        self.floats.quick.edit = Some(Edit::of(one));
        self.floats.type_in(Some(Win::Quick));
    }

    /// A right click on act `n`: its line to be changed. A macro has the menus' own editor.
    pub(super) fn quick_edit(&mut self, n: usize) {
        let Some(one) = self.floats.quick.acts.get(n).cloned() else { return };
        self.floats.quick.note.clear();
        if one.text() {
            self.cues.push(Cue::Ui(13));
            self.quick_open(Some(one));
        } else if crate::macrolines::is_macro(&one.line) {
            self.macro_command("");
        } else {
            self.floats.quick.note = format!("{} does the same for everyone. Only lines can be edited.", one.name);
            self.cues.push(Cue::Ui(9));
        }
    }

    fn quick_save(&mut self) {
        let Some(e) = self.floats.quick.edit.take() else { return };
        if e.was.is_some() && !e.changed() && e.made().is_some() {
            return;
        }
        let Some(is) = e.made().filter(|m| self.quick_read(&m.line).encode_utf16().count() < 128) else {
            self.floats.quick.edit = Some(e);
            return;
        };
        match e.at {
            Some(Place::Menu(id, k)) => self.quick_set(id, k, Some(&is)),
            at => {
                let own = match at {
                    Some(Place::Mine(n)) => Some(n),
                    _ => None,
                };
                if !self.floats.quick.keep(own, is.gem()) {
                    self.floats.quick.note = "There is no room for more. Delete one first.".to_string();
                    self.floats.quick.edit = Some(e);
                    return;
                }
                if own.is_none() {
                    // where the new one is, at its end
                    (self.floats.quick.tab, self.floats.quick.top) = (usize::MAX, i32::MAX);
                    self.floats.quick.field.text.clear();
                }
            }
        }
        self.floats.quick.note = format!("{} is saved.", is.name);
        if let Some(was) = &e.was {
            // what is of it on the wheel and the bars is what it is now
            let (was, is) = (was.gem(), is.gem());
            self.extras.wheel.edited(&was, &is);
            self.quick_outs(vec![Out::Edited([(was.name, was.line), (is.name, is.line)])]);
        }
    }

    /// Choice `k` of the menus' set `id` made `one`, or empty, as their editor does it.
    fn quick_set(&mut self, id: u8, k: usize, one: Option<&One>) {
        let branch = self.quick.sets.child(id, k as i32).is_some();
        let Some(pair) = self.quick.sets.set_mut(id as i32).and_then(|s| s.pairs.get_mut(k)) else { return };
        pair.text = one.map(|o| o.line.clone());
        // (the words of a branch it also is stay)
        if one.is_some() || !branch {
            pair.label = one.map(|o| wide(&o.name));
        }
        let rec = Record { slot: k as i32, text: pair.text.clone().unwrap_or_default(), label: pair.label.clone().unwrap_or_default() };
        self.quick_outs(vec![Out::Send(send_006c(id as i32, &rec))]);
    }

    /// The line being edited deleted, once it was asked.
    pub(super) fn quick_drop(&mut self) {
        let Some(one) = self.floats.quick.edit.take().and_then(|e| e.was) else { return };
        match one.at {
            Some(Place::Menu(id, k)) => self.quick_set(id, k, None),
            Some(Place::Mine(n)) => self.floats.quick.forget(n),
            None => return,
        }
        self.floats.quick.note = format!("{} is deleted.", one.name);
    }

    /// A key while a line is edited: Tab the other of its two, Enter on to the second and
    /// then done with it, Escape out of it.
    pub(super) fn quick_line_key(&mut self, k: &Typed) -> bool {
        if self.floats.typing_in() != Some(Win::Quick) {
            return false;
        }
        let Some(second) = self.floats.quick.edit.as_ref().map(|e| e.second) else { return false };
        match k {
            Typed::Tab => self.floats.quick.second(!second),
            Typed::Enter if !second => self.floats.quick.second(true),
            Typed::Enter => {
                self.quick_act(Do::Save);
                return true;
            }
            Typed::Escape => {
                self.quick_act(Do::Cancel);
                return true;
            }
            _ => return false,
        }
        self.floats.type_in(Some(Win::Quick));
        self.cues.push(Cue::Ui(11));
        true
    }

    /// What was dragged let go over the bars, off every window: a macro gem there, what
    /// was in its place on the pointer.
    pub(super) fn quick_dropped(&mut self, slot: Option<i64>) {
        let (Some(one), Some(slot)) = (self.floats.quick.carried.take(), slot) else { return };
        self.macro_gems.character(self.player.server_id, &self.dump.player.name);
        if !self.bars_take(None, slot) {
            return;
        }
        let dropped = crate::macrogems::Held { gem: one.gem(), from: None };
        self.macro_gems.held = Some(dropped.clone());
        self.macro_gems.keep_on = true;
        self.place_macro(slot);
        self.macro_gems.keep_on = false;
        // refused; else it waits for the spell there to come off, or is the gem it replaced
        if !self.spell_gem_waiting() {
            self.macro_gems.held.take_if(|h| *h == dropped);
        }
    }

    /// What is said of one of them under the pointer.
    pub(super) fn quick_tip(&self, d: Do) -> Option<Tip> {
        let Do::Use(n) = d else { return None };
        let one = self.floats.quick.acts.get(n)?;
        let line = |s: String, ink| vec![(s, ink)];
        let title = one.name.clone();
        if self.floats.quick.setup {
            let on = self.extras.wheel.has(&one.line);
            return Some(Tip { title, ink: GOLD, lines: line(if on { "On your wheel" } else { "Not on your wheel" }.into(), DIM), foot: if on { "Click to take it off" } else { "Click to put it on" }, ..Default::default() });
        }
        if one.text() {
            return Some(Tip { title, ink: GOLD, lines: line(self.quick_read(&one.line), WHITE), foot: "Click to say it, right-click to edit", ..Default::default() });
        }
        let order = petbar::ORDERS.iter().find(|o| one.line == wide(&format!("|{}", o.command)))?;
        Some(Tip { title, ink: GOLD, lines: line(order.about.into(), WHITE), foot: "Drag it to your bars to keep it there", ..Default::default() })
    }

    /// A line as others read it; with nobody targeted it says so.
    pub(super) fn quick_read(&self, line: &[u16]) -> String {
        let mut ctx = self.expand_context();
        if ctx.target_name.trim().is_empty() {
            ctx.target_name = "(your target)".into();
        }
        String::from_utf16_lossy(&vi::ui::expand(line, 256, false, &ctx))
    }
}

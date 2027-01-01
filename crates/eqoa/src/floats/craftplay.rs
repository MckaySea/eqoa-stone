//! `Play`'s half of the crafting window (`floats::craft`): what it asks the server and what
//! comes back, a request at a time as the game has them (`craft`), and what a click does.

use super::Play;
use crate::craft::CraftOut;
use crate::extras::database;
use crate::floats::craft::{self, Asked, Deed, Do, Known, Look, Run, Tone, ToolIs, Tried};
use crate::floats::{Answer, Ask, Tip, Win};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;
use net::stream::Reader;

/// Something asked that is never answered holds nothing up longer than this.
const WAIT: i64 = 8_000;
/// From one thing made to the next: the server's second, and a little.
const BETWEEN: i64 = 1_050;
/// Asked too soon, it is asked again after this.
const AGAIN: i64 = 400;
/// A refusal's reason is told in red within this.
const REASON: i64 = 1_500;
/// The start menu's messages: a trade's Recipe Book, Experiment.
const BOOK: u32 = 0xA701_0000;
const EXPERIMENT: u32 = 0xA702_0000;

impl Play {
    pub(super) fn craft_up(&self) -> bool {
        self.floats.is_open(Win::Craft)
    }

    fn craft_who(&mut self) {
        self.floats.craft.character(self.player.server_id, &self.dump.player.name);
    }

    /// The menu's Recipe Book or Experiment as the pop-up; false where the windows are full
    /// pages.
    pub(super) fn craft_popup(&mut self, msg: u32, id: i32) -> bool {
        if !self.floats_on() || !matches!(msg, BOOK | EXPERIMENT) {
            return false;
        }
        self.craft_who();
        if msg == BOOK {
            self.floats.craft.show(id);
        } else {
            self.floats.craft.show_experiment();
        }
        // (its close is to the world, not back to the start menu)
        self.from_menu = None;
        self.cues.push(Cue::Ui(13));
        self.floats.raise(Win::Craft);
        self.floats.keyed = Some(Win::Craft);
        true
    }

    /// A full page of the two (`mode`) taken in.
    pub(super) fn adopt_craft(&mut self, mode: i32) {
        self.craft_who();
        if mode == 37 {
            self.floats.craft.show_experiment();
        } else {
            self.floats.craft.show(self.recipe_wnd.skill);
        }
        self.craft.pending = 0;
    }

    /// Put away: what was being made is made no more.
    pub(super) fn craft_closed(&mut self) {
        if let Some(r) = self.floats.craft.run.take() {
            self.add_chat(format!("Crafting stopped. {}", r.over("").0), GOLD);
        }
    }

    // ---- each frame ---------------------------------------------------------

    /// The list as it is now, and the next thing asked.
    pub(super) fn step_craft(&mut self, vui: &vi::ui::Vui) {
        if !self.craft_up() {
            return;
        }
        self.craft_who();
        let now = self.session.now() as i64;
        let dead = self.is_dead();
        let pl = &self.dump.player;
        let c = &mut self.floats.craft;
        c.look(&Look {
            inv: &self.dump.inventory,
            bank: &self.dump.bank.items,
            slots: &self.craft.slots,
            class: pl.class,
            race: pl.race,
            level: pl.level,
            material: &|skill, n| crate::craftwnd::material(vui, skill, n),
        });
        c.list(&self.craft.slots);
        // no reason came: it makes nothing, and is not worth trying again
        if c.doubt.as_ref().is_some_and(|d| now - d.0 > REASON)
            && let Some((_, m)) = c.doubt.take()
        {
            c.barren.insert(m);
            c.keep();
        }
        if dead && c.run.is_some() {
            self.craft_over("You died.");
        }
        let c = &mut self.floats.craft;
        if self.craft.pending != 0 || c.asked.is_some() {
            if now - c.at <= WAIT {
                return;
            }
            self.craft.pending = 0;
            match c.asked.take() {
                Some(Asked::Make) => self.craft_over("The server didn't answer."),
                Some(Asked::Detail(id)) => {
                    c.none.insert(id);
                }
                Some(Asked::Book(s)) => {
                    c.books[s as usize].get_or_insert_default();
                    c.stale[s as usize] = false;
                }
                Some(_) => c.say("The server didn't answer.", Tone::Bad),
                None => {}
            }
        }
        let c = &mut self.floats.craft;
        if !c.deeds.is_empty() {
            let d = c.deeds.remove(0);
            return self.craft_deed(d, now);
        }
        if let Some(due) = c.run.as_ref().map(|r| r.due) {
            if now >= due {
                return self.craft_make(now);
            }
            // (nothing is to be waited for when its time comes)
            if due - now < AGAIN {
                return;
            }
        }
        let book = c.trade().into_iter().chain(c.trades.iter().copied()).find(|&s| c.books[s as usize].is_none() || c.stale[s as usize]);
        let worn = |s: i32| craft::worn_tool(&self.dump.inventory, s);
        let (m, asked) = match book {
            Some(s) => (self.craft.send6(s), Asked::Book(s)),
            None => match c.wants(&worn) {
                Some(id) => (self.craft.send7(id), Asked::Detail(id)),
                None => return,
            },
        };
        self.craft_ask(m, asked, now);
    }

    fn craft_ask(&mut self, m: Option<Vec<u8>>, asked: Asked, now: i64) {
        if let Some(m) = m {
            let c = &mut self.floats.craft;
            (c.asked, c.at) = (Some(asked), now);
            self.session.send(&m);
        }
    }

    /// The next of what is being made asked for, or the making of it over.
    fn craft_make(&mut self, now: i64) {
        let c = &self.floats.craft;
        let Some(r) = &c.run else { return };
        let begun = r.made + r.failed > 0;
        if let Some(no) = c.why_not(r.id, &self.craft.slots, &self.dump.inventory, self.dump.player.level) {
            let out = c.all.iter().any(|e| e.id == r.id && e.can == Some(0));
            return self.craft_over(if begun && out { "You ran out of materials." } else { &no });
        }
        let id = r.id;
        let m = self.craft.send2(id, 0);
        self.craft_ask(m, Asked::Make, now);
    }

    /// The making of something at its end, or stopped short of it: said.
    fn craft_over(&mut self, why: &str) {
        let c = &mut self.floats.craft;
        if let Some(r) = c.run.take() {
            let (s, t) = if r.made + r.failed == 0 && !why.is_empty() { (why.to_string(), Tone::Bad) } else { r.over(why) };
            c.say(s, t);
            self.cues.push(Cue::Ui(if t == Tone::Good { 13 } else { 9 }));
        }
    }

    fn craft_deed(&mut self, d: Deed, now: i64) {
        let c = &mut self.floats.craft;
        // (the part keeps one book, which the answer changes)
        if let Deed::Remove(id) | Deed::Move(id, _) = d {
            let Some(book) = c.books.iter().flatten().find(|b| b.iter().any(|r| r.id == id)) else { return };
            self.craft.recipes = book.clone();
        }
        let (m, asked) = match d {
            Deed::Remove(id) => (self.craft.send1(id), Asked::Remove),
            Deed::Move(from, to) => (self.craft.send3(from, to), Asked::Move),
            Deed::Mix => {
                let inv = &self.dump.inventory;
                let one = |p: &craft::Part| inv.items.iter().find(|i| i.item.id == p.id && craft::component(i)).map(|i| net::dump::NetItem { quantity: 1, ..i.clone() });
                self.craft.combine = c.parts.iter().filter_map(one).collect();
                if self.craft.combine.len() != c.parts.len() {
                    self.craft.combine.clear();
                    return c.say("You don't have all of it any more.", Tone::Bad);
                }
                c.last = c.parts.clone();
                (self.craft.send_combine(inv), Asked::Mix)
            }
            Deed::Scribe(id) => {
                if let Some(m) = self.craft.send5(id) {
                    self.session.send(&m);
                }
                return;
            }
        };
        self.craft_ask(m, asked, now);
    }

    // ---- what the server says -------------------------------------------------

    /// An answer (0x1102) as `craft` took it, `outs` what it made of it for the game's own
    /// pages: with the window up it is the window's, and what is left of `outs` is the
    /// chat's.
    pub(super) fn craft_answer(&mut self, data: &[u8], outs: Vec<CraftOut>) -> Vec<CraftOut> {
        let now = self.session.now() as i64;
        let (up, sub) = (self.craft_up(), data.first().copied().unwrap_or(0));
        let c = &mut self.floats.craft;
        // a recipe learned by a scroll or an experiment, or the book changed in its own page
        if sub == 1 || !up && matches!(sub, 2 | 8) {
            c.stale = [true; 6];
        }
        if !up {
            return outs;
        }
        let asked = if matches!(sub, 1 | 13 | 14) { None } else { c.asked.take() };
        if asked.is_some() {
            c.heard = now;
        }
        let said = outs.iter().find_map(|o| match o {
            CraftOut::RecipeMessage(t, _) | CraftOut::Notify(t, _) | CraftOut::Ask(t, ..) => Some(String::from_utf16_lossy(t).trim_matches(['\0', ' ']).replace("  ", " ")),
            _ => None,
        });
        match (sub, asked) {
            (15, Some(Asked::Book(s))) => {
                (c.books[s as usize], c.stale[s as usize]) = (Some(self.craft.recipes.clone()), false);
                c.touch();
            }
            (16, Some(Asked::Detail(id))) => {
                let skill = c.all.iter().find(|e| e.id == id).map_or(0, |e| e.skill);
                c.known.insert(id, Known { detail: self.craft.detail.clone(), tool: craft::worn_tool(&self.dump.inventory, skill) });
                c.touch();
            }
            (2, _) => {
                let id = Reader::new(data.get(1..).unwrap_or_default()).u32() as i32;
                c.books.iter_mut().flatten().for_each(|b| b.retain(|r| r.id != id));
                c.known.remove(&id);
                if c.liked.remove(&id) {
                    c.keep();
                }
                c.touch();
                c.say("It's out of your recipe book.", Tone::Plain);
            }
            (8, _) => {
                if let Some(s) = self.craft.recipes.first().map(|r| r.skill as usize).filter(|s| *s < 6) {
                    c.books[s] = Some(self.craft.recipes.clone());
                    c.touch();
                }
            }
            (5, Some(Asked::Make)) => {
                if let Some(r) = c.run.as_mut() {
                    r.due = now + AGAIN;
                }
            }
            (9 | 10 | 11, _) => self.craft_made(sub, data, said.unwrap_or_default(), now),
            (12, _) => self.craft_mixed(data, said.unwrap_or_default(), &outs, now),
            // refused, and why comes after it
            (3 | 7, Some(Asked::Make)) => {
                self.craft_over("The server didn't let you make it.");
                self.floats.craft.listen = Some(now);
            }
            (3 | 7, Some(Asked::Detail(id))) => {
                c.none.insert(id);
            }
            (3 | 7, Some(Asked::Book(s))) => {
                c.books[s as usize].get_or_insert_default();
                c.stale[s as usize] = false;
            }
            (3 | 7, Some(_)) => c.say("The server didn't change your recipe book.", Tone::Bad),
            _ => {}
        }
        outs.into_iter().filter(|o| matches!(o, CraftOut::ShowWord(_))).collect()
    }

    /// One more made, or failed, or the tool broken over it.
    fn craft_made(&mut self, sub: u8, data: &[u8], said: String, now: i64) {
        let c = &mut self.floats.craft;
        let ok = sub == 9;
        let tone = if ok { Tone::Good } else { Tone::Bad };
        let Some(r) = c.run.as_mut() else { return c.say(said, tone) };
        if ok {
            // {token, ok, slot, level, rank, x0C, the experience, a reagent broken, icon}
            let mut d = Reader::new(data.get(1..).unwrap_or_default());
            let v: [u32; 7] = std::array::from_fn(|_| d.u32());
            r.made += 1;
            r.xp += i64::from(v[6]);
        } else {
            r.failed += 1;
        }
        r.due = now + BETWEEN;
        let (alone, done) = (r.of == 1, r.made >= r.of);
        if sub == 11 {
            return self.craft_over("Your tool broke.");
        }
        if done && !alone {
            return self.craft_over("");
        }
        // one alone is over however it went
        if alone {
            c.run = None;
        }
        c.say(said, tone);
        self.cues.push(Cue::Ui(if !ok { 9 } else if alone { 13 } else { 11 }));
    }

    /// What came of the experiment.
    fn craft_mixed(&mut self, data: &[u8], said: String, outs: &[CraftOut], now: i64) {
        let c = &mut self.floats.craft;
        let what: Vec<String> = c.last.iter().map(|p| p.name.clone()).collect();
        let mut d = Reader::new(data.get(1..).unwrap_or_default());
        let op = d.u8();
        let _token = d.u32();
        let (came, tone) = match op {
            6 | 7 => {
                for _ in 0..8 {
                    d.u32();
                }
                for _ in 0..d.u32().min(64) {
                    (d.u32(), d.u32());
                }
                (net::dump::read_net_item(&mut d).item.name.trim_matches(['\0', ' ']).to_string(), Tone::Good)
            }
            2 => ("Nothing".to_string(), Tone::Plain),
            3 => ("Your level is too low for it".to_string(), Tone::Bad),
            5 => ("Your tool broke".to_string(), Tone::Bad),
            _ => ("It failed".to_string(), Tone::Bad),
        };
        if op == 2 {
            // for want of a tool or the like too: then the chat says so
            (c.doubt, c.listen) = (Some((now, craft::mixture(&what))), Some(now));
        } else if op != 3 {
            c.parts.clear();
        }
        c.tried.insert(0, Tried { what, came, tone });
        c.tried.truncate(20);
        c.say(said.clone(), tone);
        self.cues.push(Cue::Ui(if tone == Tone::Good { 13 } else { 9 }));
        if let Some(id) = outs.iter().find_map(|o| if let CraftOut::Ask(_, _, id, _) = o { Some(*id) } else { None }) {
            self.floats.ask = Some(Ask { words: said, answers: vec![("Add It".into(), Answer::Scribe(id)), ("No Thanks".into(), Answer::Keep)] });
        }
    }

    /// A line of the chat: how far a trade is into its rank, or why something was refused.
    pub(super) fn craft_said(&mut self, line: &str, color: [f32; 4]) {
        if let Some((s, at, xp)) = craft::progress(line) {
            self.floats.craft.progress[s] = Some((at, xp));
            return;
        }
        let red = color[0] > 0.9 && color[1] < 0.4 && color[2] < 0.4;
        let now = self.session.now() as i64;
        let c = &mut self.floats.craft;
        if red && c.listen.is_some_and(|t| now - t <= REASON) {
            c.listen = None;
            c.say(line, Tone::Bad);
            if c.doubt.take().is_some()
                && let Some(t) = c.tried.first_mut()
            {
                (t.came, t.tone) = (line.to_string(), Tone::Bad);
            }
        }
    }

    // ---- what a click does ------------------------------------------------------

    pub(super) fn craft_act(&mut self, d: Do) {
        let shift = self.shift;
        let mut cue = 11;
        let c = &mut self.floats.craft;
        match d {
            Do::One(id) => c.choose(id),
            Do::Star(id) => c.star(id),
            Do::Open(k) => c.open = (c.open != Some(k)).then_some(k),
            Do::Choose(k, id) => c.pick(k, id),
            Do::Only(i) => (c.only[i], c.top) = (!c.only[i], 0),
            Do::Reset => c.reset(),
            Do::Trade(_) => return,
            Do::Made => {
                let Some(name) = c.one().map(|e| e.name.clone()) else { return };
                return self.find_item(&name);
            }
            Do::Need(i) => {
                let Some(name) = c.one().and_then(|e| c.known.get(&e.id)).and_then(|k| craft::needs(&k.detail).get(i).map(|n| n.0.clone())) else { return };
                return self.find_item(&name);
            }
            Do::Tool => {
                let Some(e) = c.one() else { return };
                let is = craft::tool(&self.dump.inventory, e.skill, self.dump.player.level, c.known.get(&e.id));
                if let ToolIs::Carried(id) = is
                    && let Some(i) = self.item_by_id(id)
                {
                    self.floats.craft.note = Default::default();
                    self.use_carried(i);
                }
                return;
            }
            Do::Step(d) => {
                let most = c.most_now().max(1);
                c.count = (c.count + d * if shift { 5 } else { 1 }).clamp(1, most);
            }
            Do::Count => {
                self.floats.type_in(None);
                self.floats.craft.num = crate::extras::field::Field { active: true, ..Default::default() };
            }
            Do::Make => return self.craft_start(self.floats.craft.count),
            Do::MakeAll => return self.craft_start(self.floats.craft.most_now()),
            Do::Stop => return self.craft_over("You stopped."),
            Do::Remove => {
                let Some(e) = c.one() else { return };
                let words = format!("Take {} out of your recipe book? You would have to learn it again.", e.name);
                self.floats.ask = Some(Ask { words, answers: vec![("Take It Out".into(), Answer::Forget(e.id)), ("Keep It".into(), Answer::Keep)] });
                cue = 15;
            }
            Do::Put(id) => {
                let Some(i) = self.item_by_id(id) else { return };
                return self.craft_put(i);
            }
            Do::Out(i) => {
                if i < c.parts.len() {
                    c.parts.remove(i);
                    c.note = Default::default();
                }
            }
            Do::Empty => {
                c.parts.clear();
                c.note = Default::default();
            }
            Do::Again => {
                c.note = Default::default();
                c.again(&self.dump.inventory);
            }
            Do::Mix => {
                if c.asked != Some(Asked::Mix) && !c.deeds.contains(&Deed::Mix) && !c.parts.is_empty() {
                    c.note = Default::default();
                    c.deeds.push(Deed::Mix);
                }
                cue = 13;
            }
        }
        self.cues.push(Cue::Ui(cue));
    }

    /// `n` of the recipe chosen to be made.
    fn craft_start(&mut self, n: i32) {
        let now = self.session.now() as i64;
        let c = &mut self.floats.craft;
        c.num.active = false;
        let Some(e) = c.one().filter(|_| c.run.is_none() && n > 0) else { return };
        let (id, name) = (e.id, e.name.clone());
        c.note = Default::default();
        c.run = Some(Run { id, name, of: n, due: now, ..Default::default() });
        self.cues.push(Cue::Ui(13));
    }

    /// The pack's item `i` put in the experiment.
    pub(super) fn craft_put(&mut self, i: usize) {
        let Some(it) = self.dump.inventory.items.get(i) else { return };
        let icon = crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS);
        if !self.floats.craft.experiment() {
            self.floats.craft.show_experiment();
        }
        let did = self.floats.craft.put(it, icon);
        self.cues.push(Cue::Ui(if did { 11 } else { 9 }));
    }

    /// A recipe let go over another: put in its place.
    pub(super) fn craft_moved(&mut self, from: i32, to: i32) {
        let c = &mut self.floats.craft;
        if from != to && c.may_order() {
            c.deeds.push(Deed::Move(from, to));
            self.cues.push(Cue::Ui(11));
        }
    }

    /// Escape: the list that is down, then what is being made.
    pub(super) fn craft_back(&mut self) -> bool {
        if self.floats.craft.open.take().is_some() {
            return true;
        }
        let on = self.floats.craft.run.is_some();
        self.craft_over("You stopped.");
        on
    }

    /// Enter on the recipe chosen.
    pub(super) fn craft_enter(&mut self) -> bool {
        let c = &self.floats.craft;
        if c.experiment() {
            self.craft_act(Do::Mix);
            return true;
        }
        let Some(id) = c.chosen.filter(|_| c.run.is_none()) else { return false };
        if c.why_not(id, &self.craft.slots, &self.dump.inventory, self.dump.player.level).is_some() {
            self.cues.push(Cue::Ui(9));
        } else {
            self.craft_act(Do::Make);
        }
        true
    }

    // ---- what is said of what is pointed at ---------------------------------------

    pub(super) fn craft_tip(&self, vui: &vi::ui::Vui, d: Do) -> Option<Tip> {
        let c = &self.floats.craft;
        let line = |s: &str| (s.to_string(), WHITE);
        let plain = |title: &str, said: &str| Some(Tip { title: title.to_string(), ink: GOLD, lines: vec![line(said)], ..Default::default() });
        let named = |name: &str, first: Vec<(String, [f32; 4])>, foot: &'static str| {
            let it = database::record(name);
            let lines = first.into_iter().chain(it.as_ref().map(|i| self.lines_of(vui, i)).unwrap_or_default()).collect();
            Some(Tip { icon: database::picture(name), title: name.to_string(), ink: GOLD, lines, foot: if database::get().item(name).is_some() { foot } else { "" } })
        };
        match d {
            Do::Made => named(&c.one()?.name, Vec::new(), "Click to look it up in Find"),
            Do::Need(i) => {
                let (name, n) = craft::needs(&c.known.get(&c.one()?.id)?.detail).get(i)?.clone();
                let have = c.have.get(&craft::low(&name)).copied().unwrap_or(0);
                let mut first = vec![(format!("You carry {have}, and it takes {n}."), if have >= n { crate::skin::paint::FRIEND } else { super::findplay::TAKES })];
                if let Some(b) = c.stored.get(&craft::low(&name)) {
                    first.push((format!("{b} more in your bank. You have to carry it to use it."), DIM));
                }
                first.push((String::new(), WHITE));
                named(&name, first, "Click to see where to get it")
            }
            Do::Tool => {
                let e = c.one()?;
                let inv = &self.dump.inventory;
                let trade = craft::trade_name(e.skill);
                let item = |id: u32, said: Option<&str>, foot: &'static str| {
                    let it = inv.items.iter().find(|i| i.inv_index == id)?;
                    let lines = said.map(|s| (s.to_string(), super::findplay::TAKES)).into_iter().chain(self.lines_told(vui, it, true, false)).collect();
                    Some(Tip { icon: crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS), title: it.item.name.clone(), ink: GOLD, lines, foot })
                };
                let worn = craft::worn_tool(inv, e.skill);
                match craft::tool(inv, e.skill, self.dump.player.level, c.known.get(&e.id)) {
                    ToolIs::Fine(_) => item(worn, None, "It wears down a little each time"),
                    ToolIs::Weak => item(worn, Some("Not good enough for this recipe."), ""),
                    ToolIs::Broken => item(worn, Some("Broken: repair it or get another."), ""),
                    ToolIs::Carried(id) => item(id, None, "Click to equip it"),
                    ToolIs::None => plain(&format!("{trade} tool"), "You have to wear one to make this. Merchants who sell the trade's materials sell them."),
                }
            }
            Do::Trade(t) => {
                let s = self.craft.slots[t.clamp(0, 5) as usize].0;
                let mut lines = vec![line(&format!("Level {}, rank {}", s[1], s[2]))];
                if let Some((_, [have, of])) = c.progress[t as usize].filter(|g| g.0 == [s[1], s[2]]) {
                    lines.push((format!("{have} of {of} XP to the next rank"), DIM));
                }
                lines.push((String::new(), WHITE));
                lines.push(("Ten ranks make a level. Recipes of your own level teach you the most.".into(), DIM));
                Some(Tip { title: craft::trade_name(t).to_string(), ink: GOLD, lines, ..Default::default() })
            }
            Do::Star(id) => plain("Favorite", if c.liked.contains(&id) { "Click to take it off your favorites." } else { "Click to keep it with your favorites." }),
            Do::Only(i) => {
                let (title, said) = [
                    ("Can make", "Only what you carry everything for right now."),
                    ("Gives XP", "Only recipes that still teach you something."),
                    ("I can use", "Only what your own class, race and level can use."),
                    ("Favorites", "Only the ones you gave a star."),
                ][i];
                plain(title, said)
            }
            Do::Put(id) => {
                let it = self.dump.inventory.items.iter().find(|i| i.inv_index == id)?;
                Some(Tip { icon: crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS), title: it.item.name.clone(), ink: GOLD, lines: self.lines_told(vui, it, true, false), foot: "Click to put one in" })
            }
            Do::Out(i) => Some(Tip { foot: "Click to take it out", ..named(&c.parts.get(i)?.name, Vec::new(), "")? }),
            Do::MakeAll => plain("Make All", "Goes on, one a second, until you run out of something. Stop ends it, and so does closing the window."),
            _ => None,
        }
    }
}

//! `Play`'s half of Find (`floats::find`) and of what a creature drops (`floats::drops`).

use super::Play;
use crate::extras::database;
use crate::extras::marks::{self, Mark};
use crate::floats::drops::{self, Line};
use crate::floats::find::{self, Go, Me};
use crate::floats::sift;
use crate::floats::{Tip, Win};
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::sound::Cue;
use net::dump::NetItem;
use net::mobdetails::Status;

/// Asked too soon, it is asked again after this long, and no oftener than so many times.
const AGAIN: i64 = 1_600;
const TIMES: u32 = 4;
/// What an item gives, in a tooltip.
pub const GIVES: [f32; 4] = [0.66, 0.92, 0.62, 1.0];
/// And what it takes.
pub const TAKES: [f32; 4] = [0.96, 0.46, 0.40, 1.0];
/// What the client has been shown is looked over this often.
const LOOK: i64 = 800;

impl Play {
    // ---- Find ---------------------------------------------------------------

    /// Ctrl+F in play: the window up with its line to type in, or away.
    pub(super) fn open_find(&mut self) -> bool {
        if self.floats.is_open(Win::Find) {
            let front = self.floats.open.last() == Some(&Win::Find);
            if front && self.floats.find.field.active {
                self.close_float(Win::Find);
                self.cues.push(Cue::Ui(8));
                return true;
            }
        } else {
            self.floats.find.begin();
        }
        self.floats.raise(Win::Find);
        self.floats.type_in(Some(Win::Find));
        self.floats.keyed = Some(Win::Find);
        self.cues.push(Cue::Ui(13));
        true
    }

    /// Who is looking, for the search.
    pub(super) fn me(&self) -> Me {
        let pl = &self.dump.player;
        Me { at: (self.player.world as i32, [self.floats.here[0], self.floats.here[2]]), level: pl.level, class: pl.class, race: pl.race }
    }

    /// Find up at the thing called `name`.
    pub(super) fn find_item(&mut self, name: &str) {
        let Some(i) = database::get().item(name) else {
            return self.cues.push(Cue::Ui(9));
        };
        if !self.floats.is_open(Win::Find) {
            self.floats.find.begin();
        }
        let f = &mut self.floats.find;
        f.field.active = false;
        f.field.text = database::get().items[i].name.chars().take(24).collect();
        f.tab = 0;
        self.floats.raise(Win::Find);
        let me = self.me();
        self.floats.find.look(&me);
        self.floats.find.see(find::To::Item(i), false);
        self.cues.push(Cue::Ui(13));
    }

    pub(super) fn find_act(&mut self, d: find::Do) {
        match d {
            find::Do::Pick(n) => {
                if let Some(to) = self.floats.find.hits.get(n).map(|&i| find::index().all[i].to) {
                    self.floats.find.see(to, false);
                    self.cues.push(Cue::Ui(11));
                }
            }
            find::Do::Back => {
                self.floats.find.back();
                self.cues.push(Cue::Ui(11));
            }
            find::Do::Line(n) => match self.floats.find.page.as_ref().and_then(|p| p.3.lines.get(n)).and_then(|l| l.go.clone()) {
                Some(Go::See(to)) => {
                    self.floats.find.see(to, true);
                    self.cues.push(Cue::Ui(11));
                }
                Some(Go::Way(at, name)) => self.waypoint_at(at, &name),
                None => {}
            },
            find::Do::Waypoint => {
                if let Some((at, name)) = self.floats.find.page.as_ref().and_then(|p| Some((p.3.at?, p.3.title.clone()))) {
                    self.waypoint_at(at, &name);
                }
            }
        }
    }

    /// Over one of Find's: an item's numbers.
    pub(super) fn find_tip(&self, vui: &vi::ui::Vui, d: find::Do) -> Option<Tip> {
        let f = &self.floats.find;
        let to = match d {
            find::Do::Pick(n) => find::index().all[*f.hits.get(n)?].to,
            find::Do::Line(n) => match f.page.as_ref()?.3.lines.get(n)?.go.as_ref()? {
                Go::See(to) => *to,
                Go::Way(..) => return None,
            },
            _ => return None,
        };
        let find::To::Item(i) = to else { return None };
        // (what is beside the list has them already)
        if f.chosen == Some(to) {
            return None;
        }
        let t = &database::get().items[i];
        let it = if database::get().item(t.name) == Some(i) { database::record(t.name)? } else { t.net() };
        Some(Tip { icon: crate::inventory::item_icon(&it, net::session::EXPANSION_FLAGS), title: t.name.into(), ink: GOLD, lines: self.lines_of(vui, &it), foot: "Click for where it comes from" })
    }

    fn waypoint_at(&mut self, at: find::At, name: &str) {
        if !crate::settings::map() {
            self.cues.push(Cue::Ui(9));
            return self.add_chat("A waypoint needs the map: turn Map on in Settings.".into(), [1.0, 0.25, 0.25, 1.0]);
        }
        self.waypoint(at.0, at.1, name);
    }

    /// A key while something is typed in Find: the arrows go down the list, Tab the kinds
    /// of thing, Enter puts the waypoint.
    pub(super) fn find_key_typed(&mut self, name: &str) -> bool {
        match name {
            "up" | "down" => self.floats.find.step(if name == "up" { -1 } else { 1 }),
            "tab" => {
                let to = (self.floats.find.tab + 1) % find::TABS.len();
                self.floats.find.go(to);
            }
            "enter" if self.floats.find.page.as_ref().is_some_and(|p| Some(p.0) == self.floats.find.chosen && p.3.at.is_some()) => {
                self.floats.type_in(None);
                self.find_act(find::Do::Waypoint);
                return true;
            }
            "enter" => {
                self.floats.type_in(None);
            }
            _ => return false,
        }
        self.cues.push(Cue::Ui(11));
        true
    }

    // ---- what a creature drops ----------------------------------------------

    /// A creature asked about by a right click: its window up, waiting.
    pub(super) fn open_drops(&mut self, id: u32) {
        self.floats.drops.begin(id);
        self.floats.drops.again = (0, self.session.now() as i64);
        self.floats.raise(Win::Drops);
    }

    /// Before each frame: one asked about too soon asked again, one put away elsewhere
    /// put away here; and what the server has shown of items kept.
    pub(super) fn step_drops(&mut self) {
        let now = self.session.now() as i64;
        if self.floats.is_open(Win::Drops) {
            let Some(w) = self.mobwnd.wnd.as_ref() else {
                self.floats.close(Win::Drops);
                return;
            };
            let id = w.id;
            let (times, at) = self.floats.drops.again;
            if self.mobwnd.said().and_then(|s| s.1).is_some_and(|a| a.status == Status::TooSoon) && times < TIMES && now - at >= AGAIN {
                self.floats.drops.again = (times + 1, now);
                self.session.ask_mob_details(id);
            }
        }
        if (now - self.floats.looked).abs() >= LOOK {
            self.floats.looked = now;
            let d = &self.dump;
            let lists = [Some(&d.inventory), Some(&d.bank.items), self.npcw.corpse.as_ref(), Some(&self.npcw.shop.wares)];
            lists.into_iter().flatten().flat_map(|l| &l.items).for_each(|i| database::note(&i.item));
            self.bank.auction.results.iter().for_each(|l| database::note(&l.item));
            database::keep(now);
        }
    }

    /// What the land about the player drops: its nearest camp's table.
    pub(super) fn region_here(&self) -> &'static str {
        let me = self.me();
        crate::map::markers_data::CAMPS.iter().filter(|c| c.world == me.at.0 && !c.table.is_empty()).map(|c| ((c.at[0] - me.at.1[0]).hypot(c.at[1] - me.at.1[1]), c.table)).min_by(|a, b| a.0.total_cmp(&b.0)).map_or("", |c| c.1)
    }

    pub(super) fn drops_act(&mut self, d: drops::Do) {
        match d {
            drops::Do::Mine => {
                self.floats.drops.mine = !self.floats.drops.mine;
                self.cues.push(Cue::Ui(11));
            }
            drops::Do::Sift(d) => self.sift_act(d),
            drops::Do::Line(n) => match self.floats.drops.lines.get(n).cloned() {
                Some(Line::Many { key, .. }) => {
                    self.floats.drops.toggle(&key);
                    self.cues.push(Cue::Ui(11));
                }
                Some(Line::Thing { name, .. }) => self.find_item(&name),
                _ => {}
            },
        }
    }

    /// What the drops are narrowed by, changed.
    fn sift_act(&mut self, d: sift::Do) {
        // (a level's steps are five at a time with Shift)
        let by = if self.shift { 5 } else { 1 };
        let from = self.mobwnd.said().and_then(|s| s.1).and_then(|a| a.details.as_ref()).map_or(1, |d| i64::from(d.level));
        let s = &mut self.floats.drops.sift;
        match d {
            sift::Do::Open(w) => s.toggle(w),
            sift::Do::Choose(w, id) => s.choose(w, id),
            sift::Do::Level(w) => s.type_level(w),
            sift::Do::Step(w, d) => s.level(w, d * by, from),
            sift::Do::Reset => {
                s.reset();
                self.floats.drops.mine = false;
            }
        }
        self.cues.push(Cue::Ui(11));
    }

    /// The wheel over a level: a step each notch.
    pub(super) fn sift_wheel(&mut self, w: usize, by: i32) {
        self.sift_act(sift::Do::Step(w, by));
    }

    /// The right button on a level or a list's box: no limit, any.
    pub(super) fn sift_clear(&mut self, d: sift::Do) {
        let s = &mut self.floats.drops.sift;
        match d {
            sift::Do::Level(w) | sift::Do::Step(w, _) => {
                s.settle();
                s.set(w, None);
            }
            sift::Do::Open(w) if w != sift::Pick::Sort => s.choose(w, sift::ANY),
            _ => return,
        }
        self.cues.push(Cue::Ui(11));
    }

    pub(super) fn drops_tip(&self, vui: &vi::ui::Vui, d: drops::Do) -> Option<Tip> {
        let drops::Do::Line(n) = d else { return None };
        match self.floats.drops.lines.get(n)? {
            Line::Many { word, place, of, chance, several, open, .. } => {
                let mut lines = vec![(format!("{} a kill, about {}", drops::percent(*chance), drops::one_in(*chance)), GOLD)];
                match of {
                    Some(n) if *several => lines.push((format!("There are {n}, and more than one can drop at once"), WHITE)),
                    Some(n) if *n > 1 => lines.push((format!("One of these {n} when it does"), WHITE)),
                    _ => {}
                }
                if !place.is_empty() {
                    lines.push((format!("What the {place} region drops at its level"), DIM));
                }
                lines.push((format!("By the server's loot tables of {}", crate::extras::loot::date()), DIM));
                Some(Tip { icon: database::CHEST, title: word.clone(), ink: GOLD, lines, foot: if *open { "Click to close the list" } else { "Click to see all of them" } })
            }
            Line::Thing { name, chance, from, of, .. } => {
                let mut lines = vec![(if *chance >= 0.99995 { "Every kill".to_string() } else { format!("{} a kill, about {}", drops::percent(*chance), drops::one_in(*chance)) }, GOLD)];
                if let Some(o) = of {
                    lines.push((if o.n == 1 { o.word.clone() } else { format!("{}: {} a kill for {} of {}", o.word, drops::percent(o.chance), if o.several { "any" } else { "one" }, o.n) }, DIM));
                }
                if *from == "Carried" {
                    lines.push(("It carries this itself".into(), DIM));
                }
                Some(self.thing_tip(vui, name, lines))
            }
            _ => None,
        }
    }

    /// A thing by its name, with all that is known of it.
    fn thing_tip(&self, vui: &vi::ui::Vui, name: &str, mut lines: Vec<(String, [f32; 4])>) -> Tip {
        let it = database::record(name);
        lines.push((String::new(), WHITE));
        match &it {
            Some(it) => lines.extend(self.lines_of(vui, it)),
            None => lines.push(("Nothing more is known of it yet.".into(), DIM)),
        }
        let foot = if database::get().item(name).is_some() { "Click to see where else it drops" } else { "" };
        Tip { icon: database::picture(name), title: it.map_or_else(|| name.to_string(), |i| i.item.name), ink: GOLD, lines, foot }
    }

    /// An item's own lines: what it is marked, its numbers, its text, and it beside what
    /// is worn in its place.
    pub(super) fn lines_of(&self, vui: &vi::ui::Vui, it: &NetItem) -> Vec<(String, [f32; 4])> {
        self.lines_told(vui, it, false, false)
    }

    /// The same for one of the player's own (`mine`: how many there are is not said) or a
    /// merchant's (`ware`: it is not worn yet). Two of what it gives are on a line, a tab
    /// between them.
    pub(super) fn lines_told(&self, vui: &vi::ui::Vui, it: &NetItem, mine: bool, ware: bool) -> Vec<(String, [f32; 4])> {
        let pl = &self.dump.player;
        let empty = Vec::new();
        let info = crate::infotext::Info {
            words: &vui.words,
            inv: &self.dump.inventory,
            hp: [self.stats.stat[7], self.stats.stat[8], self.stats.stat[9], self.stats.stat[10]],
            base: &self.stats.base,
            cur: Some(&self.stats.stat),
            class: pl.class,
            level: pl.level,
            attack_words: self.start.as_ref().map_or(&empty, |s| &s.attack_words),
        };
        let mut lines = Vec::new();
        match marks::of(&it.item.name) {
            Some(Mark::Junk) => lines.push(("Junk".to_string(), [0.93, 0.50, 0.26, 1.0])),
            Some(Mark::Locked) => lines.push(("Locked".to_string(), [0.55, 0.80, 1.0, 1.0])),
            None => {}
        }
        // (a merchant's ware has its own price, and one that is open says what it pays)
        let worth = Some(it).filter(|_| crate::floats::worth::on() && !ware && !(mine && it.equip_slot == -1 && self.taker() == Some(Win::Merchant))).and_then(crate::floats::worth::line);
        let house = self.price_lines(it);
        if let Some(w) = worth {
            lines.push(w);
            if house.is_empty() {
                lines.push((String::new(), WHITE));
            }
        }
        lines.extend(house);
        // the game's own lines: how it strikes and where it is worn, then what it gives, then
        // how worn it is and who may use it
        let body = if ware { info.merchant_item(it) } else { info.bank_item(it) };
        let mut own: Vec<String> = body.split('\n').map(str::trim).enumerate().filter(|(n, l)| !(l.is_empty() || (*n == 0 && *l == it.item.name))).map(|l| l.1.to_string()).collect();
        let word = |id: i32| vui.words.get(id, vui.language).trim().to_string();
        let first = own.iter().take_while(|l| [493, 497, 490, 504].iter().any(|&w| { let w = word(w); !w.is_empty() && l.starts_with(&w) })).count();
        let rest = own.split_off(first);
        lines.extend(own.into_iter().map(|l| (l, WHITE)));
        // (gear sent with none: the guide's, said to be)
        let guide = it.item.stats.is_empty() && it.item.wear_slot > 0;
        let known = if guide { database::get().item(&it.item.name).map(|i| database::get().items[i].net().item.stats).unwrap_or_default() } else { it.item.stats.clone() };
        let gives: Vec<String> = known.iter().filter(|s| s.value != 0).map(|s| format!("{}: {}", crate::infotext::stat_word(s.id).map_or_else(|| s.id.to_string(), word), s.value)).collect();
        if !gives.is_empty() {
            lines.push((String::new(), WHITE));
            lines.extend(gives.chunks(2).map(|c| (c.join("\t"), GIVES)));
            if guide {
                lines.push(("By the item guide".into(), DIM));
            }
            lines.push((String::new(), WHITE));
        }
        lines.extend(rest.into_iter().map(|l| (l, WHITE)));
        if !it.item.desc.is_empty() {
            lines.push((String::new(), WHITE));
            lines.push((it.item.desc.clone(), DIM));
        }
        let have: i64 = self.dump.inventory.items.iter().chain(&self.dump.bank.items.items).filter(|i| i.item.name.eq_ignore_ascii_case(&it.item.name)).map(|i| i.quantity.max(1)).sum();
        if have > 0 && !mine {
            lines.push((format!("You have {have}"), [0.55, 0.80, 1.0, 1.0]));
        }
        let compare = crate::compare::in_words(&self.dump.inventory, it, pl.class, pl.race, pl.level, &vui.words);
        if !compare.is_empty() {
            lines.push((String::new(), WHITE));
            lines.extend(compare);
        }
        lines
    }
}

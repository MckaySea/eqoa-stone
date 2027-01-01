//! `Play`'s half of the pop-up windows: what opens them, what a press, a drag, a
//! wheel and a key do on them, and what they are drawn from.

use super::Play;
use crate::extras::canvas::Canvas;
use crate::extras::marks::{self, Mark};
use crate::floats::{Act, Answer, Ask, Carry, Do, Hold, Menu, Picker, Shown, Tip, Win, bags, doll, pane::Pane, portrait::Wearing};
use crate::floats::auction as house;
use crate::floats::roster::{Cell, Deed, Line};
use crate::itemmenu::ItemOut;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::sound::Cue;
use crate::ui::UiRaster;
use render::ui::frame_from_window;

const RED: [f32; 4] = [1.0, 0.25, 0.25, 1.0];
/// A press that went farther than this (frame points) is a drag.
const SLOP: f32 = 2.6;
const DOUBLE_MS: u128 = 420;

impl Play {
    // ---- what is up ---------------------------------------------------------

    /// A window asked for opens as a pop-up: the PC interface's, with the option
    /// on, played with a mouse and keys (a pad has the full pages).
    pub(super) fn floats_on(&self) -> bool {
        crate::settings::pc_mode() && crate::settings::client().popups && self.keyboard && !self.touched
    }

    /// The pop-ups are on the screen: not over the map, a page that covers the
    /// world or the menus, nor while the player lies dead.
    fn floats_shown(&self) -> bool {
        (!self.floats.open.is_empty() || self.floats.asking())
            && crate::settings::pc_mode()
            && !self.map.open
            && !self.search.open
            && !crate::hideui::hidden()
            && !self.loading.up()
            && !self.is_dead()
            && !self.cutscene.active()
            && !matches!(self.mode, 5 | 10 | 11 | 13 | 34)
    }

    /// They are the mouse's: nothing of the game's own over them.
    pub(super) fn floats_live(&self) -> bool {
        self.floats_shown() && self.pc_window().is_none() && !self.hud_moving()
    }

    /// One of them is under window pixels `at`.
    pub fn floats_cover(&self, at: [f32; 2], size: (u32, u32)) -> bool {
        self.wheel_up() || (self.floats_live() && self.floats.covers(frame_from_window(size, at)))
    }

    /// `w` up, or in front, or away when it is there already. True when it did
    /// something.
    pub(super) fn toggle_float(&mut self, w: Win) -> bool {
        if self.floats.is_open(w) {
            self.close_float(w);
            self.cues.push(Cue::Ui(8));
        } else {
            self.floats.raise(w);
            self.cues.push(Cue::Ui(13));
        }
        true
    }

    /// `w` put away, and what the game keeps of its own window let go as its
    /// Escape lets go of it.
    pub(super) fn close_float(&mut self, w: Win) {
        if !self.floats.is_open(w) || (w == Win::Options && !self.leave_settings()) {
            return;
        }
        self.floats.close(w);
        match w {
            Win::Who => {
                self.who.close();
                self.search_mode = false;
            }
            Win::Group => self.live.part.found.clear(),
            Win::Factions => self.factions.reset(),
            Win::Mastery => self.cm.close(),
            Win::Auction => {
                self.bank.auction.clear_results();
                self.bank.auction.clear_saved();
            }
            Win::Character => self.floats.portrait.rest(),
            Win::Chess => self.chess_closed(),
            Win::Craft => self.craft_closed(),
            Win::Bags => self.floats.bags_for = None,
            Win::Merchant => {
                self.extras.sale.stop();
                self.merchant_close();
                self.bags_after(w);
            }
            Win::Bank => self.bags_after(w),
            Win::Loot => self.leave_loot(),
            Win::Drops => {
                self.mobwnd.close();
            }
            Win::Map => {
                self.floats.chart.quests = false;
                self.map.close_window();
            }
            Win::Trade => {
                if self.npcw.trade_state.with != u32::MAX {
                    self.trade_cancel();
                }
                self.bags_after(w);
            }
            _ => {}
        }
    }

    /// The windows' shortcuts (`open_window`) as pop-ups: which one, and whether
    /// it was done here. The game's own are opened as ever and taken in as they
    /// come up (`adopt_window`).
    pub(super) fn float_shortcut(&mut self, letter: char) -> Option<bool> {
        let w = Win::of_letter(letter)?;
        if !self.floats_on() {
            return None;
        }
        // the game's own are opened by it, who is about asked of the server
        if matches!(w, Win::Who | Win::Group | Win::Mastery | Win::Factions) && !self.floats.is_open(w) {
            return None;
        }
        if self.mode == 13 {
            self.close_shortcut_window();
        }
        if w == Win::Auction && !self.floats.is_open(w) {
            self.open_house(crate::floats::auction::BROWSE);
            return Some(true);
        }
        // one there but covered comes to the front first
        if self.floats.is_open(w) && self.floats.open.last() != Some(&w) && self.float_covered(w) {
            self.floats.raise(w);
            self.cues.push(Cue::Ui(13));
            return Some(true);
        }
        Some(self.toggle_float(w))
    }

    pub(super) fn float_covered(&self, w: Win) -> bool {
        let Some(k) = self.floats.shown.iter().position(|s| s.win == w) else { return false };
        let a = self.floats.shown[k].rect;
        self.floats.shown[k + 1..].iter().any(|s| s.rect[0] < a[2] && a[0] < s.rect[2] && s.rect[1] < a[3] && a[1] < s.rect[3])
    }

    /// A window the game has just put up in place of play, taken in as a pop-up
    /// and play given back.
    pub(super) fn adopt_window(&mut self) {
        if !self.floats_on() {
            return;
        }
        if self.mode == 16 {
            return self.adopt_trade_ask();
        }
        let Some(w) = Win::of_mode(self.mode).filter(|&w| w != Win::Options || !self.floats.full_options) else { return };
        match w {
            Win::Abilities => (self.book_open, self.book.visible) = (false, false),
            Win::Quests => (self.quest_open, self.quest_from_hud) = (false, false),
            Win::Friends | Win::Ignore => self.panel_open = false,
            Win::Guild => self.guild_open = None,
            Win::Who => self.who_open = false,
            _ => {}
        }
        self.from_menu = None;
        let was = std::mem::replace(&mut self.mode, 0);
        self.floats.raise(w);
        match w {
            Win::Craft => self.adopt_craft(was),
            Win::Group => {
                let leader = self.live.open.take().unwrap_or(self.group.in_group);
                self.live.part.found.clear();
                let range = self.lfg_range();
                self.floats.groups.open(leader, range);
            }
            Win::Factions => {
                self.faction_open = false;
                self.floats.standings.begin();
            }
            Win::Mastery => {
                self.cm_open = false;
                self.floats.mastery.open();
            }
            Win::Auction => {
                use crate::floats::auction::{BIDS, BROWSE, MINE};
                let tab = match self.bank.search_open.take() {
                    Some(0xA802_0000) => MINE,
                    Some(0xA803_0000) => BIDS,
                    _ => BROWSE,
                };
                self.open_house(tab);
            }
            Win::Merchant => self.adopt_shop(),
            Win::Bank => self.adopt_bank(),
            Win::Trade => self.adopt_trade(),
            Win::Loot => self.adopt_loot(),
            Win::Options => self.adopt_settings(),
            Win::Finder => {
                // (its page asked for in the full windows' way: as its icon has it)
                self.floats.close(w);
                self.finder_popup();
            }
            Win::Training => {
                self.trainer_open = false;
                self.floats.training.begin();
                self.cues.push(Cue::Ui(13));
            }
            _ => {}
        }
        if w.keys() {
            self.floats.keyed = Some(w);
        }
    }

    /// Before the frame is drawn: a window the game has put up taken in, and what
    /// the ones that ask the server something are waiting for.
    pub(super) fn step_floats(&mut self, vui: &vi::ui::Vui, loc: &crate::startmenu::Location) {
        self.floats.full_options &= self.mode == 34;
        self.floats.here = loc.pos;
        self.adopt_window();
        if !self.floats.open.is_empty() && !(crate::settings::client().popups && crate::settings::pc_mode()) {
            // (nothing is asked with nowhere to ask it)
            if self.floats.is_open(Win::Options) {
                self.keep_settings(true);
                self.settings_gone();
            }
            // (the chat's options have no other page)
            for w in self.floats.open.clone().into_iter().filter(|&w| w != Win::Chat || !crate::settings::pc_mode()) {
                self.close_float(w);
            }
        }
        if self.floats.is_open(Win::Factions) && self.factions.ready {
            // the next page once the last is here, all of them in one list
            self.factions.ready = false;
            let next = self.floats.standings.take(self.factions.page, self.factions.pages, &self.factions.list);
            if let Some(n) = next {
                let m = self.factions.request(n);
                self.session.send(&m);
            }
        }
        if self.floats.is_open(Win::Mastery) {
            let running = self.cm_wnd.running();
            // the share set, once the last thing asked is answered
            if self.floats.mastery.setting && self.cm.pending == 0 && !running {
                self.floats.mastery.setting = false;
                if let Some(m) = self.floats.mastery.share.take().and_then(|n| self.cm.select(n)) {
                    self.session.send(&m);
                }
            }
            if let Some(m) = self.floats.mastery.settle(&self.cm, running).and_then(|id| self.cm.browse(id)) {
                self.session.send(&m);
            }
        }
        self.step_grouper();
        self.step_quick();
        self.step_chat_options();
        self.step_party();
        self.step_house();
        self.step_shops();
        self.step_prepare();
        self.step_training();
        self.step_loot();
        self.step_drops();
        self.step_craft(vui);
        if self.floats.is_open(Win::Options) && self.floats.settings.in_menu {
            let bounds = self.start.as_ref().map_or([None; 6], |s| s.bounds);
            let v = crate::groupsearch::View { now: 0, range: (1, 60), loc, bounds: &bounds, reg: None };
            self.floats.settings.place = crate::groupsearch::location(vui, &v, loc.world, loc.pos).replace('\n', ", ");
        }
        if self.floats.is_open(Win::Group) {
            let bounds = self.start.as_ref().map_or([None; 6], |s| s.bounds);
            let v = crate::groupsearch::View { now: 0, range: (1, 60), loc, bounds: &bounds, reg: None };
            self.floats.groups.places = self.live.part.found.iter().map(|f| (f.id, crate::groupsearch::location(vui, &v, f.world, f.pos))).collect();
        }
    }

    /// The classes and the races to pick from, by number and name, as this server
    /// has them.
    pub(super) fn group_names(&self, vui: &vi::ui::Vui) -> [Vec<(i32, String)>; 2] {
        use crate::groupsearch::{CLASSES, RACES};
        let f = crate::live::features();
        let word = |id: i32| vui.words.get(id, vui.language).to_string();
        [
            CLASSES.into_iter().filter(|&c| c >= 0 && f.shows_class(c)).map(|c| (c, word(crate::auctionwnd::class_word(c)))).collect(),
            RACES.into_iter().filter(|&r| r >= 0 && f.shows_race(r)).map(|r| (r, word(crate::auctionwnd::race_word(r)))).collect(),
        ]
    }

    /// The group search as it is picked asked of the server.
    fn search_groups(&mut self) {
        self.floats.type_in(None);
        self.floats.groups.settle();
        let q = self.floats.groups.query();
        if let Some(m) = self.live.part.search(&q, self.session.now() as i64) {
            self.floats.groups.asked = true;
            self.floats.people.entry(Win::Group).or_default().chosen = None;
            self.session.send(&m);
            self.cues.push(Cue::Ui(13));
        }
    }

    /// A mastery to be bought or taken off: asked first.
    fn ask_mastery(&mut self, act: Act) {
        use crate::classmastery::MASTER_CLASS;
        let may = self.floats.mastery.may(&self.cm);
        let Some(node) = self.floats.mastery.node(&self.cm).cloned() else { return };
        let ok = match act {
            Act::Buy => may[0],
            Act::BuyAll => may[1],
            _ => may[2],
        };
        if !ok {
            return self.cues.push(Cue::Ui(9));
        }
        let title = String::from_utf16_lossy(if node.title.is_empty() { &node.name } else { &node.title }).trim().to_string();
        let word = |id: i32| self.words.as_ref().map_or_else(String::new, |w| w.get(id, 0).to_string());
        let id = node.x08;
        let (words, yes, answer) = match act {
            Act::Unlearn => (format!("Remove {title}?"), "Remove", Answer::Unlearn(id)),
            _ => {
                // one Master Class and no more (`run_class_mastery`'s rule)
                if node.x10 == MASTER_CLASS && self.cm.refuses_master_class(id, node.x0c) {
                    return self.warn(1840);
                }
                let sk = &self.cm.skills;
                let cost = |id: i32| self.cm.find(id).map_or(0, |k| sk[k].cost);
                if act == Act::BuyAll {
                    let ids = crate::classmastery::buy_all_plan(sk, id, self.cm.m.x0c);
                    let total: i32 = ids.iter().map(|&i| cost(i)).sum();
                    (format!("Buy {title} and the ranks after it, as many as you can have now? Up to {total} points."), "Buy Them", Answer::Buy(id, true))
                } else {
                    let first = if node.x10 == MASTER_CLASS { format!("{} ", word(1807)) } else { String::new() };
                    let n = cost(id);
                    (format!("{first}Buy {title} for {n} {}?", if n == 1 { "point" } else { "points" }), "Buy It", Answer::Buy(id, false))
                }
            }
        };
        self.floats.ask = Some(Ask { words, answers: vec![(yes.into(), answer), ("Never Mind".into(), Answer::Keep)] });
        self.cues.push(Cue::Ui(15));
    }

    // ---- the Icon Bar -------------------------------------------------------

    /// How the icons stand: whose window is up, what this server has none of, and
    /// the one under the mouse.
    pub(super) fn icon_state(&self) -> crate::iconbar::State {
        use crate::iconbar::{ICONS, Icon, State};
        let has = |n: usize| {
            let msg = super::SHORTCUTS[n].2;
            self.start.as_ref().is_none_or(|s| s.menus.list.iter().any(|m| m.entries.iter().any(|e| e.msg == msg)))
        };
        State {
            open: ICONS.map(|i| match i {
                Icon::Map => self.map.open || self.floats.is_open(Win::Map),
                Icon::Settings => self.mode == 34 || (self.floats.is_open(Win::Options) && !self.floats.settings.in_menu),
                Icon::Menu => self.mode == 13 || (self.floats.is_open(Win::Options) && self.floats.settings.in_menu),
                i => i.float().is_some_and(|w| self.floats.is_open(w)),
            }),
            off: ICONS.map(|i| match i {
                Icon::Auction => !self.has_auctions(),
                Icon::Map => !crate::settings::map(),
                Icon::Mastery | Icon::Factions => !i.window().is_some_and(has),
                _ => false,
            }),
            hover: self.icon_under(),
            down: self.floats.icon_down,
            finder: [self.finder_tip().is_some(), self.floats.is_open(Win::Finder)],
        }
    }

    /// The icon under the mouse, where the HUD is the mouse's.
    fn icon_under(&self) -> Option<crate::iconbar::Icon> {
        let p = self.extras.pointer.filter(|_| self.mode == 0 && !self.map.open && !self.search.open && !crate::hideui::hidden() && !self.hud_moving())?;
        if self.floats_live() && self.floats.covers(p) {
            return None;
        }
        match self.hud.as_ref()?.2.pick(p) {
            Some(crate::hud::Pick::Icon(i)) => Some(i),
            _ => None,
        }
    }

    /// An icon clicked: its window up, or away.
    pub(super) fn press_icon(&mut self, i: crate::iconbar::Icon) {
        use crate::iconbar::Icon;
        self.floats.icon_down = true;
        match i {
            Icon::Map if crate::settings::map() => self.map.show(),
            Icon::Map => self.cues.push(Cue::Ui(9)),
            // from one of the window's tabs to the other, or away
            Icon::Settings if self.floats.is_open(Win::Options) && self.floats.settings.in_menu => {
                self.floats.settings.tab(0);
                self.cues.push(Cue::Ui(11));
            }
            Icon::Settings => self.open_options(),
            Icon::Menu if self.floats.is_open(Win::Options) && self.floats.settings.in_menu => {
                self.toggle_float(Win::Options);
            }
            Icon::Menu => self.open_start_menu(true),
            Icon::Quick => {
                self.quick_who();
                self.toggle_float(Win::Quick);
            }
            i => {
                if let Some(n) = i.window() {
                    self.open_window(n);
                }
            }
        }
    }

    /// What the icon under the mouse is, over it.
    pub(super) fn draw_icon_tip(&mut self, r: &mut UiRaster) {
        let (title, key, said, at, off) = match (self.floats.icon_tip, &self.floats.finder_tip) {
            (Some((i, at, false)), _) => (i.title(), i.key().unwrap_or_default(), i.about().to_string(), at, false),
            (Some((i, at, true)), _) => (i.title(), i.key().unwrap_or_default(), if i == crate::iconbar::Icon::Map { "The map is turned off in Settings." } else { "This server doesn't have it." }.to_string(), at, true),
            // (the Group Finder's, at the minimap)
            (None, Some((at, said))) => (crate::groupfinder::TITLE, String::new(), said.clone(), *at, false),
            _ => return,
        };
        let Some(mut c) = Canvas::new(r) else { return };
        const W: f32 = 146.0;
        let lines = crate::floats::pane::wrap(&said, W - 18.0, |s| c.width(0.54, s));
        let h = 25.0 + lines.len() as f32 * 12.2 + 6.0;
        let [x0, y0, x1, y1] = c.screen();
        let x = ((at[0] + at[2]) / 2.0 - W / 2.0).clamp(x0 + 4.0, (x1 - 4.0 - W).max(x0 + 4.0));
        // over it, under where the bar has been put at the top
        let y = if at[1] - 6.0 - h >= y0 + 4.0 { at[1] - 6.0 - h } else { (at[3] + 6.0).min(y1 - 4.0 - h) };
        crate::floats::pane::card(&mut c, [x, y, W, h], 5.0);
        c.bold(x + 9.0, y + 6.0, 0.68, GOLD, title);
        if !key.is_empty() {
            // its key on a cap at the right
            let kw = c.width(0.50, &key) + 8.0;
            let cap = [x + W - 9.0 - kw, y + 8.0, kw, 12.0];
            c.shape(Shape::Round, cap, 2.5, [0.16, 0.15, 0.13, 1.0]);
            c.shape(Shape::Ring, cap, 2.5, [0.62, 0.46, 0.21, 0.95]);
            c.text(cap[0] + 4.0, cap[1] + 0.3, 0.50, WHITE, &key);
        }
        for (n, l) in lines.iter().enumerate() {
            c.text(x + 9.0, y + 24.0 + n as f32 * 12.2, 0.54, if off { [0.95, 0.50, 0.40, 1.0] } else { WHITE }, l);
        }
    }

    // ---- the pointer --------------------------------------------------------

    pub(super) fn floats_hover(&mut self, f: Option<[f32; 2]>) {
        self.floats.pointer = f;
    }

    /// The left button down at frame point `f`: true when it is on one of them,
    /// or puts away what is over them.
    pub(super) fn floats_press(&mut self, f: [f32; 2]) -> bool {
        if self.wheel_press(f) {
            return true;
        }
        if !self.floats_live() {
            return false;
        }
        self.floats.pointer = Some(f);
        // the keys are its own again, or the game's
        self.floats.keyed = self.floats.at(f).filter(|w| w.keys());
        let mut again = None;
        // a slot of the bars themselves, with an ability being given one
        if let Some(p) = self.floats.picker
            && !self.floats.covers(f)
            && let Some(slot) = self.pc_gem_at(render::ui::window_from_frame(self.hud_size, f), self.hud_size)
        {
            self.floats.picker = None;
            let place = crate::floats::Place { at: [0.0; 2], percent: 100, size: None };
            self.floats.hold = Some(Hold { win: None, act: Act::Ground, from: f, shown: None, place, start: 0.0, moved: false });
            self.bind_ability(p.ability, slot);
            return true;
        }
        let took = (self.floats.menu.is_some() || self.floats.picker.is_some()) && !self.floats.hits.iter().any(|h| h.win.is_none() && crate::floats::has(h.rect, f));
        if took {
            // off the menu: it goes, and a press on a window is still a press
            self.floats.menu = None;
            again = self.floats.picker.take().map(|p| p.ability);
        }
        let Some(hit) = self.floats.hit(f) else {
            // off them all: no line of theirs has the keyboard now, nor is a list down
            self.floats.type_in(None);
            (self.floats.house.open, self.floats.drops.sift.open) = (None, None);
            self.floats.orders_up();
            return took;
        };
        if let Some(w) = hit.win {
            self.floats.raise(w);
            if hit.act != Act::Field {
                self.floats.type_in(None);
            }
        }
        let shown = hit.win.and_then(|w| self.floats.shown.iter().find(|s| s.win == w).copied());
        let place = hit.win.map_or(crate::floats::Place { at: [0.0; 2], percent: 100, size: None }, |w| self.floats.place(w));
        let start = match hit.act {
            Act::Turn => self.floats.doll.turn,
            _ => 0.0,
        };
        // what is down to choose from goes with a press off it, and nothing else does
        if !matches!(hit.act, Act::Sort | Act::Order(_)) && self.floats.orders_up() {
            self.floats.hold = Some(Hold { win: hit.win, act: Act::Ground, from: f, shown, place, start, moved: false });
            return true;
        }
        if self.floats.house.open.is_some() && !matches!(hit.act, Act::House(house::Do::Choose(..) | house::Do::Open(_))) {
            self.floats.house.open = None;
            self.floats.hold = Some(Hold { win: hit.win, act: Act::Ground, from: f, shown, place, start, moved: false });
            return true;
        }
        use crate::floats::sift;
        if self.floats.drops.sift.open.is_some() && !matches!(hit.act, Act::Drops(crate::floats::drops::Do::Sift(sift::Do::Choose(..) | sift::Do::Open(_)))) {
            self.floats.drops.sift.open = None;
            self.floats.hold = Some(Hold { win: hit.win, act: Act::Ground, from: f, shown, place, start, moved: false });
            return true;
        }
        if self.floats.craft.open.is_some() && !matches!(hit.act, Act::Craft(crate::floats::craft::Do::Choose(..) | crate::floats::craft::Do::Open(_))) {
            self.floats.craft.open = None;
            self.floats.hold = Some(Hold { win: hit.win, act: Act::Ground, from: f, shown, place, start, moved: false });
            return true;
        }
        use crate::floats::grouper;
        if self.floats.grouper.picking() && !matches!(hit.act, Act::Finder(grouper::Do::Seat(_) | grouper::Do::Role(_) | grouper::Do::Class(_) | grouper::Do::Card)) {
            let now = self.session.now() as i64;
            self.floats.grouper.pick(None, now);
            self.floats.hold = Some(Hold { win: hit.win, act: Act::Ground, from: f, shown, place, start, moved: false });
            return true;
        }
        // the ability whose slots were up, clicked again: they only go
        let act = if again.is_some_and(|id| hit.act == Act::Ability(id)) { Act::Ground } else { hit.act };
        self.floats.hold = Some(Hold { win: hit.win, act, from: f, shown, place, start, moved: false });
        let tick = |p: &mut Play| p.cues.push(Cue::Ui(11));
        match hit.act {
            Act::Close => {
                if let Some(w) = hit.win {
                    self.close_float(w);
                    self.cues.push(Cue::Ui(8));
                    // the release is still ours
                    self.floats.hold = Some(Hold { win: None, act: Act::Ground, from: f, shown: None, place, start, moved: false });
                }
            }
            Act::Field => {
                if hit.win == Some(Win::Auction) {
                    self.house_find();
                } else {
                    if hit.win == Some(Win::Drops) {
                        self.floats.drops.sift.settle();
                    }
                    self.floats.type_in(hit.win);
                }
                tick(self);
            }
            Act::Sort => {
                let now = hit.win.and_then(|w| self.floats.sorting(w)).is_some_and(|s| s.open);
                self.floats.orders_up();
                if let Some(s) = hit.win.and_then(|w| self.floats.sorting(w)) {
                    s.open = !now;
                }
                tick(self);
            }
            Act::Order(n) => {
                use crate::floats::kinds::{BAGS, BANK};
                self.floats.orders_up();
                let kept = if hit.win == Some(Win::Bank) {
                    self.floats.vault.top = 0;
                    BANK.get(n).map(|b| crate::settings::set_bank_sort(b.0))
                } else {
                    self.floats.bags.top = 0;
                    BAGS.get(n).map(|b| crate::settings::set_bag_sort(b.0))
                };
                if let Some(Err(e)) = kept {
                    crate::say(&format!("the order was not kept: {e}"));
                }
                tick(self);
            }
            Act::Kind(k) => {
                if let Some(s) = hit.win.and_then(|w| self.floats.sorting(w)) {
                    // the one that is up, once more: all of it again
                    s.kind = if s.kind == k { Default::default() } else { k };
                }
                if hit.win == Some(Win::Bank) { self.floats.vault.top = 0 } else { self.floats.bags.top = 0 }
                tick(self);
            }
            Act::Worth => {
                crate::floats::worth::turn();
                tick(self);
            }
            Act::SpellOrder => {
                crate::abilitysort::choose(crate::settings::ability_sort().next());
                self.floats.book.top = 0;
                tick(self);
            }
            Act::Tab(t) if hit.win == Some(Win::Options) => self.floats.settings.due.push((crate::floats::settings::Do::Tab(t), f[0])),
            Act::Tab(t) => {
                match hit.win {
                    Some(Win::Mastery) => self.floats.mastery.go(t),
                    Some(Win::Auction) => self.floats.house.go(t),
                    Some(Win::Find) => self.floats.find.go(t),
                    Some(Win::Xp) => self.floats.xp.go(t),
                    Some(Win::Guilds) => self.floats.guilds.go(t),
                    Some(Win::Finder) => self.floats.grouper.go(t),
                    Some(Win::Quick) => self.floats.quick.go(t),
                    Some(Win::Chat) => self.floats.chat.tab = t,
                    Some(Win::Craft) => self.floats.craft.go(t),
                    _ => (self.floats.book.tab, self.floats.book.top) = (t, 0),
                }
                tick(self);
            }
            Act::Clear if hit.win == Some(Win::Auction) => {
                let h = &mut self.floats.house;
                h.settle();
                *(if h.tab == house::SELL { &mut h.find } else { &mut h.name }) = String::new();
                tick(self);
            }
            Act::House(d) => self.house_act(d),
            Act::Clear => {
                self.floats.chat.typed |= hit.win == Some(Win::Chat);
                if let Some(f) = hit.win.and_then(|w| self.floats.field_of(w)) {
                    f.text.clear();
                }
                tick(self);
            }
            Act::Pick(which, id) => {
                if let Some(vui) = self.hud.as_ref().map(|h| &h.0) {
                    let all = self.group_names(vui);
                    self.floats.groups.pick(which, id, &all[which]);
                }
                tick(self);
            }
            Act::AnyOf(which) => {
                self.floats.groups.picked[which] = 0;
                tick(self);
            }
            Act::Step(which, d) => {
                self.floats.groups.settle();
                self.floats.groups.step(which, d);
                tick(self);
            }
            Act::Level(which) => {
                let g = &mut self.floats.groups;
                g.settle();
                g.typing = Some(which);
                (g.field.active, g.field.text) = (true, String::new());
                tick(self);
            }
            Act::Standing(n) => {
                if let Some(g) = self.session.group_reg {
                    if n == 0 {
                        self.lfg_action(if g.registered { 0x020B_0000 } else { 0x020A_0000 }, 0);
                    } else {
                        let mut w = net::stream::Writer::op(net::session::OP_GROUP_INVITES_SETTING);
                        w.u8(!g.invites_open as u8);
                        self.session.send(&w.data);
                    }
                    tick(self);
                }
            }
            Act::Go => self.search_groups(),
            Act::Faction(n) => {
                let s = &mut self.floats.standings;
                s.chosen = s.shown.get(n).map(|f| f.0.clone());
                tick(self);
            }
            Act::Follow => self.follow_chosen(),
            Act::Skill(id) => {
                self.floats.mastery.choose(id);
                tick(self);
            }
            Act::Share(d) => self.turn_share(d),
            Act::SetShare => {
                self.floats.mastery.setting = self.floats.mastery.share.is_some();
                self.cues.push(Cue::Ui(13));
            }
            Act::Buy | Act::BuyAll | Act::Unlearn => self.ask_mastery(hit.act),
            Act::Track(i) => {
                self.quests.untracked.character(self.player.server_id, &self.dump.player.name);
                if let Some(n) = self.session.quest_progress.get(i).map(|q| q.name.clone()) {
                    self.quests.untracked.toggle(&n);
                    tick(self);
                }
            }
            Act::TrackAll(on) => {
                self.quests.untracked.character(self.player.server_id, &self.dump.player.name);
                for n in self.session.quest_progress.iter().map(|q| q.name.clone()).collect::<Vec<_>>() {
                    if self.quests.untracked.tracked(&n) != on {
                        self.quests.untracked.toggle(&n);
                    }
                }
                tick(self);
            }
            Act::Drop(i) => {
                let name = self.session.quest_progress.get(i).map_or("this quest".to_string(), |q| q.name.clone());
                self.floats.ask = Some(Ask { words: format!("Drop {name}? What you have done of it is lost."), answers: vec![("Drop It".into(), Answer::DropQuest(i)), ("Keep It".into(), Answer::Keep)] });
                self.cues.push(Cue::Ui(13));
            }
            Act::Set(d) => self.floats.settings.due.push((d, f[0])),
            Act::Chat(d) => self.chat_opts_act(d, f[0]),
            Act::Train(d) => self.train_act(d),
            // (one thing, as the button is let go: it may be dragged)
            Act::Loot(d) if !matches!(d, crate::floats::loot::Do::Take(_)) || hit.rect[3] - hit.rect[1] < 20.0 => self.loot_act(d),
            Act::Find(d) => self.find_act(d),
            Act::Drops(d) => self.drops_act(d),
            Act::Chart(d) => self.chart_act(d),
            Act::Xp(d) => self.xp_act(d),
            Act::Guild(d) => self.guilds_act(d),
            Act::Finder(d) => self.grouper_act(d),
            Act::Chess(d) => self.chess_act(d),
            // (something for the experiment as the button is let go: it may be dragged)
            Act::Craft(d) if !matches!(d, crate::floats::craft::Do::Put(_)) => self.craft_act(d),
            // (one of them as the button is let go: it may be dragged)
            Act::Quick(d) if !matches!(d, crate::floats::quick::Do::Use(_)) => self.quick_act(d),
            Act::Shop(d) => self.shop_act(d),
            Act::Swap(d) => self.swap_act(d),
            Act::Escape(d) => self.escape_act(d),
            Act::Count(d) => self.count_act(d, f[0]),
            Act::Prepare(d) => self.prepare_act(d),
            Act::Scroll(..) => self.scroll_to(f),
            Act::Head(n) if hit.win == Some(Win::Factions) => {
                self.floats.standings.sort_by(n);
                tick(self);
            }
            Act::Head(n) if hit.win == Some(Win::Finder) => {
                self.floats.grouper.sort_by(n);
                tick(self);
            }
            Act::Head(n) if hit.win == Some(Win::Guilds) => {
                // (who applied stand in the server's order)
                if self.floats.guilds.tab == 0 {
                    self.floats.guilds.sort_by(n);
                    tick(self);
                }
            }
            Act::Head(n) if hit.win == Some(Win::Auction) => {
                self.floats.house.sort_by(n);
                tick(self);
            }
            Act::Head(n) => {
                if let Some(r) = hit.win.and_then(|w| self.floats.people.get_mut(&w)) {
                    r.sort_by(n);
                }
                tick(self);
            }
            Act::Person(n) => {
                if let Some(r) = hit.win.and_then(|w| self.floats.people.get_mut(&w)) {
                    r.chosen = r.lines.get(n).map(|l| l.name.clone());
                }
                tick(self);
            }
            Act::Deed(d) => {
                if let Some(w) = hit.win {
                    self.do_deed(w, d);
                }
            }
            Act::Gem(slot) => {
                if let Some(p) = self.floats.picker.take() {
                    self.bind_ability(p.ability, slot);
                }
            }
            Act::Unbind => {
                if let Some(p) = self.floats.picker.take() {
                    self.toggle_memorized(p.ability);
                }
            }
            Act::Row(n) => {
                if let Some(m) = self.floats.menu.take()
                    && let Some(&(_, d)) = m.rows.get(n)
                {
                    self.do_item(m.item, d);
                }
            }
            Act::Answer(n) => {
                if let Some(a) = self.floats.ask.take()
                    && let Some(&(_, a)) = a.answers.get(n)
                {
                    self.answer_ask(a);
                }
            }
            _ => {}
        }
        true
    }

    /// The faction chosen put on the HUD, or off it.
    fn follow_chosen(&mut self) {
        let Some(name) = self.floats.standings.chosen.clone() else { return };
        let off = self.faction_follow.name().trim().eq_ignore_ascii_case(&name);
        self.follow_faction(if off { "" } else { &name }, !off);
        self.cues.push(Cue::Ui(13));
    }

    /// The share of experience that goes to masteries turned by `d`, to be set.
    fn turn_share(&mut self, d: i32) {
        let now = self.cm.m.x08 as i32;
        let m = &mut self.floats.mastery;
        let to = (m.share.unwrap_or(now) + d).clamp(0, 100);
        m.share = (to != now).then_some(to);
        self.cues.push(Cue::Ui(11));
    }

    /// Whether `f` is beside Find's list, on what is said of the one picked.
    fn beside_list(s: &Shown, f: [f32; 2]) -> bool {
        let w = (s.rect[2] - s.rect[0]) / s.k - 2.0 * crate::floats::EDGE;
        f[0] > s.inner()[0] + (crate::floats::find::Find::split(w) + 2.0) * s.k
    }

    /// Whether `f` is on the right half of the window.
    fn right_half(s: &Shown, f: [f32; 2]) -> bool {
        f[0] > (s.rect[0] + s.rect[2]) / 2.0
    }

    fn scroll_to(&mut self, f: [f32; 2]) {
        let Some(Hold { win: Some(w), act: Act::Scroll([y0, y1], rows, n), from, shown, .. }) = self.floats.hold else { return };
        let t = ((f[1] - y0) / (y1 - y0).max(0.01)).clamp(0.0, 1.0);
        let top = (t * (n - rows).max(0) as f32).round() as i32;
        match w {
            Win::Bags => self.floats.bags.top = top,
            Win::Abilities => self.floats.book.top = top,
            Win::Quests => self.floats.quests.top = top,
            Win::Factions => self.floats.standings.top = top,
            Win::Mastery => self.floats.mastery.top = top,
            Win::Auction => self.floats.house.scroll_to(top),
            Win::Merchant => self.floats.shop.top = top,
            Win::Bank => self.floats.vault.top = top,
            Win::Loot => self.floats.loot.top = top,
            Win::Drops => self.floats.drops.top = top,
            Win::Map => self.floats.chart.top = top,
            Win::Xp => self.floats.xp.top = top,
            Win::Guilds => self.floats.guilds.top = top,
            Win::Finder => self.floats.grouper.scroll_to(top),
            Win::Quick => self.floats.quick.top = top,
            Win::Chess => self.floats.chess.top = top,
            Win::Craft if shown.is_some_and(|s| Self::right_half(&s, from)) => self.floats.craft.read_top = top,
            Win::Craft => self.floats.craft.top = top,
            // its list's, or that of what is said beside it
            Win::Find if shown.is_some_and(|s| Self::beside_list(&s, from)) => self.floats.find.read_top = top,
            Win::Find => self.floats.find.top = top,
            Win::Options => self.floats.settings.top = top,
            w => {
                if let Some(r) = self.floats.people.get_mut(&w) {
                    r.top = top;
                }
            }
        }
    }

    /// The pointer moved with the button down on one of them.
    pub(super) fn floats_drag(&mut self, f: [f32; 2], size: (u32, u32)) -> bool {
        self.floats.pointer = Some(f);
        let Some(h) = self.floats.hold.as_mut() else { return false };
        h.moved |= (f[0] - h.from[0]).hypot(f[1] - h.from[1]) > SLOP;
        let h = *h;
        if !h.moved {
            return true;
        }
        let b = crate::hudlayout::Beyond::of(size);
        match h.act {
            Act::Move | Act::Size => {
                let [w, t] = [b.side, b.top];
                self.floats.pull(f, [-w, -t, 640.0 + w, 448.0 + t]);
            }
            Act::Scroll(..) => self.scroll_to(f),
            Act::Chart(crate::floats::chart::Do::Sheet) => self.map.sheet_drag(f),
            Act::Turn => self.floats.doll.turn = h.start + (f[0] - h.from[0]) * 0.022 / h.shown.map_or(1.0, |s| s.k),
            Act::Item(i) | Act::Slot(_, Some(i)) if self.floats.carry.is_none() => {
                self.floats.carry = self.dump.inventory.items.get(i).map(|it| Carry::Item(it.inv_index));
                self.floats.menu = None;
            }
            Act::Ability(id) => (self.floats.carry, self.floats.picker) = (Some(Carry::Ability(id)), None),
            Act::Ware(i) => self.floats.carry = Some(Carry::Ware(i)),
            Act::Quick(crate::floats::quick::Do::Use(n)) if self.floats.carry.is_none() && !self.floats.quick.setup => {
                self.floats.quick.carried = self.floats.quick.acts.get(n).cloned();
                self.floats.carry = self.floats.quick.carried.as_ref().map(|_| Carry::Line);
            }
            Act::Loot(crate::floats::loot::Do::Take(k)) => self.floats.carry = Some(Carry::Corpse(k)),
            Act::Craft(crate::floats::craft::Do::One(id)) if self.floats.craft.may_order() => self.floats.carry = Some(Carry::Recipe(id)),
            Act::Craft(crate::floats::craft::Do::Put(id)) => self.floats.carry = Some(Carry::Part(id)),
            Act::Vault(i) if self.floats.carry.is_none() => self.floats.carry = self.dump.bank.items.items.get(i).map(|it| Carry::Kept(it.inv_index)),
            Act::Set(d @ crate::floats::settings::Do::Slide(..)) => {
                self.floats.settings.due.retain(|x| x.0 != d);
                self.floats.settings.due.push((d, f[0]));
            }
            Act::Chat(d @ crate::floats::chatopts::Do::Slide(..)) => self.chat_opts_act(d, f[0]),
            Act::Count(crate::floats::count::Do::Bar(ends)) => {
                if let Some(q) = self.floats.count.as_mut() {
                    q.slide(f[0], ends);
                }
            }
            _ => {}
        }
        true
    }

    /// The button let go: what was carried put down, or the click it was.
    pub(super) fn floats_release(&mut self) -> bool {
        self.floats.icon_down = false;
        let Some(h) = self.floats.let_go() else { return false };
        let at = self.floats.pointer.unwrap_or(h.from);
        if let Some(c) = self.floats.carry.take() {
            self.put_down(c, at);
            return true;
        }
        if let Act::Chess(d) = h.act {
            self.chess_let_go(d, at, h.moved);
            return true;
        }
        if h.moved {
            return true;
        }
        let now = web_time::Instant::now();
        let twice = self.floats.clicked.take().is_some_and(|(t, a)| a == h.act && now.duration_since(t).as_millis() < DOUBLE_MS);
        match h.act {
            Act::Item(i) | Act::Slot(_, Some(i)) => {
                if self.shift {
                    self.link_item(0, i as i32);
                } else if twice {
                    self.floats.menu = None;
                    match self.taker().filter(|_| matches!(h.act, Act::Item(_))) {
                        Some(_) => self.hand_over(i, false),
                        None => self.use_carried(i),
                    }
                } else {
                    self.floats.clicked = Some((now, h.act));
                    self.open_item_menu(i, at);
                }
            }
            Act::Ability(ability) => {
                self.floats.picker = Some(Picker { ability, at });
                self.cues.push(Cue::Ui(11));
            }
            Act::Ware(i) => self.buy(i, true),
            Act::Chart(crate::floats::chart::Do::Sheet) => self.chart_click(h.from),
            Act::Loot(d @ crate::floats::loot::Do::Take(_)) if h.shown.is_some() => self.loot_act(d),
            Act::Quick(d @ crate::floats::quick::Do::Use(_)) => self.quick_act(d),
            Act::Craft(d @ crate::floats::craft::Do::Put(_)) => self.craft_act(d),
            Act::Vault(i) => {
                let stack = self.dump.bank.items.items.get(i).is_some_and(|it| it.quantity > 1);
                if self.shift {
                    self.link_item(1, i as i32);
                } else if stack || twice {
                    self.take_out(i, stack);
                } else {
                    self.floats.clicked = Some((now, h.act));
                }
            }
            Act::Guild(crate::floats::guilds::Do::One(_)) => {
                if twice {
                    self.guilds_act(crate::floats::guilds::Do::Message);
                } else {
                    self.floats.clicked = Some((now, h.act));
                }
            }
            Act::Finder(crate::floats::grouper::Do::Pick(_)) => {
                if twice {
                    self.grouper_act(crate::floats::grouper::Do::Message);
                } else {
                    self.floats.clicked = Some((now, h.act));
                }
            }
            Act::Person(_) => {
                if let (true, Some(w)) = (twice, h.win) {
                    self.do_deed(w, Deed::Message);
                } else {
                    self.floats.clicked = Some((now, h.act));
                }
            }
            _ => {}
        }
        true
    }

    /// The right button's click on one of them at `f`; false off them.
    pub(super) fn floats_right(&mut self, f: [f32; 2]) -> bool {
        if self.wheel_up() {
            return self.quick_cancel();
        }
        if !self.floats_live() || !self.floats.covers(f) {
            // a linked item's card: not what is behind it
            return self.links.carded(f);
        }
        (self.floats.menu, self.floats.picker) = (None, None);
        let Some(hit) = self.floats.hit(f) else { return true };
        if let Some(w) = hit.win {
            self.floats.raise(w);
        }
        match hit.act {
            // to the merchant, the bank or the trade beside the bags; Shift asks how many
            Act::Item(i) if self.taker().is_some() => self.hand_over(i, self.shift),
            Act::Ware(i) => self.buy(i, self.shift),
            Act::Chart(crate::floats::chart::Do::Sheet) => self.chart_right(f),
            Act::Loot(d @ crate::floats::loot::Do::Take(_)) => self.loot_act(d),
            Act::Vault(i) => self.take_out(i, self.shift),
            Act::Drops(crate::floats::drops::Do::Sift(d)) => self.sift_clear(d),
            // back a step, a key taken off
            Act::Set(crate::floats::settings::Do::Step(i, 1)) => self.floats.settings.due.push((crate::floats::settings::Do::Step(i, -1), f[0])),
            Act::Set(crate::floats::settings::Do::Bind(row, 0)) => self.clear_bind(row),
            Act::Chat(crate::floats::chatopts::Do::Step(row, 1)) => self.chat_opts_act(crate::floats::chatopts::Do::Step(row, -1), f[0]),
            Act::Train(crate::floats::training::Do::Add(i, by)) => self.train_act(crate::floats::training::Do::Add(i, by * 5)),
            Act::Swap(d @ crate::floats::swap::Do::Mine(_)) => self.swap_act(d),
            Act::Item(i) | Act::Slot(_, Some(i)) => self.use_carried(i),
            Act::Quick(crate::floats::quick::Do::Use(n)) => self.quick_edit(n),
            Act::Quick(crate::floats::quick::Do::Channel) => self.chat_channel_step(-1),
            Act::Chess(_) => {
                self.chess_back();
            }
            Act::Craft(d @ (crate::floats::craft::Do::Put(_) | crate::floats::craft::Do::Out(_))) => self.craft_act(d),
            Act::Ability(id) => self.toggle_memorized(id),
            Act::House(house::Do::Lot(id)) => {
                self.floats.house.choose(id);
                if let Some(who) = self.floats.house.lot_by(id).map(|l| l.it.seller.clone()) {
                    self.open_player_menu(&who, None, f);
                }
            }
            Act::Guild(crate::floats::guilds::Do::One(n)) => {
                if let Some(name) = self.guilds_one(n) {
                    self.open_player_menu(&name, None, f);
                }
            }
            Act::Finder(crate::floats::grouper::Do::Pick(id)) => {
                if let Some(name) = self.grouper_one(id) {
                    self.open_player_menu(&name, None, f);
                }
            }
            Act::Person(n) => {
                if let Some(l) = hit.win.and_then(|w| self.floats.people.get_mut(&w)).and_then(|r| {
                    let l = r.lines.get(n).cloned()?;
                    r.chosen = Some(l.name.clone());
                    Some(l)
                }) {
                    self.open_player_menu(&l.name, None, f);
                }
            }
            _ => {}
        }
        true
    }

    /// The wheel's `lines` over one of them: its list, or with Ctrl its size.
    pub(super) fn floats_wheel(&mut self, f: [f32; 2], lines: f32, ctrl: bool) -> bool {
        if !self.floats_live() || !self.floats.covers(f) {
            return false;
        }
        if let Some(q) = self.floats.count.as_mut() {
            q.set(i64::from(q.n) + lines.signum() as i64);
            return true;
        }
        if self.prepare_wheel(lines) {
            return true;
        }
        let Some(w) = self.floats.at(f) else { return true };
        let by = if lines > 0.0 { lines.ceil() } else { lines.floor() } as i32;
        if by == 0 {
            return true;
        }
        if ctrl {
            self.floats.zoom(w, by);
            return true;
        }
        (self.floats.menu, self.floats.picker) = (None, None);
        match w {
            Win::Bags => self.floats.bags.scroll(-by),
            Win::Abilities => self.floats.book.scroll(-2 * by),
            Win::Quests => self.floats.quests.scroll(-2 * by),
            Win::Character | Win::Trade | Win::Training | Win::Chat => {}
            Win::Options => self.floats.settings.scroll(-by),
            Win::Merchant => self.floats.shop.scroll(-by),
            Win::Bank => self.floats.vault.scroll(-by),
            // over the names of a master looter's, those
            Win::Loot if matches!(self.floats.hit(f).map(|h| h.act), Some(Act::Loot(crate::floats::loot::Do::Give(_)))) => self.floats.loot.members_top -= by * 2,
            Win::Loot => self.floats.loot.scroll(-by),
            // over a level it turns that; under a list that is down nothing goes
            Win::Drops => match self.floats.hit(f).map(|h| h.act) {
                Some(Act::Drops(crate::floats::drops::Do::Sift(crate::floats::sift::Do::Level(n) | crate::floats::sift::Do::Step(n, _)))) => self.sift_wheel(n, by),
                _ if self.floats.drops.sift.open.is_some() => {}
                _ => self.floats.drops.scroll(-by),
            },
            Win::Map => {
                let s = self.floats.shown.iter().find(|s| s.win == w).copied();
                match self.floats.hit(f).map(|h| h.act) {
                    Some(Act::Chart(crate::floats::chart::Do::Level(_) | crate::floats::chart::Do::Camps)) => self.chart_act(crate::floats::chart::Do::Level(by)),
                    _ if s.is_some_and(|s| self.floats.chart.on_list(&s, f)) => self.floats.chart.scroll(-2 * by),
                    _ => self.map.sheet_wheel(Some(f), lines),
                }
            }
            Win::Find => {
                if self.floats.shown.iter().find(|s| s.win == w).is_some_and(|s| Self::beside_list(s, f)) {
                    self.floats.find.read(-3 * by);
                } else {
                    self.floats.find.scroll(-by);
                }
            }
            Win::Xp => self.floats.xp.scroll(-by),
            Win::Guilds => self.floats.guilds.scroll(-by),
            Win::Quick => self.floats.quick.scroll(-by),
            Win::Chess => self.floats.chess.scroll(-by),
            // over how many it turns that; under a list that is down nothing goes
            Win::Craft => match self.floats.hit(f).map(|h| h.act) {
                Some(Act::Craft(crate::floats::craft::Do::Count | crate::floats::craft::Do::Step(_))) => self.craft_act(crate::floats::craft::Do::Step(by)),
                _ if self.floats.craft.open.is_some() => {}
                _ if !self.floats.craft.experiment() && self.floats.shown.iter().find(|s| s.win == w).is_some_and(|s| Self::right_half(s, f)) => self.floats.craft.read(-by),
                _ => self.floats.craft.scroll(if self.floats.craft.experiment() { -by } else { -2 * by }),
            },
            // over a level it turns that; under a seat's list nothing goes
            Win::Finder => match self.floats.hit(f).map(|h| h.act) {
                Some(Act::Finder(crate::floats::grouper::Do::Level(n) | crate::floats::grouper::Do::Step(n, _))) => self.grouper_act(crate::floats::grouper::Do::Step(n, by)),
                _ if self.floats.grouper.picking() => {}
                _ => self.floats.grouper.scroll(-by),
            },
            // over a level or the share it turns that
            Win::Group if matches!(self.floats.hit(f).map(|h| h.act), Some(Act::Level(_) | Act::Step(..))) => {
                if let Some(Act::Level(n) | Act::Step(n, _)) = self.floats.hit(f).map(|h| h.act) {
                    self.floats.groups.settle();
                    self.floats.groups.step(n, by);
                }
            }
            Win::Factions => self.floats.standings.scroll(-2 * by),
            // over a level or a count it turns that
            Win::Auction => match self.floats.hit(f).map(|h| h.act) {
                Some(Act::House(house::Do::Step(n, _) | house::Do::Line(house::Line::Level(n)))) => self.house_act(house::Do::Step(n, by)),
                Some(Act::House(house::Do::Count(_) | house::Do::Line(house::Line::Qty))) => self.house_act(house::Do::Count(by)),
                _ => self.floats.house.scroll(-2 * by),
            },
            Win::Mastery => {
                let s = self.floats.shown.iter().find(|s| s.win == w).copied();
                if matches!(self.floats.hit(f).map(|h| h.act), Some(Act::Share(_))) {
                    self.turn_share(by);
                } else if s.is_some_and(|s| f[0] > s.rect[0] + (s.rect[2] - s.rect[0]) * 0.48) {
                    self.floats.mastery.read(-2 * by);
                } else {
                    self.floats.mastery.scroll(-2 * by);
                }
            }
            _ => {
                if let Some(r) = self.floats.people.get_mut(&w) {
                    r.scroll(-2 * by);
                }
            }
        }
        true
    }

    // ---- the keys -----------------------------------------------------------

    /// Escape: what is over them, then the front one.
    pub(super) fn floats_escape(&mut self) -> bool {
        if self.quick_cancel() {
            return true;
        }
        if !self.floats_live() {
            return false;
        }
        // a question let be is its last answer
        if let Some(a) = self.floats.ask.take() {
            self.floats.hold = self.floats.hold.map(|h| Hold { act: Act::Ground, ..h });
            self.answer_ask(a.answers.last().map_or(Answer::Keep, |a| a.1));
            return true;
        }
        let f = &mut self.floats;
        if f.count.take().is_some() || f.prepare.take().is_some() || f.menu.take().is_some() || f.picker.take().is_some() || f.carry.take().is_some() {
            f.hold = f.hold.map(|h| Hold { act: Act::Ground, ..h });
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if self.floats.orders_up() {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        let Some(&w) = self.floats.open.last() else { return false };
        // out of what is over its list first
        if w == Win::Drops && self.floats.drops.sift.open.take().is_some() {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if w == Win::Quick && (self.floats.quick.edit.take().is_some() || std::mem::take(&mut self.floats.quick.setup)) {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if w == Win::Craft && self.craft_back() {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if w == Win::Chess && self.chess_back() {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if w == Win::Map && std::mem::take(&mut self.floats.chart.quests) {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if w == Win::Auction && (self.floats.house.open.take().is_some() || self.floats.house.history.take().is_some()) {
            self.cues.push(Cue::Ui(8));
            return true;
        }
        self.close_float(w);
        self.cues.push(Cue::Ui(8));
        true
    }

    /// A key named `name` for the group search, the factions or the masteries, in use
    /// or under the mouse: Tab the next order or category, the arrows the next one of
    /// the list, Enter what is done with it. True when it was one of its.
    pub fn floats_key(&mut self, name: &str) -> bool {
        if !self.floats_live() || self.floats.typing() || self.floats.ask.is_some() || self.mode != 0 {
            return false;
        }
        if self.loot_key(name) {
            return true;
        }
        let under = self.floats.pointer.and_then(|p| self.floats.at(p)).filter(|w| w.keys());
        let Some(w) = under.or(self.floats.keyed) else { return false };
        // Enter is the chat's unless the window was the last thing clicked
        let mine = self.floats.keyed == Some(w);
        let (down, along) = match name {
            "up" => (-1, 0),
            "down" => (1, 0),
            "left" | "`" | "~" => (0, -1),
            "right" | "tab" => (0, 1),
            "enter" | "e" if mine => (0, 0),
            _ => return false,
        };
        match w {
            Win::Options if (down, along) == (0, 0) => return false,
            Win::Options => self.floats.settings.step(if down != 0 { down } else { along }),
            Win::Mastery if along != 0 => {
                let to = (self.floats.mastery.tab as i32 + along).rem_euclid(5);
                self.floats.mastery.go(to as usize);
            }
            Win::Mastery if down != 0 => self.floats.mastery.step(down),
            Win::Mastery => {
                let may = self.floats.mastery.may(&self.cm);
                self.ask_mastery(if may[2] { Act::Unlearn } else { Act::Buy });
                return true;
            }
            Win::Auction if along != 0 => {
                let n = house::TABS.len() as i32;
                self.floats.house.go((self.floats.house.tab as i32 + along).rem_euclid(n) as usize);
            }
            Win::Auction if down != 0 => self.floats.house.next(down, &self.dump.bank),
            Win::Auction => {
                self.house_act(match self.floats.house.tab {
                    house::SELL => house::Do::PutUp,
                    _ if self.floats.house.lot().is_some() => house::Do::Bid,
                    house::BROWSE => house::Do::Search,
                    _ => house::Do::Again,
                });
                return true;
            }
            // the list that is down has them, else the drops go by
            Win::Drops if down != 0 && self.floats.drops.sift.open.is_some() => self.floats.drops.sift.step(down),
            Win::Drops if down != 0 => self.floats.drops.scroll(down),
            Win::Drops => {
                if along != 0 || !self.floats.drops.sift.take() {
                    return false;
                }
            }
            Win::Find if along != 0 => {
                let n = crate::floats::find::TABS.len() as i32;
                self.floats.find.go((self.floats.find.tab as i32 + along).rem_euclid(n) as usize);
            }
            Win::Find if down != 0 => self.floats.find.step(down),
            Win::Find => {
                self.find_act(crate::floats::find::Do::Waypoint);
                return true;
            }
            Win::Guilds => return self.guilds_key(down, along),
            Win::Craft if along != 0 => self.floats.craft.along(along),
            Win::Craft if down != 0 && !self.floats.craft.experiment() => self.floats.craft.step(down),
            Win::Craft if down != 0 => self.floats.craft.scroll(down),
            Win::Craft => return self.craft_enter(),
            Win::Finder => return self.grouper_key(down, along),
            Win::Factions if along != 0 => {
                let to = 1 - self.floats.standings.sort.min(1);
                self.floats.standings.sort_by(to);
            }
            Win::Factions if down != 0 => self.floats.standings.step(down),
            Win::Factions => {
                self.follow_chosen();
                return true;
            }
            _ if along != 0 => {
                let r = self.floats.people.entry(w).or_default();
                let n = crate::floats::roster::heads(w).len() as i32 + 1;
                let to = (r.sort as i32 + along).rem_euclid(n) as usize;
                r.sort_by(to);
            }
            _ if down != 0 => self.floats.people.entry(w).or_default().step(down),
            _ => {
                if self.floats.people.get(&w).is_some_and(|r| r.one().is_some()) {
                    self.do_deed(w, Deed::Invite);
                } else {
                    self.search_groups();
                }
                return true;
            }
        }
        self.cues.push(Cue::Ui(11));
        true
    }

    /// Ctrl+F over a window with a search: its line taken up.
    pub(super) fn floats_find(&mut self) -> bool {
        if !self.floats_live() {
            return false;
        }
        let w = self.floats.pointer.and_then(|p| self.floats.at(p));
        // (the group search's line is a level's)
        if w.is_none_or(|w| w == Win::Group || self.floats.field_of(w).is_none()) {
            return false;
        }
        if w == Some(Win::Auction) {
            self.house_find();
        } else {
            self.floats.type_in(w);
        }
        self.cues.push(Cue::Ui(11));
        true
    }

    /// J or L with the pointer on an item: marked junk, locked, or not.
    pub(super) fn floats_mark(&mut self, c: char) -> bool {
        if !self.floats_live() || self.floats.typing() {
            return false;
        }
        let mark = match c {
            'j' => Mark::Junk,
            'l' => Mark::Locked,
            _ => return false,
        };
        let hit = self.floats.pointer.and_then(|p| self.floats.hit(p));
        let Some(Act::Item(i) | Act::Slot(_, Some(i))) = hit.map(|h| h.act) else { return false };
        let Some(name) = self.dump.inventory.items.get(i).map(|it| it.item.name.clone()) else { return false };
        marks::toggle(&name, mark);
        self.cues.push(Cue::Ui(11));
        true
    }

    // ---- what they do -------------------------------------------------------

    pub(super) fn item_by_id(&self, id: u32) -> Option<usize> {
        self.dump.inventory.items.iter().position(|it| it.inv_index == id)
    }

    pub(super) fn may_use(&self, i: usize) -> bool {
        let pl = &self.dump.player;
        self.dump.inventory.items.get(i).is_some_and(|it| crate::inventory::can_use(it, pl.class, pl.race, pl.level))
    }

    /// An item used, put on or taken off, as the item menu's first row does it.
    pub(super) fn use_carried(&mut self, i: usize) {
        let Some(it) = self.dump.inventory.items.get(i) else { return };
        let (worn, wearable, usable) = (it.equip_slot != -1, crate::infotext::is_wearable(it), crate::infotext::is_usable(it));
        if wearable && !worn && !self.may_use(i) {
            let s = format!("You cannot wear {}.", it.item.name);
            self.add_chat(s, RED);
            self.cues.push(Cue::Ui(9));
            return;
        }
        if !(wearable || usable || worn) {
            self.cues.push(Cue::Ui(9));
            return;
        }
        self.cues.push(Cue::Ui(13));
        self.item_outs(vec![ItemOut::UseItem(i as i32, 0)]);
    }

    fn open_item_menu(&mut self, i: usize, at: [f32; 2]) {
        let Some(it) = self.dump.inventory.items.get(i) else { return };
        let worn = it.equip_slot != -1;
        let mut rows = Vec::new();
        if let Some(w) = self.taker().filter(|_| !worn) {
            let (all, some) = match w {
                Win::Merchant => ("Sell", "Sell Some..."),
                Win::Bank => ("Put in the Bank", "Put in Some..."),
                _ => ("Offer", "Offer Some..."),
            };
            rows.push((all, Do::Hand(false)));
            if it.quantity > 1 {
                rows.push((some, Do::Hand(true)));
            }
        }
        if worn {
            rows.push(("Take Off", Do::Use));
        } else if crate::infotext::is_wearable(it) {
            if self.may_use(i) {
                rows.push(("Put On", Do::Use));
            }
        } else if crate::infotext::is_usable(it) {
            rows.push(("Use", Do::Use));
        }
        if self.may_prepare(i) {
            rows.push(("Prepare", Do::Prepare));
        }
        const QUICK: [&str; 4] = ["Quick Slot 1", "Quick Slot 2", "Quick Slot 3", "Quick Slot 4"];
        for (n, word) in QUICK.into_iter().enumerate() {
            if crate::inventory::fits_quick_slot(it, n, self.gear.on) {
                rows.push((word, Do::Quick(n as i32)));
            }
        }
        if self.links_made() {
            rows.push(("Link in Chat", Do::Link));
        }
        let slot = i32::try_from(it.equip_slot).unwrap_or(-1);
        if worn && self.session.hide_look.offered && net::hidelook::shown(slot) {
            let hidden = self.session.hide_look.is_hidden(slot);
            rows.push((if hidden { "Show Look" } else { "Hide Look" }, Do::Look(!hidden)));
        }
        let mark = marks::of(&it.item.name);
        if !worn {
            rows.push((if mark == Some(Mark::Junk) { "Not Junk" } else { "Mark as Junk" }, Do::Junk));
        }
        rows.push((if mark == Some(Mark::Locked) { "Unlock" } else { "Lock" }, Do::Lock));
        if mark != Some(Mark::Locked) {
            rows.push(("Destroy", Do::Destroy));
        }
        self.floats.menu = Some(Menu { item: it.inv_index, at, rows });
        self.cues.push(Cue::Ui(11));
    }

    fn do_item(&mut self, id: u32, d: Do) {
        let Some(i) = self.item_by_id(id) else { return };
        let n = i as i32;
        self.cues.push(Cue::Ui(8));
        match d {
            Do::Hand(some) => self.hand_over(i, some),
            Do::Use => self.use_carried(i),
            Do::Prepare => self.ask_prepare(i, None),
            Do::Quick(s) => self.item_outs(vec![ItemOut::QuickSlot(n, s)]),
            Do::Link => {
                self.link_item(0, n);
            }
            Do::Look(hide) => self.item_outs(vec![ItemOut::HideLook(n, hide)]),
            Do::Junk | Do::Lock => {
                let name = self.dump.inventory.items[i].item.name.clone();
                marks::toggle(&name, if d == Do::Junk { Mark::Junk } else { Mark::Locked });
            }
            Do::Destroy => self.ask_destroy(i),
        }
    }

    fn ask_destroy(&mut self, i: usize) {
        let Some(it) = self.dump.inventory.items.get(i) else { return };
        if marks::locked(it) {
            return self.item_outs(vec![ItemOut::Locked(i as i32)]);
        }
        let (id, n) = (it.inv_index, it.quantity as i32);
        let mut answers = if n > 1 {
            vec![("Destroy One".to_string(), Answer::Destroy(id, 1)), (format!("Destroy All {n}"), Answer::Destroy(id, n))]
        } else {
            vec![("Destroy It".to_string(), Answer::Destroy(id, 1))]
        };
        answers.push(("Keep It".into(), Answer::Keep));
        self.floats.ask = Some(Ask { words: format!("Destroy {}? This cannot be undone.", it.item.name), answers });
        self.cues.push(Cue::Ui(13));
    }

    fn answer_ask(&mut self, a: Answer) {
        self.cues.push(Cue::Ui(8));
        match a {
            Answer::Keep => {}
            Answer::Sell(id, n) => self.sell_now(id, n),
            Answer::SellJunk => self.merchant_do(crate::merchant::MerchantOut::SellJunk),
            Answer::BuyWare(i, n) => self.buy_now(i, n),
            Answer::Trade(true) => {
                self.trade_agreed();
                if self.npcw.trade_state.with != u32::MAX {
                    self.floats.raise(Win::Trade);
                    self.adopt_trade();
                }
            }
            Answer::Trade(false) => self.trade_cancel(),
            Answer::ResetKeys => self.reset_keys(),
            Answer::Accept(item) => self.accept_setting(item),
            Answer::Assign(key, id) => {
                self.floats.loot.picked = None;
                self.loot_do(crate::loot::LootOut::Assign { key, id });
            }
            Answer::AbandonLoot => self.loot_do(crate::loot::LootOut::Abandon),
            Answer::Settings(yes) => {
                self.keep_settings(yes);
                self.settings_gone();
                self.floats.close(Win::Options);
            }
            Answer::Destroy(id, n) => {
                if let Some(i) = self.item_by_id(id) {
                    self.item_outs(vec![ItemOut::UseItemOn(i as i32, n)]);
                }
            }
            Answer::Deed(w, d, id) => self.deed_done(w, d, id),
            Answer::TurnDown(id) => self.guilds_turned_down(id),
            Answer::DropLine => self.quick_drop(),
            Answer::HidePetButtons => self.hide_pet_buttons(),
            Answer::Forget(id) => self.floats.craft.deeds.push(crate::floats::craft::Deed::Remove(id)),
            Answer::Scribe(id) => self.floats.craft.deeds.push(crate::floats::craft::Deed::Scribe(id)),
            Answer::Bid(..) | Answer::PutUp(..) => self.house_yes(a),
            Answer::Buy(id, all) => {
                let now = self.session.now() as i64;
                let m = if all { self.cm_wnd.buy_all(&mut self.cm, id, now) } else { self.cm.send02(id) };
                if let Some(m) = m {
                    self.session.send(&m);
                }
            }
            Answer::Unlearn(id) => {
                if let Some(m) = self.cm.send03(id) {
                    self.session.send(&m);
                }
            }
            Answer::DropQuest(i) => {
                let m = self.quests.send_remove(i as i32);
                self.session.send(&m);
            }
        }
    }

    /// An ability put on the first free slot of the bars, or taken off them.
    fn toggle_memorized(&mut self, id: i64) {
        let Some(a) = self.abilities.get(&id) else { return };
        let index = a.display_index;
        let slot = if a.valid != 0 {
            Some(a.slot)
        } else {
            (0..self.bar_slots()).find(|&s| self.gem_in_slot(s).is_none())
        };
        let Some(slot) = slot else {
            self.add_chat("Every slot on your bars is taken. Drag it onto the one it should replace.".to_string(), RED);
            self.cues.push(Cue::Ui(9));
            return;
        };
        self.cues.push(Cue::Ui(13));
        self.book_actions(vec![crate::spellbook::Out::Send0033(index, slot)]);
    }

    // ---- the windows of people ----------------------------------------------

    /// Who `w` lists, and what may be done to each.
    fn people_of(&self, w: Win, vui: &vi::ui::Vui) -> Vec<Line> {
        let word = |id: i32| vui.words.get(id, vui.language).to_string();
        let class = |c: i32| Cell(word(crate::auctionwnd::class_word(c)), 0);
        let level = |l: i32| Cell(if l > 0 { l.to_string() } else { String::new() }, i64::from(l));
        let me = self.dump.player.name.split_whitespace().next().unwrap_or("").to_lowercase();
        let own = |n: &str| n.split_whitespace().next().unwrap_or("").to_lowercase() == me;
        // someone in view may be asked into the group
        let near = |n: &str| self.may_invite() && self.player_by_name(n).is_some();
        match w {
            Win::Friends => self
                .buddies
                .map
                .values()
                .map(|b| {
                    let mut may = vec![Deed::Remove];
                    if b.online {
                        may.push(Deed::Message);
                        if near(&b.name) {
                            may.push(Deed::Invite);
                        }
                    }
                    Line { id: b.id as u32, name: b.name.clone(), here: b.online, cells: vec![level(b.level), class(b.class), Cell(b.world.clone(), 0)], may }
                })
                .collect(),
            Win::Ignore => self.ignore.list.iter().map(|i| Line { id: i.id, name: i.name.clone(), here: true, cells: Vec::new(), may: vec![Deed::Remove] }).collect(),
            Win::Guild => {
                use crate::guild::Cmds;
                let (g, mine) = (&self.guild, self.dump.player.id as i32);
                g.members
                    .values()
                    .map(|m| {
                        let mut may = Vec::new();
                        if !own(&m.name) {
                            if m.online {
                                may.push(Deed::Message);
                                if near(&m.name) {
                                    may.push(Deed::Invite);
                                }
                            }
                            for (d, no) in [(Deed::Promote, Cmds::can_promote(g, mine, m.id)), (Deed::Demote, Cmds::can_demote(g, mine, m.id)), (Deed::Remove, Cmds::can_kick(g, mine, m.id))] {
                                if no == 0 {
                                    may.push(d);
                                }
                            }
                        }
                        let rank = word([541, 540, 539, 538][m.rank.clamp(0, 3) as usize]);
                        Line { id: m.id as u32, name: m.name.clone(), here: m.online, cells: vec![level(m.level), class(m.class), Cell(rank, -i64::from(m.rank))], may }
                    })
                    .collect()
            }
            Win::Who => self
                .who
                .list
                .iter()
                .map(|e| {
                    let mut may = Vec::new();
                    if !own(&e.name) {
                        may.push(Deed::Message);
                        if self.may_invite() {
                            may.push(Deed::Invite);
                        }
                        if !self.buddies.map.values().any(|b| b.name.eq_ignore_ascii_case(&e.name)) {
                            may.push(Deed::Befriend);
                        }
                    }
                    let race = crate::racelabel::short(&e.name).unwrap_or_else(|| word(crate::auctionwnd::race_word(i32::from(e.race))));
                    Line { id: e.x1c, name: e.name.clone(), here: true, cells: vec![level(i32::from(e.level)), class(i32::from(e.class)), Cell(race, 0)], may }
                })
                .collect(),
            Win::Group => self
                .live
                .part
                .found
                .iter()
                .map(|e| {
                    let mut may = Vec::new();
                    if !own(&e.name) {
                        may.push(Deed::Message);
                        if self.may_invite() {
                            may.push(Deed::Invite);
                        }
                        if !self.buddies.map.values().any(|b| b.name.eq_ignore_ascii_case(&e.name)) {
                            may.push(Deed::Befriend);
                        }
                    }
                    let race = crate::racelabel::short(&e.name).unwrap_or_else(|| word(crate::auctionwnd::race_word(e.race)));
                    let its = crate::classlabel::short(&e.name).map_or_else(|| class(e.class), |s| Cell(s, 0));
                    Line { id: e.id, name: e.name.clone(), here: true, cells: vec![level(i32::from(e.level)), its, Cell(race, 0)], may }
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// A button of one of them: done at once, or asked first where it cannot be
    /// undone.
    fn do_deed(&mut self, w: Win, d: Deed) {
        let one = self.floats.people.get(&w).and_then(|r| r.one()).filter(|l| l.may.contains(&d)).cloned();
        if d.needs_one() && one.is_none() {
            return;
        }
        let (id, name) = one.map_or((0, String::new()), |l| (l.id, l.name));
        self.cues.push(Cue::Ui(13));
        let ask = |p: &mut Play, words: String, yes: &str| {
            p.floats.ask = Some(Ask { words, answers: vec![(yes.into(), Answer::Deed(w, d, id)), ("Never Mind".into(), Answer::Keep)] });
        };
        match (w, d) {
            (_, Deed::Message) => self.tell_to(&name),
            (Win::Who | Win::Group, Deed::Invite) => self.invite_to_group(id, &name),
            (_, Deed::Invite) => {
                if let Some(id) = self.player_by_name(&name) {
                    self.invite_entity(id);
                }
            }
            (_, Deed::Befriend) => self.befriend(&name),
            (Win::Friends, Deed::Remove) => ask(self, format!("Take {name} off your friends?"), "Remove"),
            (Win::Ignore, Deed::Remove) => self.deed_done(w, d, id),
            (Win::Guild, Deed::Remove) => ask(self, format!("Kick {name} out of the guild?"), "Kick"),
            (Win::Guild, Deed::Promote) => ask(self, format!("Promote {name}?"), "Promote"),
            (Win::Guild, Deed::Demote) => ask(self, format!("Demote {name}?"), "Demote"),
            // the name typed in, as the menu's own rows have it
            (Win::Friends, Deed::Add) => self.open_edit(0x0B04_0000, 24, 86, true),
            (Win::Ignore, Deed::Add) => self.open_edit(0x0B05_3001, 24, 67, true),
            (Win::Guild, Deed::Recruit) => self.guild_action(0x0B05_1000, 0),
            (Win::Guild, Deed::Find) => self.open_guilds(false),
            (Win::Guild, Deed::Applicants) => self.open_guilds(true),
            (_, Deed::Finder) => {
                self.finder_popup();
            }
            (Win::Who, Deed::Refresh) => {
                let req = if self.search_mode {
                    self.who.pending = true;
                    crate::playersearch::search_levels(self.dump.player.level as i32)
                } else {
                    self.who.open()
                };
                self.session.send(&req);
            }
            _ => {}
        }
    }

    fn deed_done(&mut self, w: Win, d: Deed, id: u32) {
        use crate::guild::Cmds;
        let m = match (w, d) {
            (Win::Friends, Deed::Remove) => self.buddies.map.keys().position(|&k| k as u32 == id).and_then(|n| self.buddies.remove(n as i32)),
            (Win::Ignore, Deed::Remove) => Some(crate::social::Ignore::remove_id(id)),
            (Win::Guild, Deed::Promote) => Some(Cmds::member_op(4, id as i32)),
            (Win::Guild, Deed::Demote) => Some(Cmds::member_op(5, id as i32)),
            (Win::Guild, Deed::Remove) => Some(Cmds::member_op(6, id as i32)),
            _ => None,
        };
        if let Some(m) = m {
            self.session.send(&m);
        }
    }

    /// How many slots the bars have.
    fn bar_slots(&self) -> i64 {
        i64::from(self.pc_slot_capacity().unwrap_or_else(|| self.ability_bars() * 5))
    }

    /// Whether what is on the bars may be moved or taken off: said, when they are locked.
    pub(crate) fn bars_open(&mut self) -> bool {
        let locked = crate::settings::bars_locked();
        if locked {
            self.cues.push(Cue::Ui(8));
            let line = if crate::settings::pc_mode() {
                "Your hotbars are locked: you can add or replace gems, but not move or remove them."
            } else {
                "Your hotbars are locked: new gems can go on empty slots, but nothing can be moved or removed."
            };
            self.add_chat(line.into(), [1.0, 0.25, 0.25, 1.0]);
        }
        !locked
    }

    /// Whether slot `slot` takes ability `id`, or a macro: locked, the bars take what is
    /// not on them yet, on an empty slot; in Stone in another's place too, which goes on the
    /// pointer as it does unlocked. In Stone an ability on a row that is not shown
    /// (`pc_action_rows`) is not on them: the player sees it nowhere.
    pub(crate) fn bars_take(&mut self, id: Option<i64>, slot: i64) -> bool {
        let shown = if crate::settings::pc_mode() { self.bar_slots() } else { i64::MAX };
        let on = id.and_then(|id| self.abilities.get(&id)).filter(|a| a.valid != 0 && a.slot < shown).map(|a| (a.name.clone(), a.slot));
        let empty = self.gem_in_slot(slot).is_none() && self.macro_gems.get(slot).is_none();
        if on.is_none() && (empty || crate::settings::pc_mode()) {
            return true;
        }
        if let Some((name, s)) = on && s != slot && crate::settings::pc_mode() && crate::settings::bars_locked() {
            self.cues.push(Cue::Ui(8));
            self.add_chat(format!("{name} is already on bar {}, slot {}. Unlock your hotbars to move it.", s / 10 + 1, s % 10 + 1), RED);
            return false;
        }
        self.bars_open()
    }

    /// An ability put on slot `slot`, where another is in its place: one on the
    /// bars already changes places with it, else that one goes on the pointer.
    fn bind_ability(&mut self, id: i64, slot: i64) {
        if !self.bars_take(Some(id), slot) {
            return;
        }
        let Some(a) = self.abilities.get(&id) else { return };
        let (index, from) = (a.display_index, (a.valid != 0).then_some(a.slot));
        self.cues.push(Cue::Ui(13));
        match from {
            Some(s) if s == slot => {}
            Some(_) => self.move_gem_to(id, slot),
            None if self.gem_from_book(id, slot) => {}
            None => self.book_actions(vec![crate::spellbook::Out::Send0033(index, slot)]),
        }
    }

    /// What was carried let go at frame point `f`.
    fn put_down(&mut self, c: Carry, f: [f32; 2]) {
        let size = self.hud_size;
        let hit = self.floats.hit(f);
        let window = render::ui::window_from_frame(size, f);
        let id = match c {
            Carry::Ability(id) => {
                let Some(a) = self.abilities.get(&id) else { return };
                let from = a.display_index;
                match hit.map(|h| h.act) {
                    // by level: no place of its own to be moved to
                    Some(Act::Ability(other)) if other != id && self.floats.book.tab == 0 && crate::settings::ability_sort() != crate::abilitysort::Sort::Own => {
                        self.add_chat("Set the button beside the search back to Sort to move your abilities.".into(), [1.0; 4]);
                    }
                    // among the others: its place in the list
                    Some(Act::Ability(other)) if other != id && self.floats.book.tab == 0 && !self.floats.book.field.on() => {
                        if let Some(to) = self.abilities.get(&other).map(|o| o.display_index) {
                            self.cues.push(Cue::Ui(11));
                            self.book_actions(vec![crate::spellbook::Out::Send003A(from, to)]);
                        }
                    }
                    Some(_) => {}
                    None => {
                        let Some(slot) = self.pc_gem_at(window, size) else { return };
                        self.bind_ability(id, slot);
                    }
                }
                return;
            }
            Carry::Item(id) => id,
            Carry::Line => {
                let slot = if hit.is_none() { self.pc_gem_at(window, size) } else { None };
                return self.quick_dropped(slot);
            }
            Carry::Recipe(from) => {
                if let Some(Act::Craft(crate::floats::craft::Do::One(to) | crate::floats::craft::Do::Star(to))) = hit.map(|h| h.act) {
                    self.craft_moved(from, to);
                }
                return;
            }
            Carry::Part(id) => {
                // let go over what it came from it is as it was
                let on = hit.is_some_and(|h| h.win == Some(Win::Craft) && !matches!(h.act, Act::Craft(crate::floats::craft::Do::Put(_))));
                if let Some(i) = self.item_by_id(id).filter(|_| on) {
                    self.craft_put(i);
                }
                return;
            }
            Carry::Corpse(k) => {
                if hit.is_some_and(|h| h.win == Some(Win::Bags)) {
                    self.floats.loot.picked = Some(k);
                    self.loot_act(crate::floats::loot::Do::Take(k));
                }
                return;
            }
            // a ware into the bags is bought, what is in the bank taken out
            Carry::Ware(i) => {
                if hit.is_some_and(|h| h.win == Some(Win::Bags)) {
                    let stack = self.npcw.shop.wares.items.get(i).is_some_and(|it| it.item.max_stack > 1);
                    self.buy(i, stack);
                }
                return;
            }
            Carry::Kept(id) => {
                if hit.is_some_and(|h| h.win == Some(Win::Bags))
                    && let Some(i) = self.kept(id)
                {
                    self.take_out(i, self.shift);
                }
                return;
            }
        };
        let Some(i) = self.item_by_id(id) else { return };
        let it = &self.dump.inventory.items[i];
        let worn = it.equip_slot != -1;
        if let Some(h) = hit {
            match (h.win, h.act) {
                (Some(Win::Craft), _) if !worn => self.craft_put(i),
                (Some(w), _) if w.by_bags() && !worn => {
                    self.floats.raise(w);
                    self.hand_over(i, self.shift);
                }
                (_, Act::Slot(n, _)) if !worn => {
                    if doll::takes(n as usize, it) {
                        self.use_carried(i);
                    } else {
                        let s = format!("{} does not go there.", it.item.name);
                        self.add_chat(s, RED);
                        self.cues.push(Cue::Ui(9));
                    }
                }
                (Some(Win::Character), _) if !worn && doll::PLACES.iter().enumerate().any(|(n, _)| doll::takes(n, it)) => self.use_carried(i),
                (Some(Win::Bags), _) if worn => self.use_carried(i),
                (Some(Win::Bags), act @ (Act::Item(_) | Act::Cell)) => {
                    let to = match act {
                        Act::Item(to) => to,
                        _ => self.dump.inventory.items.len() - 1,
                    };
                    if to == i {
                        return;
                    }
                    if crate::settings::bag_sort() != crate::bags::Sort::Pack || self.floats.bags.field.on() || self.floats.bags.sorting.kind != Default::default() {
                        self.add_chat("Things are moved about in Pack Order, with all of them shown.".to_string(), RED);
                        self.cues.push(Cue::Ui(9));
                        return;
                    }
                    self.cues.push(Cue::Ui(11));
                    self.item_outs(vec![ItemOut::Swap(i as i32, to as i32)]);
                }
                _ => {}
            }
            return;
        }
        if self.dropped_on_sets(i, f, size) {
            return;
        }
        let it = &self.dump.inventory.items[i];
        // an item quick slot
        let local = crate::hudlayout::local_point(crate::hudlayout::Piece::UtilityBars, f, crate::hudlayout::Beyond::of(size));
        if let Some(slot) = self.hud_menus.item_slot_at(local) {
            let four = crate::itemquickbar::SLOTS as i32;
            if crate::inventory::fits_quick_slot(it, (slot % four) as usize, self.gear.on) {
                self.cues.push(Cue::Ui(13));
                self.item_outs(vec![ItemOut::QuickSlot(i as i32, slot)]);
            } else {
                let s = format!("{} does not go in that slot.", it.item.name);
                self.add_chat(s, RED);
                self.cues.push(Cue::Ui(9));
            }
            return;
        }
        // the chat: said in it
        let at = (f64::from(window[0]), f64::from(window[1]));
        if self.wnd_chat.as_ref().is_some_and(|w| w.contains(Self::chat_point(at, size))) {
            self.link_item(0, i as i32);
            return;
        }
        // on the world, not on a piece of the HUD
        let over = crate::hudlayout::drawn_all().iter().any(|&(p, r)| !p.clicks_through() && crate::floats::has(r, f));
        if !over && !worn {
            self.ask_destroy(i);
        }
    }

    // ---- the frame ----------------------------------------------------------

    /// The player's own body for the character window (`portrait`), while it is up.
    pub(super) fn frame_doll(&mut self, lib: &esf::Library, g: &mut super::Gpu, now: i64, step: bool) {
        self.adopt_map();
        if let Some(ui) = g.renderer.ui.as_mut().filter(|_| self.map.stone.on) {
            self.map.stone.ready(ui, g.device);
        }
        if !self.floats.is_open(Win::Character) || !self.floats_shown() {
            if !self.floats.is_open(Win::Character) {
                self.floats.portrait.rest();
            }
            return;
        }
        let me = self.self_id32();
        let Some(e) = self.entities.slots.iter().flatten().find(|e| Some(e.id) == me) else { return };
        let Some(c) = e.creature.as_ref() else { return };
        let race = super::race_look_of(e, true).map(|l| (*l).clone());
        let w = Wearing { key: (e.drawn_model, super::look_of(c), race, c.items), cape: super::cape_of(&self.session, e) };
        let turn = self.floats.doll.turn;
        self.floats.portrait.frame(lib, g, w, turn, now, step);
    }

    /// The items linked in the chat that are up (`itemlink`): each the card its like has in
    /// the bags, with what it would give and take against what is worn, until it is closed.
    fn draw_linked(&mut self, vui: &vi::ui::Vui, r: &mut UiRaster) {
        use crate::hudlayout::Piece;
        if std::mem::take(&mut self.links.stone.closed) {
            self.cues.push(Cue::Ui(8));
        }
        self.links.tidy_cards();
        self.links.stone.on = false;
        if !crate::settings::pc_mode() || !self.links.is_open() || !(self.talking() || matches!(self.mode, 0 | 2 | 33 | 38)) || self.map.open || self.search.open || crate::hideui::hidden() || self.loading.up() || self.cutscene.active() {
            return;
        }
        let Some(mut c) = Canvas::new(r) else { return };
        let screen = c.screen();
        let pointer = self.extras.pointer;
        let drawn = crate::hudlayout::drawn_all();
        let chats: Vec<[f32; 4]> = drawn.iter().filter(|d| d.0.is_chat()).map(|d| d.1).collect();
        let bars: Vec<[f32; 4]> = drawn.iter().filter(|d| matches!(d.0, Piece::SpellBars | Piece::QuickMenus | Piece::UtilityBars | Piece::EquipmentBar)).map(|d| d.1).collect();
        let mut stone = std::mem::take(&mut self.links.stone);
        (stone.on, stone.screen) = (true, screen);
        let slots = self.links.slots();
        for (n, &s) in slots.iter().enumerate() {
            let Some((name, item, gone)) = self.links.of_slot(s) else { continue };
            let tip = match item {
                Some(it) => {
                    // whoever wears it, it is not on the player
                    let it = net::dump::NetItem { equip_slot: -1, ..it.clone() };
                    Tip { icon: crate::inventory::item_icon(&it, net::session::EXPANSION_FLAGS), title: it.item.name.clone(), ink: GOLD, lines: self.lines_of(vui, &it), foot: "Drag to move, Escape to close" }
                }
                None => Tip { title: name.to_string(), ink: GOLD, lines: vec![(if gone { "This link has expired." } else { "Asking about it..." }.to_string(), DIM)], ..Default::default() },
            };
            let tall = screen[3] - screen[1] - 8.0;
            let laid = lay_tip(&c, &tip, tall, stone.card[s].top, true);
            let foot = if laid.over > 0 { "Turn the wheel for more, Escape to close" } else { tip.foot };
            let tip = Tip { foot, ..tip };
            let size = [TIP_W, laid.h];
            let from = *stone.from[s].get_or_insert_with(|| pointer.unwrap_or([f32::NAN; 2]));
            let from = Some(from).filter(|p| chats.iter().any(|&r| crate::floats::has(r, *p)));
            let at = stone.at[s].unwrap_or_else(|| {
                let chat = chats.iter().copied().find(|&r| from.is_some_and(|p| crate::floats::has(r, p))).or(crate::hudlayout::drawn(Piece::Chat));
                let others: Vec<[f32; 4]> = slots.iter().filter(|&&o| o != s).map(|&o| stone.card[o].rect).filter(|r| r[2] > r[0]).collect();
                crate::itemlink::place(size, chat, from, &bars, &others, screen)
            });
            if item.is_some() || gone {
                stone.at[s] = Some(at);
            }
            let [x, y] = crate::itemlink::kept(at, size, screen);
            paint_tip(&mut c, &tip, &laid, x, y);
            let close = [x + TIP_W - 19.5, y + 8.0, x + TIP_W - 8.0, y + 19.5];
            let front = |p: [f32; 2]| !self.floats.covers(p) && !slots[n + 1..].iter().any(|&o| crate::floats::has(stone.card[o].rect, p));
            let lit = pointer.is_some_and(|p| crate::floats::has(close, p) && front(p));
            crate::floats::pane::cross(&mut c, close, 1.0, lit);
            let top = stone.card[s].top.min(laid.over);
            stone.card[s] = crate::itemlink::Card { rect: [x, y, x + TIP_W, y + size[1]], close, top, most: laid.over };
        }
        self.links.stone = stone;
    }

    /// What is said of the thing under the pointer.
    pub(super) fn float_tip(&self, vui: &vi::ui::Vui, hit: Option<crate::floats::Hit>) -> Option<Tip> {
        let pl = &self.dump.player;
        // an item with all its numbers, what is said first over them
        let told = |it: &net::dump::NetItem, said: Option<(String, [f32; 4])>, mine: bool, foot: &'static str| -> Tip {
            let ware = matches!(hit.map(|h| h.act), Some(Act::Ware(_)));
            let lines = said.into_iter().chain(self.lines_told(vui, it, mine, ware)).collect();
            Tip { icon: crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS), title: it.item.name.clone(), ink: GOLD, lines, foot }
        };
        let item = |i: usize, carried: bool| {
            let it = self.dump.inventory.items.get(i)?;
            let tunar = crate::extras::shelf::thousands;
            let (said, foot) = match self.taker().filter(|_| carried) {
                Some(Win::Merchant) => {
                    let each = i64::from(crate::merchant::sell_price(it, self.npcw.shop.sell_rate));
                    let s = if it.quantity > 1 { format!("Sells for {} tunar, {} each", tunar(each * it.quantity), tunar(each)) } else { format!("Sells for {} tunar", tunar(each)) };
                    (Some((s, GOLD)), "Right-click to sell")
                }
                Some(Win::Bank) => (None, "Right-click to put in the bank"),
                Some(_) => (None, "Right-click to offer"),
                None if it.equip_slot != -1 => (None, "Right-click to take off"),
                None if crate::infotext::is_wearable(it) => (None, "Right-click to put on"),
                None if crate::infotext::is_usable(it) => (None, "Right-click to use"),
                None => (None, "Click for more"),
            };
            Some(told(it, said, true, foot))
        };
        match hit?.act {
            Act::Item(i) => item(i, true),
            Act::Slot(_, Some(i)) => item(i, false),
            Act::Ware(i) => {
                let it = self.npcw.shop.wares.items.get(i)?;
                let cost = i64::from(crate::merchant::merchant_price(it, self.npcw.shop.buy_rate));
                let s = format!("{} tunar", crate::extras::shelf::thousands(cost));
                let ink = if cost > pl.p34 { [1.0, 0.45, 0.38, 1.0] } else { GOLD };
                Some(told(it, Some((s, ink)), false, if it.item.max_stack > 1 { "Right-click buys one, click for more" } else { "Right-click to buy" }))
            }
            Act::Loot(crate::floats::loot::Do::Take(k)) => {
                use crate::floats::loot::Keep;
                let it = self.npcw.corpse.as_ref()?.items.iter().find(|i| i.inv_index == k)?;
                let foot = match crate::floats::loot::keep(&self.dump.inventory, crate::inventory::pack_cap(), it) {
                    Keep::Full => "No room in your bags",
                    Keep::Have => "You already have one",
                    Keep::Stack => "Your stack is full",
                    Keep::Free if self.npcw.loot.ml.on() => "Click to pick it, again to take it",
                    Keep::Free => "Click to take it",
                };
                Some(told(it, None, false, foot))
            }
            // (their names are on them where there is room)
            Act::Kind(k) => Some(Tip { title: k.name().to_string(), ink: GOLD, lines: vec![(k.about().to_string(), WHITE)], ..Default::default() }),
            Act::Worth => {
                Some(Tip { title: "Shop Prices".to_string(), ink: GOLD, lines: vec![(crate::floats::worth::about().to_string(), WHITE)], ..Default::default() })
            }
            Act::Vault(i) => {
                let it = self.dump.bank.items.items.get(i)?;
                Some(told(it, None, true, "Right-click to take out"))
            }
            Act::Swap(crate::floats::swap::Do::Mine(i)) => {
                let it = &self.npcw.trade_state.mine.get(i)?.item;
                Some(told(it, None, true, "Click to take it back"))
            }
            Act::Swap(crate::floats::swap::Do::Theirs(i)) => {
                let it = &self.npcw.trade_state.theirs.get(i)?.item;
                Some(told(it, None, false, ""))
            }
            Act::Mod(n) => {
                let mods = self.combat_mods();
                let mut lines = Vec::new();
                let mut from = |name: &str, v: i32| {
                    if v != 0 {
                        lines.push((format!("{} {name}", crate::extras::mods::signed(v)), if v > 0 { crate::skin::paint::FRIEND } else { super::findplay::TAKES }));
                    }
                };
                from("from class masteries", mods.masteries[n]);
                for (name, m) in &mods.spells {
                    from(&format!("from {name}"), m[n]);
                }
                if lines.is_empty() {
                    lines.push(("None yet. Some class masteries and buffs give it.".to_string(), WHITE));
                }
                lines.push((String::new(), WHITE));
                let by = mods.of(n);
                let levels = format!("{} level{} {}", by.abs(), if by.abs() == 1 { "" } else { "s" }, if by < 0 { "higher" } else { "lower" });
                lines.push((match (n, by) {
                    (0, 0) => "Each point makes your hits land as if the monster were a level lower.".to_string(),
                    (_, 0) => "Each point makes monsters hit you as if they were a level lower.".to_string(),
                    (0, _) => format!("Your hits land as if the monster were {levels}."),
                    _ => format!("Monsters hit you as if they were {levels}."),
                }, DIM));
                // what it comes to, with all else that counts, where the server says
                let f = &self.session.stat_figures;
                let (range, whose) = if n == 0 { (f.ranged.or(f.melee), "You hit for") } else { (f.defence, "They hit for") };
                if let Some(r) = range {
                    lines.push((String::new(), WHITE));
                    lines.push((format!("{whose}: {}", crate::statwnd::range(r)), WHITE));
                    lines.push(((if n == 0 { "With your gear and buffs, on a monster of your own level." } else { "Through your gear and buffs, from a monster of your own level." }).to_string(), DIM));
                }
                Some(Tip { title: if n == 0 { "Offense Mod" } else { "Defense Mod" }.to_string(), ink: GOLD, lines, foot: "", ..Default::default() })
            }
            Act::Slot(n, None) => Some(Tip { title: doll::PLACES.get(n as usize)?.name.to_string(), ink: WHITE, lines: vec![("Nothing worn here".to_string(), DIM)], foot: "Drag something here to put it on", ..Default::default() }),
            Act::Track(i) => {
                let q = self.session.quest_progress.get(i)?;
                let on = self.quests.untracked.tracked(&q.name);
                let (said, foot) = if on { ("On your quest scroll", "Click to take it off") } else { ("Not on your quest scroll", "Click to put it on") };
                Some(Tip { title: q.name.clone(), ink: GOLD, lines: vec![(said.to_string(), DIM)], foot, ..Default::default() })
            }
            Act::Ability(id) => {
                let a = self.abilities.get(&id)?;
                let mut lines = crate::floats::book::facts(vui, a, None);
                if let Some(w) = crate::floats::book::place(a) {
                    lines.push((w, GOLD));
                }
                if !a.desc.is_empty() {
                    lines.push((String::new(), WHITE));
                    lines.push((a.desc.clone(), WHITE));
                }
                let foot = if a.valid != 0 { "Click to move, right-click to take off" } else { "Click to choose a slot, or drag it to one" };
                Some(Tip { title: a.name.clone(), ink: GOLD, lines, foot, ..Default::default() })
            }
            Act::House(d) => self.house_tip(vui, d),
            Act::Drops(d) => self.drops_tip(vui, d),
            Act::Chart(d) => self.chart_tip(d),
            Act::Xp(d) => self.xp_tip(d),
            Act::Find(d) => self.find_tip(vui, d),
            Act::Train(d) => self.train_tip(vui, d),
            Act::Finder(d) => self.grouper_tip(d),
            Act::Quick(d) => self.quick_tip(d),
            Act::Craft(d) => self.craft_tip(vui, d),
            // where someone the group search found is
            Act::Person(n) if self.floats.pointer.and_then(|p| self.floats.at(p)) == Some(Win::Group) => {
                let l = self.floats.people.get(&Win::Group)?.lines.get(n)?;
                let at = self.floats.groups.places.iter().find(|p| p.0 == l.id)?;
                Some(Tip { title: l.name.clone(), ink: GOLD, lines: vec![(at.1.clone(), WHITE)], foot: "Right-click for more", ..Default::default() })
            }
            _ => None,
        }
    }

    /// The pop-ups, over the HUD and under what floats over everything.
    pub(super) fn draw_floats(&mut self, vui: &vi::ui::Vui, r: &mut UiRaster, now: i64) {
        #[cfg(test)]
        if let Some(p) = self.extras.float_at {
            self.floats.pointer = Some(p);
        }
        self.floats.hits.clear();
        self.floats.shown.clear();
        // the items linked in the chat, under the windows
        self.draw_linked(vui, r);
        if !self.floats_shown() {
            (self.floats.menu, self.floats.picker, self.floats.carry, self.floats.hold) = (None, None, None, None);
            self.chart_drawn(None, None);
            return;
        }
        let live = self.floats_live();
        let ctx = self.expand_context();
        let shield = self.floats.menu.is_some() || self.floats.picker.is_some() || self.floats.asking() || self.floats.hold.is_some_and(|h| !matches!(h.act, Act::Turn));
        let tex = self.floats.portrait.texture();
        let mods = if self.floats.is_open(Win::Character) { self.combat_mods() } else { Default::default() };
        let mods = [mods.of(0), mods.of(1)];
        let titles: Vec<String> = self.quests.titles.iter().map(|t| String::from_utf16_lossy(t)).collect();
        let lists: std::collections::BTreeMap<Win, Vec<Line>> = self.floats.open.iter().filter(|w| w.lists_people()).map(|&w| (w, self.people_of(w, vui))).collect();
        let names = if self.floats.is_open(Win::Group) || self.floats.is_open(Win::Auction) || self.floats.is_open(Win::Finder) { self.group_names(vui) } else { Default::default() };
        let kinds = if self.floats.is_open(Win::Auction) { self.house_kinds(vui) } else { Default::default() };
        let (banker, clock) = (self.banker_near().is_some(), self.session.now() as i64);
        let standing = self.session.group_reg.map(|g| [g.registered, g.invites_open]);
        let tabs: Vec<String> = [1653, 1654, 1655, 511, 1656].iter().enumerate().map(|(n, &id)| crate::floats::mastery::named(vui.words.get(id, vui.language), n)).collect();
        self.run_settings(vui, r);
        let (sections, binds, about) = if self.floats.is_open(Win::Options) { (self.settings_shown(vui), self.binds_shown(vui), self.settings_note(vui)) } else { Default::default() };
        let waiting = self.options_wnd.waiting_pop();
        let (me, region) = (self.me(), if self.floats.is_open(Win::Drops) { self.region_here() } else { "" });
        let menu = if self.floats.is_open(Win::Options) && (self.floats.settings.in_menu || self.floats.settings.field.on()) {
            let rows = self.escape_rows(vui);
            self.floats.settings.set_menu(rows);
            self.floats.settings.menu_shown()
        } else {
            Vec::new()
        };
        let lent: Vec<u32> = if self.floats.is_open(Win::Trade) { self.npcw.trade_state.mine.iter().map(|o| o.item.inv_index).filter(|&id| crate::inventory::find(&self.npcw.trade_state.inv, id).is_none()).collect() } else { Vec::new() };
        let places: Vec<(String, bool, bool)> = if self.floats.is_open(Win::Map) && self.floats.chart.places { self.chart_places() } else { Vec::new() };
        let filters = self.map.has_quest_list().then(crate::floats::chart::filters);
        let lines = if self.floats.is_open(Win::Quick) {
            crate::floats::quick::tabs(&self.quick.sets, &|label, line| String::from_utf16_lossy(&crate::quickchat::gem_name(vui, label, line)), &self.floats.quick.mine)
        } else {
            Vec::new()
        };
        let chat = if self.floats.is_open(Win::Chat) { (self.chat_opts_name(), crate::floats::chatopts::Row::ALL.map(|r| self.chat_opts_line(r)).to_vec(), self.chat_opts_changed()) } else { Default::default() };
        let mut sheet = None;
        let mut fl = std::mem::take(&mut self.floats);
        let Some(mut c) = Canvas::new(r) else {
            self.floats = fl;
            return;
        };
        let screen = c.screen();
        if fl.is_open(Win::Bags) {
            let s = fl.lay(Win::Bags, Some(bags::room(&self.dump.inventory)), screen);
            fl.bags_at = Some(s.rect);
        }
        for w in fl.open.clone() {
            let inside = match w {
                Win::Bags => Some(bags::room(&self.dump.inventory)),
                Win::Quests => Some(fl.quests.room()),
                Win::Loot => Some(fl.loot.room(self.npcw.loot.ml.on())),
                Win::Group => Some([444.0, crate::floats::group::Groups::room([&names[0], &names[1]], standing.is_some())]),
                _ => None,
            };
            let s = fl.lay(w, inside, screen);
            fl.shown.push(s);
        }
        let under = fl.pointer.filter(|_| live).and_then(|p| fl.at(p));
        let held = match fl.carry {
            Some(Carry::Item(id) | Carry::Kept(id)) => Some(id),
            _ => None,
        };
        let pl = &self.dump.player;
        let things = bags::Things { inv: &self.dump.inventory, flags: net::session::EXPANSION_FLAGS, class: pl.class, race: pl.race, level: pl.level, held: held.filter(|_| matches!(fl.carry, Some(Carry::Item(_)))), lent: &lent, now };
        let front = fl.open.last().copied();
        let shown: Vec<Shown> = fl.shown.clone();
        for s in shown {
            let w = s.win;
            let p = fl.pointer.filter(|_| under == Some(w) && (!shield || fl.carry.is_some_and(|c| !matches!(c, Carry::Ability(_)))));
            let note = match w {
                Win::Quests => format!("{} of 8", titles.len()),
                Win::Group if lists[&w].is_empty() => String::new(),
                Win::Group => format!("{} found", lists[&w].len()),
                Win::Bank => fl.vault.name.clone(),
                Win::Chat => chat.0.clone(),
                Win::Guilds if fl.guilds.tab == 0 && !self.guild_list.data.guilds.is_empty() => format!("{} looking", self.guild_list.data.guilds.len()),
                w if w.people() => {
                    let v = &lists[&w];
                    match w {
                        Win::Friends | Win::Guild => format!("{} of {} on", v.iter().filter(|l| l.here).count(), v.len()),
                        _ => v.len().to_string(),
                    }
                }
                _ => String::new(),
            };
            if w == Win::Group {
                fl.people.entry(w).or_default().without = if self.session.group_finder { Vec::new() } else { vec![Deed::Finder] };
            }
            if w == Win::Guild {
                // someone in no guild has only a guild to find; an officer, who has applied
                let (offered, member) = (self.session.guild_list, self.guild.in_guild);
                let mut without = Vec::new();
                if !offered || member {
                    without.push(Deed::Find);
                }
                if offered && !member {
                    without.extend([Deed::Message, Deed::Invite, Deed::Promote, Deed::Demote, Deed::Remove, Deed::Recruit]);
                }
                let r = fl.people.entry(w).or_default();
                r.without = without;
                r.applied = (offered && self.guild_officer()).then(|| self.guild_list.data.applicants.len());
            }
            let mut hits = std::mem::take(&mut fl.hits);
            {
                let title = match w {
                    Win::Merchant if !fl.shop.name.is_empty() => fl.shop.name.clone(),
                    Win::Trade => format!("Trade with {}", self.trade_name()),
                    Win::Loot if !fl.loot.name.is_empty() => fl.loot.name.clone(),
                    Win::Drops => self.mobwnd.said().map_or_else(String::new, |s| s.0.to_string()),
                    Win::Chess if self.chess.wnd.ranked().is_some() => "Chess Leaderboard".to_string(),
                    Win::Chess if !self.chess.wnd.table.name.trim().is_empty() => self.chess.wnd.table.name.trim().to_string(),
                    Win::Map if !self.map.stone.said.title.is_empty() => self.map.stone.said.title.clone(),
                    w => w.title().to_string(),
                };
                let mut pane = Pane::window(&mut c, &mut hits, s, &title, &note, front == Some(w), p);
                match w {
                    Win::Bags => fl.bags.draw(&mut pane, &things, pl.p34),
                    Win::Character => {
                        let what = format!("Level {} {}", ctx.level, ctx.class_name);
                        doll::draw(&mut pane, &things, &ctx.player_name, what.trim(), &self.stats, mods, &doll::Body { tex });
                    }
                    Win::Abilities => fl.book.draw(&mut pane, &self.abilities, pl.level, fl.carry, now),
                    w if w.people() => {
                        let empty = match w {
                            Win::Friends => "No friends yet",
                            Win::Ignore => "No one ignored",
                            Win::Guild => "You are not in a guild",
                            _ if self.who.pending => "Asking who is about...",
                            _ => "No one found",
                        };
                        let above = if w == Win::Guild { self.guild.motd.trim() } else { "" };
                        fl.people.entry(w).or_default().draw(&mut pane, w, lists[&w].clone(), empty, above, now);
                    }
                    Win::Quests => fl.quests.draw(&mut pane, &titles, &self.session.quest_progress, &|n| self.quests.untracked.tracked(n)),
                    Win::Group => {
                        let busy = self.live.part.busy;
                        let said = crate::floats::group::Said { names: [&names[0], &names[1]], busy, standing, now };
                        const SIDE: f32 = crate::floats::group::SIDE;
                        let (w0, h0) = (pane.w, pane.h);
                        fl.groups.draw(&mut pane.part([0.0, 0.0, SIDE, h0]), &said);
                        let empty = fl.groups.empty(busy);
                        let mut list = pane.part([SIDE + 9.0, 0.0, w0 - SIDE - 9.0, h0]);
                        fl.people.entry(w).or_default().draw(&mut list, w, lists[&w].clone(), empty, "", now);
                    }
                    Win::Auction => {
                        let icon = |i: &net::dump::NetItem| crate::inventory::item_icon(i, net::session::EXPANSION_FLAGS);
                        let can_use = |i: &net::dump::NetItem| crate::inventory::can_use(i, pl.class, pl.race, pl.level);
                        let chosen = fl.house.item.and_then(|id| self.dump.bank.items.items.iter().find(|i| i.inv_index == id)).map(|i| i.item.name.as_str());
                        let said = house::Said {
                            names: [&names[0], &names[1]],
                            kinds: [&kinds[0], &kinds[1]],
                            bank: &self.dump.bank,
                            tunar: pl.p38,
                            me: (pl.id, pl.name.split_whitespace().next().unwrap_or("")),
                            can_use: &can_use,
                            icon: &icon,
                            busy: matches!(self.bank.state, 3 | 4),
                            banker,
                            now: clock,
                            scan: self.extras.scan.running(),
                            rest: self.extras.scan.rest(clock),
                            price: chosen.and_then(|n| self.extras.prices.of(n)),
                            looking: chosen.is_some_and(|n| self.extras.scan.looking(n)),
                            wall: crate::extras::prices::clock(),
                        };
                        fl.house.draw(&mut pane, &said);
                    }
                    Win::Merchant => {
                        let shop = &self.npcw.shop;
                        let said = crate::floats::shop::Said {
                            wares: &shop.wares,
                            price: &|it| i64::from(crate::merchant::merchant_price(it, shop.buy_rate)),
                            icon: &|i| crate::inventory::item_icon(i, net::session::EXPANSION_FLAGS),
                            can_use: &|i| crate::inventory::can_use(i, pl.class, pl.race, pl.level),
                            tunar: pl.p34,
                            busy: shop.pending,
                            selling: self.extras.sale.running().then_some((self.extras.sale.sold, self.extras.sale.of)),
                            junk: (marks::junk(&self.dump.inventory, shop.sell_rate).len(), marks::junk_worth(&self.dump.inventory, shop.sell_rate)),
                            held: match fl.carry {
                                Some(Carry::Ware(i)) => Some(i),
                                _ => None,
                            },
                            now,
                        };
                        fl.shop.draw(&mut pane, &said);
                    }
                    Win::Bank => {
                        let kept = bags::Things { inv: &self.dump.bank.items, flags: net::session::EXPANSION_FLAGS, class: pl.class, race: pl.race, level: pl.level, held: held.filter(|_| matches!(fl.carry, Some(Carry::Kept(_)))), lent: &[], now };
                        fl.vault.draw(&mut pane, &kept, pl.p38, self.bank.state != 0, crate::live::features().auction(self.dump.bank.p78cc));
                    }
                    Win::Trade => {
                        use crate::floats::swap::{self, Half};
                        let st = &self.npcw.trade_state;
                        let other = self.trade_name();
                        let said = swap::Said {
                            halves: [
                                Half { name: "You give", items: st.mine.iter().map(|o| &o.item).collect(), tunar: i64::from(st.my_money), ready: self.npcw.trade.i_accepted },
                                Half { name: &format!("{other} gives"), items: st.theirs.iter().map(|o| &o.item).collect(), tunar: i64::from(st.their_money), ready: self.npcw.trade.they_accepted },
                            ],
                            icon: &|i| crate::inventory::item_icon(i, net::session::EXPANSION_FLAGS),
                            can_use: &|i| crate::inventory::can_use(i, pl.class, pl.race, pl.level),
                        };
                        swap::draw(&mut pane, &said);
                    }
                    Win::Options => {
                        let said = crate::floats::settings::Said { groups: &crate::options::groups(), sections: &sections, changed: self.options_wnd.changed_pop(&self.options), note: &about, menu: &menu, binds: &binds, waiting, now };
                        fl.settings.draw(&mut pane, &said);
                    }
                    Win::Map => {
                        let size = self.hud_size;
                        let said = crate::floats::chart::Said {
                            said: &self.map.stone.said,
                            picture: &|px| self.map.stone.picture(px),
                            snap: &|r| crate::floats::chart::snapped(size, r),
                            places: &places,
                            markers: crate::settings::map_markers(),
                            towns: crate::settings::map_towns(),
                            filters: filters.clone(),
                            camps: self.map.camp_level,
                            level: pl.level as u8,
                            waypoint: self.map.sheet_world().is_some_and(|(w, _)| self.map.waypoint(w).is_some()),
                            following: self.map.following(),
                            group: self.group.in_group && self.group.count() > 1,
                            dungeon: self.map.dungeon_offer(),
                            city: self.map.in_city(),
                        };
                        sheet = Some(fl.chart.draw(&mut pane, &said));
                    }
                    Win::Find => fl.find.draw(&mut pane, &me, &|it| self.lines_of(vui, it), now),
                    Win::Drops => {
                        let (_, answer) = self.mobwnd.said().unwrap_or_default();
                        fl.drops.draw(&mut pane, &crate::floats::drops::Said { answer, can_use: &|i| crate::inventory::can_use(i, pl.class, pl.race, pl.level), region, now, me: crate::floats::sift::Mine { class: pl.class as i32, race: pl.race as i32, level: pl.level as i32 } });
                    }
                    Win::Loot => {
                        let none = net::dump::ItemList::default();
                        let cap = crate::inventory::pack_cap();
                        let said = crate::floats::loot::Said {
                            corpse: self.npcw.corpse.as_ref().unwrap_or(&none),
                            icon: &|i| crate::inventory::item_icon(i, net::session::EXPANSION_FLAGS),
                            can_use: &|i| crate::inventory::can_use(i, pl.class, pl.race, pl.level),
                            keep: &|i| crate::floats::loot::keep(&self.dump.inventory, cap, i),
                            level: pl.level,
                            bags: (self.dump.inventory.items.len(), cap),
                            members: self.npcw.loot.ml.on().then(|| self.npcw.loot.ml.members()),
                        };
                        fl.loot.draw(&mut pane, &said);
                    }
                    Win::Training => {
                        let word = |id: i32| vui.words.get(id, vui.language).trim_end_matches('\0').to_string();
                        fl.training.draw(&mut pane, &self.trainer_data(), &word);
                    }
                    Win::Guilds => fl.guilds.draw(&mut pane, &crate::floats::guilds::Said { list: &self.guild_list.data, offered: self.session.guild_list, now: clock }),
                    Win::Finder => fl.grouper.draw(&mut pane, &crate::floats::grouper::Said { list: &self.group_finder.data, offered: self.session.group_finder, level: pl.level as i32, classes: &names[0], now: clock }),
                    Win::Quick => {
                        let me = ctx.player_name.split_whitespace().next().unwrap_or("");
                        let said = crate::floats::quick::Said { tabs: &lines, channel: self.quick_channel(), pet: self.pet_said(), stance: crate::extras::petbar::stance(), wheel: &self.extras.wheel, read: &|l| self.quick_read(l), me, now };
                        fl.quick.draw(&mut pane, &said);
                    }
                    Win::Chat => {
                        let said = crate::floats::chatopts::Said { name: &chat.0, line: &|r| chat.1[r as usize].clone(), inks: crate::settings::client().chat_inks, may_reset: chat.2, now: clock };
                        fl.chat.draw(&mut pane, &said);
                    }
                    Win::Chess => {
                        let dragged = fl.hold.is_some_and(|h| h.moved && matches!(h.act, Act::Chess(crate::floats::chess::Do::Square(_))));
                        let o = s.inner();
                        let drag = fl.pointer.filter(|_| dragged).map(|f| [(f[0] - o[0]) / s.k, (f[1] - o[1]) / s.k]);
                        fl.chess.draw(&mut pane, &crate::floats::chess::Said { wnd: &self.chess.wnd, purse: i64::from(pl.p34), now: vui.time, drag });
                    }
                    Win::Craft => {
                        let word = |id: i32| crate::infotext::stat_word(i64::from(id)).map_or_else(|| id.to_string(), |w| vui.words.get(w, vui.language).trim_end_matches('\0').trim().to_string());
                        let held = match fl.carry {
                            Some(Carry::Recipe(id)) => Some(id),
                            _ => None,
                        };
                        fl.craft.draw(&mut pane, &crate::floats::craft::Said { things: &things, slots: &self.craft.slots, stat: &word, level: pl.level, held, now });
                    }
                    Win::Xp => fl.xp.draw(&mut pane, &self.extras.xp, clock, crate::settings::client().xp_tracker),
                    Win::Factions => fl.standings.draw(&mut pane, self.faction_follow.name(), now),
                    Win::Mastery => fl.mastery.draw(&mut pane, &self.cm, &crate::floats::mastery::Said { tabs: &tabs, level: pl.level as i32, running: self.cm_wnd.running() }),
                    _ => {}
                }
            }
            fl.hits = hits;
        }
        self.floats = fl;
        // what is over them: said, carried, asked
        let p = self.floats.pointer.filter(|_| live);
        let hit = p.and_then(|p| self.floats.hit(p)).filter(|_| !shield && self.floats.carry.is_none());
        self.chart_drawn(sheet, hit);
        let tip = self.float_tip(vui, hit);
        self.floats.tip = tip.clone();
        if let (Some(t), Some(p)) = (tip, p) {
            let beside = hit.and_then(|h| h.win).and_then(|w| self.floats.shown.iter().find(|s| s.win == w)).map_or([p[0], 0.0, p[0], 0.0], |s| s.rect);
            draw_tip(&mut c, &t, p, beside, screen);
        }
        if let (Some(carry), Some(p)) = (self.floats.carry, p) {
            c.alpha = 0.92;
            match carry {
                Carry::Item(_) | Carry::Ware(_) | Carry::Kept(_) | Carry::Corpse(_) | Carry::Part(_) => {
                    let it = match carry {
                        Carry::Item(id) | Carry::Part(id) => self.item_by_id(id).map(|i| &self.dump.inventory.items[i]),
                        Carry::Kept(id) => self.kept(id).map(|i| &self.dump.bank.items.items[i]),
                        Carry::Ware(i) => self.npcw.shop.wares.items.get(i),
                        Carry::Corpse(k) => self.npcw.corpse.as_ref().and_then(|c| c.items.iter().find(|i| i.inv_index == k)),
                        Carry::Ability(_) | Carry::Line | Carry::Recipe(_) => None,
                    };
                    if let Some(it) = it {
                        let icon = crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS) as i32;
                        c.shape(Shape::Soft, [p[0] - 28.0, p[1] - 13.0, 62.0, 32.0], 9.0, [0.0, 0.0, 0.0, 0.55]);
                        c.icon(icon, [p[0] - 24.0, p[1] - 9.0, 48.0, 18.5], [114.0, 44.0]);
                    }
                }
                Carry::Line | Carry::Recipe(_) => {
                    let name = match carry {
                        Carry::Recipe(id) => self.floats.craft.all.iter().find(|e| e.id == id).map(|e| &e.name),
                        _ => self.floats.quick.carried.as_ref().map(|o| &o.name),
                    };
                    if let Some(name) = name {
                        // as the gem it is to be: its name on a block
                        let w = c.width(0.55, name).min(90.0) + 14.0;
                        let at = [p[0] - w / 2.0, p[1] - 9.0, w, 16.0];
                        c.shape(Shape::Soft, [at[0] - 5.0, at[1] - 4.0, w + 10.0, 26.0], 9.0, [0.0, 0.0, 0.0, 0.55]);
                        Pane::over(&mut c, &mut Vec::new(), None).button(at, name, true, Act::Ground);
                    }
                }
                Carry::Ability(id) => {
                    if let Some(a) = self.abilities.get(&id) {
                        let at = [p[0] - 16.0, p[1] - 12.0, 32.0, 23.6];
                        c.icon(a.icon_back as i32, at, [46.0, 34.0]);
                        c.icon(a.icon_front as i32, [at[0] + 13.0 * at[2] / 46.0, at[1] + 6.0 * at[3] / 34.0, 22.0 * at[2] / 46.0, 22.0 * at[3] / 34.0], [22.0, 22.0]);
                    }
                }
            }
            c.alpha = 1.0;
        }
        let slots = self.bar_slots();
        if let Some(pick) = self.floats.picker {
            let mut on = vec![None; slots.clamp(0, 40) as usize];
            for a in self.abilities.values().filter(|a| a.valid != 0) {
                if let Some(s) = usize::try_from(a.slot).ok().and_then(|s| on.get_mut(s)) {
                    *s = Some(a);
                }
            }
            match self.abilities.get(&pick.ability) {
                Some(a) => {
                    let of = self.floats.shown.iter().find(|s| s.win == Win::Abilities).map_or([pick.at[0]; 4], |s| s.rect);
                    draw_picker(&mut c, &mut self.floats.hits, a, &on, pick.at, of, p, screen);
                }
                None => self.floats.picker = None,
            }
        }
        let Play { floats, dump, gear, .. } = self;
        if let Some(m) = &floats.menu {
            // the item gone (used up, sold): its menu with it
            match dump.inventory.items.iter().find(|i| i.inv_index == m.item) {
                Some(it) => draw_menu(&mut c, &mut floats.hits, m, &it.item.name, p, screen),
                None => floats.menu = None,
            }
        }
        if let Some(q) = &floats.count {
            crate::floats::count::draw(&mut c, &mut floats.hits, q, p, screen, now);
        }
        if let Some(q) = &floats.prepare {
            crate::floats::prepare::draw(&mut c, &mut floats.hits, q, gear, &dump.inventory, p, screen, now);
        }
        if let Some(a) = &floats.ask {
            draw_ask(&mut c, &mut floats.hits, a, p, screen);
        }
    }
}

type TipLines = (Vec<(String, [f32; 4])>, std::collections::HashMap<usize, (String, [f32; 4])>);

/// What a card says as lines no wider than `w`, and what stands in the second column of
/// some of them: a change beside a change, and where it is `tight` a short thing beside a
/// short thing.
fn tip_lines(c: &Canvas, said: &[(String, [f32; 4])], w: f32, tight: bool) -> TipLines {
    let mut lines: Vec<(String, [f32; 4])> = Vec::new();
    let mut second: std::collections::HashMap<usize, (String, [f32; 4])> = Default::default();
    let fits = |s: &str| c.width(0.54, s) < w / 2.0 - 7.0;
    let change = |s: &str, _: [f32; 4]| s.ends_with(')') && (s.contains(" (+") || s.contains(" (-")) && c.width(0.54, s) < w / 2.0 + 4.0;
    let short = |s: &str, ink: [f32; 4]| tight && ink == WHITE && !s.contains('\t') && s.contains(": ") && fits(s);
    let mut gap = true;
    for (s, ink) in said {
        // one blank line between two things, none at the top or the foot
        if s.is_empty() {
            if !gap {
                lines.push((String::new(), *ink));
            }
            gap = true;
            continue;
        }
        gap = false;
        if s.contains('\t') {
            lines.push((s.clone(), *ink));
            continue;
        }
        let last = lines.len().wrapping_sub(1);
        if !second.contains_key(&last) && lines.last().is_some_and(|l| (change(s, *ink) && change(&l.0, l.1) && c.width(0.54, &l.0) < w / 2.0 - 3.0) || (short(s, *ink) && short(&l.0, l.1))) {
            second.insert(last, (s.clone(), *ink));
            continue;
        }
        lines.extend(crate::floats::pane::wrap(s, w, |s| c.width(0.54, s)).into_iter().map(|l| (l, *ink)));
    }
    if lines.last().is_some_and(|l| l.0.is_empty()) {
        lines.pop();
    }
    (lines, second)
}

/// One of them: a thing and what it is, the one quieter than the other.
fn tip_line(c: &mut Canvas, x: f32, y: f32, ink: [f32; 4], s: &str) {
    match s.split_once(": ").filter(|(a, _)| ink == WHITE && a.len() < 14) {
        Some((a, b)) => {
            let a = format!("{a}:");
            c.text(x, y, 0.54, DIM, &a);
            c.text(x + 4.0 + c.width(0.54, &a), y, 0.54, WHITE, b);
        }
        None => c.text(x, y, 0.54, ink, s),
    }
}

/// How wide such a card is, and a line of it.
const TIP_W: f32 = 158.0;
const TIP_LINE: f32 = 12.2;

/// What a card says, laid out.
struct Laid {
    title: Vec<String>,
    lines: Vec<(String, [f32; 4])>,
    second: std::collections::HashMap<usize, (String, [f32; 4])>,
    icon: f32,
    h: f32,
    /// how many lines there is no room for
    over: usize,
}

/// `t` laid out no taller than `tall`, from its line `from` where there is more. `x`: a
/// card with an X in its corner.
fn lay_tip(c: &Canvas, t: &Tip, tall: f32, from: usize, x: bool) -> Laid {
    let icon = if t.icon != 0 && t.icon != -1 { 29.0 } else { 0.0 };
    // the X is beside the picture, or else beside the title
    let room = TIP_W - 18.0 - if x && icon == 0.0 { 15.0 } else { 0.0 };
    let title = crate::floats::pane::wrap(&t.title, room, |s| c.bold_width(0.68, s));
    let head = 7.0 + icon + title.len() as f32 * 15.0 + 3.0;
    let foot = if t.foot.is_empty() { 6.0 } else { 20.0 };
    // as much of it as the screen is tall:
    let most = ((tall - head - foot) / TIP_LINE).floor().max(1.0) as usize;
    // where all of it is more than that, its short lines go two to a line
    let (mut lines, mut second) = tip_lines(c, &t.lines, TIP_W - 18.0, false);
    if lines.len() > most {
        (lines, second) = tip_lines(c, &t.lines, TIP_W - 18.0, true);
    }
    let over = lines.len().saturating_sub(most);
    if over > 0 {
        let from = from.min(over);
        lines.drain(..from);
        second = second.into_iter().filter(|s| s.0 >= from).map(|(n, s)| (n - from, s)).collect();
        if lines.len() > most {
            lines.truncate(most);
            if let Some(l) = lines.last_mut() {
                l.0 = "...".into();
            }
            second.retain(|&n, _| n < most - 1);
        }
    }
    let h = head + lines.len() as f32 * TIP_LINE + foot;
    Laid { title, lines, second, icon, h, over }
}

/// `t` beside the window `of` it is about, level with the pointer at `p` and all
/// of it on the screen: what is next to the thing is not covered by it.
fn draw_tip(c: &mut Canvas, t: &Tip, p: [f32; 2], of: [f32; 4], [x0, y0, x1, y1]: [f32; 4]) {
    const W: f32 = TIP_W;
    let laid = lay_tip(c, t, (y1 - y0) - 12.0, 0, false);
    let (right, left) = (of[2] + 4.0, of[0] - 4.0 - W);
    // by the pointer where neither side has room
    let x = if right + W <= x1 - 4.0 {
        right
    } else if left >= x0 + 4.0 {
        left
    } else if p[0] + 12.0 + W > x1 - 4.0 {
        p[0] - 10.0 - W
    } else {
        p[0] + 12.0
    };
    let y = (p[1] - 20.0).min(y1 - 6.0 - laid.h).max(y0 + 4.0);
    paint_tip(c, t, &laid, x, y);
}

/// `t` with its foot at `foot`, its middle over `x`; under `under` where the screen has no
/// room for it over that.
pub(super) fn tip_over(r: &mut UiRaster, t: &Tip, x: f32, foot: f32, under: f32, [x0, y0, x1, y1]: [f32; 4]) {
    let Some(mut c) = Canvas::new(r) else { return };
    let (over, below) = (foot - y0 - 4.0, y1 - 4.0 - under);
    let laid = lay_tip(&c, t, over.max(below), 0, false);
    let y = if laid.h <= over || over >= below { (foot - laid.h).max(y0 + 4.0) } else { under };
    let x = (x - TIP_W / 2.0).clamp(x0 + 4.0, (x1 - 4.0 - TIP_W).max(x0 + 4.0));
    paint_tip(&mut c, t, &laid, x, y);
}

/// `t` beside `of`, level with its top.
pub(super) fn tip_beside(r: &mut UiRaster, t: &Tip, of: [f32; 4], screen: [f32; 4]) {
    if let Some(mut c) = Canvas::new(r) {
        draw_tip(&mut c, t, [(of[0] + of[2]) / 2.0, of[1] + 20.0], of, screen);
    }
}

/// `t` as it was laid out, its corner at `x`, `y`.
fn paint_tip(c: &mut Canvas, t: &Tip, laid: &Laid, x: f32, y: f32) {
    const W: f32 = TIP_W;
    let h = laid.h;
    crate::floats::pane::card(c, [x, y, W, h], 5.0);
    let mut ty = y + 7.0;
    if laid.icon > 0.0 {
        c.icon(t.icon as i32, [x + 9.0, ty, 64.0, 24.7], [114.0, 44.0]);
        ty += laid.icon;
    }
    for l in &laid.title {
        c.bold(x + 9.0, ty - 2.0, 0.68, t.ink, l);
        ty += 15.0;
    }
    ty += 1.0;
    for (n, (s, ink)) in laid.lines.iter().enumerate() {
        if let Some((s, ink)) = laid.second.get(&n) {
            tip_line(c, x + 9.0 + (W - 18.0) / 2.0, ty, *ink, s);
        }
        // two things it gives, side by side: each its name, then how much
        if s.contains('\t') || *ink == super::findplay::GIVES {
            for (n, g) in s.split('\t').enumerate() {
                let gx = x + 9.0 + n as f32 * (W - 18.0) / 2.0;
                let (a, b) = g.split_once(": ").unwrap_or((g, ""));
                c.text(gx, ty, 0.54, DIM, a);
                c.text(gx + 4.0 + c.width(0.54, a), ty, 0.54, if b.starts_with('-') { super::findplay::TAKES } else { *ink }, b);
            }
            ty += TIP_LINE;
            continue;
        }
        tip_line(c, x + 9.0, ty, *ink, s);
        ty += TIP_LINE;
    }
    if !t.foot.is_empty() {
        c.rect([x + 8.0, y + h - 17.0, W - 16.0, 0.8], [1.0, 1.0, 1.0, 0.10]);
        let s = c.fit(0.46, t.foot, W - 18.0);
        c.text(x + 9.0, y + h - 14.8, 0.46, [0.70, 0.66, 0.56, 1.0], &s);
    }
}

/// Where a card `w` wide goes beside the window `of`, else by `x`.
fn beside(of: [f32; 4], x: f32, w: f32, [x0, _, x1, _]: [f32; 4]) -> f32 {
    let (right, left) = (of[2] + 4.0, of[0] - 4.0 - w);
    if right + w <= x1 - 4.0 {
        right
    } else if left >= x0 + 4.0 {
        left
    } else {
        (x + 12.0).min(x1 - 4.0 - w).max(x0 + 4.0)
    }
}

/// The bars as they are, a slot to click for the ability `a`: the first bar at the
/// foot, as they stand on the screen. `on`: what each slot has.
#[allow(clippy::too_many_arguments)]
fn draw_picker(c: &mut Canvas, hits: &mut Vec<crate::floats::Hit>, a: &net::dump::Ability, on: &[Option<&net::dump::Ability>], at: [f32; 2], of: [f32; 4], p: Option<[f32; 2]>, screen: [f32; 4]) {
    const CELL: [f32; 2] = [23.0, 18.0];
    const GAP: f32 = 2.0;
    const LEFT: f32 = 34.0;
    let bars = on.len().div_ceil(10);
    let cols = on.len().min(10);
    let w = (LEFT + cols as f32 * (CELL[0] + GAP) + 8.0).max(170.0);
    let h = 32.0 + bars as f32 * (CELL[1] + GAP) + 24.0;
    let x = beside(of, at[0], w, screen);
    let y = (at[1] - 40.0).min(screen[3] - 4.0 - h).max(screen[1] + 4.0);
    crate::floats::pane::card(c, [x, y, w, h], 5.0);
    let mut pane = Pane::over(c, hits, p);
    pane.hit([x, y, w, h], Act::Ground);
    let s = pane.fit_bold(0.62, &a.name, w - 18.0);
    pane.bold(x + 9.0, y + 3.4, 0.62, GOLD, &s);
    for k in 0..cols {
        pane.center(x + LEFT + k as f32 * (CELL[0] + GAP) + CELL[0] / 2.0, y + 19.0, 0.46, DIM, &(k + 1).to_string());
    }
    let mut said = if a.valid != 0 { "Click the slot to move it to".to_string() } else { "Click the slot to put it on".to_string() };
    for (slot, there) in on.iter().enumerate() {
        let (bar, k) = (slot / 10, slot % 10);
        let ry = y + 31.0 + (bars - 1 - bar) as f32 * (CELL[1] + GAP);
        if k == 0 {
            pane.text(x + 9.0, ry + 2.6, 0.50, DIM, &format!("Bar {}", bar + 1));
        }
        let r = [x + LEFT + k as f32 * (CELL[0] + GAP), ry, CELL[0], CELL[1]];
        let lit = pane.on(r);
        let mine = there.is_some_and(|o| o.id == a.id);
        pane.slot(r, false);
        if let Some(o) = there {
            pane.gem(o.icon_back, o.icon_front, [r[0] + 1.2, r[1] + 1.2, r[2] - 2.4, r[3] - 2.4], if mine || lit { 1.0 } else { 0.72 });
        }
        if lit || mine {
            pane.shape(Shape::Ring, r, 3.0, if lit { GOLD } else { [0.55, 0.95, 0.55, 1.0] });
        }
        if lit {
            let place = format!("Bar {} slot {}", bar + 1, k + 1);
            said = match there {
                _ if mine => format!("{place}: where it is now"),
                Some(o) if a.valid != 0 => format!("{place}: change places with {}", o.name),
                Some(o) => format!("{place}: in place of {}", o.name),
                None => place,
            };
        }
        pane.hit(r, Act::Gem(slot as i64));
    }
    let fy = y + h - 19.0;
    let mut room = w - 18.0;
    if a.valid != 0 {
        let bw = 54.0;
        pane.button([x + w - 8.0 - bw, fy, bw, 14.0], "Take Off", false, Act::Unbind);
        room -= bw + 4.0;
    }
    let s = pane.fit(0.50, &said, room);
    pane.text(x + 9.0, fy + 1.4, 0.50, [0.70, 0.66, 0.56, 1.0], &s);
}

/// An item's menu, beside where it was clicked.
fn draw_menu(c: &mut Canvas, hits: &mut Vec<crate::floats::Hit>, m: &Menu, name: &str, p: Option<[f32; 2]>, [x0, y0, x1, y1]: [f32; 4]) {
    const W: f32 = 112.0;
    const ROW: f32 = 16.5;
    let h = 22.0 + m.rows.len() as f32 * ROW + 5.0;
    let x = if m.at[0] + 6.0 + W > x1 - 4.0 { m.at[0] - 6.0 - W } else { m.at[0] + 6.0 }.max(x0 + 4.0);
    let y = (m.at[1] - 6.0).min(y1 - 4.0 - h).max(y0 + 4.0);
    crate::floats::pane::card(c, [x, y, W, h], 5.0);
    let mut pane = Pane::over(c, hits, p);
    pane.hit([x, y, W, h], Act::Ground);
    let s = pane.fit_bold(0.60, name, W - 16.0);
    pane.bold(x + 8.0, y + 3.6, 0.60, GOLD, &s);
    pane.rect([x + 7.0, y + 19.0, W - 14.0, 0.8], [1.0, 1.0, 1.0, 0.10]);
    for (i, &(word, d)) in m.rows.iter().enumerate() {
        let at = [x + 4.0, y + 21.5 + i as f32 * ROW, W - 8.0, ROW - 1.2];
        let on = pane.row(at, 0, false);
        let ink = match (on, d) {
            (true, _) => GOLD,
            (_, Do::Destroy) => [0.95, 0.45, 0.40, 1.0],
            _ => WHITE,
        };
        pane.text(at[0] + 6.0, at[1] + 1.0, 0.58, ink, word);
        pane.hit(at, Act::Row(i));
    }
}

/// A question, in the middle.
fn draw_ask(c: &mut Canvas, hits: &mut Vec<crate::floats::Hit>, a: &Ask, p: Option<[f32; 2]>, [x0, y0, x1, y1]: [f32; 4]) {
    const W: f32 = 250.0;
    c.rect([x0, y0, x1 - x0, y1 - y0], [0.0, 0.0, 0.0, 0.35]);
    let lines = crate::floats::pane::wrap(&a.words, W - 32.0, |s| c.width(0.68, s));
    let h = 26.0 + lines.len() as f32 * 15.5 + 32.0;
    let (x, y) = (320.0 - W / 2.0, 200.0 - h / 2.0);
    c.shape(Shape::Soft, [x - 20.0, y - 12.0, W + 40.0, h + 40.0], 24.0, [0.0, 0.0, 0.0, 0.6]);
    crate::floats::pane::card(c, [x, y, W, h], 8.0);
    let mut pane = Pane::over(c, hits, p);
    for (i, l) in lines.iter().enumerate() {
        pane.center(320.0, y + 14.0 + i as f32 * 15.5, 0.68, WHITE, l);
    }
    let n = a.answers.len() as f32;
    let bw = (W - 28.0 - 6.0 * (n - 1.0)) / n;
    for (i, (word, _)) in a.answers.iter().enumerate() {
        pane.button([x + 14.0 + i as f32 * (bw + 6.0), y + h - 31.0, bw, 18.0], word, i == 0 && n > 1.0, Act::Answer(i));
    }
}

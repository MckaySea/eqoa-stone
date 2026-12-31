//! The extras in play (`extras`): the notices what the server says makes, the
//! keys and the pointer to the search fields, the two-sided page, a player's menu
//! and Quick Search, and what those ask, each through what the start menu or a
//! typed command already does. A child of `play`, for `Play`'s fields.

use super::{Play, SHORTCUTS};
use crate::extras::actions::{Act, Menu};
use crate::extras::field::{Did, Field, Typed};
use crate::extras::marks::Mark;
use crate::extras::palette::{Entry, To};
use crate::extras::shelf::{Shelf, keys};
use crate::extras::temper::Temper;
use crate::extras::toast::Kind;
use crate::extras::{canvas::Canvas, finder, vitals};
use crate::mouse::Click;
use crate::sound::Cue;

/// The commands Quick Search offers: what each is called, the line it types and
/// the words it is known by.
const COMMANDS: [(&str, &str, &str); 10] = [
    ("Welcome Guide", "/welcome", "first time setup tutorial help theme look size keys"),
    ("Scan Auction Prices", "/ahscan", "auction house ah price worth lowest value scan"),
    ("Move HUD", "/hud", "layout arrange unlock lock interface"),
    ("DPS Meter", "/dps", "damage meter"),
    ("Stat Window", "/stats", "stats resists"),
    ("Freecam", "/freecam", "camera free screenshot"),
    ("Local Time", "/time", "clock"),
    ("Follow Target", "/follow", "autofollow"),
    ("Inspect Target", "/inspect", "gear look"),
    ("Auto-Cast", "/autocast", "ac"),
];

impl Play {
    // ---- the notices --------------------------------------------------------

    /// An item come into the pack: said, but not at a merchant or the bank, whose
    /// page shows it come.
    pub(super) fn notice_item(&mut self, it: &net::dump::NetItem, head: &str) {
        if matches!(self.mode, 10 | 11 | 15) {
            return;
        }
        let icon = crate::inventory::item_icon(it, net::session::EXPANSION_FLAGS) as i32;
        self.extras.toasts.push(Kind::Item(icon), head, &it.item.name, it.quantity);
    }

    pub(super) fn notice(&mut self, kind: Kind, head: &str, text: &str) {
        self.extras.toasts.push(kind, head, text, 1);
    }

    // ---- the keyboard -------------------------------------------------------

    /// The two-sided page up, with the keys.
    pub(super) fn shelf(&mut self) -> Option<&mut Shelf> {
        if self.map.open {
            return None;
        }
        match self.mode {
            10 => self.merchant_shelf(),
            11 => self.bank_shelf(),
            _ => None,
        }
    }

    /// The quantity picker over the window up (`quantity`), at the merchant, the
    /// bank and in the inventory.
    pub(super) fn picker(&mut self) -> Option<&mut crate::quantity::Quantity> {
        if !crate::settings::pc_mode() || self.map.open {
            return None;
        }
        match self.mode {
            10 => self.merchant_picker(),
            11 => self.bank_picker(),
            13 => self.items.picker(),
            _ => None,
        }
    }

    /// The two-sided page is up, a question over it or not.
    pub(super) fn shelf_up(&self) -> bool {
        self.merchant_paged() || self.bank_paged()
    }

    /// The search field of the window up.
    fn field(&mut self) -> Option<&mut Field> {
        if self.map.open {
            return None;
        }
        // a pop-up window's (`floats`)
        if self.mode == 0 && self.floats.typing() {
            return self.floats.field();
        }
        match self.mode {
            10 | 11 => self.shelf().map(|s| &mut s.field),
            13 if self.items.searchable() => Some(&mut self.items.field),
            5 if self.book.searchable() => Some(&mut self.book.field),
            _ => None,
        }
    }

    /// The keyboard is in a search field or Quick Search: its letters are no
    /// binding's.
    pub fn extras_typing(&mut self) -> bool {
        self.extras.welcome.is_some() || self.extras.palette.open || finder::up().is_some() || self.floats.count.is_some() || self.floats.prepare.is_some() || self.field().is_some_and(|f| f.active)
    }

    /// A key pressed: true when one of the extras took it. `held`: Ctrl.
    pub fn extras_key(&mut self, k: &Typed, held: bool) -> bool {
        if !crate::settings::pc_mode() || self.hud.is_none() {
            return false;
        }
        if let Some(w) = self.extras.welcome.as_mut() {
            if !held {
                match k {
                    Typed::Text(s) => s.chars().filter(char::is_ascii).for_each(|c| w.key(c as i32)),
                    Typed::Backspace => w.key(8),
                    Typed::Escape => w.key(27),
                    Typed::Enter => w.key(13),
                    Typed::Up => w.key(19),
                    Typed::Down => w.key(20),
                    Typed::Tab => w.key(9),
                    Typed::Other => {}
                }
            }
            return true;
        }
        if self.extras.palette.open {
            if held {
                self.extras.palette.hide();
                return true;
            }
            if matches!(k, Typed::Up | Typed::Down) {
                self.cues.push(Cue::Ui(11));
            }
            if let Some(to) = self.extras.palette.key(k) {
                self.leave_palette(to);
            }
            return true;
        }
        if finder::up().is_some() && !held {
            if matches!(k, Typed::Up | Typed::Down | Typed::Tab) {
                self.cues.push(Cue::Ui(11));
            }
            if let Some(to) = finder::key(k) {
                self.leave_finder(to);
            }
            return true;
        }
        if let Some(m) = self.extras.menu.as_mut() {
            if matches!(k, Typed::Up | Typed::Down | Typed::Enter | Typed::Escape) {
                match m.key(k) {
                    Some(act) => self.leave_menu(act),
                    None => self.cues.push(Cue::Ui(11)),
                }
                return true;
            }
        }
        if held {
            return false;
        }
        // how many, asked over the pop-ups, has the keyboard
        if self.floats.count.is_some() {
            self.count_key(k);
            return true;
        }
        if self.prepare_key(k) {
            return true;
        }
        if *k == Typed::Escape && !self.floats.typing() && self.floats_escape() {
            return true;
        }
        if *k == Typed::Enter && self.mode == 0 && self.floats.typing_in() == Some(crate::floats::Win::Auction) {
            self.floats.house.entered = true;
        }
        // (its words stay as they are)
        if self.mode == 0 && *k == Typed::Escape && self.floats.typing_in() == Some(crate::floats::Win::Chat) {
            return !self.floats.type_in(None);
        }
        if self.mode == 0 && *k == Typed::Tab && self.floats.typing_in() == Some(crate::floats::Win::Drops) {
            self.floats.drops.sift.tab();
            self.cues.push(Cue::Ui(11));
            return true;
        }
        if self.mode == 0 && (self.guilds_typed(k) || self.grouper_typed(k) || self.quick_line_key(k)) {
            return true;
        }
        if self.mode == 0 && self.floats.typing_in() == Some(crate::floats::Win::Find) {
            let name = match k {
                Typed::Up => "up",
                Typed::Down => "down",
                Typed::Tab => "tab",
                Typed::Enter => "enter",
                _ => "",
            };
            if self.find_key_typed(name) {
                return true;
            }
        }
        let did = self.field().map_or(Did::Nothing, |f| f.key(k));
        match did {
            Did::Nothing => false,
            did => {
                if did == Did::Changed {
                    match self.mode {
                        13 => self.items.searched = true,
                        5 => self.book.searched(),
                        _ => {}
                    }
                }
                true
            }
        }
    }

    /// "/" or Ctrl+F in a window with a search: its field taken up.
    pub fn find_key(&mut self) -> bool {
        if !crate::settings::pc_mode() || self.keyboard_typing() {
            return false;
        }
        let Some(f) = self.field() else { return false };
        f.active = true;
        self.cues.push(Cue::Ui(11));
        true
    }

    /// A letter in a list of the player's things: J junk, L lock, X Sell Junk at
    /// a merchant, F the filter on.
    pub fn list_letter(&mut self, c: char) -> bool {
        if !crate::settings::pc_mode() || self.keyboard_typing() || self.extras_typing() || self.map.open {
            return false;
        }
        if let Some(q) = self.picker() {
            let digit = c.to_digit(10).filter(|_| c.is_ascii_digit());
            if let Some(d) = digit {
                q.digit(d as i32);
            }
            return digit.is_some();
        }
        if self.shelf().is_some() {
            let k = match c {
                'j' => keys::JUNK,
                'l' => keys::LOCK,
                'f' => keys::FILTER,
                'x' if self.mode == 10 => keys::SELL_JUNK,
                _ => return false,
            };
            self.press(&[k]);
            return true;
        }
        if self.floats_mark(c) {
            return true;
        }
        if self.mode == 13 && self.items.searchable() {
            let mark = match c {
                'j' => Mark::Junk,
                'l' => Mark::Locked,
                _ => return false,
            };
            let mut cues = Vec::new();
            self.items.mark(mark, &self.dump.inventory, &mut cues);
            self.cues.extend(cues.into_iter().map(Cue::Ui));
            return true;
        }
        false
    }

    // ---- Quick Search -------------------------------------------------------

    /// Ctrl+Space: Quick Search up, or put away. Only where a window may be
    /// opened from (`open_window`).
    pub fn toggle_palette(&mut self) -> bool {
        if self.extras.palette.open {
            self.extras.palette.hide();
            self.cues.push(Cue::Ui(8));
            return true;
        }
        if !self.may_open() {
            return false;
        }
        finder::hide();
        let entries = self.palette_entries();
        let now = self.session.now() as i64;
        self.extras.menu = None;
        self.extras.palette.show(entries, now);
        self.cues.push(Cue::Ui(13));
        true
    }

    /// A window may be opened: from play, the start menu or one of
    /// `SHORTCUTS`' windows.
    fn may_open(&mut self) -> bool {
        crate::settings::pc_mode()
            && self.start.is_some()
            && self.hud_ready()
            && !self.is_dead()
            && !self.map.open
            && !self.search.open
            && !self.keyboard_typing()
            && !self.items_typing()
            && (matches!(self.mode, 0 | 5 | 13 | 18 | 21 | 22 | 35) || self.lfg_owns())
    }

    fn palette_entries(&mut self) -> Vec<Entry> {
        let mut out = Vec::new();
        for (n, &(_, name, _)) in SHORTCUTS.iter().enumerate() {
            let key = super::window_key_name(n).unwrap_or_default();
            let also = match n {
                0 => "bags items gear equipment pack",
                1 => "spells spell book skills memorize",
                2 => "quest log journal",
                3 => "friends buddies",
                6 => "lfg looking for group",
                7 => "paper doll gear equipment worn stats armor",
                11 => "xp exp tracker level rate per hour spots camps kills leveling",
                _ => "",
            };
            out.push(Entry { label: name.into(), place: "Window".into(), also, key, to: To::Window(n) });
        }
        out.push(Entry { label: "Options".into(), place: "Window".into(), also: "settings config preferences controls keys", key: String::new(), to: To::Options });
        out.push(Entry { label: "Find".into(), place: "Window".into(), also: "search waypoint town zone camp quest where item spell npc merchant database", key: "Ctrl F".into(), to: To::Find(finder::Which::Places) });
        out.push(Entry { label: "Nearby".into(), place: "Target".into(), also: "target creatures players around find who", key: "Ctrl T".into(), to: To::Find(finder::Which::Nearby) });
        // the start menu's own, as its next opening would have them
        let bank_tables = crate::live::features().auction(self.dump.bank.p78cc);
        let test = self.admin.part.test_entry();
        let expansion = self.session.expansion;
        let closed = self.mode != 13;
        if let (Some(s), Some((vui, _, _))) = (self.start.as_mut(), self.hud.as_ref()) {
            if closed {
                s.pick_test(bank_tables, expansion, test);
                super::liveplay::group_menu(&mut s.menus);
            }
            let mut stack = vec![(s.menu.main.menu, Vec::<String>::new())];
            let mut seen = Vec::new();
            while let Some((m, trail)) = stack.pop() {
                if seen.contains(&m) || trail.len() > 4 {
                    continue;
                }
                seen.push(m);
                let Some(menu) = s.menus.list.get(m) else { continue };
                for e in &menu.entries {
                    let (text, dim) = crate::startmenu::MainMenu::entry_text(vui, &s.menus, e);
                    let text = text.trim_end_matches('\0').trim().to_string();
                    if text.is_empty() || dim {
                        continue;
                    }
                    if e.msg != 0 {
                        // the windows and the options are there already
                        if SHORTCUTS.iter().any(|x| x.2 == e.msg) || matches!(e.msg, 0x0200_0000 | 0x0B0D_0002) {
                            continue;
                        }
                        out.push(Entry { label: text, place: if trail.is_empty() { "Menu".into() } else { trail.join(" \u{203a} ") }, also: "", key: String::new(), to: To::Start(e.msg, e.id) });
                    } else if let Some(sub) = e.sub {
                        let mut t = trail.clone();
                        t.push(text);
                        stack.push((sub, t));
                    }
                }
            }
        }
        for (label, line, also) in COMMANDS {
            out.push(Entry { label: label.into(), place: line.into(), also, key: String::new(), to: To::Command(line) });
        }
        for (page, item, label, place) in crate::options::all_rows() {
            out.push(Entry { label, place, also: "setting option", key: String::new(), to: To::Row(page, item) });
        }
        out
    }

    fn leave_palette(&mut self, to: Option<To>) {
        self.extras.palette.hide();
        let Some(to) = to else {
            self.cues.push(Cue::Ui(8));
            return;
        };
        if let To::Window(n) = to {
            // (the one up already stays up)
            if self.shortcut_up() != Some(n) {
                self.open_window(n);
            }
            return;
        }
        if self.mode != 0 {
            self.close_shortcut_window();
        }
        if let To::Find(which) = to {
            self.open_finder(which);
            return;
        }
        self.cues.push(Cue::Ui(13));
        match to {
            To::Window(_) | To::Find(_) => {}
            To::Start(msg, id) => {
                self.start_actions(vec![(msg, id)]);
                self.from_menu = None;
            }
            To::Command(line) => self.chat_line(line),
            To::Options => self.open_options(),
            To::Row(page, item) => {
                self.option_due = Some((page, item));
                self.open_options();
            }
        }
    }

    // ---- Find a Place and Nearby --------------------------------------------

    /// Ctrl and a letter: F takes up the search of the window up, else opens Find
    /// a Place (over the map too); T opens Nearby. The same again closes it.
    pub fn finder_key(&mut self, letter: char) -> bool {
        let which = match letter {
            'f' => finder::Which::Places,
            't' => finder::Which::Nearby,
            _ => return false,
        };
        if finder::up() == Some(which) {
            finder::hide();
            self.cues.push(Cue::Ui(8));
            return true;
        }
        // Find with its line in use: put away
        if letter == 'f' && self.floats.typing_in() == Some(crate::floats::Win::Find) {
            return self.open_find();
        }
        if letter == 'f' && (self.floats_find() || self.find_key()) {
            return true;
        }
        if crate::settings::with_binds(|b| b.combo_bound(&format!("ctrl+{letter}"))) {
            return false;
        }
        self.open_finder(which)
    }

    /// Whether the two may be up: in play, nothing being typed; Find a Place
    /// over the map too.
    fn finder_may(&mut self, which: finder::Which) -> bool {
        crate::settings::pc_mode()
            && self.hud_ready()
            && !self.is_dead()
            && !self.loading.up()
            && !self.search.open
            && !self.keyboard_typing()
            && matches!(self.mode, 0 | 38)
            && (!self.map.open || which == finder::Which::Places)
    }

    fn open_finder(&mut self, which: finder::Which) -> bool {
        if !self.finder_may(which) {
            return false;
        }
        // everything there is, as a pop-up; over the map, and without them, the places
        if which == finder::Which::Places && !self.map.open && self.floats_on() {
            self.extras.menu = None;
            self.extras.palette.hide();
            return self.open_find();
        }
        if which == finder::Which::Places && !crate::settings::map() {
            self.add_chat_here("Find a Place needs the map: turn Map on in Options.".into(), [1.0, 0.25, 0.25, 1.0]);
            return true;
        }
        self.extras.menu = None;
        self.extras.palette.hide();
        finder::show(which, self.session.now() as i64);
        self.step_finder();
        self.cues.push(Cue::Ui(13));
        true
    }

    /// Each frame: what the box up shows now, or the box put away where it may
    /// not be (a window came up, the player fell).
    pub(super) fn step_finder(&mut self) {
        let Some(which) = finder::up() else { return };
        if !self.finder_may(which) {
            finder::hide();
            return;
        }
        let near = if which == finder::Which::Nearby { self.near_list() } else { Vec::new() };
        finder::step(self.session.now() as i64, self.player.world as i32, [self.last_pos[0], self.last_pos[2]], near);
    }

    /// The named creatures the client has in the scene, but the player.
    fn near_list(&self) -> Vec<finder::Near> {
        let me = self.self_id32();
        let from = glam::Vec3::from(self.last_pos);
        self.entities
            .slots
            .iter()
            .flatten()
            .filter(|e| Some(e.id) != me && self.in_scene(e))
            .filter_map(|e| {
                let c = e.creature.as_ref().filter(|c| !c.name.trim().is_empty())?;
                let kind = if e.p18 & 2 != 0 || e.p19 == 0 {
                    finder::Kind::Corpse
                } else {
                    match c.p256 {
                        2 => finder::Kind::Player,
                        3 => finder::Kind::Pet,
                        _ => finder::Kind::Npc,
                    }
                };
                Some(finder::Near { id: e.id, name: c.name.trim().into(), level: c.level, dist: from.distance(glam::Vec3::from(e.actor_pos)), kind, target: e.id == self.target })
            })
            .collect()
    }

    /// The map's waypoint put at a place, and said.
    pub(super) fn waypoint(&mut self, world: i32, at: [f32; 2], name: &str) {
        self.map.put_waypoint(world, at);
        self.cues.push(Cue::Ui(13));
        if !self.map.open {
            if crate::settings::client().notices {
                self.notice(Kind::Place, "Waypoint on your map", name);
            } else {
                self.add_chat_here(format!("Waypoint on your map: {name}."), [1.0; 4]);
            }
        }
    }

    fn leave_finder(&mut self, go: Option<finder::Go>) {
        finder::hide();
        match go {
            None => self.cues.push(Cue::Ui(8)),
            Some(finder::Go::Place { world, at, name }) => {
                self.waypoint(world, at, name);
            }
            Some(finder::Go::Target(id)) => {
                self.cues.push(Cue::Ui(13));
                if self.sees_entity(id) && self.target != id {
                    self.target_id(id);
                }
            }
        }
    }

    // ---- a player's menu ----------------------------------------------------

    /// The player named `name` in the scene, by its first name.
    pub(super) fn player_by_name(&self, name: &str) -> Option<u32> {
        let first = |s: &str| crate::chat::plain_name(s).split_whitespace().next().unwrap_or("").to_lowercase();
        let name = first(name);
        if name.is_empty() {
            return None;
        }
        self.entities.slots.iter().flatten().find(|e| e.creature.as_ref().is_some_and(|c| c.p256 == 2 && first(&c.name) == name)).map(|e| e.id)
    }

    /// `name`'s menu at frame point `at`. Not the player's own.
    pub(super) fn open_player_menu(&mut self, name: &str, id: Option<u32>, at: [f32; 2]) -> bool {
        let name = crate::chat::plain_name(name).split_whitespace().next().unwrap_or("").to_string();
        if name.is_empty() || name.eq_ignore_ascii_case(self.dump.player.name.split_whitespace().next().unwrap_or("")) {
            return false;
        }
        let id = id.filter(|&id| self.sees_entity(id)).or_else(|| self.player_by_name(&name));
        if id.is_some() && id == self.self_id32() {
            return false;
        }
        let grouped = self.group.in_group && self.group.members.iter().take(self.group.count()).any(|m| m.name.eq_ignore_ascii_case(&name) || Some(m.id) == id);
        let buddy = !self.buddies.map.values().any(|b| b.name.eq_ignore_ascii_case(&name));
        let inspect = self.session.inspect_offer && self.session.item_links();
        self.extras.menu = Some(Menu::new(&name, id, at, grouped, buddy, inspect));
        self.cues.push(Cue::Ui(13));
        true
    }

    /// `name` asked to be a friend.
    pub(super) fn befriend(&mut self, name: &str) {
        match self.buddies.add(&self.dump.player.name, name) {
            Ok(req) => self.session.send(&req),
            Err((word, name)) => {
                let fmt = self.words.as_ref().map_or_else(|| format!("(word {word})"), |w| w.get(word, 0).to_string());
                self.add_chat(fmt.replacen("%s", &name, 1), [1.0, 0.25, 0.25, 1.0]);
            }
        }
    }

    fn leave_menu(&mut self, act: Option<Act>) {
        let Some(m) = self.extras.menu.take() else { return };
        let Some(act) = act else {
            self.cues.push(Cue::Ui(8));
            return;
        };
        self.cues.push(Cue::Ui(13));
        // whoever it was may have gone since
        let id = m.id.filter(|&id| self.sees_entity(id));
        if id.is_none() && !matches!(act, Act::Message | Act::Mail | Act::Buddy | Act::Ignore) {
            self.add_chat_here(format!("{} is no longer in view.", m.name), [1.0, 0.25, 0.25, 1.0]);
            return;
        }
        let aim = |p: &mut Play, id: u32| {
            if p.target != id {
                p.target_id(id);
            }
        };
        match (act, id) {
            (Act::Message, _) => self.tell_to(&m.name),
            (Act::Mail, _) => self.write_to(&m.name),
            (Act::Buddy, _) => self.befriend(&m.name),
            (Act::Ignore, _) => self.session.send(&crate::social::Ignore::add(&m.name)),
            (Act::Target, Some(id)) => aim(self, id),
            (Act::Invite, Some(id)) => self.invite_entity(id),
            (Act::Trade, Some(id)) => {
                aim(self, id);
                self.request_trade();
            }
            (Act::Follow, Some(id)) => {
                aim(self, id);
                self.following = false;
                self.toggle_follow();
            }
            (Act::Inspect, Some(id)) => {
                aim(self, id);
                self.inspect_command();
            }
            _ => {}
        }
    }

    /// A right click on the world's creature `id`: a player's menu.
    pub fn player_click(&mut self, id: Option<u32>, at: (f64, f64), size: (u32, u32)) -> bool {
        if !crate::settings::pc_mode() || self.mode != 0 {
            return false;
        }
        let Some(id) = id else { return false };
        let Some(name) = self.entities.slots.iter().flatten().find(|e| e.id == id).and_then(|e| e.creature.as_ref()).filter(|c| c.p256 == 2).map(|c| c.name.clone()) else { return false };
        self.open_player_menu(&name, Some(id), render::ui::frame_from_window(size, [at.0 as f32, at.1 as f32]))
    }

    // ---- the pointer --------------------------------------------------------

    /// A click, before any window's: Quick Search's or a player's menu's own, and
    /// a right click on a name that has one.
    pub(super) fn extras_click(&mut self, c: &Click, f: [f32; 2], size: (u32, u32)) -> bool {
        if !crate::settings::pc_mode() {
            return false;
        }
        // (its presses are `welcome_press`'s)
        if self.extras.welcome.is_some() {
            return true;
        }
        if self.extras.palette.open {
            if let Some(to) = self.extras.palette.click(f) {
                self.leave_palette(to);
            }
            return true;
        }
        if finder::up().is_some() {
            if let Some(to) = finder::click(f) {
                self.leave_finder(to);
            }
            return true;
        }
        if let Some(m) = self.extras.menu.as_ref() {
            match m.click(f) {
                Some(Some(act)) => self.leave_menu(Some(act)),
                Some(None) => {}
                None => {
                    self.extras.menu = None;
                    // off it: the click is the world's again only when it is a
                    // right one, which may open another's
                    if !matches!(c, Click::Right(..)) {
                        self.cues.push(Cue::Ui(8));
                        return true;
                    }
                }
            }
            if self.extras.menu.is_some() || !matches!(c, Click::Right(..)) {
                return true;
            }
        }
        if !matches!(c, Click::Right(..)) && self.xp_click(f) {
            return true;
        }
        if !matches!(c, Click::Right(..)) || self.mode != 0 || self.search.open || crate::hideui::hidden() || self.links.carded(f) {
            return false;
        }
        // the pet's buttons: whether they are to go
        if !self.floats_cover([c.at().0 as f32, c.at().1 as f32], size) && self.petbar_click(c, f) {
            return true;
        }
        // a name in the chat
        let at = c.at();
        let name = self.wnd_chat.as_ref().and_then(|w| {
            (1..=crate::chat::PANES).find_map(|t| w.pane(t)?.name_at(Self::chat_pane_point(at, size, t))).or_else(|| w.name_at(Self::chat_point(at, size)))
        });
        if let Some(name) = name {
            return self.open_player_menu(&name, None, f);
        }
        // a group member's card
        if let Some(crate::hud::Pick::Member(id)) = self.hud.as_ref().and_then(|h| h.2.pick(f)) {
            if self.unpin_card(id) {
                return true;
            }
            let name = self.group.members.iter().take(self.group.count()).find(|m| m.id == id).map(|m| m.name.clone());
            return name.is_some_and(|n| self.open_player_menu(&n, Some(id), f));
        }
        false
    }

    /// The pointer moved (`None`: gone).
    pub(super) fn extras_hover(&mut self, f: Option<[f32; 2]>) {
        self.extras.pointer = f;
        self.floats_hover(f);
        self.extras.palette.hover(f);
        if let Some(w) = self.extras.welcome.as_mut() {
            w.hover(f);
        }
        finder::hover(f);
        if let Some(m) = self.extras.menu.as_mut() {
            m.hover(f);
        }
        let key = self.pc_window().map(|(id, _)| id);
        let p = f.and_then(|f| self.pc_windows.input(key, f));
        if let Some(s) = self.shelf() {
            s.hover(p);
        }
    }

    /// Something of the extras is over the world and has the pointer.
    pub(super) fn extras_over(&self) -> bool {
        self.extras.welcome.is_some() || self.extras.palette.open || self.extras.menu.is_some() || finder::up().is_some()
    }

    /// The left button down on the two-sided page at frame point `f`.
    pub(super) fn shelf_press(&mut self, f: [f32; 2]) -> bool {
        if self.extras_over() {
            return false;
        }
        let key = self.pc_window().map(|(id, _)| id);
        let Some(p) = self.pc_windows.input(key, f) else { return false };
        // Shift: an item linked, a click's
        !self.shift && self.shelf().is_some_and(|s| s.press(p))
    }

    pub(super) fn shelf_drag(&mut self, f: [f32; 2]) -> bool {
        let key = self.pc_window().map(|(id, _)| id);
        let Some(p) = self.pc_windows.input(key, f) else { return false };
        self.shelf().is_some_and(|s| s.drag(p))
    }

    pub(super) fn shelf_release(&mut self) -> bool {
        let Some(s) = self.shelf().filter(|s| s.holding()) else { return false };
        let keys = s.release();
        self.press(&keys);
        true
    }

    /// What a fixture has typed, into the window up or Quick Search.
    #[cfg(test)]
    pub(super) fn type_ahead(&mut self) {
        if let Some((p, right)) = self.extras.pick_at
            && let Some(s) = self.shelf().filter(|s| s.item_at(p).is_some())
        {
            let keys = if right { s.right(p) } else { None };
            s.hover(Some(p));
            if right {
                self.extras.pick_at = None;
            }
            self.press(&keys.unwrap_or_default());
        }
        if let Some((which, words)) = self.extras.finds
            && self.open_finder(which)
        {
            self.extras.finds = None;
            finder::key(&Typed::Text(words.into()));
        }
        if self.extras.typed.is_none() || self.hud.is_none() || !(self.find_key() || self.toggle_palette()) {
            return;
        }
        for c in self.extras.typed.take().unwrap_or_default().chars() {
            self.extras_key(&Typed::Text(c.to_string()), false);
        }
    }

    // ---- the frame ----------------------------------------------------------

    /// What each ability on the bars cannot do now, for its slot's wash: the
    /// target out of its reach, or too little power for it. Worked a few times a
    /// second.
    pub(super) fn spell_cues(&mut self, now: i64) {
        if !crate::settings::client().spell_cues || !crate::settings::pc_mode() {
            self.hud_menus.cues.clear();
            return;
        }
        if (now - self.extras.cued).abs() < 120 {
            return;
        }
        self.extras.cued = now;
        let sent = glam::Vec3::from(self.last_pos);
        let target = self.entities.slots.iter().flatten().find(|e| e.id == self.target && Some(e.id) != self.self_id32()).and_then(|e| {
            let c = e.creature.as_ref()?;
            Some((sent.distance(glam::Vec3::from(e.pos)) - crate::autocast::reach_extra(c.npc_flags), self.extras_hostile(e)))
        });
        let ally = self.ally_place().map(|p| sent.distance(glam::Vec3::from(p)));
        let (power, pool) = (self.stats.stat[9], self.stats.stat[10]);
        let mut cues = std::collections::BTreeMap::new();
        for a in self.abilities.values().filter(|a| a.valid != 0) {
            let far = target.is_some_and(|(d, foe)| a.scope == 1 && a.range > 0.0 && d > a.range && {
                // a heal or a buff is not judged against a foe, nor a blow
                // against a friend
                let kind = *self.extras.kinds.entry(a.id).or_insert_with(|| crate::autocast::guess(a));
                match kind {
                    Some(crate::autocast::Kind::Attack) => foe,
                    Some(crate::autocast::Kind::Heal | crate::autocast::Kind::Buff) => !foe,
                    _ => false,
                }
            });
            // what goes to the ally is judged by them, what goes to the player by nobody
            let far = if self.ally_for(a).is_some() { a.range > 0.0 && ally.is_some_and(|d| d > a.range) } else { far && self.self_cast(a).is_none() };
            let poor = pool > 0 && a.power_cost > 0 && (power as i64) < a.power_cost;
            if far || poor {
                cues.insert(a.id, (far, poor));
            }
        }
        self.hud_menus.cues = cues;
    }

    fn extras_hostile(&self, e: &net::entity::Entity) -> bool {
        e.creature.as_ref().is_some_and(|c| (c.p256 == 0 && c.npc_flags & 0b1011 == 0) || self.is_dueling(e.id))
    }

    /// What the target's face says of its kind, kept (`temper`): while it stands
    /// unhurt, as one that is fighting the player shows the red face whatever it is.
    fn step_temper(&mut self) {
        self.extras.tempers.at_level(self.dump.player.level as i64);
        let Some(face) = self.target_info else { return };
        let Some(e) = self.entities.slots.iter().flatten().find(|e| e.id == self.target) else { return };
        let Some(c) = e.creature.as_ref().filter(|c| c.p256 < 2 && c.p263 == 0 && e.p19 == 255) else { return };
        self.extras.tempers.saw(&c.name, c.level, e.world as i64, Temper::of(face, self.rings.con));
    }

    /// Whether a creature attacks on sight, where that is known: the target's by its
    /// face, another's by its kind. None of a player, a pet or a corpse.
    pub fn temper(&self, e: &net::entity::Entity) -> Option<Temper> {
        let c = e.creature.as_ref().filter(|c| c.p256 < 2 && e.p19 != 0 && e.p18 & 2 == 0)?;
        match self.target_info.filter(|_| e.id == self.target) {
            Some(face) => Some(Temper::of(face, self.rings.con)),
            None => self.extras.tempers.get(&c.name, c.level, e.world as i64),
        }
    }

    /// A name plate's colour, by its creature's temper: the PC interface's, and never
    /// over the colours chosen in Accessibility.
    pub(super) fn temper_plate(&self, e: &net::entity::Entity, color: [f32; 4]) -> [f32; 4] {
        if !crate::settings::pc_mode() || crate::accessibility::current().color(crate::accessibility::Ink::Npc).is_some() {
            return color;
        }
        self.temper(e).map_or(color, Temper::plate)
    }

    /// The low health glow's own step: the health now, and the sound of its
    /// coming under the limit.
    pub(super) fn step_low_health(&mut self) {
        self.step_temper();
        self.step_xp();
        self.step_meter();
        self.step_prices();
        let now = self.session.now() as i64;
        let (hp, max) = (self.stats.stat[7], self.stats.stat[8]);
        let just = self.extras.vitals.low(if self.is_dead() { 0 } else { hp }, max, now);
        if just && crate::settings::client().low_health_sound {
            self.cues.push(Cue::Ui(9));
        }
        vitals::tidy(now);
    }

    /// What floats over every window: the notices, a player's menu, Quick Search.
    pub(super) fn draw_extras(&mut self, r: &mut crate::ui::UiRaster, now: i64) {
        let page = self.page_up() || self.shelf_up() || self.loading.up();
        self.extras.toasts.step(now, page || crate::hideui::hidden());
        if self.mode != 0 {
            self.extras.menu = None;
        }
        if self.is_dead() || self.map.open {
            (self.extras.menu, self.extras.palette.open) = (None, false);
        }
        if self.extras.welcome_due && self.mode == 0 && !page && !self.map.open {
            self.welcome_up();
        }
        let Some(mut c) = Canvas::new(r) else { return };
        if !page && !crate::hideui::hidden() {
            let target = crate::hudlayout::drawn(crate::hudlayout::Piece::Target);
            self.extras.toasts.draw(&mut c, target);
        }
        self.draw_wheel(&mut c);
        if let Some(m) = self.extras.menu.as_mut() {
            m.draw(&mut c);
        }
        self.extras.palette.draw(&mut c, now);
        // (the map draws it over itself)
        if !self.map.open {
            finder::draw(&mut c);
        }
        if let Some(w) = self.extras.welcome.as_mut() {
            self.cues.extend(w.cues.drain(..).map(Cue::Ui));
            if w.left.is_some() || self.mode != 0 || page || self.map.open {
                self.extras.welcome = None;
            } else {
                w.draw(&mut c, now);
            }
        }
    }

    // ---- the welcome (`welcome`) ----------------------------------------------

    /// The welcome asked for again: its look, its sizes, how it fights and the keys. It
    /// comes up with the next frame that has nothing else up: typed in the chat, the chat's
    /// line is still there as the command is read.
    pub(super) fn open_welcome(&mut self) {
        self.extras.welcome_due = crate::settings::pc_mode();
    }

    fn welcome_up(&mut self) {
        self.extras.welcome_due = false;
        (self.extras.menu, self.extras.palette.open) = (None, false);
        self.extras.welcome = Some(Box::new(crate::extras::welcome::Welcome::again()));
        self.cues.push(Cue::Ui(13));
    }

    pub(super) fn welcome_press(&mut self, f: [f32; 2]) -> bool {
        self.extras.welcome.as_mut().map(|w| w.press(f)).is_some()
    }

    pub(super) fn welcome_drag(&mut self, f: [f32; 2]) -> bool {
        self.extras.welcome.as_mut().map(|w| w.drag(f)).is_some()
    }

    pub(super) fn welcome_release(&mut self) -> bool {
        self.extras.welcome.as_mut().map(|w| w.release()).is_some()
    }
}

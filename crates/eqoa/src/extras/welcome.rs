//! The welcome: what a player sees the first time the client is started, over the title
//! and before a login. How they play, how it looks, how large it is, how it fights, and the
//! keys, each with the thing itself beside it as it will be. Once: `FILE` says it was seen,
//! and one who has used the Stone UI before never sees it by itself. Quick Search and
//! `/welcome` bring it up again in the world, less its first question.
//!
//! It draws and is worked by itself, given a canvas, the pointer and the game's key codes:
//! before the world the pregame's host has it (`stone/pregame_host.rs`), in it `extras::play`.

use super::canvas::Canvas;
use super::look::Accent;
use crate::floats::pane::{self, BRONZE, MUTED, Pane};
use crate::floats::{Act, Hit};
use crate::pointer::key as pad;
use crate::settings;
use crate::skin::paint::{DIM, GOLD, WHITE};
use crate::skin::shape::Shape;
use crate::skin::stone::{self, Slab, Theme};

pub const FILE: &str = "welcome.opt";

const W: f32 = 560.0;
const H: f32 = 372.0;
/// Its insides: the room each step has, under the steps' names and over the foot.
const EDGE: f32 = 20.0;
const TOP: f32 = 78.0;
const BODY: [f32; 2] = [W - 2.0 * EDGE, 246.0];

const STEPS: [&str; 5] = ["Play", "Look", "Size", "Combat", "Keys"];
const PLAY: usize = 0;
const LOOK: usize = 1;
const SIZE: usize = 2;
const COMBAT: usize = 3;
const KEYS: usize = 4;

// what is pressed, as `Act::Row`'s number
const NEXT: usize = 1;
const BACK: usize = 2;
const SKIP: usize = 3;
const STEP: usize = 10;
const MODE: usize = 20;
const THEME: usize = 30;
const ACCENT: usize = 40;
const SLIDE: usize = 50;
const USUAL: usize = 55;
const TURN: usize = 60;
const TICK: usize = 70;
const CAP: usize = 100;

const RED: [f32; 4] = [0.86, 0.30, 0.26, 1.0];
const BLUE: [f32; 4] = [0.36, 0.60, 0.95, 1.0];
const GREEN: [f32; 4] = [0.42, 0.78, 0.45, 1.0];

/// How large the HUD is for a new player (`settings::ClientOptions::first_pc`).
const HUD_USUAL: u8 = 85;

/// A thing a key does: its row of `binds::ROWS`, its name, what is said of it, its colour.
type Told = (&'static str, &'static str, &'static str, [f32; 4]);

const TOLD: [Told; 33] = [
    ("walk_forward", "Run forward", "Or hold both mouse buttons to run where you look.", BLUE),
    ("walk_back", "Step back", "Walks backward.", BLUE),
    ("walk_left", "Left", "Steps left, or turns left. You chose which on the Combat step.", BLUE),
    ("walk_right", "Right", "Steps right, or turns right. You chose which on the Combat step.", BLUE),
    ("jump", "Jump", "On servers that have jumping.", BLUE),
    ("autorun", "Autorun", "Keep running by yourself. Press it again to stop.", BLUE),
    ("next_target", "Next enemy", "Targets the closest enemy in front of you, then the next.", RED),
    ("attack", "Attack", "Attacks your target, or loots a corpse.", RED),
    ("target_self", "Yourself", "Targets you. In a fight, sends your heals back to you.", RED),
    ("target_target", "Assist", "Targets whatever your target is fighting.", RED),
    ("cycle_target", "Your side", "You, your group and your pet, one after another.", RED),
    ("talk", "Talk", "Talks to the person you have targeted.", RED),
    ("win_slot1", "Bags", "Everything you carry. Right-click something to wear or use it.", GOLD),
    ("win_slot8", "Character", "What you're wearing, and your stats.", GOLD),
    ("win_slot2", "Abilities", "Your spells. Drag one onto a bar, or click it and pick a slot.", GOLD),
    ("win_slot3", "Quests", "Your quests, and which ones show on the screen.", GOLD),
    ("win_slot4", "Friends", "Your friends, and who is online.", GOLD),
    ("win_slot6", "Who", "Everyone playing right now.", GOLD),
    ("win_slot7", "Group Search", "Find people to play with.", GOLD),
    ("win_slot9", "Auction House", "Buy and sell with other players.", GOLD),
    ("map", "Map", "Drag it around, and click it to set a waypoint.", GOLD),
    ("minimap", "Minimap", "Shows or hides the small map.", GOLD),
    ("quest_helper", "Quest Helper", "Shows where your quests are on the map.", GOLD),
    ("hide_ui", "Hide everything", "Clears the screen for a picture. Press it again to bring it back.", GOLD),
    ("start_menu", "Menu", "Everything else, and Settings. It also closes the window in front.", GOLD),
    ("chat", "Chat", "Type to the tab you're on: Say, Party, Guild and so on.", GREEN),
    ("reply", "Reply", "Answers the last person who messaged you.", GREEN),
    ("tell", "Tell", "Sends someone a private message.", GREEN),
    ("command", "Command", "Starts a command, like /who.", GREEN),
    ("quick_chat", "Quick Actions", "Lines, emotes and your pet. Hold it for a wheel of your favorites.", GREEN),
    ("use", "Quick menu", "Uses what is lit on your quick menu.", RED),
    ("focus_set", "Set focus", "Keeps an eye on your target in a frame of its own.", RED),
    ("focus_target", "Target focus", "Goes back to the one you set as your focus.", RED),
];

/// The keyboard as it is drawn: its rows, each key its name in `binds` and its width.
const BOARD: [&[(&str, f32)]; 6] = [
    &[("escape", 1.3)],
    &[("`", 1.0), ("1", 1.0), ("2", 1.0), ("3", 1.0), ("4", 1.0), ("5", 1.0), ("6", 1.0), ("7", 1.0), ("8", 1.0), ("9", 1.0), ("0", 1.0), ("-", 1.0), ("=", 1.0)],
    &[("tab", 1.4), ("q", 1.0), ("w", 1.0), ("e", 1.0), ("r", 1.0), ("t", 1.0), ("y", 1.0), ("u", 1.0), ("i", 1.0), ("o", 1.0), ("p", 1.0), ("[", 1.0), ("]", 1.0)],
    &[("", 1.7), ("a", 1.0), ("s", 1.0), ("d", 1.0), ("f", 1.0), ("g", 1.0), ("h", 1.0), ("j", 1.0), ("k", 1.0), ("l", 1.0), ("enter", 2.0)],
    &[("shift", 2.2), ("z", 1.0), ("x", 1.0), ("c", 1.0), ("v", 1.0), ("b", 1.0), ("n", 1.0), ("m", 1.0), (",", 1.0), (".", 1.0), ("/", 1.0)],
    &[("ctrl", 1.7), ("", 2.0), ("space", 6.2)],
];

/// What is said of a key that is no row's.
fn also(name: &str) -> Option<(&'static str, &'static str, [f32; 4])> {
    Some(match name {
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "0" => ("Your spell bar", "1 to 0 use the bottom bar. Shift with them uses the one above it.", RED),
        "ctrl" => ("Ctrl + F: Find", "Searches every item, spell, monster, quest and place in the game.", GOLD),
        "shift" => ("Shift", "Shift+C is Class Mastery, Shift+F factions, Shift+X your XP. Shift-click an item to link it in chat.", GOLD),
        _ => return None,
    })
}

/// The key drawn as `name`: what it does as the keys are now.
fn told(name: &str) -> Option<(&'static str, &'static str, [f32; 4])> {
    if let Some(a) = also(name) {
        return Some(a);
    }
    let b = settings::binds();
    let pc = crate::binds::pc_shortcuts();
    TOLD.iter().find(|t| crate::binds::row_named(t.0).and_then(|r| b.profile_key(r, pc)).is_some_and(|k| k == name)).map(|t| (t.1, t.2, t.3))
}

/// What came of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    Done,
}

pub struct Welcome {
    /// Up: it has the pointer and the keys.
    pub up: bool,
    /// in the world, where how one plays is not asked again
    inside: bool,
    step: usize,
    controller: bool,
    /// the row the keys are on, once they are used
    row: usize,
    keyed: bool,
    pointer: Option<[f32; 2]>,
    hits: Vec<Hit>,
    /// a slider held: which, and its ends
    hold: Option<(usize, [f32; 2])>,
    /// the key last pressed or pointed at on the keyboard
    key: Option<&'static str>,
    since: Option<i64>,
    pub left: Option<Left>,
    /// sounds to play (`VIUI::SoundPlay`'s ids)
    pub cues: Vec<i32>,
}

/// Whether it is to come up by itself: never seen, by one who has not used the Stone UI.
pub fn due() -> bool {
    if cfg!(test) {
        return false;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(v) = std::env::var_os("EQOA_WELCOME") {
            return v == "1";
        }
        // driven by a script, or drawn for no one
        if ["EQOA_KEYS", "EQOA_OFFSCREEN", "EQOA_PREGAME_MOUSE", "EQOA_SHOTS"].iter().any(|v| std::env::var_os(v).is_some()) {
            return false;
        }
    }
    let read = |f: &str| settings::store_read(f).map(|b| String::from_utf8_lossy(&b).into_owned());
    read(FILE).is_none() && !used(read("floats.opt").is_some(), &read("client.opt").unwrap_or_default())
}

/// Traces of the Stone UI in the settings: a window put somewhere, or a setting of its own.
fn used(windows: bool, client: &str) -> bool {
    let own = ["theme=", "accent=", "channel_tabs=", "hud_handles=", "popup_windows=", "loot_at_mouse=", "notices=", "loot_notices=", "low_health=", "low_health_sound=", "spell_cues=", "smooth_bars=", "xp_tracker=", "self_cast=", "ally_target=", "hover_card=", "tell_alert="];
    windows || client.lines().any(|l| own.iter().any(|k| l.starts_with(k)))
}

fn change(f: impl FnOnce(&mut settings::ClientOptions)) {
    let mut c = settings::client();
    f(&mut c);
    settings::set_client(c);
}

/// The five things of the Combat step after its keys: on now?
fn ticked(n: usize) -> bool {
    let c = settings::client();
    match n {
        0 => c.self_cast,
        1 => c.ally_target,
        2 => c.low_health > 0,
        _ => c.notices,
    }
}

impl Welcome {
    /// Before the world: up once the title is.
    pub fn first() -> Welcome {
        // what it asks first is answered until it is answered otherwise: the client is made
        // for it, and the rest of the screens are in its look at once
        if let Err(e) = settings::set_ui_mode(true) {
            crate::say(&format!("the interface was not chosen: {e}"));
        }
        Welcome::new(false)
    }

    /// In the world.
    pub fn again() -> Welcome {
        Welcome { up: true, step: LOOK, ..Welcome::new(true) }
    }

    fn new(inside: bool) -> Welcome {
        Welcome { up: false, inside, step: PLAY, controller: false, row: 0, keyed: false, pointer: None, hits: Vec::new(), hold: None, key: None, since: None, left: None, cues: Vec::new() }
    }

    /// Up at step `n`, for a fixture.
    #[cfg(test)]
    pub fn testing(n: usize, key: Option<&'static str>) -> Welcome {
        Welcome { up: true, step: n, key, since: Some(-1000), ..Welcome::new(false) }
    }

    /// Where a button is: "next", "slate", "size" (the first slider's right end).
    #[cfg(test)]
    pub fn testing_at(&self, what: &str) -> [f32; 2] {
        let n = match what {
            "next" => NEXT,
            "slate" => THEME + 1,
            _ => SLIDE,
        };
        let r = self.hits.iter().rev().find(|h| h.act == Act::Row(n)).unwrap_or_else(|| panic!("no {what}")).rect;
        [if n == SLIDE { r[2] - 6.0 } else { (r[0] + r[2]) / 2.0 }, (r[1] + r[3]) / 2.0]
    }

    fn first_step(&self) -> usize {
        if self.inside { LOOK } else { PLAY }
    }

    fn last(&self) -> bool {
        self.step == KEYS || self.controller
    }

    fn go(&mut self, step: usize) {
        if step != self.step {
            (self.step, self.row, self.hold, self.key) = (step, 0, None, None);
            self.cues.push(11);
        }
    }

    fn next(&mut self) {
        if self.last() { self.finish() } else { self.go(self.step + 1) }
    }

    fn back(&mut self) {
        if self.step > self.first_step() {
            self.go(self.step - 1);
        }
    }

    /// All of it as chosen kept, and never up by itself again.
    fn finish(&mut self) {
        if self.controller && let Err(e) = settings::set_ui_mode(false) {
            crate::say(&format!("the interface was not chosen: {e}"));
        }
        for r in [settings::save_client(), settings::store_write(FILE, b"seen\n")] {
            if let Err(e) = r {
                crate::say(&format!("the welcome's choices were not kept: {e}"));
            }
        }
        self.cues.push(13);
        (self.up, self.left) = (false, Some(Left::Done));
    }

    // ---- the pointer and the keys ------------------------------------------------

    pub fn hover(&mut self, p: Option<[f32; 2]>) {
        self.pointer = p;
        if self.step == KEYS && let Some(n) = p.and_then(|p| self.at(p)).filter(|&n| n >= CAP) {
            self.key = cap(n - CAP);
        }
    }

    fn at(&self, p: [f32; 2]) -> Option<usize> {
        self.hits.iter().rev().find(|h| crate::floats::has(h.rect, p)).and_then(|h| match h.act {
            Act::Row(n) => Some(n),
            _ => None,
        })
    }

    /// The left button down.
    pub fn press(&mut self, p: [f32; 2]) {
        self.hover(Some(p));
        self.keyed = false;
        let Some(n) = self.at(p) else { return };
        match n {
            NEXT => self.next(),
            BACK => self.back(),
            SKIP => self.finish(),
            STEP..MODE => self.go(n - STEP),
            MODE..THEME => self.choose_mode(n == MODE + 1),
            THEME..ACCENT => self.choose_theme(n == THEME + 1),
            ACCENT..SLIDE => self.choose_accent(n - ACCENT),
            SLIDE..USUAL => {
                if let Some(h) = self.hits.iter().rev().find(|h| h.act == Act::Row(n)) {
                    self.hold = Some((n - SLIDE, [h.rect[0] + 5.0, h.rect[2] - 5.0]));
                    self.drag(p);
                }
            }
            USUAL..TURN => {
                self.slide(n - USUAL, if n == USUAL { HUD_USUAL } else { settings::CHAT_TEXT_GAME });
            }
            TURN..TICK => self.turn(n == TURN + 1),
            TICK..CAP => self.tick(n - TICK),
            _ => self.cues.push(11),
        }
    }

    pub fn drag(&mut self, p: [f32; 2]) -> bool {
        self.pointer = Some(p);
        let Some((n, [x0, x1])) = self.hold else { return false };
        let t = ((p[0] - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0);
        let (lo, hi, step) = range(n);
        let v = lo as f32 + t * (hi - lo) as f32;
        self.slide(n, ((v / step as f32).round() * step as f32).clamp(lo as f32, hi as f32) as u8);
        true
    }

    pub fn release(&mut self) -> bool {
        self.hold.take().is_some()
    }

    fn choose_mode(&mut self, controller: bool) {
        if self.controller != controller {
            self.controller = controller;
            self.cues.push(11);
        }
    }

    fn choose_theme(&mut self, slate: bool) {
        let to = if slate { Theme::Slate } else { Theme::Stone };
        if settings::client().theme != to {
            change(|c| c.theme = to);
            self.cues.push(11);
        }
    }

    fn choose_accent(&mut self, n: usize) {
        if let Some(&a) = Accent::ALL.get(n).filter(|&&a| a != settings::client().accent) {
            change(|c| c.accent = a);
            self.cues.push(11);
        }
    }

    fn slide(&mut self, n: usize, v: u8) {
        if value(n) != v {
            change(|c| if n == 0 { c.hud_scale = v } else { c.chat_text_size = v });
            self.cues.push(11);
        }
    }

    fn turn(&mut self, turn: bool) {
        if settings::client().ad_turn != turn {
            change(|c| c.ad_turn = turn);
            self.cues.push(11);
        }
    }

    fn tick(&mut self, n: usize) {
        change(|c| match n {
            0 => c.self_cast = !c.self_cast,
            1 => c.ally_target = !c.ally_target,
            2 => c.low_health = if c.low_health > 0 { 0 } else { 30 },
            _ => c.notices = !c.notices,
        });
        self.cues.push(11);
    }

    /// A key down, the game's code for it (a pad's button, the keyboard's).
    pub fn key(&mut self, k: i32) {
        // the last step's keyboard shows what is pressed on it
        if self.step == KEYS && !self.controller {
            let name = match k {
                9 => Some("tab"),
                32 => Some("space"),
                _ => u8::try_from(k).ok().filter(|b| (33..127).contains(b)).and_then(|b| {
                    let c = (b as char).to_ascii_lowercase();
                    let c = "!@#$%^&*()".find(c).map_or(c, |i| "1234567890".as_bytes()[i] as char);
                    BOARD.iter().flat_map(|r| r.iter()).map(|c| c.0).find(|n| n.len() == 1 && n.starts_with(c))
                }),
            };
            if let Some(n) = name {
                self.key = Some(n);
                self.cues.push(11);
                return;
            }
        }
        match k {
            13 | pad::CROSS | pad::START => self.next(),
            27 | 8 | pad::TRIANGLE | pad::CIRCLE => {
                if self.inside && k == 27 { self.finish() } else { self.back() }
            }
            17 | pad::LEFT => self.across(-1),
            18 | pad::RIGHT => self.across(1),
            19 | pad::UP => self.down(-1),
            20 | 9 | pad::DOWN => self.down(1),
            32 | pad::SQUARE => self.across(0),
            _ => {}
        }
    }

    fn rows(&self) -> usize {
        match self.step {
            LOOK | SIZE => 2,
            COMBAT => 5,
            _ => 1,
        }
    }

    fn down(&mut self, d: i32) {
        self.keyed = true;
        self.row = (self.row as i32 + d).rem_euclid(self.rows() as i32) as usize;
    }

    /// The row the keys are on a step to a side (0: the other of two, the next of several).
    fn across(&mut self, d: i32) {
        self.keyed = true;
        let to = |now: bool| if d == 0 { !now } else { d > 0 };
        match (self.step, self.row) {
            (PLAY, _) => self.choose_mode(to(self.controller)),
            (LOOK, 0) => self.choose_theme(to(settings::client().theme == Theme::Slate)),
            (LOOK, _) => {
                let i = Accent::ALL.iter().position(|&a| a == settings::client().accent).unwrap_or(0) as i32;
                self.choose_accent((i + if d == 0 { 1 } else { d }).rem_euclid(Accent::ALL.len() as i32) as usize);
            }
            (SIZE, n) => {
                let (lo, hi, step) = range(n);
                self.slide(n, (value(n) as i32 + d * step as i32).clamp(lo as i32, hi as i32) as u8);
            }
            (COMBAT, 0) => self.turn(to(settings::client().ad_turn)),
            (COMBAT, n) => {
                if d == 0 || ticked(n - 1) != (d > 0) {
                    self.tick(n - 1);
                }
            }
            _ => {}
        }
    }

    // ---- as it is drawn ------------------------------------------------------------

    pub fn draw(&mut self, c: &mut Canvas, now: i64) {
        let t = ((now - *self.since.get_or_insert(now)) as f32 / 260.0).clamp(0.0, 1.0);
        let [x0, y0, x1, y1] = c.screen();
        c.alpha = t;
        c.rect([x0, y0, x1 - x0, y1 - y0], [0.0, 0.0, 0.0, 0.78]);
        let (x, y) = (320.0 - W / 2.0, 224.0 - H / 2.0 + (1.0 - t) * 10.0);
        c.shape(Shape::Soft, [x - 24.0, y - 14.0, W + 48.0, H + 48.0], 24.0, [0.0, 0.0, 0.0, 0.7]);
        pane::card(c, [x, y, W, H], 8.0);
        let mut hits = std::mem::take(&mut self.hits);
        hits.clear();
        {
            let mut all = Pane::over(c, &mut hits, self.pointer);
            let mut p = all.part([x, y, W, H]);
            self.head(&mut p);
            {
                let mut b = p.part([EDGE, TOP, BODY[0], BODY[1]]);
                match self.step {
                    PLAY => self.play(&mut b),
                    LOOK => self.look(&mut b),
                    SIZE => self.size(&mut b),
                    COMBAT => self.combat(&mut b),
                    _ => self.keys(&mut b),
                }
            }
            self.foot(&mut p);
        }
        self.hits = hits;
        c.alpha = 1.0;
    }

    /// The title between its flourishes, and the steps under it: a stone each, the ones
    /// done and the one here lit.
    fn head(&self, p: &mut Pane) {
        let title = if self.inside { "Your Stone UI" } else { "Welcome to the Stone UI" };
        let tw = p.bold_width(1.0, title);
        let tx = (W - tw) / 2.0;
        p.bold(tx + 1.0, 11.2, 1.0, [0.0, 0.0, 0.0, 0.8], title);
        p.bold(tx, 10.0, 1.0, GOLD, title);
        for (a, b, left) in [(tx - 96.0, tx - 11.0, true), (tx + tw + 11.0, tx + tw + 96.0, false)] {
            let [a, b] = p.across(a, b);
            let y = p.placed([0.0, 23.0, 0.0, 0.0])[1];
            pane::flourish(p.c, a, b, y, 1.2, [BRONZE[0], BRONZE[1], BRONZE[2], 0.95], left);
        }
        if self.controller {
            return;
        }
        let from = self.first_step();
        let n = STEPS.len() - from;
        const APART: f32 = 88.0;
        let x0 = W / 2.0 - APART * (n - 1) as f32 / 2.0;
        p.rect([x0, 48.6, APART * (n - 1) as f32, 1.0], [0.0, 0.0, 0.0, 0.8]);
        p.rect([x0, 49.6, APART * (n - 1) as f32, 0.7], [0.80, 0.77, 0.68, 0.20]);
        let done = (self.step - from) as f32;
        p.rect([x0, 48.6, APART * done, 1.2], [BRONZE[0] * 1.3, BRONZE[1] * 1.3, BRONZE[2] * 1.3, 1.0]);
        for (i, word) in STEPS.iter().enumerate().skip(from) {
            let cx = x0 + APART * (i - from) as f32;
            let at = [cx - 34.0, 40.0, 68.0, 32.0];
            let (here, lit) = (i == self.step, p.on(at));
            let d = if here { 6.2 } else { 4.6 };
            let gem = |p: &mut Pane, d: f32, c: [f32; 4]| p.poly([[cx - d, 49.0], [cx, 49.0 - d], [cx + d, 49.0], [cx, 49.0 + d]], c);
            if here {
                p.shape(Shape::Glow, [cx - 15.0, 34.0, 30.0, 30.0], 0.0, [GOLD[0], GOLD[1], GOLD[2], 0.38]);
            }
            gem(p, d + 1.6, [0.0, 0.0, 0.0, 0.95]);
            gem(p, d, if here || lit { GOLD } else if i < self.step { [BRONZE[0] * 1.4, BRONZE[1] * 1.4, BRONZE[2] * 1.4, 1.0] } else { [0.34, 0.33, 0.31, 1.0] });
            if !here {
                gem(p, d - 1.8, if i < self.step { GOLD } else { [0.16, 0.155, 0.145, 1.0] });
            }
            p.center(cx, 57.0, 0.54, if here { GOLD } else if lit { WHITE } else { DIM }, word);
            p.hit(at, Act::Row(STEP + i));
        }
    }

    fn foot(&self, p: &mut Pane) {
        let y = H - 38.0;
        p.rule(EDGE, y - 8.0, W - 2.0 * EDGE);
        if !self.last() || self.inside {
            let word = if self.inside { "Close" } else { "Skip" };
            p.button([EDGE, y, 64.0, 20.0], word, false, Act::Row(SKIP));
            if !self.inside {
                p.text(EDGE + 72.0, y + 4.4, 0.50, MUTED, "You can change all of this later.");
            }
        }
        let word = if !self.last() { "Next" } else if self.inside { "Done" } else { "Start Playing" };
        let w = if self.last() && !self.inside { 124.0 } else { 96.0 };
        p.button([W - EDGE - w, y, w, 20.0], word, true, Act::Row(NEXT));
        if self.step > self.first_step() {
            p.button([W - EDGE - w - 70.0, y, 64.0, 20.0], "Back", false, Act::Row(BACK));
        }
    }

    /// A question over a step, and a line under it.
    fn ask(p: &mut Pane, words: &str, more: &str) {
        p.center(BODY[0] / 2.0, 0.0, 0.74, WHITE, words);
        p.center(BODY[0] / 2.0, 17.5, 0.54, DIM, more);
    }

    /// Something to choose, `at`: its hollow, lit where it is the one.
    fn pick(&self, p: &mut Pane, at: [f32; 4], chosen: bool, row: usize, act: usize) {
        let on = p.on(at);
        p.well(at);
        let [x, y, w, h] = at;
        if chosen {
            p.shape(Shape::Down, [x + 1.0, y + 1.0, w - 2.0, h * 0.55], 0.0, [GOLD[0], GOLD[1], GOLD[2], 0.13]);
        }
        let ring = if chosen { GOLD } else if on { [BRONZE[0] * 1.4, BRONZE[1] * 1.4, BRONZE[2] * 1.4, 1.0] } else { [0.0; 4] };
        for d in [0.0, 0.8] {
            p.shape(Shape::Ring, [x - 1.0 + d, y - 1.0 + d, w + 2.0 - 2.0 * d, h + 2.0 - 2.0 * d], 4.0, ring);
        }
        if self.keyed && self.row == row && chosen {
            p.shape(Shape::Ring, [x - 4.0, y - 4.0, w + 8.0, h + 8.0], 6.0, [GOLD[0], GOLD[1], GOLD[2], 0.5]);
        }
        p.hit(at, Act::Row(act));
    }

    // ---- 1: how one plays -----------------------------------------------------------

    fn play(&self, p: &mut Pane) {
        Self::ask(p, "How do you want to play?", "This client is made for a mouse and keyboard. The original controller menus are still here too.");
        let w = (BODY[0] - 16.0) / 2.0;
        for (n, name, a, b) in [(0, "Mouse and Keyboard", "Windows you can move, hotkeys, and", "everything a click away"), (1, "Controller", "The original game's menus,", "made for a gamepad")] {
            let at = [n as f32 * (w + 16.0), 42.0, w, 196.0];
            let chosen = self.controller == (n == 1);
            self.pick(p, at, chosen, 0, MODE + n);
            if chosen {
                seal(p, at[0] + w - 13.0, at[1] + 13.0);
            }
            let mut q = p.part(at);
            if n == 0 { desk(&mut q, w / 2.0, 62.0) } else { gamepad(&mut q, w / 2.0, 64.0) }
            let tw = q.bold_width(0.76, name);
            q.bold((w - tw) / 2.0, 126.0, 0.76, if chosen { GOLD } else { WHITE }, name);
            q.center(w / 2.0, 149.0, 0.54, if chosen { WHITE } else { DIM }, a);
            q.center(w / 2.0, 162.0, 0.54, if chosen { WHITE } else { DIM }, b);
        }
    }

    // ---- 2: how it looks ------------------------------------------------------------

    fn look(&self, p: &mut Pane) {
        Self::ask(p, "Pick your look", "This is how it will look in the game.");
        let w = (BODY[0] - 16.0) / 2.0;
        let now = settings::client();
        for (n, name) in [(0usize, "Stone"), (1, "Slate")] {
            let at = [n as f32 * (w + 16.0), 40.0, w, 146.0];
            let slate = n == 1;
            let chosen = (now.theme == Theme::Slate) == slate;
            self.pick(p, at, chosen, 0, THEME + n);
            let mut q = p.part(at);
            stone::as_if(!slate, || sample(&mut q, w));
            let tw = q.bold_width(0.70, name);
            q.bold((w - tw) / 2.0, 125.0, 0.70, if chosen { GOLD } else { WHITE }, name);
            if chosen {
                seal(&mut q, w - 14.0, 132.0);
            }
        }
        // the accent: a stone of each
        let y = 198.0;
        p.text(0.0, y + 9.0, 0.58, WHITE, "Color");
        let each = (BODY[0] - 52.0) / Accent::ALL.len() as f32;
        for (n, a) in Accent::ALL.into_iter().enumerate() {
            let at = [52.0 + n as f32 * each, y, each - 6.0, 34.0];
            let (chosen, on) = (now.accent == a, p.on(at));
            let [r, g, b] = a.shade([1.0, 0.78, 0.36]);
            if chosen || on {
                p.rect(at, [BRONZE[0], BRONZE[1], BRONZE[2], if chosen { 0.30 } else { 0.18 }]);
            }
            // (not dyed again by the accent that is on: a hair off the skin's own gold)
            let c = [(r * 0.985).min(1.0), g * 0.985, b * 0.985, 1.0];
            let (cx, cy) = (at[0] + at[2] / 2.0, y + 11.5);
            p.poly([[cx - 9.0, cy], [cx, cy - 9.0], [cx + 9.0, cy], [cx, cy + 9.0]], [0.0, 0.0, 0.0, 0.95]);
            p.poly([[cx - 7.4, cy], [cx, cy - 7.4], [cx + 7.4, cy], [cx, cy + 7.4]], c);
            p.poly([[cx - 7.4, cy], [cx, cy - 7.4], [cx, cy], [cx, cy]], [1.0, 1.0, 1.0, 0.35]);
            p.poly([[cx, cy], [cx + 7.4, cy], [cx, cy + 7.4], [cx, cy + 7.4]], [0.0, 0.0, 0.0, 0.28]);
            p.center(cx, y + 20.6, 0.50, if chosen { GOLD } else if on { WHITE } else { DIM }, a.name());
            if chosen {
                p.shape(Shape::Ring, at, 3.0, if self.keyed && self.row == 1 { WHITE } else { GOLD });
            }
            p.hit(at, Act::Row(ACCENT + n));
        }
    }

    // ---- 3: how large ---------------------------------------------------------------

    fn size(&self, p: &mut Pane) {
        Self::ask(p, "Make it a comfortable size", "Drag until it is easy to read. This is how large it will be on your screen.");
        let at = [0.0, 40.0, BODY[0], 132.0];
        p.well(at);
        let k = value(0) as f32 / 100.0;
        // the player's frame and the chat, each as large as they will be
        {
            let mut q = p.part([10.0, 40.0, 220.0, 132.0]);
            let (fw, fh) = (138.0 * k, 67.0 * k);
            frame(&mut q, [8.0, (132.0 - fh) / 2.0, fw, fh], k, "Your Name", "Lv 12", true);
        }
        {
            let left = 236.0;
            let mut q = p.part([left, 40.0, BODY[0] - left - 8.0, 132.0]);
            let s = settings::chat_text_scale() * k;
            let line = (24.0 * s).max(8.0);
            let said = [("Edrulian: ", "anyone for Permafrost?", [0.35, 0.95, 0.80, 1.0]), ("Sorinthe: ", "pulling two, heal me", [0.60, 0.62, 1.0, 1.0]), ("Vaelstor: ", "ready when you are", WHITE), ("", "You hit a gnoll for 24.", [0.86, 0.84, 0.78, 1.0]), ("Isolde: ", "got room for one more?", [1.0, 0.62, 1.0, 1.0])];
            let n = ((112.0 / line) as usize).clamp(1, said.len());
            let y0 = (132.0 - n as f32 * line) / 2.0;
            for (i, (who, what, c)) in said.iter().take(n).enumerate() {
                let y = y0 + i as f32 * line;
                let s1 = q.fit(s, &format!("{who}{what}"), BODY[0] - left - 14.0);
                q.text(0.0, y, s, *c, &s1);
            }
        }
        for (n, name, more) in [(0usize, "Frames and bars", "Your health, target, group and spell bars"), (1, "Chat text", "The words in the chat box")] {
            let y = 182.0 + n as f32 * 32.0;
            let (lo, hi, _) = range(n);
            let v = value(n);
            if self.keyed && self.row == n {
                p.rect([-4.0, y - 2.0, BODY[0] + 8.0, 30.0], [BRONZE[0], BRONZE[1], BRONZE[2], 0.22]);
            }
            p.text(0.0, y, 0.60, WHITE, name);
            p.text(0.0, y + 13.0, 0.48, DIM, more);
            let bar = [212.0, y + 9.0, 206.0, 5.0];
            p.rect([bar[0] - 0.7, bar[1] - 0.7, bar[2] + 1.4, bar[3] + 1.4], [0.0, 0.0, 0.0, 0.95]);
            let at = |v: u8| (v - lo) as f32 / (hi - lo) as f32;
            let t = at(v);
            p.rect([bar[0], bar[1], bar[2] * t, bar[3]], [0.82, 0.60, 0.20, 1.0]);
            p.rect([bar[0], bar[1], bar[2] * t, 1.5], [1.0, 1.0, 1.0, 0.22]);
            // where it is for most
            let usual = if n == 0 { HUD_USUAL } else { settings::CHAT_TEXT_GAME };
            let ux = bar[0] + bar[2] * at(usual);
            p.rect([ux - 0.5, bar[1] + 6.4, 1.0, 3.6], DIM);
            let kx = bar[0] + bar[2] * t;
            let hold = [bar[0] - 5.0, y, bar[2] + 10.0, 24.0];
            let on = p.on(hold) || self.hold.is_some_and(|h| h.0 == n);
            p.shape(Shape::Round, [kx - 4.2, y + 4.0, 8.4, 15.0], 2.4, [0.0, 0.0, 0.0, 0.95]);
            p.shape(Shape::Round, [kx - 3.2, y + 5.0, 6.4, 13.0], 1.8, if on { GOLD } else { [BRONZE[0] * 1.5, BRONZE[1] * 1.5, BRONZE[2] * 1.5, 1.0] });
            p.hit(hold, Act::Row(SLIDE + n));
            let word = if n == 0 { format!("{v}%") } else { format!("{v}") };
            p.right(456.0, y + 5.0, 0.60, WHITE, &word);
            if v == usual {
                p.right(BODY[0], y + 6.0, 0.50, MUTED, "Usual");
            } else {
                p.button([BODY[0] - 52.0, y + 4.0, 52.0, 16.0], "Usual", false, Act::Row(USUAL + n));
            }
        }
    }

    // ---- 4: how it fights -----------------------------------------------------------

    fn combat(&self, p: &mut Pane) {
        Self::ask(p, "How it feels in a fight", "These are set the way most people like them. Change any you want.");
        const ROW: f32 = 40.0;
        let turn = settings::client().ad_turn;
        let rows: [(&str, &str); 5] = [
            ("The A and D keys", "Hold the right mouse button to look around while you move."),
            ("Heals and buffs land on you", "With an enemy targeted, they go on you and you keep fighting."),
            ("Click a teammate to heal them", "Your heals go to them, and the enemy stays your target."),
            ("Low health warning", "The edges of the screen glow red when you're in trouble."),
            ("Pop-up notices", "A small card for loot, levels, mail and quests."),
        ];
        for (n, (name, more)) in rows.into_iter().enumerate() {
            let y = 38.0 + n as f32 * (ROW + 1.6);
            let at = [0.0, y, BODY[0], ROW];
            p.well(at);
            let on = n > 0 && p.on(at);
            if on || (self.keyed && self.row == n) {
                p.rect([1.0, y + 1.0, BODY[0] - 2.0, ROW - 2.0], [BRONZE[0], BRONZE[1], BRONZE[2], 0.24]);
                p.rect([0.8, y + 1.0, 1.7, ROW - 2.0], GOLD);
            }
            p.text(12.0, y + 6.0, 0.62, if on { GOLD } else { WHITE }, name);
            p.text(12.0, y + 21.6, 0.52, DIM, more);
            if n == 0 {
                let bw = 82.0;
                for (k, word) in [(0usize, "Step sideways"), (1, "Turn")] {
                    p.button([BODY[0] - 10.0 - (2 - k) as f32 * (bw + 4.0) + 4.0, y + 10.5, bw, 19.0], word, turn == (k == 1), Act::Row(TURN + k));
                }
            } else {
                let is = ticked(n - 1);
                p.right(BODY[0] - 32.0, y + 13.0, 0.56, if is { WHITE } else { MUTED }, if is { "On" } else { "Off" });
                p.tick(BODY[0] - 26.0, y + 13.0, 14.0, is, on);
                p.hit(at, Act::Row(TICK + n - 1));
            }
        }
    }

    // ---- 5: the keys ----------------------------------------------------------------

    fn keys(&self, p: &mut Pane) {
        Self::ask(p, "The keys to know", "Press any key, or point at one, to see what it does.");
        const KEY: [f32; 2] = [24.6, 21.0];
        const GAP: f32 = 2.4;
        let y0 = 38.0;
        let mut n = 0;
        for (r, row) in BOARD.iter().enumerate() {
            let mut x = 0.0;
            for &(name, w) in *row {
                let w = w * KEY[0] + (w - 1.0).max(0.0) * GAP;
                let at = [x, y0 + r as f32 * (KEY[1] + GAP), w, KEY[1]];
                x += w + GAP;
                if name.is_empty() {
                    continue;
                }
                let what = told(name);
                let lit = self.key == Some(name) || p.on(at);
                let word = match name {
                    "escape" => "Esc",
                    "tab" => "Tab",
                    "enter" => "Enter",
                    "shift" => "Shift",
                    "ctrl" => "Ctrl",
                    "space" => "Space",
                    n => n,
                };
                keycap(p, at, &if word.len() == 1 { word.to_uppercase() } else { word.to_string() }, what.map(|t| t.2), lit);
                p.hit(at, Act::Row(CAP + n));
                n += 1;
            }
        }
        // the colours
        let ly = y0 + 5.2;
        let mut lx = 62.0;
        for (c, word) in [(BLUE, "Moving"), (RED, "Fighting"), (GOLD, "Windows"), (GREEN, "Talking")] {
            p.shape(Shape::Round, [lx, ly + 1.4, 8.0, 8.0], 2.0, [0.0, 0.0, 0.0, 0.9]);
            p.shape(Shape::Round, [lx + 0.9, ly + 2.3, 6.2, 6.2], 1.5, c);
            p.text(lx + 12.0, ly - 0.6, 0.50, DIM, word);
            lx += 12.0 + p.width(0.50, word) + 16.0;
        }
        // the mouse, at the side
        let mx = 372.0;
        let mw = BODY[0] - mx;
        p.well([mx, y0, mw, 138.0]);
        p.text(mx + 10.0, y0 + 5.0, 0.58, GOLD, "Mouse");
        for (i, (a, b)) in [("Left-click", "Target"), ("Right-click", "Talk, loot, or see drops"), ("Hold right", "Look around"), ("Wheel", "Zoom in and out"), ("Point at gear", "What you'd gain or lose")].into_iter().enumerate() {
            let y = y0 + 21.0 + i as f32 * 23.0;
            p.text(mx + 10.0, y, 0.54, WHITE, a);
            p.text(mx + 10.0, y + 10.8, 0.48, DIM, b);
        }
        // what the one pressed does
        let iy = y0 + 6.0 * (KEY[1] + GAP) + 5.0;
        let at = [0.0, iy, BODY[0], BODY[1] - iy];
        p.parchment(at);
        let ink = if stone::on() { [0.28, 0.10, 0.06, 1.0] } else { GOLD };
        let body = if stone::on() { [0.20, 0.15, 0.10, 1.0] } else { WHITE };
        // (the lettering's colours are for stone: on parchment they are put as they are)
        let mut put = |p: &mut Pane, x: f32, y: f32, k: f32, c: [f32; 4], s: &str| {
            let [px, py, ..] = p.placed([x, y, 0.0, 0.0]);
            plain(p.c, px, py, k, c, s);
        };
        match self.key.and_then(|k| told(k).map(|t| (k, t))) {
            Some((k, (name, what, c))) => {
                let word = match k {
                    "escape" => "Esc".to_string(),
                    k if k.len() == 1 => k.to_uppercase(),
                    k => k[..1].to_uppercase() + &k[1..],
                };
                let kw = (p.width(0.62, &word) + 16.0).max(28.0);
                keycap(p, [12.0, iy + (at[3] - 25.0) / 2.0, kw, 25.0], &word, Some(c), true);
                put(p, 24.0 + kw, iy + at[3] / 2.0 - 17.0, 0.68, ink, name);
                put(p, 24.0 + kw, iy + at[3] / 2.0 + 0.5, 0.56, body, what);
            }
            None => {
                let (a, b) = match self.key {
                    Some(_) => ("Nothing yet", "This key is free. Give it a job in Settings, under Controls."),
                    None => ("Two more things", "Rest the mouse on any part of the screen to move or resize it. Ctrl+F finds anything in the game."),
                };
                put(p, 16.0, iy + at[3] / 2.0 - 17.0, 0.68, ink, a);
                put(p, 16.0, iy + at[3] / 2.0 + 0.5, 0.56, body, b);
            }
        }
    }
}

/// The seal on what is chosen, about `cx`, `cy`.
fn seal(p: &mut Pane, cx: f32, cy: f32) {
    p.shape(Shape::Round, [cx - 7.5, cy - 7.5, 15.0, 15.0], 7.5, [0.0, 0.0, 0.0, 0.9]);
    p.shape(Shape::Round, [cx - 6.5, cy - 6.5, 13.0, 13.0], 6.5, [BRONZE[0] * 1.2, BRONZE[1] * 1.2, BRONZE[2] * 1.2, 1.0]);
    let t = |u: f32, v: f32| [cx - 5.0 + 10.0 * u, cy - 5.0 + 10.0 * v];
    let ink = [1.0, 0.96, 0.84, 1.0];
    p.poly([t(0.14, 0.52), t(0.28, 0.38), t(0.45, 0.60), t(0.41, 0.82)], ink);
    p.poly([t(0.41, 0.82), t(0.39, 0.58), t(0.76, 0.16), t(0.90, 0.30)], ink);
}

/// The key drawn `n`th on the keyboard.
fn cap(n: usize) -> Option<&'static str> {
    BOARD.iter().flat_map(|r| r.iter()).map(|c| c.0).filter(|n| !n.is_empty()).nth(n)
}

/// A slider's least, most and step: the HUD's size, the chat's text.
fn range(n: usize) -> (u8, u8, u8) {
    if n == 0 { (60, settings::HUD_SCALE_MAX, 5) } else { (settings::CHAT_TEXT_MIN, settings::CHAT_TEXT_MAX, 1) }
}

fn value(n: usize) -> u8 {
    let c = settings::client();
    let (lo, hi, _) = range(n);
    if n == 0 { c.hud_scale } else { c.chat_text_size }.clamp(lo, hi)
}

/// Words in the colour given, whatever the theme makes of the skin's.
fn plain(c: &mut Canvas, x: f32, y: f32, scale: f32, ink: [f32; 4], s: &str) {
    c.raw_text(x, y, scale, ink, s);
}

/// A key's cap: stone, washed with what it is for (`None`: nothing).
fn keycap(p: &mut Pane, at: [f32; 4], word: &str, wash: Option<[f32; 4]>, lit: bool) {
    let [x, y, w, h] = at;
    p.shape(Shape::Round, [x - 0.5, y + 0.8, w + 1.0, h + 1.2], 3.0, [0.0, 0.0, 0.0, 0.85]);
    let c = wash.unwrap_or([0.5, 0.5, 0.5, 1.0]);
    let k = if lit { 1.5 } else if wash.is_some() { 1.0 } else { 0.62 };
    if stone::on() {
        let t = |v: f32| (0.30 + 0.75 * v) * k;
        let tint = if wash.is_some() { [t(c[0]), t(c[1]), t(c[2]), 1.0] } else { [0.52 * k, 0.51 * k, 0.49 * k, 1.0] };
        p.shape(Shape::Block(Slab::Light), at, 0.0, tint);
        p.shape(Shape::Up, [x + 0.8, y + h * 0.45, w - 1.6, h * 0.55 - 0.8], 0.0, [0.0, 0.0, 0.0, 0.40]);
    } else {
        p.shape(Shape::Round, at, 3.0, if wash.is_some() { [c[0] * 0.42 * k, c[1] * 0.42 * k, c[2] * 0.42 * k, 1.0] } else { [0.085 * k, 0.10 * k, 0.142 * k, 1.0] });
        p.shape(Shape::Ring, at, 3.0, [c[0], c[1], c[2], if wash.is_some() { 0.7 } else { 0.25 }]);
    }
    if lit {
        p.shape(Shape::Ring, at, 2.5, WHITE);
    }
    let k = if word.chars().count() > 1 { 0.50 } else { 0.60 };
    let ink = if wash.is_some() || lit { WHITE } else { MUTED };
    p.middle([x + 0.6, y + 0.8, w, h], k, [0.0, 0.0, 0.0, 0.85], word);
    p.middle(at, k, ink, word);
}

/// A keyboard's corner and a mouse, about `cx`, `cy`.
fn desk(p: &mut Pane, cx: f32, cy: f32) {
    let (kw, kh, g) = (27.0, 25.0, 3.0);
    let x0 = cx - 76.0;
    for (r, (off, keys)) in [(9.0, ["Q", "W", "E"]), (0.0, ["A", "S", "D"])].into_iter().enumerate() {
        for (i, k) in keys.into_iter().enumerate() {
            let at = [x0 + off + i as f32 * (kw + g), cy - 30.0 + r as f32 * (kh + g), kw, kh];
            keycap(p, at, k, matches!(k, "W" | "A" | "S" | "D").then_some(BLUE), false);
        }
    }
    keycap(p, [x0 + 4.0, cy - 30.0 + 2.0 * (kh + g), 3.0 * kw + 2.0 * g + 4.0, 15.0], "", None, false);
    // the mouse, its cord, its two buttons and the wheel
    let (mx, my, mw, mh) = (cx + 36.0, cy - 27.0, 40.0, 64.0);
    p.shape(Shape::Round, [mx + mw / 2.0 - 1.4, my - 17.0, 2.8, 20.0], 1.4, [0.30, 0.29, 0.27, 1.0]);
    p.shape(Shape::Soft, [mx - 7.0, my - 2.0, mw + 14.0, mh + 14.0], 16.0, [0.0, 0.0, 0.0, 0.7]);
    p.shape(Shape::Ring, [mx - 1.0, my - 1.0, mw + 2.0, mh + 2.0], 19.0, [0.0, 0.0, 0.0, 1.0]);
    let body = |c: f32| [c, c * 0.97, c * 0.91, 1.0];
    disc(p, [mx, my, mw, mh], 19.0, body(0.52));
    disc(p, [mx + 1.4, my + 1.4, mw - 2.8, mh - 2.8], 17.6, body(0.38));
    p.rect([mx + 1.6, my + 25.0, mw - 3.2, 1.2], [0.0, 0.0, 0.0, 0.8]);
    p.rect([mx + 1.6, my + 26.2, mw - 3.2, 0.8], [1.0, 0.97, 0.88, 0.14]);
    p.rect([mx + mw / 2.0 - 0.6, my + 2.0, 1.2, 23.0], [0.0, 0.0, 0.0, 0.8]);
    disc(p, [mx + mw / 2.0 - 3.4, my + 8.0, 6.8, 13.0], 3.4, [0.0, 0.0, 0.0, 1.0]);
    disc(p, [mx + mw / 2.0 - 2.4, my + 9.0, 4.8, 11.0], 2.4, GOLD);
}

/// A controller about `cx`, `cy`.
fn gamepad(p: &mut Pane, cx: f32, cy: f32) {
    let body = |c: f32| [c, c * 0.97, c * 0.91, 1.0];
    let whole = |p: &mut Pane, d: f32, c: [f32; 4]| {
        disc(p, [cx - 60.0 + d, cy - 27.0 + d, 50.0 - 2.0 * d, 62.0 - 2.0 * d], 22.0 - d, c);
        disc(p, [cx + 10.0 + d, cy - 27.0 + d, 50.0 - 2.0 * d, 62.0 - 2.0 * d], 22.0 - d, c);
        disc(p, [cx - 44.0 + d, cy - 27.0 + d, 88.0 - 2.0 * d, 42.0 - 2.0 * d], 14.0 - d, c);
    };
    p.shape(Shape::Soft, [cx - 72.0, cy - 32.0, 144.0, 82.0], 20.0, [0.0, 0.0, 0.0, 0.7]);
    whole(p, -1.2, [0.0, 0.0, 0.0, 1.0]);
    whole(p, 0.0, body(0.50));
    whole(p, 1.4, body(0.36));
    // the cross, the four buttons, the two sticks
    let (dx, dy) = (cx - 36.0, cy - 7.0);
    for at in [[dx - 11.0, dy - 3.8, 22.0, 7.6], [dx - 3.8, dy - 11.0, 7.6, 22.0]] {
        p.rect(at, [0.06, 0.055, 0.05, 1.0]);
    }
    let (bx, by) = (cx + 36.0, cy - 7.0);
    for (x, y, c) in [(0.0, -9.0, GREEN), (9.0, 0.0, RED), (0.0, 9.0, BLUE), (-9.0, 0.0, [0.86, 0.55, 0.78, 1.0])] {
        disc(p, [bx + x - 5.0, by + y - 5.0, 10.0, 10.0], 5.0, [0.0, 0.0, 0.0, 0.9]);
        disc(p, [bx + x - 4.0, by + y - 4.0, 8.0, 8.0], 4.0, [c[0] * 0.8, c[1] * 0.8, c[2] * 0.8, 1.0]);
    }
    for x in [cx - 15.0, cx + 15.0] {
        disc(p, [x - 9.0, cy + 2.0, 18.0, 18.0], 9.0, [0.0, 0.0, 0.0, 1.0]);
        disc(p, [x - 7.6, cy + 3.4, 15.2, 15.2], 7.6, body(0.24));
        disc(p, [x - 5.0, cy + 6.0, 10.0, 10.0], 5.0, body(0.32));
    }
}

/// A rounded piece of plain colour, no theme's stone made of it.
fn disc(p: &mut Pane, at: [f32; 4], round: f32, c: [f32; 4]) {
    let [x0, y0, x1, y1] = p.placed(at);
    p.c.raw_round([x0, y0, x1 - x0, y1 - y0], round * p.k, c);
}

/// A unit's frame as the HUD has it, `k` its scale: the name, the level and its bars.
fn frame(p: &mut Pane, at: [f32; 4], k: f32, name: &str, level: &str, whole: bool) {
    let m = p.placed(at);
    pane::card(p.c, [m[0], m[1], m[2] - m[0], m[3] - m[1]], 5.0);
    let mut q = p.part(at);
    let w = at[2];
    q.bold(8.0 * k, 3.2 * k, 0.72 * k, GOLD, name);
    q.right(w - 8.0 * k, 4.6 * k, 0.60 * k, WHITE, level);
    let bars: &[(f32, f32, f32, [f32; 4], &str)] = if whole {
        &[(23.4, 13.4, 0.86, [0.88, 0.20, 0.18, 1.0], "860 / 1000  86%"), (38.6, 12.0, 0.62, [0.26, 0.50, 0.95, 1.0], "434 / 700  62%"), (52.2, 9.4, 0.45, [0.92, 0.72, 0.24, 1.0], "XP 45.7%")]
    } else {
        &[(23.4, 13.4, 0.58, [0.88, 0.20, 0.18, 1.0], "58%")]
    };
    for &(y, h, f, c, word) in bars {
        let bar = [7.0 * k, y * k, w - 14.0 * k, h * k];
        let m = q.placed(bar);
        q.c.gauge([m[0], m[1], m[2] - m[0], m[3] - m[1]], f, c);
        q.middle(bar, (h / 13.4 * 0.60).min(0.60) * k, WHITE, word);
    }
}

/// A theme's own pieces: an enemy's frame, some slots, and what is said of a thing.
fn sample(p: &mut Pane, w: f32) {
    frame(p, [10.0, 10.0, 118.0, 42.0], 0.9, "Gnoll Scout", "Lv 9", false);
    for n in 0..4 {
        let at = [10.0 + n as f32 * 30.0, 60.0, 27.0, 21.0];
        p.slot(at, n == 1);
        let c = [[0.84, 0.26, 0.24, 1.0], [0.92, 0.70, 0.22, 1.0], [0.34, 0.58, 0.95, 1.0], [0.0; 4]][n];
        if c[3] > 0.0 {
            let m = p.placed([at[0] + 3.4, at[1] + 3.2, at[2] - 6.8, at[3] - 6.4]);
            p.c.gem_bar([m[0], m[1], m[2] - m[0], m[3] - m[1]], c);
        }
    }
    p.button([10.0, 90.0, 56.0, 17.0], "Loot All", true, Act::Ground);
    p.button([70.0, 90.0, 58.0, 17.0], "Leave", false, Act::Ground);
    let card = [138.0, 10.0, w - 148.0, 106.0];
    p.over_card(card);
    let mut q = p.part(card);
    q.bold(9.0, 5.0, 0.62, GOLD, "Fire Newt Helm");
    q.text(9.0, 22.0, 0.50, WHITE, "Head");
    for (i, (a, b, c)) in [("AC", "81  (+12)", GREEN), ("Wisdom", "30  (+30)", GREEN), ("Strength", "0  (-4)", RED)].into_iter().enumerate() {
        let y = 38.0 + i as f32 * 13.0;
        q.text(9.0, y, 0.50, DIM, a);
        q.right(card[2] - 9.0, y, 0.50, [c[0] * 1.15, c[1] * 1.15, c[2] * 1.15, 1.0], b);
    }
    q.rule(8.0, 81.0, card[2] - 16.0);
    q.text(9.0, 86.0, 0.46, DIM, "Right-click to wear");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(w: &Welcome, n: usize) -> bool {
        w.hits.iter().any(|h| h.act == Act::Row(n))
    }

    /// Each key said of on the keyboard is a row of the controls, and has a key of its own.
    #[test]
    fn the_keys_told_of_are_real() {
        settings::testing::reset(false);
        settings::set_ui_mode(true).unwrap();
        let b = settings::binds();
        let caps: Vec<&str> = BOARD.iter().flat_map(|r| r.iter()).map(|c| c.0).filter(|n| !n.is_empty()).collect();
        let mut seen = Vec::new();
        for t in TOLD {
            let row = crate::binds::row_named(t.0).unwrap_or_else(|| panic!("{} is no row", t.0));
            let key = b.profile_key(row, true).filter(|k| !k.is_empty()).unwrap_or_else(|| panic!("{} has no key", t.0)).to_string();
            assert!(caps.contains(&key.as_str()), "{}: {key} is not on the keyboard", t.0);
            assert!(!seen.contains(&key), "{key} twice");
            seen.push(key);
        }
        assert_eq!(told("b").unwrap().0, "Bags");
        assert_eq!(told("tab").unwrap().0, "Next enemy");
        assert!(told("v").is_none() || told("v").unwrap().0 == "Jump");
        for (i, c) in caps.iter().enumerate() {
            assert_eq!(cap(i), Some(*c));
        }
        settings::testing::reset(false);
    }

    /// Only one who has none of the Stone UI's settings is new to it.
    #[test]
    fn it_is_for_the_first_time_alone() {
        assert!(!used(false, "") && !used(false, "ui_mode=pc\nhud_scale=85\nlod=off\n"));
        assert!(used(true, "") && used(false, "ui_mode=pc\naccent=azure\n") && used(false, "hover_card=80"));
    }

    /// By the keys alone: each step changed and gone on from, and at its end all of it kept.
    #[test]
    fn the_keyboard_works_all_of_it() {
        settings::testing::reset(false);
        let mut w = Welcome::first();
        assert!(settings::pc_mode(), "made for it until told otherwise");
        w.up = true;
        w.key(18);
        assert!(w.controller && w.last());
        w.key(17);
        assert!(!w.controller);
        w.key(13);
        assert_eq!(w.step, LOOK);
        w.key(18);
        assert_eq!(settings::client().theme, Theme::Slate);
        w.key(20);
        w.key(18);
        assert_eq!(settings::client().accent, Accent::Azure);
        w.key(13);
        let (hud, text) = (value(0), value(1));
        w.key(18);
        assert_eq!(value(0), hud + 5);
        w.key(20);
        w.key(17);
        assert_eq!(value(1), text - 1);
        w.key(13);
        w.key(18);
        assert!(settings::client().ad_turn);
        for n in 0..4 {
            w.key(20);
            assert!(ticked(n), "{n} on for a new player");
            w.key(32);
            assert!(!ticked(n));
        }
        w.key(13);
        assert_eq!(w.step, KEYS);
        // its keys are shown, not taken
        w.key('b' as i32);
        assert_eq!((w.key, w.step), (Some("b"), KEYS));
        w.key('@' as i32);
        assert_eq!(w.key, Some("2"));
        w.key(27);
        assert_eq!(w.step, COMBAT, "Escape is a step back");
        w.key(13);
        w.key(13);
        assert_eq!((w.up, w.left), (false, Some(Left::Done)));
        assert_eq!(settings::store_read(FILE).as_deref(), Some(&b"seen\n"[..]));
        assert_eq!(settings::client().theme, Theme::Slate);
        settings::testing::reset(false);
    }

    /// The controller chosen is the original menus, and asks nothing more.
    #[test]
    fn a_controller_goes_straight_in() {
        settings::testing::reset(false);
        let mut w = Welcome::first();
        w.key(pad::RIGHT);
        w.key(pad::CROSS);
        assert!(w.left == Some(Left::Done) && !settings::pc_mode());
        settings::testing::reset(false);
        let mut w = Welcome::again();
        assert_eq!(w.step, LOOK);
        w.key(8);
        assert_eq!(w.step, LOOK, "how one plays is not asked in the world");
        w.key(27);
        assert!(w.left.is_some());
        assert!(!drawn(&w, NEXT));
        settings::testing::reset(false);
    }
}

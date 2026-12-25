//! What the launcher does from its start to its end, a stage at a time, and how each
//! stage reads in the window.

use crate::game::{self, Done, Home, Trouble};
use crate::view::{Bar, Gem, Look};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Where it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    Checking,
    /// a newer launcher is coming first
    Renewing,
    Updating { first: bool, had: u64, size: u64 },
    Placing,
    UpToDate,
    Updated,
    Starting,
    /// the update could not be had; the version here is started
    Without(Trouble),
    /// the game is open already: another window of it, and the update another time
    Open,
    WentBack,
    /// nothing here to start
    Failed(Trouble),
}

impl Stage {
    /// The least time it is seen for.
    fn least(&self) -> Duration {
        Duration::from_millis(match self {
            Stage::Checking => 700,
            Stage::UpToDate | Stage::Updated => 900,
            Stage::Starting => 900,
            Stage::Without(_) | Stage::Open | Stage::WentBack => 3000,
            _ => 0,
        })
    }

    pub fn look(&self, version: &str) -> Look {
        let mb = |n: u64| n as f64 / 1_048_576.0;
        let foot = if version.is_empty() { "Stone UI".to_string() } else { format!("Stone UI  {version}") };
        let say = |gem, head: &str, left: &str, bar| Look { gem, head: head.into(), left: left.into(), right: String::new(), bar, buttons: ["", ""], foot: foot.clone() };
        match self {
            Stage::Checking => say(Gem::Sapphire, "Checking for Updates", "", Bar::Seeking),
            Stage::Renewing => say(Gem::Sapphire, "Updating the Launcher", "It will open again by itself", Bar::Seeking),
            Stage::Updating { first, had, size } => {
                let part = *had as f32 / (*size).max(1) as f32;
                Look {
                    left: format!("{}%", (part * 100.0) as u32),
                    right: format!("{:.1} of {:.1} MB", mb(*had), mb(*size)),
                    ..say(Gem::Sapphire, if *first { "Installing the Game" } else { "Updating the Game" }, "", Bar::At(part))
                }
            }
            Stage::Placing => say(Gem::Sapphire, "Putting It in Place", "Almost there", Bar::At(1.0)),
            Stage::UpToDate => say(Gem::Emerald, "Up to Date", "You have the newest version", Bar::At(1.0)),
            Stage::Updated => say(Gem::Emerald, "Update Finished", "You have the newest version", Bar::At(1.0)),
            Stage::Starting => say(Gem::Emerald, "Starting the Game", "See you in Tunaria", Bar::At(1.0)),
            Stage::Without(Trouble::Offline) => say(Gem::Amber, "Could Not Check for Updates", "Starting the version you have", Bar::At(1.0)),
            Stage::Without(Trouble::Damaged) => say(Gem::Amber, "The Update Was Damaged", "Starting the version you have. It will try again next time.", Bar::At(1.0)),
            Stage::Without(Trouble::Disk) => say(Gem::Amber, "The Update Could Not Be Saved", "Is the disk full? Starting the version you have.", Bar::At(1.0)),
            Stage::Without(_) => say(Gem::Amber, "The Update Did Not Finish", "Starting the version you have. It will go on next time.", Bar::At(1.0)),
            Stage::Open => say(Gem::Amber, "The Game Is Already Open", "Opening another window. It will update another time.", Bar::At(1.0)),
            Stage::WentBack => say(Gem::Amber, "The New Version Would Not Start", "Going back to the one before", Bar::At(1.0)),
            Stage::Failed(why) => {
                let (head, a, b) = match why {
                    Trouble::Offline => ("No Connection", "The game has to be downloaded the first time.", "Check your internet and try again."),
                    Trouble::Damaged => ("The Download Was Damaged", "Nothing was installed.", "Try again in a little while."),
                    Trouble::Disk => ("The Game Could Not Be Saved", "Is the disk full, or is something blocking it?", "Make some room and try again."),
                    _ => ("The Download Stopped", "What came down is kept.", "Try again and it goes on from there."),
                };
                Look { right: b.into(), bar: Bar::Hidden, buttons: ["Try Again", "Close"], foot: String::new(), ..say(Gem::Ruby, head, a, Bar::Hidden) }
            }
        }
    }
}

/// How it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// The game is up: the window can go.
    Playing,
    /// A newer launcher is in place: it is started and this one goes.
    Again,
    /// Nothing to start: the window stays, for the player to try again.
    Stuck,
    Stopped,
}

pub struct Job {
    pub home: Home,
    pub feed: String,
    pub args: Vec<OsString>,
    /// this program, where it may bring itself up to date
    pub me: Option<PathBuf>,
}

/// Tells the window its stage and the version here, each stage for its least time.
struct Teller<'a> {
    show: &'a mut dyn FnMut(&Stage, &str),
    since: Instant,
    least: Duration,
    /// (a test does not wait)
    quick: bool,
}

impl Teller<'_> {
    fn tell(&mut self, s: Stage, version: &str) {
        if !self.quick {
            std::thread::sleep(self.least.saturating_sub(self.since.elapsed()));
        }
        (self.show)(&s, version);
        (self.since, self.least) = (Instant::now(), s.least());
    }

    fn settle(&self) {
        if !self.quick {
            std::thread::sleep(self.least.saturating_sub(self.since.elapsed()));
        }
    }
}

impl Job {
    /// From the check to the game's start.
    pub fn run(&self, stop: &AtomicBool, show: &mut dyn FnMut(&Stage, &str)) -> End {
        let quick = std::env::var_os("STONE_LAUNCHER_QUICK").is_some() || cfg!(test);
        let mut t = Teller { show, since: Instant::now(), least: Duration::ZERO, quick };
        self.home.mend();
        let here = |h: &Home| h.here().map(|h| h.version);
        let had = here(&self.home);
        let version = had.clone().unwrap_or_default();
        t.tell(Stage::Checking, &version);
        self.home.log(&format!("launcher {} looks for updates; here: {}", game::VERSION, had.as_deref().unwrap_or("none")));
        let got = game::ask(&self.feed).and_then(|r| {
            if let Some(me) = &self.me
                && r.launcher.as_ref().is_some_and(|(v, _)| game::newer(v))
            {
                t.tell(Stage::Renewing, &version);
                if game::renew(&self.home, me, &self.feed, &r, stop) {
                    return Ok(None);
                }
            }
            let first = had.is_none();
            let mut last = u64::MAX;
            let done = self.home.update(&self.feed, &r, stop, &mut |n, size| {
                if n == size {
                    t.tell(Stage::Placing, &version);
                } else if n / 32768 != last / 32768 {
                    last = n;
                    t.tell(Stage::Updating { first, had: n, size }, &r.version);
                }
            })?;
            Ok(Some((r, done)))
        });
        if stop.load(Ordering::Relaxed) {
            return End::Stopped;
        }
        let mut fresh = None;
        match got {
            Ok(None) => return End::Again,
            Ok(Some((_, Done::Same))) => t.tell(Stage::UpToDate, &version),
            Ok(Some((_, Done::Open))) => t.tell(Stage::Open, &version),
            Ok(Some((r, Done::New(v)))) => {
                t.tell(Stage::Updated, &v);
                fresh = Some(r);
            }
            Err(e) => {
                self.home.log(&format!("no update: {e:?}"));
                if had.is_none() {
                    t.tell(Stage::Failed(e), "");
                    return End::Stuck;
                }
                t.tell(Stage::Without(e), &version);
            }
        }
        let now = here(&self.home).unwrap_or_default();
        t.tell(Stage::Starting, &now);
        let mut up = self.start(fresh.is_some());
        if let (false, Some(r)) = (up, &fresh)
            && self.home.go_back().is_ok()
        {
            // the new one would not run here: the one before, until there is another
            self.home.refuse(&r.game.sha);
            self.home.log(&format!("{} would not start: went back", r.version));
            t.tell(Stage::WentBack, &here(&self.home).unwrap_or_default());
            up = self.start(false);
        }
        if !up {
            self.home.log("the game did not start");
            t.tell(Stage::Failed(Trouble::Disk), "");
            return End::Stuck;
        }
        t.settle();
        End::Playing
    }

    /// The game started; a new version is watched a little while, and false says that it
    /// fell over at once.
    fn start(&self, watch: bool) -> bool {
        let mut game = match self.home.start(&self.args) {
            Ok(g) => g,
            Err(e) => {
                self.home.log(&format!("the game could not be started: {e}"));
                return false;
            }
        };
        let until = Instant::now() + Duration::from_secs(if watch { 6 } else { 0 });
        while Instant::now() < until {
            if let Ok(Some(s)) = game.try_wait() {
                self.home.log(&format!("the game ended at once: {s}"));
                // closed by the player (no disc picked) is not a fall
                return s.success();
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        true
    }
}

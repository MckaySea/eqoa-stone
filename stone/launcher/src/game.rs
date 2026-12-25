//! The game on this computer: which version is here, the newest one brought in and put
//! in place, and started.
//!
//! The release has a small text file, `stone.txt`:
//!
//! ```text
//! version 2026.12.25
//! game EQOA-Stone-UI-Game.zip <sha-256> <bytes>
//! launcher 1.0.0 EQOA-Stone-UI-Launcher.exe <sha-256> <bytes>
//! ```
//!
//! The game is in a folder of its own (`Home`): `eqoa.exe`, `version.txt` (what it is),
//! `previous/` (the version before) and `download/`. The player's settings are the
//! game's own, in `%APPDATA%\eqoa-rs`, and nothing here reads or writes them; nor the
//! `textures` folder the game keeps beside itself.
//!
//! Nothing is put in place that is not whole: a download is held to the size and the
//! SHA-256 the release names, unpacked beside the game, and swapped in by renames, each
//! of which either happens or does not. A swap cut short is put right by the next start
//! (`Home::mend`).

use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

/// Where the newest release is. GitHub sends `latest` on to it.
pub const FEED: &str = match option_env!("STONE_FEED") {
    Some(f) => f,
    None => "https://github.com/MckaySea/eqoa-stone-ui/releases/latest/download/",
};
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXE: &str = "eqoa.exe";
/// A download that brings nothing for this long is asked for again.
const STALL: Duration = Duration::from_secs(20);
const TRIES: u32 = 5;
/// No file of a release is larger: a wrong answer cannot fill the disk.
const MOST: u64 = 600 << 20;

/// One file of a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub file: String,
    pub sha: String,
    pub size: u64,
}

/// What the newest release has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub game: Item,
    pub launcher: Option<([u32; 3], Item)>,
}

impl Release {
    pub fn parse(s: &str) -> Option<Release> {
        let item = |file: &str, sha: &str, size: &str| {
            let plain = !file.is_empty() && file.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) && !file.starts_with('.');
            let sum = sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit());
            let size = size.parse().ok().filter(|&n| n > 0 && n <= MOST)?;
            (plain && sum).then(|| Item { file: file.into(), sha: sha.to_ascii_lowercase(), size })
        };
        let (mut version, mut game, mut launcher) = (None, None, None);
        for line in s.lines() {
            match line.split_whitespace().collect::<Vec<_>>()[..] {
                ["version", v] if v.len() < 40 => version = Some(v.to_string()),
                ["game", f, sha, n] => game = item(f, sha, n),
                ["launcher", v, f, sha, n] => launcher = number(v).zip(item(f, sha, n)),
                _ => {}
            }
        }
        Some(Release { version: version?, game: game?, launcher })
    }
}

fn number(v: &str) -> Option<[u32; 3]> {
    let mut n = v.split('.').map(|p| p.parse().ok());
    let all = [n.next()??, n.next()??, n.next()??];
    n.next().is_none().then_some(all)
}

/// Why it could not be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The release could not be reached.
    Offline,
    /// The download kept stopping.
    Cut,
    /// What came is not what the release says.
    Damaged,
    /// It could not be written here.
    Disk,
    /// The player closed the window.
    Stopped,
}

/// How far a download is: bytes here, bytes in all.
pub type Tell<'a> = &'a mut dyn FnMut(u64, u64);

/// What came of `Home::update`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    Same,
    New(String),
    /// The game is running: nothing was changed.
    Open,
}

/// What is here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Here {
    pub version: String,
    /// the zip it came in, and the program itself
    pub zip: String,
    pub exe: String,
}

/// The game's folder.
#[derive(Clone, Debug)]
pub struct Home(pub PathBuf);

impl Home {
    /// `%LOCALAPPDATA%\EQOA Stone UI`, or a test's.
    pub fn usual() -> Option<Home> {
        if let Some(d) = std::env::var_os("STONE_LAUNCHER_HOME") {
            return Some(Home(d.into()));
        }
        let base = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME"))?;
        Some(Home(PathBuf::from(base).join("EQOA Stone UI")))
    }

    pub fn exe(&self) -> PathBuf {
        self.0.join(EXE)
    }

    fn previous(&self) -> PathBuf {
        self.0.join("previous")
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// A line in `launcher.log`, which starts again when it is long.
    pub fn log(&self, s: &str) {
        let path = self.at("launcher.log");
        if fs::metadata(&path).is_ok_and(|m| m.len() > 200_000) {
            let _ = fs::remove_file(&path);
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{now} {s}");
        }
    }

    fn read(dir: &Path) -> Option<Here> {
        if !dir.join(EXE).is_file() {
            return None;
        }
        let s = fs::read_to_string(dir.join("version.txt")).unwrap_or_default();
        let get = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(' ')).unwrap_or("").trim().to_string();
        Some(Here { version: get("version"), zip: get("zip"), exe: get("exe") })
    }

    /// The version here that can be started.
    pub fn here(&self) -> Option<Here> {
        Self::read(&self.0)
    }

    /// Puts right what a swap cut short left (the power went, the disk was full): with no
    /// program in place, the one before goes back.
    pub fn mend(&self) {
        let _ = fs::create_dir_all(&self.0);
        let _ = fs::remove_dir_all(self.at("incoming"));
        if !self.exe().is_file() && self.previous().join(EXE).is_file() {
            self.log("no program in place: the version before goes back");
            let _ = self.go_back();
        }
    }

    /// The version before in place of this one.
    pub fn go_back(&self) -> io::Result<()> {
        let old = self.previous();
        if !old.join(EXE).is_file() {
            return Err(io::ErrorKind::NotFound.into());
        }
        let bad = self.at("bad.exe");
        let _ = fs::remove_file(&bad);
        if self.exe().exists() {
            fs::rename(self.exe(), &bad)?;
        }
        if let Err(e) = fs::rename(old.join(EXE), self.exe()) {
            let _ = fs::rename(&bad, self.exe());
            return Err(e);
        }
        let _ = fs::rename(old.join("version.txt"), self.at("version.txt"));
        let _ = fs::remove_file(&bad);
        Ok(())
    }

    /// A release that would not start here is not brought in again.
    pub fn refuse(&self, zip: &str) {
        let _ = fs::write(self.at("refused.txt"), zip);
    }

    fn refused(&self, zip: &str) -> bool {
        fs::read_to_string(self.at("refused.txt")).is_ok_and(|s| s.trim() == zip)
    }

    /// Whether the game here is running: Windows lets nobody write to a running program.
    /// It is only asked, never touched.
    pub fn open(&self) -> bool {
        let exe = self.exe();
        exe.is_file() && OpenOptions::new().write(true).open(exe).is_err()
    }

    /// Whether the version here is the release's, whole: also not another program put
    /// where it was.
    fn is(&self, r: &Release) -> bool {
        let Some(h) = self.here() else { return false };
        h.zip == r.game.sha && !h.exe.is_empty() && sum(&self.exe()).is_ok_and(|s| s == h.exe)
    }

    /// The release's version brought in and put in place, if it is not the one here.
    pub fn update(&self, feed: &str, r: &Release, stop: &AtomicBool, tell: Tell) -> Result<Done, Trouble> {
        if self.here().is_some() && self.refused(&r.game.sha) {
            self.log(&format!("{} would not start here before: left", r.version));
            return Ok(Done::Same);
        }
        if self.is(r) {
            return Ok(Done::Same);
        }
        if self.open() {
            return Ok(Done::Open);
        }
        let zip = self.fetch(feed, &r.game, stop, tell)?;
        // opened while it came down
        if self.open() {
            return Ok(Done::Open);
        }
        let put = self.unpack(&zip).and_then(|()| self.swap(r));
        if let Err(e) = put {
            self.log(&format!("{} not put in place: {e}", r.version));
            let _ = fs::remove_dir_all(self.at("incoming"));
            self.mend();
            if e.kind() == io::ErrorKind::InvalidData {
                let _ = fs::remove_file(&zip);
                return Err(Trouble::Damaged);
            }
            return Err(Trouble::Disk);
        }
        let _ = fs::remove_dir_all(self.at("download"));
        let _ = fs::remove_file(self.at("refused.txt"));
        self.log(&format!("{} is in place", r.version));
        Ok(Done::New(r.version.clone()))
    }

    /// The file, whole, in `download/`. One that stops is gone on with where it stopped,
    /// this time or the next.
    pub fn fetch(&self, feed: &str, item: &Item, stop: &AtomicBool, tell: Tell) -> Result<PathBuf, Trouble> {
        let dir = self.at("download");
        fs::create_dir_all(&dir).map_err(|_| Trouble::Disk)?;
        let part = dir.join(format!("{}.part", &item.sha[..16]));
        // what is left of an older release
        for old in fs::read_dir(&dir).into_iter().flatten().flatten() {
            if old.path() != part {
                let _ = fs::remove_file(old.path());
            }
        }
        let (mut left, mut fresh, mut why) = (TRIES, 1, Trouble::Offline);
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err(Trouble::Stopped);
            }
            let had = fs::metadata(&part).map_or(0, |m| m.len());
            if had == item.size {
                if sum(&part).map_err(|_| Trouble::Disk)? == item.sha {
                    return Ok(part);
                }
                self.log(&format!("{}: not the file the release names", item.file));
                fs::remove_file(&part).map_err(|_| Trouble::Disk)?;
                if fresh == 0 {
                    return Err(Trouble::Damaged);
                }
                fresh -= 1;
                continue;
            }
            if had > item.size {
                fs::remove_file(&part).map_err(|_| Trouble::Disk)?;
                continue;
            }
            if left == 0 {
                return Err(why);
            }
            match take(&format!("{feed}{}", item.file), &part, had, item.size, stop, tell) {
                Ok(()) => {}
                Err(e) => {
                    self.log(&format!("{}: {e:?} at {} of {}", item.file, fs::metadata(&part).map_or(0, |m| m.len()), item.size));
                    if matches!(e, Trouble::Stopped | Trouble::Disk) {
                        return Err(e);
                    }
                    why = e;
                    // one that goes on coming is not given up
                    let got = fs::metadata(&part).map_or(0, |m| m.len());
                    left = if got > had + (256 << 10) { TRIES } else { left - 1 };
                    if left > 0 {
                        nap(Duration::from_millis(400 << (TRIES - left).min(3)), stop);
                    }
                }
            }
        }
    }

    fn unpack(&self, zip: &Path) -> io::Result<()> {
        let bad = |_| io::Error::from(io::ErrorKind::InvalidData);
        let to = self.at("incoming");
        let _ = fs::remove_dir_all(&to);
        let mut z = zip::ZipArchive::new(File::open(zip)?).map_err(bad)?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(bad)?;
            // (a name that would leave the folder has none)
            let name = f.enclosed_name().ok_or(io::ErrorKind::InvalidData)?;
            let path = to.join(name);
            if f.is_dir() {
                fs::create_dir_all(&path)?;
                continue;
            }
            fs::create_dir_all(path.parent().unwrap_or(&to))?;
            let mut out = File::create(&path)?;
            io::copy(&mut f, &mut out)?;
            out.sync_all()?;
        }
        if to.join(EXE).is_file() { Ok(()) } else { Err(io::ErrorKind::InvalidData.into()) }
    }

    /// What was unpacked in the place of what is here, which is kept as the version
    /// before.
    fn swap(&self, r: &Release) -> io::Result<()> {
        let (new, old) = (self.at("incoming"), self.previous());
        let here = Here { version: r.version.clone(), zip: r.game.sha.clone(), exe: sum(&new.join(EXE))? };
        fs::write(new.join("version.txt"), format!("version {}\nzip {}\nexe {}\n", here.version, here.zip, here.exe))?;
        let had = self.exe().is_file();
        // a program that is not what it was put here as is nothing to go back to
        let whole = had && self.here().is_some_and(|h| sum(&self.exe()).is_ok_and(|s| s == h.exe));
        if had && !whole {
            let _ = fs::remove_file(self.at("bad.exe"));
            replace(&self.exe(), &self.at("bad.exe"))?;
        } else if had {
            // the one before that goes only as this one takes its place
            fs::create_dir_all(&old)?;
            replace(&self.exe(), &old.join(EXE))?;
            let _ = replace(&self.at("version.txt"), &old.join("version.txt"));
        }
        if let Err(e) = replace(&new.join(EXE), &self.exe()) {
            if had && !whole {
                let _ = fs::rename(self.at("bad.exe"), self.exe());
            } else if had {
                let _ = fs::rename(old.join(EXE), self.exe());
                let _ = fs::rename(old.join("version.txt"), self.at("version.txt"));
            }
            return Err(e);
        }
        replace(&new.join("version.txt"), &self.at("version.txt"))?;
        let _ = fs::remove_file(self.at("bad.exe"));
        // the papers that go with it
        carry(&new, &self.0);
        let _ = fs::remove_dir_all(&new);
        Ok(())
    }

    /// The game started. Its own updater, which would follow the official client, is told
    /// to do nothing (this build has none; a build that had would still not).
    pub fn start(&self, args: &[std::ffi::OsString]) -> io::Result<std::process::Child> {
        std::process::Command::new(self.exe()).args(args).current_dir(&self.0).env("EQOA_NO_UPDATE", "1").spawn()
    }
}

/// `from` renamed to `to`, over what is there.
fn replace(from: &Path, to: &Path) -> io::Result<()> {
    // a scanner may have a new file open for a moment
    let mut last = Ok(());
    for wait in [0, 60, 150, 400, 900] {
        std::thread::sleep(Duration::from_millis(wait));
        last = fs::rename(from, to);
        if last.is_ok() {
            break;
        }
    }
    last
}

/// Every other file of `from` put in `to`; one that cannot be is let be.
fn carry(from: &Path, to: &Path) {
    for f in fs::read_dir(from).into_iter().flatten().flatten() {
        let (path, at) = (f.path(), to.join(f.file_name()));
        if path.is_dir() {
            let _ = fs::create_dir_all(&at);
            carry(&path, &at);
        } else {
            let _ = replace(&path, &at);
        }
    }
}

/// A file's SHA-256.
pub fn sum(path: &Path) -> io::Result<String> {
    let (mut f, mut h, mut b) = (File::open(path)?, Sha256::new(), vec![0; 1 << 20]);
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            return Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        h.update(&b[..n]);
    }
}

fn nap(d: Duration, stop: &AtomicBool) {
    let end = std::time::Instant::now() + d;
    while std::time::Instant::now() < end && !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_recv_response(Some(Duration::from_secs(15)))
        .user_agent(concat!("EQOA-Stone-UI-Launcher/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

/// What the newest release has.
pub fn ask(feed: &str) -> Result<Release, Trouble> {
    let (tx, rx) = mpsc::channel();
    let url = format!("{feed}stone.txt");
    std::thread::spawn(move || {
        let s = agent().get(&url).call().ok().and_then(|mut r| r.body_mut().with_config().limit(64 << 10).read_to_string().ok());
        let _ = tx.send(s);
    });
    let s = rx.recv_timeout(STALL).ok().flatten().ok_or(Trouble::Offline)?;
    // a page in the way (a hotel's sign-in) is not the release
    Release::parse(&s).ok_or(Trouble::Offline)
}

/// `url` from byte `had` on, put at the end of `to`.
fn take(url: &str, to: &Path, had: u64, size: u64, stop: &AtomicBool, tell: Tell) -> Result<(), Trouble> {
    // read on a thread of its own: a line gone dead is left, not waited for
    let (tx, rx) = mpsc::sync_channel::<Option<Vec<u8>>>(16);
    let url = url.to_string();
    let (start, from) = mpsc::channel::<Option<u64>>();
    std::thread::spawn(move || {
        let mut q = agent().get(&url);
        if had > 0 {
            q = q.header("Range", format!("bytes={had}-"));
        }
        let Ok(r) = q.call() else {
            let _ = start.send(None);
            return;
        };
        // a server that cannot go on from there sends it all again
        let on = r.status().as_u16() == 206 && r.headers().get("content-range").and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with(&format!("bytes {had}-")));
        let _ = start.send(Some(if on { had } else { 0 }));
        let mut body = r.into_body().into_reader();
        loop {
            let mut b = vec![0; 64 << 10];
            match body.read(&mut b) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    b.truncate(n);
                    if tx.send(Some(b)).is_err() {
                        return;
                    }
                }
            }
        }
        let _ = tx.send(None);
    });
    let mut at = from.recv_timeout(STALL + Duration::from_secs(5)).ok().flatten().ok_or(Trouble::Offline)?;
    let mut f = OpenOptions::new().create(true).write(true).truncate(false).open(to).map_err(|_| Trouble::Disk)?;
    f.set_len(at).and_then(|()| f.seek(SeekFrom::Start(at)).map(|_| ())).map_err(|_| Trouble::Disk)?;
    tell(at, size);
    let mut quiet = Duration::ZERO;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(Trouble::Stopped);
        }
        let beat = Duration::from_millis(200);
        match rx.recv_timeout(beat) {
            Ok(Some(b)) => {
                quiet = Duration::ZERO;
                at += b.len() as u64;
                if at > size {
                    // more than there should be: not the file
                    let _ = f.set_len(0);
                    return Err(Trouble::Damaged);
                }
                f.write_all(&b).map_err(|_| Trouble::Disk)?;
                tell(at, size);
            }
            Ok(None) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                f.sync_all().map_err(|_| Trouble::Disk)?;
                return if at == size { Ok(()) } else { Err(Trouble::Cut) };
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                quiet += beat;
                if quiet >= STALL {
                    let _ = f.sync_all();
                    return Err(Trouble::Cut);
                }
            }
        }
    }
}

// ---- the launcher itself ---------------------------------------------------------

/// Clears away the launcher that an update put aside.
pub fn tidy(me: &Path) {
    let _ = fs::remove_file(beside(me, "old"));
}

fn beside(me: &Path, end: &str) -> PathBuf {
    let mut n = me.as_os_str().to_owned();
    n.push(".");
    n.push(end);
    n.into()
}

/// A newer launcher put in this one's place, under this one's name; true when it is
/// there to be started. Where this one cannot be replaced (a folder that cannot be
/// written) it stays, and does its work as it is.
pub fn renew(home: &Home, me: &Path, feed: &str, r: &Release, stop: &AtomicBool) -> bool {
    let Some((v, item)) = &r.launcher else { return false };
    if !newer(v) {
        return false;
    }
    let new = beside(me, "new");
    // (asked first, before anything is downloaded)
    if File::create(&new).is_err() {
        home.log("the launcher's own folder cannot be written: it stays as it is");
        return false;
    }
    let _ = fs::remove_file(&new);
    let own = Home(home.0.join("launcher"));
    let _ = fs::create_dir_all(&own.0);
    let done = (|| {
        let got = own.fetch(feed, item, stop, &mut |_, _| {}).ok()?;
        fs::copy(&got, &new).ok()?;
        if sum(&new).ok()? != item.sha {
            return None;
        }
        let old = beside(me, "old");
        let _ = fs::remove_file(&old);
        fs::rename(me, &old).ok()?;
        if fs::rename(&new, me).is_err() {
            let _ = fs::rename(&old, me);
            return None;
        }
        Some(())
    })()
    .is_some();
    let _ = fs::remove_file(&new);
    let _ = fs::remove_dir_all(&own.0);
    home.log(if done { "a newer launcher is in place" } else { "the newer launcher was not put in place" });
    done
}

/// Whether launcher `v` is newer than this one.
pub fn newer(v: &[u32; 3]) -> bool {
    number(VERSION).is_some_and(|own| *v > own)
}

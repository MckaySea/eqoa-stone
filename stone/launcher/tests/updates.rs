//! The launcher against a release of its own on this computer: a first install, an
//! update, no internet, a download that stops, a damaged one, the game open, a new
//! version that does not start, and a swap the power cut short.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use stone_launcher::game::{self, Done, Home, Release, Trouble};
use stone_launcher::run::{End, Job, Stage};

#[derive(Default)]
struct Shelf {
    files: Mutex<HashMap<String, Vec<u8>>>,
    /// hang up after so many bytes of a file, this many times
    cut: AtomicU64,
    cuts: AtomicUsize,
    /// never go on from the middle
    whole: AtomicBool,
    sent: AtomicU64,
    asked: Mutex<Vec<String>>,
}

fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
}

fn answer(s: &Shelf, mut c: TcpStream) {
    let mut q = Vec::new();
    let mut b = [0; 1024];
    while !q.windows(4).any(|w| w == b"\r\n\r\n") {
        match c.read(&mut b) {
            Ok(n) if n > 0 => q.extend(&b[..n]),
            _ => return,
        }
    }
    let q = String::from_utf8_lossy(&q).to_string();
    let name = q.split(' ').nth(1).unwrap_or("").trim_start_matches('/').to_string();
    s.asked.lock().unwrap().push(name.clone());
    let Some(f) = s.files.lock().unwrap().get(&name).cloned() else {
        let _ = c.write_all(b"HTTP/1.1 404 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let from = q.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("range: bytes=")?.trim_end_matches('-').parse::<usize>().ok()).filter(|_| !s.whole.load(Ordering::Relaxed));
    let body = &f[from.unwrap_or(0).min(f.len())..];
    let head = match from {
        Some(n) => format!("HTTP/1.1 206 Part\r\nContent-Range: bytes {n}-{}/{}\r\n", f.len() - 1, f.len()),
        None => "HTTP/1.1 200 OK\r\n".into(),
    };
    let _ = c.write_all(format!("{head}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
    let cut = s.cut.load(Ordering::Relaxed) as usize;
    let stop = if name.ends_with(".zip") && cut > 0 && s.cuts.load(Ordering::Relaxed) > 0 {
        s.cuts.fetch_sub(1, Ordering::Relaxed);
        cut.min(body.len())
    } else {
        body.len()
    };
    for part in body[..stop].chunks(8192) {
        if c.write_all(part).is_err() {
            return;
        }
        s.sent.fetch_add(part.len() as u64, Ordering::Relaxed);
    }
}

/// A release's server; its address ends with `/`.
fn serve() -> (Arc<Shelf>, String) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}/", l.local_addr().unwrap());
    let s = Arc::new(Shelf::default());
    let t = s.clone();
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            let t = t.clone();
            std::thread::spawn(move || answer(&t, c));
        }
    });
    (s, at)
}

/// Bytes that do not pack: a download of a size worth cutting.
fn chaff(n: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect()
}

fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (n, b) in files {
        z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}

const ZIP: &str = "EQOA-Stone-UI-Game.zip";

fn publish(s: &Shelf, version: &str, exe: &[u8]) -> Vec<u8> {
    let z = pack(&[("eqoa.exe", exe), ("README.txt", version.as_bytes()), ("licenses/Caudex-OFL.txt", b"OFL"), ("chaff.bin", &chaff(3 << 20, version.len() as u64 * 977 + version.as_bytes()[version.len() - 1] as u64))]);
    let mut f = s.files.lock().unwrap();
    f.insert("stone.txt".into(), format!("version {version}\ngame {ZIP} {} {}\n", hex(&z), z.len()).into_bytes());
    f.insert(ZIP.into(), z.clone());
    z
}

/// A test's folder, gone with it.
struct Dir {
    home: Home,
}

impl std::ops::Deref for Dir {
    type Target = Home;
    fn deref(&self) -> &Home {
        &self.home
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        // (a program started from it may be up a moment longer)
        for _ in 0..60 {
            if std::fs::remove_dir_all(&self.home.0).is_ok() || !self.home.0.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
}

fn folder(name: &str) -> Dir {
    let d = std::env::temp_dir().join(format!("stone-launcher-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Dir { home: Home(d) }
}

fn update(h: &Home, feed: &str) -> Result<Done, Trouble> {
    h.mend();
    let r = game::ask(feed)?;
    h.update(feed, &r, &AtomicBool::new(false), &mut |_, _| {})
}

fn exe(h: &Home) -> Vec<u8> {
    std::fs::read(h.exe()).unwrap_or_default()
}

#[test]
fn a_first_install_then_an_update_keeps_the_one_before_and_the_players_files() {
    let ((s, feed), h) = (serve(), folder("update"));
    publish(&s, "1", b"one");
    assert_eq!(update(&h, &feed), Ok(Done::New("1".into())));
    assert_eq!((exe(&h), h.here().unwrap().version), (b"one".to_vec(), "1".into()));
    assert!(h.0.join("licenses/Caudex-OFL.txt").is_file() && !h.0.join("incoming").exists() && !h.0.join("download").exists());
    let asked = s.asked.lock().unwrap().len();
    assert_eq!(update(&h, &feed), Ok(Done::Same));
    assert_eq!(s.asked.lock().unwrap().len(), asked + 1, "only the release's text is read again");

    std::fs::create_dir_all(h.0.join("textures/SLUS-20744")).unwrap();
    std::fs::write(h.0.join("textures/SLUS-20744/pack.png"), b"mine").unwrap();
    publish(&s, "2", b"two");
    assert_eq!(update(&h, &feed), Ok(Done::New("2".into())));
    assert_eq!(exe(&h), b"two");
    assert_eq!(std::fs::read(h.0.join("previous/eqoa.exe")).unwrap(), b"one", "the one before is kept");
    assert_eq!(std::fs::read(h.0.join("textures/SLUS-20744/pack.png")).unwrap(), b"mine");
    assert_eq!(std::fs::read_to_string(h.0.join("README.txt")).unwrap(), "2");
    // and back
    h.go_back().unwrap();
    assert_eq!((exe(&h), h.here().unwrap().version), (b"one".to_vec(), "1".into()));
}

#[test]
fn a_program_put_where_it_was_is_not_taken_for_it() {
    let ((s, feed), h) = (serve(), folder("other"));
    publish(&s, "1", b"one");
    update(&h, &feed).unwrap();
    publish(&s, "2", b"two");
    update(&h, &feed).unwrap();
    // as the official client's own updater would
    std::fs::write(h.exe(), b"theirs").unwrap();
    assert_eq!(update(&h, &feed), Ok(Done::New("2".into())));
    assert_eq!(exe(&h), b"two", "the Stone UI's again");
    assert_eq!(std::fs::read(h.0.join("previous/eqoa.exe")).unwrap(), b"one", "theirs is not what to go back to");
}

#[test]
fn a_download_that_stops_goes_on_from_there() {
    let ((s, feed), h) = (serve(), folder("cut"));
    let z = publish(&s, "1", b"one");
    s.cut.store(1_000_000, Ordering::Relaxed);
    s.cuts.store(2, Ordering::Relaxed);
    assert_eq!(update(&h, &feed), Ok(Done::New("1".into())));
    let sent = s.sent.load(Ordering::Relaxed);
    assert!(sent < z.len() as u64 + 300_000, "nothing is had twice: {sent} of {}", z.len());

    // stopped for good: the version here stays, and the next start goes on
    let z = publish(&s, "2", b"two");
    s.cut.store(100_000, Ordering::Relaxed);
    s.cuts.store(99, Ordering::Relaxed);
    assert_eq!(update(&h, &feed), Err(Trouble::Cut));
    assert_eq!(exe(&h), b"one");
    let part = std::fs::read_dir(h.0.join("download")).unwrap().flatten().next().unwrap().metadata().unwrap().len();
    assert!(part >= 100_000, "{part}");
    s.cuts.store(0, Ordering::Relaxed);
    s.sent.store(0, Ordering::Relaxed);
    assert_eq!(update(&h, &feed), Ok(Done::New("2".into())));
    assert!(s.sent.load(Ordering::Relaxed) < z.len() as u64 - part + 10_000, "from where it stopped");

    // a server that only sends it from the start
    publish(&s, "3", b"three");
    s.whole.store(true, Ordering::Relaxed);
    s.cut.store(1_000_000, Ordering::Relaxed);
    s.cuts.store(1, Ordering::Relaxed);
    assert_eq!(update(&h, &feed), Ok(Done::New("3".into())));
}

#[test]
fn a_damaged_download_is_never_put_in_place() {
    let ((s, feed), h) = (serve(), folder("damaged"));
    publish(&s, "1", b"one");
    update(&h, &feed).unwrap();
    let mut z = publish(&s, "2", b"two");
    z[1_000_000] ^= 1;
    s.files.lock().unwrap().insert(ZIP.into(), z);
    assert_eq!(update(&h, &feed), Err(Trouble::Damaged));
    assert_eq!((exe(&h), h.here().unwrap().version), (b"one".to_vec(), "1".into()));
    // one that names another size, and one whose zip is no game
    let bad = pack(&[("readme.txt", b"no game")]);
    let mut f = s.files.lock().unwrap();
    f.insert("stone.txt".into(), format!("version 3\ngame {ZIP} {} {}\n", hex(&bad), bad.len()).into_bytes());
    f.insert(ZIP.into(), bad);
    drop(f);
    assert_eq!(update(&h, &feed), Err(Trouble::Damaged));
    assert_eq!(exe(&h), b"one");
    // one that would write outside the folder
    let bad = pack(&[("../../stone-launcher-out.txt", b"out"), ("eqoa.exe", b"x")]);
    let mut f = s.files.lock().unwrap();
    f.insert("stone.txt".into(), format!("version 4\ngame {ZIP} {} {}\n", hex(&bad), bad.len()).into_bytes());
    f.insert(ZIP.into(), bad);
    drop(f);
    assert_eq!(update(&h, &feed), Err(Trouble::Damaged));
    assert!(exe(&h) == b"one" && !h.0.join("../stone-launcher-out.txt").exists());
}

#[test]
fn with_no_internet_what_is_here_stays() {
    let h = folder("offline");
    // (a door nobody is behind)
    let feed = format!("http://{}/", TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap());
    let job = Job { home: h.home.clone(), feed, args: Vec::new(), me: None };
    let mut seen = Vec::new();
    assert_eq!(job.run(&AtomicBool::new(false), &mut |s, _| seen.push(s.clone())), End::Stuck);
    assert_eq!(seen, [Stage::Checking, Stage::Failed(Trouble::Offline)]);
    // a page in the way of it is no release
    let (s, feed) = serve();
    s.files.lock().unwrap().insert("stone.txt".into(), b"<html>Sign in to the hotel's Wi-Fi</html>".to_vec());
    assert_eq!(game::ask(&feed), Err(Trouble::Offline));
}

#[test]
fn a_swap_the_power_cut_short_is_put_right() {
    let ((s, feed), h) = (serve(), folder("power"));
    publish(&s, "1", b"one");
    update(&h, &feed).unwrap();
    // the old one aside, the new one not there yet
    std::fs::create_dir_all(h.0.join("previous")).unwrap();
    std::fs::rename(h.exe(), h.0.join("previous/eqoa.exe")).unwrap();
    std::fs::rename(h.0.join("version.txt"), h.0.join("previous/version.txt")).unwrap();
    h.mend();
    assert_eq!((exe(&h), h.here().unwrap().version), (b"one".to_vec(), "1".into()));
    // the new one there, its version not said: brought in again
    std::fs::remove_file(h.0.join("version.txt")).unwrap();
    assert_eq!(update(&h, &feed), Ok(Done::New("1".into())));
}

#[test]
fn a_version_refused_is_not_brought_in_again_but_the_next_is() {
    let ((s, feed), h) = (serve(), folder("refused"));
    publish(&s, "1", b"one");
    update(&h, &feed).unwrap();
    let z = publish(&s, "2", b"two");
    update(&h, &feed).unwrap();
    h.go_back().unwrap();
    h.refuse(&hex(&z));
    assert_eq!(update(&h, &feed), Ok(Done::Same));
    assert_eq!(exe(&h), b"one");
    publish(&s, "3", b"three");
    assert_eq!(update(&h, &feed), Ok(Done::New("3".into())));
}

#[test]
fn the_launcher_brings_itself_up_to_date_under_its_own_name() {
    let ((s, feed), h) = (serve(), folder("itself"));
    std::fs::create_dir_all(&h.0).unwrap();
    let me: PathBuf = h.0.join("EQOA-Stone-UI-Launcher.exe");
    std::fs::write(&me, b"old launcher").unwrap();
    let new = chaff(200_000, 9);
    s.files.lock().unwrap().insert("EQOA-Stone-UI-Launcher.exe".into(), new.clone());
    let release = |v: &str, sha: &str| Release::parse(&format!("version 1\ngame g.zip {sha} 5\nlauncher {v} EQOA-Stone-UI-Launcher.exe {sha} {}\n", new.len())).unwrap();
    let stop = AtomicBool::new(false);
    assert!(!game::renew(&h, &me, &feed, &release(game::VERSION, &hex(&new)), &stop), "the same one");
    assert!(!game::renew(&h, &me, &feed, &release("99.0.0", &hex(b"other")), &stop), "a damaged one");
    assert_eq!(std::fs::read(&me).unwrap(), b"old launcher");
    assert!(game::renew(&h, &me, &feed, &release("99.0.0", &hex(&new)), &stop));
    assert_eq!(std::fs::read(&me).unwrap(), new);
    game::tidy(&me);
    assert_eq!(std::fs::read_dir(&h.0).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().contains("Launcher")).count(), 1);
}

#[test]
fn a_release_is_read_strictly() {
    let sha = "a".repeat(64);
    assert!(Release::parse(&format!("version 1\ngame a.zip {sha} 10")).is_some());
    for bad in [format!("game a.zip {sha} 10"), format!("version 1\ngame ../a.zip {sha} 10"), format!("version 1\ngame a.zip {sha} 0"), format!("version 1\ngame a.zip {} 10", &sha[1..]), format!("version 1\ngame a.zip {sha} 99999999999")] {
        assert_eq!(Release::parse(&bad), None, "{bad}");
    }
}

/// On Windows, with programs of its own as the game: one that stays up, and one that
/// falls over at once.
#[cfg(windows)]
mod played {
    use super::*;

    fn program(name: &str) -> Vec<u8> {
        std::fs::read(format!("C:\\Windows\\System32\\{name}")).unwrap()
    }

    fn job(h: &Home, feed: &str) -> (End, Vec<Stage>) {
        let job = Job { home: h.clone(), feed: feed.into(), args: ["-n", "9", "127.0.0.1"].map(Into::into).to_vec(), me: None };
        let mut seen = Vec::new();
        let end = job.run(&AtomicBool::new(false), &mut |s, _| if !matches!(s, Stage::Updating { .. }) { seen.push(s.clone()) });
        (end, seen)
    }

    #[test]
    fn the_game_open_is_left_alone_and_updated_the_next_time() {
        let ((s, feed), h) = (serve(), folder("open"));
        publish(&s, "1", &program("PING.EXE"));
        let (end, seen) = job(&h, &feed);
        assert_eq!((end, seen), (End::Playing, vec![Stage::Checking, Stage::Placing, Stage::Updated, Stage::Starting]));
        assert!(h.open(), "it is up");
        let two = [program("PING.EXE"), b"two".to_vec()].concat();
        publish(&s, "2", &two);
        let (end, seen) = job(&h, &feed);
        assert_eq!((end, seen), (End::Playing, vec![Stage::Checking, Stage::Open, Stage::Starting]));
        assert_eq!(h.here().unwrap().version, "1");
        while h.open() {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        assert_eq!(job(&h, &feed).0, End::Playing);
        assert_eq!(h.here().unwrap().version, "2");
        // no internet: it is started all the same
        while h.open() {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        let (end, seen) = job(&h, "http://127.0.0.1:9/");
        assert_eq!((end, seen), (End::Playing, vec![Stage::Checking, Stage::Without(Trouble::Offline), Stage::Starting]));
    }

    #[test]
    fn a_new_version_that_falls_over_gives_way_to_the_one_before() {
        let ((s, feed), h) = (serve(), folder("falls"));
        publish(&s, "1", &program("PING.EXE"));
        assert_eq!(job(&h, &feed).0, End::Playing);
        while h.open() {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        // (asked for nonsense, it ends with an error)
        publish(&s, "2", &program("where.exe"));
        let (end, seen) = job(&h, &feed);
        assert_eq!((end, seen), (End::Playing, vec![Stage::Checking, Stage::Placing, Stage::Updated, Stage::Starting, Stage::WentBack]));
        assert_eq!(h.here().unwrap().version, "1");
    }
}

//! Every stage of the launcher drawn to a file: `cargo run --release --example pictures
//! -- <folder> [pixels a unit]`. Raw RGBA; and the icon's sizes.

use std::path::PathBuf;
use stone_launcher::game::Trouble;
use stone_launcher::run::Stage;
use stone_launcher::view::{Bar, Gem, Scene, Spot, icon};

fn main() {
    let to: PathBuf = std::env::args().nth(1).expect("a folder").into();
    let k: f32 = std::env::args().nth(2).and_then(|k| k.parse().ok()).unwrap_or(2.0);
    let (with, without) = (Scene::new(k, true), Scene::new(k, false));
    const MB: u64 = 1_048_576;
    let v = "2026.12.25";
    for (name, s, v) in [
        ("1-checking", Stage::Checking, v),
        ("2-installing", Stage::Updating { first: true, had: 9 * MB / 2, size: 142 * MB / 10 }, v),
        ("3-updating", Stage::Updating { first: false, had: 91 * MB / 10, size: 142 * MB / 10 }, v),
        ("4-placing", Stage::Placing, v),
        ("5-up-to-date", Stage::UpToDate, v),
        ("6-starting", Stage::Starting, v),
        ("7-offline", Stage::Without(Trouble::Offline), v),
        ("8-update-failed", Stage::Without(Trouble::Cut), v),
        ("9-game-open", Stage::Open, v),
        ("10-went-back", Stage::WentBack, v),
        ("11-first-install-failed", Stage::Failed(Trouble::Offline), ""),
        ("12-launcher", Stage::Renewing, v),
        ("13-finished", Stage::Updated, v),
        ("14-damaged", Stage::Without(Trouble::Damaged), v),
    ] {
        let look = s.look(v);
        let hidden = look.bar == Bar::Hidden;
        let f = if hidden { &without } else { &with }.draw(&look, 1.55, hidden.then_some(Spot::Button(0)), false);
        std::fs::write(to.join(format!("{name}.{}x{}.raw", f.w, f.h)), f.rgba).unwrap();
    }
    for n in [16, 20, 24, 32, 40, 48, 64, 128, 256] {
        std::fs::write(to.join(format!("icon.{n}x{n}.raw")), icon(n, Gem::Sapphire).rgba).unwrap();
    }
}

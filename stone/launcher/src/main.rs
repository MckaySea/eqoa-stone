#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    window::main();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("the launcher's window is Windows' own; its stages can be drawn with: cargo run --example pictures");
}

//! The Stone UI: what it adds to `bindpage.rs`, kept out of the official file.

use super::*;

/// What a row's button is, in words; none where it has none.
pub fn pad_word(b: &binds::Binds, row: usize) -> String {
    let name = |g: Option<u8>| {
        let id = g.and_then(|g| binds::BUTTONS.get(g as usize)).map_or("", |b| b.0);
        match id {
            "up" | "down" | "left" | "right" => format!("D-pad {id}"),
            id if id.len() == 2 => id.to_uppercase(),
            id => id.chars().take(1).flat_map(char::to_uppercase).chain(id.chars().skip(1)).collect(),
        }
    };
    match ROWS[row].pad {
        Pad::None => name(b.row_button(row)),
        Pad::Button(f) => name(Some(b.button(binds::bit_index(f).unwrap_or(0))).filter(|&g| g != binds::NO_BUTTON)),
        Pad::Stick(right, d) => format!("{} stick {}", if right { "R" } else { "L" }, match d {
            Dir::Up => "up",
            Dir::Down => "down",
            Dir::Left => "left",
            Dir::Right => "right",
        }),
        Pad::KeysOnly => String::new(),
    }
}

impl ControlsPage {
    /// Whether the key (`col` 0) or the button of `row` can be moved.
    pub fn may(row: usize, col: i32) -> bool {
        Self::bindable(row as i32, col)
    }

    /// `row`'s key or button waited for (the pop-up settings').
    pub fn wait_for(&mut self, row: usize, col: i32, cues: &mut Vec<i32>) {
        (self.row, self.col) = (row as i32, col);
        self.select(cues);
    }

    /// `row`'s key taken off it.
    pub fn unbind(&mut self, row: usize, cues: &mut Vec<i32>) {
        (self.row, self.col) = (row as i32, 0);
        self.clear_key(cues);
    }

    /// Defaults.
    pub fn put_back(&mut self, cues: &mut Vec<i32>) {
        self.row = defaults();
        self.select(cues);
    }

    /// What is waited for, or what the last change did.
    pub fn said(&self, vui: &Vui) -> Option<String> {
        let what = || label(vui, self.row.max(0) as usize);
        match self.capture {
            Some(Column::Pad) => Some(format!("Press the controller's button for {}. Esc gives up.", what())),
            Some(_) => Some(format!("Press the key for {} (a middle or side mouse button, or the wheel, will do too). Esc gives up.", what())),
            None => self.note.clone(),
        }
    }
}

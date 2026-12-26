//! The Stone UI: a login page's message (`VIGUIDialog`) as the PC interface's: a panel as
//! big as its words, with buttons to click. Enter and Escape answer it as they did.

use super::*;
use crate::pregame::station::renderer::stone_ui::{self as form, SOFT};
use crate::skin::paint::WHITE;

const WIDE: f32 = 300.0;
const PAD: f32 = 17.0;
const K: f32 = 0.60;
const ROW: f32 = 13.4;
/// The most lines at a time; the rest scroll.
const MOST: usize = 15;

impl Dialog {
    /// The wheel over it.
    pub fn scrolled(&mut self, lines: f32) {
        let end = (self.rows.unwrap_or(0) - 7).max(0);
        self.scroll = (self.scroll - lines.signum() as i32 * 3).clamp(0, end);
    }

    /// Its buttons, the first the one Enter presses: their words and their keys.
    fn answers(&self, vui: &Vui) -> Vec<(String, i32)> {
        let cancel = vui.words.get(753, vui.language).to_string();
        match (self.prompt, self.confirm) {
            (false, _) => Vec::new(),
            (_, true) if self.action == "DisconnectConfirmed" => vec![("Disconnect".into(), 134), (cancel, 132)],
            (_, true) => vec![(cancel, 132)],
            _ => vec![(vui.words.get(1237, vui.language).to_string(), 134)],
        }
    }

    /// The message drawn; false where the raster is not the PC interface's.
    pub fn message_draw(&mut self, vui: &Vui, r: &mut dyn Layout, pointer: Option<[f32; 2]>) -> bool {
        if !r.skinned() || !self.is_open() {
            return false;
        }
        self.hits.clear();
        let words = String::from_utf16_lossy(&self.text);
        let words = plain(&words, &["|"]);
        let lines = form::wrap(r, &words, K, WIDE - 2.0 * PAD - 8.0);
        let shown = lines.len().min(MOST);
        // (`key_down` scrolls while there are more than seven under the first)
        self.rows = Some((lines.len() - shown) as i32 + 7);
        let first = (self.scroll.max(0) as usize).min(lines.len() - shown);
        self.scroll = first as i32;
        let answers = self.answers(vui);
        let tall = PAD + 27.0 + shown as f32 * ROW + if answers.is_empty() { 0.0 } else { 10.0 + form::BUTTON } + PAD - 3.0;
        let (x, top) = (320.0 - WIDE / 2.0, (form::MIDDLE - tall / 2.0).max(80.0));
        form::card(r, [x, top, WIDE, tall]);
        let title = String::from_utf16_lossy(&self.window.title.chars());
        let mut y = top + PAD - 5.0;
        form::heading(r, x + PAD, WIDE - 2.0 * PAD, y, &title);
        y += 32.0;
        let few = shown < 4;
        for l in &lines[first..first + shown] {
            if few {
                form::middle(r, [x + PAD, y, WIDE - 2.0 * PAD, ROW], K, WHITE, l);
            } else {
                form::text(r, x + PAD, y, K, WHITE, l);
            }
            y += ROW;
        }
        if lines.len() > shown {
            // how far down it is
            let (h, all) = (shown as f32 * ROW, lines.len() as f32);
            let at = [x + WIDE - PAD - 2.0, y - h, 2.4, h];
            form::rect(r, at, [0.0, 0.0, 0.0, 0.6]);
            form::rect(r, [at[0], at[1] + h * first as f32 / all, at[2], h * shown as f32 / all], SOFT);
        }
        y += 9.0;
        let n = answers.len() as f32;
        let bw = ((WIDE - 2.0 * PAD - 6.0 * (n - 1.0).max(0.0)) / n.max(1.0)).min(132.0);
        let mut bx = 320.0 - (bw * n + 6.0 * (n - 1.0)) / 2.0;
        for (k, (word, key)) in answers.iter().enumerate() {
            let at = [bx, y, bw, form::BUTTON];
            form::button(r, at, word, k == 0 && *key == 134, form::on(at, pointer));
            self.hits.push([at[0] as i32, at[1] as i32, (at[0] + at[2]) as i32, (at[1] + at[3]) as i32], *key);
            bx += bw + 6.0;
        }
        let keys: Vec<(&str, &str)> = answers.iter().map(|(w, k)| (if *k == 134 { "Enter" } else { "Esc" }, w.as_str())).collect();
        form::legend(r, &keys, |_| false);
        true
    }
}

/// `s` without the sentences that speak of one of `of`: the console's buttons (`|x`), where
/// the ones to click are under the words. A text of nothing else stays.
pub fn plain(s: &str, of: &[&str]) -> String {
    let mut kept = String::new();
    let mut from = 0;
    for (i, c) in s.char_indices() {
        let end = i + c.len_utf8();
        let ends = end == s.len() || (".?!".contains(c) && s[end..].starts_with([' ', '\n']));
        if ends {
            let sentence = &s[from..end];
            if !of.iter().any(|w| sentence.contains(w)) {
                kept.push_str(sentence);
            }
            from = end;
        }
    }
    if kept.trim().is_empty() { s.trim().to_string() } else { kept.trim().to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sentence that names a console's button goes, the rest stays as it is.
    #[test]
    fn a_messages_words_without_the_consoles_buttons() {
        assert_eq!(plain("Leave? This will disconnect you.  Press |x to go or |t to stay.", &["|"]), "Leave? This will disconnect you.");
        assert_eq!(plain("Version 1.5 is out.\nEnjoy", &["|"]), "Version 1.5 is out.\nEnjoy");
        assert_eq!(plain("Press |x.", &["|"]), "Press |x.", "nothing else to say");
        assert_eq!(plain("", &["|"]), "");
    }

    /// A question has both its answers to click, a message one, a wait none.
    #[test]
    fn a_message_has_its_buttons() {
        let vui = crate::pointer::testing::vui();
        let keys = |d: &Dialog| d.answers(&vui).iter().map(|a| a.1).collect::<Vec<_>>();
        let mut d = Dialog { prompt: true, ..Default::default() };
        assert_eq!(keys(&d), [134]);
        d.confirm = true;
        assert_eq!(keys(&d), [132], "a wait can be cancelled");
        d.action = "DisconnectConfirmed".into();
        assert_eq!(keys(&d), [134, 132]);
        d.prompt = false;
        assert!(keys(&d).is_empty());
    }

    /// The wheel goes to the last line and no further.
    #[test]
    fn a_long_message_scrolls() {
        let mut d = Dialog { rows: Some(12), ..Default::default() };
        d.scrolled(-1.0);
        assert_eq!(d.scroll, 3);
        d.scrolled(-1.0);
        assert_eq!(d.scroll, 5);
        d.scrolled(1.0);
        d.scrolled(1.0);
        assert_eq!(d.scroll, 0);
    }
}

//! The offence and defence modifiers, which the game shows nowhere: how many
//! levels lower a creature counts when the player strikes it, and when it strikes
//! the player (go-eqoa-server's `workbookmore.go`; OFF MOD and DEF MOD on the class
//! mastery pages). They are the masteries owned, whose sum the server sends with
//! the character and with every mastery bought (`net::dump::Mastery::stats`, 19 and
//! 20), and the spells on the player that say they change them.

/// Where the two are in the mastery's 29 statistics (`classmastery::STAT_NAMES`).
const OFF: usize = 19;
const DEF: usize = 20;

/// What the player has of the two: [offence, defence].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub masteries: [i32; 2],
    /// each spell on the player that changes one, by its name
    pub spells: Vec<(String, [i32; 2])>,
}

impl Mods {
    pub fn new(mastery: &[i64; 29], spells: impl IntoIterator<Item = (String, [i32; 2])>) -> Mods {
        let mut out = Mods { masteries: [mastery[OFF] as i32, mastery[DEF] as i32], spells: Vec::new() };
        for (name, m) in spells {
            if m != [0; 2] && !out.spells.iter().any(|s| s.0.eq_ignore_ascii_case(&name)) {
                out.spells.push((name, m));
            }
        }
        out
    }

    /// Offence (0) or defence (1), all of it.
    pub fn of(&self, n: usize) -> i32 {
        self.masteries[n] + self.spells.iter().map(|s| s.1[n]).sum::<i32>()
    }
}

/// How a modifier is written: "+4", "-2", "0".
pub fn signed(n: i32) -> String {
    if n == 0 { "0".into() } else { format!("{n:+}") }
}

/// What a spell's words say it does to the player's two: "OFF MOD +2", "Increase
/// Offensive Mod by 2", "Decrease Defensive Mod by 2". One that names no number
/// says nothing.
pub fn said(words: &str) -> [i32; 2] {
    let mut out = [0; 2];
    let words: Vec<String> = words.to_lowercase().split(|c: char| !(c.is_ascii_alphanumeric() || c == '+' || c == '-')).filter(|w| !w.is_empty()).map(String::from).collect();
    let mut down = false;
    for (i, w) in words.iter().enumerate() {
        match w.as_str() {
            "increase" | "increases" | "raise" | "raises" | "buff" => down = false,
            "decrease" | "decreases" | "lower" | "lowers" | "debuff" => down = true,
            _ => {}
        }
        let which = match w.as_str() {
            "off" | "offense" | "offensive" => 0,
            "def" | "defense" | "defensive" => 1,
            _ => continue,
        };
        if !words.get(i + 1).is_some_and(|m| m == "mod" || m == "mods") {
            continue;
        }
        let at = if words.get(i + 2).is_some_and(|b| b == "by") { i + 3 } else { i + 2 };
        let Some(n) = words.get(at).and_then(|n| n.trim_start_matches('+').parse::<i32>().ok()) else { continue };
        out[which] += if down && n > 0 { -n } else { n };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spells_words_say_what_it_changes() {
        assert_eq!(said("Self, DEX +50 HP MAX +500 OFF MOD +2, perm"), [2, 0]);
        assert_eq!(said("Max HP +500, AC +250, Off Mod +2, Def Mod +2, STA +25, WIS +25."), [2, 2]);
        assert_eq!(said("Self, Increase Offensive Mod by 3, 30min"), [3, 0]);
        assert_eq!(said("Increase AC by 100, Decrease Defensive Mod by 2, 30sec"), [0, -2]);
        assert_eq!(said("Gives STR +50, STRMax +100, Off Mod +4, Def Mod -2"), [4, -2]);
        assert_eq!(said("Decrease Offensive Mod by 1. Increase Defensive Mod by 5."), [-1, 5]);
        for none in ["Raises offense.", "Target, Increase AC by 40", "Target, Debuff Hp by 32 Modified 15% based on DEX", "A buff that raises your defense by 20", ""] {
            assert_eq!(said(none), [0, 0], "{none}");
        }
    }

    #[test]
    fn masteries_and_spells_add_and_a_spell_counts_once() {
        let mut m = [0i64; 29];
        (m[OFF], m[DEF], m[18], m[21]) = (4, 1, 250, 9);
        let mods = Mods::new(&m, [("Hero's Mantle".into(), [2, 0]), ("hero's mantle".into(), [2, 0]), ("Center".into(), [0, 0]), ("Curse".into(), [0, -3])]);
        assert_eq!((mods.of(0), mods.of(1), mods.spells.len()), (6, -2, 2));
        assert_eq!([signed(mods.of(0)), signed(mods.of(1)), signed(0)], ["+6", "-2", "0"]);
        assert_eq!((crate::classmastery::STAT_NAMES[OFF], crate::classmastery::STAT_NAMES[DEF]), ("OFF MOD", "DEF MOD"));
    }
}

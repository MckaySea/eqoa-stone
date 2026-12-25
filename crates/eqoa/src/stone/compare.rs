//! The Stone UI: what it adds to `compare.rs`, kept out of the official file.

use super::*;

/// Compare Gear said in lines (the PC interface's two-sided page,
/// `extras::shelf`): what `it` would take off, then each stat that changes and
/// by how much, green for more and red for less. Nothing with Compare Gear off,
/// for what is not worn, or for what is worn already.
pub fn in_words(inv: &ItemList, it: &NetItem, class: i64, race: i64, level: i64, words: &vi::strtab::StringTable) -> Vec<(String, [f32; 4])> {
    if !crate::settings::compare_gear(true) || it.item.wear_slot < 0 || it.equip_slot != -1 {
        return Vec::new();
    }
    let Some((c, with)) = compare_other(inv, it, class, race, level) else { return Vec::new() };
    let head = [0.60, 0.66, 0.78, 1.0];
    let mut out = Vec::new();
    if !c.usable {
        out.push(("You cannot wear this".to_string(), [0.92, 0.42, 0.40, 1.0]));
    }
    let names: Vec<&str> = c.replaced.iter().filter_map(|&k| with.items.get(k)).map(|x| x.item.name.as_str()).collect();
    out.push((if names.is_empty() { "Fills an empty slot".to_string() } else { format!("Instead of {}", names.join(" and ")) }, head));
    let before = out.len();
    for l in c.lines.iter().filter(|l| l.diff() != 0) {
        let color = if l.diff() > 0 { [0.45, 0.85, 0.55, 1.0] } else { [0.92, 0.42, 0.40, 1.0] };
        out.push((format!("{}  {} ({})", label(words, 0, l.stat), l.new, signed(l.diff())), color));
    }
    if out.len() == before {
        out.push(("No change".to_string(), head));
    }
    out
}

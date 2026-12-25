//! The Stone UI: what it adds to `autocast.rs`, kept out of the official file.

use super::*;

/// Whether Self Cast (`Play::self_cast`) puts ability `a` on the player with an
/// enemy targeted: whatever does its target good (`does_good`), and nothing laid
/// on an enemy. Wider than `mouseover`, which leaves out what `guess` reads as an
/// attack for the harm in its words (a damage shield, a proc, "Damages those who
/// strike the target."), and narrower: `guess` reads a hold that names its minutes
/// ("Roots the target for 2 min") as a buff, which here would root the player. A
/// resurrection and a gate go at the target as ever.
pub fn self_cast(a: &Ability) -> bool {
    if a.scope != 1 || summons_pet(a) {
        return false;
    }
    let d = format!("{} {} ", a.name, a.desc).to_lowercase();
    does_good(&a.desc.to_lowercase()).unwrap_or_else(|| cures(a) || (mouseover(a) && (guess(a) == Some(Kind::Heal) || !has(&d, ENEMYS))))
}

/// Whether ability `a` goes to the ally picked beside an enemy (`Play::ally_for`):
/// what does its target good, and a resurrection or a gate cast at a target, which
/// are a friend's and nobody else's.
pub fn for_an_ally(a: &Ability) -> bool {
    let d = format!("{} {} ", a.name, a.desc).to_lowercase();
    self_cast(a) || (a.scope == 1 && !has(&d, HARMS) && has(&d, &["resurrect", "ressurect", "revive", " rez", "gate to"]))
}

/// Whether description `d` (lowercase) does its target good, where its own words
/// say: the records' short lines ("Target, Increase AC by 10, 30min") by what they
/// do first, for a price or a proc's harm comes after; the sentences by a friend's
/// words. None: neither.
pub(super) fn does_good(d: &str) -> Option<bool> {
    let d = d.trim();
    let d = d.strip_prefix("cm: ").unwrap_or(d);
    if let Some(line) = d.strip_prefix("target") {
        if has(line.split(',').next().unwrap_or(""), &["undead", "animal"]) {
            return Some(false);
        }
        if let Some(line) = line.strip_prefix(',') {
            let first = line.split([',', ';']).next().unwrap_or("").trim();
            if has(first, &["when it hits", "when they hit", "when hit"]) || has(first, &["proc", "damage shield", "damageshield"]) {
                return Some(true);
            }
            if has(first, &["hate", "caster", "self", "aggro"]) {
                return Some(false);
            }
            if ["increase", "buff", "resist ", "regenerat", "cure", "remove", "sow", "glorious"].iter().any(|w| first.starts_with(w)) {
                return Some(true);
            }
            if ["decrease", "ecrease", "debuff", "drain", "damage", "aoe", "steal", "root", "snare", "charm", "lull", "stun", "mez", "fear", "pickpocket", "set "].iter().any(|w| first.starts_with(w)) {
                return Some(false);
            }
            return None;
        }
    }
    // a damage shield's harm is to who hits its wearer, a weapon's to who it hits
    if has(d, &["those who strike", "those who hit", "those who attack", "damage shield"]) || (has(d, &["target's weapon", "target's attacks"]) && !has(d, WORSENS)) {
        return Some(true);
    }
    if has(d, WORSENS) {
        return Some(false);
    }
    has(d, &["increases the target's", "raises the target's", "improves the target's", "strengthens the target", "the target larger", "the target smaller", "damage taken", "protects the target", "shields the target", "blesses the target", "hastens the target", "restores the target's", "power to the target"]).then_some(true)
}

/// What a sentence says of a harm to its target that names no damage ("saps the
/// target's stamina, agility and armor for a minute").
pub(super) const WORSENS: &[&str] = &["saps", "dulls", "lowers", "weakens", "withers", "tears at", "drains", "siphons", "steals", "pulls the power", "hinder", "slows the", "strikes the target", "resisted by", "target's hate"];

/// The words of what is laid on an enemy with no harm named ("slowly" is a
/// heal's).
pub(super) const ENEMYS: &[&str] = &[
    "root", "snare", "slow ", "slows", "slowed", "slowing", "mesmer", "mez", "enthral", "entranc", "sleep", "slumber", "fear", "terror", "terrif", "blind", "silence", "stun", "daze", "dazing", "confus", "paraly", "immobil", "entangl", "taunt", "hate", "charm", "lull", "pacif",
    "calm", "sooth", "dispel", "enemy", "enemies", "foe", "opponent", "hostile", "reduce", "reducing", "lowers", "weaken", "saps", "dulls", "wither", "sicken",
];

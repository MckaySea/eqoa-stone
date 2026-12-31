//! How long the player's charm still holds, on the pet's card in the PC interface, in
//! the Controller one on the charmed creature's name plate.
//!
//! No server sends it. It is worked out as the server does: the charm's own time, plus a
//! share of the caster's charisma in seconds ("Increase 25% based on CHA"), from when the
//! creature becomes the player's pet. The time is the ability's words' where they give one.

use super::Play;
use web_time::{Duration, Instant};

/// How long after its cast is asked for a charm may still take hold.
const LANDS: Duration = Duration::from_secs(30);

/// The charms whose words give no time, or not the exact one: their seconds, and the
/// percent of the caster's charisma added.
const KNOWN: [(&str, u64, u64); 15] = [
    ("entrancing enticement", 240, 25),
    ("entrancing charm", 270, 25),
    ("entrancing cajoling", 150, 25),
    ("entrancing coercion", 330, 25),
    ("entrancing captivation", 360, 25),
    ("entrancing allure", 360, 25),
    ("binding grasp", 18_000, 100),
    ("entrancing song", 1800, 25),
    ("charm", 135, 25),
    ("coerce", 165, 25),
    ("charm undead", 120, 25),
    ("command undead", 120, 25),
    ("control undead", 120, 25),
    ("coerce undead", 120, 25),
    ("cat magnetism", 2700, 0),
];

/// Its words say 45 minutes and it holds 30.
const WORDS_WRONG: &str = "entrancing song";

#[derive(Default)]
pub struct Charm {
    /// the last charm asked for: at whom, when, its seconds and percent
    asked: Option<(u32, Instant, u64, u64)>,
    /// the creature held, and until when
    held: Option<(u32, Instant)>,
}

/// The seconds a time in `words` gives ("2.2min", "150sec", "45 minutes").
fn words_time(words: &str) -> Option<f64> {
    let b = words.as_bytes();
    let mut at = 0;
    while at < b.len() {
        if !b[at].is_ascii_digit() {
            at += 1;
            continue;
        }
        let from = at;
        while at < b.len() && (b[at].is_ascii_digit() || b[at] == b'.') {
            at += 1;
        }
        let unit = words[at..].trim_start();
        let each = [("min", 60.0), ("sec", 1.0), ("hour", 3600.0)].into_iter().find(|(u, _)| unit.starts_with(u)).map(|(_, s)| s);
        if let (Some(each), Ok(n)) = (each, words[from..at].trim_end_matches('.').parse::<f64>()) {
            return Some(n * each);
        }
    }
    None
}

/// The number before "% based on cha".
fn words_share(words: &str) -> Option<u64> {
    let before = &words[..words.find("% based on cha")?];
    before[before.rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| i + 1)..].parse().ok()
}

/// A charm's seconds and percent of charisma; None for any other ability, or a charm
/// whose time is not known.
fn charm_time(name: &str, desc: &str) -> Option<(u64, u64)> {
    let name = name.trim_end_matches('\0').trim().to_lowercase();
    let words = desc.to_lowercase();
    let known = KNOWN.iter().find(|k| k.0 == name).map(|k| (k.1, k.2));
    if known.is_none() && !words.split(|c: char| !c.is_alphabetic()).any(|w| w == "charm" || w == "charms") {
        return None;
    }
    let Some(said) = words_time(&words).filter(|_| name != WORDS_WRONG) else { return known };
    match known {
        // the words' are the same, rounded
        Some((secs, share)) if (said - secs as f64).abs() < 0.03 * secs as f64 => Some((secs, share)),
        _ => Some((said.round() as u64, words_share(&words).or(known.map(|k| k.1)).unwrap_or(0))),
    }
}

/// "4:59:10", "29:41", "0:07".
fn clock(left: Duration) -> String {
    // a second begun is a second left
    let s = left.as_millis().div_ceil(1000);
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

impl Play {
    /// The ability `id` was asked for at `target`.
    pub(super) fn charm_asked(&mut self, id: i64, target: u32, now: Instant) {
        if let Some((secs, share)) = self.abilities.get(&id).and_then(|a| charm_time(&a.name, &a.desc)) {
            self.charm.asked = Some((target, now, secs, share));
        }
    }

    /// The server gave the player this pet, or none.
    pub(super) fn charm_pet(&mut self, pet: Option<u32>, now: Instant) {
        let Some(id) = pet else {
            self.charm.held = None;
            return;
        };
        if let Some((_, at, secs, share)) = self.charm.asked.take_if(|a| a.0 == id)
            && now.duration_since(at) < LANDS
        {
            let cha = self.stats.stat[6].max(0) as u64;
            self.charm.held = Some((id, now + Duration::from_secs(secs) + Duration::from_millis(share * cha * 10)));
        } else if self.charm.held.is_some_and(|h| h.0 != id) {
            self.charm.held = None;
        }
    }

    /// The line under the plate of creature `id`: the time left, where it is the charmed one.
    pub(super) fn charm_tag(&self, id: u32, now: Instant) -> Option<String> {
        self.charm_left(id, now).map(|t| format!("Charm {t}"))
    }

    /// The time alone, as the pet's card has it.
    pub(super) fn charm_left(&self, id: u32, now: Instant) -> Option<String> {
        let (held, until) = self.charm.held?;
        (held == id && id == self.pet_id).then(|| clock(until.saturating_duration_since(now)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::autoplay::tests::{creature, rig};
    use super::*;

    #[test]
    fn a_charms_time_from_its_words_or_the_known() {
        for (name, desc, want) in [
            ("Captivate Animal", "Target, Charm ; Increase 25% based on CHA, 30min", Some((1800, 25))),
            ("Captivate Animal", "Target, Charm ; Increase 25% based on CHA, 2min", Some((120, 25))),
            ("Cajole", "Target, Charm ; Increase 25% based on CHA, 2.5min", Some((150, 25))),
            // rounded in the words
            ("Charm", "Target, Charm ; Increase 25% based on CHA, 2.2min", Some((135, 25))),
            ("Coerce\0", "Target, Charm ; Increase 25% based on CHA, 2.7min", Some((165, 25))),
            // no time in the words
            ("Entrancing Charm", "Charms an enemy to aid you.", Some((270, 25))),
            ("Binding Grasp", "Target, Charm ; Increase 25% based on CHA, Charms up to level 58 mobs", Some((18_000, 100))),
            ("Coerce Undead", "CM: Charm an Undead", Some((120, 25))),
            // a server's own time
            ("Entrancing Cajoling", "Charms an enemy to aid you.", Some((150, 25))),
            ("Entrancing Cajoling", "Charms an enemy to aid you. 5min", Some((300, 25))),
            // wrong in the words
            ("Entrancing Song", "Charm up to level 54. Duration: 45 min", Some((1800, 25))),
            ("Cat Magnetism", "CM: No beast of the wild can resist a kerran's charm: an animal up to level 50 follows the khajii for 45 minutes.", Some((2700, 0))),
            // none
            ("Some New Charm", "Charms an enemy.", None),
            ("Lull", "Reduces Aggression towards you, 2min", None),
            ("Charming Aura", "Increase Charisma, 30min", None),
        ] {
            assert_eq!(charm_time(name, desc), want, "{name}: {desc}");
        }
    }

    #[test]
    fn the_clock() {
        for (ms, want) in [(17_950_000, "4:59:10"), (1_781_000, "29:41"), (1_780_001, "29:41"), (7_000, "0:07"), (0, "0:00")] {
            assert_eq!(clock(Duration::from_millis(ms)), want);
        }
    }

    /// A charm that takes hold is timed, with the caster's charisma; another's plate, a
    /// summoned pet and a charm let go have none.
    #[test]
    fn a_charm_is_timed_while_it_holds() {
        let (mut p, _) = rig(&[]);
        let ability = net::dump::Ability { id: 9, name: "Captivate Animal".into(), desc: "Target, Charm ; Increase 25% based on CHA, 30min".into(), ..Default::default() };
        p.abilities.insert(9, ability);
        p.entities.slots[1] = Some(creature(0x200, 0, [5.0; 3]));
        p.stats.stat[6] = 163;
        let t = Instant::now();
        let after = |s: u64| t + Duration::from_secs(s);
        let give = |p: &mut Play, pet: Option<u32>, at| {
            p.pet_id = pet.unwrap_or(u32::MAX);
            p.charm_pet(pet, at);
        };
        // a summoned pet, with a charm asked for at another
        p.charm_asked(9, 0x200, t);
        give(&mut p, Some(0x300), after(1));
        assert_eq!(p.charm_tag(0x300, after(1)), None);
        // it takes hold: 1800 s and 40.75
        give(&mut p, Some(0x200), after(3));
        assert_eq!(p.charm_tag(0x200, after(3)).as_deref(), Some("Charm 30:41"));
        assert_eq!(p.charm_tag(0x200, after(1803)).as_deref(), Some("Charm 0:41"));
        assert_eq!(p.charm_tag(0x200, after(9999)).as_deref(), Some("Charm 0:00"));
        assert_eq!(p.charm_tag(0x201, after(3)), None);
        // the same pet told of again keeps its time
        give(&mut p, Some(0x200), after(600));
        assert_eq!(p.charm_tag(0x200, after(603)).as_deref(), Some("Charm 20:41"));
        // let go
        give(&mut p, None, after(700));
        assert_eq!(p.charm_tag(0x200, after(700)), None);
        // resisted: one that comes long after is not that cast's
        p.charm_asked(9, 0x200, after(800));
        give(&mut p, Some(0x200), after(900));
        assert_eq!(p.charm_tag(0x200, after(900)), None);
    }
}

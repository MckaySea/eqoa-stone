//! The items, spells, class masteries and quest guides EQOA-Data holds
//! (`tools/gen_database.py`), for the Find window (`floats::find`) and what a creature
//! drops (`floats::drops`); and what the client has itself been shown of an item, whose
//! own picture and numbers go before the guide's (`note`, `record`).

use net::dump::{Item, ItemStat, NetItem};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Read as _;
use std::sync::OnceLock;

static PACKED: &[u8] = include_bytes!("database.txt.gz");

pub struct Thing {
    pub name: &'static str,
    pub kind: &'static str,
    pub wear: i64,
    pub level: i64,
    pub classes: i64,
    pub races: i64,
    pub stats: &'static str,
    pub damage: i64,
    pub attack: i64,
    pub hp: i64,
    pub wears: i64,
    pub stack: i64,
    /// t no trade, l lore, r one that is rented
    pub flags: &'static str,
    /// mobDrop, merchant, questReward or crafting; whose, and where
    pub from: &'static str,
    pub whose: &'static str,
    pub place: &'static str,
    pub desc: &'static str,
}

pub struct Spell {
    pub name: &'static str,
    pub class: &'static str,
    pub level: i64,
    pub source: &'static str,
    pub icon: &'static str,
    pub desc: &'static str,
}

pub struct Mastery {
    pub name: &'static str,
    pub whose: &'static str,
    pub group: &'static str,
    pub desc: &'static str,
    /// lines parted by 0x1F, a heading's with '#' before it
    pub ranks: &'static str,
}

pub struct Guide {
    pub name: &'static str,
    pub part: &'static str,
    pub level: &'static str,
    pub class: &'static str,
    pub npc: &'static str,
    pub place: &'static str,
    pub text: &'static str,
}

#[derive(Default)]
pub struct Database {
    pub items: Vec<Thing>,
    pub spells: Vec<Spell>,
    pub masteries: Vec<Mastery>,
    pub guides: Vec<Guide>,
    /// an item by its name in small letters
    by_name: HashMap<String, usize>,
}

/// Read once, the first time it is asked for.
pub fn get() -> &'static Database {
    static DB: OnceLock<Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut text = String::new();
        if let Err(e) = flate2::read::GzDecoder::new(PACKED).read_to_string(&mut text) {
            crate::say(&format!("the client's database did not read: {e}"));
        }
        read(text.leak())
    })
}

fn read(text: &'static str) -> Database {
    let n = |s: &str| s.parse::<i64>().unwrap_or(0);
    let mut d = Database::default();
    for line in text.lines() {
        let f: Vec<&'static str> = line.split('\t').collect();
        match f[..] {
            ["I", name, kind, wear, level, classes, races, stats, damage, attack, hp, wears, stack, flags, from, whose, place, desc] => {
                d.by_name.entry(name.to_lowercase()).or_insert(d.items.len());
                d.items.push(Thing { name, kind, wear: n(wear), level: n(level), classes: n(classes), races: n(races), stats, damage: n(damage), attack: n(attack), hp: n(hp), wears: n(wears), stack: n(stack).max(1), flags, from, whose, place, desc });
            }
            ["S", name, class, level, source, icon, desc] => d.spells.push(Spell { name, class, level: n(level), source, icon, desc }),
            ["M", name, whose, group, desc, ranks] => d.masteries.push(Mastery { name, whose, group, desc, ranks }),
            ["G", name, part, level, class, npc, place, text] => d.guides.push(Guide { name, part, level, class, npc, place, text }),
            _ => {}
        }
    }
    d
}

impl Database {
    pub fn item(&self, name: &str) -> Option<usize> {
        self.by_name.get(&bare(name)).copied()
    }
}

/// `name` as the lists know it: small letters, without a count before it or a note in
/// brackets after it.
pub fn bare(name: &str) -> String {
    let s = name.split(" (").next().unwrap_or(name).trim();
    let s = match s.split_once(' ') {
        Some((n, rest)) if n.trim_end_matches('x').parse::<u32>().is_ok() => rest,
        _ => s,
    };
    s.to_lowercase()
}

impl Thing {
    /// As the server would send it, for the client's own describers.
    pub fn net(&self) -> NetItem {
        let stats = self.stats.split(',').filter_map(|s| s.split_once(':')).filter_map(|(i, v)| Some(ItemStat { id: i.parse().ok()?, value: v.parse().ok()? })).collect();
        NetItem {
            quantity: 1,
            cur_hp: self.hp,
            equip_slot: -1,
            quick_slot: -1,
            item: Item {
                name: self.name.into(),
                desc: self.desc.into(),
                icon: icon_of(self.name).unwrap_or_else(|| art(self.name, self.kind, self.wear, self.attack)),
                wear_slot: self.wear,
                level_req: self.level,
                class_mask: self.classes,
                race_mask: self.races,
                damage: self.damage,
                attack_type: self.attack,
                max_hp: self.hp,
                durability: self.wears,
                max_stack: self.stack,
                no_trade: i64::from(self.flags.contains('t')),
                lore: i64::from(self.flags.contains('l')),
                rent: 1,
                stats,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// What it is, in a word or two.
    pub fn what(&self) -> &'static str {
        what(self.wear, self.attack, self.kind)
    }
}

/// What a thing is, in a word or two, by where it is worn, how it is swung and its kind.
pub fn what(wear: i64, attack: i64, kind: &str) -> &'static str {
    {
        match wear {
            1 => "Head",
            2 => "Robe",
            3 => "Ear",
            4 => "Neck",
            5 => "Chest",
            6 => "Forearm",
            7 => "Forearms",
            8 => "Ring",
            9 => "Waist",
            10 => "Legs",
            11 => "Feet",
            13 => "Shield",
            16 => "Bow",
            17 => "Thrown",
            18 => "Held",
            19 => "Hands",
            12 | 14 | 15 => match attack {
                1 => "Sword or axe, one hand",
                2 => "Sword or axe, two hands",
                3 => "Mace or staff, one hand",
                4 => "Mace or staff, two hands",
                5 => "Dagger or spear, one hand",
                6 => "Spear, two hands",
                _ if wear == 14 => "Off hand",
                _ => "Weapon",
            },
            _ if kind.contains("rafting") || kind == "tailoring" => "Crafting",
            _ => "Item",
        }
    }
}

// ---- pictures ---------------------------------------------------------------

/// A picture of the disc's own (ITEMICON.ESF) for a thing the client has not been
/// shown: by a word of its name, else by what it is.
pub fn art(name: &str, kind: &str, wear: i64, attack: i64) -> i64 {
    let low = name.to_lowercase();
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).collect();
    let has = |w: &[&str]| w.iter().any(|w| words.iter().any(|x| x == w || (x.len() == w.len() + 1 && x.ends_with('s') && x.starts_with(w))));
    // a weapon, by what it is called and how it is swung
    if matches!(wear, 12 | 14 | 15) || (wear == -1 && attack > 0) {
        const NAMED: [(&[&str], i64); 26] = [
            (&["wand", "rod"], -593164599),
            (&["scepter", "sceptre"], 747083025),
            (&["staff", "quarterstaff", "stave", "cane"], 25125364),
            (&["scythe"], -1601496691),
            (&["sickle", "kama"], 47323628),
            (&["katana"], 724322735),
            (&["scimitar", "sabre", "saber", "cutlass"], 506409893),
            (&["rapier", "foil"], -1778984458),
            (&["hatchet", "handaxe"], 1936628041),
            (&["axe", "waraxe", "cleaver"], 219574349),
            (&["halberd", "glaive", "poleaxe"], 569415544),
            (&["hammer", "maul", "mallet"], -133430711),
            (&["flail", "morningstar", "star"], -899623943),
            (&["club", "cudgel", "bat"], -1405600909),
            (&["mace"], 400612971),
            (&["trident", "fork"], 1202280489),
            (&["spear", "lance", "pike", "javelin"], 1872350256),
            (&["kris"], 1888840149),
            (&["sai"], 1903289894),
            (&["claw", "talon", "katar", "knuckles"], 259449042),
            (&["dagger", "dirk", "knife", "stiletto", "shiv", "gladius"], -541133199),
            (&["torch"], 560986259),
            (&["pick"], -532756500),
            (&["drum"], 228358511),
            (&["lute", "mandolin", "lyre"], 1592807255),
            (&["sword", "blade", "longsword", "broadsword", "claymore", "smallsword"], 1681985143),
        ];
        if let Some(a) = NAMED.iter().find(|n| has(n.0)) {
            // a great one of its kind
            return if attack == 2 && a.1 == 1681985143 { 901798929 } else { a.1 };
        }
        return match attack {
            2 => 901798929,
            3 => 400612971,
            4 => 25125364,
            5 => -541133199,
            6 => 1872350256,
            _ => 1681985143,
        };
    }
    let cloth = has(&["cloth", "silk", "woolen", "tattered", "leather", "hide", "rawhide", "padded", "tailored", "skin", "cured", "furred"]);
    match wear {
        1 if has(&["crown", "circlet", "tiara", "diadem"]) => return -1394394054,
        1 => return if cloth { 1396793324 } else { 1882596877 },
        2 if has(&["belt", "sash", "girdle", "buckle", "cord", "cinch", "waistband"]) => return if cloth || has(&["sash", "cord"]) { -1686939223 } else { 854628027 },
        2 => {
            const DYES: [i64; 6] = [1414103605, 1394465037, 1188988948, -1669429287, -1561884521, -600813022];
            return DYES[low.bytes().map(usize::from).sum::<usize>() % DYES.len()];
        }
        3 => return if has(&["hoop", "gold", "golden"]) { -520458434 } else { 1590998943 },
        4 => return if has(&["beads", "beaded", "pearl", "chain", "collar"]) { -1852058837 } else { 835586326 },
        5 => return if cloth { 430892660 } else { -427326871 },
        6 | 7 => return if cloth { -236882386 } else { -343493526 },
        8 => return if has(&["gold", "golden", "sun", "band"]) { -1505803670 } else { 1367648299 },
        9 => return if cloth { -1686939223 } else { 854628027 },
        10 => return if cloth { -827143156 } else { 332193609 },
        11 => return if cloth { 642957242 } else { 549277255 },
        13 => return if has(&["wooden", "oak", "oaken", "wood"]) { -512835643 } else if has(&["kite", "tower"]) { -748097228 } else { -1629971186 },
        16 => return if attack == 8 || has(&["crossbow"]) { 544383080 } else { 1282767813 },
        17 => return 165828228,
        19 => return if cloth { 1512526088 } else { -738219084 },
        20 => return -1004834866,
        _ => {}
    }
    const THINGS: [(&[&str], i64); 58] = [
        (&["scroll", "recipe", "pattern"], -749915304),
        (&["tome", "book", "guide", "journal", "ledger", "compendium", "manual", "libram"], 1856243648),
        (&["note", "letter", "message", "missive"], 1678411793),
        (&["map"], -1870724398),
        (&["potion", "elixir", "draught", "philter", "tonic", "antidote"], 209763529),
        (&["vial", "venom", "poison", "acid", "oil"], 1118800767),
        (&["water", "flask", "bottle", "spirit"], 1972343186),
        (&["mead", "ale", "beer", "wine", "mug"], 1685915108),
        (&["bread", "loaf"], -1298073656),
        (&["pie", "cake", "muffin"], -728607188),
        (&["cheese"], 1060273765),
        (&["fish", "trout", "bass", "pike", "salmon", "cod"], 632381853),
        (&["meat", "beef", "steak", "jerky", "flank", "haunch"], -84908632),
        (&["berry", "berries", "fruit"], -1023414165),
        (&["mushroom", "fungus", "spore"], 2114482233),
        (&["herb", "leaf", "leaves", "root", "weed", "moss"], 806013905),
        (&["flower", "rose", "blossom", "petal"], 759960290),
        (&["ruby", "garnet", "rubellite"], -1731215164),
        (&["sapphire", "aquamarine", "lapis"], 481511195),
        (&["emerald", "jade", "malachite", "peridot"], 140265582),
        (&["diamond", "crystal", "quartz", "shard"], 596177162),
        (&["gem", "jewel", "amber", "topaz", "opal", "pearl", "stone", "geode"], -1071168822),
        (&["rune", "glyph", "sigil"], 376230725),
        (&["orb", "globe", "sphere", "eye"], 946549360),
        (&["ore", "ingot", "bar", "metal", "iron", "steel", "alloy", "bronze", "silver", "mithril"], 1577500738),
        (&["hide", "pelt", "fur", "leather"], -1063213915),
        (&["skin", "wool"], 1482287140),
        (&["scale", "carapace", "shell"], -1346908902),
        (&["bones", "remains"], -1614633837),
        (&["bone", "femur"], -1493868095),
        (&["skull", "head"], 1723664032),
        (&["feather", "plume", "quill"], -1779699192),
        (&["fang", "tooth", "tusk", "horn", "stinger"], -974960463),
        (&["claw", "talon", "paw"], 1947622783),
        (&["tail"], -1470439167),
        (&["wing"], -3747433),
        (&["eyeball", "eyestalk"], 1656860043),
        (&["web"], 441928322),
        (&["silk", "thread", "spool", "yarn"], -1536792467),
        (&["ribbon", "cloth", "sash", "swatch"], 1018981325),
        (&["brain", "heart", "liver", "gland", "organ"], -1192765124),
        (&["powder", "dust", "ash", "salt", "sand"], 1753039320),
        (&["ribs", "teeth"], -525438732),
        (&["key"], 917681329),
        (&["idol", "symbol", "ankh", "holy"], 75937126),
        (&["totem", "fetish", "charm", "trinket", "relic"], 1049747273),
        (&["coin", "token", "tunar", "medal", "medallion"], 246013537),
        (&["dice", "die", "polyhedron"], 2006580784),
        (&["card"], -392857722),
        (&["rope", "cord", "string", "twine", "line"], 1342617881),
        (&["lantern", "candle", "lamp"], 2016753673),
        (&["chest", "box", "coffer"], 1580644010),
        (&["bag", "pouch", "sack", "purse"], 1270831960),
        (&["arrow", "bolt"], 2094679524),
        (&["gear", "cog", "spring"], 192051396),
        (&["drum"], 228358511),
        (&["horn", "flute"], 624020665),
        (&["wood", "plank", "branch", "stick", "log", "shaft", "bough"], 1277509455),
    ];
    if let Some(a) = THINGS.iter().find(|n| has(n.0)) {
        return a.1;
    }
    match (wear, kind) {
        (18, _) => 946549360,
        (_, "jewel crafting") => -1071168822,
        (_, "weapon crafting" | "armor crafting") => 1577500738,
        (_, "tailoring") => -1536792467,
        _ => 1270831960,
    }
}

/// A chest, for what is one of many.
pub const CHEST: i64 = 1287312294;

// ---- what the client has been shown -----------------------------------------

const FILE: &str = "item-pictures.opt";
/// No more are kept than this, nor written oftener.
const MOST: usize = 12_000;
const EVERY: i64 = 20_000;

#[derive(Default)]
struct Seen {
    read: bool,
    pictures: HashMap<String, i64>,
    items: HashMap<String, Item>,
    changed: bool,
    wrote: i64,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::default();
}

fn seen<R>(f: impl FnOnce(&mut Seen) -> R) -> R {
    SEEN.with(|s| {
        let s = &mut *s.borrow_mut();
        if !std::mem::replace(&mut s.read, true) {
            let text = crate::settings::store_read(FILE).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            s.pictures = text.lines().filter_map(|l| l.split_once('\t')).filter_map(|(i, n)| Some((n.to_string(), i.parse().ok()?))).take(MOST).collect();
        }
        f(s)
    })
}

/// An item the server has sent: its picture is its name's from now on.
pub fn note(it: &Item) {
    if it.name.is_empty() {
        return;
    }
    let icon = if net::session::EXPANSION_FLAGS & 2 != 0 && it.icon2 != 0 { it.icon2 } else { it.icon };
    let name = it.name.to_lowercase();
    seen(|s| {
        if icon != 0 && icon != -1 && s.pictures.get(&name) != Some(&icon) && s.pictures.len() < MOST && !name.contains(['\t', '\n']) {
            s.pictures.insert(name.clone(), icon);
            s.changed = true;
        }
        s.items.entry(name).or_insert_with(|| it.clone());
    });
}

/// The pictures kept, now and then.
pub fn keep(now: i64) {
    seen(|s| {
        if s.changed && (now - s.wrote).abs() >= EVERY {
            (s.changed, s.wrote) = (false, now);
            let mut all: Vec<_> = s.pictures.iter().collect();
            all.sort();
            let text: String = all.into_iter().map(|(n, i)| format!("{i}\t{n}\n")).collect();
            if let Err(e) = crate::settings::store_write(FILE, text.as_bytes()) {
                crate::say(&format!("the items' pictures were not kept: {e}"));
            }
        }
    });
}

fn icon_of(name: &str) -> Option<i64> {
    seen(|s| s.pictures.get(&name.to_lowercase()).copied())
}

/// All that is known of an item by its name: as the server sent it, else the guide's.
pub fn record(name: &str) -> Option<NetItem> {
    let low = bare(name);
    if let Some(item) = seen(|s| s.items.get(&low).cloned()) {
        return Some(NetItem { quantity: 1, cur_hp: item.max_hp, equip_slot: -1, quick_slot: -1, item, ..Default::default() });
    }
    let d = get();
    d.by_name.get(&low).map(|&i| d.items[i].net())
}

/// Its picture where it is known.
pub fn known_picture(name: &str) -> Option<i64> {
    record(name).map(|r| crate::inventory::item_icon(&r, net::session::EXPANSION_FLAGS)).or_else(|| icon_of(&bare(name)))
}

/// Its picture, known or not.
pub fn picture(name: &str) -> i64 {
    known_picture(name).unwrap_or_else(|| art(name, "", -1, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All of it reads: no line is passed over, no record without a name.
    #[test]
    fn the_whole_database_reads() {
        let d = get();
        assert!(d.items.len() > 8000 && d.spells.len() > 1600 && d.masteries.len() > 330 && d.guides.len() > 230, "{} {} {} {}", d.items.len(), d.spells.len(), d.masteries.len(), d.guides.len());
        let mut text = String::new();
        flate2::read::GzDecoder::new(PACKED).read_to_string(&mut text).unwrap();
        assert_eq!(text.lines().count(), d.items.len() + d.spells.len() + d.masteries.len() + d.guides.len());
        assert!(d.items.iter().all(|i| !i.name.is_empty() && (-1..=27).contains(&i.wear) && (0..=10).contains(&i.attack)));
    }

    /// A name finds its item whatever is said about it, and the item is the game's own
    /// kind of record: its slot, stats and masks.
    #[test]
    fn an_item_is_found_by_its_name() {
        assert_eq!(bare("3 Bone Chips"), "bone chips");
        assert_eq!(bare("Slashed Belt (your quest)"), "slashed belt");
        assert_eq!(bare("2x Rat Fur"), "rat fur");
        let it = record("DEATHFIST TUNIC").unwrap();
        assert_eq!((it.item.wear_slot, it.item.class_mask), (5, -1));
        let stat = |id: i64| it.item.stats.iter().find(|s| s.id == id).map(|s| s.value);
        assert_eq!((stat(0), stat(8), stat(14), stat(1)), (Some(15), Some(30), Some(101), None));
        assert!(record("No Such Thing At All").is_none());
        let d = get();
        assert!(d.items.iter().all(|i| i.net().item.icon != 0));
    }

    /// What the server has shown goes before the guide.
    #[test]
    fn what_has_been_seen_is_known_better() {
        assert_ne!(picture("Deathfist Tunic"), 77);
        note(&Item { name: "Deathfist Tunic".into(), icon: 77, icon2: 77, max_hp: 5, ..Default::default() });
        assert_eq!((picture("deathfist tunic"), record("Deathfist Tunic").unwrap().item.max_hp), (77, 5));
        assert_eq!(art("Rusty Dirk", "primary", 12, 5), art("Bone Knife", "primary", 12, 5));
        assert_ne!(art("Rusty Dirk", "primary", 12, 5), art("Rusty Mace", "primary", 12, 3));
    }
}

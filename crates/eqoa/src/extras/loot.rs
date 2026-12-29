//! What a server's loot categories hold (`tools/gen_loot.py`): the server says of one only
//! "uncommon: one of 41 items" and its chance a kill (`net::mobdetails`), and which 41,
//! and how likely each of them is, is here, taken from the database its owner publishes. A
//! creature's list is found as the server finds it (its `categoryPools`, `fitChoices`):
//! its own things of the category, else its region's and every region's, for its level.
//! How many there are of them is what tells whether the list is still the server's.

use std::collections::HashMap;
use std::io::Read as _;
use std::sync::OnceLock;

static PACKED: &[u8] = include_bytes!("loot.txt.gz");

/// What of a thing the creature's level leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fits {
    Any,
    /// gear no more than this over the creature
    Gear,
    /// a class's scroll no more than this under it
    Scroll,
}
const REACH: i32 = 10;
const SPELL_CAP: i32 = 60;

struct Thing {
    name: &'static str,
    level: i32,
    fits: Fits,
}

struct List {
    low: i32,
    high: i32,
    /// things and their weights
    of: Vec<(u32, u32)>,
}

/// How often a category gives something.
#[derive(Clone, Debug, PartialEq)]
enum Rate {
    Once(f64),
    /// the shares of none, one, two of it... at a kill, each drawn on its own
    Many(Vec<f64>),
}

impl Rate {
    /// The chance of anything.
    fn any(&self) -> f64 {
        match self {
            Rate::Once(p) => *p,
            Rate::Many(c) => 1.0 - c[0] / c.iter().sum::<f64>(),
        }
    }

    /// The chance of a thing that is `share` of its list.
    fn of(&self, share: f64) -> f64 {
        match self {
            Rate::Once(p) => p * share,
            Rate::Many(c) => 1.0 - c.iter().enumerate().map(|(n, c)| c * (1.0 - share).powi(n as i32)).sum::<f64>() / c.iter().sum::<f64>(),
        }
    }
}

#[derive(Default)]
struct Loot {
    date: &'static str,
    things: Vec<Thing>,
    rates: HashMap<&'static str, Vec<Rate>>,
    /// a creature's region
    region: HashMap<&'static str, &'static str>,
    /// a region's lists of a category
    pools: HashMap<(&'static str, &'static str), Vec<List>>,
    regions: Vec<&'static str>,
    lists: Vec<(&'static str, List)>,
    /// a creature's own, of `lists`
    own: HashMap<&'static str, Vec<u32>>,
}

fn get() -> &'static Loot {
    static LOOT: OnceLock<Loot> = OnceLock::new();
    LOOT.get_or_init(|| {
        let mut text = String::new();
        if let Err(e) = flate2::read::GzDecoder::new(PACKED).read_to_string(&mut text) {
            crate::say(&format!("the client's loot lists did not read: {e}"));
        }
        read(text.leak())
    })
}

fn read(text: &'static str) -> Loot {
    let n = |s: &str| s.parse::<i32>().unwrap_or(0);
    let of = |s: &str| s.split(',').filter_map(|t| t.split_once(':')).filter_map(|(i, w)| Some((i.parse().ok()?, w.parse().ok()?))).collect();
    let mut l = Loot::default();
    for line in text.lines() {
        let f: Vec<&'static str> = line.split('\t').collect();
        match f[..] {
            ["V", date] => l.date = date,
            ["I", name, level, fits] => l.things.push(Thing { name, level: n(level), fits: match fits { "g" => Fits::Gear, "s" => Fits::Scroll, _ => Fits::Any } }),
            ["R", cat, rate] => {
                let c: Vec<f64> = rate.split(',').filter_map(|v| v.parse().ok()).collect();
                if c.iter().sum::<f64>() > 0.0 {
                    l.rates.entry(cat).or_default().push(if c.len() == 1 { Rate::Once(c[0]) } else { Rate::Many(c) });
                }
            }
            ["C", region, names] => l.region.extend(names.split('\x1f').map(|k| (k, region))),
            ["P", cat, region, low, high, things] => {
                if !l.regions.contains(&region) {
                    l.regions.push(region);
                }
                l.pools.entry((cat, region)).or_default().push(List { low: n(low), high: n(high), of: of(things) });
            }
            ["O", cat, low, high, things, names] => {
                let at = l.lists.len() as u32;
                l.lists.push((cat, List { low: n(low), high: n(high), of: of(things) }));
                for k in names.split('\x1f') {
                    l.own.entry(k).or_default().push(at);
                }
            }
            _ => {}
        }
    }
    l
}

/// Every region's.
const ANY: &str = "*";
/// The one category whose things no level leaves out.
const ASCENDED: &str = "sky twins ascended";

impl Loot {
    /// The things of `lists` for a creature of `level`: whether any is for that level at
    /// all, and those its level leaves in.
    fn at<'a>(&self, cat: &str, level: i32, lists: impl Iterator<Item = &'a List>) -> (bool, Vec<(u32, u32)>) {
        let all: Vec<(u32, u32)> = lists.filter(|l| (l.low..=l.high).contains(&level)).flat_map(|l| l.of.iter().copied()).collect();
        let left = |i: u32| {
            let t = &self.things[i as usize];
            match t.fits {
                _ if cat == ASCENDED => true,
                Fits::Any => true,
                Fits::Gear => t.level <= level + REACH,
                Fits::Scroll => t.level >= level.min(SPELL_CAP) - REACH,
            }
        };
        (!all.is_empty(), all.into_iter().filter(|t| left(t.0)).collect())
    }

    fn region(&self, cat: &str, region: &str, level: i32) -> Vec<(u32, u32)> {
        let lists = [region, ANY].into_iter().filter_map(|r| self.pools.get(&(cat, r)));
        self.at(cat, level, lists.flatten()).1
    }
}

/// What a category may give a creature.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pool {
    /// things by their names, and each one's chance a kill
    pub things: Vec<(&'static str, f64)>,
    /// the chance of any of them
    pub chance: f64,
    /// as many as the server says there are: the list is its own
    pub exact: bool,
    /// no other kind of creature has the like of it
    pub own: bool,
    /// the region they are of, where they are one's
    pub region: &'static str,
    /// more than one may come at once
    pub several: bool,
}

/// The creature a name is of, as the server keys them.
fn key(name: &str) -> String {
    let n = name.trim().to_lowercase();
    n.strip_suffix('$').unwrap_or(&n).trim().to_string()
}

/// How a thing's chance is told on the wire: hundredths of a percent.
fn basis(p: f64) -> u16 {
    if p > 0.0 { (p * 1e4).round().clamp(1.0, 1e4) as u16 } else { 0 }
}

/// What `category` may give the creature `name` of `level`, the server saying it is one of
/// `of` with a chance of `told`. `here`: the land about the player, for a creature that is
/// not known. None: nothing is known of it.
pub fn pool(name: &str, level: i32, category: &str, of: Option<usize>, told: u16, here: &str) -> Option<Pool> {
    let l = get();
    let k = key(name);
    // the rate the server rounded, else what it told
    let said = f64::from(told) / 1e4;
    let off = |r: &Rate| (r.any() - said).abs();
    let rate = l.rates.get(category).into_iter().flatten().filter(|r| basis(r.any()) == told).min_by(|a, b| off(a).total_cmp(&off(b))).cloned().unwrap_or(Rate::Once(said));
    let own = l.own.get(k.as_str()).into_iter().flatten().map(|&i| &l.lists[i as usize]).filter(|(c, _)| *c == category).map(|(_, l)| l);
    let (had, mut things) = l.at(category, level, own);
    let mut region = "";
    let fits = |v: &[(u32, u32)]| of.is_none_or(|n| n == v.len());
    let mut sure = true;
    if !had {
        let low = here.to_lowercase();
        let home = l.region.get(k.as_str()).copied();
        sure = home.is_some();
        // (a region with none of its own of a category is every region's)
        let named = |r: &'static str| if l.pools.contains_key(&(category, r)) { r } else { "" };
        region = named(home.or_else(|| l.regions.iter().copied().find(|r| *r == low)).unwrap_or(""));
        things = l.region(category, region, level);
        if of.is_some() && !fits(&things) {
            // moved since, or one of its name elsewhere: the one region it can be
            let mut others: Vec<&'static str> = l.regions.iter().map(|r| if *r == ANY { "" } else { named(r) }).filter(|r| fits(&l.region(category, r, level))).collect();
            others.sort_unstable();
            others.dedup();
            if let [one] = others[..] {
                (region, sure) = (one, true);
                things = l.region(category, one, level);
            }
        } else {
            sure |= region.is_empty() || of.is_some();
        }
    }
    if things.is_empty() {
        return None;
    }
    let exact = sure && of.is_some() && fits(&things);
    let whole: f64 = things.iter().map(|t| f64::from(t.1)).sum();
    // (one thing in two lists is one)
    let mut by: Vec<(&'static str, f64)> = Vec::with_capacity(things.len());
    let mut at: HashMap<&'static str, usize> = HashMap::new();
    for (i, w) in things {
        let name = l.things[i as usize].name;
        match at.get(name) {
            Some(&k) => by[k].1 += f64::from(w),
            None => {
                at.insert(name, by.len());
                by.push((name, f64::from(w)));
            }
        }
    }
    let things = by.into_iter().map(|(n, w)| (n, rate.of(w / whole))).collect();
    Some(Pool { things, chance: rate.any(), exact, own: had, region, several: matches!(&rate, Rate::Many(c) if c.len() > 2) })
}

/// The day the lists are of.
pub fn date() -> &'static str {
    get().date
}

/// The level of a thing the lists have, where the guide has nothing of it.
pub fn level(name: &str) -> Option<i32> {
    static BY: OnceLock<HashMap<String, i32>> = OnceLock::new();
    BY.get_or_init(|| get().things.iter().map(|t| (t.name.to_lowercase(), t.level)).collect()).get(&name.to_lowercase()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chance(p: &Pool, name: &str) -> f64 {
        p.things.iter().find(|t| t.0 == name).unwrap_or_else(|| panic!("no {name} in {p:?}")).1
    }

    /// All of it reads.
    #[test]
    fn the_lists_read() {
        let l = get();
        assert!(l.things.len() > 4000 && l.region.len() > 4000 && l.own.len() > 3000 && l.pools.len() > 80 && l.date.len() == 10);
        let n = l.things.len() as u32;
        assert!(l.pools.values().flatten().chain(l.lists.iter().map(|l| &l.1)).all(|l| l.low <= l.high && !l.of.is_empty() && l.of.iter().all(|t| t.0 < n && t.1 > 0)));
    }

    /// A creature's own trash, several at a kill; the gear of its region at its level, all
    /// of it with its chance, adding up to the category's.
    #[test]
    fn a_creatures_lists_are_the_servers() {
        // (the server's own code gives these: eqoa-server's rollCategories, three million kills)
        let p = pool("fire ant", 8, "trash", Some(2), 7500, "").unwrap();
        assert!(p.exact && p.own && p.several && p.things.len() == 2);
        assert!((chance(&p, "smashed fire ant eye") - 0.5137).abs() < 0.001, "{p:?}");
        let p = pool("Fire Ant$", 8, "modifiers", None, 300, "").unwrap();
        assert!((chance(&p, "Moonstone") - 0.0022).abs() < 0.0001 && !p.own && !p.several);
        let p = pool("desert madman", 18, "uncommon", None, 333, "Arctic").unwrap();
        assert_eq!(p.region, "desert", "its own region, not where the player is");
        assert!((p.chance - 1.0 / 30.0).abs() < 1e-9, "the server's rate, not as rounded");
        assert!((p.things.iter().map(|t| t.1).sum::<f64>() - p.chance).abs() < 1e-9);
        // (two rates are told as one in ten thousand, a dungeon's being half that)
        assert!((pool("desert madman", 18, "global", None, 1, "").unwrap().chance - 1e-4).abs() < 1e-9);
        // as many as the server says, or it is not said to be its list
        let n = p.things.len();
        assert!(pool("desert madman", 18, "uncommon", Some(n), 333, "").unwrap().exact);
        assert!(!pool("desert madman", 18, "uncommon", Some(n + 700), 333, "").unwrap().exact);
        assert!(pool("desert madman", 18, "no such thing", Some(2), 333, "").is_none());
    }

    /// Every creature at its levels against what the server's own code answers of it
    /// (`EQOA_LOOT_REF`: lines of C, name, level, chance, text; S, name, level, category,
    /// thing, how often of all kills).
    #[test]
    #[ignore = "manual: requires the server's answers"]
    fn the_lists_against_the_server() {
        let text = std::fs::read_to_string(std::env::var("EQOA_LOOT_REF").expect("EQOA_LOOT_REF")).unwrap();
        let (mut n, mut odd, mut told) = (0, Vec::new(), HashMap::new());
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            match f[..] {
                ["C", name, level, c, said] => {
                    let (cat, rest) = said.split_once(": one of ").unwrap();
                    let of: usize = rest.split(' ').next().unwrap().parse().unwrap();
                    let (level, c): (i32, u16) = (level.parse().unwrap(), c.parse().unwrap());
                    told.insert((name, level, cat), (of, c));
                    n += 1;
                    let p = pool(name, level, cat, Some(of), c, "");
                    if !p.as_ref().is_some_and(|p| p.exact && basis(p.chance) == c) {
                        odd.push(format!("{line}: {:?}", p.map(|p| (p.things.len(), p.region, p.exact, p.chance))));
                    }
                }
                ["S", name, level, cat, thing, often] => {
                    let level = level.parse().unwrap();
                    let (of, c) = told[&(name, level, cat)];
                    let (is, often) = (chance(&pool(name, level, cat, Some(of), c, "").unwrap(), thing), often.parse::<f64>().unwrap());
                    n += 1;
                    // (within five standard errors of three million kills)
                    if (is - often).abs() > 5.0 * (is * (1.0 - is) / 3e6).sqrt() {
                        odd.push(format!("{line}: {is}"));
                    }
                }
                _ => {}
            }
        }
        println!("{n} answers, {} not alike", odd.len());
        assert!(n > 1000 && odd.is_empty(), "{:#?}", &odd[..odd.len().min(30)]);
    }
}

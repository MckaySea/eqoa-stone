//! Robe Length (our own, as made by default): every race's robe long, or short, in place of
//! the one its own body has.
//!
//! A robe is two textures (`vi::cust`'s `ROBE`) laid on the chest's and the legs' slots of
//! whatever body wears it, so how long it hangs is the body's own mesh. The ten races are two
//! skeletons (the same nodes in the same bind pose, the skirt's among them): the tall ones'
//! (human, both elves, barbarian, erudite) and the stout ones' (gnome, dwarf, troll,
//! halfling, ogre). So the legs of the one whose robe is longest, or shortest, go on the
//! others of its skeleton as they are, and their own clips swing them. Only what is drawn
//! changes, here alone.

use crate::slotless::{body, same_skeleton};
use esf::Library;
use std::cell::RefCell;
use std::rc::Rc;
use vi::csprite::CSprite;
use vi::cust::{Look, Tables};
use vi::fpu::Ee;

/// How long a robe is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Length {
    #[default]
    Made,
    Long,
    Short,
}

impl Length {
    const ALL: [Length; 3] = [Length::Made, Length::Long, Length::Short];

    pub fn key(self) -> &'static str {
        ["made", "long", "short"][self as usize]
    }

    pub fn from_key(k: &str) -> Option<Length> {
        Self::ALL.into_iter().find(|l| l.key() == k)
    }

    pub fn name(self) -> &'static str {
        ["As Made", "Long", "Short"][self as usize]
    }

    pub fn step(self, by: i32) -> Length {
        Self::ALL[(self as i32 + by).rem_euclid(3) as usize]
    }
}

/// The races of a skeleton (each female, male), and the bodies lending the long skirt and
/// the short one to each sex.
struct Kin {
    races: [[u32; 2]; 5],
    long: [u32; 2],
    short: [u32; 2],
}

const HUMAN: [u32; 2] = [0x0D53_7335, 0x70D8_98C6];
const ELF: [u32; 2] = [0xE189_19F7, 0xD8D5_6FF8];
const DARK_ELF: [u32; 2] = [0x8C9B_4B39, 0x7ED8_9DAA];
const BARBARIAN: [u32; 2] = [0xC44A_D516, 0x61CA_3EDF];
const ERUDITE: [u32; 2] = [0x4F1A_3CBE, 0x320C_0B47];
const GNOME: [u32; 2] = [0x4C40_84FC, 0xA99C_6B15];
const DWARF: [u32; 2] = [0x350B_FDBE, 0xAA5B_0447];
const TROLL: [u32; 2] = [0x4DE3_2701, 0x4C6F_A532];
const HALFLING: [u32; 2] = [0x8A27_A731, 0xA3DB_3FE2];
const OGRE: [u32; 2] = [0xACC0_0B4F, 0x8480_7490];

const KIN: [Kin; 2] = [
    Kin { races: [HUMAN, ELF, DARK_ELF, BARBARIAN, ERUDITE], long: HUMAN, short: ELF },
    Kin { races: [GNOME, DWARF, TROLL, HALFLING, OGRE], long: GNOME, short: TROLL },
];

/// The legs' text slot, a robe's skirt.
const LEGS: usize = 3;
/// And the boots'.
const BOOTS: usize = 4;

/// A body's legs: its batches there, with the vertices they name alone.
struct Skirt {
    cs: CSprite<Ee>,
    part: esf::Model,
    /// where its trousers meet its boots, for each distance
    cuffs: Vec<(Option<u8>, Vec<Cuff>)>,
}

thread_local! {
    /// One per art and lender, once its body is there.
    static SKIRTS: RefCell<std::collections::HashMap<(esf::Era, u32), Rc<Skirt>>> = RefCell::new(Default::default());
}

/// The body whose skirt body `id` in `look` is drawn in: none where it is its own.
pub fn lender(id: u32, look: Option<&Look>) -> Option<u32> {
    let length = crate::settings::client().robe_length;
    if length == Length::Made || look.is_none_or(|l| l.robe < 0) {
        return None;
    }
    let (kin, sex) = KIN.iter().find_map(|k| k.races.iter().find_map(|r| r.iter().position(|&b| b == id)).map(|sex| (k, sex)))?;
    let from = if length == Length::Long { kin.long[sex] } else { kin.short[sex] };
    (from != id).then_some(from)
}

/// The legs of body `from`.
fn skirt(lib: &Library, from: u32) -> Option<Rc<Skirt>> {
    let key = (lib.view(), from);
    if let Some(s) = SKIRTS.with(|s| s.borrow().get(&key).cloned()) {
        return Some(s);
    }
    let (m, cs) = body(lib, from)?;
    let entry = cs.text_slots[LEGS].0;
    let mut part = esf::Model::default();
    for b in m.batches.iter().filter(|b| b.material == entry) {
        let mut indices = Vec::with_capacity(b.indices.len());
        for &v in &b.indices {
            let v = v as usize;
            indices.push(part.pos.len() as u32);
            part.pos.push(m.pos[v]);
            part.uv.push(m.uv[v]);
            part.normal.push(m.normal[v]);
            part.color.push(m.color[v]);
            part.bones.push(m.bones[v]);
            part.weights.push(m.weights[v]);
        }
        part.batches.push(esf::Batch { indices, ..b.clone() });
    }
    let boots = cs.text_slots[BOOTS].0;
    let cuffs = m.batches.iter().filter(|b| b.material == boots).map(|b| (b.lod, cuff(&m, b))).collect();
    let made = Rc::new(Skirt { cs, part, cuffs });
    SKIRTS.with(|s| s.borrow_mut().insert(key, made.clone()));
    Some(made)
}

/// Puts the lender's legs in place of body `id`'s own (`model` built of it,
/// `cs` its sprite), before its look is laid on. The body keeps its own
/// layers, so its skin shows where a robe is torn. Nothing is changed where
/// it has no `lender`, the robe's skirt has no texture, the skeletons differ
/// (the 2002 disc's), or either lacks a level of detail the other has.
/// Whether it did.
pub fn put_on(lib: &Library, id: u32, model: &mut esf::Model, cs: &CSprite<Ee>, look: &Look, t: &Tables) -> bool {
    let Some(from) = lender(id, Some(look)) else { return false };
    let (entry, layer) = cs.text_slots[LEGS];
    // the robe alone: whether its skirt has a texture here
    let robe = Look { armor: [0; 6], trim_color: None, ..*look };
    let has = |id: u32| lib.surface(id as i32).is_some();
    if !vi::cust::apply_look_with(cs, &robe, false, has, t).iter().any(|c| (c.entry, c.layer) == (entry, layer) && c.texture.is_some()) {
        return false;
    }
    let Some(s) = skirt(lib, from) else { return false };
    let used = s.part.bones.iter().zip(&s.part.weights).flat_map(|(b, w)| (0..4).filter(|&k| w[k] > 0).map(|k| b[k] as usize));
    if !same_skeleton(&s.cs, cs, used) || s.cs.text_slots[LEGS].1 != layer {
        return false;
    }
    let own: Vec<usize> = (0..model.batches.len()).filter(|&i| model.batches[i].material == entry).collect();
    // each of the body's batches and the lender's for the same distance
    let pairs: Vec<(usize, &esf::Batch)> = own
        .iter()
        .filter_map(|&i| {
            let b = &model.batches[i];
            s.part.batches.iter().find(|h| h.lod == b.lod && h.layers.len() == b.layers.len()).map(|h| (i, h))
        })
        .collect();
    if pairs.is_empty() || pairs.len() != own.len() || pairs.len() != s.part.batches.len() {
        return false;
    }
    let first = model.pos.len() as u32;
    model.pos.extend_from_slice(&s.part.pos);
    model.uv.extend_from_slice(&s.part.uv);
    model.normal.extend_from_slice(&s.part.normal);
    model.color.extend_from_slice(&s.part.color);
    model.bones.extend_from_slice(&s.part.bones);
    model.weights.extend_from_slice(&s.part.weights);
    for (i, h) in pairs {
        fit_waist(model, i, h, first);
        let boots = cs.text_slots[BOOTS].0;
        let own: Vec<Cuff> = model.batches.iter().filter(|b| b.material == boots && b.lod == h.lod).flat_map(|b| cuff(model, b)).collect();
        let lent: Vec<&Cuff> = s.cuffs.iter().filter(|c| c.0 == h.lod).flat_map(|c| &c.1).collect();
        fit_hem(model, h, first, &own, &lent);
        let b = &mut model.batches[i];
        model.triangles = model.triangles + (h.indices.len() / 3) as u32 - (b.indices.len() / 3) as u32;
        b.indices = h.indices.iter().map(|v| v + first).collect();
        for (l, hl) in b.layers.iter_mut().zip(&h.layers) {
            l.uv_transform = hl.uv_transform;
        }
    }
    true
}

/// A skirt's waist: how high it comes, and its top's extent across and front to back.
struct Waist {
    top: f32,
    across: [[f32; 2]; 2],
}

fn waist(at: impl Iterator<Item = [f32; 3]> + Clone) -> Waist {
    let top = at.clone().fold(f32::MIN, |t, p| t.max(p[1]));
    let mut across = [[f32::MAX, f32::MIN]; 2];
    for p in at.filter(|p| p[1] > top - 0.03) {
        for (a, v) in across.iter_mut().zip([p[0], p[2]]) {
            *a = [a[0].min(v), a[1].max(v)];
        }
    }
    Waist { top, across }
}

/// How far down from its top a lent skirt gives to meet a waist higher than its own.
const GIVES: f32 = 0.22;

/// The lent legs `h` (laid in `model` from vertex `first`) drawn up to the waist of the
/// body's own, batch `i`, where theirs is lower (an elf's is, and the shirt over it ended
/// above the skirt), and in where it is wider: its top as high and as wide, less and less down to the hips.
fn fit_waist(model: &mut esf::Model, i: usize, h: &esf::Batch, first: u32) {
    let own = waist(model.batches[i].indices.iter().map(|&v| model.pos[v as usize]));
    let lent = waist(h.indices.iter().map(|&v| model.pos[(v + first) as usize]));
    let up = own.top - lent.top;
    let up = if up < 0.005 { 0.0 } else { up };
    let moved: std::collections::BTreeSet<u32> = h.indices.iter().map(|v| v + first).collect();
    for v in moved {
        let p = &mut model.pos[v as usize];
        let t = 1.0 - (lent.top - p[1]) / GIVES;
        if t <= 0.0 {
            continue;
        }
        p[1] += up * t;
        for (k, (o, l)) in [0, 2].into_iter().zip(own.across.iter().zip(&lent.across)) {
            let wide = (o[1] - o[0]) / (l[1] - l[0]).max(0.01);
            // one that goes under the shirt as it is need only be no wider than it
            if up == 0.0 && wide > 0.98 {
                continue;
            }
            let to = o[0] + (p[k] - l[0]) * wide;
            p[k] += (to - p[k]) * t;
        }
    }
}

/// A vertex of a boot's top edge: where, and what moves it.
#[derive(Clone, Copy)]
struct Cuff {
    left: bool,
    pos: [f32; 3],
    bones: [u8; 4],
    weights: [u8; 4],
}

fn cuff(m: &esf::Model, boots: &esf::Batch) -> Vec<Cuff> {
    // the two boots apart, by what hangs together: they stand too close (a woman's cross the
    // middle) to go by the side a vertex is on
    let key = |v: u32| m.pos[v as usize].map(|x| (x * 2000.0).round() as i32);
    let mut of: std::collections::HashMap<[i32; 3], usize> = Default::default();
    let mut up: Vec<usize> = Vec::new();
    fn root(up: &[usize], mut i: usize) -> usize {
        while up[i] != i {
            i = up[i];
        }
        i
    }
    for t in boots.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|v| {
            *of.entry(key(v)).or_insert_with(|| {
                up.push(up.len());
                up.len() - 1
            })
        });
        for o in [b, c] {
            let (x, y) = (root(&up, a), root(&up, o));
            up[x] = y;
        }
    }
    let mut middle: std::collections::HashMap<usize, (f32, f32)> = Default::default();
    for (k, &i) in &of {
        let e = middle.entry(root(&up, i)).or_default();
        *e = (e.0 + k[0] as f32, e.1 + 1.0);
    }
    let left = |v: u32| middle[&root(&up, of[&key(v)])].0 < 0.0;
    let top = boots.indices.iter().map(|&v| m.pos[v as usize][1]).fold(f32::MIN, f32::max);
    let on: std::collections::BTreeSet<u32> = boots.indices.iter().copied().filter(|&v| m.pos[v as usize][1] > top - 0.05).collect();
    on.into_iter().map(|v| { let i = v as usize; Cuff { left: left(v), pos: m.pos[i], bones: m.bones[i], weights: m.weights[i] } }).collect()
}

/// How far the hem goes down inside the boot, and in: the two edges have their corners apart.
const TUCK: (f32, f32) = (0.03, 0.05);

/// The lent legs' trousers, whose hem lies on the lender's boots' top edge, put on the edge
/// of the body's `own` boots, and moved as it is (a dark elf's or a barbarian's are lower than an
/// elf's: the ground showed between).
fn fit_hem(model: &mut esf::Model, h: &esf::Batch, first: u32, own: &[Cuff], lent: &[&Cuff]) {
    let away = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    // each foot's edge by the box round it
    let edge = |of: &mut dyn Iterator<Item = [f32; 3]>| {
        of.fold([[f32::MAX, f32::MIN]; 2], |b, p| [[b[0][0].min(p[0]), b[0][1].max(p[0])], [b[1][0].min(p[2]), b[1][1].max(p[2])]])
    };
    // found before any is moved: one put on its own edge may lie on the other foot's
    let hem: Vec<(usize, bool)> = h.indices.iter().map(|v| (v + first) as usize).collect::<std::collections::BTreeSet<_>>().into_iter()
        .filter_map(|v| {
            let c = lent.iter().min_by(|a, b| away(a.pos, model.pos[v]).total_cmp(&away(b.pos, model.pos[v])))?;
            (away(c.pos, model.pos[v]) < 0.003 * 0.003).then_some((v, c.left))
        })
        .collect();
    for left in [false, true] {
        let own: Vec<&Cuff> = own.iter().filter(|c| c.left == left).collect();
        if own.is_empty() || !lent.iter().any(|c| c.left == left) {
            continue;
        }
        let (to, from) = (edge(&mut own.iter().map(|c| c.pos)), edge(&mut lent.iter().filter(|c| c.left == left).map(|c| c.pos)));
        let mid = to.map(|e| (e[0] + e[1]) / 2.0);
        for &(v, _) in hem.iter().filter(|x| x.1 == left) {
            let p = model.pos[v];
            let put = |k: usize, v: f32| to[k][0] + (v - from[k][0]) * (to[k][1] - to[k][0]) / (from[k][1] - from[k][0]).max(0.01);
            let at = [put(0, p[0]), put(1, p[2])];
            let near = |c: &Cuff| (c.pos[0] - at[0]).powi(2) + (c.pos[2] - at[1]).powi(2);
            let c = own.iter().min_by(|a, b| near(a).total_cmp(&near(b))).expect("an edge");
            let [x, y, z] = c.pos;
            model.pos[v] = [x + (mid[0] - x) * TUCK.1, y - TUCK.0, z + (mid[1] - z) * TUCK.1];
            (model.bones[v], model.weights[v]) = (c.bones, c.weights);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{ClientOptions, client, set_client, testing};

    #[test]
    fn the_bodies_are_the_races() {
        let names = [["Human", "Elf", "DarkElf", "Barbarian", "Erudite"], ["Gnome", "Dwarf", "Troll", "Halfling", "Ogre"]];
        for (kin, names) in KIN.iter().zip(names) {
            assert_eq!(kin.races, names.map(|n| ["Female", "Male"].map(|s| vi::hash::hash_resource_id(&format!("{n}{s}")))));
        }
    }

    /// Only one in a robe, and none its own.
    #[test]
    fn a_robe_is_lent_by_its_kin() {
        testing::reset(false);
        let (robe, bare) = (Look { robe: 0, ..Default::default() }, Look { robe: -1, ..Default::default() });
        let of = |id: u32| lender(id, Some(&robe));
        assert!(KIN.iter().flat_map(|k| k.races).flatten().all(|id| of(id).is_none()), "as made by default");
        set_client(ClientOptions { robe_length: Length::Long, ..client() });
        assert_eq!((of(DARK_ELF[1]), of(BARBARIAN[0]), of(HUMAN[1])), (Some(HUMAN[1]), Some(HUMAN[0]), None));
        assert!(lender(ELF[0], Some(&bare)).is_none() && lender(ELF[0], None).is_none());
        set_client(ClientOptions { robe_length: Length::Short, ..client() });
        assert_eq!((of(HUMAN[1]), of(ELF[1]), of(OGRE[0])), (Some(ELF[1]), None, Some(TROLL[0])));
        assert!(lender(0x1234, Some(&robe)).is_none(), "a creature's own");
        testing::reset(false);
    }
    /// Every race's body in every robe, long and short: the skirt alone is another's, whole.
    #[test]
    #[ignore = "by hand: requires local disc"]
    fn every_race_long_and_short_by_hand() {
        let mut d = iso::Iso::open(std::path::Path::new(&std::env::var("EQOA_ISO").expect("EQOA_ISO"))).unwrap();
        let mut lib = Library::new();
        for f in ["CHARCUST.CSF", "CHARFACE.CSF", "CHAR.ESF"] {
            lib.add(f, esf::Container::open(d.read(f).unwrap()).unwrap());
        }
        let t = Tables::retail();
        for length in [Length::Long, Length::Short] {
            testing::reset(false);
            set_client(ClientOptions { robe_length: length, ..client() });
            for id in KIN.iter().flat_map(|k| k.races).flatten() {
                for robe in 0..4 {
                    let look = Look { robe, ..Default::default() };
                    let (mut m, cs) = body(&lib, id).expect("a body");
                    let (own, legs) = (m.batches.clone(), cs.text_slots[LEGS].0);
                    let did = put_on(&lib, id, &mut m, &cs, &look, &t);
                    assert_eq!(did, lender(id, Some(&look)).is_some(), "{id:08X} robe {robe} {length:?}");
                    for (a, b) in own.iter().zip(&m.batches) {
                        assert_eq!(a.indices != b.indices, did && a.material == legs, "{id:08X} robe {robe} {length:?}");
                        assert!(b.indices.iter().all(|&v| (v as usize) < m.pos.len()));
                        if did && a.material == legs {
                            let top = |b: &esf::Batch| waist(b.indices.iter().map(|&v| m.pos[v as usize])).top;
                            let boots = m.batches.iter().find(|x| x.material == cs.text_slots[BOOTS].0 && x.lod == b.lod).expect("boots");
                            let own = cuff(&m, boots);
                            let hem: Vec<&Cuff> = own.iter().filter(|c| b.indices.iter().any(|&v| { let p = m.pos[v as usize]; (p[1] - c.pos[1] + TUCK.0).abs() < 1e-4 && (p[0] - c.pos[0]).hypot(p[2] - c.pos[2]) < 0.02 })).collect();
                            assert!([false, true].iter().all(|&l| hem.iter().filter(|c| c.left == l).count() >= 3), "{id:08X} {length:?} {:?}: trousers in both boots", b.lod);
                            // and none has gone over to the other foot
                            let s = skirt(&lib, lender(id, Some(&look)).unwrap()).unwrap();
                            let (at, was) = (|i: usize| m.pos[b.indices[i] as usize], s.part.batches.iter().find(|x| x.lod == b.lod).unwrap());
                            for (i, &v) in was.indices.iter().enumerate() {
                                let far = (0..3).map(|k| (at(i)[k] - s.part.pos[v as usize][k]).powi(2)).sum::<f32>().sqrt();
                                assert!(far < 0.14, "{id:08X} {length:?} {:?}: moved {far}", b.lod);
                            }
                            assert!(top(b) > top(a) - 0.006, "{id:08X} {length:?}: a gap under the belt, {} and {}", top(b), top(a));
                        }
                    }
                }
            }
        }
        testing::reset(false);
    }
}

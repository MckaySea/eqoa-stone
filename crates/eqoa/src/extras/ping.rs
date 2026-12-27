//! The ping of someone's tell (`chatlook`'s Tell Alert): two small bells, the second a
//! fifth over the first. Made here, not off the disc: none of the game's own sounds is
//! free for it, and one heard elsewhere would say something else. It is made into the
//! console's sample format and played by the same device as the game's sounds, so Fx
//! Volume and Master Volume set it.

use snd::device::SoundDevice;

/// What `Cue::Named` calls it.
pub const NAME: &str = "stone_tell_ping";

const RATE: i32 = 32_000;
/// Each bell: when it is struck (seconds), its note, how loud.
const BELLS: [(f32, f32, f32); 2] = [(0.0, 1318.51, 0.80), (0.085, 1975.53, 1.0)];
/// What a bell rings with: times its note, how loud, how soon gone (seconds).
const RINGS: [(f32, f32, f32); 4] = [(1.0, 1.0, 0.17), (2.0, 0.22, 0.09), (3.01, 0.10, 0.045), (4.17, 0.05, 0.02)];
const LONG: f32 = 0.80;
/// How loud it plays (`Cue::Named`): as the game's own click is.
pub const VOLUME: f32 = 0.8;
/// The loudest it gets, of full.
const PEAK: f32 = 0.62;

/// The ping's samples.
pub fn samples() -> Vec<i16> {
    let n = (LONG * RATE as f32) as usize / 28 * 28;
    let one = |k: usize| {
        let t = k as f32 / RATE as f32;
        let ring: f32 = BELLS
            .iter()
            .filter(|b| t >= b.0)
            .map(|&(at, note, loud)| {
                let t = t - at;
                // struck in 2 ms, so it does not click
                let struck = (t / 0.002).min(1.0);
                loud * struck * RINGS.iter().map(|&(over, part, gone)| part * (-t / gone).exp() * (std::f32::consts::TAU * note * over * t).sin()).sum::<f32>()
            })
            .sum();
        // and out to nothing at its end
        ring * ((LONG - t) / 0.08).clamp(0.0, 1.0)
    };
    let raw: Vec<f32> = (0..n).map(one).collect();
    let top = raw.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    raw.iter().map(|v| (v / top * PEAK * 32767.0) as i16).collect()
}

/// The predictors of a block, as the sound chip has them (`snd::spu2`).
const COEF: [[i32; 2]; 5] = [[0, 0], [60, 0], [115, -52], [98, -55], [122, -60]];

/// `pcm` as the sound chip's own blocks, 28 samples to 16 bytes, after the empty one a
/// wave begins with: of every predictor and step the one that comes out nearest.
pub fn encode(pcm: &[i16]) -> Vec<u8> {
    let mut out = vec![0u8; 16];
    let mut hist = [0i32; 2];
    for block in pcm.chunks(28) {
        let mut best: Option<(i64, [u8; 16], [i32; 2])> = None;
        for (filter, coef) in COEF.iter().enumerate() {
            for shift in 0..=12u32 {
                let (mut h, mut off, mut b) = (hist, 0i64, [0u8; 16]);
                b[0] = shift as u8 | (filter as u8) << 4;
                for k in 0..28 {
                    let want = i32::from(block.get(k).copied().unwrap_or(0));
                    let guess = (coef[0] * h[0] + coef[1] * h[1] + 32) >> 6;
                    let step = 1i32 << (12 - shift);
                    let q = (want - guess + (step >> 1)).div_euclid(step).clamp(-8, 7);
                    let got = (q * step + guess).clamp(-32768, 32767);
                    off += i64::from(want - got).pow(2);
                    h = [got, h[0]];
                    b[2 + k / 2] |= ((q & 0xf) as u8) << (4 * (k % 2));
                }
                if best.as_ref().is_none_or(|w| off < w.0) {
                    best = Some((off, b, h));
                }
            }
        }
        if let Some((_, b, h)) = best {
            out.extend_from_slice(&b);
            hist = h;
        }
    }
    out
}

/// The ping put among the sounds that are always there (`Sound::load_resident`): its
/// place in the device, by its name's number.
pub fn load<M: vi::Model>(dev: &mut SoundDevice<M>, dict: &mut std::collections::HashMap<u32, i32>) {
    let wave = encode(&samples());
    let i = dev.create_wave(1, wave.len() as i32 / 16, RATE, 1.0, 0.0, 0, &wave);
    if i >= 0 {
        dict.insert(vi::hash::hash_resource_id(NAME), i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It starts and ends at nothing, is never cut off at the top, and is short.
    #[test]
    fn the_ping_is_clean() {
        let s = samples();
        assert_eq!(s.len() % 28, 0);
        assert!(s.len() < RATE as usize);
        assert!(s[0].abs() < 200 && s[s.len() - 1].abs() < 40, "no click: {} {}", s[0], s[s.len() - 1]);
        let top = s.iter().map(|v| i32::from(*v).abs()).max().unwrap();
        assert!((18_000..22_000).contains(&top), "{top}");
        let loud = |r: std::ops::Range<usize>| s[r].iter().map(|v| f64::from(*v).powi(2)).sum::<f64>();
        assert!(loud(0..12_000) > 20.0 * loud(12_000..s.len()), "it rings away");
    }

    /// What the chip makes of the blocks is what went in.
    #[test]
    fn the_blocks_give_the_ping_back() {
        let s = samples();
        let b = encode(&s);
        assert_eq!(b.len(), 16 + s.len() / 28 * 16);
        assert_eq!(b[..16], [0; 16]);
        let (mut h, mut got) = ([0i32; 2], Vec::new());
        for block in b[16..].chunks(16) {
            let (shift, coef) = (block[0] & 0xf, COEF[(block[0] >> 4) as usize]);
            for k in 0..28 {
                let nibble = (block[2 + k / 2] >> (4 * (k % 2))) & 0xf;
                let v = i32::from(((u16::from(nibble) << 12) as i16) >> shift) + ((coef[0] * h[0] + coef[1] * h[1] + 32) >> 6);
                h = [v.clamp(-32768, 32767), h[0]];
                got.push(h[0]);
            }
        }
        let (mut off, mut all) = (0f64, 0f64);
        for (a, b) in s.iter().zip(&got) {
            off += (f64::from(*a) - f64::from(*b)).powi(2);
            all += f64::from(*a).powi(2);
        }
        let db = 10.0 * (all / off.max(1.0)).log10();
        assert!(db > 30.0, "{db} dB over what was lost");
    }

    /// The game's sound plays it, about as loud as its own menu sounds, and Fx Volume at
    /// nothing leaves nothing of it.
    #[test]
    #[ignore = "manual: requires local disc"]
    fn the_ping_is_heard_by_hand() {
        let disc = std::path::PathBuf::from(std::env::var("EQOA_ISO").expect("EQOA_ISO"));
        let out = std::env::var("EQOA_OFFLINE_HUD_OUT").ok();
        crate::modules::load_now(crate::modules::Module::Support, &disc).expect("SUPPORT");
        let heard = |cue: crate::sound::Cue, fx: f32, name: &str| {
            let mut s = crate::sound::Sound::offline(&disc).unwrap();
            let o = crate::options::GameOptions { fx_volume: vi::fpu::F::new(fx), ..Default::default() };
            s.set_option_volumes(&o);
            s.take_support();
            for _ in 0..30 {
                s.frame_alone();
                s.audio().render(1600);
            }
            s.cue(&cue);
            let mut pcm = Vec::new();
            for _ in 0..40 {
                s.frame_alone();
                pcm.extend(s.audio().render(1600));
            }
            if let Some(o) = &out {
                let mut w = Vec::new();
                let bytes = pcm.len() as u32 * 2;
                w.extend_from_slice(b"RIFF");
                w.extend_from_slice(&(36 + bytes).to_le_bytes());
                w.extend_from_slice(b"WAVEfmt ");
                for v in [16u32, 1 | 2 << 16, 48_000, 192_000, 4 | 16 << 16] {
                    w.extend_from_slice(&v.to_le_bytes());
                }
                w.extend_from_slice(b"data");
                w.extend_from_slice(&bytes.to_le_bytes());
                pcm.iter().for_each(|v| w.extend_from_slice(&v.to_le_bytes()));
                std::fs::write(std::path::Path::new(o).join(format!("{name}.wav")), w).unwrap();
            }
            let top = pcm.iter().map(|v| i32::from(*v).abs()).max().unwrap_or(0);
            println!("{name}: top {top}");
            top
        };
        let ping = || crate::sound::Cue::Named(NAME, VOLUME);
        let loud = heard(ping(), 1.0, "ping");
        assert!(loud > 1000, "heard: {loud}");
        for id in [9, 11, 12] {
            heard(crate::sound::Cue::Ui(id), 1.0, &format!("ui{id}"));
        }
        assert!(heard(ping(), 0.0, "ping-off") < loud / 50, "Fx Volume at 0");
    }
}

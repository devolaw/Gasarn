//! The music of the fight, in D minor: 16 bars that repeat. It comes as layers of the same length, so that
//! the game can bring in the drums when the machines come, and the lead for the last wave.
use crate::wave::*;
use std::f32::consts::TAU;

const BEAT: f32 = 60.0 / 138.0;
const BAR: f32 = BEAT * 4.0;
pub const LONG: f32 = BAR * 16.0;

/// The height of a note. 0 is the A of 440.
fn note(n: i32) -> f32 {
    440.0 * 2f32.powf(n as f32 / 12.0)
}

// One chord for two bars, as steps from A: its bass, and three notes above.
const CHORDS: [(i32, [i32; 3]); 8] = [
    (-31, [-7, -4, 0]),   // D minor
    (-35, [-11, -7, -4]), // B flat
    (-28, [-4, 0, 3]),    // F
    (-33, [-9, -5, -2]),  // C
    (-31, [-7, -4, 0]),   // D minor
    (-35, [-11, -7, -4]), // B flat
    (-26, [-2, 1, 5]),    // G minor
    (-36, [-12, -8, -5]), // A
];

// The tune: in which quarter of a beat it starts, how long it is, and the note.
const TUNE: [(i32, i32, i32); 42] = [
    (0, 6, 5),
    (6, 2, 7),
    (8, 6, 8),
    (14, 2, 7),
    (16, 8, 5),
    (24, 4, 3),
    (28, 4, 0),
    (32, 6, 1),
    (38, 2, 3),
    (40, 6, 5),
    (46, 2, 3),
    (48, 10, 1),
    (60, 4, 0),
    (64, 6, 3),
    (70, 2, 5),
    (72, 6, 8),
    (78, 2, 10),
    (80, 8, 12),
    (88, 4, 10),
    (92, 4, 8),
    (96, 6, 7),
    (102, 2, 8),
    (104, 6, 10),
    (110, 2, 8),
    (112, 12, 7),
    (124, 4, 3),
    (128, 6, 5),
    (134, 2, 7),
    (136, 6, 8),
    (142, 2, 10),
    (144, 8, 12),
    (152, 8, 15),
    (160, 6, 13),
    (166, 2, 12),
    (168, 6, 10),
    (174, 2, 8),
    (176, 14, 5),
    (192, 8, 10),
    (200, 8, 12),
    (208, 12, 13),
    (224, 14, 12),
    (240, 14, 7),
];

struct Kit {
    kick: Vec<f32>,
    snare: Vec<f32>,
    hat: Vec<f32>,
    open: Vec<f32>,
    drum: Vec<f32>,
    crash: Vec<f32>,
}

fn kit() -> Kit {
    let mut low = Tone::default();
    let mut click = Noise::new(1);
    let kick = shape(0.34, |t| {
        low.sine(46.0 + 150.0 * fade(t, 0.055)) * fade(t, 0.33)
            + click.next() * 0.25 * fade(t, 0.008)
    });
    let (mut noise, mut filter, mut body) = (Noise::new(2), Filter::default(), Tone::default());
    let snare = shape(0.28, |t| {
        filter.run(noise.next(), 2100.0, 0.7)[2] * 0.55 * fade(t, 0.20)
            + body.sine(185.0 + 90.0 * fade(t, 0.03)) * 0.6 * fade(t, 0.11)
    });
    let cymbal = |seed: u32, long: f32| {
        let (mut noise, mut filter) = (Noise::new(seed), Filter::default());
        shape(long * 1.1, |t| {
            let ring: f32 = [3170.0, 4270.0, 5410.0, 6790.0]
                .iter()
                .map(|h| (TAU * h * t).sin().signum())
                .sum();
            filter.run(noise.next() * 0.7 + ring * 0.10, 7600.0, 0.8)[2] * fade(t, long)
        })
    };
    let (mut skin, mut slap) = (Tone::default(), Noise::new(5));
    let mut soft = Filter::default();
    let drum = shape(0.8, |t| {
        skin.sine(64.0 + 50.0 * fade(t, 0.07)) * fade(t, 0.65)
            + soft.run(slap.next(), 700.0, 0.7)[0] * 0.5 * fade(t, 0.07)
    });
    Kit {
        kick,
        snare,
        hat: cymbal(3, 0.045),
        open: cymbal(4, 0.22),
        drum,
        crash: cymbal(6, 1.7),
    }
}

/// Many slightly different saws together, as a group of strings. `bright` is how open the sound is.
fn strings(height: f32, seconds: f32, seed: u32, bright: f32, soft: f32) -> Vec<f32> {
    let mut noise = Noise::new(seed);
    let mut voices: Vec<(Tone, f32)> = (0..5)
        .map(|i| {
            (
                Tone::at(noise.next().abs()),
                1.0 + (i as f32 - 2.0) * 0.0032,
            )
        })
        .collect();
    let mut filter = Filter::default();
    shape(seconds, |t| {
        let sway = 1.0 + 0.0016 * (TAU * 5.3 * t).sin();
        let x: f32 = voices
            .iter_mut()
            .map(|(v, off)| v.saw(height * *off * sway))
            .sum();
        filter.run(x * 0.25, bright, 0.7)[0] * rise(t, soft) * rise(seconds - t, soft * 1.3)
    })
}

fn pluck(height: f32, seed: u32, open: f32) -> Vec<f32> {
    let mut a = Tone::at(Noise::new(seed).next().abs());
    let mut b = Tone::default();
    let mut filter = Filter::default();
    shape(0.28, |t| {
        let x = a.saw(height) * 0.6 + b.saw(height * 1.006) * 0.4;
        filter.run(x, 350.0 + open * fade(t, 0.14), 1.5)[0] * fade(t, 0.26) * rise(t, 0.002)
    })
}

/// How loud a thing is beside the kick: it makes place for each beat.
fn pump(s: &mut Sound, deep: f32) {
    for i in 0..s.left.len() {
        let t = (i as f32 / RATE) % BEAT;
        let k = 1.0 - deep * (1.0 - (t / (BEAT * 0.62)).min(1.0)).powi(2);
        s.left[i] *= k;
        s.right[i] *= k;
    }
}

/// Two rounds are made, and the second one is kept, so that the echo has no seam.
fn twice(part: &dyn Fn(&mut Sound, f32)) -> Sound {
    let mut s = Sound::new(LONG * 2.0);
    part(&mut s, 0.0);
    part(&mut s, LONG);
    s
}

/// The calm layer: strings, a deep tone, and a bell far away.
pub fn calm() -> Sound {
    let s = twice(&|s, start| {
        for (i, (bass, chord)) in CHORDS.iter().enumerate() {
            let at = start + i as f32 * BAR * 2.0;
            for (k, n) in chord.iter().enumerate() {
                let seed = (i * 7 + k) as u32 + 500;
                let part = strings(note(*n), BAR * 2.0 + 0.25, seed, 1300.0, 0.28);
                s.add(at, (k as f32 - 1.0) * 0.5, 0.20, &part);
            }
            let low = strings(
                note(*bass + 12),
                BAR * 2.0 + 0.2,
                i as u32 + 600,
                420.0,
                0.15,
            );
            s.add(at, 0.0, 0.42, &low);
            for (k, step) in [0.0, 1.5, 3.0, 4.0, 5.5].iter().enumerate() {
                let h = note(chord[[0, 1, 2, 1, 2][k]] + 12);
                let bell = shape(1.4, |t| {
                    ((TAU * h * t).sin() * fade(t, 1.2)
                        + (TAU * h * 2.76 * t).sin() * 0.25 * fade(t, 0.4))
                        * rise(t, 0.002)
                });
                s.add(at + step * BEAT, 0.5 - k as f32 * 0.25, 0.065, &bell);
            }
        }
    });
    let wet = room(&s, 1.7, 2.8, 0.4);
    let mut s = s;
    s.mix(&wet, 0.45);
    s.second_half()
}

/// The fight: drums, a running bass, and quick broken chords.
pub fn drive() -> Sound {
    let kit = kit();
    let drums = twice(&|s, start| {
        for bar in 0..16 {
            let at = start + bar as f32 * BAR;
            let last = bar % 4 == 3;
            for beat in 0..4 {
                s.add(at + beat as f32 * BEAT, 0.0, 0.62, &kit.kick);
            }
            s.add(at + 3.5 * BEAT, 0.0, 0.40, &kit.kick);
            s.add(at + BEAT, 0.04, 0.44, &kit.snare);
            s.add(at + 3.0 * BEAT, 0.04, 0.46, &kit.snare);
            for k in 0..16 {
                let loud = [0.13, 0.05, 0.09, 0.05][k % 4];
                s.add(at + k as f32 * BEAT / 4.0, 0.3, loud, &kit.hat);
            }
            for k in 0..4 {
                s.add(at + (k as f32 + 0.5) * BEAT, -0.25, 0.07, &kit.open);
            }
            for (k, step) in [0.0, 0.75, 1.5, 2.5].iter().enumerate() {
                s.add(at + step * BEAT, [-0.3, 0.3][k % 2], 0.34, &kit.drum);
            }
            if last {
                for k in 0..6 {
                    let t = at + (2.5 + k as f32 * 0.25) * BEAT;
                    s.add(
                        t,
                        -0.4 + k as f32 * 0.15,
                        0.22 + k as f32 * 0.04,
                        &kit.snare,
                    );
                }
            }
            if bar % 8 == 0 {
                s.add(at, -0.1, 0.20, &kit.crash);
            }
        }
    });
    let mut tones = twice(&|s, start| {
        for (i, (bass, chord)) in CHORDS.iter().enumerate() {
            for k in 0..16 {
                let at = start + i as f32 * BAR * 2.0 + k as f32 * BEAT / 2.0;
                let n = bass + if k % 8 == 3 || k % 8 == 6 { 12 } else { 0 };
                let (mut saw, mut sub) = (Tone::default(), Tone::default());
                let mut filter = Filter::default();
                let long = BEAT * 0.46;
                let part = shape(long, |t| {
                    let x = saw.saw(note(n)) * 0.6 + sub.sine(note(n)) * 0.7;
                    filter.run(x, 260.0 + 1500.0 * fade(t, 0.12), 1.2)[0]
                        * rise(t, 0.003)
                        * rise(long - t, 0.02)
                });
                s.add(at, 0.0, 0.50, &part);
            }
            for k in 0..32 {
                let at = start + i as f32 * BAR * 2.0 + k as f32 * BEAT / 4.0;
                let n = chord[[0, 1, 2, 1, 2, 0, 1, 2][k % 8]] + if k % 8 > 3 { 12 } else { 0 };
                let open = 900.0 + 2600.0 * (k as f32 / 32.0);
                let side = if k % 2 == 0 { -0.45 } else { 0.45 };
                s.add(at, side, 0.17, &pluck(note(n), k as u32, open));
            }
            for k in [0.0, 1.5, 3.0, 4.0, 5.5, 7.0] {
                for (v, n) in chord.iter().enumerate() {
                    let hit = strings(note(*n), 0.24, 700 + v as u32, 2600.0, 0.008);
                    let at = start + i as f32 * BAR * 2.0 + k * BEAT;
                    s.add(at, (v as f32 - 1.0) * 0.6, 0.13, &hit);
                }
            }
        }
    });
    pump(&mut tones, 0.55);
    let mut all = drums;
    all.mix(&tones, 1.0);
    let wet = room(&all, 1.0, 0.9, 0.5);
    all.mix(&wet, 0.10);
    all.second_half()
}

/// The tune over it, for the last wave.
pub fn lead() -> Sound {
    let s = twice(&|s, start| {
        for (i, (from, long, n)) in TUNE.iter().enumerate() {
            let seconds = *long as f32 * BEAT / 4.0 * 1.04;
            let at = start + *from as f32 * BEAT / 4.0;
            let voice = strings(note(*n), seconds, 800 + i as u32, 3600.0, 0.022);
            s.add(at, -0.12, 0.34, &voice);
            let octave = strings(note(*n - 12), seconds, 900 + i as u32, 1800.0, 0.03);
            s.add(at, 0.15, 0.26, &octave);
        }
    });
    let wet = room(&s, 1.5, 1.9, 0.45);
    let mut s = s;
    s.mix(&wet, 0.38);
    s.second_half()
}

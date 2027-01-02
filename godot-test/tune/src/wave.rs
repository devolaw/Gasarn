//! Small tools to build sounds from numbers: tones, noise, filters, echoes, and files.
use std::f32::consts::TAU;
use std::io::Write;
use std::path::Path;

pub const RATE: f32 = 44_100.0;

/// Sound for the left and the right ear.
#[derive(Clone)]
pub struct Sound {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Sound {
    pub fn new(seconds: f32) -> Sound {
        let n = (seconds * RATE) as usize;
        Sound {
            left: vec![0.0; n],
            right: vec![0.0; n],
        }
    }

    /// Adds a sound at a time. `side` goes from -1, left, to 1, right.
    pub fn add(&mut self, at: f32, side: f32, much: f32, part: &[f32]) {
        let start = (at.max(0.0) * RATE) as usize;
        let (l, r) = ((1.0 - side).min(1.0) * much, (1.0 + side).min(1.0) * much);
        for (i, x) in part.iter().enumerate() {
            if let Some(a) = self.left.get_mut(start + i) {
                *a += x * l;
                self.right[start + i] += x * r;
            }
        }
    }

    pub fn mix(&mut self, other: &Sound, much: f32) {
        for (a, b) in self.left.iter_mut().zip(&other.left) {
            *a += b * much;
        }
        for (a, b) in self.right.iter_mut().zip(&other.right) {
            *a += b * much;
        }
    }

    /// Takes away what small speakers can't play, and opens the top. Without it a fight is only rumble.
    pub fn clear(mut self, open: f32) -> Sound {
        for ear in [&mut self.left, &mut self.right] {
            let (mut low, mut high) = (Filter::default(), Filter::default());
            for x in ear.iter_mut() {
                let y = low.run(*x, 48.0, 0.75)[2];
                *x = y + high.run(y, 2200.0, 0.6)[2] * open;
            }
        }
        self
    }

    /// The loudest place becomes `top`. Soft clipping before it makes a sound fuller.
    pub fn finish(mut self, drive: f32, top: f32) -> Sound {
        let peak = |s: &Sound| {
            s.left
                .iter()
                .chain(&s.right)
                .fold(1e-6f32, |m, x| m.max(x.abs()))
        };
        let high = peak(&self);
        for x in self.left.iter_mut().chain(&mut self.right) {
            *x = (*x / high * drive).tanh();
        }
        let high = peak(&self);
        for x in self.left.iter_mut().chain(&mut self.right) {
            *x *= top / high;
        }
        self
    }

    /// The second of two rounds, so that echoes of the end are already in the beginning.
    pub fn second_half(self) -> Sound {
        let n = self.left.len() / 2;
        Sound {
            left: self.left[n..].to_vec(),
            right: self.right[n..].to_vec(),
        }
    }

    pub fn save(&self, path: &Path, both_ears: bool) -> std::io::Result<()> {
        let ears: u32 = if both_ears { 2 } else { 1 };
        let size = self.left.len() as u32 * ears * 2;
        let mut out = Vec::with_capacity(size as usize + 44);
        out.extend(b"RIFF");
        out.extend((36 + size).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend((ears as u16).to_le_bytes());
        out.extend((RATE as u32).to_le_bytes());
        out.extend((RATE as u32 * ears * 2).to_le_bytes());
        out.extend((ears as u16 * 2).to_le_bytes());
        out.extend(16u16.to_le_bytes());
        out.extend(b"data");
        out.extend(size.to_le_bytes());
        let number = |x: f32| ((x.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes();
        for (l, r) in self.left.iter().zip(&self.right) {
            if both_ears {
                out.extend(number(*l));
                out.extend(number(*r));
            } else {
                out.extend(number((l + r) / 2.0));
            }
        }
        std::fs::File::create(path)?.write_all(&out)
    }
}

/// The same noise each time, for the same seed.
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Noise {
        Noise(seed.wrapping_mul(2_654_435_769) | 1)
    }

    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.next() * 0.5 + 0.5)
    }
}

/// A filter that gives the low, the middle and the high part of a sound.
#[derive(Default)]
pub struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    /// `sharp` is 0.5 for a plain filter, and more to let one tone ring.
    pub fn run(&mut self, x: f32, tone: f32, sharp: f32) -> [f32; 3] {
        let g = (std::f32::consts::PI * (tone / RATE).min(0.45)).tan();
        let k = 1.0 / sharp;
        let a = 1.0 / (1.0 + g * (g + k));
        let high = (x - self.low - (g + k) * self.band) * a;
        let band = self.band + g * high;
        let low = self.low + g * band;
        self.band = band + g * high;
        self.low = low + g * band;
        [low, band, high]
    }
}

/// Makes a sound from a function of time.
pub fn shape(seconds: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    (0..(seconds * RATE) as usize)
        .map(|i| f(i as f32 / RATE))
        .collect()
}

/// A tone whose height may change: it has to remember where in its wave it is.
#[derive(Default, Clone, Copy)]
pub struct Tone(f32);

impl Tone {
    pub fn at(start: f32) -> Tone {
        Tone(start)
    }

    fn step(&mut self, height: f32) -> f32 {
        self.0 = (self.0 + height / RATE).fract();
        self.0
    }

    pub fn sine(&mut self, height: f32) -> f32 {
        (self.step(height) * TAU).sin()
    }

    /// A saw without the harsh tones that a plain one gives in a computer.
    pub fn saw(&mut self, height: f32) -> f32 {
        let d = height / RATE;
        let t = self.step(height);
        let fix = if t < d {
            let x = t / d;
            2.0 * x - x * x - 1.0
        } else if t > 1.0 - d {
            let x = (t - 1.0) / d;
            x * x + 2.0 * x + 1.0
        } else {
            0.0
        };
        2.0 * t - 1.0 - fix
    }
}

/// Fades out: 1 at the start, and nearly nothing after `long` seconds.
pub fn fade(t: f32, long: f32) -> f32 {
    (-5.0 * t / long).exp()
}

/// Goes from 0 to 1 in `long` seconds.
pub fn rise(t: f32, long: f32) -> f32 {
    (t / long).clamp(0.0, 1.0)
}

/// The echo of a place: many short echoes that run through each other.
pub fn room(dry: &Sound, size: f32, long: f32, dark: f32) -> Sound {
    const WAYS: [f32; 8] = [
        0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0683, 0.0797,
    ];
    let mut lines: Vec<Vec<f32>> = WAYS
        .iter()
        .map(|w| vec![0.0; (w * size * RATE) as usize])
        .collect();
    let keep: Vec<f32> = WAYS
        .iter()
        .map(|w| 0.001f32.powf(w * size / long))
        .collect();
    let mut soft = [0.0f32; 8];
    let mut at = [0usize; 8];
    let mut out = dry.clone();
    for i in 0..dry.left.len() {
        let mut got = [0.0f32; 8];
        for k in 0..8 {
            let x = lines[k][at[k]] * keep[k];
            soft[k] += (x - soft[k]) * dark;
            got[k] = soft[k];
        }
        let all = got.iter().sum::<f32>() * 0.25;
        for k in 0..8 {
            let fresh = if k % 2 == 0 {
                dry.left[i]
            } else {
                dry.right[i]
            };
            let n = lines[k].len();
            lines[k][at[k]] = fresh + got[k] - all;
            at[k] = (at[k] + 1) % n;
        }
        out.left[i] = got[0] - got[2] + got[4] - got[6];
        out.right[i] = got[1] - got[3] + got[5] - got[7];
    }
    out
}

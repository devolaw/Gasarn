//! Every short sound of Tidebreakers, and the rain.
use crate::wave::*;
use std::f32::consts::TAU;

/// One hit of something that swings in many tones, as metal does.
fn metal(tones: &[(f32, f32, f32)], seconds: f32) -> Vec<f32> {
    shape(seconds, |t| {
        tones
            .iter()
            .map(|(height, much, long)| (TAU * height * t).sin() * much * fade(t, *long))
            .sum::<f32>()
            * rise(t, 0.0008)
    })
}

/// A deep push: a tone that falls fast.
fn push(from: f32, to: f32, quick: f32, long: f32) -> Vec<f32> {
    let mut tone = Tone::default();
    shape(long * 1.2, |t| {
        tone.sine(to + (from - to) * fade(t, quick)) * fade(t, long) * rise(t, 0.001)
    })
}

/// Noise whose tone moves from one height to another. `part` is 0 low, 1 middle, 2 high.
fn hiss(seed: u32, from: f32, to: f32, long: f32, part: usize) -> Vec<f32> {
    let (mut noise, mut filter) = (Noise::new(seed), Filter::default());
    shape(long * 1.1, |t| {
        let height = to + (from - to) * fade(t, long * 0.7);
        filter.run(noise.next(), height, 0.8)[part] * fade(t, long) * rise(t, 0.0007)
    })
}

/// Puts a sound into the open street, where the houses answer.
fn street(mut dry: Sound, much: f32, long: f32) -> Sound {
    let wet = room(&dry, 1.9, long, 0.35);
    dry.mix(&wet, much);
    dry
}

pub fn rifle(k: u32) -> Sound {
    let off = 1.0 + k as f32 * 0.035;
    let mut s = Sound::new(0.75);
    s.add(0.0, 0.0, 0.95, &push(210.0 * off, 58.0, 0.05, 0.14));
    s.add(0.0, 0.0, 0.75, &hiss(11 + k, 5200.0, 900.0, 0.075, 0));
    s.add(0.0, 0.0, 0.35, &hiss(31 + k, 3000.0, 3000.0, 0.018, 2));
    // The lamp in the barrel sings a little.
    let lamp = [(1310.0 * off, 0.20, 0.10), (1975.0 * off, 0.10, 0.07)];
    s.add(0.004, 0.0, 0.8, &metal(&lamp, 0.15));
    let bolt = [(2900.0, 0.12, 0.02), (4100.0, 0.10, 0.015)];
    s.add(0.075, 0.0, 0.7, &metal(&bolt, 0.03));
    street(s, 0.34, 0.7).clear(0.9).finish(2.2, 0.80)
}

pub fn mortar() -> Sound {
    let mut s = Sound::new(1.5);
    s.add(0.0, 0.0, 1.2, &push(130.0, 34.0, 0.09, 0.42));
    s.add(0.0, 0.0, 0.9, &hiss(5, 2600.0, 240.0, 0.20, 0));
    s.add(0.0, 0.0, 0.25, &hiss(6, 900.0, 2400.0, 0.45, 1));
    let ring = [
        (310.0, 0.18, 0.30),
        (497.0, 0.12, 0.22),
        (803.0, 0.07, 0.15),
    ];
    s.add(0.01, 0.0, 1.0, &metal(&ring, 0.4));
    street(s, 0.42, 1.2).clear(1.4).finish(3.0, 0.92)
}

/// Electricity: a buzz that breaks up, with cracks.
pub fn zap(k: u32) -> Sound {
    let mut s = Sound::new(0.9);
    let (mut noise, mut saw, mut low) = (Noise::new(70 + k), Tone::default(), Tone::default());
    let mut filter = Filter::default();
    let mut gate = 1.0;
    let mut left = 0;
    let buzz = shape(0.42, |t| {
        if left == 0 {
            gate = if noise.next() > -0.2 { 1.0 } else { 0.1 };
            left = noise.between(60.0, 520.0) as i32;
        }
        left -= 1;
        let height = 95.0 + 620.0 * fade(t, 0.12) + 40.0 * noise.next();
        let x = saw.saw(height) * 0.6 + low.sine(height * 0.5) * 0.5 + noise.next() * 0.55;
        let [a, b, _] = filter.run(x * gate, 1400.0 + 4200.0 * fade(t, 0.2), 1.1);
        (a * 0.5 + b) * fade(t, 0.34) * rise(t, 0.001)
    });
    s.add(0.0, 0.0, 0.8, &buzz);
    s.add(0.0, 0.0, 0.9, &hiss(90 + k, 9000.0, 3000.0, 0.03, 2));
    for i in 0..5 {
        let at = noise.between(0.03, 0.30);
        s.add(
            at,
            0.0,
            0.5,
            &hiss(100 + k * 7 + i, 7000.0, 2500.0, 0.014, 2),
        );
    }
    street(s, 0.30, 0.8).finish(1.6, 0.72)
}

/// A weak point was hit: a bright ping over a small crunch.
pub fn weak(k: u32) -> Sound {
    let h = [1.0, 1.122, 0.891][k as usize % 3];
    let mut s = Sound::new(0.5);
    let ping = [
        (1174.7 * h, 0.5, 0.28),
        (2349.0 * h, 0.35, 0.20),
        (3560.0 * h, 0.20, 0.12),
        (5010.0 * h, 0.12, 0.07),
    ];
    s.add(0.0, 0.0, 0.7, &metal(&ping, 0.4));
    s.add(0.0, 0.0, 0.5, &hiss(140 + k, 4000.0, 700.0, 0.06, 1));
    s.finish(1.3, 0.50)
}

/// Armour stops a shot: dull iron.
pub fn shield(k: u32) -> Sound {
    let h = 1.0 + 0.07 * k as f32;
    let mut s = Sound::new(0.6);
    let clang = [
        (236.0 * h, 0.5, 0.20),
        (391.0 * h, 0.4, 0.26),
        (734.0 * h, 0.3, 0.18),
        (1187.0 * h, 0.2, 0.12),
        (1913.0 * h, 0.12, 0.08),
    ];
    s.add(0.0, 0.0, 0.9, &metal(&clang, 0.45));
    s.add(0.0, 0.0, 0.4, &hiss(150 + k, 6000.0, 2500.0, 0.02, 2));
    street(s, 0.12, 0.5).finish(1.6, 0.48)
}

pub fn blast(k: u32, big: f32) -> Sound {
    let mut s = Sound::new(1.6 + big);
    let mut noise = Noise::new(200 + k);
    s.add(0.0, 0.0, 1.1, &push(105.0, 30.0, 0.10, 0.5 * big + 0.15));
    s.add(
        0.0,
        0.0,
        1.0,
        &hiss(210 + k, 3800.0, 180.0, 0.45 * big + 0.1, 0),
    );
    s.add(0.0, 0.0, 0.35, &hiss(220 + k, 7000.0, 1500.0, 0.05, 2));
    // Stones and iron come down again.
    for i in 0..(14.0 * big) as u32 {
        let at = noise.between(0.25, 0.8 + 0.7 * big);
        let h = noise.between(500.0, 2600.0);
        let bit = [(h, 0.5, 0.05), (h * 1.53, 0.3, 0.03)];
        let side = noise.next() * 0.7;
        s.add(at, side, 0.10, &metal(&bit, 0.06));
        s.add(at, side, 0.10, &hiss(230 + k * 50 + i, h * 2.0, h, 0.04, 1));
    }
    street(s, 0.50, 1.5 + big * 0.5)
        .clear(1.6)
        .finish(3.2, 0.95)
}

/// The shield tears off.
pub fn tear() -> Sound {
    let mut s = Sound::new(2.0);
    s.mix(&blast(9, 0.8), 0.6);
    let plate = [
        (143.0, 0.6, 1.0),
        (227.0, 0.5, 0.9),
        (389.0, 0.45, 0.8),
        (611.0, 0.35, 0.6),
        (997.0, 0.25, 0.45),
        (1621.0, 0.15, 0.3),
    ];
    s.add(0.0, 0.0, 0.8, &metal(&plate, 1.3));
    s.add(0.9, 0.3, 0.45, &metal(&plate, 0.9)); // It lands in the street.
    street(s, 0.35, 1.4).finish(1.7, 0.88)
}

pub fn bolt() -> Sound {
    let mut s = Sound::new(0.5);
    let mut tone = Tone::default();
    let pew = shape(0.18, |t| {
        tone.saw(240.0 + 900.0 * fade(t, 0.07)) * fade(t, 0.15)
    });
    s.add(0.0, 0.0, 0.5, &pew);
    s.add(0.0, 0.0, 0.6, &hiss(300, 3200.0, 700.0, 0.08, 1));
    street(s, 0.2, 0.5).finish(1.5, 0.45)
}

/// Two short notes that say: duck now.
pub fn warn() -> Sound {
    let mut s = Sound::new(1.0);
    for (at, height) in [(0.0, 622.3), (0.16, 622.3), (0.32, 880.0)] {
        let (mut a, mut b) = (Tone::default(), Tone::default());
        let note = shape(0.13, |t| {
            (a.saw(height) * 0.4 + b.sine(height * 2.0) * 0.5)
                * rise(t, 0.004)
                * rise(0.13 - t, 0.03)
        });
        s.add(at, 0.0, 0.6, &note);
    }
    street(s, 0.15, 0.6).finish(1.2, 0.42)
}

/// A heavy iron foot.
pub fn stomp() -> Sound {
    let mut s = Sound::new(0.8);
    s.add(0.0, 0.0, 1.0, &push(90.0, 38.0, 0.05, 0.22));
    s.add(0.0, 0.0, 0.5, &hiss(320, 900.0, 200.0, 0.12, 0));
    let foot = [(187.0, 0.3, 0.16), (311.0, 0.2, 0.12), (702.0, 0.08, 0.06)];
    s.add(0.0, 0.0, 0.7, &metal(&foot, 0.25));
    street(s, 0.25, 0.8).clear(1.0).finish(2.2, 0.55)
}

pub fn swap() -> Sound {
    let mut s = Sound::new(0.5);
    let (mut noise, mut filter) = (Noise::new(330), Filter::default());
    let swish = shape(0.16, |t| {
        filter.run(noise.next(), 900.0 + 5200.0 * t / 0.16, 1.4)[1] * (t / 0.16).powi(2)
    });
    s.add(0.0, 0.0, 0.5, &swish);
    for (i, h) in [587.3, 880.0].iter().enumerate() {
        let note = [(*h, 0.5, 0.18), (h * 2.0, 0.25, 0.12), (h * 3.0, 0.1, 0.07)];
        s.add(0.11 + 0.06 * i as f32, 0.0, 0.6, &metal(&note, 0.25));
    }
    s.finish(1.1, 0.40)
}

pub fn reload() -> Sound {
    let mut s = Sound::new(0.9);
    for (at, h, much) in [(0.0, 1500.0, 0.6), (0.10, 1050.0, 0.5), (0.62, 1900.0, 0.9)] {
        let click = [
            (h, 0.5, 0.025),
            (h * 1.62, 0.35, 0.02),
            (h * 2.7, 0.2, 0.012),
        ];
        s.add(at, 0.0, much, &metal(&click, 0.04));
        s.add(
            at,
            0.0,
            much * 0.7,
            &hiss(340 + h as u32, 3500.0, 1400.0, 0.03, 1),
        );
    }
    s.finish(1.3, 0.34)
}

/// The team attack is ready.
pub fn ready() -> Sound {
    let mut s = Sound::new(1.4);
    for (i, h) in [587.3, 698.5, 880.0, 1174.7].iter().enumerate() {
        let note = [(*h, 0.5, 0.6), (h * 2.0, 0.3, 0.4), (h * 3.01, 0.12, 0.2)];
        s.add(0.07 * i as f32, 0.0, 0.5, &metal(&note, 0.8));
    }
    street(s, 0.4, 1.2).finish(1.1, 0.42)
}

/// The air fills with power before the team attack.
pub fn charge() -> Sound {
    let long = 1.95;
    let mut s = Sound::new(2.2);
    let (mut noise, mut filter) = (Noise::new(360), Filter::default());
    let mut voices = [Tone::at(0.1), Tone::at(0.4), Tone::at(0.7)];
    let up = shape(long, |t| {
        let k = t / long;
        let height = 73.4 * 2f32.powf(k * k * 3.0);
        let mut x = 0.0;
        for (tone, off) in voices.iter_mut().zip([1.0, 1.007, 1.498]) {
            x += tone.saw(height * off);
        }
        let x = x * 0.3 + noise.next() * 0.35 * k;
        filter.run(x, 300.0 + 7000.0 * k * k, 1.3)[0] * k * rise(long - t, 0.03)
    });
    s.add(0.0, 0.0, 0.8, &up);
    street(s, 0.3, 0.8).finish(1.5, 0.66)
}

/// Maren's ray, as long as it burns.
pub fn ray() -> Sound {
    let mut s = Sound::new(1.9);
    let (mut noise, mut filter) = (Noise::new(370), Filter::default());
    let mut voices = [Tone::at(0.0), Tone::at(0.3), Tone::at(0.6), Tone::at(0.8)];
    let burn = shape(1.05, |t| {
        let mut x = 0.0;
        for (tone, height) in voices.iter_mut().zip([73.4, 110.6, 147.5, 293.0]) {
            x += tone.saw(height * (1.0 + 0.006 * (TAU * 27.0 * t).sin()));
        }
        let x = x * 0.35 + noise.next() * 0.6;
        let [a, b, _] = filter.run(x, 2200.0 + 900.0 * (TAU * 13.0 * t).sin(), 1.2);
        (a + b * 0.5) * rise(t, 0.02) * rise(1.05 - t, 0.12)
    });
    s.add(0.0, 0.0, 0.8, &burn);
    s.add(0.0, 0.0, 0.9, &push(160.0, 36.0, 0.10, 0.5));
    street(s, 0.35, 1.2).clear(1.0).finish(2.0, 0.82)
}

pub fn hurt() -> Sound {
    let mut s = Sound::new(0.5);
    s.add(0.0, 0.0, 1.0, &push(170.0, 55.0, 0.05, 0.18));
    s.add(0.0, 0.0, 0.5, &hiss(380, 1800.0, 300.0, 0.14, 0));
    s.finish(2.0, 0.62)
}

/// The end of a fight: a chord that opens, or one that sinks.
pub fn ending(won: bool) -> Sound {
    let mut s = Sound::new(5.0);
    let chord: [f32; 5] = if won {
        [146.8, 220.0, 293.7, 440.0, 659.3]
    } else {
        [146.8, 174.6, 220.0, 261.6, 110.0]
    };
    for (i, height) in chord.iter().enumerate() {
        let (mut a, mut b) = (Tone::at(0.2), Tone::at(0.6));
        let mut filter = Filter::default();
        let down = if won { 0.0 } else { 0.06 };
        let note = shape(3.6, |t| {
            let h = height * (1.0 - down * t / 3.6);
            let x = a.saw(h * 1.003) + b.saw(h * 0.997);
            filter.run(x, 500.0 + 2600.0 * fade(t, 2.5), 0.7)[0] * rise(t, 0.05) * fade(t, 3.6)
        });
        s.add(i as f32 * 0.06, (i as f32 - 2.0) * 0.25, 0.25, &note);
    }
    s.add(0.0, 0.0, 0.8, &push(110.0, 36.7, 0.08, 0.9));
    street(s, 0.5, 2.6).finish(1.3, 0.72)
}

/// Rain on stone, wind and the sea. It repeats without a seam.
pub fn rain(seconds: f32) -> Sound {
    let lap = seconds * 0.25; // The end is blended into the start.
    let mut ears = Vec::new();
    for ear in 0..2u32 {
        let mut noise = Noise::new(400 + ear);
        let (mut a, mut b, mut c) = (Filter::default(), Filter::default(), Filter::default());
        let long = shape(seconds + lap, |t| {
            let turn = TAU * t / seconds;
            let x = noise.next();
            let sea = a.run(x, 240.0, 0.6)[0] * (1.0 + 0.6 * (turn * 2.0 + ear as f32 * 0.7).sin());
            let wind = b.run(noise.next(), 480.0 + 170.0 * (turn * 3.0).sin(), 2.2)[1];
            let fall = c.run(noise.next(), 5200.0, 0.6)[1];
            let drop = if noise.next() > 0.9975 {
                noise.next() * 0.9
            } else {
                0.0
            };
            sea * 1.5 + wind * 0.28 + fall * 0.22 + drop * 0.20
        });
        let (n, m) = ((seconds * RATE) as usize, (lap * RATE) as usize);
        let round: Vec<f32> = (0..n)
            .map(|i| {
                let k = (i as f32 / m as f32).min(1.0);
                let old = if i < m {
                    long[n + i] * (1.0 - k).sqrt()
                } else {
                    0.0
                };
                long[i] * k.sqrt() + old
            })
            .collect();
        ears.push(round);
    }
    let right = ears.pop().expect("two ears");
    let left = ears.pop().expect("two ears");
    Sound { left, right }.clear(2.5).finish(1.0, 0.5)
}

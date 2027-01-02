//! Maren's hair: few big locks in layers, swept into a high ponytail, over a dark layer beneath.
use crate::draw::*;
use crate::face::*;
use crate::model::*;
use crate::shape::*;
use crate::who::{Hair, who};
use glam::{Vec3, vec3};
use std::f32::consts::PI;

/// The big round shape that the locks lie on, in head units. `phi` is 0 in front and 90 on her left.
/// `s` is the way down from the crown.
fn lay(phi: f32, s: f32, off: f32) -> Vec3 {
    let (sin, cos) = phi.to_radians().sin_cos();
    const Q: f32 = 1.56;
    let (y, k) = if s < Q {
        let t = (s / Q).max(0.0) * PI / 2.0;
        (0.06 + (1.02 + off) * t.cos(), t.sin())
    } else {
        (0.06 - (s - Q), 1.0)
    };
    let fall = step(0.06, -0.4, y);
    let deep = if cos > 0.0 { 0.90 } else { 0.95 };
    vec3(
        (0.80 + off) * k * sin * (1.0 - 0.05 * fall),
        y,
        (deep + off) * k * cos * (1.0 - 0.04 * fall),
    )
}

fn round(p: Vec3) -> Vec3 {
    let q = (p - HEAD) / UNIT;
    vec3(q.x / 0.68, (q.y - 0.06).max(0.0), q.z / 0.85).normalize_or(Vec3::Y)
}

#[derive(Clone, Copy)]
struct Look {
    top: u32,
    low: u32,
    end: u32,
    fade: f32,  // Where the colour of the end begins.
    shine: f32, // Where the drawn light lies, and no light if it is below 0.
    dark: f32,
}

/// Paints a lock: soft bands first, then many single hairs, and the light as a row of fine teeth.
fn ink(seed: f32, look: Look) -> impl Fn(f32, f32) -> Ink + Sync {
    move |u, v| {
        let mut c = blend(rgb(look.top), rgb(look.low), step(0.0, 0.60, v));
        c = blend(c, rgb(look.end), step(look.fade, 1.0, v));
        let x = u * 2.0 - 1.0;
        let sway = 0.05 * (v * 5.0 + seed).sin() + 0.015 * (v * 17.0 + seed * 2.0).sin();
        let mut bias = 0.5;
        // Bands, and then hairs. Each begins and ends at its own place, and fades at both ends.
        for (many, thick, power, salt) in [(6, 0.060, 0.55, 2.0), (30, 0.0085, 0.42, 3.0)] {
            for i in 0..many {
                let k = |j: f32| random(vec3(seed + i as f32 * 3.1, j, salt));
                let at = -0.95 + 1.9 * (i as f32 + k(1.0)) / many as f32 + sway;
                if (x - at).abs() > thick * 2.2 {
                    continue;
                }
                let (from, to) = (k(2.0) * 0.6 - 0.2, 0.60 + k(3.0) * 0.6);
                let on = step(from, from + 0.3, v) * step(to, to - 0.3, v);
                let wide = thick * (0.35 + 0.65 * k(4.0));
                let line = on * step(wide, wide * 0.25, (x - at).abs()) * power;
                c = if k(5.0) > 0.45 {
                    blend(c, c * vec3(0.66, 0.73, 0.86), line)
                } else {
                    blend(c, rgb(who().shine), line * (1.0 - look.dark))
                };
            }
        }
        if look.shine > 0.0 {
            // Every hair turns the light at a slightly other place.
            let t = |many: f32| {
                let at = (u + 0.01 * (v * 40.0).sin()) * many + seed;
                let (i, f) = (at.floor(), at.fract());
                let k = |j: f32| random(vec3(i + j, seed, many));
                mix(k(0.0), k(1.0), f * f * (3.0 - 2.0 * f))
            };
            let tooth = 0.55 * t(9.0) + 0.45 * t(34.0);
            let long = (1.0 - x * x).max(0.0).sqrt();
            let high = 0.012 + 0.075 * tooth * long;
            let d = (v - look.shine - 0.030 * (t(7.0) - 0.5) + 0.018 * x * x).abs();
            c = blend(
                c,
                rgb(who().shine),
                0.72 * step(high, high * 0.45, d) * long,
            );
            // A weak second light below it.
            let d = (v - look.shine - 0.17).abs();
            c = blend(
                c,
                rgb(who().shine),
                0.34 * step(0.030, 0.0, d - 0.03 * tooth) * long,
            );
        }
        // Each lock is round: its sides and its root are a little darker.
        c = blend(
            c,
            c * vec3(0.74, 0.80, 0.92),
            0.55 * step(0.60, 1.0, x.abs()) + 0.30 * step(0.16, 0.0, v),
        );
        bias -= 0.08 * step(0.80, 1.0, x.abs()) + 0.16 * look.dark;
        (c, bias)
    }
}

/// Paints for single thin strands. Many strands share them.
fn thin_tiles(page: &mut Page, end: u32, fade: f32, seed: f32) -> Vec<Tile> {
    (0..4)
        .map(|i| {
            let look = Look {
                top: who().middle,
                low: if i % 2 == 0 {
                    who().light
                } else {
                    who().middle
                },
                end,
                fade,
                shine: -1.0,
                dark: 0.0,
            };
            page.tile(48, 400, ink(seed + i as f32, look))
        })
        .collect()
}

const THIN: Lock = Lock {
    wide: 0.02,
    thick: 0.010,
    bulge: 0.012,
    root: 0.5,
    taper: 0.35,
    tip: 0.05,
    split: 1,
    step: 0.0,
    round: 1.0,
    slant: 0.0,
    seed: 0.0,
    rows: 40,
};

const KNOT: Vec3 = vec3(0.0, 0.66, -0.93);

/// The middle line of the ponytail, in head units.
fn tail_line(t: f32) -> Vec3 {
    if who().hair == Hair::Long {
        return curve(
            &[
                vec3(0.0, 0.10, -1.00),
                vec3(0.0, -0.60, -1.16),
                vec3(0.0, -1.50, -1.28),
                vec3(0.0, -2.40, -1.32),
                vec3(0.0, -3.30, -1.34),
                vec3(0.0, -4.20, -1.36),
                vec3(0.0, -5.10, -1.38),
            ],
            t,
        );
    }
    curve(
        &[
            KNOT,
            vec3(0.0, 0.90, -1.27),
            vec3(0.02, 0.50, -1.74),
            vec3(0.05, -0.50, -1.82),
            vec3(0.02, -1.60, -1.70),
            vec3(-0.04, -2.80, -1.66),
            vec3(0.02, -3.90, -1.80),
            vec3(0.10, -4.80, -2.05),
        ],
        t,
    )
}

/// The same line in metres, at the joints of its bones.
pub fn tail_path() -> Vec<Vec3> {
    let at = if who().hair == Hair::Long {
        std::array::from_fn(|i| i as f32 / 6.0)
    } else {
        [0.0, 0.14, 0.32, 0.50, 0.68, 0.84, 1.0]
    };
    at.iter().map(|t| world(tail_line(*t))).collect()
}

/// The locks over the forehead. Their shadow is painted on the face.
pub fn fringe(page: &mut Page) -> Vec<Mesh> {
    let mut all = Vec::new();
    // Where, half width in degrees, lowest place, bend in degrees, height above, tip, pieces, upper layer?
    type Row = (f32, f32, f32, f32, f32, f32, usize, bool);
    let tops: [Row; 6] = match who().hair {
        Hair::Tail => [
            (40.0, 11.5, -0.420, 17.0, 0.060, 0.10, 3, true),
            (23.0, 9.5, -0.200, 13.0, 0.030, 0.12, 2, true),
            (7.0, 10.5, -0.285, -9.0, 0.072, 0.08, 3, true),
            (-7.0, 9.0, -0.170, -12.0, 0.034, 0.12, 2, true),
            (-20.0, 11.5, -0.300, -15.0, 0.070, 0.10, 3, true),
            (-37.0, 11.5, -0.440, -17.0, 0.040, 0.10, 3, true),
        ],
        // All of it is thrown to her right side.
        Hair::Bob => [
            (46.0, 11.5, -0.480, 4.0, 0.060, 0.10, 3, true),
            (31.0, 11.5, -0.190, -10.0, 0.045, 0.10, 3, true),
            (15.0, 11.5, -0.130, -20.0, 0.080, 0.10, 3, true),
            (-2.0, 11.5, -0.150, -24.0, 0.050, 0.12, 2, true),
            (-19.0, 11.5, -0.270, -20.0, 0.078, 0.10, 3, true),
            (-37.0, 11.5, -0.500, -10.0, 0.045, 0.10, 3, true),
        ],
        // Cut straight over the brows.
        Hair::Long => [
            (41.0, 11.0, -0.250, 5.0, 0.060, 0.55, 2, true),
            (25.0, 10.5, -0.150, 2.0, 0.040, 0.60, 2, true),
            (8.0, 10.5, -0.115, 0.0, 0.066, 0.60, 2, true),
            (-9.0, 10.5, -0.130, 0.0, 0.044, 0.60, 2, true),
            (-26.0, 10.5, -0.160, -2.0, 0.066, 0.60, 2, true),
            (-42.0, 11.0, -0.270, -5.0, 0.044, 0.55, 2, true),
        ],
    };
    let blunt = who().hair == Hair::Long;
    let unders: [Row; 6] = [
        (47.0, 9.0, -0.360, 15.0, 0.020, 0.10, 1, false),
        (32.0, 9.0, -0.130, 12.0, 0.000, 0.14, 1, false),
        (16.0, 9.0, -0.070, 3.0, 0.000, 0.14, 1, false),
        (1.0, 9.0, -0.080, -9.0, 0.000, 0.14, 1, false),
        (-14.0, 9.0, -0.080, -12.0, 0.000, 0.14, 1, false),
        (-29.0, 9.0, -0.150, -14.0, 0.000, 0.14, 1, false),
    ];
    let locks = tops.into_iter().chain(unders);
    for (i, (at, wide, end, bend, lift, tip, split, top)) in locks.enumerate() {
        let seed = i as f32 + 1.0;
        let look = Look {
            top: if top { who().middle } else { who().under },
            low: if top { who().light } else { who().root },
            end: if top { who().light } else { who().root },
            fade: 0.9,
            shine: if top { 0.50 } else { -1.0 },
            dark: if top { 0.0 } else { 0.8 },
        };
        let tile = page.tile(300, 700, ink(seed, look));
        let length = 1.56 + 0.06 - end;
        let wide = wide.to_radians() * 0.86;
        let lock = strand(
            Lock {
                wide,
                thick: 0.050,
                bulge: 0.075,
                root: 0.55,
                taper: 0.45,
                tip,
                split,
                step: 0.13,
                round: if blunt && top { 0.15 } else { 0.75 },
                slant: -0.03 * bend.signum(),
                seed,
                rows: 44,
            },
            tile,
            |v, side, up| {
                let phi = at * mix(0.72, 1.0, step(0.0, 0.5, v)) + bend * v * v;
                let puff = 0.12 * (PI * ((v - 0.15) / 0.95).clamp(0.0, 1.0)).sin();
                let off = (lift + puff) * step(0.0, 0.3, v) - 0.05 * step(0.8, 1.0, v) + up;
                let crown = 0.30;
                world(lay(
                    phi - (side / 0.86).to_degrees(),
                    crown + (length - crown) * v,
                    off,
                ))
            },
        );
        all.push(lock.calm(round, 0.62));
    }
    // Thin strands that fell out of the big locks.
    let tiles = thin_tiles(page, who().light, 0.9, 300.0);
    for i in 0..15 {
        let k = |j: f32| random(vec3(i as f32 * 1.7, j, 8.0));
        let at = -46.0 + 92.0 * (i as f32 + k(1.0)) / 15.0;
        let end = -0.02 - 0.24 * k(2.0) - 0.20 * (at / 46.0f32).powi(2);
        let bend = at * 0.42 + 9.0 * (k(3.0) - 0.5);
        let lift = 0.085 + 0.035 * k(4.0);
        let length = 1.62 - end;
        let wide = mix(0.012, 0.027, k(5.0));
        let wave = 5.0 * (k(6.0) - 0.5);
        let lock = strand(
            Lock {
                wide,
                seed: 300.0 + i as f32,
                ..THIN
            },
            tiles[i % 4],
            |v, side, up| {
                let phi = at * mix(0.72, 1.0, step(0.0, 0.5, v))
                    + bend * v * v
                    + wave * (v * PI * 1.6).sin();
                let puff = 0.13 * (PI * ((v - 0.15) / 0.95).clamp(0.0, 1.0)).sin();
                let off = (lift + puff) * step(0.0, 0.3, v) + up;
                world(lay(
                    phi - side.to_degrees(),
                    0.30 + (length - 0.30) * v,
                    off,
                ))
            },
        );
        all.push(lock.calm(round, 0.7));
    }
    all
}

pub fn hair(page: &mut Page) -> Vec<Mesh> {
    let mut all = cap(page);
    if who().hair == Hair::Tail {
        all.extend(swept(page));
    } else {
        all.extend(loose(page));
    }
    all
}

/// Hair that hangs down all around the head, in two layers.
fn loose(page: &mut Page) -> Vec<Mesh> {
    let long = who().hair == Hair::Long;
    // How far down it reaches: short beside the face, and at her back as long as the cut is.
    let end = |phi: f32| {
        let back = step(92.0, 112.0, phi.abs());
        if long {
            mix(-0.98, -4.75, back)
        } else {
            mix(-0.94, -0.80, back)
        }
    };
    let mut starts: Vec<(f32, f32, bool, f32)> = Vec::new(); // Where, half width in degrees, upper layer?, height.
    for i in 0..13 {
        let phi = 58.0 + i as f32 * (244.0 / 12.0);
        starts.push((phi, 13.5, true, 0.050 + 0.030 * (i % 2) as f32));
        starts.push((phi + 10.0, 13.0, false, -0.010));
    }
    for i in 0..30 {
        let k = |j: f32| random(vec3(i as f32 * 2.9, j, 14.0));
        let phi = 56.0 + 248.0 * (i as f32 + k(1.0)) / 30.0;
        starts.push((phi, mix(0.9, 2.1, k(2.0)), true, 0.100 + 0.035 * k(3.0)));
    }
    let tiles = thin_tiles(page, who().tip, if long { 0.72 } else { 0.85 }, 440.0);
    let mut all = Vec::new();
    for (i, (phi, wide, top, lift)) in starts.into_iter().enumerate() {
        let phi = if phi > 180.0 { phi - 360.0 } else { phi };
        let seed = 400.0 + i as f32;
        let thin = wide < 5.0;
        let k = |j: f32| random(vec3(seed, j, 3.0));
        let end = end(phi) * (1.0 + 0.10 * (k(1.0) - 0.5)) + if top { 0.0 } else { 0.06 };
        let length = 1.62 - end;
        let look = Look {
            top: if top { who().middle } else { who().under },
            low: if top { who().light } else { who().root },
            end: if top { who().tip } else { who().root },
            fade: if long { 0.72 } else { 0.80 },
            shine: if top { 0.85 / length } else { -1.0 },
            dark: if top { 0.0 } else { 0.7 },
        };
        let tile = if thin {
            tiles[i % 4]
        } else {
            page.tile(230, if length > 3.0 { 1100 } else { 560 }, ink(seed, look))
        };
        let wide = wide.to_radians() * 0.86;
        let sway = 5.0 * (k(2.0) - 0.5);
        let straight = long && phi.abs() < 92.0;
        let lock = strand(
            Lock {
                wide,
                thick: if thin { 0.010 } else { 0.050 },
                bulge: if thin { 0.012 } else { 0.055 },
                root: if thin { 0.5 } else { 0.45 },
                taper: if straight {
                    0.85
                } else if long {
                    0.72
                } else {
                    0.55
                },
                tip: if straight { 0.75 } else { 0.10 },
                split: if thin {
                    1
                } else if straight {
                    2
                } else {
                    3
                },
                step: if straight { 0.02 } else { 0.10 },
                round: if straight { 0.15 } else { 0.9 },
                slant: 0.0,
                seed,
                rows: if length > 3.0 { 64 } else { 44 },
            },
            tile,
            |v, side, up| {
                let crown = 0.30;
                let s = crown + (length - crown) * v;
                let y = lay(phi, s, 0.0).y;
                let back = step(80.0, 120.0, phi.abs());
                let puff = 0.11 * (PI * ((v - 0.1) / 0.9).clamp(0.0, 1.0).powf(0.8)).sin();
                let mut off = (lift + puff) * step(0.0, 0.25, v) + up;
                if long {
                    // Clear of the collar and the back.
                    off += 0.34 * step(-0.05, -0.75, y) * back;
                } else {
                    off -= 0.20 * step(0.76, 1.0, v); // The ends turn in under the jaw.
                }
                let wave = sway * (v * 5.0 + seed).sin() * step(0.3, 1.0, v);
                let mut p = lay(phi + wave - (side / 0.86).to_degrees(), s, off);
                p.x *= mix(1.0, 0.70, step(-0.9, -3.6, y));
                world(p)
            },
        );
        all.push(lock.calm(
            |p| {
                let q = (p - HEAD) / UNIT;
                vec3(q.x / 0.7, (q.y - 0.06).max(0.0), q.z / 0.85).normalize_or(Vec3::Y)
            },
            0.55,
        ));
    }
    all
}

/// Which bones carry a place of hair that hangs free at her back.
pub fn hang(p: Vec3) -> Vec<(String, f32)> {
    let q = (p - HEAD) / UNIT;
    let free = step(0.3, -0.2, q.z);
    let t = (-0.60 - q.y) / 0.90;
    let on = step(-0.5, 0.3, t) * free;
    let mut all = vec![("head".to_string(), 1.0 - on)];
    for i in 0..5 {
        let at = (t - 0.5).clamp(0.0, 4.0);
        all.push((
            format!("braid_{i}"),
            on * (1.0 - (at - i as f32).abs()).max(0.0),
        ));
    }
    all.into_iter().filter(|a| a.1 > 0.001).collect()
}

/// What she wears in her hair.
pub fn worn(page: &Page) -> Vec<Mesh> {
    let mut all = Vec::new();
    let small = |shape: &Shape, c: Vec3, r: f32, color: u32| {
        skin("toon", shape, c - r, c + r, 0.0013, &|_, _| rgb(color))
            .lighter(0.00006)
            .inked(page.white())
    };
    match who().hair {
        Hair::Bob => {
            // Work goggles, pushed up over the fringe.
            for side in [1.0f32, -1.0] {
                let c = world(lay(17.0 * side, 0.92, 0.33));
                let out = (c - world(vec3(0.0, 0.05, 0.0))).normalize();
                all.push(small(
                    &move |p| ring(p, c, out, 0.0225, 0.0060),
                    c,
                    0.032,
                    0xe9b44c,
                ));
                all.push(small(
                    &move |p| rod(p, c - out * 0.012, c - out * 0.001, 0.0215, 0.003),
                    c,
                    0.030,
                    0x1d4a57,
                ));
                let light = c + vec3(-0.006, 0.007, 0.0) + out * 0.001;
                all.push(small(
                    &move |p| ellipsoid(p, light, Vec3::splat(0.0036)),
                    light,
                    0.007,
                    0xbff5f2,
                ));
            }
            let (rows, cols) = (4, 90);
            let mut points = Vec::new();
            for j in 0..rows {
                for i in 0..cols {
                    let phi = i as f32 / (cols - 1) as f32 * 360.0;
                    let s = 0.90 + 0.28 * (0.5 - 0.5 * phi.to_radians().cos());
                    let k = j as f32 / (rows - 1) as f32 - 0.5;
                    points.push(world(lay(phi, s + 0.13 * k, 0.300 - 0.10 * k * k)));
                }
            }
            let n = points.len();
            let mut band = grid("toon", (rows, cols), false, points, vec![page.white(); n]);
            if band.normals[n / 2].dot(band.points[n / 2] - HEAD) < 0.0 {
                band = band.flipped();
            }
            band.colors = vec![rgb(who().deep); n];
            all.push(band);
        }
        Hair::Long => {
            // Two lightning rods with a spark at each tip.
            for side in [1.0f32, -1.0] {
                let a = world(lay(66.0 * side, 0.92, 0.165));
                let way = vec3(0.34 * side, 0.50, -0.80).normalize();
                let b = a + way * 0.095;
                let rods = move |p: Vec3| {
                    let mut d = cone(p, a, b, 0.0060, 0.0022);
                    for k in [0.22, 0.34, 0.46] {
                        d = d.min(ring(p, a.lerp(b, k), way, 0.0078, 0.0024));
                    }
                    d.min(sphere(p, a, 0.0125))
                };
                all.push(small(&rods, a.lerp(b, 0.5), 0.085, 0xe9b44c));
                let mut spark = small(&move |p| sphere(p, b, 0.0072), b, 0.010, 0xd9b8ff);
                spark.material = "plain".into();
                all.push(spark);
            }
        }
        Hair::Tail => {}
    }
    all
}

fn cap(page: &mut Page) -> Vec<Mesh> {
    // The dark layer under everything.
    let under = page.white();
    let cap = |p: Vec3| {
        let q = (p - HEAD) / UNIT;
        let ball = ellipsoid(q, vec3(0.0, 0.10, -0.06), vec3(0.755, 0.93, 0.87));
        let face = boxy(q, vec3(0.0, -0.75, 0.78), vec3(1.0, 1.02, 0.88), 0.18);
        let low = mix(-0.40, -0.62, step(0.1, -0.5, q.z)) - q.y;
        carve(both(ball, low, 0.06), face, 0.05) * UNIT
    };
    let mut cap = skin(
        "hair",
        &cap,
        world(vec3(-0.95, -0.6, -1.1)),
        world(vec3(0.95, 1.2, 1.0)),
        0.0034,
        &|_, _| rgb(who().root),
    )
    .inked(under);
    cap.shade.fill(0.85);
    vec![cap.lighter(0.0002).calm(round, 0.6)]
}

/// Hair that is swept back into the knot, with long locks beside the face.
fn swept(page: &mut Page) -> Vec<Mesh> {
    let mut all = Vec::new();
    // Swept back from the face and up from the neck, into the knot.
    let heart = vec3(0.0, 0.10, -0.06);
    let radius = vec3(0.755, 0.93, 0.87);
    let goal = ((KNOT - heart) / radius).normalize();
    // Start: degrees around the head, and height in degrees.
    let mut starts: Vec<(f32, f32, f32, bool)> = Vec::new();
    for side in [1.0f32, -1.0] {
        for (phi, up, wide, top) in [
            (14.0, 58.0, 0.165, true),
            (42.0, 50.0, 0.175, true),
            (64.0, 32.0, 0.170, true),
            (82.0, 9.0, 0.165, true),
            (104.0, -14.0, 0.160, true),
            (126.0, -30.0, 0.150, true),
            (150.0, -36.0, 0.145, true),
            (28.0, 54.0, 0.15, false),
            (73.0, 20.0, 0.15, false),
            (93.0, -3.0, 0.15, false),
            (115.0, -24.0, 0.15, false),
            (138.0, -36.0, 0.15, false),
        ] {
            starts.push((phi * side, up, wide, top));
        }
    }
    starts.push((180.0, -38.0, 0.15, true));
    for i in 0..26 {
        let k = |j: f32| random(vec3(i as f32 * 3.7, j, 6.0));
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let t = (i / 2) as f32 / 12.0;
        let phi = mix(8.0, 165.0, t) + 9.0 * k(1.0);
        let up = Table::new(&[
            (0.0, 60.0),
            (45.0, 50.0),
            (82.0, 9.0),
            (126.0, -30.0),
            (180.0, -38.0),
        ])
        .at(phi);
        starts.push((phi * side, up, mix(0.014, 0.036, k(2.0)), true));
    }
    let tiles_up = thin_tiles(page, who().middle, 0.7, 340.0);
    for (i, (phi, up, wide, top)) in starts.into_iter().enumerate() {
        let seed = 20.0 + i as f32;
        let look = Look {
            top: if top { who().middle } else { who().root },
            low: if top { who().light } else { who().root },
            end: if top { who().middle } else { who().root },
            fade: 0.7,
            shine: if top && wide > 0.1 { 0.42 } else { -1.0 },
            dark: if top { 0.0 } else { 0.35 },
        };
        let tile = if wide > 0.1 {
            page.tile(230, 460, ink(seed, look))
        } else {
            tiles_up[i % 4]
        };
        let (a, e) = (phi.to_radians(), up.to_radians());
        let from = vec3(a.sin() * e.cos(), e.sin(), a.cos() * e.cos());
        let angle = from.dot(goal).clamp(-1.0, 1.0).acos();
        let way = move |v: f32| {
            let v = v.clamp(0.0, 1.0);
            (from * ((1.0 - v) * angle).sin() + goal * (v * angle).sin()) / angle.sin().max(1e-3)
        };
        let lift = if wide < 0.1 {
            0.098 + 0.012 * (i % 3) as f32
        } else if top {
            0.055 + 0.022 * (i % 2) as f32
        } else {
            0.02
        };
        let lock = strand(
            Lock {
                wide,
                thick: if wide < 0.1 { 0.012 } else { 0.05 },
                bulge: if wide < 0.1 { 0.014 } else { 0.030 },
                root: 0.42,
                taper: 0.55,
                tip: 0.35,
                split: 1,
                step: 0.0,
                round: 0.1,
                slant: 0.0,
                seed,
                rows: 30,
            },
            tile,
            |v, side, up| {
                let n = way(v).normalize();
                let t = (way(v + 0.01) - way(v - 0.01)).normalize();
                let d = (n + t.cross(n) * side * 1.1).normalize();
                let puff = 0.05 * (PI * v).sin();
                let off = (lift + puff) * step(-0.05, 0.12, v) + up;
                world(heart + d * (radius + Vec3::splat(off)))
            },
        );
        all.push(lock.calm(round, 0.55));
    }
    // Loose strands beside the face, which never lie quite in order.
    let tiles = thin_tiles(page, who().tip, 0.62, 320.0);
    for i in 0..14 {
        let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let k = |j: f32| random(vec3(i as f32 * 2.3, j, 4.0));
        let phi = 50.0 + 40.0 * k(1.0);
        let top = lay(phi, 0.9 + 0.3 * k(2.0), -0.02); // It begins under the big locks.
        let low = lay(phi, 1.58, 0.10);
        let end = -0.75 - 1.15 * k(3.0);
        let drift = 0.16 * (k(4.0) - 0.45);
        let path = move |v: f32| {
            let mut p = curve(
                &[
                    top,
                    low,
                    vec3(low.x + drift * 0.3, mix(low.y, end, 0.4), low.z + 0.05),
                    vec3(low.x + drift - 0.07, mix(low.y, end, 0.75), low.z + 0.02),
                    vec3(low.x + drift * 1.4 - 0.02, end, low.z + 0.07),
                ],
                v,
            );
            p.x *= side;
            p
        };
        let wide = mix(0.012, 0.030, k(5.0));
        let lock = strand(
            Lock {
                wide,
                seed: 330.0 + i as f32,
                rows: 46,
                ..THIN
            },
            tiles[i % 4],
            |v, across, up| {
                let p = path(v.clamp(0.0, 1.0));
                let t = (path((v + 0.01).min(1.0)) - path((v - 0.01).max(0.0))).normalize();
                let n = vec3(p.x, 0.0, p.z * 0.9 + 0.12);
                let n = (n - t * n.dot(t)).normalize();
                world(p + t.cross(n) * across + n * up)
            },
        );
        all.push(lock.calm(
            |p| {
                let q = (p - HEAD) / UNIT;
                vec3(q.x, 0.15, q.z * 0.8 + 0.2).normalize()
            },
            0.6,
        ));
    }
    // Two long locks in front of each ear, and a short one behind them.
    for side in [1.0f32, -1.0] {
        let long = if side > 0.0 { 1.0 } else { 0.86 };
        for (i, (phi, wide, end, out, fwd, lift, top)) in [
            (58.0, 0.200, -1.50, 0.04, 0.05, 0.080, true),
            (75.0, 0.165, -1.95, 0.10, -0.04, 0.045, true),
            (86.0, 0.150, -1.05, 0.00, -0.12, 0.010, false),
            (66.0, 0.220, -0.55, 0.00, 0.00, 0.000, false),
        ]
        .into_iter()
        .enumerate()
        {
            let seed = 60.0 + i as f32 + 5.0 * side;
            let look = Look {
                top: if top { who().middle } else { who().under },
                low: if top { who().light } else { who().root },
                end: who().tip,
                fade: 0.55,
                shine: if top { 0.30 } else { -1.0 },
                dark: if top { 0.0 } else { 0.7 },
            };
            let tile = page.tile(260, 960, ink(seed, look));
            let root = lay(phi, 0.72, lift - 0.03);
            let turn = lay(phi, 1.56, lift + 0.03);
            let end = end * long;
            let path = move |v: f32| {
                let mut p = curve(
                    &[
                        root,
                        turn,
                        vec3(
                            turn.x + out * 0.4 - 0.02,
                            mix(turn.y, end, 0.38),
                            turn.z + fwd * 0.4 + 0.02,
                        ),
                        vec3(
                            turn.x + out - 0.085,
                            mix(turn.y, end, 0.72),
                            turn.z + fwd * 0.9,
                        ),
                        vec3(turn.x + out - 0.03, end, turn.z + fwd + 0.05),
                    ],
                    v,
                );
                p.x *= side;
                p
            };
            let lock = strand(
                Lock {
                    wide,
                    thick: 0.05,
                    bulge: 0.045,
                    root: 0.22,
                    taper: 0.38,
                    tip: 0.05,
                    split: 3,
                    step: 0.20,
                    round: 1.0,
                    slant: 0.0,
                    seed,
                    rows: 60,
                },
                tile,
                |v, across, up| {
                    let p = path(v.clamp(0.0, 1.0));
                    let t = (path((v + 0.01).min(1.0)) - path((v - 0.01).max(0.0))).normalize();
                    let n = vec3(p.x, 0.0, p.z * 0.9 + 0.12);
                    let n = (n - t * n.dot(t)).normalize();
                    world(p + t.cross(n) * across + n * up)
                },
            );
            all.push(lock.calm(
                |p| {
                    let q = (p - HEAD) / UNIT;
                    vec3(q.x, 0.15, q.z * 0.8 + 0.2).normalize()
                },
                0.5,
            ));
        }
    }
    all
}

/// The ponytail. It has its own bones.
pub fn tail(page: &mut Page) -> Vec<Mesh> {
    let mut all = Vec::new();
    let mut locks: Vec<(f32, f32, f32, f32, bool)> = Vec::new(); // Angle, distance, half width, length, upper layer?
    for i in 0..9 {
        let k = random(vec3(i as f32, 3.0, 1.0));
        locks.push((
            i as f32 * 40.0 + 10.0 * k,
            0.30,
            0.215,
            0.84 + 0.16 * k,
            true,
        ));
    }
    for i in 0..6 {
        locks.push((
            i as f32 * 60.0 + 25.0,
            0.08,
            0.16,
            0.90 + 0.06 * (i % 2) as f32,
            false,
        ));
    }
    for i in 0..16 {
        let k = |j: f32| random(vec3(i as f32 * 1.3, j, 9.0));
        locks.push((
            i as f32 * 22.5 + 12.0 * k(1.0),
            0.33 + 0.07 * k(2.0),
            mix(0.016, 0.042, k(3.0)),
            0.62 + 0.40 * k(4.0),
            true,
        ));
    }
    // A band of cloth and a ring of brass hold it.
    let white = page.white();
    let (a, b) = (world(tail_line(0.02)), world(tail_line(0.10)));
    let way = (b - a).normalize();
    let band =
        move |p: Vec3| rod(p, a, b, 0.0270, 0.006) - 0.0012 * ((p - a).dot(way) * 900.0).sin();
    let c = a.lerp(b, 0.5);
    all.push(
        skin("toon", &band, c - 0.05, c + 0.05, 0.0016, &|_, _| {
            rgb(0xf39a1e)
        })
        .lighter(0.0001)
        .inked(white),
    );
    let rings = move |p: Vec3| ring(p, a, way, 0.0265, 0.0042).min(ring(p, b, way, 0.0265, 0.0042));
    all.push(
        skin("toon", &rings, c - 0.06, c + 0.06, 0.0014, &|_, _| {
            rgb(0xe8b04a)
        })
        .lighter(0.0001)
        .inked(white),
    );
    let tiles = thin_tiles(page, who().tip, 0.48, 360.0);
    for (i, (angle, far, wide, long, top)) in locks.into_iter().enumerate() {
        let seed = 90.0 + i as f32;
        let look = Look {
            top: if top { who().middle } else { who().root },
            low: if top { who().light } else { who().root },
            end: who().tip,
            fade: 0.48,
            shine: if top && wide > 0.1 { 0.17 } else { -1.0 },
            dark: if top { 0.0 } else { 0.35 },
        };
        let tile = if wide > 0.1 {
            page.tile(210, 940, ink(seed, look))
        } else {
            tiles[i % 4]
        };
        let (sin, cos) = angle.to_radians().sin_cos();
        let frame = |t: f32| {
            let way = (tail_line((t + 0.01).min(1.0)) - tail_line((t - 0.01).max(0.0))).normalize();
            let across = (Vec3::X - way * way.x).normalize();
            (way, across, way.cross(across))
        };
        let path = move |v: f32| {
            let t = v * long;
            let (_, across, out) = frame(t);
            // Inside the sharp bend behind the knot there is no room yet.
            let begin = mix(0.16, 0.40, cos.max(0.0));
            let swell = far * step(-0.03, begin, v) * mix(1.0, 0.42, step(0.35, 1.0, v)) + 0.05;
            let wave =
                if wide < 0.1 { 0.10 } else { 0.055 } * (v * 7.0 + seed).sin() * step(0.1, 0.5, v);
            tail_line(t) + across * (sin * swell * 1.15 + wave) + out * cos * swell
        };
        let lock = strand(
            Lock {
                wide,
                thick: if wide < 0.1 { 0.016 } else { 0.07 },
                bulge: if wide < 0.1 { 0.018 } else { 0.075 },
                root: 0.34,
                taper: 0.42,
                tip: 0.05,
                split: if top { 4 } else { 2 },
                step: 0.16,
                round: 1.0,
                slant: 0.0,
                seed,
                rows: 60,
            },
            tile,
            |v, side, up| {
                let v = v.clamp(0.0, 1.0);
                let t = (path((v + 0.01).min(1.0)) - path((v - 0.01).max(0.0))).normalize();
                let (_, across, out) = frame(v * long);
                let n = across * sin + out * cos;
                let n = (n - t * n.dot(t)).normalize();
                world(path(v) + t.cross(n) * side + n * up)
            },
        );
        let heart = |p: Vec3| {
            let q = (p - HEAD) / UNIT;
            let near = (0..40)
                .map(|i| tail_line(i as f32 / 39.0))
                .min_by(|a, b| a.distance(q).total_cmp(&b.distance(q)))
                .unwrap();
            (q - near).normalize_or(Vec3::Y)
        };
        all.push(lock.calm(heart, 0.45));
    }
    all
}

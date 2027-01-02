//! Maren's hair: few big locks in layers, swept into a high ponytail, over a dark layer beneath.
use crate::draw::*;
use crate::face::*;
use crate::model::*;
use crate::shape::*;
use glam::{Vec3, vec3};
use std::f32::consts::PI;

const LIGHT: u32 = 0xcdd9f0;
const MIDDLE: u32 = 0xaebfe2;
const ROOT: u32 = 0x8b9dca;
const TIP: u32 = 0x45c3cf;
const UNDER: u32 = 0x5d6c98;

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

/// Paints a lock like a few strokes of a broad brush.
fn ink(seed: f32, look: Look) -> impl Fn(f32, f32) -> Ink + Sync {
    move |u, v| {
        let mut c = blend(rgb(look.top), rgb(look.low), step(0.0, 0.55, v));
        c = blend(c, rgb(look.end), step(look.fade, 1.0, v));
        let x = u * 2.0 - 1.0;
        let sway = 0.05 * (v * 5.0 + seed).sin();
        // Broad bands, and a few thin lines that begin and end at their own place.
        let mut bias = 0.5;
        for i in 0..7 {
            let k = |j: f32| random(vec3(seed + i as f32 * 3.1, j, 2.0));
            let at = -0.85 + 1.7 * (i as f32 + k(1.0)) / 7.0 + sway;
            let (from, to) = (k(2.0) * 0.5 - 0.1, 0.55 + k(3.0) * 0.5);
            let on = step(from, from + 0.25, v) * step(to, to - 0.25, v);
            let wide = (0.012 + 0.030 * k(4.0)) * on;
            let d = (x - at).abs() - wide;
            let sign = k(5.0);
            if sign > 0.55 {
                c = blend(
                    c,
                    c * vec3(0.72, 0.78, 0.88),
                    0.55 * step(0.012, 0.0, d) * step(0.0, 0.01, wide),
                );
            } else {
                c = blend(
                    c,
                    rgb(LIGHT),
                    0.55 * step(0.012, 0.0, d) * step(0.0, 0.01, wide) * (1.0 - look.dark),
                );
            }
        }
        if look.shine > 0.0 {
            // The light on hair: a band that is cut into teeth by the strokes.
            let tooth = random(vec3((u * 11.0 + seed).floor(), seed, 5.0));
            let long = (1.0 - x * x).max(0.0).sqrt();
            let d = (v - look.shine - 0.02 * (tooth - 0.5)).abs() - (0.020 + 0.055 * tooth) * long;
            c = blend(c, rgb(0xffffff), 0.95 * step(0.006, 0.0, d));
        }
        let edge = step(0.80, 1.0, x.abs());
        bias -= 0.10 * edge + 0.16 * look.dark;
        (c, bias)
    }
}

const KNOT: Vec3 = vec3(0.0, 0.66, -0.93);

/// The middle line of the ponytail, in head units.
fn tail_line(t: f32) -> Vec3 {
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
    [0.0, 0.14, 0.32, 0.50, 0.68, 0.84, 1.0]
        .iter()
        .map(|t| world(tail_line(*t)))
        .collect()
}

/// The locks over the forehead. Their shadow is painted on the face.
pub fn fringe(page: &mut Page) -> Vec<Mesh> {
    let mut all = Vec::new();
    #[allow(clippy::type_complexity)] // A table, and not a type for other code.
    // Where, half width in degrees, lowest place, bend in degrees, height above, tip, pieces, upper layer?
    let locks: [(f32, f32, f32, f32, f32, f32, usize, bool); 12] = [
        (40.0, 11.5, -0.420, 17.0, 0.060, 0.10, 1, true),
        (23.0, 9.5, -0.200, 13.0, 0.030, 0.12, 1, true),
        (7.0, 10.5, -0.285, -9.0, 0.072, 0.08, 1, true),
        (-7.0, 9.0, -0.170, -12.0, 0.034, 0.12, 1, true),
        (-20.0, 11.5, -0.300, -15.0, 0.070, 0.10, 2, true),
        (-37.0, 11.5, -0.440, -17.0, 0.040, 0.10, 1, true),
        (47.0, 9.0, -0.360, 15.0, 0.020, 0.10, 1, false),
        (32.0, 9.0, -0.130, 12.0, 0.000, 0.14, 1, false),
        (16.0, 9.0, -0.070, 3.0, 0.000, 0.14, 1, false),
        (1.0, 9.0, -0.080, -9.0, 0.000, 0.14, 1, false),
        (-14.0, 9.0, -0.080, -12.0, 0.000, 0.14, 1, false),
        (-29.0, 9.0, -0.150, -14.0, 0.000, 0.14, 1, false),
    ];
    for (i, (at, wide, end, bend, lift, tip, split, top)) in locks.into_iter().enumerate() {
        let seed = i as f32 + 1.0;
        let look = Look {
            top: if top { MIDDLE } else { UNDER },
            low: if top { LIGHT } else { ROOT },
            end: if top { LIGHT } else { ROOT },
            fade: 0.9,
            shine: if top { 0.50 } else { -1.0 },
            dark: if top { 0.0 } else { 0.8 },
        };
        let tile = page.tile(180, 420, ink(seed, look));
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
                round: 0.75,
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
    all
}

pub fn hair(page: &mut Page) -> Vec<Mesh> {
    let mut all = Vec::new();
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
        &|_, _| rgb(ROOT),
    )
    .inked(under);
    cap.shade.fill(0.85);
    all.push(cap.lighter(0.0002).calm(round, 0.6));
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
    for (i, (phi, up, wide, top)) in starts.into_iter().enumerate() {
        let seed = 20.0 + i as f32;
        let look = Look {
            top: if top { MIDDLE } else { ROOT },
            low: if top { LIGHT } else { ROOT },
            end: if top { MIDDLE } else { ROOT },
            fade: 0.7,
            shine: if top { 0.42 } else { -1.0 },
            dark: if top { 0.0 } else { 0.35 },
        };
        let tile = page.tile(130, 260, ink(seed, look));
        let (a, e) = (phi.to_radians(), up.to_radians());
        let from = vec3(a.sin() * e.cos(), e.sin(), a.cos() * e.cos());
        let angle = from.dot(goal).clamp(-1.0, 1.0).acos();
        let way = move |v: f32| {
            let v = v.clamp(0.0, 1.0);
            (from * ((1.0 - v) * angle).sin() + goal * (v * angle).sin()) / angle.sin().max(1e-3)
        };
        let lift = if top {
            0.055 + 0.022 * (i % 2) as f32
        } else {
            0.02
        };
        let lock = strand(
            Lock {
                wide,
                thick: 0.05,
                bulge: 0.030,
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
    // Two long locks in front of each ear, and a short one behind them.
    for side in [1.0f32, -1.0] {
        let long = if side > 0.0 { 1.0 } else { 0.86 };
        for (i, (phi, wide, end, out, fwd, lift, top)) in [
            (58.0, 0.200, -1.50, 0.04, 0.05, 0.080, true),
            (75.0, 0.165, -1.95, 0.10, -0.04, 0.045, true),
            (86.0, 0.150, -1.05, 0.00, -0.12, 0.010, false),
        ]
        .into_iter()
        .enumerate()
        {
            let seed = 60.0 + i as f32 + 5.0 * side;
            let look = Look {
                top: if top { MIDDLE } else { UNDER },
                low: if top { LIGHT } else { ROOT },
                end: TIP,
                fade: 0.55,
                shine: if top { 0.30 } else { -1.0 },
                dark: if top { 0.0 } else { 0.7 },
            };
            let tile = page.tile(150, 560, ink(seed, look));
            let root = lay(phi, 0.95, lift);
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
                    root: 0.9,
                    taper: 0.38,
                    tip: 0.05,
                    split: if i == 1 { 2 } else { 1 },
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
            0.17,
            0.22,
            0.90 + 0.06 * (i % 2) as f32,
            false,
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
    for (i, (angle, far, wide, long, top)) in locks.into_iter().enumerate() {
        let seed = 90.0 + i as f32;
        let look = Look {
            top: if top { MIDDLE } else { UNDER },
            low: if top { LIGHT } else { UNDER },
            end: TIP,
            fade: 0.48,
            shine: if top { 0.17 } else { -1.0 },
            dark: if top { 0.0 } else { 0.9 },
        };
        let tile = page.tile(110, 500, ink(seed, look));
        let (sin, cos) = angle.to_radians().sin_cos();
        let frame = |t: f32| {
            let way = (tail_line((t + 0.01).min(1.0)) - tail_line((t - 0.01).max(0.0))).normalize();
            let across = (Vec3::X - way * way.x).normalize();
            (way, across, way.cross(across))
        };
        let path = move |v: f32| {
            let t = v * long;
            let (_, across, out) = frame(t);
            let swell = far * step(-0.03, 0.16, v) * mix(1.0, 0.42, step(0.35, 1.0, v)) + 0.05;
            let wave = 0.055 * (v * 7.0 + seed).sin() * step(0.1, 0.5, v);
            tail_line(t) + across * (sin * swell * 1.15 + wave) + out * cos * swell
        };
        let lock = strand(
            Lock {
                wide,
                thick: 0.07,
                bulge: 0.075,
                root: 0.34,
                taper: 0.42,
                tip: 0.05,
                split: 2,
                step: 0.14,
                round: 1.0,
                slant: 0.0,
                seed,
                rows: 80,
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

//! Maren, one of the three lighthouse keepers: an original character made only from code.
use crate::model::*;
use crate::shape::*;
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

const HEAD: Vec3 = vec3(0.0, 1.600, 0.012);
const EYE: Vec3 = vec3(0.0325, -0.015, 0.0); // From the middle of the head.

fn on_both(p: Vec3) -> Vec3 {
    vec3(p.x.abs(), p.y, p.z)
}

/// The opening of an eye, seen from the front.
fn opening(x: f32, y: f32) -> f32 {
    let (x, y) = (x - EYE.x, y - EYE.y);
    let (x, y) = (x * 0.985 + y * 0.17, y * 0.985 - x * 0.17); // The outer corner is a little higher.
    let top = vec2(x + 0.0012, y + 0.0100).length() - 0.0191;
    let low = vec2(x - 0.0010, y - 0.0205).length() - 0.0270;
    both(top, low, 0.003)
}

fn head_only(p: Vec3) -> f32 {
    let q = on_both(p);
    let skull = ellipsoid(p, vec3(0.0, 0.030, -0.014), vec3(0.0735, 0.088, 0.092));
    let face = ellipsoid(p, vec3(0.0, -0.026, 0.018), vec3(0.0570, 0.075, 0.0665));
    let mut d = melt(skull, face, 0.035);
    d = melt(
        d,
        cone(
            q,
            vec3(0.0460, -0.040, -0.006),
            vec3(0.010, -0.0900, 0.052),
            0.0135,
            0.0105,
        ),
        0.034,
    );
    d = melt(
        d,
        ellipsoid(p, vec3(0.0, -0.0905, 0.0590), vec3(0.0125, 0.0115, 0.0140)),
        0.022,
    );
    d = melt(
        d,
        ellipsoid(q, vec3(0.0345, -0.039, 0.048), vec3(0.020, 0.018, 0.0185)),
        0.024,
    );
    d = melt(
        d,
        ellipsoid(q, vec3(0.026, 0.012, 0.066), vec3(0.024, 0.007, 0.012)),
        0.016,
    );
    d
}

fn face(p: Vec3) -> f32 {
    let q = on_both(p);
    let mut d = head_only(p);
    // Soft hollows around the eyes.
    d = carve(
        d,
        ellipsoid(q, vec3(0.033, -0.012, 0.096), vec3(0.021, 0.0125, 0.0135)),
        0.014,
    );
    // Nose: a thin bridge and a small round tip.
    let bridge = cone(
        p,
        vec3(0.0, 0.002, 0.0760),
        vec3(0.0, -0.0350, 0.0885),
        0.0042,
        0.0050,
    );
    d = melt(d, bridge, 0.015);
    d = melt(d, sphere(p, vec3(0.0, -0.0375, 0.0898), 0.0056), 0.007);
    d = melt(
        d,
        ellipsoid(
            q,
            vec3(0.0060, -0.0400, 0.0832),
            vec3(0.0044, 0.0036, 0.0052),
        ),
        0.006,
    );
    d = carve(
        d,
        ellipsoid(
            q,
            vec3(0.0036, -0.0438, 0.0868),
            vec3(0.0018, 0.0013, 0.0026),
        ),
        0.003,
    );
    // Mouth.
    let lift = (q.x / 0.02).powi(2) * 0.0018;
    let upper = ellipsoid(
        vec3(p.x, p.y - lift, p.z),
        vec3(0.0, -0.0602, 0.0755),
        vec3(0.0150, 0.0032, 0.0062),
    );
    let lower = ellipsoid(
        vec3(p.x, p.y - lift, p.z),
        vec3(0.0, -0.0670, 0.0742),
        vec3(0.0118, 0.0040, 0.0066),
    );
    d = melt(d, upper, 0.006);
    d = melt(d, lower, 0.006);
    let line = cone(
        vec3(q.x, p.y - lift, p.z),
        vec3(0.0, -0.0634, 0.0836),
        vec3(0.0165, -0.0626, 0.0735),
        0.0012,
        0.0009,
    );
    d = carve(d, line, 0.0036);
    // Ears.
    let ear = ellipsoid(
        turn(0.0, -24.0, -8.0) * (q - vec3(0.0765, -0.018, -0.014)),
        Vec3::ZERO,
        vec3(0.0045, 0.029, 0.0175),
    );
    let dish = ellipsoid(
        turn(0.0, -24.0, -8.0) * (q - vec3(0.0800, -0.014, -0.012)),
        Vec3::ZERO,
        vec3(0.0045, 0.019, 0.0105),
    );
    d = melt(d, carve(ear, dish, 0.004), 0.006);
    // The eye sockets are open; the eyeball sits behind.
    let hole = both(
        opening(q.x, p.y),
        (-0.008 - head_only(p)).max(0.02 - p.z),
        0.001,
    );
    carve(d, hole, 0.0018)
}

fn neck(p: Vec3) -> f32 {
    let q = on_both(p);
    let d = cone(
        p,
        vec3(0.0, -0.215, -0.040),
        vec3(0.0, -0.050, -0.022),
        0.0465,
        0.0410,
    );
    melt(
        d,
        cone(
            q,
            vec3(0.012, -0.200, 0.014),
            vec3(0.052, -0.055, -0.022),
            0.007,
            0.010,
        ),
        0.022,
    )
}

pub fn skin_shape(p: Vec3) -> f32 {
    let p = p - HEAD;
    melt(face(p), neck(p), 0.020)
}

/// Where the front of the face is at this place.
fn front(x: f32, y: f32) -> f32 {
    let mut z = 0.13;
    for _ in 0..40 {
        z -= head_only(vec3(x, y, z)) * 0.8;
    }
    z
}

fn skin_paint(p: Vec3, _: Vec3) -> Vec3 {
    let p = p - HEAD;
    let q = on_both(p);
    let near = |c: Vec3, r: Vec3| (-((q - c) / r).length_squared()).exp();
    let mut c = rgb(0xb97a52);
    c = blend(
        c,
        rgb(0xb05a3c),
        0.50 * near(vec3(0.041, -0.036, 0.062), vec3(0.017, 0.012, 0.03)),
    );
    c = blend(
        c,
        rgb(0xa95a3e),
        0.42 * near(vec3(0.0, -0.042, 0.094), vec3(0.011, 0.008, 0.012)),
    );
    c = blend(
        c,
        rgb(0xa9603f),
        0.30 * near(vec3(0.0, -0.095, 0.07), vec3(0.014, 0.008, 0.02)),
    );
    // The white signal marks that every keeper paints under the left eye.
    for (x, y) in [(0.026, -0.0345), (0.0345, -0.0335), (0.043, -0.0305)] {
        let mark = vec2((p.x - x) * 1.9, p.y - y).length();
        c = blend(
            c,
            rgb(0xeee6d6),
            0.92 * step(0.0036, 0.0030, mark) * step(0.03, 0.04, p.z),
        );
    }
    let lift = (q.x / 0.02).powi(2) * 0.0018;
    let lips = ((q.x / 0.0155).powi(2) + ((p.y - lift + 0.0635) / 0.0070).powi(2)).sqrt();
    c = blend(
        c,
        rgb(0x9a463c),
        0.85 * step(1.12, 0.86, lips) * step(0.066, 0.072, p.z),
    );
    c = blend(
        c,
        rgb(0x4a1c1a),
        0.8 * step(0.0014, 0.0004, (p.y - lift + 0.0634).abs())
            * step(0.0165, 0.0145, q.x)
            * step(0.066, 0.072, p.z),
    );
    let lid = opening(q.x, p.y);
    c = blend(
        c,
        rgb(0x6b2f22),
        0.55 * step(0.0065, 0.0, lid) * step(0.045, 0.06, p.z),
    );
    c
}

fn eyes() -> Vec<Mesh> {
    let mut all = Vec::new();
    for side in [1.0f32, -1.0] {
        let middle = HEAD + vec3(EYE.x * side, EYE.y, 0.060);
        // The eye follows the face a little below the skin, and bulges in its middle.
        let ball = move |p: Vec3| {
            let q = p - HEAD;
            let (x, y) = (q.x * side - EYE.x, q.y - EYE.y);
            let bulge = 0.0024 * (-(x * x + y * y) / 0.00013).exp();
            both(
                head_only(q) + 0.0036 - bulge,
                opening(q.x * side, q.y) - 0.005,
                0.001,
            )
        };
        let r = vec3(0.027, 0.022, 0.032);
        let mut eye = skin("eye", &ball, middle - r, middle + r, 0.0011, &|_, _| {
            Vec3::ONE
        });
        for (uv, p) in eye.uvs.iter_mut().zip(&eye.points) {
            // The look goes slightly to the middle, as with real eyes.
            *uv = vec2(
                (p.x - middle.x + 0.0012 * side) / 0.01,
                (p.y - middle.y) / 0.01,
            );
        }
        all.push(eye);
        // Lashes: one strong upper line with a few tips, and a thin lower line.
        let edge = move |t: f32, up: bool| {
            let mut x = mix(-0.0160, 0.0170, t);
            let mut y = 0.0;
            for i in 0..220 {
                let try_y = if up {
                    0.018 - i as f32 * 0.00016
                } else {
                    -0.018 + i as f32 * 0.00016
                };
                if opening(EYE.x + x, EYE.y + try_y) < 0.0005 {
                    y = try_y;
                    break;
                }
                if i == 219 {
                    x *= 0.985;
                    y = x * 0.17;
                }
            }
            vec3(
                (EYE.x + x) * side,
                EYE.y + y,
                front(EYE.x + x, EYE.y + y) + 0.0004,
            )
        };
        let uppers: Vec<Vec3> = (0..=12).map(|i| edge(i as f32 / 12.0, true)).collect();
        let lowers: Vec<Vec3> = (0..=12).map(|i| edge(i as f32 / 12.0, false)).collect();
        let dark = rgb(0x0d0b10);
        let tip = uppers[12] + vec3(0.0042 * side, 0.0030, -0.0035);
        let mut line = uppers.clone();
        line.push(tip);
        all.push(lock(
            "lash",
            |t| HEAD + curve(&line, t),
            |_| Vec3::Z,
            |t| {
                (
                    0.0017
                        * (t * 1.25 * PI).sin().abs().clamp(0.12, 1.0)
                        * mix(0.75, 1.25, t)
                        * (1.0 - step(0.93, 1.0, t))
                        + 0.0001,
                    0.0013,
                )
            },
            (8, 40),
            |_, _| dark,
        ));
        for (at, long) in [(0.62, 0.0035), (0.78, 0.0050), (0.92, 0.0062)] {
            let start = curve(&uppers, at);
            let out = vec3(0.75 * side, 0.62, 0.28) * long;
            all.push(lock(
                "lash",
                |t| HEAD + start + out * t + vec3(0.0, 0.0014 * t * t, 0.0),
                |_| Vec3::Z,
                |t| (0.0009 * (1.0 - t) + 0.00005, 0.0006),
                (6, 8),
                |_, _| dark,
            ));
        }
        all.push(lock(
            "lash",
            |t| HEAD + curve(&lowers[4..], t),
            |_| Vec3::Z,
            |t| (0.0005 * (t * PI).sin() + 0.0001, 0.0005),
            (6, 24),
            |_, _| rgb(0x3a1b17),
        ));
        // The fold above the eye, and the brow.
        all.push(lock(
            "lash",
            |t| {
                HEAD + curve(&uppers, mix(0.10, 0.98, t))
                    + vec3(0.0, mix(0.0034, 0.0044, t), -0.0012)
            },
            |_| Vec3::Z,
            |t| (0.00045 * (t * PI).sin() + 0.00005, 0.0005),
            (6, 24),
            |_, _| rgb(0x6b3322),
        ));
        let brow: Vec<Vec3> = [
            (0.0130, 0.0108),
            (0.0260, 0.0160),
            (0.0400, 0.0180),
            (0.0535, 0.0122),
        ]
        .map(|(x, y)| vec3(x * side, y, front(x, y) + 0.0012))
        .to_vec();
        all.push(lock(
            "lash",
            |t| HEAD + curve(&brow, t),
            |_| Vec3::Z,
            |t| (mix(0.0026, 0.0006, t) * step(0.0, 0.12, t), 0.0011),
            (8, 30),
            |_, _| rgb(0x12131c),
        ));
    }
    all
}

/// A place on the head in some direction, a little above the scalp.
fn scalp(x: f32, y: f32, z: f32, lift: f32) -> Vec3 {
    let dir = vec3(x, y, z).normalize();
    let middle = vec3(0.0, 0.028, -0.012);
    let mut far = 0.16;
    for _ in 0..30 {
        far -= head_only(middle + dir * far) * 0.85;
    }
    middle + dir * (far + lift)
}

fn hair_color(u: f32, v: f32, seed: f32) -> Vec3 {
    let strand = noise(vec3(u * 26.0, v * 2.0, seed * 91.0));
    let c = blend(rgb(0x090c17), rgb(0x232f49), strand);
    blend(
        c,
        rgb(0xb98a52),
        0.85 * step(0.62, 1.0, v + 0.18 * (strand - 0.5))
            * step(299.0, 300.0, seed)
            * step(599.0, 598.0, seed)
            + 0.8 * step(699.0, 700.0, seed) * step(0.6, 1.0, v),
    )
}

fn strand(points: Vec<Vec3>, wide: f32, thick: f32, seed: f32, tip: f32) -> Mesh {
    let middle = vec3(0.0, 0.0, -0.01);
    let path = points.clone();
    lock(
        "hair",
        move |t| HEAD + curve(&points, t),
        move |t| curve(&path, t) - middle,
        move |t| {
            let shape = (step(-0.10, 0.25, t) * (1.0 - step(tip, 1.06, t))).max(0.02);
            (wide * shape, thick * shape.sqrt())
        },
        (10, 34),
        move |u, v| hair_color(u, v, seed),
    )
}

pub fn hair() -> Vec<Mesh> {
    let mut all = Vec::new();
    let cap = |p: Vec3| {
        let q = p - HEAD;
        let line = 0.056 + 0.10 * q.x.abs() - q.y; // Keeps the forehead free.
        let behind = q.z - 0.030;
        let low = -0.060 - q.y;
        both(
            both(head_only(q) - 0.0045, melt(line, behind, 0.03), 0.006),
            low,
            0.01,
        )
    };
    all.push(skin(
        "hair",
        &cap,
        HEAD - vec3(0.10, 0.10, 0.12),
        HEAD + vec3(0.10, 0.14, 0.10),
        0.0028,
        &|p, _| {
            blend(
                rgb(0x080b14),
                rgb(0x141b2c),
                noise(p * vec3(260.0, 30.0, 60.0)),
            )
        },
    ));
    let nape = vec3(0.0, -0.062, -0.098);
    let jitter = |i: usize, k: f32| random(vec3(i as f32, k, 3.3)) - 0.5;
    // Swept back from the parting to the braid, in three layers.
    for layer in 0..3 {
        let lift = 0.006 + 0.0045 * layer as f32;
        for side in [1.0f32, -1.0] {
            let count = [15, 13, 9][layer];
            for i in 0..count {
                let n = i + layer * 40 + if side > 0.0 { 0 } else { 200 };
                let t = (i as f32 + 0.5 + 0.4 * jitter(n, 1.0)) / count as f32;
                // The parting runs from the forehead to the crown, left of the middle.
                let from = (mix(0.30, 0.02, t), mix(0.80, 0.95, t), mix(0.62, -0.50, t));
                let start = scalp(from.0 + 0.05 * side, from.1, from.2, lift - 0.011);
                let high = scalp(
                    0.62 * side + from.0 * 0.5,
                    mix(0.66, 0.80, t),
                    mix(0.45, -0.62, t),
                    lift + 0.006,
                );
                let wide = scalp(side, mix(0.02, 0.35, t), mix(0.05, -0.95, t), lift + 0.006);
                let back = scalp(0.55 * side, mix(-0.55, -0.05, t), -0.95, lift + 0.003);
                let end = nape
                    + vec3(
                        0.016 * side * (1.0 - t) + 0.004 * jitter(n, 2.0),
                        0.004 + 0.012 * t,
                        0.006 - 0.004 * layer as f32,
                    );
                let width = mix(0.0135, 0.0175, random(vec3(n as f32, 5.0, 1.0)));
                all.push(strand(
                    vec![start, high, wide, back, end],
                    width,
                    0.0042,
                    n as f32,
                    0.9,
                ));
            }
        }
    }
    // The middle of the back, from the crown down to the braid.
    for i in 0..30 {
        let row = (i / 15) as f32;
        let a = ((i % 15) as f32 + 0.5 * row) / 14.0 * 2.0 - 1.0;
        let lift = 0.008 + 0.004 * row;
        let start = scalp(
            0.10 * a + 0.03,
            0.97,
            -0.28 - 0.14 * (1.0 - a.abs()),
            lift - 0.013,
        );
        let high = scalp(0.50 * a, 0.72, -0.72, lift + 0.005);
        let low = scalp(0.58 * a, 0.02, -0.98, lift + 0.005);
        let end = nape + vec3(0.014 * a, 0.006, -0.002);
        all.push(strand(
            vec![start, high, low, end],
            0.0135,
            0.0040,
            250.0 + i as f32,
            0.92,
        ));
    }
    // The fringe falls to one side and leaves the eyes free.
    let fringe: [(f32, f32, f32, f32, f32); 13] = [
        // (start x, how far it goes to the side, how low, width)
        (0.30, 0.078, -0.030, 0.0120, 0.010),
        (0.28, 0.066, 0.004, 0.0125, 0.013),
        (0.24, -0.012, 0.020, 0.0115, 0.016),
        (0.20, -0.030, 0.012, 0.0130, 0.017),
        (0.16, -0.046, 0.004, 0.0135, 0.016),
        (0.12, -0.060, -0.010, 0.0135, 0.013),
        (0.10, -0.072, -0.030, 0.0130, 0.010),
        (0.27, 0.050, 0.022, 0.0100, 0.017),
        (0.26, 0.036, 0.040, 0.0110, 0.014),
        (0.25, 0.018, 0.048, 0.0115, 0.013),
        (0.22, 0.002, 0.040, 0.0120, 0.014),
        (0.14, -0.054, 0.014, 0.0120, 0.019),
        (0.18, -0.038, 0.026, 0.0110, 0.020),
    ];
    for (i, (x, end, low, width, out)) in fringe.into_iter().enumerate() {
        let start = scalp(x, 0.84, 0.52, 0.001);
        let over = scalp(x * 0.5 + end * 4.5, 0.62, 0.86, 0.017);
        let z = front(end.clamp(-0.06, 0.06), low.max(-0.03))
            - if end.abs() > 0.065 { 0.020 } else { 0.0 };
        let fall = vec3(end * 0.86, mix(0.075, low, 0.55), z + out - 0.002);
        let tip = vec3(end, low, z + out * 0.45);
        all.push(strand(
            vec![start, over, fall, tip],
            width,
            0.0036,
            300.0 + i as f32,
            0.55,
        ));
    }
    // Long locks in front of the ears.
    for side in [1.0f32, -1.0] {
        for (i, (dx, dz, low, width)) in [
            (0.0, 0.0, -0.128, 0.0115),
            (0.006, -0.012, -0.100, 0.0115),
            (-0.007, 0.010, -0.082, 0.0085),
        ]
        .into_iter()
        .enumerate()
        {
            let start = scalp(0.45 * side + 0.12, 0.80, 0.42, 0.009);
            let high = scalp(0.93 * side, 0.42, 0.50, 0.013);
            let cheek = vec3((0.0745 + dx) * side, -0.030, 0.030 + dz);
            let bend = vec3((0.0690 + dx) * side, low * 0.72, 0.040 + dz);
            let tip = vec3((0.0590 + dx) * side, low, 0.050 + dz);
            all.push(strand(
                vec![start, high, cheek, bend, tip],
                width,
                0.0042,
                400.0 + i as f32 * side,
                0.5,
            ));
        }
    }
    // Thin loose hairs, so that the outline isn't too clean.
    for i in 0..26 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = random(vec3(i as f32, 8.0, 2.0));
        let b = random(vec3(i as f32, 4.0, 9.0));
        let start = scalp(0.2 + 0.3 * side * a, 0.9, mix(0.5, -0.6, b), 0.010);
        let mid = scalp(side, mix(0.9, 0.3, a), mix(0.5, -0.8, b), 0.022);
        let end = scalp(
            side,
            mix(0.1, -0.35, a),
            mix(0.35, -1.0, b),
            mix(0.016, 0.034, a),
        );
        all.push(strand(
            vec![start, mid, end],
            0.0011,
            0.0009,
            500.0 + i as f32,
            0.3,
        ));
    }
    all
}

/// The long braid on her back, which the player sees all the time.
pub fn braid_path() -> Vec<Vec3> {
    vec![
        HEAD + vec3(0.0, -0.058, -0.100),
        vec3(0.0, 1.495, -0.118),
        vec3(0.004, 1.420, -0.137),
        vec3(0.012, 1.320, -0.152),
        vec3(0.018, 1.220, -0.155),
        vec3(0.020, 1.120, -0.150),
        vec3(0.018, 1.030, -0.146),
    ]
}

pub fn braid() -> Vec<Mesh> {
    let mut all = Vec::new();
    let path = braid_path();
    let knots = 7.5;
    for s in 0..3 {
        for fiber in 0..3 {
            let path = path.clone();
            let size = |t: f32| mix(0.0205, 0.0125, t);
            let off = (fiber as f32 - 1.0) * 0.34;
            let way = move |t: f32| {
                let phase = t * knots * TAU / 1.5 + s as f32 * TAU / 3.0 + off * 0.5;
                curve(&path, t * 0.93)
                    + vec3(
                        phase.sin() * size(t) * 0.92,
                        0.0,
                        (phase * 2.0).sin() * size(t) * 0.52 - off.abs() * 0.002,
                    )
            };
            all.push(lock(
                "hair",
                way,
                |_| Vec3::NEG_Z,
                move |t| (size(t) * mix(0.62, 0.50, off.abs()), size(t) * 0.52),
                (10, 190),
                move |u, v| hair_color(u, 0.3 + 0.3 * v, 600.0 + s as f32 * 3.0 + fiber as f32),
            ));
        }
    }
    let end = curve(&path, 0.93);
    for i in 0..11 {
        let a = i as f32 * 2.4;
        let r = 0.010 * (i as f32 / 11.0).sqrt();
        let start = end + vec3(a.cos() * r * 0.6, 0.004, a.sin() * r * 0.6);
        let tip = end
            + vec3(
                a.cos() * r * 1.7,
                -0.085 - 0.02 * random(vec3(a, 0.0, 0.0)),
                a.sin() * r * 1.5 - 0.004,
            );
        let mid = (start + tip) / 2.0 + vec3(a.cos(), 0.0, a.sin()) * 0.010;
        all.push(lock(
            "hair",
            move |t| curve(&[start, mid, tip], t),
            move |_| vec3(a.cos(), 0.0, a.sin() - 0.2),
            |t| {
                (
                    0.0075 * (1.0 - step(0.3, 1.0, t)) + 0.0002,
                    0.0035 * (1.0 - t) + 0.0002,
                )
            },
            (8, 16),
            move |u, v| hair_color(u, 0.6 + 0.4 * v, 700.0 + a),
        ));
    }
    let band = move |p: Vec3| {
        let tube = rod(
            p,
            end + vec3(0.0, 0.013, 0.0),
            end - vec3(0.0, 0.013, 0.0),
            0.0135,
            0.002,
        );
        let ribs = ring(p, end + vec3(0.0, 0.011, 0.0), Vec3::Y, 0.0135, 0.0022).min(ring(
            p,
            end - vec3(0.0, 0.011, 0.0),
            Vec3::Y,
            0.0135,
            0.0022,
        ));
        melt(tube, ribs, 0.002)
    };
    all.push(skin(
        "brass",
        &band,
        end - 0.024,
        end + 0.024,
        0.0013,
        &|_, _| rgb(0xc8923a),
    ));
    all
}

pub fn head() -> Vec<Mesh> {
    let mut all = vec![skin(
        "skin",
        &skin_shape,
        HEAD - vec3(0.105, 0.215, 0.13),
        HEAD + vec3(0.105, 0.14, 0.12),
        0.0012,
        &skin_paint,
    )];
    all.extend(eyes());
    all.extend(hair());
    all
}

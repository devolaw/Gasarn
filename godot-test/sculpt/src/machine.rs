//! The rifle that Maren carries, and the Bellcrab: a diving bell that walked out of the sea.
use crate::model::*;
use crate::shape::*;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

type Part = (Mesh, Vec<String>);

/// Turns a place around an axis into the first of `n` equal slices, so that rivets are made once.
fn slice(p: Vec3, n: f32) -> Vec3 {
    let wide = TAU / n;
    let a = p.z.atan2(p.x);
    let b = (a + wide / 2.0).rem_euclid(wide) - wide / 2.0;
    let r = (p.x * p.x + p.z * p.z).sqrt();
    vec3(r * b.cos(), p.y, r * b.sin())
}

pub fn rifle() -> Vec<Mesh> {
    let wood = |p: Vec3| {
        let butt = boxy(
            turn(7.0, 0.0, 0.0) * (p - vec3(0.0, 0.008, -0.235)),
            Vec3::ZERO,
            vec3(0.019, 0.055, 0.095),
            0.016,
        );
        let neck = cone(
            p,
            vec3(0.0, 0.034, -0.04),
            vec3(0.0, 0.022, -0.17),
            0.021,
            0.024,
        );
        let hollow = ellipsoid(p, vec3(0.0, -0.030, -0.160), vec3(0.05, 0.035, 0.062));
        let stock = carve(melt(butt, neck, 0.04), hollow, 0.02);
        let grip = cone(
            p,
            vec3(0.0, 0.010, -0.006),
            vec3(0.0, -0.082, -0.036),
            0.0185,
            0.0205,
        );
        let fore = boxy(p, vec3(0.0, 0.022, 0.285), vec3(0.023, 0.021, 0.095), 0.016)
            + ((p.z * 330.0).sin() * 0.5 + 0.5).powi(3) * 0.0016;
        melt(stock, grip, 0.02).min(fore)
    };
    let steel =
        |p: Vec3| {
            let body = boxy(
                p,
                vec3(0.0, 0.047, 0.085),
                vec3(0.0215, 0.034, 0.125),
                0.007,
            );
            let cut = boxy(
                p,
                vec3(0.024, 0.052, 0.10),
                vec3(0.008, 0.014, 0.055),
                0.003,
            );
            let rail = boxy(p, vec3(0.0, 0.086, 0.09), vec3(0.010, 0.007, 0.115), 0.002)
                + if (p.z * 62.0).rem_euclid(1.0) < 0.5 {
                    0.0022
                } else {
                    0.0
                };
            let barrel = rod(
                p,
                vec3(0.0, 0.052, 0.19),
                vec3(0.0, 0.052, 0.60),
                0.0145,
                0.002,
            );
            let low = rod(
                p,
                vec3(0.0, 0.024, 0.37),
                vec3(0.0, 0.024, 0.50),
                0.0075,
                0.002,
            );
            let muzzle = rod(
                p,
                vec3(0.0, 0.052, 0.715),
                vec3(0.0, 0.052, 0.775),
                0.0235,
                0.003,
            );
            let bore = rod(
                p,
                vec3(0.0, 0.052, 0.73),
                vec3(0.0, 0.052, 0.80),
                0.0145,
                0.001,
            );
            let guard = ring(
                p * vec3(1.0, 1.0, 0.72),
                vec3(0.0, 0.002, 0.026),
                Vec3::X,
                0.021,
                0.0028,
            );
            let trigger = cone(
                p,
                vec3(0.0, 0.016, 0.034),
                vec3(0.0, -0.008, 0.040),
                0.0034,
                0.0026,
            );
            let plate = boxy(
                turn(7.0, 0.0, 0.0) * (p - vec3(0.0, 0.019, -0.333)),
                Vec3::ZERO,
                vec3(0.020, 0.058, 0.007),
                0.005,
            );
            let bolt = cone(
                p,
                vec3(0.02, 0.060, 0.035),
                vec3(0.052, 0.050, 0.030),
                0.0055,
                0.0045,
            )
            .min(sphere(p, vec3(0.055, 0.049, 0.030), 0.0088));
            let mount = boxy(p, vec3(0.0, 0.103, 0.045), vec3(0.008, 0.014, 0.010), 0.002).min(
                boxy(p, vec3(0.0, 0.103, 0.135), vec3(0.008, 0.014, 0.010), 0.002),
            );
            carve(body, cut, 0.002)
                .min(rail)
                .min(barrel)
                .min(low)
                .min(carve(muzzle, bore, 0.002))
                .min(guard)
                .min(trigger)
                .min(plate)
                .min(bolt)
                .min(mount)
        };
    let brass = |p: Vec3| {
        let jacket = rod(
            p,
            vec3(0.0, 0.052, 0.385),
            vec3(0.0, 0.052, 0.545),
            0.0235,
            0.003,
        ) + ((p.z * 290.0).sin() * 0.5 + 0.5).powf(0.6) * 0.0045;
        // The lens cage at the front.
        let back = rod(
            p,
            vec3(0.0, 0.052, 0.556),
            vec3(0.0, 0.052, 0.580),
            0.044,
            0.005,
        );
        let front = rod(
            p,
            vec3(0.0, 0.052, 0.690),
            vec3(0.0, 0.052, 0.716),
            0.044,
            0.005,
        );
        let q = p - vec3(0.0, 0.052, 0.0);
        let s = slice(vec3(q.x, q.z, q.y), 6.0);
        let bars = cone(
            s,
            vec3(0.038, 0.57, 0.0),
            vec3(0.038, 0.70, 0.0),
            0.0042,
            0.0042,
        );
        let bolts = sphere(
            slice(vec3(q.x, q.z, q.y), 12.0),
            vec3(0.033, 0.717, 0.0),
            0.0036,
        );
        let scope = rod(
            p,
            vec3(0.0, 0.126, 0.0),
            vec3(0.0, 0.126, 0.175),
            0.0165,
            0.003,
        )
        .min(rod(
            p,
            vec3(0.0, 0.126, 0.150),
            vec3(0.0, 0.126, 0.195),
            0.0220,
            0.004,
        ))
        .min(rod(
            p,
            vec3(0.0, 0.126, -0.015),
            vec3(0.0, 0.126, 0.015),
            0.0200,
            0.004,
        ));
        let scope = carve(
            scope,
            rod(
                p,
                vec3(0.0, 0.126, 0.180),
                vec3(0.0, 0.126, 0.22),
                0.0175,
                0.001,
            )
            .min(rod(
                p,
                vec3(0.0, 0.126, -0.03),
                vec3(0.0, 0.126, -0.006),
                0.0155,
                0.001,
            )),
            0.001,
        );
        let wheel = rod(
            slice(p - vec3(0.0, 0.0, 0.085), 1.0) + vec3(0.0, 0.0, 0.085),
            vec3(0.0, 0.140, 0.085),
            vec3(0.0, 0.158, 0.085),
            0.0100,
            0.002,
        );
        let caps = rod(
            p,
            vec3(-0.036, 0.046, 0.015),
            vec3(-0.036, 0.046, 0.030),
            0.0150,
            0.003,
        )
        .min(rod(
            p,
            vec3(-0.036, 0.046, 0.145),
            vec3(-0.036, 0.046, 0.160),
            0.0150,
            0.003,
        ));
        let inlay = cone(
            vec3(p.x.abs(), p.y, p.z),
            vec3(0.0205, 0.045, -0.19),
            vec3(0.0185, -0.020, -0.27),
            0.0026,
            0.0026,
        );
        jacket
            .min(back)
            .min(front)
            .min(bars)
            .min(bolts)
            .min(scope)
            .min(wheel)
            .min(caps)
            .min(inlay)
    };
    let glow = |p: Vec3| {
        let r = vec3(p.x, p.y - 0.052, 0.0).length();
        let lens = rod(
            p,
            vec3(0.0, 0.052, 0.585),
            vec3(0.0, 0.052, 0.688),
            0.029 + 0.0022 * (p.z * 420.0).sin(),
            0.006,
        );
        let fuel = rod(
            p,
            vec3(-0.036, 0.046, 0.028),
            vec3(-0.036, 0.046, 0.148),
            0.0120,
            0.004,
        );
        let _ = r;
        lens.min(fuel)
    };
    let (low, high) = (vec3(-0.07, -0.12, -0.36), vec3(0.08, 0.18, 0.80));
    let all = |p: Vec3| wood(p).min(steel(p)).min(brass(p));
    let grain = |p: Vec3, _: Vec3| {
        let rings = ((p.y * 210.0 + p.x * 90.0 + clouds(p * vec3(20.0, 20.0, 4.0)) * 11.0).sin()
            * 0.5
            + 0.5)
            .powi(2);
        blend(rgb(0x5a2e16), rgb(0x2c140a), rings)
    };
    let worn = |p: Vec3, _: Vec3| blend(rgb(0x59626c), rgb(0x23282e), clouds(p * 30.0));
    let old = |p: Vec3, _: Vec3| {
        blend(
            rgb(0xc9953c),
            rgb(0x5b431f),
            0.8 * step(0.48, 0.75, clouds(p * 42.0)),
        )
    };
    let mut parts = vec![
        skin("wood", &wood, low, high, 0.0018, &grain).lighter(0.00025),
        skin("steel", &steel, low, high, 0.0013, &worn).lighter(0.0002),
        skin("brass", &brass, low, high, 0.0012, &old).lighter(0.0002),
    ];
    for part in &mut parts {
        part.bake(&all, 0.03);
    }
    parts.push(skin("glow", &glow, low, high, 0.0018, &|_, _| rgb(0xffa52e)).lighter(0.0003));
    parts
}

const BELL: Vec3 = vec3(0.0, 1.45, 0.0);

/// The four legs: where they start, bend and stand.
fn leg(i: usize) -> [Vec3; 4] {
    let (x, z) = [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)][i];
    let far = if z > 0.0 { 0.85 } else { 1.0 };
    [
        vec3(0.52 * x, 1.08, 0.36 * z),
        vec3(1.02 * x, 1.62, 0.74 * z * far),
        vec3(1.34 * x, 0.72, 1.06 * z * far),
        vec3(1.42 * x, 0.03, 1.20 * z * far),
    ]
}

const ARM: [Vec3; 3] = [
    vec3(-0.56, 1.28, 0.34),
    vec3(-0.94, 1.12, 0.78),
    vec3(-0.78, 1.22, 1.42),
];
const CLAW: [Vec3; 3] = [
    vec3(0.56, 1.24, 0.36),
    vec3(0.98, 1.02, 0.80),
    vec3(0.72, 0.90, 1.30),
];

pub fn crab_bones() -> Vec<Bone> {
    let mut all = vec![Bone {
        name: "body".into(),
        parent: None,
        at: vec3(0.0, 1.1, 0.0),
        end: vec3(0.0, 1.9, 0.0),
    }];
    let mut chain = |name: &str, points: &[Vec3]| {
        let mut parent = 0;
        for (i, pair) in points.windows(2).enumerate() {
            all.push(Bone {
                name: format!("{name}_{i}"),
                parent: Some(parent),
                at: pair[0],
                end: pair[1],
            });
            parent = all.len() - 1;
        }
    };
    for i in 0..4 {
        chain(&format!("leg{i}"), &leg(i));
    }
    chain("gun", &ARM);
    chain("claw", &CLAW);
    all
}

fn bell(p: Vec3) -> f32 {
    let q = p - BELL;
    let dent = 0.05 * step(0.35, 0.0, q.distance(vec3(-0.45, 0.30, 0.42)))
        + (clouds(p * 2.6) - 0.5) * 0.008;
    let dome = ellipsoid(q, vec3(0.0, 0.06, 0.0), vec3(0.66, 0.68, 0.64));
    let wall = rod(q, vec3(0.0, -0.46, 0.0), vec3(0.0, 0.06, 0.0), 0.655, 0.04);
    melt(dome, wall, 0.10) + dent
}

fn hull(p: Vec3) -> f32 {
    let q = p - BELL;
    let mut d = bell(p);
    for (y, r) in [(-0.44, 0.665), (-0.16, 0.660), (0.30, 0.625)] {
        let flat = vec3(q.x, 0.0, q.z).length();
        let band = glam::vec2((flat - r).abs() - 0.030, (q.y - y).abs() - 0.042).max_element();
        d = melt(d, band, 0.012);
        let s = slice(q, 22.0);
        d = melt(d, sphere(s, vec3(r + 0.030, y, 0.0), 0.0175), 0.006);
    }
    for i in 0..4 {
        // Standing ribs over the dome.
        let a = i as f32 * TAU / 8.0 + TAU / 16.0;
        let side = (q.x * a.sin() - q.z * a.cos()).abs();
        d = melt(
            d,
            both((bell(p) - 0.006).abs() - 0.016, side - 0.026, 0.006).max(0.28 - q.y),
            0.010,
        );
    }
    let crown = rod(q, vec3(0.0, 0.70, 0.0), vec3(0.0, 0.82, 0.0), 0.16, 0.02).min(ring(
        q,
        vec3(0.0, 0.94, 0.0),
        Vec3::Z,
        0.105,
        0.028,
    ));
    d = melt(d, crown, 0.02);
    // The place of the big eye, and two small windows.
    for (at, r) in [
        (vec3(0.0, 0.07, 0.60), 0.285),
        (vec3(0.56, 0.12, 0.22), 0.12),
        (vec3(-0.56, 0.12, 0.22), 0.12),
    ] {
        let n = vec3(at.x, 0.0, at.z).normalize();
        let tube = rod(q, at - n * 0.12, at + n * 0.075, r, 0.015);
        let bore = rod(q, at - n * 0.005, at + n * 0.20, r * 0.76, 0.01);
        d = carve(melt(d, tube, 0.03), bore, 0.008);
        let side = n.cross(Vec3::Y);
        let local = q - at;
        let flat = vec3(local.dot(side), local.dot(n), local.y);
        d = melt(
            d,
            sphere(
                slice(flat, if r > 0.2 { 12.0 } else { 6.0 }),
                vec3(r * 0.88, 0.078, 0.0),
                r * 0.055 + 0.005,
            ),
            0.004,
        );
    }
    for (a, b) in [
        ((-0.24, -0.02), (0.24, -0.02)),
        ((-0.24, 0.16), (0.24, 0.16)),
        ((-0.09, -0.17), (-0.09, 0.31)),
        ((0.09, -0.17), (0.09, 0.31)),
    ] {
        d = melt(
            d,
            cone(
                q,
                vec3(a.0, a.1, 0.655),
                vec3(b.0, b.1, 0.655),
                0.0135,
                0.0135,
            ),
            0.006,
        );
    }
    // Sockets for the legs and arms.
    for i in 0..4 {
        d = melt(d, sphere(p, leg(i)[0], 0.155), 0.04);
    }
    melt(
        d,
        sphere(p, ARM[0], 0.135).min(sphere(p, CLAW[0], 0.135)),
        0.04,
    )
}

fn limb(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let along = (p - a).dot((b - a).normalize()) / a.distance(b);
    let armour = cone(p, a.lerp(b, 0.16), a.lerp(b, 0.84), r1, r2);
    let plates = armour + 0.012 * step(0.09, 0.0, ((along * 3.0).fract() - 0.5).abs());
    plates.min(rod(p, a, b, r2 * 0.62, 0.01))
}

fn knob(p: Vec3, at: Vec3, axis: Vec3, r: f32) -> f32 {
    let drum = rod(p, at - axis * r * 0.95, at + axis * r * 0.95, r, r * 0.2);
    melt(
        drum,
        rod(
            p,
            at - axis * r * 1.12,
            at + axis * r * 1.12,
            r * 0.45,
            0.01,
        ),
        0.01,
    )
}

fn leg_shape(p: Vec3, i: usize) -> f32 {
    let [a, b, c, d] = leg(i);
    let axis = (b - a).cross(c - b).normalize();
    let upper = limb(p, a, b, 0.115, 0.095);
    let middle = limb(p, b, c, 0.108, 0.070);
    let spike = cone(p, c, d, 0.066, 0.014).min(ring(
        p,
        c.lerp(d, 0.35),
        (d - c).normalize(),
        0.050,
        0.014,
    ));
    let fin = ellipsoid(
        p,
        b + vec3(b.x.signum() * 0.05, 0.10, 0.0),
        vec3(0.10, 0.13, 0.05),
    );
    melt(
        upper.min(middle).min(spike),
        knob(p, b, axis, 0.118).min(knob(p, c, axis, 0.080)),
        0.012,
    )
    .min(fin)
}

fn gun(p: Vec3) -> f32 {
    let [a, b, c] = ARM;
    let dir = (c - b).normalize();
    let upper = limb(p, a, b, 0.095, 0.080);
    let drum = rod(p, b - dir * 0.16, b + dir * 0.24, 0.150, 0.03);
    let pipe = rod(p, b + dir * 0.2, c + dir * 0.10, 0.082, 0.01);
    let mouth = rod(p, c - dir * 0.02, c + dir * 0.16, 0.118, 0.015);
    let bore = rod(p, c, c + dir * 0.3, 0.064, 0.004);
    let mut d = melt(drum, pipe, 0.03).min(mouth);
    for t in [0.36, 0.46, 0.56] {
        d = melt(
            d,
            ring(p, b.lerp(c, t) + dir * 0.05, dir, 0.092, 0.018),
            0.01,
        );
    }
    carve(d, bore, 0.006).min(upper) - (clouds(p * 9.0) - 0.5) * 0.008
}

fn claw(p: Vec3) -> f32 {
    let [a, b, c] = CLAW;
    let arm = limb(p, a, b, 0.095, 0.085)
        .min(limb(p, b, c, 0.105, 0.095))
        .min(knob(p, b, vec3(0.3, 1.0, 0.0).normalize(), 0.110));
    let palm = ellipsoid(p, c + vec3(-0.01, 0.0, 0.05), vec3(0.15, 0.13, 0.19));
    let mut d = melt(arm, palm, 0.05);
    for (side, up) in [(1.0, 0.10), (-1.0, -0.04)] {
        let path = [
            vec3(0.07 * side, up * 0.4, 0.16),
            vec3(0.20 * side, up, 0.36),
            vec3(0.17 * side, up, 0.56),
            vec3(0.03 * side, up * 0.5, 0.70),
        ];
        for k in 0..10 {
            let (t, u) = (k as f32 / 10.0, (k + 1) as f32 / 10.0);
            d = melt(
                d,
                cone(
                    p,
                    c + curve(&path, t),
                    c + curve(&path, u),
                    mix(0.085, 0.016, t),
                    mix(0.085, 0.016, u),
                ),
                0.02,
            );
        }
    }
    d - (clouds(p * 8.0) - 0.5) * 0.012
}

pub fn crab() -> Vec<Part> {
    let mut all: Vec<Part> = Vec::new();
    let whole = |p: Vec3| {
        (0..4).fold(hull(p).min(gun(p)).min(claw(p)), |d, i| {
            d.min(leg_shape(p, i))
        })
    };
    // Clear colours, each for one kind of part: sea green plates, brass rings and joints, dark frames.
    // Rust runs down from the rings in streaks with clean edges, and weed sits on top.
    let paint = |p: Vec3, n: Vec3| {
        let q = p - BELL;
        let flat = vec3(q.x, 0.0, q.z).length();
        let mut c = 0x3f8f8f;
        if flat < 0.80 && q.y < 1.1 && q.y > -0.60 {
            let ring = [-0.44f32, -0.16, 0.30]
                .iter()
                .any(|y| (q.y - y).abs() < 0.044);
            let eye = q.z > 0.50 && vec3(q.x, q.y - 0.07, 0.0).length() < 0.30;
            let small = vec3(q.x.abs() - 0.56, q.y - 0.12, q.z - 0.22).length() < 0.155;
            if eye || small || q.y > 0.68 {
                c = 0xd59a45;
            } else if ring && flat > 0.60 {
                c = 0xc4813a;
            } else if bell(p) > 0.010 && q.y > 0.28 {
                c = 0x2b4b66;
            } else if q.y > 0.34 && q.y < 0.40 || q.y < -0.20 && q.y > -0.25 {
                c = 0xe9dcc0; // A painted stripe.
            } else if q.y < -0.16 {
                c = 0x33737c;
            }
            let a = q.x.atan2(q.z) * 9.0;
            let long = 0.06 + 0.20 * random(vec3(a.floor(), 3.0, 1.0));
            let thin = ((a.fract() + 1.0).fract() - 0.5).abs();
            for top in [-0.20f32, 0.26] {
                let t = (top - q.y) / long;
                if (0.0..1.0).contains(&t) && thin < 0.16 * (1.0 - t) && !eye && !small {
                    c = 0xa04f2c;
                }
            }
        } else {
            let joint = (0..4)
                .flat_map(leg)
                .chain(ARM)
                .chain(CLAW)
                .map(|at| p.distance(at))
                .fold(f32::MAX, f32::min);
            if joint < 0.15 {
                c = 0xd08e3e;
            } else if p.y < 0.35 {
                c = 0x2b4058;
            } else if joint < 0.20 {
                c = 0xe9dcc0;
            } else if clouds(p * 5.0) > 0.62 {
                c = 0xa04f2c;
            }
        }
        if clouds(p * 5.0 + 20.0) + 0.20 * step(0.3, 0.9, n.y) > 0.74 {
            c = 0x6f9440;
        }
        rgb(c)
    };
    let name = |s: &str| vec![s.to_string()];
    all.push((
        skin(
            "rust",
            &hull,
            vec3(-0.85, 0.85, -0.85),
            vec3(0.85, 2.60, 0.90),
            0.0125,
            &paint,
        ),
        name("body"),
    ));
    for i in 0..4 {
        let points = leg(i);
        let (low, high) = points
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let bones = (0..3).map(|k| format!("leg{i}_{k}")).collect();
        all.push((
            skin(
                "rust",
                &move |p| leg_shape(p, i),
                low - 0.22,
                high + 0.22,
                0.011,
                &paint,
            ),
            bones,
        ));
    }
    all.push((
        skin(
            "rust",
            &gun,
            vec3(-1.25, 0.85, 0.15),
            vec3(-0.35, 1.55, 1.72),
            0.010,
            &paint,
        ),
        vec!["gun_0".into(), "gun_1".into()],
    ));
    all.push((
        skin(
            "rust",
            &claw,
            vec3(0.35, 0.6, 0.15),
            vec3(1.25, 1.45, 2.15),
            0.010,
            &paint,
        ),
        vec!["claw_0".into(), "claw_1".into()],
    ));
    // Barnacles sit where the sea left them.
    for i in 0..230 {
        let r = |k: f32| random(vec3(i as f32, k, 7.7));
        let a = r(1.0) * TAU;
        let dir = vec3(a.cos(), mix(-0.7, 0.9, r(2.0) * r(5.0)), a.sin()).normalize();
        if clouds(dir * 3.0 + 3.0) < 0.52 || (dir.z > 0.72 && dir.y.abs() < 0.5) {
            continue;
        }
        let mut at = BELL + dir * 1.3;
        for _ in 0..60 {
            at -= dir * hull(at) * 0.6;
        }
        let n = slope(&hull, at, 0.02);
        let size = mix(0.016, 0.045, r(3.0) * r(4.0));
        let shape = move |p: Vec3| {
            let cup = cone(p, at - n * 0.01, at + n * size * 1.1, size, size * 0.55);
            let angle = (p - at).cross(n).length() * 260.0;
            carve(cup, sphere(p, at + n * size * 1.75, size * 0.52), 0.004) + 0.0012 * angle.sin()
        };
        let box_size = Vec3::splat(size * 2.3);
        all.push((
            skin(
                "stone",
                &shape,
                at - box_size,
                at + box_size,
                size * 0.16,
                &move |p, _| {
                    blend(
                        rgb(0xe6dcc6),
                        rgb(0xa8a08e),
                        step(0.5, 0.52, clouds(p * 50.0)),
                    )
                },
            ),
            name("body"),
        ));
    }
    // Hanging weed.
    for i in 0..46 {
        let r = |k: f32| random(vec3(i as f32, k, 1.9));
        let a = r(1.0) * TAU;
        let start = BELL + vec3(a.cos() * 0.64, mix(-0.42, -0.10, r(2.0)), a.sin() * 0.62);
        let out = vec3(a.cos(), 0.0, a.sin());
        if out.z > 0.8 {
            continue;
        }
        let long = mix(0.25, 0.75, r(3.0));
        let wave = r(4.0) * TAU;
        let path = move |t: f32| {
            start
                + out * 0.07 * (t * 2.0).min(1.0)
                + vec3(
                    (t * 7.0 + wave).sin() * 0.03 * t,
                    -long * t,
                    (t * 6.0 + wave * 2.0).cos() * 0.03 * t,
                )
        };
        let ribbon = lock(
            "weed",
            path,
            move |_| out,
            |t| {
                (
                    0.022 * (1.0 - t).sqrt() * (1.0 + 0.3 * (t * 40.0).sin()) + 0.001,
                    0.0025,
                )
            },
            (6, 26),
            move |_, v| blend(rgb(0x3f6b2c), rgb(0x9dbb4a), v),
        );
        all.push((ribbon, name("body")));
    }
    for (mesh, _) in &mut all {
        mesh.bake(&whole, 0.28);
    }
    // The eye burns behind its window.
    let eye = |p: Vec3| {
        ellipsoid(p, BELL + vec3(0.0, 0.07, 0.545), vec3(0.225, 0.225, 0.085)).min(
            [1.0f32, -1.0].iter().fold(9.0f32, |d, s| {
                d.min(ellipsoid(
                    p,
                    BELL + vec3(0.545 * s, 0.12, 0.215),
                    Vec3::splat(0.092),
                ))
            }),
        )
    };
    let mut lamp = skin(
        "furnace",
        &eye,
        BELL - vec3(0.7, 0.3, 0.1),
        BELL + vec3(0.7, 0.4, 0.8),
        0.012,
        &|_, _| rgb(0xff4a14),
    );
    for (uv, p) in lamp.uvs.iter_mut().zip(&lamp.points) {
        *uv = glam::vec2(p.x - BELL.x, p.y - BELL.y - 0.07) / 0.2;
    }
    all.push((lamp, name("body")));
    all
}

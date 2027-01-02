//! More machines from the sea, and the weapons of Berit and Ione.
//! All weapons have the grip and the fore end of the rifle in the same places, so the same pose holds each.
use crate::model::*;
use crate::shape::*;
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

type Part = (Mesh, Vec<String>);

/// Turns a place around the z axis into the first of `n` equal slices.
fn spokes(p: Vec3, n: f32) -> Vec3 {
    let wide = TAU / n;
    let a = (p.y.atan2(p.x) + wide / 2.0).rem_euclid(wide) - wide / 2.0;
    let r = p.truncate().length();
    vec3(r * a.cos(), r * a.sin(), p.z)
}

fn grip(p: Vec3) -> f32 {
    cone(
        p,
        vec3(0.0, 0.010, -0.006),
        vec3(0.0, -0.082, -0.036),
        0.0185,
        0.0205,
    )
}

fn fore(p: Vec3) -> f32 {
    boxy(p, vec3(0.0, 0.022, 0.285), vec3(0.023, 0.021, 0.095), 0.016)
        + ((p.z * 330.0).sin() * 0.5 + 0.5).powi(3) * 0.0016
}

fn trigger(p: Vec3) -> f32 {
    ring(
        p * vec3(1.0, 1.0, 0.72),
        vec3(0.0, 0.002, 0.026),
        Vec3::X,
        0.021,
        0.0028,
    )
    .min(cone(
        p,
        vec3(0.0, 0.016, 0.034),
        vec3(0.0, -0.008, 0.040),
        0.0034,
        0.0026,
    ))
}

fn weapon(parts: &[(&str, &Shape, u32, u32, f32)], low: Vec3, high: Vec3) -> Vec<Mesh> {
    let whole = |p: Vec3| parts.iter().fold(9.0f32, |d, part| d.min((part.1)(p)));
    parts
        .iter()
        .map(|(material, shape, light, dark, cell)| {
            let mut mesh = skin(material, shape, low, high, *cell, &|p, _| {
                blend(
                    rgb(*light),
                    rgb(*dark),
                    step(0.50, 0.56, clouds(p * vec3(24.0, 24.0, 9.0))),
                )
            })
            .lighter(0.0002);
            if *material != "glow" {
                mesh.bake(&whole, 0.03);
            }
            mesh
        })
        .collect()
}

/// Berit's harpoon mortar: a short, very thick barrel with a drum below it.
pub fn mortar() -> Vec<Mesh> {
    let axis = |z: f32| vec3(0.0, 0.090, z);
    let wood = |p: Vec3| {
        let butt = boxy(
            turn(7.0, 0.0, 0.0) * (p - vec3(0.0, 0.008, -0.235)),
            Vec3::ZERO,
            vec3(0.023, 0.060, 0.090),
            0.018,
        );
        let neck = cone(
            p,
            vec3(0.0, 0.034, -0.04),
            vec3(0.0, 0.022, -0.17),
            0.024,
            0.027,
        );
        melt(melt(butt, neck, 0.04), grip(p), 0.02).min(fore(p))
    };
    let steel = |p: Vec3| {
        let body = boxy(p, vec3(0.0, 0.066, 0.075), vec3(0.030, 0.052, 0.125), 0.010);
        let barrel = rod(p, axis(0.15), axis(0.60), 0.0440, 0.004);
        let bore = rod(p, axis(0.52), axis(0.80), 0.0360, 0.002);
        let drum = rod(
            p,
            vec3(-0.036, -0.030, 0.140),
            vec3(0.036, -0.030, 0.140),
            0.052,
            0.008,
        );
        let sight = boxy(p, vec3(0.0, 0.140, 0.040), vec3(0.016, 0.022, 0.006), 0.003);
        let hole = boxy(p, vec3(0.0, 0.146, 0.040), vec3(0.009, 0.011, 0.020), 0.002);
        let plate = boxy(
            turn(7.0, 0.0, 0.0) * (p - vec3(0.0, 0.019, -0.330)),
            Vec3::ZERO,
            vec3(0.024, 0.064, 0.010),
            0.006,
        );
        let vents = rod(
            spokes(p - axis(0.0), 8.0),
            vec3(0.044, 0.0, 0.26),
            vec3(0.044, 0.0, 0.40),
            0.0060,
            0.003,
        );
        carve(carve(body.min(barrel), bore, 0.002), vents, 0.002)
            .min(carve(sight, hole, 0.001))
            .min(drum)
            .min(plate)
            .min(trigger(p))
    };
    let brass = |p: Vec3| {
        let q = p - axis(0.0);
        let mut d = 9.0f32;
        for (a, b, r) in [
            (0.195, 0.225, 0.052),
            (0.440, 0.470, 0.052),
            (0.585, 0.650, 0.058),
        ] {
            d = d.min(rod(p, axis(a), axis(b), r, 0.005));
        }
        let bolts = sphere(spokes(q, 8.0), vec3(0.0575, 0.0, 0.617), 0.0070);
        let cap = rod(
            p,
            vec3(-0.042, -0.030, 0.140),
            vec3(0.042, -0.030, 0.140),
            0.022,
            0.004,
        );
        let d = d.min(bolts).min(cap);
        carve(d, rod(p, axis(0.52), axis(0.80), 0.0375, 0.002), 0.002)
    };
    let glow = |p: Vec3| {
        ring(p, axis(0.632), Vec3::Z, 0.0375, 0.0055).min(rod(
            p,
            vec3(-0.031, 0.075, 0.03),
            vec3(-0.031, 0.075, 0.13),
            0.0080,
            0.003,
        ))
    };
    weapon(
        &[
            ("wood", &wood, 0x54301c, 0x35190d, 0.0020),
            ("steel", &steel, 0x4d6a66, 0x2c3d40, 0.0017),
            ("brass", &brass, 0xd79a3c, 0x8a6128, 0.0015),
            ("glow", &glow, 0xff7a2a, 0xff9a3a, 0.0018),
        ],
        vec3(-0.08, -0.13, -0.36),
        vec3(0.08, 0.18, 0.68),
    )
}

/// Ione's arc lance: two thin rails with coils, and a spark that hangs between their tips.
pub fn lance() -> Vec<Mesh> {
    let axis = |z: f32| vec3(0.0, 0.055, z);
    let wood = |p: Vec3| {
        let frame = cone(
            p,
            vec3(0.0, 0.040, -0.03),
            vec3(0.0, 0.050, -0.30),
            0.0150,
            0.0120,
        );
        let low = cone(
            p,
            vec3(0.0, 0.048, -0.30),
            vec3(0.0, -0.045, -0.325),
            0.0120,
            0.0130,
        );
        let strut = cone(
            p,
            vec3(0.0, -0.045, -0.325),
            vec3(0.0, 0.025, -0.06),
            0.0125,
            0.0095,
        );
        melt(melt(frame, low, 0.01), strut, 0.01)
            .min(melt(grip(p), frame, 0.02))
            .min(fore(p))
    };
    let steel = |p: Vec3| {
        let body = boxy(p, vec3(0.0, 0.050, 0.090), vec3(0.018, 0.030, 0.120), 0.010);
        let window = boxy(p, vec3(0.0, 0.055, 0.10), vec3(0.030, 0.012, 0.070), 0.006);
        // The rails bow outward and come close again at the tip.
        let q = vec3(p.x, (p.y - 0.055).abs(), p.z);
        let path = [
            vec3(0.0, 0.012, 0.18),
            vec3(0.0, 0.026, 0.34),
            vec3(0.0, 0.036, 0.60),
            vec3(0.0, 0.030, 0.80),
            vec3(0.0, 0.010, 0.90),
        ];
        let mut rails = 9.0f32;
        for k in 0..16 {
            let (t, u) = (k as f32 / 16.0, (k + 1) as f32 / 16.0);
            rails = rails.min(cone(
                q,
                curve(&path, t),
                curve(&path, u),
                mix(0.0100, 0.0036, t),
                mix(0.0100, 0.0036, u),
            ));
        }
        carve(body, window, 0.003).min(rails).min(trigger(p))
    };
    let brass = |p: Vec3| {
        let mut d = 9.0f32;
        for (z, r) in [(0.215, 0.022), (0.42, 0.034), (0.53, 0.039), (0.64, 0.041)] {
            d = d.min(ring(p, axis(z), Vec3::Z, r, 0.0055));
        }
        let scope = ring(p, vec3(0.0, 0.118, 0.045), Vec3::Z, 0.020, 0.0035).min(cone(
            p,
            vec3(0.0, 0.080, 0.045),
            vec3(0.0, 0.098, 0.045),
            0.0055,
            0.0045,
        ));
        d.min(scope)
    };
    let glow = |p: Vec3| {
        rod(
            p,
            axis(0.02),
            axis(0.62),
            0.0078 + 0.0020 * (p.z * 260.0).sin(),
            0.003,
        )
        .min(sphere(p, axis(0.845), 0.0135))
    };
    weapon(
        &[
            ("wood", &wood, 0xe2def0, 0xcfc8e6, 0.0018),
            ("steel", &steel, 0x5b4a86, 0x3d3160, 0.0013),
            ("brass", &brass, 0xe0aa4c, 0x9a7030, 0.0013),
            ("glow", &glow, 0xb878ff, 0xd0a0ff, 0.0015),
        ],
        vec3(-0.07, -0.12, -0.36),
        vec3(0.07, 0.16, 0.92),
    )
}

// ---- the Gull: a buoy that flies on two fans

const FAN: Vec3 = vec3(0.50, 0.06, -0.04);

pub fn gull_bones() -> Vec<Bone> {
    let bone = |name: &str, parent, at: Vec3| Bone {
        name: name.into(),
        parent,
        at,
        end: at + Vec3::Y * 0.1,
    };
    vec![
        bone("body", None, Vec3::ZERO),
        bone("fan_l", Some(0), FAN),
        bone("fan_r", Some(0), vec3(-FAN.x, FAN.y, FAN.z)),
    ]
}

pub fn gull() -> Vec<Part> {
    let name = |s: &str| vec![s.to_string()];
    let shell = |p: Vec3| {
        let round = ellipsoid(p, Vec3::ZERO, vec3(0.250, 0.235, 0.275));
        let tail = cone(
            p,
            vec3(0.0, 0.02, -0.18),
            vec3(0.0, 0.10, -0.52),
            0.120,
            0.030,
        );
        melt(round, tail, 0.06)
    };
    let hull = |p: Vec3| {
        let q = vec3(p.x.abs(), p.y, p.z);
        let mut d = shell(p);
        let band = both((shell(p) - 0.004).abs() - 0.014, p.y.abs() - 0.030, 0.006);
        d = melt(d, band, 0.006);
        let a = vec3(p.x, p.z, p.y);
        d = melt(
            d,
            sphere(spokes(a, 14.0), vec3(0.262, 0.0, 0.0), 0.014),
            0.004,
        );
        let eye = rod(
            p,
            vec3(0.0, 0.03, 0.20),
            vec3(0.0, 0.03, 0.305),
            0.130,
            0.012,
        );
        let bore = rod(
            p,
            vec3(0.0, 0.03, 0.27),
            vec3(0.0, 0.03, 0.40),
            0.098,
            0.006,
        );
        d = carve(melt(d, eye, 0.02), bore, 0.006);
        let arm = cone(q, vec3(0.18, 0.05, -0.03), FAN, 0.050, 0.034);
        d = melt(d, arm, 0.02);
        let hoop = (vec3(q.x - FAN.x, 0.0, q.z - FAN.z).length() - 0.215).abs() - 0.014;
        d = d.min(both(hoop, (q.y - FAN.y).abs() - 0.050, 0.008));
        let hub = rod(q, FAN - Vec3::Y * 0.06, FAN + Vec3::Y * 0.02, 0.034, 0.008);
        let stay = boxy(q, FAN - Vec3::Y * 0.035, vec3(0.012, 0.010, 0.210), 0.004);
        d = d.min(hub).min(stay);
        let fin = both(
            p.x.abs() - 0.012,
            (p - vec3(0.0, 0.16, -0.50)).length() - 0.16,
            0.004,
        )
        .max(-0.66 - p.z);
        d = d.min(fin);
        let gun = rod(
            q,
            vec3(0.085, -0.21, -0.02),
            vec3(0.085, -0.19, 0.34),
            0.030,
            0.006,
        );
        let gun = carve(
            gun,
            rod(
                q,
                vec3(0.085, -0.19, 0.28),
                vec3(0.085, -0.19, 0.50),
                0.018,
                0.002,
            ),
            0.003,
        );
        d.min(melt(
            gun,
            boxy(p, vec3(0.0, -0.20, 0.0), vec3(0.10, 0.04, 0.08), 0.02),
            0.02,
        ))
    };
    let paint = |p: Vec3, _: Vec3| {
        let q = vec3(p.x.abs(), p.y, p.z);
        let hoop = vec3(q.x - FAN.x, 0.0, q.z - FAN.z).length();
        rgb(if hoop > 0.18 && hoop < 0.26 && q.x > 0.25 {
            let a = ((p.z - FAN.z).atan2(q.x - FAN.x) / TAU * 8.0).rem_euclid(1.0);
            if a < 0.5 { 0xd8402e } else { 0xf0e6d0 }
        } else if p.z > 0.19 && vec3(p.x, p.y - 0.03, 0.0).length() < 0.145 {
            0xc08a3e
        } else if p.y.abs() < 0.033 && shell(p) < 0.03 {
            0x27333f
        } else if p.y < -0.13 || q.x > 0.28 {
            0x2c3a48
        } else if p.z < -0.40 || p.y > 0.15 {
            0xd8402e
        } else if clouds(p * 9.0) > 0.66 {
            0x8a4a30
        } else {
            0xe6dcc4
        })
    };
    let mut body = skin(
        "rust",
        &hull,
        vec3(-0.78, -0.30, -0.72),
        vec3(0.78, 0.36, 0.42),
        0.0068,
        &paint,
    );
    body.bake(&hull, 0.12);
    let mut all = vec![(body, name("body"))];
    let eye = |p: Vec3| ellipsoid(p, vec3(0.0, 0.03, 0.262), vec3(0.095, 0.095, 0.050));
    all.push((
        skin(
            "glow",
            &eye,
            vec3(-0.12, -0.10, 0.18),
            vec3(0.12, 0.16, 0.34),
            0.007,
            &|p, _| {
                let r = vec3(p.x, p.y - 0.03, 0.0).length();
                rgb(if r < 0.040 { 0xffd070 } else { 0xff3a12 })
            },
        ),
        name("body"),
    ));
    for (side, bone) in [(1.0, "fan_l"), (-1.0, "fan_r")] {
        let c = vec3(FAN.x * side, FAN.y + 0.010, FAN.z);
        let blades = move |p: Vec3| {
            let q = p - c;
            let s = spokes(vec3(q.x, q.z, q.y), 3.0);
            let lean = s.y * 0.35;
            boxy(
                vec3(s.x, s.y, s.z - lean),
                vec3(0.100, 0.0, 0.0),
                vec3(0.092, 0.030, 0.0045),
                0.004,
            )
            .min(sphere(q, Vec3::Y * 0.01, 0.032))
        };
        all.push((
            skin("steel", &blades, c - 0.24, c + 0.24, 0.006, &|_, _| {
                rgb(0x3c4650)
            }),
            name(bone),
        ));
    }
    all
}

// ---- the Shellback: a boiler on wheels behind a piece of a ship

const HINGE: Vec3 = vec3(0.0, 1.62, 0.66);
const WHEEL: Vec3 = vec3(0.62, 0.44, -0.10);

pub fn shellback_bones() -> Vec<Bone> {
    let bone = |name: &str, parent, at: Vec3| Bone {
        name: name.into(),
        parent,
        at,
        end: at + Vec3::Z * 0.1,
    };
    vec![
        bone("body", None, vec3(0.0, 0.8, 0.0)),
        bone("shield", Some(0), HINGE),
        bone("wheel_l", Some(0), WHEEL),
        bone("wheel_r", Some(0), vec3(-WHEEL.x, WHEEL.y, WHEEL.z)),
    ]
}

fn plating(p: Vec3) -> f32 {
    // A curved piece of a hull, a little broken at its upper edge.
    let bend = p.z - (0.86 - 0.34 * p.x * p.x - 0.10 * (p.y - 0.95).powi(2));
    let torn = 0.05 * clouds(vec3(p.x * 7.0, 2.0, 0.0)) + 0.03 * (p.x * 9.0).sin();
    let form = (p.x.abs() - 0.86 + 0.10 * (p.y - 0.95).powi(2))
        .max(p.y - 1.74 + torn)
        .max(0.20 - p.y);
    let mut d = both(bend.abs() - 0.034, form, 0.012);
    // Seams and rows of rivets.
    for y in [0.55f32, 1.02, 1.46] {
        d = melt(
            d,
            both((bend - 0.03).abs() - 0.020, (p.y - y).abs() - 0.045, 0.008).max(form),
            0.008,
        );
        let x = ((p.x + 0.05) * 10.0).rem_euclid(1.0) / 10.0 - 0.05;
        d = melt(
            d,
            vec3(x, p.y - y, bend - 0.050).length().max(form * 0.9) - 0.017,
            0.005,
        );
    }
    d
}

pub fn shellback() -> Vec<Part> {
    let name = |s: &str| vec![s.to_string()];
    let hull = |p: Vec3| {
        let q = vec3(p.x.abs(), p.y, p.z);
        let boiler = rod(
            p,
            vec3(0.0, 0.92, -0.72),
            vec3(0.0, 0.92, 0.36),
            0.440,
            0.10,
        );
        let mut d = boiler;
        for z in [-0.56f32, -0.14, 0.24] {
            d = melt(
                d,
                both(
                    (p.truncate().distance(glam::vec2(0.0, 0.92)) - 0.445).abs() - 0.026,
                    (p.z - z).abs() - 0.036,
                    0.008,
                ),
                0.010,
            );
        }
        let chimney = rod(
            q,
            vec3(0.20, 1.22, -0.50),
            vec3(0.23, 1.86, -0.60),
            0.075,
            0.012,
        );
        let lip = ring(
            q,
            vec3(0.23, 1.84, -0.597),
            vec3(0.03, 0.64, -0.10).normalize(),
            0.080,
            0.022,
        );
        d = melt(d, chimney.min(lip), 0.02);
        let axle = rod(
            q,
            vec3(0.0, WHEEL.y, WHEEL.z),
            vec3(0.72, WHEEL.y, WHEEL.z),
            0.070,
            0.01,
        );
        let frame = boxy(p, vec3(0.0, 0.50, -0.14), vec3(0.34, 0.12, 0.54), 0.03);
        d = d.min(axle).min(frame);
        let tail = rod(
            p,
            vec3(0.0, 0.17, -0.74),
            vec3(0.0, 0.17, -0.66),
            0.155,
            0.02,
        )
        .min(cone(
            p,
            vec3(0.0, 0.50, -0.55),
            vec3(0.0, 0.17, -0.70),
            0.060,
            0.050,
        ));
        d = d.min(tail);
        // The mouth of the gun, and the frame of the burning core around it.
        let gun = rod(p, vec3(0.0, 0.92, 0.30), vec3(0.0, 0.92, 0.70), 0.120, 0.02);
        let bore = rod(
            p,
            vec3(0.0, 0.92, 0.50),
            vec3(0.0, 0.92, 0.90),
            0.074,
            0.004,
        );
        let rim = ring(p, vec3(0.0, 0.92, 0.38), Vec3::Z, 0.335, 0.040);
        d = carve(d.min(gun), bore, 0.006).min(rim);
        for side in [1.0f32, -1.0] {
            d = d.min(cone(
                p,
                vec3(0.34 * side, 1.16, 0.15),
                vec3(0.30 * side, 1.62, 0.64),
                0.050,
                0.042,
            ));
        }
        d - (clouds(p * 5.0) - 0.5) * 0.010
    };
    let paint = |p: Vec3, _: Vec3| {
        let r = p.truncate().distance(glam::vec2(0.0, 0.92));
        rgb(
            if [-0.56f32, -0.14, 0.24]
                .iter()
                .any(|z| (p.z - z).abs() < 0.040)
                && r < 0.50
            {
                0xb07a38
            } else if p.y > 1.76 || p.z > 0.34 && r < 0.40 {
                0xa86f34
            } else if p.y < 0.62 {
                0x1f2c3a
            } else if p.z < -0.35 && clouds(p * 4.0) > 0.58 || clouds(p * 7.0) > 0.68 {
                0x7d3f2a
            } else {
                0x55405e
            },
        )
    };
    let mut body = skin(
        "rust",
        &hull,
        vec3(-0.80, 0.0, -0.95),
        vec3(0.80, 1.96, 0.76),
        0.0125,
        &paint,
    );
    body.bake(&hull, 0.20);
    let mut all = vec![(body, name("body"))];
    let core = |p: Vec3| {
        both(
            ring(p, vec3(0.0, 0.92, 0.37), Vec3::Z, 0.222, 0.066),
            -(p.z - 0.30),
            0.01,
        )
    };
    all.push((
        skin(
            "glow",
            &core,
            vec3(-0.34, 0.58, 0.26),
            vec3(0.34, 1.26, 0.48),
            0.011,
            &|p, _| {
                let a = ((p.y - 0.92).atan2(p.x) / TAU * 12.0).rem_euclid(1.0);
                rgb(if a < 0.18 { 0xff2a08 } else { 0xff8a1e })
            },
        ),
        name("body"),
    ));
    let mut shield = skin(
        "rust",
        &plating,
        vec3(-1.0, 0.12, 0.30),
        vec3(1.0, 1.86, 1.02),
        0.012,
        &|p, n| {
            let chips = clouds(p * 6.0);
            let line = (p.y - 0.78 - 0.16 * p.x).abs();
            rgb(if n.z < 0.0 {
                0x2b2f3a
            } else if p.y < 0.50 + 0.05 * (p.x * 8.0).sin() {
                0x8d3a2a
            } else if chips > 0.64 {
                0x6d4030
            } else if line < 0.085 {
                0xe9dec2
            } else {
                0x2f6574
            })
        },
    );
    shield.bake(&|p| plating(p).min(hull(p)), 0.20);
    all.push((shield, name("shield")));
    for (side, bone) in [(1.0, "wheel_l"), (-1.0, "wheel_r")] {
        let c = vec3(WHEEL.x * side, WHEEL.y, WHEEL.z);
        let wheel = move |p: Vec3| {
            let q = p - c;
            let w = vec3(q.z, q.y, q.x);
            let r = w.truncate().length();
            let s = spokes(w, 10.0);
            let rim = both((r - 0.375).abs() - 0.040, w.z.abs() - 0.070, 0.012);
            let cleat = boxy(
                spokes(w, 16.0),
                vec3(0.420, 0.0, 0.0),
                vec3(0.020, 0.030, 0.066),
                0.006,
            );
            let spoke = cone(s, Vec3::ZERO, vec3(0.36, 0.0, 0.0), 0.030, 0.022);
            rim.min(cleat)
                .min(spoke)
                .min(rod(w, -Vec3::Z * 0.085, Vec3::Z * 0.085, 0.090, 0.015))
        };
        let mut mesh = skin("rust", &wheel, c - 0.46, c + 0.46, 0.012, &move |p, _| {
            let r = ((p.y - c.y).powi(2) + (p.z - c.z).powi(2)).sqrt();
            rgb(if r < 0.10 {
                0xb07a38
            } else if r < 0.335 {
                0x8d3a2a
            } else {
                0x232e3a
            })
        });
        mesh.bake(&wheel, 0.10);
        all.push((mesh, name(bone)));
    }
    all
}

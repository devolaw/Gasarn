//! Maren's storm coat, boots, gloves and lantern, and the bones that move her.
use crate::keeper::{braid_path, skin_shape};
use crate::model::*;
use crate::shape::*;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const SHOULDER: Vec3 = vec3(0.158, 1.398, -0.022);
const ELBOW: Vec3 = vec3(0.3185, 1.182, -0.034);
const WRIST: Vec3 = vec3(0.460, 0.990, 0.006);
const HIP: Vec3 = vec3(0.084, 0.915, -0.004);
const KNEE: Vec3 = vec3(0.096, 0.500, 0.006);
const ANKLE: Vec3 = vec3(0.102, 0.092, -0.022);
const COAT: u32 = 0xb2781a;
const NAVY: u32 = 0x1b2a44;
const LEATHER: u32 = 0x4a2c1a;

pub fn bones() -> Vec<Bone> {
    let mut all: Vec<Bone> = Vec::new();
    let mut add = |name: &str, parent: &str, at: Vec3, end: Vec3| {
        let parent = all.iter().position(|b: &Bone| b.name == parent);
        all.push(Bone {
            name: name.into(),
            parent,
            at,
            end,
        });
    };
    add("hips", "", vec3(0.0, 0.96, -0.005), vec3(0.0, 1.06, -0.005));
    add(
        "spine",
        "hips",
        vec3(0.0, 1.08, -0.005),
        vec3(0.0, 1.20, -0.008),
    );
    add(
        "chest",
        "spine",
        vec3(0.0, 1.23, -0.01),
        vec3(0.0, 1.40, -0.02),
    );
    add(
        "neck",
        "chest",
        vec3(0.0, 1.455, -0.022),
        vec3(0.0, 1.52, -0.012),
    );
    add(
        "head",
        "neck",
        vec3(0.0, 1.545, -0.008),
        vec3(0.0, 1.70, 0.0),
    );
    for (side, x) in [("l", 1.0), ("r", -1.0)] {
        let on = |p: Vec3| vec3(p.x * x, p.y, p.z);
        let name = |part: &str| format!("{part}.{side}");
        let palm = WRIST + (WRIST - ELBOW).normalize() * 0.09;
        add(
            &name("shoulder"),
            "chest",
            on(vec3(0.03, 1.41, -0.02)),
            on(SHOULDER),
        );
        add(
            &name("upper_arm"),
            &name("shoulder"),
            on(SHOULDER),
            on(ELBOW),
        );
        add(&name("forearm"), &name("upper_arm"), on(ELBOW), on(WRIST));
        add(&name("hand"), &name("forearm"), on(WRIST), on(palm));
        add(&name("thigh"), "hips", on(HIP), on(KNEE));
        add(&name("shin"), &name("thigh"), on(KNEE), on(ANKLE));
        add(
            &name("foot"),
            &name("shin"),
            on(ANKLE),
            on(ANKLE + vec3(0.01, -0.06, 0.13)),
        );
    }
    for i in 0..SKIRTS {
        let a = skirt_angle(i);
        add(
            &format!("skirt_{i}"),
            "hips",
            skirt(a, 0.02),
            skirt(a, 0.45),
        );
        add(
            &format!("skirt_low_{i}"),
            &format!("skirt_{i}"),
            skirt(a, 0.5),
            skirt(a, 1.0),
        );
    }
    let braid = braid_path();
    for i in 0..5 {
        let parent = if i == 0 {
            "head".to_string()
        } else {
            format!("braid_{}", i - 1)
        };
        add(
            &format!("braid_{i}"),
            &parent,
            braid[i + 1],
            braid[(i + 2).min(6)] - if i == 4 { Vec3::Y * 0.08 } else { Vec3::ZERO },
        );
    }
    all
}

pub fn braid_bones() -> Vec<String> {
    std::iter::once("head".to_string())
        .chain((0..5).map(|i| format!("braid_{i}")))
        .collect()
}

fn on_both(p: Vec3) -> Vec3 {
    vec3(p.x.abs(), p.y, p.z)
}

/// Folds in cloth: soft waves that run around a limb, stronger near `joint`.
fn creases(p: Vec3, joint: Vec3, reach: f32, seed: f32) -> f32 {
    let near = (-(p.distance(joint) / reach).powi(2)).exp();
    let bend = noise(p * 17.0 + seed) * 5.0;
    let wave = ((p.y * 155.0 + p.x * 38.0 + bend * 2.2).sin() * 0.5 + 0.5).powf(1.6);
    near * (wave - 0.4) * 0.0062 + (clouds(p * 15.0 + seed) - 0.5) * 0.0075
}

fn body(p: Vec3) -> f32 {
    let q = on_both(p);
    let mut d = ellipsoid(p, vec3(0.0, 0.945, -0.012), vec3(0.150, 0.110, 0.108));
    d = melt(
        d,
        ellipsoid(p, vec3(0.0, 1.105, -0.002), vec3(0.108, 0.130, 0.083)),
        0.05,
    );
    d = melt(
        d,
        ellipsoid(p, vec3(0.0, 1.275, -0.012), vec3(0.130, 0.145, 0.096)),
        0.05,
    );
    d = melt(
        d,
        ellipsoid(q, vec3(0.054, 1.285, 0.052), vec3(0.056, 0.058, 0.048)),
        0.045,
    );
    d = melt(
        d,
        cone(
            q,
            vec3(0.03, 1.418, -0.026),
            vec3(0.142, 1.396, -0.022),
            0.046,
            0.046,
        ),
        0.045,
    );
    d
}

fn sweater(p: Vec3) -> f32 {
    let ribs = (p.x * 620.0).sin() * 0.0009;
    let collar = cone(
        p,
        vec3(0.0, 1.43, -0.026),
        vec3(0.0, 1.497, -0.014),
        0.060,
        0.0505,
    );
    let roll = ring(
        p,
        vec3(0.0, 1.499, -0.013),
        vec3(0.0, 0.97, 0.22).normalize(),
        0.0470,
        0.0115,
    );
    melt(body(p) - 0.007, melt(collar, roll, 0.008), 0.025) + ribs
}

/// How far the coat is open at the front, at this height.
fn gap(y: f32) -> f32 {
    mix(0.006, 0.088, step(1.10, 1.44, y))
}

fn coat(p: Vec3) -> f32 {
    let folds = creases(p, vec3(0.10 * p.x.signum(), 1.10, 0.05), 0.11, 2.0);
    let mut d = body(p) - 0.019 - folds;
    let front = both(p.x.abs() - gap(p.y), -p.z - 0.005, 0.01);
    d = carve(d, front, 0.006);
    d = carve(d, sphere(p, vec3(0.0, 1.50, -0.012), 0.078), 0.01);
    both(d, 1.055 - p.y, 0.004)
}

/// The short flap over the shoulders that keeps the rain off.
fn cape(p: Vec3) -> f32 {
    let q = on_both(p);
    let arm = cone(
        q,
        SHOULDER - vec3(0.02, 0.0, 0.0),
        SHOULDER.lerp(ELBOW, 0.34),
        0.060,
        0.063,
    );
    let angle = p.z.atan2(p.x);
    let wave = (angle * 9.0 + 1.3).sin() * 0.0055 * step(1.42, 1.28, p.y);
    let solid = melt(body(p) - 0.032, arm, 0.035) - wave - (clouds(p * 11.0) - 0.5) * 0.006;
    let shell = solid.max(-(solid + 0.0075));
    let hem = 1.262 + 0.02 * (angle * 2.0).cos() + 0.055 * step(0.10, 0.22, q.x) * 0.8;
    let mut d = both(shell, hem - p.y, 0.005);
    d = carve(d, both(q.x - gap(p.y) - 0.002, -p.z - 0.005, 0.01), 0.006);
    carve(d, sphere(p, vec3(0.0, 1.50, -0.012), 0.074), 0.006)
}

fn sleeve(q: Vec3) -> f32 {
    let along = (q - ELBOW).dot((WRIST - ELBOW).normalize());
    let upper = cone(q, SHOULDER, ELBOW, 0.052, 0.0455);
    let lower = cone(q, ELBOW, WRIST.lerp(ELBOW, 0.10), 0.0455, 0.0435);
    let d = melt(upper, lower, 0.03)
        - creases(q, ELBOW, 0.085, 7.0)
        - creases(q, WRIST, 0.07, 3.0) * 0.5;
    both(d, along - 0.205, 0.006)
}

fn cuff(q: Vec3) -> f32 {
    let dir = (WRIST - ELBOW).normalize();
    let (a, b) = (WRIST - dir * 0.078, WRIST - dir * 0.012);
    let solid = rod(q, a, b, 0.0525, 0.006) - (clouds(q * 22.0) - 0.5) * 0.004;
    carve(
        solid,
        rod(q, b - dir * 0.02, b + dir * 0.03, 0.0440, 0.004),
        0.003,
    )
}

fn trousers(q: Vec3) -> f32 {
    let upper = cone(q, HIP + vec3(-0.004, 0.02, 0.0), KNEE, 0.083, 0.0565);
    let lower = cone(q, KNEE, KNEE - vec3(0.0, 0.11, 0.008), 0.0565, 0.055);
    melt(upper, lower, 0.03) - creases(q, KNEE, 0.10, 11.0) - creases(q, HIP, 0.11, 4.0) * 0.8
}

fn boot(q: Vec3) -> f32 {
    let shaft = cone(
        q,
        KNEE - vec3(0.0, 0.055, 0.006),
        ANKLE + vec3(0.0, 0.03, 0.0),
        0.0625,
        0.0455,
    );
    let calf = ellipsoid(q, vec3(0.099, 0.345, -0.026), vec3(0.052, 0.10, 0.050));
    let toe = cone(
        q,
        ANKLE + vec3(0.002, -0.035, 0.03),
        vec3(0.116, 0.044, 0.112),
        0.043,
        0.036,
    );
    let heel = ellipsoid(q, vec3(0.102, 0.055, -0.036), vec3(0.037, 0.050, 0.043));
    let mut d = melt(shaft, calf, 0.03);
    d = melt(d, melt(toe, heel, 0.03), 0.035);
    d -= creases(q, ANKLE + vec3(0.0, 0.03, 0.02), 0.06, 9.0) * 0.9;
    d = both(d, 0.022 - q.y, 0.004);
    d = both(d, q.y - 0.462, 0.004);
    let top = rod(
        q,
        vec3(0.0965, 0.425, 0.0),
        vec3(0.0963, 0.470, 0.001),
        0.0675,
        0.006,
    );
    melt(d, top, 0.005)
}

fn sole(q: Vec3) -> f32 {
    let shape = cone(
        vec3(q.x, 0.0, q.z),
        vec3(0.102, 0.0, -0.036),
        vec3(0.117, 0.0, 0.114),
        0.0405,
        0.0405,
    );
    let waist = ellipsoid(
        vec3(q.x, 0.0, q.z),
        vec3(0.062, 0.0, 0.03),
        vec3(0.018, 0.02, 0.04),
    );
    let flat = both(
        carve(shape, waist, 0.02),
        (q.y - 0.016).abs() - 0.016,
        0.003,
    );
    let grip = ((q.z * 300.0).sin() * 0.5 + 0.5) * 0.004 * step(0.010, 0.004, q.y);
    flat + grip
}

/// A gloved hand that is closed around a handle. It hangs from the wrist along the arm.
fn hand(q: Vec3) -> f32 {
    let dir = (WRIST - ELBOW).normalize();
    let out = vec3(0.0, 0.0, 1.0);
    let out = (out - dir * out.dot(dir)).normalize(); // To the thumb.
    let palm = dir.cross(out); // To the body.
    let inward = if palm.x < 0.0 { palm } else { -palm };
    let at =
        |along: f32, thumb: f32, inside: f32| WRIST + dir * along + out * thumb + inward * inside;
    let mut d = cone(
        q,
        at(-0.045, 0.0, 0.0),
        at(0.02, 0.002, 0.0),
        0.0325,
        0.0270,
    );
    d = melt(
        d,
        cone(
            q,
            at(0.040, 0.018, 0.0),
            at(0.078, 0.024, 0.0),
            0.0170,
            0.0150,
        ),
        0.022,
    );
    d = melt(
        d,
        cone(
            q,
            at(0.038, -0.014, 0.0),
            at(0.072, -0.022, 0.0),
            0.0165,
            0.0140,
        ),
        0.022,
    );
    for i in 0..4 {
        let t = 0.027 - i as f32 * 0.0178;
        let long = [1.0, 1.08, 1.02, 0.84][i];
        let r = [0.0098, 0.0102, 0.0097, 0.0087][i];
        let knuckle = at(0.084 - 0.004 * (i as f32 - 1.0).abs(), t, -0.002);
        let middle = knuckle + dir * 0.030 * long + inward * 0.024 * long;
        let end = middle - dir * 0.006 * long + inward * 0.027 * long;
        let tip = end - dir * 0.021 * long + inward * 0.004;
        let finger = melt(
            melt(
                cone(q, knuckle, middle, r, r * 0.95),
                cone(q, middle, end, r * 0.95, r * 0.9),
                0.006,
            ),
            cone(q, end, tip, r * 0.9, r * 0.82),
            0.006,
        );
        d = melt(d, finger, 0.0075);
    }
    let base = at(0.026, 0.026, 0.006);
    let joint = at(0.054, 0.046, 0.022);
    let tip = at(0.078, 0.040, 0.044);
    let thumb = melt(
        cone(q, base, joint, 0.0165, 0.0115),
        cone(q, joint, tip, 0.0115, 0.0092),
        0.006,
    );
    melt(d, thumb, 0.014)
}

fn belt(p: Vec3) -> f32 {
    let d = (body(p) - 0.0265).abs() - 0.0035;
    both(d, (p.y - 1.078 - 0.01 * (p.x * 3.0)).abs() - 0.021, 0.003)
}

fn strap(p: Vec3) -> f32 {
    // From the right shoulder to the left hip, over the coat.
    let n = vec3(0.64, 0.77, 0.0);
    let d = (body(p) - 0.043).abs() - 0.0028;
    both(
        both(d, (p - vec3(0.0, 1.235, 0.0)).dot(n).abs() - 0.016, 0.003),
        1.095 - p.y,
        0.003,
    )
}

const SKIRTS: usize = 7;

fn skirt_angle(i: usize) -> f32 {
    mix(
        -PI * 0.5 + 0.30,
        PI * 1.5 - 0.30,
        i as f32 / (SKIRTS - 1) as f32,
    )
}

/// The lower part of the coat. `a` runs around her, from one front edge over the back to the other.
fn skirt(a: f32, v: f32) -> Vec3 {
    let a = a + PI; // The opening is at the front.
    let wide = mix(0.128, 0.232, v.powf(0.55));
    let deep = mix(0.106, 0.205, v.powf(0.5));
    let bend = a + 0.10 * (v * 3.0 + a * 2.0).sin() * v;
    let sharp = |x: f32| 1.0 - (x.sin() * 0.5 + 0.5).powf(0.6) * 2.0;
    let fold = sharp(bend * 9.0 + 1.6 * (a * 2.0 + 0.6).sin()) * 0.021 * v.powf(0.6)
        + (bend * 21.0 + 2.0 * (a * 3.0).sin()).sin() * 0.0055 * v.sqrt()
        + (clouds(vec3(a.cos() * 3.0, v * 4.0, a.sin() * 3.0)) - 0.5) * 0.030 * v;
    let y = 1.082 - 0.505 * v + 0.016 * (a * 4.0).sin() * v - 0.03 * v * step(0.2, -0.9, -a.sin());
    vec3(
        a.cos() * (wide + fold),
        y,
        -0.006 + a.sin() * (deep + fold) - 0.02 * v,
    )
}

fn skirts() -> Vec<Mesh> {
    let (from, to) = (-PI * 0.5 + 0.30, PI * 1.5 - 0.30);
    let at = move |u: f32, v: f32| skirt(mix(from, to, u), v);
    let edge = |u: f32, v: f32| step(0.018, 0.010, u.min(1.0 - u)) + step(0.965, 0.985, v);
    let paint = move |u: f32, v: f32| {
        let seam = step(0.0014, 0.0006, (u.min(1.0 - u) - 0.026).abs())
            + step(0.003, 0.0012, (v - 0.945).abs());
        let stain = clouds(vec3(u * 18.0, v * 4.0, 2.0));
        let c = blend(
            rgb(COAT),
            rgb(0x8a5410),
            0.5 * step(0.45, 0.8, stain) * v + 0.35 * step(0.75, 1.0, v),
        );
        blend(
            blend(c, rgb(0x7a4a0e), 0.7 * seam),
            rgb(0xd59a38),
            0.35 * edge(u, v),
        )
    };
    let normal = move |u: f32, v: f32| {
        let e = 0.003;
        (at(u + e, v) - at(u - e, v))
            .cross(at(u, (v + e).min(1.0)) - at(u, v - e))
            .normalize_or(Vec3::Z)
    };
    let outer = sheet("coat", 260, 70, at, paint);
    let side = if outer.normals[130 + 260 * 30]
        .dot(outer.points[130 + 260 * 30] - vec3(0.0, 0.85, 0.0))
        > 0.0
    {
        1.0
    } else {
        -1.0
    };
    let inner = move |u: f32, v: f32| at(u, v) - normal(u, v) * 0.006 * side;
    let mut lining = sheet("lining", 260, 70, inner, |u, v| {
        blend(
            rgb(NAVY),
            rgb(0x2e4468),
            0.4 * clouds(vec3(u * 20.0, v * 5.0, 0.0)),
        )
    });
    let mut outer = outer;
    let flip = |mesh: &mut Mesh| {
        for f in &mut mesh.faces {
            f.swap(1, 2);
        }
        for n in &mut mesh.normals {
            *n = -*n;
        }
    };
    if side < 0.0 {
        flip(&mut outer)
    } else {
        flip(&mut lining)
    }
    // A round rim closes the cloth along its edges.
    let rim = |path: Box<dyn Fn(f32) -> Vec3>, long: usize| {
        lock(
            "coat",
            path,
            |_| Vec3::Y * 0.3 + Vec3::Z,
            |_| (0.0046, 0.0046),
            (8, long),
            |_, _| rgb(0xd0912e),
        )
    };
    vec![
        outer,
        lining,
        rim(Box::new(move |t| (at(t, 1.0) + inner(t, 1.0)) / 2.0), 300),
        rim(Box::new(move |t| (at(0.0, t) + inner(0.0, t)) / 2.0), 60),
        rim(Box::new(move |t| (at(1.0, t) + inner(1.0, t)) / 2.0), 60),
    ]
}

fn collar() -> Vec<Mesh> {
    let at = |u: f32, v: f32| {
        let a = mix(-PI * 0.5 + 0.62, PI * 1.5 - 0.62, u) + PI;
        let fold = step(0.45, 1.0, v);
        let r = mix(0.076, 0.088, v) + 0.030 * fold;
        let front = step(0.25, 0.0, u.min(1.0 - u));
        let y = 1.428 + 0.098 * v - 0.030 * fold * fold - 0.030 * front * v
            + 0.004 * (a * 5.0).sin() * v;
        vec3(
            a.cos() * r * 1.06,
            y,
            -0.020 + a.sin() * r * 0.98 + 0.012 * front,
        )
    };
    let color = |u: f32, v: f32| {
        blend(
            blend(
                rgb(COAT),
                rgb(0x8a5410),
                0.4 * clouds(vec3(u * 14.0, v * 3.0, 9.0)),
            ),
            rgb(0x7a4a0e),
            0.7 * step(0.018, 0.006, (v - 0.90).abs()),
        )
    };
    let mut out = sheet("coat", 120, 24, at, color);
    let shift = |mesh: &mut Mesh, by: f32| {
        for (p, n) in mesh.points.iter_mut().zip(&mesh.normals) {
            *p += *n * by;
        }
    };
    let mut back = sheet("lining", 120, 24, at, |_, _| rgb(NAVY));
    shift(&mut out, 0.003);
    shift(&mut back, -0.003);
    for f in &mut back.faces {
        f.swap(1, 2);
    }
    for n in &mut back.normals {
        *n = -*n;
    }
    let rim = |path: Box<dyn Fn(f32) -> Vec3>, long| {
        lock(
            "coat",
            path,
            |_| Vec3::Y,
            |_| (0.0044, 0.0044),
            (8, long),
            |_, _| rgb(0xd0912e),
        )
    };
    vec![
        out,
        back,
        rim(Box::new(move |t| at(t, 1.0)), 120),
        rim(Box::new(move |t| at(0.0, t)), 24),
        rim(Box::new(move |t| at(1.0, t)), 24),
    ]
}

/// The lantern that every keeper carries on the hip.
fn lantern(center: Vec3) -> Vec<(Mesh, f32)> {
    let c = center;
    let frame = move |p: Vec3| {
        let base = rod(
            p,
            c - vec3(0.0, 0.062, 0.0),
            c - vec3(0.0, 0.040, 0.0),
            0.040,
            0.004,
        );
        let top = rod(
            p,
            c + vec3(0.0, 0.040, 0.0),
            c + vec3(0.0, 0.054, 0.0),
            0.040,
            0.004,
        );
        let roof = cone(
            p,
            c + vec3(0.0, 0.050, 0.0),
            c + vec3(0.0, 0.074, 0.0),
            0.030,
            0.012,
        );
        let mut d = melt(base, melt(top, roof, 0.008), 0.001);
        for i in 0..6 {
            let a = i as f32 * TAU / 6.0;
            let o = vec3(a.cos() * 0.0365, 0.0, a.sin() * 0.0365);
            d = d.min(cone(
                p,
                c + o - vec3(0.0, 0.045, 0.0),
                c + o + vec3(0.0, 0.045, 0.0),
                0.0032,
                0.0032,
            ));
        }
        for y in [-0.016, 0.016] {
            d = d.min(ring(p, c + vec3(0.0, y, 0.0), Vec3::Y, 0.0375, 0.0022));
        }
        d.min(ring(p, c + vec3(0.0, 0.090, 0.0), Vec3::Z, 0.015, 0.0032))
    };
    let flame = move |p: Vec3| {
        rod(
            p,
            c - vec3(0.0, 0.038, 0.0),
            c + vec3(0.0, 0.038, 0.0),
            0.027 + 0.0018 * (p.y * 700.0).sin(),
            0.004,
        )
    };
    let r = vec3(0.05, 0.115, 0.05);
    vec![
        (
            skin("brass", &frame, c - r, c + r, 0.0015, &|p, _| {
                blend(
                    rgb(0xb8832e),
                    rgb(0x4a3a22),
                    0.8 * step(0.5, 0.75, clouds(p * 60.0)),
                )
            }),
            0.02,
        ),
        (
            skin("glow", &flame, c - r, c + r, 0.002, &|_, _| rgb(0xffab3d)),
            0.0,
        ),
    ]
}

pub fn outfit() -> Vec<(Mesh, Vec<&'static str>)> {
    // All layers around the body follow the same bones. If not, an inner layer comes through an outer one
    // as soon as she lifts an arm.
    let trunk = vec![
        "hips",
        "spine",
        "chest",
        "shoulder.l",
        "shoulder.r",
        "upper_arm.l",
        "upper_arm.r",
    ];
    let mut all: Vec<(Mesh, Vec<&'static str>)> = Vec::new();
    let low = vec3(-0.27, 1.02, -0.17);
    let high = vec3(0.27, 1.56, 0.17);
    let knit = |p: Vec3, _: Vec3| {
        blend(
            rgb(0x2b3f5e),
            rgb(0x16233a),
            0.5 + 0.5 * (p.x * 620.0).sin(),
        )
    };
    let mut shirt = skin("knit", &sweater, low, high, 0.0026, &knit);
    // What the coat always hides is taken away, so that it can't come through when she moves.
    let hidden: Vec<bool> = shirt.points.iter().map(|p| coat(*p) < -0.004).collect();
    shirt
        .faces
        .retain(|f| !f.iter().all(|i| hidden[*i as usize]));
    all.push((shirt, trunk.clone()));
    let paint = |p: Vec3, n: Vec3| {
        let worn = clouds(p * vec3(16.0, 7.0, 16.0));
        let c = blend(rgb(COAT), rgb(0x94590f), 0.55 * step(0.45, 0.8, worn));
        let inside = step(
            0.1,
            -0.4,
            n.dot(vec3(p.x, 0.0, p.z + 0.01).normalize_or(Vec3::Z)),
        );
        blend(c, rgb(NAVY), inside)
    };
    all.push((
        skin("coat", &coat, low, high, 0.0026, &paint),
        trunk.clone(),
    ));
    let trim = |p: Vec3, n: Vec3| {
        let q = on_both(p);
        let hem = 1.262 + 0.02 * (p.z.atan2(p.x) * 2.0).cos() + 0.044 * step(0.10, 0.22, q.x);
        blend(
            paint(p, n),
            rgb(0x6f430c),
            0.75 * step(0.0022, 0.0010, (p.y - hem - 0.013).abs()),
        )
    };
    all.push((
        skin(
            "coat",
            &cape,
            vec3(-0.30, 1.20, -0.19),
            vec3(0.30, 1.50, 0.19),
            0.0024,
            &trim,
        ),
        trunk.clone(),
    ));
    for part in collar() {
        all.push((part, trunk.clone()));
    }
    for part in skirts() {
        all.push((part, vec!["skirt"]));
    }
    let hide = |p: Vec3, _: Vec3| blend(rgb(LEATHER), rgb(0x24140b), clouds(p * 26.0));
    all.push((
        skin("leather", &belt, low, high, 0.0022, &hide),
        vec!["hips", "spine"],
    ));
    all.push((
        skin("leather", &strap, low, high, 0.0022, &hide),
        trunk.clone(),
    ));
    let brass = |p: Vec3, _: Vec3| {
        blend(
            rgb(0xc08a34),
            rgb(0x5a4424),
            0.7 * step(0.5, 0.8, clouds(p * 70.0)),
        )
    };
    let buckle = |p: Vec3| {
        let c = vec3(0.0, 1.078, 0.1125);
        let frame = carve(
            boxy(p, c, vec3(0.027, 0.026, 0.0045), 0.004),
            boxy(p, c, vec3(0.018, 0.016, 0.02), 0.003),
            0.002,
        );
        frame.min(cone(
            p,
            c - vec3(0.02, 0.0, 0.0),
            c + vec3(0.02, 0.0, 0.003),
            0.0028,
            0.0028,
        ))
    };
    all.push((
        skin(
            "brass",
            &buckle,
            vec3(-0.04, 1.04, 0.09),
            vec3(0.04, 1.11, 0.13),
            0.0012,
            &brass,
        ),
        vec!["hips", "spine"],
    ));
    // Buttons of the cape and the coat.
    for (x, y) in [
        (0.066, 1.365),
        (-0.066, 1.365),
        (0.040, 1.235),
        (0.026, 1.165),
    ] {
        let mut z = 0.2;
        for _ in 0..50 {
            z -= cape(vec3(x, y, z)).min(coat(vec3(x, y, z))) * 0.7;
        }
        let c = vec3(x, y, z);
        let button = move |p: Vec3| {
            melt(
                rod(
                    p,
                    c - vec3(0.0, 0.0, 0.003),
                    c + vec3(0.0, 0.0, 0.004),
                    0.0098,
                    0.002,
                ),
                ring(p, c + vec3(0.0, 0.0, 0.004), Vec3::Z, 0.0075, 0.0016),
                0.002,
            )
        };
        all.push((
            skin("brass", &button, c - 0.014, c + 0.014, 0.0009, &brass),
            trunk.clone(),
        ));
    }
    // Pouches on the belt.
    for (a, w) in [(0.55f32, 0.030), (-0.62, 0.034), (2.45, 0.036)] {
        let c = vec3(a.sin() * 0.143, 1.050, a.cos() * 0.117);
        let turned = turn(0.0, a.to_degrees(), 0.0).transpose();
        let pouch = move |p: Vec3| {
            let q = turned * (p - c);
            let bag = boxy(q, Vec3::ZERO, vec3(w, 0.036, 0.018), 0.011);
            let flap = boxy(
                q,
                vec3(0.0, 0.014, 0.003),
                vec3(w + 0.002, 0.022, 0.0185),
                0.008,
            );
            melt(bag, flap, 0.002)
        };
        all.push((
            skin("leather", &pouch, c - 0.06, c + 0.06, 0.0017, &hide),
            vec!["hips"],
        ));
        let n = turned.transpose() * Vec3::Z;
        let stud = c + n * 0.022;
        all.push((
            skin(
                "brass",
                &move |p: Vec3| ellipsoid(p, stud, Vec3::splat(0.0055)),
                stud - 0.008,
                stud + 0.008,
                0.0012,
                &brass,
            ),
            vec!["hips"],
        ));
    }
    for (mesh, _) in lantern(vec3(-0.178, 0.930, -0.085)) {
        all.push((mesh, vec!["hips"]));
    }
    // Arms and legs are made once and mirrored.
    let mut pair = |mesh: Mesh, left: &[&'static str], right: &[&'static str]| {
        all.push((mesh.clone(), left.to_vec()));
        all.push((mesh.mirrored(), right.to_vec()));
    };
    let arm = (vec3(0.08, 0.84, -0.13), vec3(0.58, 1.48, 0.12));
    pair(
        skin("coat", &sleeve, arm.0, arm.1, 0.0024, &|p, _| {
            blend(
                rgb(COAT),
                rgb(0x94590f),
                0.55 * step(0.45, 0.8, clouds(p * 15.0)),
            )
        }),
        &["shoulder.l", "upper_arm.l", "forearm.l"],
        &["shoulder.r", "upper_arm.r", "forearm.r"],
    );
    pair(
        skin("lining", &cuff, arm.0, arm.1, 0.0022, &|p, _| {
            blend(rgb(NAVY), rgb(0x33496e), clouds(p * 30.0))
        }),
        &["forearm.l"],
        &["forearm.r"],
    );
    pair(
        skin("leather", &hand, arm.0, arm.1, 0.0014, &hide),
        &["hand.l"],
        &["hand.r"],
    );
    let leg = (vec3(-0.005, 0.0, -0.13), vec3(0.20, 1.02, 0.18));
    let cloth = |p: Vec3, _: Vec3| blend(rgb(0x202c3f), rgb(0x10182a), clouds(p * 14.0));
    pair(
        skin("cloth", &trousers, leg.0, leg.1, 0.0028, &cloth),
        &["hips", "thigh.l", "shin.l"],
        &["hips", "thigh.r", "shin.r"],
    );
    let worn = |p: Vec3, _: Vec3| {
        blend(
            blend(rgb(0x3a2416), rgb(0x160d08), clouds(p * 20.0)),
            rgb(0x6b4a30),
            0.6 * step(0.07, 0.03, p.y) * step(0.05, 0.13, p.z),
        )
    };
    pair(
        skin("leather", &boot, leg.0, leg.1, 0.0022, &worn),
        &["shin.l", "foot.l"],
        &["shin.r", "foot.r"],
    );
    pair(
        skin(
            "leather",
            &sole,
            leg.0,
            vec3(0.20, 0.06, 0.18),
            0.0018,
            &|_, _| rgb(0x0e0b0a),
        ),
        &["foot.l"],
        &["foot.r"],
    );
    let guard = |q: Vec3| {
        let c = KNEE + vec3(0.0, 0.006, 0.052);
        let plate = ellipsoid(q, c, vec3(0.047, 0.062, 0.021));
        melt(
            plate,
            cone(
                q,
                c + vec3(0.0, -0.045, 0.014),
                c + vec3(0.0, 0.045, 0.014),
                0.007,
                0.007,
            ),
            0.012,
        )
    };
    pair(
        skin(
            "brass",
            &guard,
            vec3(0.03, 0.42, 0.0),
            vec3(0.17, 0.59, 0.10),
            0.0017,
            &brass,
        ),
        &["shin.l", "thigh.l"],
        &["shin.r", "thigh.r"],
    );
    for y in [0.16f32, 0.24, 0.32] {
        let band = move |q: Vec3| {
            both(
                (boot(q) - 0.003).abs() - 0.003,
                (q.y - y).abs() - 0.009,
                0.002,
            )
        };
        pair(
            skin(
                "leather",
                &band,
                vec3(0.02, y - 0.02, -0.12),
                vec3(0.18, y + 0.02, 0.08),
                0.0016,
                &|_, _| rgb(0x1a100a),
            ),
            &["shin.l"],
            &["shin.r"],
        );
    }
    all
}

/// Everything that can stand between a place and the light.
pub fn closed(p: Vec3) -> f32 {
    let q = on_both(p);
    let arms = sleeve(q).min(cuff(q)).min(hand(q));
    let legs = trousers(q).min(boot(q));
    let trunk = coat(p).min(sweater(p)).min(cape(p));
    skin_shape(p).min(arms).min(legs).min(trunk)
}

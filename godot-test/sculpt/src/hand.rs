//! Hands with real fingers. A hand is made open, with the fingers a little apart, in its own space: x runs
//! from the wrist to the fingertips, y out of the back of the hand, and z to the side of the thumb. Each
//! finger has three bones, so that play can close it around anything.
//!
//! The way to build a hand like this follows the MIT licensed https://github.com/andrewtdiz/anime-pilot,
//! and the lengths of the finger bones the MIT licensed https://github.com/Kagamins/polygonal-anime-modeling.
use crate::draw::*;
use crate::dress::{ELBOW, WRIST};
use crate::model::*;
use crate::shape::*;
use crate::who::who;
use glam::{Mat3, Vec3, vec2, vec3};
use std::sync::LazyLock;

pub const FINGERS: [&str; 5] = ["index", "middle", "ring", "little", "thumb"];
/// Where each finger begins, the lengths of its three bones, and how far it is spread, in degrees.
const ROOTS: [(Vec3, [f32; 3], f32); 4] = [
    (vec3(0.0765, 0.0010, 0.0222), [0.0410, 0.0250, 0.0205], 5.5),
    (vec3(0.0790, 0.0026, 0.0070), [0.0450, 0.0285, 0.0215], 0.5),
    (
        vec3(0.0750, 0.0014, -0.0078),
        [0.0415, 0.0270, 0.0210],
        -5.0,
    ),
    (
        vec3(0.0675, -0.0016, -0.0212),
        [0.0335, 0.0210, 0.0185],
        -11.5,
    ),
];
/// How thick each finger is at its joints and at the tip.
const GIRTH: [[f32; 4]; 5] = [
    [0.0081, 0.0073, 0.0066, 0.0053],
    [0.0083, 0.0075, 0.0068, 0.0054],
    [0.0080, 0.0071, 0.0065, 0.0052],
    [0.0071, 0.0062, 0.0057, 0.0046],
    [0.0122, 0.0090, 0.0078, 0.0057],
];

/// Three joints and the tip of each finger.
pub static JOINTS: LazyLock<[[Vec3; 4]; 5]> = LazyLock::new(|| {
    let mut all = [[Vec3::ZERO; 4]; 5];
    for (f, (root, long, fan)) in ROOTS.iter().enumerate() {
        let spread = fan.to_radians();
        let mut at = *root;
        let mut bend = 0.0f32;
        all[f][0] = at;
        for k in 0..3 {
            // Nobody holds a finger quite straight.
            bend += [7.0f32, 9.0, 6.0][k].to_radians();
            let way = vec3(
                bend.cos() * spread.cos(),
                -bend.sin(),
                bend.cos() * spread.sin(),
            );
            at += way * long[k];
            all[f][k + 1] = at;
        }
    }
    all[4] = [
        vec3(0.0165, -0.0075, 0.0165),
        vec3(0.0475, -0.0165, 0.0365),
        vec3(0.0762, -0.0232, 0.0505),
        vec3(0.1020, -0.0285, 0.0585),
    ];
    all
});

/// Turns the space of the hand into the space of her left arm.
pub static FRAME: LazyLock<Mat3> = LazyLock::new(|| {
    let dir = (WRIST - ELBOW).normalize();
    let out = (Vec3::Z - dir * dir.z).normalize();
    Mat3::from_cols(dir, out.cross(dir), out)
});

pub fn place(p: Vec3) -> Vec3 {
    WRIST + *FRAME * p
}

/// Finger bones of her left hand: name, start and end.
pub fn finger_bones() -> Vec<(String, Vec3, Vec3)> {
    let mut all = Vec::new();
    for (f, name) in FINGERS.iter().enumerate() {
        for k in 0..3 {
            all.push((
                format!("{name}_{}", k + 1),
                place(JOINTS[f][k]),
                place(JOINTS[f][k + 1]),
            ));
        }
    }
    all
}

// Wrist and palm: distance from the wrist, half width, half thickness, middle to the thumb, and up.
static PALM: LazyLock<[Table; 4]> = LazyLock::new(|| {
    const ROWS: [[f32; 5]; 12] = [
        [-0.075, 0.0262, 0.0240, 0.0, 0.0],
        [-0.050, 0.0240, 0.0205, 0.0, 0.0],
        [-0.028, 0.0222, 0.0172, 0.0, 0.0],
        [-0.008, 0.0208, 0.0152, 0.0, 0.0],
        [0.006, 0.0216, 0.0148, 0.0004, -0.0003],
        [0.024, 0.0258, 0.0146, 0.0008, -0.0008],
        [0.044, 0.0292, 0.0134, 0.0006, -0.0006],
        [0.060, 0.0304, 0.0114, 0.0004, 0.0000],
        [0.073, 0.0292, 0.0088, 0.0006, 0.0002],
        [0.082, 0.0262, 0.0058, 0.0012, 0.0002],
        [0.087, 0.0222, 0.0030, 0.0018, 0.0002],
        [0.090, 0.0180, 0.0016, 0.0020, 0.0002],
    ];
    std::array::from_fn(|k| Table::new(&ROWS.iter().map(|r| (r[0], r[k + 1])).collect::<Vec<_>>()))
});

fn palm(p: Vec3) -> f32 {
    let x = p.x.clamp(-0.075, 0.090);
    let t = &*PALM;
    let (w, h) = (t[0].at(x), t[1].at(x));
    let (a, b) = (
        ((p.z - t[2].at(x)) / w).abs(),
        ((p.y - t[3].at(x)) / h).abs(),
    );
    let l = (a.powf(2.4) + b.powf(2.4)).powf(1.0 / 2.4);
    let g = (a / w).hypot(b / h);
    let d = if g < 1e-5 {
        -h
    } else {
        a.hypot(b) * (l - 1.0) / g
    };
    d.max(0.0).hypot(p.x - x) + d.min(0.0)
}

/// Place along a bone: how far from it, the part of its length, and metres from its start.
fn along(p: Vec3, a: Vec3, b: Vec3) -> (f32, f32, f32) {
    let ab = b - a;
    let u = (p - a).dot(ab) / ab.length_squared();
    let t = u.clamp(0.0, 1.0);
    (p.distance(a + ab * t), t, u * ab.length())
}

/// The direction out of the back of a finger bone.
fn nail_way(f: usize, k: usize) -> Vec3 {
    let way = (JOINTS[f][k + 1] - JOINTS[f][k]).normalize();
    let up = if f == 4 {
        vec3(-0.10, 0.62, 0.78) // The thumb is turned against the other fingers.
    } else {
        Vec3::Y
    };
    (up - way * up.dot(way)).normalize()
}

fn bone(f: usize, k: usize, p: Vec3) -> (f32, f32) {
    let (a, mut b) = (JOINTS[f][k], JOINTS[f][k + 1]);
    let (r0, r1) = (GIRTH[f][k], GIRTH[f][k + 1]);
    if k == 2 {
        b -= (b - a).normalize() * r1; // The round of the tip ends at the tip.
    }
    let (d, t, s) = along(p, a, b);
    // A finger is thinner between its joints than at them.
    let waist = 0.03 * (t * std::f32::consts::PI).sin();
    let r = mix(r0, r1, if k == 2 { t * t } else { t }) * (1.0 - if k == 2 { 0.0 } else { waist });
    (d - r, s)
}

fn finger(f: usize, p: Vec3) -> f32 {
    let mut d = f32::MAX;
    for k in 0..3 {
        d = melt(d, bone(f, k, p).0, 0.0020);
    }
    let j = &JOINTS[f];
    for k in 0..3 {
        let up = nail_way(f, k);
        let r = GIRTH[f][k];
        let way = (j[k + 1] - j[k]).normalize();
        if k > 0 {
            // The joint stands out on the back.
            d = melt(d, sphere(p, j[k] + up * r * 0.14, r * 0.80), 0.0045);
        }
        // Each bone has a soft pad on the inside.
        let long = j[k].distance(j[k + 1]);
        let (at, size, deep) = if k == 2 {
            (0.56, 0.36, 0.34)
        } else {
            (0.52, 0.30, 0.30)
        };
        d = melt(
            d,
            cone(
                p,
                j[k] + way * long * (at - size * 0.5) - up * r * deep,
                j[k] + way * long * (at + size * 0.3) - up * r * deep,
                r * 0.76,
                r * 0.70,
            ),
            0.0045,
        );
        if k > 0 {
            // Two fine folds across the inside of the joint.
            let q = p - j[k];
            let (s, h) = (q.dot(way), q.dot(up));
            let line =
                (-(s / 0.00075).powi(2)).exp() + 0.6 * (-((s - 0.0026) / 0.0006).powi(2)).exp();
            d += 0.0004 * line * step(0.0, -r * 0.5, h);
        }
    }
    // The bed of the nail, flat and a little sunk.
    let (up, way) = (nail_way(f, 2), (j[3] - j[2]).normalize());
    let q = p - nail_middle(f);
    let side = way.cross(up);
    let bed = ((q.dot(way) / 0.0066).powi(2) + (q.dot(side) / (GIRTH[f][2] * 0.78)).powi(2)).sqrt();
    d + 0.0007 * step(1.15, 0.85, bed) * step(-0.004, 0.0, q.dot(up))
}

fn nail_middle(f: usize) -> Vec3 {
    let j = &JOINTS[f];
    let way = (j[3] - j[2]).normalize();
    j[3] - way * 0.0068 + nail_way(f, 2) * GIRTH[f][3] * 0.9
}

/// The bare hand, with muscles and knuckles.
pub fn flesh(p: Vec3) -> f32 {
    let mut d = palm(p);
    // The ball of the thumb and the heel of the hand under the little finger.
    d = melt(
        d,
        cone(
            p,
            vec3(0.012, -0.0075, 0.0125),
            vec3(0.046, -0.0135, 0.0250),
            0.0125,
            0.0105,
        ),
        0.012,
    );
    d = melt(
        d,
        ellipsoid(
            p,
            vec3(0.030, -0.0085, -0.0150),
            vec3(0.027, 0.0105, 0.0115),
        ),
        0.010,
    );
    for f in 0..4 {
        let j = JOINTS[f][0];
        // A knuckle, the sinew behind it, and the pad in front of it.
        d = melt(
            d,
            sphere(p, j + vec3(-0.002, 0.0022, 0.0), GIRTH[f][0] * 0.95),
            0.0070,
        );
        d = melt(
            d,
            cone(
                p,
                vec3(0.020, 0.0110, j.z * 0.42),
                j + vec3(-0.006, 0.0056, 0.0),
                0.0026,
                0.0034,
            ),
            0.0060,
        );
        d = melt(d, sphere(p, j + vec3(-0.004, -0.0048, 0.0), 0.0068), 0.0080);
    }
    // The hollow of the palm, with its folds.
    let hollow = ellipsoid(p, vec3(0.048, -0.0205, 0.000), vec3(0.024, 0.0085, 0.0130));
    d = carve(d, hollow, 0.010);
    // Between the bones of thumb and first finger the back of the hand is hollow, and the wrist is slim.
    let valley = cone(
        p,
        vec3(0.016, 0.0120, 0.0270),
        vec3(0.058, 0.0100, 0.0330),
        0.0075,
        0.0085,
    );
    d = carve(d, valley, 0.012);
    d = melt(d, finger(4, p), 0.0125);
    // The skin between thumb and first finger.
    d = melt(
        d,
        cone(
            p,
            vec3(0.040, -0.006, 0.0240),
            vec3(0.060, -0.003, 0.0215),
            0.0065,
            0.0050,
        ),
        0.0150,
    );
    let mut all = d;
    for f in 0..4 {
        // Each finger melts into the palm, but not into the next finger.
        all = all.min(melt(finger(f, p), d, 0.0060));
    }
    all
}

/// Where the cloth ends: metres from the second joint. The thumb is covered further.
const EDGE: [f32; 5] = [-0.0085, -0.0085, -0.0085, -0.0075, 0.0140];

fn covered(p: Vec3) -> f32 {
    // Below 0 is under the glove.
    let mut best = (f32::MAX, -1.0);
    let mut first = f32::MAX; // The same for the cloth of the first finger alone.
    let mut thumb = false;
    for f in 0..5 {
        for k in 0..3 {
            let (d, s) = bone(f, k, p);
            if d < best.0 {
                let before = if k == 0 {
                    0.0
                } else {
                    JOINTS[f][0].distance(JOINTS[f][1])
                };
                let cut = JOINTS[f][0].distance(JOINTS[f][1]) + EDGE[f];
                best = (d, if k == 2 { 0.03 } else { before + s - cut });
                thumb = f == 4;
                if f == 0 && k < 2 {
                    first = first.min((before + s - cut).max(d - 0.005));
                }
            }
        }
    }
    if thumb {
        // Between thumb and hand the cloth runs on without a step.
        return melt(best.1, first, 0.010).min((palm(p) - 0.006).max(-0.02));
    }
    if palm(p) < best.0 - 0.004 {
        -0.02
    } else {
        best.1
    }
}

fn near_edge(p: Vec3) -> f32 {
    covered(p)
}

/// The half glove of thick cloth and leather, with a rolled edge at each finger.
fn glove(p: Vec3) -> f32 {
    let s = near_edge(p);
    let roll = 0.0009 * (-((s + 0.0016) / 0.0015).powi(2)).exp();
    // Cloth gathers a little at the wrist.
    let gather = 0.0009
        * (p.x * 900.0 + 1.5 * (p.z * 160.0).sin()).sin()
        * step(-0.030, -0.016, p.x)
        * step(0.004, -0.006, p.x);
    both(flesh(p) - 0.0015 - roll - gather, s, 0.0012)
}

/// Her sleeveless forearm inside the glove must never show, so the glove alone stands for the arm.
pub fn closed(p: Vec3) -> f32 {
    flesh(FRAME.transpose() * (p - WRIST)) - 0.0015
}

/// How much each bone carries of a place: [finger * 3 + joint], 15 for the palm, and 16 for the forearm.
fn carried(p: Vec3) -> Vec<(usize, f32)> {
    let mut gap = [f32::MAX; 5];
    let mut at = [0.0f32; 5];
    let mut ends = [[0.0f32; 2]; 5];
    for f in 0..5 {
        let mut start = 0.0;
        for k in 0..3 {
            let long = JOINTS[f][k].distance(JOINTS[f][k + 1]);
            let (d, s) = bone(f, k, p);
            if d < gap[f] {
                gap[f] = d;
                at[f] = start + if k == 0 { s.min(long) } else { s.max(0.0) };
            }
            start += long;
            if k < 2 {
                ends[f][k] = start;
            }
        }
    }
    let near = gap.iter().copied().fold(f32::MAX, f32::min);
    // Fingers part sharply, but the skin beside the thumb is wide and stretches.
    let share: [f32; 5] = std::array::from_fn(|f| {
        let wide = if f == 4 || gap[4] == near {
            0.0120
        } else {
            0.0024
        };
        step(wide, 0.0, gap[f] - near)
    });
    let all: f32 = share.iter().sum();
    let mut out = Vec::new();
    let mut left = 1.0;
    for f in 0..5 {
        let s = at[f];
        let own = share[f] / all
            * if f == 4 {
                step(-0.002, 0.024, s) * step(0.013, 0.003, gap[f])
            } else {
                step(-0.009, 0.009, s) * step(0.011, 0.004, gap[f])
            };
        if own < 0.002 {
            continue;
        }
        let (r1, r2) = (GIRTH[f][1] * 0.75, GIRTH[f][2] * 0.75);
        let second = step(ends[f][0] - r1, ends[f][0] + r1, s);
        let third = step(ends[f][1] - r2, ends[f][1] + r2, s);
        out.push((f * 3, own * (1.0 - second)));
        out.push((f * 3 + 1, own * (second - third)));
        out.push((f * 3 + 2, own * third));
        left -= own;
    }
    let hand = step(-0.026, 0.010, p.x);
    out.push((15, left * hand));
    out.push((16, left * (1.0 - hand)));
    out
}

fn tied(mut mesh: Mesh, bones: &[Bone], side: &str) -> Mesh {
    let mut ids: Vec<usize> = Vec::new();
    for f in FINGERS {
        for k in 1..4 {
            ids.push(find(bones, &format!("{f}_{k}.{side}")));
        }
    }
    ids.push(find(bones, &format!("hand.{side}")));
    ids.push(find(bones, &format!("twist.{side}")));
    mesh.tie_by(|p| carried(p).into_iter().map(|(i, w)| (ids[i], w)).collect());
    mesh
}

/// Both hands, tied to their bones.
pub fn hands(page: &mut Page, bones: &[Bone]) -> Vec<Mesh> {
    // One row of colours: skin, the blush on joints and fingertips.
    let row = page.tile(64, 8, |u, _| {
        (
            blend(
                rgb(who().skin),
                rgb(0xf6a894) * rgb(who().skin) / rgb(0xffe2d0),
                u,
            ),
            0.5,
        )
    });
    let (low, high) = (vec3(-0.072, -0.050, -0.052), vec3(0.182, 0.026, 0.074));
    let mut parts: Vec<Mesh> = Vec::new();
    let bare = |p: Vec3| both(flesh(p), -(near_edge(p) + 0.0050), 0.0006);
    let mut skin_part = skin("skin", &bare, low, high, 0.0011, &|_, _| Vec3::ONE).lighter(0.000018);
    skin_part.lines = skin_part.normals.clone();
    for i in 0..skin_part.points.len() {
        let (p, n) = (skin_part.points[i], skin_part.normals[i]);
        let mut red = 0.0f32;
        for f in 0..5 {
            let j = &JOINTS[f];
            for k in 1..3 {
                red = red.max(0.55 * bell(p.distance(j[k] + nail_way(f, k) * GIRTH[f][k]), 0.0062));
            }
            red = red.max(0.75 * bell(p.distance(j[3]), 0.0095));
        }
        skin_part.uvs[i] = row.at(0.02 + 0.96 * red * step(-1.4, 0.2, n.y + 0.6), 0.5);
        skin_part.colors[i] = vec3(0.0, 1.0, 1.0);
    }
    parts.push(skin_part);
    // Nails: thin curved plates with a light edge.
    for f in 0..5 {
        let (up, way) = (nail_way(f, 2), (JOINTS[f][3] - JOINTS[f][2]).normalize());
        let side = way.cross(up);
        let c = nail_middle(f) + way * 0.0006;
        let wide = GIRTH[f][2] * 0.70;
        let nail = move |p: Vec3| {
            let q = p - c;
            let (a, b) = (q.dot(way), q.dot(side));
            let form = vec2(
                (a.abs() - 0.0036).max(0.0) / 0.0030,
                (b.abs() - wide * 0.45).max(0.0) / (wide * 0.55),
            )
            .length()
                - 1.0;
            both(
                (finger(f, p) - 0.0003).abs() - 0.0006,
                (form * 0.0025).max(-q.dot(up) - 0.004),
                0.0004,
            )
        };
        let paint = move |p: Vec3, _: Vec3| {
            let a = (p - c).dot(way);
            rgb(if a > 0.0056 { 0xfbe3d8 } else { 0xf5aea2 }) * rgb(who().skin) / rgb(0xffe2d0)
        };
        parts.push(
            skin("toon", &nail, c - 0.011, c + 0.011, 0.0005, &paint)
                .lighter(0.00001)
                .inked(page.white()),
        );
    }
    // The glove: cloth on the back, leather inside, and seams. Across its tile runs the way to the edge,
    // and down it how far a place looks to the back, so every line is sharp at any size.
    let cloth = page.tile(256, 256, |u, v| {
        let (s, up) = (mix(-0.016, 0.002, u), mix(-1.0, 1.0, v));
        let c = if s > -0.0040 {
            who().main
        } else if s > -0.0050 || (up + 0.25).abs() < 0.05 {
            who().deep
        } else if up < -0.25 {
            0x8a5430
        } else {
            who().panel
        };
        (rgb(c), 0.5)
    });
    let mut glove = skin("toon", &glove, low, high, 0.0011, &|_, _| Vec3::ONE).lighter(0.00002);
    glove.lines = glove.normals.clone();
    for i in 0..glove.points.len() {
        let p = glove.points[i];
        let n = slope(&flesh, p, 0.009); // Calm, so that the line of the seam is calm too.
        glove.uvs[i] = cloth.at(
            ((near_edge(p) + 0.016) / 0.018).clamp(0.0, 1.0),
            // Between thumb and finger it is all cloth.
            (n.y * 0.5 + 0.5 + 0.8 * bell(p.distance(vec3(0.056, -0.008, 0.026)), 0.016))
                .clamp(0.0, 1.0),
        );
    }
    parts.push(glove);
    // A guard of hard plates: one on the back of the hand, and one behind each finger.
    let plate = |p: Vec3| {
        let wide = 0.0195 + 0.10 * (p.x - 0.045);
        let back = ((p.x - 0.045).abs() - 0.0200 + 0.18 * p.z.abs()).max(p.z.abs() - wide);
        let inner = ((p.x - 0.045).abs() - 0.0125 + 0.18 * p.z.abs()).max(p.z.abs() - wide + 0.007);
        let skin = flesh(p) - 0.0026;
        let high = 0.0016 * step(0.0006, -0.0010, inner);
        both((skin - high).abs() - 0.0016, back.max(-p.y), 0.0012)
    };
    parts.push(
        skin("toon", &plate, low, high, 0.0011, &|p, _| {
            let wide = 0.0195 + 0.10 * (p.x - 0.045);
            let inner =
                ((p.x - 0.045).abs() - 0.0125 + 0.18 * p.z.abs()).max(p.z.abs() - wide + 0.007);
            rgb(if inner < 0.0 { 0xfbf7ee } else { 0xe4dccb })
        })
        .lighter(0.00004)
        .inked(page.white()),
    );
    for f in 0..4 {
        let (a, b) = (JOINTS[f][0], JOINTS[f][1]);
        let way = (b - a).normalize();
        let r = GIRTH[f][0];
        let guard = move |p: Vec3| {
            let q = p - a;
            let (s, z) = (q.dot(way), q.dot(way.cross(Vec3::Y)));
            let form = (s - 0.0145).abs() - 0.0085 + 0.35 * z.abs();
            both(
                (finger(f, p) - 0.0026).abs() - 0.0015,
                form.max(z.abs() - r * 0.72).max(-q.y - 0.002),
                0.0010,
            )
        };
        parts.push(
            skin("toon", &guard, a - 0.030, a + 0.045, 0.0009, &|_, _| {
                rgb(who().pale)
            })
            .lighter(0.00004)
            .inked(page.white()),
        );
    }
    // The strap that closes it at the wrist.
    let strap = |p: Vec3| {
        both(
            (flesh(p) - 0.0026).abs() - 0.0016,
            (p.x + 0.004 + 0.05 * p.z).abs() - 0.0062,
            0.0012,
        )
    };
    parts.push(
        skin("toon", &strap, low, high, 0.0011, &|_, _| rgb(who().main))
            .lighter(0.00004)
            .inked(page.white()),
    );
    let mut all = Vec::new();
    for mut part in parts {
        part.bake(&flesh, 0.012);
        part.shade.iter_mut().for_each(|s| *s = 0.55 + 0.45 * *s);
        let left = tied(part.clone(), bones, "l").moved(*FRAME, WRIST);
        all.push(left);
        all.push(tied(part, bones, "r").moved(*FRAME, WRIST).mirrored());
    }
    all
}

fn bell(d: f32, w: f32) -> f32 {
    (-(d / w).powi(2)).exp()
}

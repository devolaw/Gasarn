//! Maren's body and clothes, and the bones that move her. A short storm jacket over a dark diving suit,
//! coat tails that fly in the wind, high boots, and the lantern of a lighthouse keeper.
use crate::draw::*;
use crate::face::head_shape;
use crate::hair::tail_path;
use crate::model::*;
use crate::shape::*;
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

pub const SHOULDER: Vec3 = vec3(0.122, 1.392, -0.022);
pub const ELBOW: Vec3 = vec3(0.272, 1.170, -0.032);
pub const WRIST: Vec3 = vec3(0.400, 0.970, 0.008);
const HIP: Vec3 = vec3(0.076, 0.925, -0.004);
const KNEE: Vec3 = vec3(0.086, 0.505, 0.008);
const ANKLE: Vec3 = vec3(0.090, 0.092, -0.022);

const AMBER: u32 = 0xf78f16;
const NAVY: u32 = 0x27345c;
const DEEP: u32 = 0x1a2242;
const CREAM: u32 = 0xf6f1e6;
const BRASS: u32 = 0xe9b44c;
const SEA: u32 = 0x45c3cf;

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
        vec3(0.0, 1.49, -0.014),
    );
    add(
        "head",
        "neck",
        vec3(0.0, 1.520, -0.010),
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
    for i in 0..TAILS {
        let u = i as f32 / (TAILS - 1) as f32 * 2.0 - 1.0;
        add(&format!("skirt_{i}"), "hips", flap(u, 0.02), flap(u, 0.48));
        add(
            &format!("skirt_low_{i}"),
            &format!("skirt_{i}"),
            flap(u, 0.5),
            flap(u, 1.0),
        );
    }
    let braid = tail_path();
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
            braid[(i + 2).min(6)],
        );
    }
    all
}

pub fn tail_bones() -> Vec<String> {
    std::iter::once("head".to_string())
        .chain((0..5).map(|i| format!("braid_{i}")))
        .collect()
}

fn on_both(p: Vec3) -> Vec3 {
    vec3(p.x.abs(), p.y, p.z)
}

// ---- shapes

fn body(p: Vec3) -> f32 {
    let q = on_both(p);
    let mut d = ellipsoid(p, vec3(0.0, 0.955, -0.014), vec3(0.134, 0.108, 0.100));
    d = melt(
        d,
        ellipsoid(p, vec3(0.0, 1.105, -0.004), vec3(0.078, 0.120, 0.066)),
        0.06,
    );
    d = melt(
        d,
        ellipsoid(p, vec3(0.0, 1.272, -0.014), vec3(0.110, 0.140, 0.084)),
        0.05,
    );
    d = melt(
        d,
        ellipsoid(q, vec3(0.047, 1.283, 0.042), vec3(0.052, 0.054, 0.046)),
        0.045,
    );
    d = melt(
        d,
        cone(
            q,
            vec3(0.02, 1.412, -0.026),
            vec3(0.108, 1.392, -0.022),
            0.036,
            0.038,
        ),
        0.045,
    );
    d
}

fn leg(q: Vec3) -> f32 {
    let mut d = cone(
        q,
        HIP + vec3(0.0, 0.0, 0.0),
        KNEE + vec3(0.0, 0.02, 0.0),
        0.0775,
        0.0440,
    );
    d = melt(
        d,
        cone(q, KNEE, ANKLE + vec3(0.0, 0.05, 0.0), 0.0400, 0.0245),
        0.02,
    );
    melt(
        d,
        ellipsoid(q, vec3(0.089, 0.375, -0.024), vec3(0.0425, 0.115, 0.046)),
        0.03,
    )
}

/// The dark suit, with a high collar and a little roundness where the legs begin.
fn suit(p: Vec3) -> f32 {
    let collar = cone(
        p,
        vec3(0.0, 1.40, -0.026),
        vec3(0.0, 1.486, -0.013),
        0.046,
        0.0375,
    );
    let d = melt(body(p), leg(on_both(p)), 0.028);
    melt(
        both(d, p.y - 1.45, 0.01),
        both(collar, p.y - 1.474, 0.004),
        0.02,
    ) - 0.002
}

fn open(y: f32) -> f32 {
    mix(0.052, 0.082, step(1.16, 1.42, y))
}

/// The short jacket hangs loose from the shoulders and the chest.
fn jacket_solid(p: Vec3) -> f32 {
    let q = on_both(p);
    let mut d = ellipsoid(p, vec3(0.0, 1.262, -0.014), vec3(0.136, 0.178, 0.110));
    d = melt(
        d,
        ellipsoid(q, vec3(0.052, 1.280, 0.040), vec3(0.060, 0.070, 0.056)),
        0.05,
    );
    d = melt(
        d,
        cone(
            q,
            vec3(0.03, 1.400, -0.026),
            vec3(0.112, 1.386, -0.022),
            0.050,
            0.054,
        ),
        0.05,
    );
    d - 0.005 * step(1.24, 1.15, p.y) * (1.0 + 0.5 * (p.z.atan2(p.x) * 7.0).sin())
}

fn jacket(p: Vec3) -> f32 {
    let solid = jacket_solid(p);
    let mut d = solid.max(-(solid + 0.008));
    d = both(d, 1.158 - p.y, 0.003);
    d = carve(d, both(p.x.abs() - open(p.y), -p.z, 0.02), 0.003);
    carve(d, sphere(p, vec3(0.0, 1.478, -0.010), 0.070), 0.004)
}

/// The hem that runs around the lower edge and up along the opening.
fn jacket_hem(p: Vec3) -> f32 {
    let solid = jacket_solid(p);
    let band = (solid + 0.004).abs() - 0.0068;
    let low = (p.y - 1.163).abs() - 0.011;
    let side = both((p.x.abs() - open(p.y) - 0.002).abs() - 0.0075, -p.z, 0.01);
    let edge = low.min(side.max(1.158 - p.y));
    let edge = carve(edge, both(p.x.abs() - open(p.y) + 0.006, -p.z, 0.01), 0.003);
    both(
        both(band, edge, 0.003),
        0.072 - p.distance(vec3(0.0, 1.478, -0.010)),
        0.003,
    )
}

fn arm_way() -> Vec3 {
    (WRIST - ELBOW).normalize()
}

fn sleeve(q: Vec3) -> f32 {
    let along = (q - ELBOW).dot(arm_way());
    let upper = cone(q, SHOULDER - vec3(0.006, 0.0, 0.0), ELBOW, 0.050, 0.0455);
    let lower = cone(q, ELBOW, WRIST, 0.0455, 0.0500);
    let puff = ellipsoid(q, ELBOW + arm_way() * 0.13, vec3(0.056, 0.065, 0.054));
    let d = melt(melt(upper, lower, 0.03), puff, 0.04) - folds(q, ELBOW, 0.08) * 0.004;
    both(d, along - 0.185, 0.008)
}

fn cuff(q: Vec3) -> f32 {
    let (a, b) = (ELBOW + arm_way() * 0.172, ELBOW + arm_way() * 0.212);
    let solid = rod(q, a, b, 0.0475, 0.006);
    carve(
        solid,
        rod(q, a + arm_way() * 0.02, b + arm_way() * 0.03, 0.0405, 0.003),
        0.003,
    )
}

/// A gloved hand that is closed around a handle.
fn hand(q: Vec3) -> f32 {
    let dir = arm_way();
    let out = (Vec3::Z - dir * dir.z).normalize(); // To the thumb.
    let side = dir.cross(out);
    let inward = if side.x < 0.0 { side } else { -side };
    let at =
        |along: f32, thumb: f32, inside: f32| WRIST + dir * along + out * thumb + inward * inside;
    let mut d = cone(
        q,
        at(-0.055, 0.0, 0.0),
        at(0.016, 0.001, 0.0),
        0.0250,
        0.0205,
    );
    d = melt(
        d,
        cone(
            q,
            at(0.036, 0.015, 0.0),
            at(0.074, 0.021, 0.0),
            0.0150,
            0.0128,
        ),
        0.022,
    );
    d = melt(
        d,
        cone(
            q,
            at(0.034, -0.012, 0.0),
            at(0.068, -0.019, 0.0),
            0.0145,
            0.0118,
        ),
        0.022,
    );
    for i in 0..4 {
        let t = 0.0240 - i as f32 * 0.0156;
        let long = [1.0, 1.08, 1.02, 0.84][i];
        let r = [0.0082, 0.0085, 0.0081, 0.0073][i];
        let knuckle = at(0.082 - 0.004 * (i as f32 - 1.0).abs(), t, -0.002);
        let middle = knuckle + dir * 0.030 * long + inward * 0.024 * long;
        let end = middle - dir * 0.006 * long + inward * 0.027 * long;
        let tip = end - dir * 0.021 * long + inward * 0.004;
        let finger = melt(
            melt(
                cone(q, knuckle, middle, r, r * 0.92),
                cone(q, middle, end, r * 0.92, r * 0.84),
                0.005,
            ),
            cone(q, end, tip, r * 0.84, r * 0.70),
            0.005,
        );
        d = melt(d, finger, 0.004);
    }
    let (base, joint, tip) = (
        at(0.024, 0.022, 0.006),
        at(0.052, 0.041, 0.022),
        at(0.077, 0.035, 0.044),
    );
    let thumb = melt(
        cone(q, base, joint, 0.0140, 0.0098),
        cone(q, joint, tip, 0.0098, 0.0074),
        0.005,
    );
    melt(d, thumb, 0.012)
}

/// The boot: a slim shaft, a wide rim at the knee, and a foot with a heel.
fn boot(q: Vec3) -> f32 {
    let mut d = both(leg(q) - 0.007, q.y - 0.452, 0.003);
    let heel = ellipsoid(
        q,
        ANKLE + vec3(0.0, -0.028, -0.012),
        vec3(0.029, 0.045, 0.036),
    );
    let arch = cone(
        q,
        ANKLE + vec3(0.001, -0.015, 0.012),
        vec3(0.097, 0.034, 0.090),
        0.032,
        0.0265,
    );
    let toe = ellipsoid(q, vec3(0.098, 0.030, 0.103), vec3(0.033, 0.026, 0.045));
    d = melt(d, melt(melt(heel, arch, 0.02), toe, 0.02), 0.03);
    both(d, 0.024 - q.y, 0.003)
}

fn sole(q: Vec3) -> f32 {
    let flat = vec3(q.x, 0.0, q.z);
    let front = cone(
        flat,
        vec3(0.094, 0.0, 0.050),
        vec3(0.099, 0.0, 0.108),
        0.0330,
        0.0350,
    );
    let back = cone(
        flat,
        vec3(0.090, 0.0, -0.036),
        vec3(0.090, 0.0, -0.014),
        0.0300,
        0.0290,
    );
    let middle = cone(
        flat,
        vec3(0.090, 0.0, -0.02),
        vec3(0.096, 0.0, 0.06),
        0.0240,
        0.0260,
    );
    let low = (front.min(back)).max((q.y - 0.013).abs() - 0.013);
    low.min(middle.min(front).min(back).max((q.y - 0.022).abs() - 0.006)) - 0.001
}

// ---- paint

/// Soft hills that stand for folds. They run around a limb, and fade away from `joint`.
fn folds(p: Vec3, joint: Vec3, reach: f32) -> f32 {
    let near = (-(p.distance(joint) / reach).powi(2)).exp();
    let bend = noise(p * 14.0 + 3.0) * 6.0;
    ((p.y * 120.0 + p.x * 40.0 * p.x.signum() + bend).sin() * 0.5 + 0.5) * near
}

/// Folds as a drawer makes them: dark shapes with sharp ends.
fn fold_ink(p: Vec3, joint: Vec3, reach: f32) -> f32 {
    if folds(p, joint, reach) > 0.62 {
        0.24
    } else {
        0.5
    }
}

fn band(x: f32, at: f32, wide: f32) -> bool {
    (x - at).abs() < wide
}

/// Gives a mesh a painted picture from four sides. `paint` gets the place on the surface, so a line can
/// be as thin as one wants, no matter how big the triangles are.
fn painted(
    page: &mut Page,
    mesh: Mesh,
    shape: &Shape,
    sharp: f32,
    paint: &(dyn Fn(Vec3) -> Ink + Sync),
) -> Mesh {
    let (low, high) = mesh
        .points
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let (low, high) = (low - 0.002, high + 0.002);
    let size = high - low;
    let sides = [
        (Vec3::X, Vec3::Z),
        (-Vec3::X, -Vec3::Z),
        (-Vec3::Z, Vec3::X),
        (Vec3::Z, -Vec3::X),
    ];
    let flat = |p: Vec3, side: usize| {
        let (right, _) = sides[side];
        let q = (p - low) / size;
        let u = (q * right.abs()).element_sum();
        vec2(
            if right.element_sum() > 0.0 {
                u
            } else {
                1.0 - u
            },
            1.0 - q.y,
        )
    };
    let mut used = [false; 4];
    let mut choice = Vec::new();
    for f in &mesh.faces {
        let n: Vec3 = f.iter().map(|i| mesh.normals[*i as usize]).sum();
        let side = if n.z.abs() * 1.25 > n.x.abs() {
            usize::from(n.z < 0.0)
        } else {
            2 + usize::from(n.x < 0.0)
        };
        used[side] = true;
        choice.push(side);
    }
    let tiles: Vec<Option<Tile>> = (0..4)
        .map(|side| {
            let (right, out) = sides[side];
            used[side].then(|| {
                let wide = (size * right.abs()).element_sum();
                let deep = (size * out.abs()).element_sum();
                let pixels = |x: f32| ((x * sharp * 1000.0) as usize).max(8);
                page.tile(pixels(wide), pixels(size.y), |u, v| {
                    let u = if right.element_sum() > 0.0 {
                        u
                    } else {
                        1.0 - u
                    };
                    let start = low + size * vec3(0.0, 1.0 - v, 0.0) + right.abs() * wide * u;
                    let face = if out.element_sum() > 0.0 { 1.0 } else { 0.0 };
                    let start = start + out.abs() * deep * face;
                    let mut t = 0.0;
                    for _ in 0..40 {
                        let d = shape(start - out * t);
                        if d < 0.0002 || t > deep {
                            break;
                        }
                        t += d.max(0.0003);
                    }
                    paint(start - out * t.min(deep))
                })
            })
        })
        .collect();
    let mut new = Mesh {
        material: mesh.material.clone(),
        ..Default::default()
    };
    let mut ids = std::collections::HashMap::new();
    for (f, side) in mesh.faces.iter().zip(choice) {
        let f = f.map(|i| {
            *ids.entry((i, side)).or_insert_with(|| {
                let i = i as usize;
                let uv: Vec2 = flat(mesh.points[i], side);
                new.points.push(mesh.points[i]);
                new.normals.push(mesh.normals[i]);
                new.lines.push(mesh.normals[i]);
                new.colors.push(mesh.colors[i]);
                new.shade.push(1.0);
                new.uvs.push(
                    tiles[side]
                        .expect("every used side has a tile")
                        .at(uv.x, uv.y),
                );
                new.points.len() as u32 - 1
            })
        });
        new.faces.push(f);
    }
    new
}

// ---- cloth that flies

const TAILS: usize = 7;

/// The coat tails: `u` runs around her back from -1 (right hip) to 1 (left hip), `v` runs down.
fn flap(u: f32, v: f32) -> Vec3 {
    let a = u * 1.95; // 0 is the middle of her back.
    let split = step(0.0, 0.10, u.abs());
    let grow = v.powf(0.8);
    let wave = (0.020 * (a * 5.0 + 0.6).sin() + 0.009 * (a * 11.0).sin()) * grow;
    let wide = 0.112 + 0.125 * grow + wave;
    let deep = 0.092 + 0.145 * grow + wave;
    let long = mix(0.50, 0.30, step(0.35, 1.0, u.abs())) * mix(0.90, 1.0, split);
    vec3(
        a.sin() * wide,
        1.062 - long * v + 0.01 * (a * 3.0).sin() * v,
        -0.008 - a.cos() * deep - 0.015 * v,
    )
}

fn sheet_pair(
    page: &mut Page,
    (rows, cols): (usize, usize),
    px: (usize, usize),
    at: &dyn Fn(f32, f32) -> Vec3,
    out: &(dyn Fn(f32, f32) -> Ink + Sync),
    inside: &(dyn Fn(f32, f32) -> Ink + Sync),
    thick: f32,
) -> Vec<Mesh> {
    let tiles = [page.tile(px.0, px.1, out), page.tile(px.0, px.1, inside)];
    let mut both = Vec::new();
    for (k, tile) in tiles.into_iter().enumerate() {
        let (mut points, mut uvs) = (Vec::new(), Vec::new());
        for j in 0..rows {
            for i in 0..cols {
                let (u, v) = (i as f32 / (cols - 1) as f32, j as f32 / (rows - 1) as f32);
                points.push(at(u, v));
                uvs.push(tile.at(u, v));
            }
        }
        let mut mesh = grid("toon", (rows, cols), false, points, uvs);
        if k == 1 {
            mesh = mesh.flipped();
        }
        for (p, n) in mesh.points.iter_mut().zip(&mesh.normals) {
            *p += *n * thick / 2.0;
        }
        both.push(mesh);
    }
    // A rim joins both sides, so that the ink line runs cleanly around the cloth.
    let mut ring: Vec<usize> = (0..cols).collect();
    ring.extend((1..rows).map(|j| j * cols + cols - 1));
    ring.extend((0..cols - 1).rev().map(|i| (rows - 1) * cols + i));
    ring.extend((1..rows - 1).rev().map(|j| j * cols));
    let n = ring.len();
    let (front, back) = (&both[0], &both[1]);
    let points: Vec<Vec3> = ring
        .iter()
        .map(|i| front.points[*i])
        .chain(ring.iter().map(|i| back.points[*i]))
        .collect();
    let uvs: Vec<Vec2> = ring.iter().chain(&ring).map(|i| front.uvs[*i]).collect();
    let mut rim = grid("toon", (2, n), true, points, uvs);
    let inner =
        (front.points[rows / 2 * cols + cols / 2] + back.points[rows / 2 * cols + cols / 2]) / 2.0;
    let outward: f32 = (0..n)
        .map(|i| rim.normals[i].dot((rim.points[i] - inner).normalize_or(Vec3::Y)))
        .sum();
    if outward < 0.0 {
        rim = rim.flipped();
    }
    // At the edge all lines grow outward, so the two sides and the rim stay together.
    for (k, i) in ring.iter().enumerate() {
        let edge = rim.normals[k];
        for side in &mut both {
            side.lines[*i] = (side.lines[*i] + edge).normalize_or(edge);
        }
        rim.lines[k] = both[0].lines[*i];
        rim.lines[k + n] = both[1].lines[*i];
    }
    both.push(rim);
    both
}

fn tails(page: &mut Page) -> Vec<Mesh> {
    let mut all = Vec::new();
    for side in [1.0f32, -1.0] {
        let at = move |u: f32, v: f32| {
            let q = if side > 0.0 { u } else { 1.0 - u };
            flap(side * mix(0.045, 0.98, q), v)
        };
        let out = move |u: f32, v: f32| -> Ink {
            let q = if side > 0.0 { u } else { 1.0 - u };
            let edge = (q * 0.30).min((1.0 - q) * 0.30).min((1.0 - v) * 0.44);
            let mut c = blend(rgb(AMBER), rgb(0xe8791a), step(0.25, 1.0, v));
            let fold = (q * 21.0 + 1.5 * (v * 3.0).sin()).sin() * step(0.05, 0.5, v) + 0.25 * v;
            let bias = if fold > 0.95 { 0.24 } else { 0.5 };
            if edge < 0.020 {
                c = rgb(CREAM);
            }
            if edge < 0.0045 || band(edge, 0.0205, 0.0016) {
                c = rgb(NAVY);
            }
            if band(edge, 0.028, 0.0011) {
                c = rgb(CREAM);
            }
            (c, bias)
        };
        let inside = |u: f32, v: f32| -> Ink {
            let stripe = ((u * 0.5 + v) * 16.0).fract() < 0.10;
            (if stripe { rgb(0x35508a) } else { rgb(NAVY) }, 0.5)
        };
        all.extend(sheet_pair(
            page,
            (40, 64),
            (420, 620),
            &at,
            &out,
            &inside,
            0.005,
        ));
    }
    all
}

/// A high collar that stands away from the neck.
fn collar(page: &mut Page) -> Vec<Mesh> {
    let at = |u: f32, v: f32| {
        let a = mix(-2.35, 2.35, u); // 0 is behind her.
        let front = step(1.2, 2.35, a.abs());
        let r = mix(0.066, 0.094, v.powf(0.8)) + 0.020 * front * v;
        let high = mix(0.088, 0.060, front);
        vec3(
            a.sin() * r * 1.10,
            1.416 - 0.028 * front + high * v,
            -0.018 - a.cos() * r * 0.98 + 0.010 * front,
        )
    };
    let edge = |u: f32, v: f32| ((u.min(1.0 - u)) * 0.42).min((1.0 - v) * 0.085);
    let out = move |u: f32, v: f32| -> Ink {
        let e = edge(u, v);
        let c = if e < 0.0035 || band(e, 0.015, 0.0012) {
            NAVY
        } else if e < 0.015 {
            CREAM
        } else {
            AMBER
        };
        (rgb(c), 0.5)
    };
    let inside =
        move |u: f32, v: f32| -> Ink { (rgb(if edge(u, v) < 0.004 { NAVY } else { CREAM }), 0.47) };
    sheet_pair(page, (18, 70), (900, 180), &at, &inside, &out, 0.006)
}

/// The sign on her back: a lighthouse in a ring, with two beams.
fn emblem(p: Vec2) -> Option<u32> {
    let r = p.length();
    if r > 1.0 {
        return None;
    }
    if r > 0.88 {
        return Some(NAVY);
    }
    let a = p.x.abs();
    let tower = p.y > -0.62 && p.y < 0.16 && a < mix(0.20, 0.12, (p.y + 0.62) / 0.78);
    if tower {
        return Some(if ((p.y + 0.62) * 5.2 + a * 0.5).fract() < 0.5 {
            NAVY
        } else {
            CREAM
        });
    }
    if band(p.y, 0.19, 0.03) && a < 0.18 || band(p.y, -0.66, 0.05) && a < 0.42 {
        return Some(NAVY);
    }
    if p.y > 0.22 && p.y < 0.42 && a < 0.10 {
        return Some(0xffd34f);
    }
    if p.y >= 0.42 && p.y < 0.60 && a < 0.15 * (0.60 - p.y) / 0.18 {
        return Some(NAVY);
    }
    let lamp = p - vec2(0.0, 0.32);
    if a > 0.14 && lamp.y.abs() < 0.05 + 0.24 * (a - 0.14) {
        return Some(AMBER);
    }
    Some(CREAM)
}

fn brass(_: Vec3, n: Vec3) -> Vec3 {
    // Metal is drawn with one hard light and one hard dark band.
    let up = n.dot(vec3(-0.35, 0.80, 0.48));
    rgb(if up > 0.80 {
        0xfff0b8
    } else if up > -0.25 {
        BRASS
    } else {
        0xb9782c
    })
}

/// A small thing in one colour per place, with ink lines.
fn thing(page: &Page, shape: &Shape, c: Vec3, r: f32, cell: f32, paint: &Paint) -> Mesh {
    skin("toon", shape, c - r, c + r, cell, paint)
        .lighter(cell * 0.06)
        .inked(page.white())
}

fn lantern(page: &Page, c: Vec3) -> Vec<Mesh> {
    let frame = move |p: Vec3| {
        let up = |y: f32| c + Vec3::Y * y;
        let mut d = rod(p, up(-0.060), up(-0.042), 0.034, 0.004).min(rod(
            p,
            up(0.036),
            up(0.046),
            0.034,
            0.003,
        ));
        d = d.min(cone(p, up(0.046), up(0.068), 0.027, 0.008));
        for i in 0..5 {
            let a = i as f32 * TAU / 5.0;
            let o = vec3(a.cos() * 0.030, 0.0, a.sin() * 0.030);
            d = d.min(cone(p, up(-0.045) + o, up(0.04) + o, 0.0030, 0.0030));
        }
        d.min(ring(p, up(0.086), Vec3::Z, 0.014, 0.0030))
    };
    let light = move |p: Vec3| rod(p, c - Vec3::Y * 0.040, c + Vec3::Y * 0.036, 0.0235, 0.004);
    let mut glass = skin("plain", &light, c - 0.05, c + 0.05, 0.0024, &|p, _| {
        blend(
            rgb(0xffb43a),
            rgb(0xfff6cf),
            step(0.030, 0.0, (p.y - c.y).abs()),
        )
    });
    glass = glass.lighter(0.0001).inked(page.white());
    vec![thing(page, &frame, c, 0.105, 0.0015, &brass), glass]
}

/// The bones that all layers around the upper body follow.
pub const TRUNK: &[&str] = &[
    "hips",
    "spine",
    "chest",
    "shoulder.l",
    "shoulder.r",
    "upper_arm.l",
    "upper_arm.r",
];

/// Every part of her clothes with the bones that it follows.
pub fn dress(page: &mut Page) -> Vec<(Mesh, Vec<&'static str>)> {
    let trunk = TRUNK.to_vec();
    let mut all: Vec<(Mesh, Vec<&'static str>)> = Vec::new();

    // The suit.
    let cut = |p: Vec3| both(suit(p), 0.40 - p.y, 0.002);
    let mesh = skin(
        "toon",
        &cut,
        vec3(-0.19, 0.38, -0.14),
        vec3(0.19, 1.50, 0.13),
        0.0027,
        &|_, _| Vec3::ONE,
    )
    .lighter(0.00006);
    // What the jacket hides is taken away, so that it can't come through when she lifts an arm.
    let mut mesh = mesh;
    let hidden: Vec<bool> = mesh
        .points
        .iter()
        .map(|p| {
            let seen = p.z > -0.02 && p.x.abs() < open(p.y) + 0.030;
            !seen && p.y > 1.19 && p.y < 1.44 && jacket_solid(*p) < -0.004
        })
        .collect();
    mesh.faces
        .retain(|f| !f.iter().all(|i| hidden[*i as usize]));
    let suit_ink = |p: Vec3| -> Ink {
        let q = on_both(p);
        let mut c = rgb(NAVY);
        let mut bias = 0.5;
        let front = p.z > -0.01;
        // A lighter part in the middle, which makes her look slim, with a thin bright line around it.
        let waist = mix(0.030, 0.062, step(1.10, 1.30, p.y)) + 0.030 * step(1.06, 0.98, p.y);
        if front && p.y > 0.90 && p.y < 1.425 {
            if q.x < waist {
                c = rgb(0x3d5288);
            }
            if band(q.x, waist, 0.0016) {
                c = rgb(SEA);
            }
            if q.x < 0.0011 {
                c = rgb(DEEP);
            }
        }
        if p.y < 1.065 {
            let side = band(p.z, -0.004, 0.017) && q.x > 0.085;
            if side && p.y < 0.90 {
                c = rgb(CREAM);
            }
            if p.y < 0.90 && q.x > 0.085 && band((p.z + 0.004).abs(), 0.020, 0.0016) {
                c = rgb(SEA);
            }
        }
        if p.y > 1.462 {
            c = rgb(SEA);
        } else if p.y > 1.454 {
            c = rgb(DEEP);
        }
        // Straps around the left leg, and a seam above the knee.
        if p.x > 0.0 && p.y < 0.90 {
            let y = p.y - 0.06 * (p.x - HIP.x);
            for at in [0.790, 0.755] {
                if band(y, at, 0.0095) {
                    c = rgb(if band(y, at, 0.0078) { 0x8a5430 } else { DEEP });
                }
            }
        }
        if band(p.y, 0.575, 0.0016) || band(p.y, 0.586, 0.0008) {
            c = rgb(SEA);
        }
        for joint in [HIP + vec3(-0.02, 0.0, 0.07), KNEE + vec3(0.0, 0.0, -0.05)] {
            bias = fold_ink(q, joint, 0.055).min(bias);
        }
        (c, bias)
    };
    all.push((
        painted(page, mesh, &cut, 1.2, &suit_ink),
        vec![
            "hips",
            "spine",
            "chest",
            "shoulder.l",
            "shoulder.r",
            "thigh.l",
            "thigh.r",
            "shin.l",
            "shin.r",
        ],
    ));

    // The jacket.
    let (low, high) = (vec3(-0.20, 1.13, -0.16), vec3(0.20, 1.47, 0.15));
    let mesh = skin("toon", &jacket, low, high, 0.0026, &|p, n| {
        if n.dot(vec3(p.x, (p.y - 1.30) * 0.4, p.z + 0.014)) < 0.0 {
            rgb(0x8f97b0)
        } else {
            Vec3::ONE
        }
    })
    .lighter(0.00006);
    let jacket_ink = |p: Vec3| -> Ink {
        let q = on_both(p);
        let mut c = rgb(AMBER);
        if p.z < -0.02
            && let Some(sign) = emblem(vec2(-p.x, p.y - 1.298) / 0.062)
        {
            return (rgb(sign), 0.5);
        }
        // A band across the chest and the back.
        let y = p.y - 0.10 * (q.x - 0.06).max(0.0);
        if p.z > -0.02 && band(y, 1.222, 0.0100) || p.z <= -0.02 && band(y, 1.205, 0.0100) {
            c = rgb(CREAM);
        }
        let to = if p.z > -0.02 { y - 1.222 } else { y - 1.205 };
        if band(to.abs(), 0.0118, 0.0015) {
            c = rgb(NAVY);
        }
        if band(q.x, 0.118, 0.0009) && p.y > 1.24 {
            c = rgb(0xb8580f);
        }
        let bias = fold_ink(q, vec3(0.115, 1.30, 0.06), 0.045).min(fold_ink(
            q,
            vec3(0.115, 1.27, -0.09),
            0.05,
        ));
        (c, bias)
    };
    all.push((
        painted(page, mesh, &jacket, 2.1, &jacket_ink),
        trunk.clone(),
    ));
    let hem = skin("toon", &jacket_hem, low, high, 0.0022, &|_, _| rgb(NAVY))
        .lighter(0.00008)
        .inked(page.white());
    all.push((hem, trunk.clone()));
    for part in collar(page) {
        all.push((part, vec!["chest", "shoulder.l", "shoulder.r"]));
    }
    for part in tails(page) {
        all.push((part, vec!["skirt"]));
    }

    // Belts, buckle, bags and the lantern.
    let belt = |p: Vec3| {
        both(
            (body(p) - 0.006).abs() - 0.0045,
            (p.y - 1.062 - 0.05 * p.x).abs() - 0.0150,
            0.003,
        )
    };
    let strap = |p: Vec3| {
        both(
            (body(p) - 0.005).abs() - 0.0035,
            (p.y - 1.018 + 0.25 * p.x).abs() - 0.0085,
            0.002,
        )
    };
    for (shape, color) in [(&belt as &Shape, DEEP), (&strap as &Shape, 0x6b4226)] {
        let mesh = skin(
            "toon",
            shape,
            vec3(-0.17, 0.95, -0.14),
            vec3(0.17, 1.11, 0.13),
            0.0022,
            &|_, _| rgb(color),
        );
        all.push((
            mesh.lighter(0.00008).inked(page.white()),
            vec!["hips", "spine"],
        ));
    }
    let c = vec3(0.0, 1.062, 0.083);
    let buckle = move |p: Vec3| {
        let plate = boxy(p, c, vec3(0.024, 0.020, 0.005), 0.004);
        let hole = boxy(
            p,
            c + vec3(0.0, 0.0, 0.005),
            vec3(0.016, 0.012, 0.004),
            0.002,
        );
        carve(plate, hole, 0.001).min(sphere(p, c + vec3(0.0, 0.0, 0.001), 0.0065))
    };
    all.push((
        thing(page, &buckle, c, 0.03, 0.0011, &brass),
        vec!["hips", "spine"],
    ));
    for (a, w) in [(0.95f32, 0.026), (-0.80, 0.022), (-1.25, 0.022)] {
        let c = vec3(a.sin() * 0.128, 1.026, a.cos() * 0.098 - 0.006);
        let back = turn(0.0, a.to_degrees(), 0.0).transpose();
        let bag = move |p: Vec3| {
            let q = back * (p - c);
            boxy(q, Vec3::ZERO, vec3(w, 0.030, 0.015), 0.008).min(boxy(
                q,
                vec3(0.0, 0.014, 0.002),
                vec3(w + 0.002, 0.018, 0.0155),
                0.006,
            ))
        };
        let stud = c + back.transpose() * vec3(0.0, 0.002, 0.019);
        all.push((
            thing(page, &bag, c, 0.05, 0.0016, &|p, _| {
                rgb(if p.y > c.y - 0.003 {
                    0x9a5f34
                } else {
                    0x74441f
                })
            }),
            vec!["hips"],
        ));
        all.push((
            thing(
                page,
                &move |p: Vec3| sphere(p, stud, 0.0055),
                stud,
                0.008,
                0.0011,
                &brass,
            ),
            vec!["hips"],
        ));
    }
    for mesh in lantern(page, vec3(-0.168, 0.930, -0.045)) {
        all.push((mesh, vec!["hips"]));
    }
    // The lamp stone on her collar.
    let c = vec3(0.0, 1.430, 0.030);
    let holder = move |p: Vec3| {
        ring(p, c, vec3(0.0, 0.3, 1.0).normalize(), 0.0125, 0.0032).min(ellipsoid(
            p,
            c - Vec3::Z * 0.004,
            vec3(0.012, 0.012, 0.004),
        ))
    };
    all.push((
        thing(page, &holder, c, 0.022, 0.0010, &brass),
        vec!["chest", "neck"],
    ));
    let stone = thing(
        page,
        &move |p: Vec3| ellipsoid(p, c, vec3(0.0100, 0.0100, 0.0065)),
        c,
        0.014,
        0.0010,
        &|p, _| {
            let q = p - c;
            rgb(if q.distance(vec3(-0.0032, 0.0036, q.z)) < 0.0022 {
                0xffffff
            } else if q.y + q.x * 0.5 > -0.0035 {
                0x2fb4c8
            } else {
                0x8af0ee
            })
        },
    );
    all.push((stone, vec!["chest", "neck"]));

    // Arms and legs are made once and mirrored.
    let mut pair = |mesh: Mesh, left: &[&'static str], right: &[&'static str]| {
        all.push((mesh.clone(), left.to_vec()));
        all.push((mesh.mirrored(), right.to_vec()));
    };
    let (low, high) = (vec3(0.05, 0.82, -0.11), vec3(0.50, 1.47, 0.10));
    let mesh = skin("toon", &sleeve, low, high, 0.0026, &|_, _| Vec3::ONE).lighter(0.00006);
    let sleeve_ink = |p: Vec3| -> Ink {
        let up = (ELBOW - SHOULDER).normalize();
        let (t, s) = ((p - SHOULDER).dot(up), (p - ELBOW).dot(arm_way()));
        let mut c = rgb(AMBER);
        if band(t, 0.128, 0.011) || band(t, 0.158, 0.005) {
            c = rgb(CREAM);
        }
        if band((t - 0.128).abs(), 0.0125, 0.0014) {
            c = rgb(NAVY);
        }
        if s > 0.160 {
            c = rgb(if s < 0.163 { NAVY } else { CREAM });
        }
        let bias = fold_ink(p, ELBOW, 0.07).min(fold_ink(p, ELBOW + arm_way() * 0.16, 0.04));
        (c, bias)
    };
    pair(
        painted(page, mesh, &sleeve, 1.6, &sleeve_ink),
        &["shoulder.l", "upper_arm.l", "forearm.l"],
        &["shoulder.r", "upper_arm.r", "forearm.r"],
    );
    let mesh = skin("toon", &cuff, low, high, 0.0020, &|_, _| rgb(NAVY))
        .lighter(0.00008)
        .inked(page.white());
    pair(mesh, &["forearm.l"], &["forearm.r"]);
    let glove = |p: Vec3, _: Vec3| {
        let s = (p - WRIST).dot(arm_way());
        rgb(if s < 0.004 { NAVY } else { 0x34446f })
    };
    pair(
        skin("toon", &hand, low, high, 0.0015, &glove)
            .lighter(0.00005)
            .inked(page.white()),
        &["hand.l"],
        &["hand.r"],
    );

    let (low, high) = (vec3(0.005, 0.0, -0.11), vec3(0.16, 0.47, 0.17));
    let mesh = skin("toon", &boot, low, high, 0.0024, &|_, _| Vec3::ONE).lighter(0.00006);
    let boot_ink = |p: Vec3| -> Ink {
        let mut c = rgb(CREAM);
        // A dark tongue with laces runs down the front.
        let x = p.x - mix(0.095, 0.087, step(0.05, 0.45, p.y));
        let front = p.z > ANKLE.z + 0.01;
        let wide = mix(0.013, 0.019, step(0.1, 0.42, p.y));
        if front && p.y > 0.066 && p.y < 0.405 {
            if x.abs() < wide {
                let k = ((p.y - 0.7 * x.abs()) * 42.0).fract();
                c = rgb(if k < 0.22 { CREAM } else { NAVY });
            }
            if band(x.abs(), wide, 0.0014) {
                c = rgb(DEEP);
            }
        }
        if p.y > 0.418 {
            c = rgb(if p.y < 0.4215 { NAVY } else { AMBER });
        }
        if band(p.y, 0.118, 0.0085) {
            c = rgb(if band(p.y, 0.118, 0.0068) {
                AMBER
            } else {
                NAVY
            });
        }
        // A dark panel at the back, with a bright seam.
        let back = (ANKLE.z - 0.004 - 0.010 * step(0.1, 0.4, p.y)) - p.z;
        if p.y > 0.128 && p.y < 0.412 {
            if back > 0.012 {
                c = rgb(NAVY);
            } else if back > 0.008 {
                c = rgb(SEA);
            }
        }
        // The cap of the toe and the back of the heel.
        if p.y < 0.052 && (p.z > 0.100 - 0.2 * p.y || p.z < -0.038) {
            c = rgb(NAVY);
        }
        let bias = fold_ink(p, ANKLE + vec3(0.0, 0.07, 0.0), 0.045);
        (c, bias)
    };
    pair(
        painted(page, mesh, &boot, 1.7, &boot_ink),
        &["shin.l", "foot.l"],
        &["shin.r", "foot.r"],
    );
    let mesh = skin(
        "toon",
        &sole,
        vec3(0.03, -0.006, -0.09),
        vec3(0.16, 0.05, 0.17),
        0.0017,
        &|p, _| rgb(if p.y > 0.016 { AMBER } else { DEEP }),
    );
    pair(
        mesh.lighter(0.00008).inked(page.white()),
        &["foot.l"],
        &["foot.r"],
    );
    let c = KNEE + vec3(0.0, -0.004, 0.050);
    let guard = move |q: Vec3| {
        // A shield with five corners and a ridge in the middle.
        let p = q - c;
        let x = p.x.abs();
        let form = (x - 0.030)
            .max(x * 0.60 + p.y.abs() * 0.80 - 0.0400)
            .max(p.y - 0.034);
        let front = p.z + x * 0.42 + p.y * p.y * 3.0 - 0.012;
        both(form, both(front, -front - 0.007, 0.001), 0.003)
    };
    pair(
        thing(page, &guard, c, 0.065, 0.0015, &brass),
        &["shin.l", "thigh.l"],
        &["shin.r", "thigh.r"],
    );
    all
}

/// The round lamps over her ears, with a small mast for the radio.
pub fn ears(page: &Page) -> Vec<Mesh> {
    let c = vec3(0.0880, 1.572, -0.012);
    let out = vec3(1.0, 0.0, -0.10).normalize();
    let cup = move |p: Vec3| {
        let d = rod(p, c - out * 0.012, c + out * 0.012, 0.0270, 0.005);
        let d = melt(
            d,
            rod(p, c + out * 0.010, c + out * 0.017, 0.0200, 0.003),
            0.002,
        );
        let mast = cone(
            p,
            c + vec3(0.004, 0.010, -0.018),
            c + vec3(0.016, 0.088, -0.060),
            0.0042,
            0.0016,
        );
        d.min(mast)
    };
    let hoop = move |p: Vec3| ring(p, c + out * 0.0125, out, 0.0245, 0.0032);
    let light = move |p: Vec3| ellipsoid(p, c + out * 0.016, vec3(0.006, 0.0130, 0.0130));
    let mut all = Vec::new();
    for (mesh, material) in [
        (
            thing(page, &cup, c, 0.11, 0.0015, &|_, _| rgb(CREAM)),
            "toon",
        ),
        (
            thing(page, &hoop, c, 0.05, 0.0013, &|_, _| rgb(AMBER)),
            "toon",
        ),
        (
            thing(page, &light, c, 0.04, 0.0012, &|p, _| {
                rgb(if (p - c).y > 0.005 {
                    0xd6ffff
                } else {
                    0x5fe3ea
                })
            }),
            "plain",
        ),
    ] {
        let mut mesh = mesh;
        mesh.material = material.into();
        all.push(mesh.clone().mirrored());
        all.push(mesh);
    }
    all
}

/// Everything that can stand between a place and the light.
pub fn closed(p: Vec3) -> f32 {
    let q = on_both(p);
    head_shape(p)
        .min(sleeve(q))
        .min(hand(q))
        .min(suit(p))
        .min(boot(q))
        .min(jacket(p))
        .min(belt_line(p))
}

fn belt_line(p: Vec3) -> f32 {
    both(body(p) - 0.010, (p.y - 1.062).abs() - 0.015, 0.003)
}

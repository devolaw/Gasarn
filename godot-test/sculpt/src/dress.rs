//! Maren's body and clothes, and the bones that move her. A short storm jacket over a dark diving suit,
//! coat tails that fly in the wind, high boots, and the lantern of a lighthouse keeper.
use crate::draw::*;
use crate::face::head_shape;
use crate::hair::tail_path;
use crate::model::*;
use crate::shape::*;
use crate::who::who;
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;
use std::sync::LazyLock;

pub const SHOULDER: Vec3 = vec3(0.122, 1.392, -0.022);
pub const ELBOW: Vec3 = vec3(0.272, 1.170, -0.032);
pub const WRIST: Vec3 = vec3(0.400, 0.970, 0.008);
pub const HIP: Vec3 = vec3(0.076, 0.925, -0.004);
pub const KNEE: Vec3 = vec3(0.086, 0.505, 0.008);
pub const ANKLE: Vec3 = vec3(0.090, 0.092, -0.022);

const BRASS: u32 = 0xe9b44c;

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
        // Helpers. Half of a bend, or half of a roll, goes to them, so that no joint gets thin.
        add(&name("deltoid"), &name("shoulder"), on(SHOULDER), on(ELBOW));
        add(&name("elbow"), &name("upper_arm"), on(ELBOW), on(WRIST));
        add(&name("twist"), &name("forearm"), on(WRIST), on(palm));
        for (finger, from, to) in crate::hand::finger_bones() {
            let (part, k) = finger.split_once('_').expect("fingers are numbered");
            let k: usize = k.parse().expect("fingers are numbered");
            let parent = if k == 1 {
                name("hand")
            } else {
                name(&format!("{part}_{}", k - 1))
            };
            add(&name(&finger), &parent, on(from), on(to));
        }
        add(&name("thigh"), "hips", on(HIP), on(KNEE));
        add(&name("shin"), &name("thigh"), on(KNEE), on(ANKLE));
        add(&name("groin"), "hips", on(HIP), on(KNEE));
        add(&name("knee"), &name("thigh"), on(KNEE), on(ANKLE));
        add(
            &name("foot"),
            &name("shin"),
            on(ANKLE),
            on(ANKLE + vec3(0.01, -0.06, 0.13)),
        );
    }
    for i in 0..TAILS {
        let u = i as f32 / (TAILS - 1) as f32 * 2.0 - 1.0;
        for (k, part) in ["skirt", "skirt_mid", "skirt_low"].iter().enumerate() {
            let parent = [
                "hips".to_string(),
                format!("skirt_{i}"),
                format!("skirt_mid_{i}"),
            ];
            let v = |k: usize| mix(0.02, 1.0, k as f32 / 3.0);
            add(
                &format!("{part}_{i}"),
                &parent[k],
                flap(u, v(k)),
                flap(u, v(k + 1)),
            );
        }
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

// Height, half width, depth in front, depth behind, middle. The way to describe a body by a table of cuts,
// and the curves of the leg, follow the MIT licensed https://github.com/andrewtdiz/anime-pilot.
struct Cuts([Table; 4]);

impl Cuts {
    fn new(rows: &[[f32; 5]]) -> Cuts {
        Cuts(std::array::from_fn(|k| {
            Table::new(&rows.iter().map(|r| (r[0], r[k + 1])).collect::<Vec<_>>())
        }))
    }

    /// How far `q` is from an oval at the height `y`. The middle of the oval is at (0, 0) of `q`.
    fn oval(&self, y: f32, x: f32, z: f32, grow: f32) -> f32 {
        let w = self.0[0].at(y) + grow;
        let d = self.0[if z > 0.0 { 1 } else { 2 }].at(y) + grow;
        let (a, b) = (x / w, z / d);
        let l = a.hypot(b);
        let g = (a / w).hypot(b / d);
        if g < 1e-6 {
            -w.min(d)
        } else {
            l * (l - 1.0) / g
        }
    }
}

static TORSO: LazyLock<Cuts> = LazyLock::new(|| {
    Cuts::new(&[
        [0.885, 0.118, 0.066, 0.090, -0.008],
        [0.925, 0.142, 0.084, 0.106, -0.006],
        [0.970, 0.139, 0.085, 0.100, -0.004],
        [1.020, 0.121, 0.079, 0.083, 0.000],
        [1.070, 0.099, 0.071, 0.068, 0.004],
        [1.110, 0.085, 0.068, 0.061, 0.006],
        [1.150, 0.083, 0.070, 0.062, 0.005],
        [1.200, 0.093, 0.073, 0.069, 0.001],
        [1.260, 0.106, 0.076, 0.078, -0.006],
        [1.320, 0.108, 0.071, 0.083, -0.012],
        [1.370, 0.090, 0.060, 0.073, -0.018],
        [1.410, 0.055, 0.044, 0.053, -0.022],
        [1.440, 0.034, 0.034, 0.040, -0.022],
    ])
});

// The fifth number of a leg is how far it swings out from the straight line of its bones.
static LEG: LazyLock<Cuts> = LazyLock::new(|| {
    Cuts::new(&[
        [0.090, 0.0300, 0.0270, 0.0310, 0.0000],
        [0.160, 0.0290, 0.0245, 0.0285, 0.0000],
        [0.240, 0.0315, 0.0240, 0.0365, 0.0020],
        [0.320, 0.0390, 0.0255, 0.0510, 0.0055],
        [0.390, 0.0455, 0.0305, 0.0625, 0.0072],
        [0.430, 0.0462, 0.0330, 0.0635, 0.0068],
        [0.470, 0.0438, 0.0330, 0.0605, 0.0040],
        [0.510, 0.0425, 0.0365, 0.0530, -0.0008],
        [0.550, 0.0448, 0.0415, 0.0492, -0.0055],
        [0.590, 0.0468, 0.0480, 0.0488, -0.0055],
        [0.650, 0.0520, 0.0600, 0.0550, -0.0020],
        [0.710, 0.0600, 0.0705, 0.0620, 0.0012],
        [0.770, 0.0672, 0.0785, 0.0700, 0.0026],
        [0.830, 0.0705, 0.0825, 0.0800, 0.0020],
        [0.890, 0.0690, 0.0820, 0.0880, 0.0000],
        [0.930, 0.0650, 0.0790, 0.0860, -0.0020],
    ])
});

fn body(p: Vec3) -> f32 {
    let q = on_both(p);
    let y = p.y.clamp(0.885, 1.440);
    let mut d = TORSO.oval(
        y,
        p.x,
        p.z - TORSO.0[3].at(y),
        who().broad * step(1.08, 1.28, y),
    );
    d = d.max(0.0).hypot(p.y - y) + d.min(0.0);
    d = melt(
        d,
        ellipsoid(q, vec3(0.045, 1.283, 0.040), vec3(0.052, 0.054, 0.046)),
        0.045,
    );
    melt(
        d,
        cone(
            q,
            vec3(0.02, 1.412, -0.026),
            vec3(0.108, 1.392, -0.022),
            0.036,
            0.038,
        ),
        0.045,
    )
}

/// The middle of a leg at a height.
fn shank(y: f32) -> Vec3 {
    let (a, b) = if y > KNEE.y {
        (KNEE, HIP)
    } else {
        (ANKLE, KNEE)
    };
    let t = (y - a.y) / (b.y - a.y);
    a.lerp(b, t.max(0.0)) + Vec3::X * LEG.0[3].at(y)
}

/// The leg, grown by `grow`.
fn leg_by(q: Vec3, grow: f32) -> f32 {
    let y = q.y.clamp(0.090, 0.930);
    let c = shank(y);
    let grow = grow + who().limb;
    let d = LEG.oval(y, q.x - c.x, q.z - c.z, grow);
    (d.max(0.0).hypot(q.y - y) + d.min(0.0)) * 0.96
}

fn leg(q: Vec3) -> f32 {
    leg_by(q, 0.0)
}

/// The tight suit folds where she bends: in the groin, over the knee, behind it, and at the waist.
fn suit_folds(q: Vec3) -> f32 {
    let wild = noise(q * 30.0 + 2.0) - 0.5;
    // From the crotch up to the outside of the hip.
    let r = q - vec3(0.018, 0.868, 0.0);
    let hip = crest(r.y.atan2(r.x) * 2.1 + wild * 0.5 + 0.15)
        * step(0.045, 0.075, r.truncate().length())
        * step(0.125, 0.060, r.truncate().length())
        * step(-0.03, 0.03, q.z);
    let knee = crest((q.y - KNEE.y) * 52.0 + 0.5 * (q.x - KNEE.x).abs() * 30.0 + wild * 0.6)
        * (-((q.y - KNEE.y - 0.012) / 0.050).powi(2)).exp()
        * step(0.030, -0.020, q.z - KNEE.z);
    let waist = crest(q.y * 46.0 + 0.45 * (q.x * 40.0).cos() + wild * 0.7)
        * (-((q.y - 1.125) / 0.040).powi(2)).exp()
        * step(0.030, 0.075, q.x);
    0.0013 * hip + 0.0034 * knee + 0.0022 * waist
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
    let q = on_both(p);
    let d = melt(body(p), leg(q), 0.016) - suit_folds(q);
    melt(
        both(d, p.y - 1.45, 0.01),
        both(collar, p.y - 1.474, 0.004),
        0.02,
    ) - 0.002
}

fn open(y: f32) -> f32 {
    mix(0.052, 0.082, step(1.16, 1.42, y)) * who().open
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
    // Folds run from the armpit to the middle, and the cloth gathers over the hem.
    let wild = noise(p * 22.0 + 9.0) - 0.5;
    let from = q - vec3(0.118, 1.345, 0.0);
    let fan = crest(from.y.atan2(-from.x) * 1.25 + wild * 0.5 + if p.z > 0.0 { 0.1 } else { 0.5 })
        * step(0.060, 0.105, from.length())
        * step(0.150, 0.080, from.length())
        * step(0.030, -0.010, from.y);
    let a = p.z.atan2(p.x);
    let gather = crest(a * 2.55 + 0.5 * (p.y * 30.0).sin() + wild * 0.6)
        * step(1.260, 1.180, p.y)
        * step(1.155, 1.170, p.y);
    d - who().broad - 0.0045 * step(1.24, 1.16, p.y) - 0.0034 * fan - 0.0050 * gather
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

/// A soft crest with a flat valley beside it, once in every 1 of `x`. This is how cloth folds.
fn crest(x: f32) -> f32 {
    (0.5 + 0.5 * (x * TAU).cos()).powf(2.6)
}

/// Where a place is on a limb: metres from `a` to `b`, and the angle around it. 0 looks at `front`.
fn around(q: Vec3, a: Vec3, b: Vec3, front: Vec3) -> (f32, f32) {
    let way = (b - a).normalize();
    let r = q - a;
    let t = r.dot(way);
    let x = (front - way * front.dot(way)).normalize();
    let r = r - way * t;
    (t, r.dot(way.cross(x)).atan2(r.dot(x)))
}

/// The folds of a sleeve: wide ones that hang from the shoulder, a fan of sharp ones around the elbow,
/// and cloth that gathers above the cuff.
fn sleeve_folds(q: Vec3) -> f32 {
    let (t, a) = around(q, SHOULDER, ELBOW, Vec3::Z);
    let (s, b) = around(q, ELBOW, WRIST, Vec3::Z);
    let wild = noise(q * 26.0 + 4.0) - 0.5;
    // From the top of the shoulder down and around to the back.
    let hang = crest(t * 15.0 - a / TAU * 2.0 + wild * 0.5 + 0.2)
        * step(0.02, 0.07, t)
        * step(0.20, 0.12, t)
        * (0.35 + 0.65 * crest(a / TAU + 0.35));
    // The elbow: folds run from both sides into the hollow of the arm.
    let bent = (q - ELBOW).dot(((ELBOW - SHOULDER).normalize() + arm_way()).normalize());
    let hollow = 0.5 + 0.5 * (b - 0.5).cos();
    let fan = crest(bent * 38.0 + 0.55 * (b - 0.5).cos() + wild * 0.7)
        * (-(bent / 0.055).powi(2)).exp()
        * (0.30 + 0.70 * hollow);
    // Above the cuff it lies in uneven rings.
    let rings = crest(s * 44.0 + 0.55 * (b * 2.0 + 0.7).sin() + 0.35 * (b * 3.0).cos())
        * step(0.095, 0.150, s)
        * (0.55 + 0.45 * (b + 1.0).sin());
    0.0058 * hang + 0.0066 * fan + 0.0060 * rings
}

fn sleeve(q: Vec3) -> f32 {
    let along = (q - ELBOW).dot(arm_way());
    let upper = cone(q, SHOULDER - vec3(0.006, 0.0, 0.0), ELBOW, 0.0445, 0.0370);
    let lower = cone(q, ELBOW, ELBOW + arm_way() * 0.15, 0.0370, 0.0385);
    // The point of the elbow, and loose cloth that hangs over the cuff.
    let point = sphere(q, ELBOW + vec3(0.004, -0.006, -0.012), 0.0300);
    let loose = ellipsoid(q, ELBOW + arm_way() * 0.158, vec3(0.0425, 0.044, 0.0425));
    let d = melt(melt(melt(upper, lower, 0.02), point, 0.012), loose, 0.030);
    both(d - sleeve_folds(q), along - 0.188, 0.008)
}

fn cuff(q: Vec3) -> f32 {
    let (a, b) = (ELBOW + arm_way() * 0.176, ELBOW + arm_way() * 0.208);
    let solid = rod(q, a, b, 0.0345, 0.005);
    carve(
        solid,
        rod(q, a + arm_way() * 0.02, b + arm_way() * 0.03, 0.0262, 0.003),
        0.003,
    )
}

/// A strong bare arm: shoulder, biceps and triceps, elbow, and the thick upper part of the forearm.
fn arm(q: Vec3) -> f32 {
    let (way, low) = ((ELBOW - SHOULDER).normalize(), arm_way());
    let front = (Vec3::Z - way * way.z).normalize();
    let at = |t: f32, out: f32| SHOULDER.lerp(ELBOW, t) + front * out;
    let mut d = cone(q, SHOULDER, ELBOW, 0.0370, 0.0285);
    d = melt(
        d,
        cone(q, at(0.02, 0.0), at(0.30, 0.0), 0.0455, 0.0330),
        0.020,
    );
    d = melt(
        d,
        cone(q, at(0.42, 0.010), at(0.72, 0.008), 0.0290, 0.0250),
        0.014,
    );
    d = melt(
        d,
        cone(q, at(0.36, -0.011), at(0.66, -0.008), 0.0300, 0.0240),
        0.014,
    );
    d = melt(d, cone(q, ELBOW, WRIST, 0.0285, 0.0200), 0.016);
    let thick = cone(
        q,
        ELBOW + low * 0.030 + Vec3::Z * 0.004,
        ELBOW + low * 0.110,
        0.0325,
        0.0265,
    );
    d = melt(d, thick, 0.022);
    d = melt(
        d,
        sphere(q, ELBOW + vec3(0.003, -0.002, -0.014), 0.0210),
        0.012,
    );
    // The line between the shoulder muscle and the arm, and between the two sides of it.
    let (t, a) = around(q, SHOULDER, ELBOW, Vec3::Z);
    let groove = |x: f32, w: f32| (-(x / w).powi(2)).exp();
    d += 0.0022 * groove(t - 0.092 - 0.012 * a.cos(), 0.007);
    d += 0.0020 * groove(a.abs() - 1.45, 0.16) * step(0.09, 0.13, t) * step(0.235, 0.20, t);
    both(d, (q - ELBOW).dot(low) - 0.205, 0.004)
}

/// How far a place is over the lower edge of shoulder plate `k`.
fn plate_line(q: Vec3, k: usize) -> f32 {
    let down = vec3(0.50, -0.86, 0.0);
    (q - SHOULDER).dot(down) - [0.022, 0.050, 0.076][k] - 1.6 * (q.z - SHOULDER.z).powi(2)
}

/// Three plates that lie over each other like the tiles of a roof.
fn shoulder_plate(q: Vec3, k: usize) -> f32 {
    let c = SHOULDER + vec3(0.014, 0.000, 0.0);
    let grow = [0.011, 0.005, 0.0][k];
    let shell = ellipsoid(q, c, vec3(0.054, 0.058, 0.060) + grow);
    let from = [0.20, -0.008, 0.022][k];
    let line = plate_line(q, k);
    let form = if k == 0 {
        line.max(SHOULDER.x - 0.030 - q.x)
    } else {
        line.max(from - (line + [0.022, 0.050, 0.076][k]))
    };
    // A raised rib runs over the middle of the upper plate.
    let rib = if k == 0 {
        0.0045 * bell(q.z - c.z, 0.011)
    } else {
        0.0
    };
    both((shell - rib).abs() - 0.0034, form, 0.0025)
}

fn bell(x: f32, w: f32) -> f32 {
    (-(x / w).powi(2)).exp()
}

// ---- which bone carries what

/// The three parts of a joint: before it, the helper in the middle, and after it.
fn joint(x: f32, wide: f32) -> [f32; 3] {
    let a = 1.0 - step(-wide, 0.0, x);
    let c = step(0.0, wide, x);
    [a, 1.0 - a - c, c]
}

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Trunk,
    Sleeve,
    Leg,
}

/// How much each bone carries of a place on her body or her clothes. It depends only on where the place
/// is, so skin, suit and jacket bend together and none of them comes through another.
pub fn carried(p: Vec3, part: Part) -> Vec<(String, f32)> {
    let side = if p.x < 0.0 { "r" } else { "l" };
    let q = on_both(p);
    let name = |n: &str| format!("{n}.{side}");
    let mut all: Vec<(String, f32)> = Vec::new();
    if part == Part::Leg || part == Part::Trunk && p.y < 1.02 {
        // The fold of the hip runs up from the crotch to the outside.
        let hip = joint(0.905 + 0.35 * (q.x - 0.05) - p.y, 0.075);
        let knee = joint(KNEE.y + 0.006 - p.y, 0.048);
        let foot = step(0.150, 0.075, p.y - 0.25 * (p.z - ANKLE.z).max(0.0));
        // Near the middle both legs share the cloth.
        let mine = 0.5 + 0.5 * step(0.0, 0.030, q.x);
        let other = if side == "l" { "r" } else { "l" };
        for (n, w) in [
            ("groin", hip[1] * knee[0]),
            ("thigh", hip[2] * knee[0]),
            ("knee", knee[1]),
            ("shin", knee[2] * (1.0 - foot)),
            ("foot", knee[2] * foot),
        ] {
            all.push((name(n), w * mine));
            all.push((format!("{n}.{other}"), w * (1.0 - mine)));
        }
        all.push(("hips".into(), hip[0] * knee[0]));
        return all.into_iter().filter(|a| a.1 > 0.001).collect();
    }
    let t = (q - SHOULDER).dot((ELBOW - SHOULDER).normalize());
    let arm = if part == Part::Sleeve {
        step(-0.050, 0.030, t)
    } else {
        // The side of the chest follows a lifted arm only near the shoulder, or its hem would tear.
        0.80 * step(-0.060, 0.050, t) * step(1.260, 1.390, p.y)
    };
    // There it takes only half of the turn, which is what keeps the cloth under the arm smooth.
    let free = if part == Part::Sleeve {
        step(0.020, 0.095, t)
    } else {
        0.0
    };
    let bend = ((ELBOW - SHOULDER).normalize() + arm_way()).normalize();
    let elbow = joint((q - ELBOW).dot(bend), 0.045);
    let along = (q - ELBOW).dot(arm_way());
    let roll = step(0.070, 0.215, along);
    let collar = step(0.020, 0.105, q.x) * step(1.27, 1.39, p.y);
    let trunk = 1.0 - arm;
    let spine = step(1.020, 1.120, p.y);
    let chest = step(1.170, 1.290, p.y);
    let neck = step(1.435, 1.480, p.y) * step(0.075, 0.050, q.x);
    all.push(("hips".into(), trunk * (1.0 - spine)));
    all.push(("spine".into(), trunk * (spine - chest).max(0.0)));
    all.push((
        "chest".into(),
        trunk * chest * (1.0 - collar) * (1.0 - neck),
    ));
    all.push(("neck".into(), trunk * chest * (1.0 - collar) * neck));
    all.push((name("shoulder"), trunk * chest * collar));
    all.push((name("deltoid"), arm * (1.0 - free)));
    all.push((name("upper_arm"), arm * free * elbow[0]));
    all.push((name("elbow"), arm * free * elbow[1]));
    all.push((name("forearm"), arm * free * elbow[2] * (1.0 - roll)));
    all.push((name("twist"), arm * free * elbow[2] * roll));
    all.into_iter().filter(|a| a.1 > 0.001).collect()
}

/// The boot: a shaft that stands a little away from the leg, soft folds at the ankle, and a strong foot.
fn boot(q: Vec3) -> f32 {
    let loose = 0.0065 + 0.0055 * step(0.24, 0.13, q.y) + 0.004 * step(0.38, 0.45, q.y);
    let crease = 0.0022
        * ((q.y * 190.0 + (q.z - ANKLE.z) * 46.0).sin() * 0.5 + 0.5)
        * step(0.20, 0.15, q.y)
        * step(0.088, 0.115, q.y);
    let mut d = both(leg_by(q, loose) - crease, q.y - 0.452, 0.003);
    let heel = ellipsoid(
        q,
        ANKLE + vec3(0.0, -0.030, -0.010),
        vec3(0.0345, 0.052, 0.0410),
    );
    let arch = cone(
        q,
        ANKLE + vec3(0.001, -0.006, 0.014),
        vec3(0.097, 0.050, 0.088),
        0.0375,
        0.0320,
    );
    let toe = ellipsoid(q, vec3(0.099, 0.046, 0.101), vec3(0.0400, 0.0345, 0.0500));
    d = melt(d, melt(melt(heel, arch, 0.02), toe, 0.02), 0.03);
    both(d, 0.030 - q.y, 0.003)
}

/// How far a place is from the edge of the foot, seen from above.
fn foot_print(q: Vec3) -> f32 {
    let flat = vec3(q.x, 0.0, q.z);
    let front = cone(
        flat,
        vec3(0.095, 0.0, 0.052),
        vec3(0.100, 0.0, 0.110),
        0.0395,
        0.0410,
    );
    let back = cone(
        flat,
        vec3(0.090, 0.0, -0.036),
        vec3(0.092, 0.0, 0.040),
        0.0345,
        0.0330,
    );
    melt(front, back, 0.02)
}

/// A thick sole with a heel block and cuts for grip.
fn sole(q: Vec3) -> f32 {
    let print = foot_print(q);
    let up = 0.004 * step(0.09, 0.15, q.z); // The toes point up a little.
    let plate = both(print, (q.y - 0.0285 - up).abs() - 0.0075, 0.002);
    let grip = both(print + 0.0025, (q.y - 0.0110 - up).abs() - 0.0110, 0.002);
    let arch = boxy(q, vec3(0.09, 0.004, 0.020), vec3(0.08, 0.014, 0.017), 0.005);
    let cuts = ((q.z * 52.0).fract() - 0.5).abs() / 52.0 - 0.0026;
    let cuts = both(cuts, 0.026 - (q.x - 0.096).abs(), 0.001).max(q.y - 0.012);
    plate.min(carve(carve(grip, arch, 0.002), cuts, 0.001))
}

/// A cap of thick leather over the toes.
fn toe_cap(q: Vec3) -> f32 {
    let line = 0.098 + 9.0 * (q.x - 0.099).powi(2) - 0.35 * (q.y - 0.04);
    both(
        (boot(q) - 0.0015).abs() - 0.0028,
        (line - q.z).max(0.034 - q.y).max(q.y - 0.092),
        0.002,
    )
}

/// Straps around the boot: where they are, and their half width.
const STRAPS: [(f32, f32); 3] = [(0.122, 0.0085), (0.262, 0.0080), (0.345, 0.0080)];

fn straps(q: Vec3) -> f32 {
    let d = STRAPS
        .iter()
        .map(|(at, w)| (q.y - at + 0.16 * (q.z - ANKLE.z)).abs() - w)
        .fold(f32::MAX, f32::min);
    both((boot(q) - 0.0020).abs() - 0.0028, d, 0.0015)
}

/// Armour that follows the knee: a large plate, or the small one above it.
fn knee_plate(q: Vec3, large: bool) -> f32 {
    let c = shank(q.y);
    let x = (q.x - c.x).abs();
    let y = q.y - 0.508;
    let big = (x - 0.036)
        .max(x * 0.62 + y.abs() * 0.78 - 0.0500)
        .max(y - 0.046);
    let y = q.y - 0.583;
    let small = (x - 0.034)
        .max(x * 0.5 - y * 0.86 - 0.030)
        .max(y.abs() - 0.0165);
    let form = if large { big } else { small };
    // A ridge in the middle catches the light.
    let skin = leg_by(q, 0.0) - 0.0090 - 0.0080 * step(0.030, 0.0, x);
    both(skin - 0.0035, form.max(-(q.z - c.z)), 0.0025)
}

// ---- paint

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
                    let p = start - out * t.min(deep);
                    let (c, bias) = paint(p);
                    // Hollows are darker and edges lighter, as on real cloth, and no dye is quite even.
                    let n = slope(shape, p, 0.0015);
                    let e = 0.0065;
                    let deep = (1.0 - shape(p + n * e) / e).clamp(0.0, 1.0);
                    let high = (1.0 + shape(p - n * 0.004) / 0.004).clamp(0.0, 1.0);
                    let even = 0.95 + 0.10 * noise(p * 55.0);
                    let c = c * (even * (1.0 - 0.42 * deep) + 0.10 * high);
                    (c, bias - 0.16 * deep)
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
            flap(side * mix(0.045, who().across, q), v * who().long)
        };
        let out = move |u: f32, v: f32| -> Ink {
            let q = if side > 0.0 { u } else { 1.0 - u };
            let edge = (q * 0.30).min((1.0 - q) * 0.30).min((1.0 - v) * 0.44);
            let mut c = blend(
                rgb(who().main),
                rgb(who().main) * vec3(0.84, 0.68, 0.80),
                step(0.25, 1.0, v),
            );
            let fold = (q * 21.0 + 1.5 * (v * 3.0).sin()).sin() * step(0.05, 0.5, v) + 0.25 * v;
            let bias = if fold > 0.95 { 0.24 } else { 0.5 };
            if edge < 0.020 {
                c = rgb(who().pale);
            }
            if edge < 0.0045 || band(edge, 0.0205, 0.0016) {
                c = rgb(who().dark);
            }
            if band(edge, 0.028, 0.0011) {
                c = rgb(who().pale);
            }
            // Her number, large, on the left side.
            let at = vec2((0.55 - q) * 0.34, (0.60 - v) * 0.40);
            if side > 0.0 && print(who().number, at, 0.085)
                || side > 0.0 && print("TIDE WATCH", at + Vec2::Y * 0.060, 0.016)
            {
                c = rgb(who().pale);
            }
            (c, bias)
        };
        let inside = |u: f32, v: f32| -> Ink {
            let stripe = ((u * 0.5 + v) * 16.0).fract() < 0.10;
            (
                if stripe {
                    rgb(who().panel)
                } else {
                    rgb(who().dark)
                },
                0.5,
            )
        };
        all.extend(sheet_pair(
            page,
            (40, 64),
            (440, 650),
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
        let a = mix(-2.12, 2.12, u); // 0 is behind her.
        let front = step(1.0, 2.12, a.abs());
        let tip = (1.0 - ((a.abs() - 1.80) / 0.32).max(0.0).powi(2))
            .max(0.0)
            .sqrt();
        let r = mix(0.066, 0.094, v.powf(0.8)) + 0.008 * front * v;
        let high = mix(0.088, 0.066, front) * mix(0.25, 1.0, tip) * who().collar;
        vec3(
            a.sin() * r * 1.10,
            1.416 - 0.020 * front + high * v,
            -0.018 - a.cos() * r * 0.98 + 0.010 * front,
        )
    };
    let edge = |u: f32, v: f32| ((u.min(1.0 - u)) * 0.42).min((1.0 - v) * 0.085);
    let out = move |u: f32, v: f32| -> Ink {
        let e = edge(u, v);
        let c = if e < 0.0035 || band(e, 0.015, 0.0012) {
            who().dark
        } else if e < 0.015 {
            who().pale
        } else {
            who().main
        };
        (rgb(c), 0.5)
    };
    let inside = move |u: f32, v: f32| -> Ink {
        (
            rgb(if edge(u, v) < 0.004 {
                who().dark
            } else {
                who().pale
            }),
            0.47,
        )
    };
    sheet_pair(page, (18, 70), (900, 180), &at, &inside, &out, 0.006)
}

/// Letters as strokes on a field that is 4 wide and 6 high.
fn letter(c: char) -> &'static [&'static [(f32, f32)]] {
    match c {
        'A' => &[
            &[(0.0, 0.0), (0.0, 4.5), (1.5, 6.0), (4.0, 6.0), (4.0, 0.0)],
            &[(0.0, 2.6), (4.0, 2.6)],
        ],
        'C' => &[&[
            (4.0, 6.0),
            (1.5, 6.0),
            (0.0, 4.5),
            (0.0, 1.5),
            (1.5, 0.0),
            (4.0, 0.0),
        ]],
        'D' => &[&[
            (0.0, 0.0),
            (0.0, 6.0),
            (2.5, 6.0),
            (4.0, 4.5),
            (4.0, 1.5),
            (2.5, 0.0),
            (0.0, 0.0),
        ]],
        'E' => &[
            &[(4.0, 6.0), (0.0, 6.0), (0.0, 0.0), (4.0, 0.0)],
            &[(0.0, 3.0), (3.2, 3.0)],
        ],
        'H' => &[
            &[(0.0, 0.0), (0.0, 6.0)],
            &[(4.0, 0.0), (4.0, 6.0)],
            &[(0.0, 3.0), (4.0, 3.0)],
        ],
        'I' => &[&[(2.0, 0.0), (2.0, 6.0)]],
        'T' => &[&[(0.0, 6.0), (4.0, 6.0)], &[(2.0, 0.0), (2.0, 6.0)]],
        'W' => &[&[(0.0, 6.0), (0.8, 0.0), (2.0, 3.6), (3.2, 0.0), (4.0, 6.0)]],
        '0' => &[&[
            (1.3, 0.0),
            (0.0, 1.3),
            (0.0, 4.7),
            (1.3, 6.0),
            (2.7, 6.0),
            (4.0, 4.7),
            (4.0, 1.3),
            (2.7, 0.0),
            (1.3, 0.0),
        ]],
        '1' => &[&[(0.6, 4.6), (2.2, 6.0), (2.2, 0.0)]],
        '2' => &[&[
            (0.0, 4.6),
            (1.2, 6.0),
            (3.0, 6.0),
            (4.0, 4.8),
            (4.0, 3.9),
            (0.0, 0.0),
            (4.0, 0.0),
        ]],
        '3' => &[&[
            (0.0, 6.0),
            (4.0, 6.0),
            (1.8, 3.6),
            (3.0, 3.6),
            (4.0, 2.5),
            (4.0, 1.1),
            (2.9, 0.0),
            (1.0, 0.0),
            (0.0, 1.0),
        ]],
        '7' => &[&[(0.0, 6.0), (4.0, 6.0), (4.0, 4.9), (1.6, 0.0)]],
        _ => &[],
    }
}

/// Is this place inside the printed text? `at` is from its middle, and `high` is the size of a letter.
fn print(text: &str, at: Vec2, high: f32) -> bool {
    let dot = high / 7.0;
    let n = text.chars().count() as f32;
    let x = (at.x + at.y * 0.16) / dot + n * 2.9; // A little slanted.
    let p = vec2(x.rem_euclid(5.8) - 0.9, at.y / dot + 3.0);
    if x < 0.0 || !(-1.0..7.0).contains(&p.y) {
        return false;
    }
    let Some(c) = text.chars().nth((x / 5.8) as usize) else {
        return false;
    };
    letter(c).iter().any(|line| {
        line.windows(2).any(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            p.distance(a.lerp(b, t)) < 0.56
        })
    })
}

/// The sign on her back: a lighthouse in a ring, with two beams.
fn emblem(p: Vec2) -> Option<u32> {
    let r = p.length();
    if r > 1.0 {
        return None;
    }
    if r > 0.88 {
        return Some(who().dark);
    }
    let a = p.x.abs();
    let tower = p.y > -0.62 && p.y < 0.16 && a < mix(0.20, 0.12, (p.y + 0.62) / 0.78);
    if tower {
        return Some(if ((p.y + 0.62) * 5.2 + a * 0.5).fract() < 0.5 {
            who().dark
        } else {
            who().pale
        });
    }
    if band(p.y, 0.19, 0.03) && a < 0.18 || band(p.y, -0.66, 0.05) && a < 0.42 {
        return Some(who().dark);
    }
    if p.y > 0.22 && p.y < 0.42 && a < 0.10 {
        return Some(0xffd34f);
    }
    if p.y >= 0.42 && p.y < 0.60 && a < 0.15 * (0.60 - p.y) / 0.18 {
        return Some(who().dark);
    }
    let lamp = p - vec2(0.0, 0.32);
    if a > 0.14 && lamp.y.abs() < 0.05 + 0.24 * (a - 0.14) {
        return Some(who().main);
    }
    Some(who().pale)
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
        let mut c = rgb(who().dark);
        let front = p.z > -0.01;
        // A lighter part in the middle, which makes her look slim, with a thin bright line around it.
        let waist = mix(0.030, 0.062, step(1.10, 1.30, p.y)) * step(0.885, 1.04, p.y);
        if front && p.y > 0.90 && p.y < 1.425 {
            if q.x < waist {
                c = rgb(who().panel);
            }
            if band(q.x, waist, 0.0016) {
                c = rgb(who().glow);
            }
            if q.x < 0.0011 {
                c = rgb(who().deep);
            }
        }
        if p.y < 1.00 {
            // Panels that follow the muscles, as on real sports clothes.
            let c0 = shank(p.y.min(0.93));
            let turn = (q.x - c0.x).atan2(p.z - c0.z); // 0 in front, positive outside.
            let edge = mix(0.55, 1.25, step(0.56, 0.90, p.y));
            let end = mix(2.5, 2.1, step(0.56, 0.90, p.y));
            if turn > edge && turn < end {
                c = rgb(who().panel);
            }
            if band(turn, edge, 0.035) {
                c = rgb(who().glow);
            }
            if band(turn, edge + 0.16, 0.05) && p.y > 0.60 && p.y < 0.86 {
                c = rgb(who().pale);
            }
            if band(turn, -1.55, 0.02) {
                c = rgb(who().deep);
            }
        }
        if p.y > 1.462 {
            c = rgb(who().glow);
        } else if p.y > 1.454 {
            c = rgb(who().deep);
        }
        // Straps around the left leg, and a seam above the knee.
        if p.x > 0.0 && p.y < 0.90 {
            let y = p.y - 0.06 * (p.x - HIP.x);
            for at in [0.790, 0.755] {
                if band(y, at, 0.0095) {
                    c = rgb(if band(y, at, 0.0078) {
                        0x8a5430
                    } else {
                        who().deep
                    });
                }
            }
        }
        if band(p.y, 0.575, 0.0016) || band(p.y, 0.586, 0.0008) {
            c = rgb(who().glow);
        }
        (c, 0.5)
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
        let mut c = rgb(who().main);
        if p.z < -0.02
            && let Some(sign) = emblem(vec2(-p.x, p.y - 1.305) / 0.056)
        {
            return (rgb(sign), 0.5);
        }
        // A band across the chest and the back.
        let y = p.y - 0.10 * (q.x - 0.06).max(0.0);
        if p.z > -0.02 && band(y, 1.222, 0.0100) || p.z <= -0.02 && band(y, 1.222, 0.0115) {
            c = rgb(who().pale);
        }
        // A cream yoke over the shoulders, and a pocket with a flap on each side of the chest.
        // It ends before the sleeve begins, because the line where both meet moves with the arm.
        let yoke = -both(1.368 - p.y, q.x - 0.092, 0.012);
        if yoke > 0.0 {
            c = rgb(if yoke < 0.0018 {
                who().dark
            } else {
                who().pale
            });
        }
        if p.z > 0.0 && !band(q.x, 0.0, 0.066) {
            let a = vec2((q.x - 0.098).abs() - 0.017, (p.y - 1.262).abs() - 0.0205);
            let box_edge = a.x.max(a.y);
            let flap = p.y - 1.269 - 0.25 * (q.x - 0.098).abs();
            if box_edge < 0.0 && (box_edge > -0.0011 || flap.abs() < 0.0008) {
                c = rgb(who().main) * 0.36;
            }
            if p.x > 0.0 && flap > 0.002 && box_edge < -0.004 && band(p.y, 1.2775, 0.0015) {
                c = rgb(who().pale);
            }
        }
        if p.z < -0.02 {
            let at = vec2(-p.x, p.y - 1.2225);
            if print("TIDE WATCH", at, 0.0095) {
                c = rgb(who().dark);
            }
        }
        let to = y - 1.222;
        if band(to.abs(), if p.z > -0.02 { 0.0118 } else { 0.0133 }, 0.0015) {
            c = rgb(who().dark);
        }
        if band(q.x, 0.118, 0.0009) && p.y > 1.24 && p.y < 1.35 {
            c = rgb(who().main) * 0.5;
        }
        let bias = 0.5;
        (c, bias)
    };
    all.push((
        painted(page, mesh, &jacket, 2.1, &jacket_ink),
        trunk.clone(),
    ));
    let hem = skin("toon", &jacket_hem, low, high, 0.0022, &|_, _| {
        rgb(who().dark)
    })
    .lighter(0.00008)
    .inked(page.white());
    all.push((hem, trunk.clone()));
    if !who().sleeves {
        let mesh =
            skin("toon", &chest_plate, low, high, 0.0022, &|_, _| Vec3::ONE).lighter(0.00005);
        let ink = |p: Vec3| -> Ink {
            let (x, y) = (p.x.abs() - 0.064, p.y - 1.300);
            let edge = (x.abs() - 0.036)
                .max(y.abs() - 0.050)
                .max(x * 0.7 - y * 0.7 - 0.050)
                .max(x * 0.7 + y * 0.7 - 0.050);
            let mut c = if edge > -0.0025 {
                who().deep
            } else {
                who().pale
            };
            if p.x > 0.0 && print(who().number, vec2(p.x - 0.064, y - 0.010), 0.030) {
                c = who().deep;
            }
            if band(y, -0.030, 0.004) && edge < -0.006 {
                c = who().glow;
            }
            (rgb(c), 0.5)
        };
        all.push((painted(page, mesh, &chest_plate, 2.0, &ink), trunk.clone()));
    }
    if who().collar > 0.0 {
        for part in collar(page) {
            all.push((part, vec!["chest", "shoulder.l", "shoulder.r"]));
        }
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
    for (shape, color) in [(&belt as &Shape, who().deep), (&strap as &Shape, 0x6b4226)] {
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
    if who().name == "keeper" {
        for mesh in lantern(page, vec3(-0.168, 0.930, -0.045)) {
            all.push((mesh, vec!["hips"]));
        }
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
    if who().sleeves {
        let (low, high) = (vec3(0.05, 0.82, -0.11), vec3(0.50, 1.47, 0.10));
        let mesh = skin("toon", &sleeve, low, high, 0.0026, &|_, _| Vec3::ONE).lighter(0.00003);
        let sleeve_ink = |p: Vec3| -> Ink {
            let up = (ELBOW - SHOULDER).normalize();
            let (t, s) = ((p - SHOULDER).dot(up), (p - ELBOW).dot(arm_way()));
            let mut c = rgb(who().main);
            if band(t, 0.128, 0.011) || band(t, 0.158, 0.005) {
                c = rgb(who().pale);
            }
            if band((t - 0.128).abs(), 0.0125, 0.0014) {
                c = rgb(who().dark);
            }
            // The sign of the keepers on the upper arm.
            let out = vec3(0.80, 0.55, 0.0).normalize();
            if (p - SHOULDER - up * t).dot(out) > 0.0
                && let Some(sign) = emblem(vec2(p.z - SHOULDER.z + 0.008, 0.076 - t) / 0.027)
            {
                return (rgb(sign), 0.5);
            }
            if s > 0.160 {
                c = rgb(if s < 0.163 { who().dark } else { who().pale });
            }
            (c, 0.5)
        };
        pair(
            painted(page, mesh, &sleeve, 1.6, &sleeve_ink),
            &["shoulder.l", "upper_arm.l", "forearm.l"],
            &["shoulder.r", "upper_arm.r", "forearm.r"],
        );
        let mesh = skin("toon", &cuff, low, high, 0.0020, &|_, _| rgb(who().dark))
            .lighter(0.00008)
            .inked(page.white());
        pair(mesh, &["forearm.l"], &["forearm.r"]);
    } else {
        let (low, high) = (vec3(0.05, 0.90, -0.12), vec3(0.45, 1.47, 0.10));
        let skin_row = page.tile(64, 8, |u, _| {
            (
                blend(rgb(who().skin), rgb(who().skin) * vec3(0.92, 0.72, 0.66), u),
                0.5,
            )
        });
        let mut mesh =
            skin("skin", &arm, low, high, 0.0022, &|_, _| vec3(0.0, 1.0, 1.0)).lighter(0.00003);
        mesh.lines = mesh.normals.clone();
        for i in 0..mesh.points.len() {
            let red = bell(
                mesh.points[i].distance(ELBOW - vec3(0.0, 0.0, 0.030)),
                0.022,
            );
            mesh.uvs[i] = skin_row.at(0.02 + 0.9 * red, 0.5);
        }
        pair(
            mesh,
            &["upper_arm.l", "forearm.l"],
            &["upper_arm.r", "forearm.r"],
        );
        // A band around the upper arm, and plates over the shoulder that move as one hard piece.
        let wrap = |q: Vec3| {
            let t = (q - SHOULDER).dot((ELBOW - SHOULDER).normalize());
            both(
                (arm(q) - 0.0015).abs() - 0.0025,
                (t - 0.140).abs() - 0.011,
                0.002,
            )
        };
        let mesh = skin("toon", &wrap, low, high, 0.0020, &|_, _| rgb(who().pale))
            .lighter(0.00006)
            .inked(page.white());
        pair(
            mesh,
            &["upper_arm.l", "forearm.l"],
            &["upper_arm.r", "forearm.r"],
        );
        let (low, high) = (vec3(0.03, 1.26, -0.13), vec3(0.24, 1.50, 0.11));
        for k in 0..3 {
            let plate = move |q: Vec3| shoulder_plate(q, k);
            let plate_ink = move |p: Vec3| -> Ink {
                let t = plate_line(p, k);
                let c = if t > -0.0035 {
                    who().deep
                } else if t > -0.0105 {
                    who().glow
                } else if k == 0 {
                    who().main
                } else {
                    who().pale
                };
                (rgb(c), 0.5)
            };
            let mesh = skin("toon", &plate, low, high, 0.0021, &|_, _| Vec3::ONE).lighter(0.00005);
            pair(
                painted(page, mesh, &plate, 1.4, &plate_ink),
                &["deltoid.l"],
                &["deltoid.r"],
            );
        }
    }
    let (low, high) = (vec3(0.005, 0.0, -0.13), vec3(0.17, 0.48, 0.18));
    let mesh = skin("toon", &boot, low, high, 0.0024, &|_, _| Vec3::ONE).lighter(0.00006);
    let boot_ink = |p: Vec3| -> Ink {
        let mut c = rgb(who().pale);
        let x = p.x - shank(p.y).x;
        let front = p.z > shank(p.y).z;
        // A dark tongue with laces runs down the front.
        let wide = mix(0.013, 0.018, step(0.1, 0.42, p.y));
        if front && p.y > 0.085 && p.y < 0.405 {
            if x.abs() < wide {
                let k = ((p.y - 0.7 * x.abs()) * 44.0).fract();
                c = rgb(if k < 0.20 { who().pale } else { who().dark });
            }
            if band(x.abs(), wide, 0.0014) {
                c = rgb(who().deep);
            }
        }
        // The edge of the shaft is turned over.
        let rim = 0.412 + 0.030 * step(0.0, 0.05, p.z - shank(p.y).z);
        if p.y > rim {
            c = rgb(if p.y < rim + 0.0032 {
                who().dark
            } else {
                who().main
            });
        }
        // A seam goes up each side, and a dark panel covers the calf.
        let back = shank(p.y).z - 0.010 - p.z;
        if p.y > 0.115 && p.y < rim {
            if back > 0.004 {
                c = rgb(who().dark);
            } else if back > 0.0 {
                c = rgb(who().glow);
            }
        }
        if p.y < 0.115 {
            let heel = p.z + 0.030 + 0.25 * (p.y - 0.03);
            if heel < 0.0 {
                c = rgb(who().dark);
            } else if heel < 0.0016 || band(p.y, 0.072 - 0.10 * (p.z - 0.02), 0.0009) && p.z < 0.09
            {
                c = rgb(0x9a8f86);
            }
        }
        let crease = ((p.y * 190.0 + (p.z - ANKLE.z) * 46.0).sin() * 0.5 + 0.5)
            * step(0.20, 0.15, p.y)
            * step(0.088, 0.115, p.y);
        let bias = if crease > 0.72 { 0.24 } else { 0.5 };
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
        vec3(0.03, -0.006, -0.10),
        vec3(0.17, 0.05, 0.18),
        0.0017,
        &|p, _| rgb(if p.y > 0.0215 { who().main } else { who().deep }),
    );
    pair(
        mesh.lighter(0.00008).inked(page.white()),
        &["foot.l"],
        &["foot.r"],
    );
    // Each plate is one hard piece, so it belongs to one bone only.
    let (low, high) = (vec3(0.02, 0.43, -0.03), vec3(0.17, 0.64, 0.17));
    let plate = |q: Vec3| knee_plate(q, true);
    let mesh = skin("toon", &plate, low, high, 0.0017, &|_, _| Vec3::ONE).lighter(0.00004);
    let plate_ink = |p: Vec3| -> Ink {
        let x = (p.x - shank(p.y).x).abs();
        let y = p.y - 0.508;
        let edge = (x - 0.036)
            .max(x * 0.62 + y.abs() * 0.78 - 0.0500)
            .max(y - 0.046);
        let c = if edge > -0.0060 {
            who().main
        } else if edge > -0.0074 {
            who().dark
        } else {
            who().pale
        };
        (rgb(c), 0.5)
    };
    pair(
        painted(page, mesh, &plate, 1.6, &plate_ink),
        &["knee.l"],
        &["knee.r"],
    );
    let plate = |q: Vec3| knee_plate(q, false);
    let mesh = skin("toon", &plate, low, high, 0.0017, &|_, _| rgb(who().deep)).lighter(0.00004);
    pair(mesh.inked(page.white()), &["thigh.l"], &["thigh.r"]);
    #[allow(clippy::type_complexity)] // A table, and not a type for other code.
    let small: [(&Shape, f32, &Paint, &[&'static str], &[&'static str]); 2] = [
        (
            &straps,
            0.0017,
            &|_, _| rgb(0x6b4226),
            &["shin.l", "foot.l"],
            &["shin.r", "foot.r"],
        ),
        (
            &toe_cap,
            0.0017,
            &|_, _| rgb(who().dark),
            &["foot.l"],
            &["foot.r"],
        ),
    ];
    for (shape, cell, paint, left, right) in small {
        let mesh = skin(
            "toon",
            shape,
            vec3(0.02, 0.0, -0.13),
            vec3(0.17, 0.64, 0.17),
            cell,
            paint,
        );
        pair(mesh.lighter(0.00008).inked(page.white()), left, right);
    }
    for (at, _) in STRAPS {
        // A buckle on the outer side of each strap.
        let c = shank(at);
        let out = vec3(0.90, 0.0, 0.44).normalize();
        let mut t = 0.02;
        while boot(c + out * t) < 0.0045 && t < 0.1 {
            t += 0.0005;
        }
        let c = c + out * t - Vec3::Y * 0.16 * (c.z + out.z * t - ANKLE.z);
        let back = turn(0.0, out.x.atan2(out.z).to_degrees(), 0.0).transpose();
        let shape = move |p: Vec3| {
            let q = back * (p - c);
            let plate = boxy(q, Vec3::ZERO, vec3(0.0110, 0.0125, 0.0026), 0.002);
            let hole = boxy(q, Vec3::ZERO, vec3(0.0065, 0.0078, 0.0060), 0.001);
            carve(plate, hole, 0.001).min(boxy(q, Vec3::ZERO, vec3(0.0018, 0.0100, 0.0022), 0.001))
        };
        pair(
            thing(page, &shape, c, 0.022, 0.0011, &brass),
            &["shin.l", "foot.l"],
            &["shin.r", "foot.r"],
        );
    }
    all
}

/// Armour over the chest of the jacket.
fn chest_plate(p: Vec3) -> f32 {
    let x = p.x.abs() - 0.064;
    let y = p.y - 1.300;
    let form = (x.abs() - 0.036)
        .max(y.abs() - 0.050)
        .max(x * 0.7 - y * 0.7 - 0.050)
        .max(x * 0.7 + y * 0.7 - 0.050);
    both(
        (jacket_solid(p) - 0.0035).abs() - 0.0045,
        form.max(-p.z),
        0.003,
    )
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
            thing(page, &cup, c, 0.11, 0.0015, &|_, _| rgb(who().pale)),
            "toon",
        ),
        (
            thing(page, &hoop, c, 0.05, 0.0013, &|_, _| rgb(who().main)),
            "toon",
        ),
        (
            thing(page, &light, c, 0.04, 0.0012, &|p, _| {
                blend(rgb(0x5fe3ea), rgb(0xd6ffff), step(0.000, 0.009, (p - c).y))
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
        .min(crate::hand::closed(q))
        .min(suit(p))
        .min(boot(q))
        .min(jacket(p))
        .min(belt_line(p))
}

fn belt_line(p: Vec3) -> f32 {
    both(body(p) - 0.010, (p.y - 1.062).abs() - 0.015, 0.003)
}

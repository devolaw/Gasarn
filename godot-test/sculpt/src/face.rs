//! Maren's head, drawn in the way of anime games: a calm face, large eyes that lie deep behind lashes that
//! stand out, and features that are painted with clean edges.
//!
//! The way of building (a head from tables of widths, light from a simple egg, hollow eyes under a ledge of
//! lashes) and the first version of the tables come from the MIT licensed skill
//! https://github.com/aimrdy/anime-characters. See THIRD_PARTY.md.
//!
//! Measures here are in head units: the crown is at 1, the chin at -1, and the face looks to +z.
use crate::draw::*;
use crate::model::*;
use crate::shape::*;
use crate::who::who;
use glam::{Vec2, Vec3, vec2, vec3};
use std::sync::LazyLock;

pub const UNIT: f32 = 0.1150;
pub const HEAD: Vec3 = vec3(0.0, 1.612, 0.004);

pub fn world(p: Vec3) -> Vec3 {
    HEAD + p * UNIT
}

fn bell(x: f32, m: f32, w: f32) -> f32 {
    (-((x - m) / w).powi(2)).exp()
}

struct Head {
    wide: Table,
    front: Table,
    back: Table,
    middle: Table,
    line: Table,
    ridge: Table,
    jaw: Table,
    neck_wide: Table,
    neck_front: Table,
    neck_back: Table,
}

/// The width of the head, with a stronger or a finer jaw.
fn shaped(rows: &[(f32, f32)]) -> Table {
    let jaw = |y: f32| mix(1.0, who().jaw, step(-0.30, -0.75, y));
    Table::new(
        &rows
            .iter()
            .map(|(y, w)| (*y, w * jaw(*y)))
            .collect::<Vec<_>>(),
    )
}

/// The edge of a lid. Its corners stay, and the middle opens as far as this person's eyes do.
fn lid(rows: &[(f32, f32)]) -> Table {
    let corner = |x: f32| mix(-0.055, 0.0, (x - INNER) / (OUTER - INNER));
    let open = |x: f32, y: f32| corner(x) + (y - corner(x)) * who().lid;
    Table::new(
        &rows
            .iter()
            .map(|(x, y)| (*x, open(*x, *y)))
            .collect::<Vec<_>>(),
    )
}

static HEAD_TABLES: LazyLock<Head> = LazyLock::new(|| Head {
    wide: shaped(&[
        (1.0, 0.05),
        (0.97, 0.24),
        (0.8, 0.53),
        (0.5, 0.69),
        (0.2, 0.715),
        (-0.08, 0.692),
        (-0.28, 0.662),
        (-0.42, 0.622),
        (-0.56, 0.572),
        (-0.7, 0.486),
        (-0.8, 0.396),
        (-0.88, 0.305),
        (-0.94, 0.222),
        (-1.0, 0.135),
        (-1.1, 0.1),
    ]),
    front: Table::new(&[
        (1.0, 0.05),
        (0.8, 0.5),
        (0.5, 0.745),
        (0.2, 0.825),
        (0.03, 0.822),
        (-0.12, 0.786),
        (-0.3, 0.765),
        (-0.42, 0.768),
        (-0.55, 0.768),
        (-0.66, 0.764),
        (-0.74, 0.756),
        (-0.82, 0.746),
        (-0.9, 0.734),
        (-0.95, 0.712),
        (-1.0, 0.655),
        (-1.1, 0.47),
    ]),
    back: Table::new(&[
        (1.0, -0.15),
        (0.8, -0.56),
        (0.5, -0.74),
        (0.2, -0.84),
        (-0.1, -0.83),
        (-0.35, -0.75),
        (-0.55, -0.62),
        (-0.8, -0.4),
        (-1.1, -0.2),
    ]),
    middle: Table::new(&[
        (1.0, -0.05),
        (0.2, -0.08),
        (-0.3, -0.04),
        (-0.5, -0.02),
        (-0.6, 0.02),
        (-0.7, 0.1),
        (-0.8, 0.2),
        (-0.9, 0.32),
        (-1.0, 0.45),
        (-1.1, 0.45),
    ]),
    // The profile: a hollow at the eyes, a small nose, and one soft stroke over the lips to the chin.
    line: Table::new(&[
        (-0.08, 0.806),
        (-0.2, 0.796),
        (-0.29, 0.793),
        (-0.36, 0.806),
        (-0.43, 0.842),
        (-0.475, 0.882),
        (-0.505, 0.902),
        (-0.53, 0.89),
        (-0.555, 0.852),
        (-0.6, 0.828),
        (-0.655, 0.828),
        (-0.69, 0.834),
        (-0.742, 0.822),
        (-0.79, 0.826),
        (-0.83, 0.796),
        (-0.865, 0.784),
        (-0.91, 0.78),
        (-0.95, 0.758),
        (-1.0, 0.685),
        (-1.1, 0.5),
    ]),
    ridge: Table::new(&[
        (-0.08, 0.05),
        (-0.3, 0.05),
        (-0.42, 0.056),
        (-0.5, 0.07),
        (-0.56, 0.085),
        (-0.62, 0.13),
        (-0.7, 0.17),
        (-0.82, 0.17),
        (-1.1, 0.15),
    ]),
    jaw: Table::new(&[
        (-0.95, -0.22),
        (-0.8, -0.34),
        (-0.6, -0.46),
        (-0.4, -0.50),
        (-0.2, -0.51),
        (-0.08, -0.53),
        (0.0, -0.58),
        (0.12, -0.705),
        (0.275, -0.84),
        (0.42, -0.920),
        (0.6, -0.995),
        (0.95, -1.035),
    ]),
    neck_wide: Table::new(&[
        (-1.9, 0.30),
        (-1.7, 0.27),
        (-1.27, 0.232),
        (-1.08, 0.220),
        (-0.9, 0.228),
        (-0.65, 0.275),
        (-0.3, 0.33),
    ]),
    neck_front: Table::new(&[
        (-1.9, 0.05),
        (-1.3, 0.075),
        (-1.1, 0.13),
        (-0.9, 0.2),
        (-0.7, 0.25),
        (-0.3, 0.27),
    ]),
    neck_back: Table::new(&[
        (-1.9, -0.5),
        (-1.3, -0.465),
        (-1.1, -0.405),
        (-0.9, -0.37),
        (-0.6, -0.385),
        (-0.3, -0.46),
    ]),
});

/// The line between her lips, and where it ends.
const MOUTH: f32 = -0.742;
const LIPS: f32 = 0.094;

fn bow(x: f32) -> f32 {
    MOUTH + 0.9 * x * x + 0.007 * bell(x, 0.0, 0.020) - 0.007 * (1.0 - (x / LIPS).powi(2)).max(0.0)
}

fn relief(t: &Head, x: f32, y: f32) -> f32 {
    let a = x.abs();
    let nose = if y > -0.08 {
        0.0
    } else {
        (t.line.at(y) - t.front.at(y))
            * step(-0.08, -0.16, y)
            * bell(x, 0.0, t.ridge.at(y) * who().nose)
    };
    // The wings of the nose, and the small groove above the lip.
    let wings = 0.026 * bell(a, 0.050, 0.026) * bell(y, -0.508, 0.026)
        - 0.006 * bell(a, 0.0, 0.022) * bell(y, -0.625, 0.040);
    // Lips: the upper one is thin with a small bow, the lower one is fuller.
    let on = step(1.05, 0.55, a / LIPS);
    let line = bow(x);
    let lips = on
        * who().lips
        * (0.021 * bell(y, line + 0.024, 0.021) * (1.0 - 0.14 * bell(x, 0.0, 0.020))
            + 0.030 * bell(y, line - 0.032, 0.025)
            - 0.012 * bell(y, line - 0.078, 0.022))
        - 0.016 * step(1.12, 0.9, a / LIPS) * bell(y, line, 0.0070)
        - 0.016 * bell(a, LIPS + 0.006, 0.026) * bell(y, line, 0.030);
    // The lid: round over the eye, with a fold above it, and a soft pad below.
    let e = to_eye(vec2(x, y));
    let lid = if e.x > INNER - 0.05 && e.x < OUTER + 0.08 && y > -0.62 && y < 0.1 {
        let k = e.x.clamp(INNER, OUTER);
        let ends = step(INNER - 0.05, INNER + 0.06, e.x) * step(OUTER + 0.08, OUTER - 0.05, e.x);
        let up = e.y - UPPER.at(k);
        let down = LOWER.at(k) - e.y;
        ends * (0.011 * bell(up, 0.018, 0.026) - 0.010 * bell(up, 0.056, 0.012)
            + 0.005 * bell(up, 0.100, 0.040)
            + 0.005 * bell(down, 0.014, 0.018))
    } else {
        0.0
    };
    nose + wings + lips + lid
        - 0.042 * bell(a, 0.165, 0.085) * bell(y, -0.285, 0.14)
        - 0.028 * bell(a, 0.40, 0.22) * bell(y, -0.17, 0.16)
        - 0.026 * bell(a, 0.50, 0.18) * bell(y, -0.34, 0.15)
        + 0.042 * bell(a, 0.43, 0.17) * bell(y, -0.515, 0.13)
        + 0.010 * bell(a, 0.30, 0.22) * bell(y, 0.02, 0.10)
        - 0.030 * bell(a, 0.33, 0.13) * bell(y, -0.735, 0.11)
}

fn slice(t: &Head, p: Vec3) -> f32 {
    let (x, y, mut z) = (p.x, p.y, p.z);
    let (w, m) = (t.wide.at(y), t.middle.at(y));
    if z > m {
        z -= relief(t, x, y) * step(m, m + 0.3, z);
    }
    let d = if z > m {
        t.front.at(y) - m
    } else {
        m - t.back.at(y)
    };
    let e = if z > m { 2.4 } else { 2.1 };
    let r = vec2(x, z - m).length();
    let rho = ((x.abs() / w).powf(e) + ((z - m).abs() / d).powf(e)).powf(1.0 / e);
    if rho < 1e-4 {
        -w.min(d)
    } else {
        (rho - 1.0) * r / rho
    }
}

/// The skull with the face, in head units.
fn skull(p: Vec3) -> f32 {
    let t = &*HEAD_TABLES;
    let q = slice(t, p);
    let g = (slice(t, p + Vec3::Y * 0.01) - q) / 0.01;
    let d = q / (1.0 + (g * g).min(9.0)).sqrt();
    let soft = mix(
        mix(0.3, 0.1, step(-0.5, -0.1, p.z)),
        0.035,
        step(0.3, 0.55, p.z),
    );
    both(d, (t.jaw.at(p.z) - p.y) * 0.9, soft)
}

fn neck(p: Vec3) -> f32 {
    let t = &*HEAD_TABLES;
    let (f, b) = (t.neck_front.at(p.y), t.neck_back.at(p.y));
    let (m, d) = ((f + b) / 2.0, (f - b) / 2.0);
    let w = t.neck_wide.at(p.y);
    let rho = vec2(p.x / w, (p.z - m) / d).length();
    if rho < 1e-4 {
        -w
    } else {
        (rho - 1.0) * vec2(p.x, p.z - m).length() / rho
    }
}

fn bust(p: Vec3) -> f32 {
    let h = skull(p);
    if p.y > -0.2 {
        return h;
    }
    melt(
        h,
        neck(p),
        0.13 + 0.10 * step(-0.15, -0.45, p.z) + 0.08 * step(0.02, 0.16, p.z),
    )
}

/// Head and neck in metres, for shadows and for clothes that must not touch.
pub fn head_shape(p: Vec3) -> f32 {
    bust((p - HEAD) / UNIT) * UNIT
}

/// How much the neck carries of a place. Everything above the line of the jaw is one hard skull, or the
/// lips would move and the teeth behind them would not.
pub fn on_neck(p: Vec3) -> f32 {
    let q = (p - HEAD) / UNIT;
    let q = q * 2.0 - form(q); // Where this place was before the face got its own form.
    step(0.03, 0.45, HEAD_TABLES.jaw.at(q.z) - q.y)
}

/// Gives the finished face its own bones: a broad jaw, a long chin, narrow eyes. Eyes, lashes and teeth go
/// through the same push, so all of them still fit. In head units.
fn form(q: Vec3) -> Vec3 {
    let f = &who().form;
    let mut p = q;
    let near = |c: Vec2, r: f32| {
        let side = vec2(c.x * q.x.signum(), c.y);
        step(r, r * 0.35, vec2(q.x, q.y).distance(side)) * step(0.0, 0.35, q.z)
    };
    let pull = |p: &mut Vec3, c: Vec2, by: Vec2, k: f32| {
        let c = vec2(c.x * q.x.signum(), c.y);
        p.x += (q.x - c.x) * (by.x - 1.0) * k;
        p.y += (q.y - c.y) * (by.y - 1.0) * k;
    };
    let eye = near(EYE, 0.46);
    pull(&mut p, EYE, Vec2::from(f.eye), eye);
    p.x += f.apart * q.x.signum() * eye;
    pull(
        &mut p,
        vec2(0.0, -0.545),
        Vec2::splat(f.nose),
        near(vec2(0.0, -0.545), 0.17),
    );
    let lips = near(vec2(0.0, MOUTH), 0.24);
    pull(
        &mut p,
        vec2(0.0, MOUTH),
        vec2(f.mouth, mix(1.0, f.mouth, 0.5)),
        lips,
    );
    // The outline: cheekbones, the corner of the jaw, and the chin.
    let out = step(0.10, 0.40, q.x.abs());
    let head = step(-1.35, -1.05, q.y) * step(-0.55, 0.05, q.z);
    let cheek = bell(q.y, -0.35, 0.24) * (f.cheek - 1.0) * out;
    let jaw = bell(q.y, -0.80, 0.22) * (f.jaw - 1.0) * out;
    let chin = bell(q.y, -1.02, 0.11) * (f.chin - 1.0) * step(0.15, 0.5, q.z);
    p.x *= 1.0 + (cheek + jaw + chin) * head;
    p.y -= f.longer * step(-0.55, -0.95, q.y) * step(-1.5, -1.1, q.y) * step(-0.3, 0.4, q.z);
    let neck = (f.neck - 1.0) * step(-0.95, -1.15, q.y) * step(-1.72, -1.45, q.y);
    p.x *= 1.0 + neck;
    p.z = mix(p.z, -0.2 + (p.z + 0.2) * (1.0 + neck), step(0.45, 0.2, q.z));
    p
}

/// How far to the front the face is, at a place seen from the front.
fn face_z(x: f32, y: f32) -> f32 {
    let t = &*HEAD_TABLES;
    let m = t.middle.at(y);
    let k = (1.0 - (x.abs() / t.wide.at(y)).powf(2.4)).max(0.0);
    m + (t.front.at(y) - m) * k.powf(1.0 / 2.4) + relief(t, x, y)
}

// ---- eyes

const EYE: Vec2 = vec2(0.360, -0.305);
const WIDE: f32 = 1.0;
const HIGH: f32 = 1.0;
const INNER: f32 = -0.190;
const OUTER: f32 = 0.200;

static UPPER: LazyLock<Table> = LazyLock::new(|| {
    lid(&[
        (INNER, -0.055),
        (-0.165, 0.002),
        (-0.11, 0.064),
        (-0.04, 0.094),
        (0.03, 0.099),
        (0.10, 0.083),
        (0.16, 0.046),
        (OUTER, 0.000),
    ])
});
static LOWER: LazyLock<Table> = LazyLock::new(|| {
    lid(&[
        (INNER, -0.055),
        (-0.17, -0.076),
        (-0.12, -0.097),
        (-0.05, -0.110),
        (0.03, -0.113),
        (0.10, -0.101),
        (0.16, -0.066),
        (OUTER, 0.000),
    ])
});

/// Below 0 is the opening between the lids.
fn opening(p: Vec2) -> f32 {
    let e = to_eye(p);
    let x = e.x.clamp(INNER, OUTER);
    (e.y - UPPER.at(x))
        .max(LOWER.at(x) - e.y)
        .max((e.x - x).abs())
}

// ---- the mouth

/// How far the lower lip goes down when she shouts.
fn gap(x: f32) -> f32 {
    0.105 * (1.0 - (x / LIPS).powi(2)).max(0.0).powf(0.62)
}

/// How far a place of the closed face goes down when the mouth opens.
fn drop(p: Vec3) -> f32 {
    let line = bow(p.x.clamp(-LIPS, LIPS));
    if p.y > line || p.z < -0.2 {
        return 0.0;
    }
    let lip = gap(p.x) * step(-0.92, -0.76, p.y);
    let jaw = 0.078
        * bell(p.x, 0.0, 0.46)
        * step(-0.74, -0.92, p.y)
        * step(-1.45, -1.03, p.y)
        * step(-0.15, 0.45, p.z);
    lip + jaw
}

/// From the open face to the closed one. The model is made with an open mouth, and then it is shut.
fn shut(p: Vec3) -> Vec3 {
    let line = bow(p.x.clamp(-LIPS, LIPS));
    if p.y >= line || p.z < -0.2 {
        return p;
    }
    if p.y > line - gap(p.x) && p.x.abs() < LIPS {
        return vec3(p.x, line, p.z);
    }
    let mut y = p.y;
    for _ in 0..12 {
        y = (p.y + drop(vec3(p.x, y.min(line - 1e-4), p.z))).min(line);
    }
    vec3(p.x, y, p.z)
}

/// The hollow of the open mouth.
fn hollow(p: Vec3) -> f32 {
    let line = bow(p.x.clamp(-LIPS, LIPS));
    let d = (p.y - line)
        .max(line - gap(p.x) - p.y)
        .max(p.x.abs() - LIPS);
    d.max(0.40 - p.z)
}

/// How deep behind the lips the dark of the mouth begins.
const RIM: f32 = 0.010;

/// Points that are almost at the edge of a lip or a lid go exactly there, which makes the edge clean.
fn on_edge(mut q: Vec3) -> Vec3 {
    const NEAR: f32 = 0.0055;
    if q.z < face_z(q.x, q.y) - 0.03 {
        return q;
    }
    if q.x.abs() < LIPS {
        let line = bow(q.x);
        for y in [line, line - gap(q.x)] {
            if (q.y - y).abs() < NEAR {
                q.y = y;
                let rim = face_z(q.x, MOUTH) - RIM;
                if (q.z - rim).abs() < 0.010 {
                    q.z = rim;
                }
                return q;
            }
        }
    }
    let e = to_eye(vec2(q.x, q.y));
    if e.x > INNER && e.x < OUTER {
        for y in [UPPER.at(e.x), LOWER.at(e.x)] {
            if (e.y - y).abs() < NEAR {
                q.y += (y - e.y) * HIGH;
                return q;
            }
        }
    }
    q
}

/// How far a place of the closed face moves in each expression, in head units. The first one is the
/// open mouth, which `head` knows better.
fn moods(p: Vec3) -> [Vec3; 3] {
    let (a, s) = (p.x.abs(), p.x.signum());
    let front = step(0.0, 0.35, p.z);
    let near = |x: f32, y: f32, r: f32| bell(vec2(a - x, p.y - y).length(), 0.0, r) * front;
    let corner = near(LIPS + 0.01, MOUTH, 0.062);
    let cheek = near(0.37, -0.52, 0.14);
    let in_brow = near(0.19, -0.05, 0.13);
    let out_brow = near(0.47, -0.02, 0.15);
    let low_lid = near(0.36, -0.44, 0.10) * step(-0.395, -0.43, p.y);
    [
        vec3(s * 0.026, 0.036, -0.012) * corner
            + vec3(s * 0.006, 0.020, 0.010) * cheek
            + vec3(0.0, 0.012, 0.0) * low_lid
            + vec3(0.0, 0.010, 0.0) * (in_brow + out_brow),
        vec3(-s * 0.036, -0.064, 0.014) * in_brow
            + vec3(0.0, -0.012, 0.0) * out_brow
            + vec3(s * 0.016, -0.014, -0.004) * corner
            + vec3(0.0, 0.014, 0.004) * cheek
            + vec3(0.0, 0.010, 0.0) * low_lid
            + vec3(0.0, 0.010, 0.004) * near(0.055, -0.50, 0.05),
        vec3(0.0, 0.066, 0.0) * in_brow + vec3(0.0, 0.050, 0.0) * out_brow,
    ]
}

fn give_moods(mesh: &mut Mesh, open: impl Fn(Vec3) -> Vec3) {
    let all: Vec<[Vec3; 4]> = mesh
        .points
        .iter()
        .map(|p| {
            let q = (*p - HEAD) / UNIT;
            let [a, b, c] = moods(q);
            [open(q) * UNIT, a * UNIT, b * UNIT, c * UNIT]
        })
        .collect();
    mesh.moves = std::array::from_fn(|k| all.iter().map(|m| m[k]).collect());
}

/// Where a place of the eye is on the face, for her left side.
fn on_face(x: f32, y: f32) -> Vec2 {
    vec2(EYE.x + WIDE * x, EYE.y + HIGH * y + who().tilt * x)
}

fn to_eye(p: Vec2) -> Vec2 {
    let x = (p.x.abs() - EYE.x) / WIDE;
    vec2(x, (p.y - EYE.y - who().tilt * x) / HIGH)
}

/// A place on the eye, `out` in front of the skin. Beyond the outer corner it leaves the round of the face.
fn spot(x: f32, y: f32, out: f32) -> Vec3 {
    let p = on_face(x, y);
    let last = EYE.x + WIDE * 0.19;
    let k = p.x.min(last);
    let e = 1e-3;
    let dx = (face_z(k + e, p.y) - face_z(k - e, p.y)) / (2.0 * e);
    let dy = (face_z(k, p.y + e) - face_z(k, p.y - e)) / (2.0 * e);
    let n = vec3(-dx * 0.6, -dy * 0.6, 1.0).normalize();
    vec3(p.x, p.y, face_z(k, p.y) + dx.max(-1.5) * (p.x - k)) + n * out
}

/// The heavy line of the upper lashes: it stands out like a ledge and ends in a wing.
fn lashes() -> Vec<Mesh> {
    let band = Table::new(&[
        (0.0, 0.08),
        (0.10, 0.28),
        (0.3, 0.60),
        (0.5, 0.86),
        (0.68, 1.0),
        (0.80, 0.90),
        (0.9, 0.55),
        (1.0, 0.02),
    ]);
    let ledge = Table::new(&[
        (0.0, 0.004),
        (0.2, 0.012),
        (0.45, 0.028),
        (0.75, 0.044),
        (1.0, 0.050),
    ]);
    let (wing, rise) = (0.262, 0.020);
    let line = move |t: f32| {
        let x = mix(INNER, wing, t);
        if x < 0.165 {
            return vec2(x, UPPER.at(x) - 0.002);
        }
        let s = (x - 0.165) / (wing - 0.165);
        vec2(
            x,
            UPPER.at(0.165) - 0.002 + (x - 0.165) * -0.62 * (1.0 - 0.75 * s) + rise * s * s,
        )
    };
    let mut points = Vec::new();
    let rows = 64;
    for j in 0..rows {
        let t = j as f32 / (rows - 1) as f32;
        let (p, e) = (line(t), 0.004);
        let way = (line((t + e).min(1.0)) - line((t - e).max(0.0))).normalize();
        let k = 0.034 * band.at(t);
        let f = ledge.at(t);
        for (h, out) in [
            (-0.006, -0.014),
            (-0.008, 0.004 + f * 0.4),
            (k * 0.3, f),
            (k * 0.75, f * 0.72),
            (k, 0.004),
            (k * 0.55, -0.012),
        ] {
            let h = h * if t > 0.8 {
                mix(1.0, band.at(t), (t - 0.8) * 5.0)
            } else {
                1.0
            };
            points.push(world(spot(p.x - way.y * h * 0.8, p.y + way.x * h, out)));
        }
    }
    let n = points.len();
    let mut all = vec![grid("lash", (rows, 6), true, points, vec![Vec2::ZERO; n])];
    // Single lashes sweep out of the line, longer to the outside, and a few fine ones grow below.
    #[allow(clippy::type_complexity)] // A table, and not a type for other code.
    let mut single: Vec<([f32; 2], [f32; 2], [f32; 2], f32)> = Vec::new();
    for i in 0..5 {
        let u = i as f32 / 4.0;
        let at = line(mix(0.40, 0.80, u));
        let long = mix(0.028, 0.048, u) * (0.85 + 0.3 * (i % 2) as f32);
        let way = vec2(mix(0.45, 0.95, u), mix(0.85, 0.42, u)).normalize();
        let b = at + way * long * 0.55 + Vec2::Y * 0.008 * band.at(mix(0.40, 0.80, u));
        let c = at + way * long + Vec2::Y * mix(0.016, 0.014, u);
        single.push((at.into(), b.into(), c.into(), mix(0.0050, 0.0068, u)));
    }
    for (x, long) in [(0.035, 0.018), (0.075, 0.022), (0.112, 0.027)] {
        let at = vec2(x, LOWER.at(x) - 0.002);
        let way = vec2(0.25 + 3.2 * x, -0.9).normalize();
        let c = at + way * long + Vec2::X * 0.004;
        single.push((at.into(), (at + way * long * 0.5).into(), c.into(), 0.0036));
    }
    for (a, b, c, w) in single {
        let (a, b, c) = (Vec2::from(a), Vec2::from(b), Vec2::from(c));
        let path = |t: f32| a.lerp(b, t).lerp(b.lerp(c, t), t);
        let mut points = Vec::new();
        for j in 0..14 {
            let t = j as f32 / 13.0;
            let way = (path(t + 0.01) - path(t - 0.01)).normalize();
            let k = w * (1.0 - t).powf(0.8) * step(-0.25, 0.25, t);
            let low = if a.y < 0.0 { 0.25 } else { 1.0 }; // Below they lie on the lid.
            for (h, out) in [(-k, 0.010), (0.0, 0.020), (k, 0.010), (0.0, 0.002)] {
                points.push(world(spot(
                    path(t).x - way.y * h,
                    path(t).y + way.x * h,
                    (out + 0.012 * t) * low,
                )));
            }
        }
        let n = points.len();
        all.push(grid("lash", (14, 4), true, points, vec![Vec2::ZERO; n]));
    }
    // How far each place goes down when she blinks. The normal says which way that is.
    for mesh in &mut all {
        for i in 0..mesh.points.len() {
            let q = (mesh.points[i] - HEAD) / UNIT;
            let e = to_eye(vec2(q.x, q.y));
            let x = e.x.clamp(INNER, OUTER);
            let upper = step(0.0, 0.01, e.y - (UPPER.at(x) + LOWER.at(x)) / 2.0);
            mesh.uvs[i] = vec2((UPPER.at(x) - LOWER.at(x)) * HIGH * UNIT * upper, 0.0);
        }
        mesh.normals.fill(Vec3::Y);
    }
    all
}

/// The hollow white behind the opening. The shader paints the iris on it, and looks for it deeper inside.
fn eyeball() -> Mesh {
    let (rows, cols) = (22, 36);
    let (mut points, mut uvs, mut lids) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..rows {
        for i in 0..cols {
            let u = i as f32 / (cols - 1) as f32;
            let v = j as f32 / (rows - 1) as f32;
            // It goes on behind the lids, so that one never looks past it from the side.
            let x = mix(INNER - 0.07, OUTER + 0.10, u);
            let y = mix(LOWER.at(x) - 0.04, UPPER.at(x) + 0.05, v);
            let p = on_face(x, y);
            let past = (x - OUTER).max(INNER - x).max(0.0);
            // At the corners it comes close to the lids, and nothing of their thickness shows.
            let deep = mix(0.050, 0.024, step(0.04, 0.18, x).max(step(-0.09, -0.18, x)));
            points.push(world(vec3(
                p.x,
                p.y,
                face_z(p.x, p.y) - deep - 0.35 * past - 1.2 * opening(p).max(0.0),
            )));
            uvs.push(vec2(x + 0.006, y + 0.004));
            lids.push(vec3(
                0.5 + 2.0 * (UPPER.at(x) - y),
                0.5 + 2.0 * (y - LOWER.at(x)),
                1.0,
            ));
        }
    }
    let mut ball = grid("eye", (rows, cols), false, points, uvs);
    ball.colors = lids; // How far the lids are, for blinking and for their shadow.
    // Here the normal says where the eye looks, and the line where her left is.
    ball.normals.fill(vec3(0.20, 0.0, 1.0).normalize());
    ball.lines.fill(vec3(1.0, 0.0, -0.20).normalize());
    ball
}

// ---- what is painted on the face

/// How far a place is from a curved stroke, and where along it.
fn stroke(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> (f32, f32) {
    let path = |t: f32| a.lerp(b, t).lerp(b.lerp(c, t), t);
    let mut best = (f32::MAX, 0.0);
    let n = 24;
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (q0, q1) = (path(t0), path(t1));
        let s = ((p - q0).dot(q1 - q0) / (q1 - q0).length_squared()).clamp(0.0, 1.0);
        let d = p.distance(q0.lerp(q1, s));
        if d < best.0 {
            best = (d, mix(t0, t1, s));
        }
    }
    best
}

pub const FACE_LOW: Vec2 = vec2(-0.85, -1.75);
pub const FACE_HIGH: Vec2 = vec2(0.85, 0.75);

/// `hair` says where the fringe throws its shadow on the face.
pub fn face_ink(p: Vec2, hair: &dyn Fn(Vec2) -> bool) -> Ink {
    let q = to_eye(p);
    let m = vec2(p.x.abs(), p.y);
    let side = p.x.signum();
    let mut c = rgb(who().skin);
    // All paint was mixed for Maren's skin. On other skin it changes in the same way.
    let mine = rgb(who().skin) / rgb(0xffe2d0);
    let mut bias = 0.5;
    let over = |c: &mut Vec3, color: u32, t: f32| *c = blend(*c, rgb(color) * mine, t);
    let pi = std::f32::consts::PI;
    // Soft colour, as an airbrush gives it: cheeks, the sides of the nose, and under the lower lip.
    let blush = ((m - vec2(0.42, -0.535)) / vec2(0.21, 0.105)).length();
    over(&mut c, 0xff9a88, 0.30 * step(1.0, 0.0, blush));
    let nose = ((m - vec2(0.060, -0.47)) / vec2(0.050, 0.085)).length();
    over(&mut c, 0xf09a86, 0.30 * step(1.0, 0.1, nose));
    let tip = ((p - vec2(0.0, -0.50)) / vec2(0.060, 0.040)).length();
    over(&mut c, 0xff9a88, 0.22 * step(1.0, 0.0, tip));
    let chin = ((p - vec2(0.0, -0.835)) / vec2(0.085, 0.026)).length();
    over(&mut c, 0xe59a88, 0.34 * step(1.0, 0.1, chin));
    // The hollow beside the bridge of the nose, and the warm skin around the eyes.
    let hollow = ((m - vec2(0.135, -0.235)) / vec2(0.075, 0.120)).length();
    over(&mut c, 0xe79a86, 0.30 * step(1.0, 0.1, hollow));
    let lid = ((q - vec2(0.05, 0.085)) / vec2(0.27, 0.105)).length();
    over(&mut c, 0xe8806f, 0.44 * step(1.0, 0.15, lid));
    let low = ((q - vec2(0.06, -0.135)) / vec2(0.22, 0.060)).length();
    over(&mut c, 0xee8f80, 0.30 * step(1.0, 0.1, low));
    // The fold of the lid is thin at the nose and heavy outside.
    if q.x > INNER - 0.02 && q.x < OUTER + 0.03 {
        let t = (q.x - INNER + 0.02) / (OUTER - INNER + 0.05);
        let d = (q.y - UPPER.at(q.x.clamp(INNER, OUTER)) - 0.055 - 0.010 * t).abs();
        let w = 0.0040 * (t * pi).sin().max(0.0).powf(0.6);
        over(
            &mut c,
            0x93473f,
            0.85 * step(0.0030, 0.0, d - w) * step(0.05, 0.25, t),
        );
    }
    let edge = opening(p);
    if edge < 0.016 {
        // The rim of the lids: wet and pink inside, with a fine dark line where the lower lashes grow.
        let low =
            q.y < (UPPER.at(q.x.clamp(INNER, OUTER)) + LOWER.at(q.x.clamp(INNER, OUTER))) / 2.0;
        if edge < 0.002 {
            c = rgb(if low { 0xf0b0a2 } else { 0x5a2a30 });
            if edge < -0.020 {
                c = rgb(0xe3d6dc);
            }
        } else if low && q.x > -0.13 {
            let w = 0.0035 + 0.0065 * step(-0.13, 0.15, q.x);
            over(
                &mut c,
                0x5e2c34,
                step(0.0020, 0.0, edge - w) * step(-0.13, -0.02, q.x),
            );
        }
    }
    // The pink corner beside the nose.
    let corner = ((q - vec2(INNER + 0.004, -0.056)) / vec2(0.016, 0.012)).length();
    over(&mut c, 0xe8857c, step(1.0, 0.7, corner));
    // Brows, drawn hair by hair.
    let (d, t) = stroke(
        m,
        vec2(0.150, -0.075),
        vec2(0.345, 0.030),
        vec2(0.560, -0.030),
    );
    let w = 0.0190 * step(-0.18, 0.18, t) * mix(1.0, 0.10, t.powf(1.6));
    let hair_line = 0.5 + 0.5 * (m.x * 520.0 - m.y * mix(700.0, 200.0, t)).sin();
    let w = w * who().brow_wide;
    c = blend(c, rgb(who().brow[0]), 0.55 * step(0.010, 0.0, d - w));
    c = blend(
        c,
        rgb(who().brow[1]),
        step(0.0045, -0.0040, d - w + 0.0035 * hair_line),
    );
    // The nose: a small warm shade under the tip, nostrils, and light on the bridge and the tip.
    let under = ((p - vec2(0.012, -0.545)) / vec2(0.062, 0.020)).length();
    over(&mut c, 0xd98270, 0.60 * step(1.0, 0.35, under));
    let (d, t) = stroke(
        m,
        vec2(0.020, -0.535),
        vec2(0.034, -0.528),
        vec2(0.046, -0.538),
    );
    over(
        &mut c,
        0x8a3f3c,
        0.9 * step(0.0025, 0.0, d - 0.0038 * (t * pi).sin()),
    );
    let (d, t) = stroke(
        m,
        vec2(0.066, -0.492),
        vec2(0.078, -0.512),
        vec2(0.064, -0.532),
    );
    over(
        &mut c,
        0xcf7d6e,
        0.45 * step(0.0035, 0.0, d - 0.002 * (t * pi).sin()),
    );
    over(
        &mut c,
        0xfffaf4,
        0.85 * step(0.016, 0.008, p.distance(vec2(-0.010, -0.482))),
    );
    let bridge = ((p - vec2(-0.012, -0.36)) / vec2(0.010, 0.085)).length();
    over(&mut c, 0xfff6ee, 0.55 * step(1.0, 0.2, bridge));
    // The mouth has a dark line, a thin upper lip, and a fuller lower one that shines.
    let x = p.x / LIPS;
    if x.abs() < 1.08 {
        let line = bow(p.x);
        let arc = (1.0 - (x / 1.02).powi(2)).max(0.0);
        let peak = 0.034 * arc.powf(0.75) * (1.0 - 0.22 * bell(p.x, 0.0, 0.014));
        let full = 0.052 * arc.powf(0.62);
        let up = p.y - line;
        let upper = step(0.0030, -0.0015, up - peak) * step(-0.002, 0.0, up);
        let lower = step(0.0060, -0.0060, -up - full) * step(0.002, 0.0, up);
        over(&mut c, 0xe07f78, 0.80 * upper);
        over(&mut c, 0xf3a095, 0.80 * lower);
        over(&mut c, 0xd06a68, 0.40 * lower * step(0.022, 0.0, -up));
        let shine = ((p - vec2(-0.014, line - 0.030)) / vec2(0.034, 0.0075)).length();
        over(&mut c, 0xfff0ea, 0.75 * step(1.0, 0.55, shine));
        let w = 0.0052 * arc.powf(0.4) + 0.0040 * bell(x.abs(), 0.97, 0.08);
        over(
            &mut c,
            0x7c2731,
            step(0.0022, 0.0, up.abs() - w) * step(1.06, 1.0, x.abs()),
        );
    }
    // A small mole under her right eye: her mark.
    if side < 0.0 && who().name == "keeper" {
        over(
            &mut c,
            0x6b3c3c,
            step(0.0105, 0.0085, m.distance(vec2(0.442, -0.474))),
        );
    }
    // Berit: freckles, and a scar through her left brow.
    if who().name == "berit" {
        for i in 0..26 {
            let k = |j: f32| random(vec3(i as f32 * 1.9, j, 21.0));
            let at = vec2(0.10 + 0.42 * k(1.0), -0.44 - 0.13 * k(2.0));
            over(
                &mut c,
                0xa8624a,
                0.55 * step(0.0085, 0.0045, m.distance(at + 0.01 * side)),
            );
        }
        let (d, _) = stroke(
            p,
            vec2(0.415, 0.075),
            vec2(0.400, 0.010),
            vec2(0.425, -0.065),
        );
        over(&mut c, 0xfff0e6, step(0.010, 0.006, d));
    }
    // Ione: a thin violet mark under each eye.
    if who().name == "ione" {
        let (d, t) = stroke(
            m,
            vec2(0.400, -0.475),
            vec2(0.440, -0.465),
            vec2(0.480, -0.430),
        );
        c = blend(
            c,
            rgb(0x8f5be0),
            0.9 * step(0.0030, 0.0, d - 0.007 * (t * pi).sin()),
        );
    }
    if hair(p) {
        bias = 0.18;
    }
    (c, bias)
}

/// Gives triangles that are only partly in the mouth their own points, with the paint of the lips.
fn split_uv(mut mesh: Mesh, inside: &[bool], paint: impl Fn(Vec3) -> Vec2) -> Mesh {
    let mut new = std::collections::HashMap::new();
    for k in 0..mesh.faces.len() {
        let f = mesh.faces[k];
        if f.iter().all(|i| inside[*i as usize]) {
            continue;
        }
        for (c, i) in f.iter().enumerate() {
            let i = *i as usize;
            if !inside[i] {
                continue;
            }
            let id = *new.entry(i).or_insert_with(|| {
                mesh.points.push(mesh.points[i]);
                mesh.normals.push(mesh.normals[i]);
                mesh.lines.push(mesh.lines[i]);
                mesh.colors.push(mesh.colors[i]);
                mesh.shade.push(mesh.shade[i]);
                mesh.uvs.push(paint((mesh.points[i] - HEAD) / UNIT));
                for m in &mut mesh.moves {
                    m.push(m[i]);
                }
                mesh.points.len() as u32 - 1
            });
            mesh.faces[k][c] = id;
        }
    }
    mesh
}

/// Teeth and tongue. They only show when she opens her mouth.
fn mouth_parts(page: &Page) -> Vec<Mesh> {
    let arch = |x: f32| 0.742 - 7.0 * x * x;
    let row = |low: bool| {
        move |p: Vec3| {
            let q = (p - HEAD) / UNIT;
            let (a, b) = if low {
                (MOUTH - 0.040, MOUTH - 0.070)
            } else {
                (MOUTH + 0.030, MOUTH - 0.020)
            };
            let tooth = ((q.x / 0.030).fract().abs() - 0.5).abs() * 2.0;
            let d = (q.z - arch(q.x)).abs() - 0.012 + 0.006 * step(0.90, 1.0, tooth);
            (d.max(q.y - a).max(b - q.y).max(q.x.abs() - 0.072) * UNIT).max(-1.0)
        }
    };
    let tongue = |p: Vec3| {
        let q = (p - HEAD) / UNIT;
        ellipsoid(
            q,
            vec3(0.0, MOUTH - 0.070, 0.600),
            vec3(0.070, 0.026, 0.130),
        ) * UNIT
    };
    let (low, high) = (
        world(vec3(-0.13, -0.95, 0.40)),
        world(vec3(0.13, -0.66, 0.84)),
    );
    let mut all = Vec::new();
    for (shape, color, move_down) in [
        (&row(false) as &Shape, 0xfdf6f0, 0.0),
        (&row(true) as &Shape, 0xf0e4e0, 0.078),
        (&tongue as &Shape, 0xe0747a, 0.060),
    ] {
        let mut mesh = skin("toon", shape, low, high, 0.0007, &|_, _| rgb(color))
            .lighter(0.00003)
            .inked(page.white());
        mesh.normals.fill(vec3(0.0, 0.3, 1.0).normalize());
        mesh.lines.fill(Vec3::ZERO);
        give_moods(&mut mesh, |_| vec3(0.0, -move_down, 0.0));
        mesh.moves[1..].iter_mut().for_each(|m| m.fill(Vec3::ZERO));
        all.push(mesh);
    }
    // The dark at the back. The skin itself has no back there, because it is flat while the mouth is shut.
    let mut dark = Vec::new();
    for y in [-0.66, -0.95] {
        for x in [-0.14, 0.14] {
            dark.push(world(vec3(x, y, 0.46)));
        }
    }
    let mut mesh = grid("toon", (2, 2), false, dark, vec![Vec2::ZERO; 4]).inked(page.white());
    if (mesh.points[mesh.faces[0][1] as usize] - mesh.points[mesh.faces[0][0] as usize])
        .cross(mesh.points[mesh.faces[0][2] as usize] - mesh.points[mesh.faces[0][0] as usize])
        .z
        < 0.0
    {
        mesh.faces.iter_mut().for_each(|f| f.swap(1, 2));
    }
    mesh.colors = vec![rgb(0x6a2029); 4];
    mesh.normals.fill(Vec3::Y);
    mesh.lines.fill(Vec3::ZERO);
    all.push(mesh);
    all
}

/// Her head. `hair` are the locks that throw a shadow on the face.
pub fn head(page: &mut Page, hair: &[Mesh]) -> Vec<Mesh> {
    let mask = Mask::new(hair);
    let size = FACE_HIGH - FACE_LOW;
    let tile = page.tile(1900, (1900.0 * size.y / size.x) as usize, |u, v| {
        face_ink(
            vec2(
                mix(FACE_LOW.x, FACE_HIGH.x, u),
                mix(FACE_HIGH.y, FACE_LOW.y, v),
            ),
            &|p| mask.at(p),
        )
    });
    // Made with an open mouth and with openings for the eyes, so that lids and lips have real edges.
    let cut = |p: Vec3| {
        let q = (p - HEAD) / UNIT;
        let d = carve(bust(shut(q)), hollow(q), 0.012);
        let eye = if q.z > 0.3 && q.y > -0.55 && q.y < -0.05 && q.x.abs() < 0.7 {
            opening(vec2(q.x, q.y)).max(face_z(q.x, q.y) - 0.20 - q.z)
        } else {
            0.05
        };
        let d = carve(d, eye, 0.012);
        both(d * UNIT, (q.y - 0.68).max(-1.72 - q.y) * UNIT, 0.001)
    };
    let low = world(vec3(-0.95, -1.78, -0.98));
    let high = world(vec3(0.95, 0.74, 1.06));
    let mut skin = skin("skin", &cut, low, high, 0.00105, &|_, _| Vec3::ONE);
    // Shut the mouth, and remember the way back.
    let mut back_open = Vec::with_capacity(skin.points.len());
    let mut inside = Vec::with_capacity(skin.points.len());
    for (p, n) in skin.points.iter_mut().zip(&mut skin.normals) {
        let q = on_edge((*p - HEAD) / UNIT);
        let closed = shut(q);
        let in_mouth =
            q.x.abs() < LIPS + 0.01 && hollow(q) < 0.012 && q.z < face_z(q.x, MOUTH) - RIM - 0.0005;
        inside.push(in_mouth);
        // The way a place looks was measured with the mouth open. The closed face is the one people see.
        if !in_mouth
            && q.z > 0.3
            && (-1.0..-0.58).contains(&closed.y)
            && opening(vec2(closed.x, closed.y)) > 0.02
        {
            *n = slope(&bust, closed, 0.006);
        }
        back_open.push((q - closed) * UNIT);
        *p = world(closed);
    }
    give_moods(&mut skin, |_| Vec3::ZERO);
    skin.moves[0] = back_open;
    skin.lines = skin.normals.clone();
    for i in 0..skin.points.len() {
        let q = (skin.points[i] - HEAD) / UNIT;
        skin.uvs[i] = tile.at(
            (q.x - FACE_LOW.x) / size.x,
            1.0 - (q.y - FACE_LOW.y) / size.y,
        );
        // On the face the light sees mostly an egg, with a part of the real nose, lips and lids in it.
        let n = skin.normals[i];
        let egg = vec3(q.x * 0.95, q.y * 0.42 + 0.12, q.z * 0.95 + 0.12).normalize();
        let on = step(0.05, 0.35, q.z) * step(-0.35, 0.05, n.y + 0.45) * step(-1.08, -0.98, q.y);
        // Red says how much shadows of other things show. On the face they are painted instead.
        skin.colors[i] = vec3(
            0.3 - 0.3 * step(-1.12, -1.0, q.y) * step(-0.05, 0.15, q.z),
            1.0,
            1.0,
        );
        skin.normals[i] = n.lerp(egg, on * 0.60).normalize_or(egg);
        if inside[i] {
            skin.normals[i] = Vec3::Y;
            skin.lines[i] = Vec3::ZERO; // No ink line may grow out of the mouth.
        }
    }
    let mouth = page.tile(8, 8, |_, _| (rgb(0x7a2630), 0.5));
    for i in 0..skin.points.len() {
        if inside[i] {
            skin.uvs[i] = mouth.at(0.5, 0.5);
        }
    }
    // Triangles at the edge of the mouth belong to the lips.
    let mut skin = split_uv(skin, &inside, |q| {
        tile.at(
            (q.x - FACE_LOW.x) / size.x,
            1.0 - (q.y - FACE_LOW.y) / size.y,
        )
    });
    skin = skin.lighter(0.000018);
    // The picture is only for the front. Behind the ears is plain skin.
    let back = |f: &[u32; 3]| {
        f.iter()
            .all(|i| skin.points[*i as usize].z < HEAD.z - 0.05 * UNIT)
    };
    let (mut front, mut behind) = (skin.clone(), skin.clone());
    front.faces.retain(|f| !back(f));
    behind.faces.retain(back);
    let plain = page.tile(8, 8, |_, _| (rgb(who().skin), 0.5));
    behind.uvs.fill(plain.at(0.5, 0.5));
    let mut all = vec![front, behind];
    all.extend(mouth_parts(page));
    let mut parts = vec![eyeball()];
    for mut lash in lashes() {
        lash.colors.fill(rgb(0x2b2233));
        give_moods(&mut lash, |_| Vec3::ZERO);
        parts.push(lash);
    }
    for part in parts {
        let mut other = part.clone().mirrored();
        if other.material == "eye" {
            other.colors.iter_mut().for_each(|c| c.z = 0.0); // The lights have to lie on the same side.
        }
        all.push(other);
        all.push(part);
    }
    for mesh in &mut all {
        for p in &mut mesh.points {
            *p = world(form((*p - HEAD) / UNIT));
        }
    }
    all
}

/// The shadow of the fringe on the face, as it falls from a light high in front.
struct Mask(Vec<bool>);

const MASK: usize = 1400;
const FALL: Vec3 = vec3(0.10, 0.52, 0.85); // To the light.

impl Mask {
    fn new(hair: &[Mesh]) -> Mask {
        let mut all = vec![false; MASK * MASK];
        let size = FACE_HIGH - FACE_LOW;
        for mesh in hair {
            let flat: Vec<Vec2> = mesh
                .points
                .iter()
                .map(|p| {
                    let q = (*p - HEAD) / UNIT;
                    let mut z = q.z;
                    let mut at = vec2(q.x, q.y);
                    for _ in 0..4 {
                        let t = (q.z - z.min(q.z)) / FALL.z;
                        at = vec2(q.x - FALL.x * t, q.y - FALL.y * t);
                        z = face_z(at.x.clamp(-0.68, 0.68), at.y.clamp(-1.0, 0.9));
                    }
                    (at - FACE_LOW) / size * MASK as f32
                })
                .collect();
            for f in &mesh.faces {
                let [a, b, c] = f.map(|i| flat[i as usize]);
                let (low, high) = (a.min(b).min(c), a.max(b).max(c));
                let area = (b - a).perp_dot(c - a);
                if area.abs() < 1e-6 {
                    continue;
                }
                for y in low.y.max(0.0) as usize..=(high.y.max(0.0) as usize).min(MASK - 1) {
                    for x in low.x.max(0.0) as usize..=(high.x.max(0.0) as usize).min(MASK - 1) {
                        let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                        let u = (b - a).perp_dot(p - a) / area;
                        let v = (p - a).perp_dot(c - a) / area;
                        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                            all[y * MASK + x] = true;
                        }
                    }
                }
            }
        }
        Mask(all)
    }

    fn at(&self, p: Vec2) -> bool {
        let q = ((p - FACE_LOW) / (FACE_HIGH - FACE_LOW) * MASK as f32)
            .clamp(Vec2::ZERO, Vec2::splat(MASK as f32 - 1.0));
        self.0[q.y as usize * MASK + q.x as usize]
    }
}

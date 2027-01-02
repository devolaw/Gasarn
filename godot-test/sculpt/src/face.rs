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

static HEAD_TABLES: LazyLock<Head> = LazyLock::new(|| Head {
    wide: Table::new(&[
        (1.0, 0.05),
        (0.97, 0.24),
        (0.8, 0.53),
        (0.5, 0.70),
        (0.2, 0.735),
        (-0.08, 0.715),
        (-0.28, 0.692),
        (-0.42, 0.655),
        (-0.56, 0.590),
        (-0.7, 0.492),
        (-0.8, 0.398),
        (-0.88, 0.304),
        (-0.94, 0.222),
        (-1.0, 0.142),
        (-1.1, 0.10),
    ]),
    front: Table::new(&[
        (1.0, 0.05),
        (0.8, 0.5),
        (0.5, 0.745),
        (0.2, 0.83),
        (0.03, 0.832),
        (-0.12, 0.796),
        (-0.3, 0.762),
        (-0.42, 0.760),
        (-0.55, 0.760),
        (-0.66, 0.746),
        (-0.74, 0.722),
        (-0.82, 0.690),
        (-0.9, 0.660),
        (-0.95, 0.644),
        (-1.0, 0.612),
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
        (-0.08, 0.808),
        (-0.2, 0.800),
        (-0.3, 0.802),
        (-0.38, 0.820),
        (-0.44, 0.852),
        (-0.482, 0.878),
        (-0.51, 0.884),
        (-0.54, 0.868),
        (-0.6, 0.836),
        (-0.66, 0.815),
        (-0.7, 0.806),
        (-0.735, 0.786),
        (-0.77, 0.776),
        (-0.82, 0.740),
        (-0.88, 0.705),
        (-0.94, 0.678),
        (-1.0, 0.64),
        (-1.1, 0.52),
    ]),
    ridge: Table::new(&[
        (-0.08, 0.05),
        (-0.3, 0.05),
        (-0.5, 0.072),
        (-0.58, 0.1),
        (-0.68, 0.15),
        (-0.8, 0.17),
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

fn relief(t: &Head, x: f32, y: f32) -> f32 {
    let a = x.abs();
    let nose = if y > -0.08 {
        0.0
    } else {
        (t.line.at(y) - t.front.at(y)) * step(-0.08, -0.16, y) * bell(x, 0.0, t.ridge.at(y))
    };
    nose - 0.03 * bell(a, 0.17, 0.11) * bell(y, -0.31, 0.15)
        - 0.052 * bell(a, 0.40, 0.2) * bell(y, -0.17, 0.14)
        - 0.042 * bell(a, 0.54, 0.17) * bell(y, -0.36, 0.13)
        + 0.060 * bell(a, 0.43, 0.19) * bell(y, -0.47, 0.14)
        - 0.028 * bell(a, 0.30, 0.12) * bell(y, -0.72, 0.13)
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

/// How far to the front the face is, at a place seen from the front.
fn face_z(x: f32, y: f32) -> f32 {
    let t = &*HEAD_TABLES;
    let m = t.middle.at(y);
    let k = (1.0 - (x.abs() / t.wide.at(y)).powf(2.4)).max(0.0);
    m + (t.front.at(y) - m) * k.powf(1.0 / 2.4) + relief(t, x, y)
}

// ---- eyes

const EYE: Vec2 = vec2(0.3185, -0.300);
const WIDE: f32 = 1.05;
const HIGH: f32 = 1.10;
const TILT: f32 = 0.05;
const INNER: f32 = -0.205;
const OUTER: f32 = 0.215;

static UPPER: LazyLock<Table> = LazyLock::new(|| {
    Table::new(&[
        (INNER, -0.040),
        (-0.175, 0.010),
        (-0.11, 0.060),
        (-0.03, 0.080),
        (0.05, 0.083),
        (0.12, 0.068),
        (0.18, 0.038),
        (OUTER, 0.008),
    ])
});
static LOWER: LazyLock<Table> = LazyLock::new(|| {
    Table::new(&[
        (INNER, -0.040),
        (-0.18, -0.066),
        (-0.13, -0.092),
        (-0.06, -0.108),
        (0.02, -0.112),
        (0.09, -0.105),
        (0.15, -0.082),
        (0.195, -0.044),
        (OUTER, 0.008),
    ])
});

/// Where a place of the eye is on the face, for her left side.
fn on_face(x: f32, y: f32) -> Vec2 {
    vec2(EYE.x + WIDE * x, EYE.y + HIGH * y + TILT * x)
}

fn to_eye(p: Vec2) -> Vec2 {
    let x = (p.x.abs() - EYE.x) / WIDE;
    vec2(x, (p.y - EYE.y - TILT * x) / HIGH)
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
        (0.0, 0.10),
        (0.10, 0.30),
        (0.3, 0.62),
        (0.5, 0.88),
        (0.68, 1.0),
        (0.80, 0.86),
        (0.9, 0.50),
        (1.0, 0.02),
    ]);
    let ledge = Table::new(&[
        (0.0, 0.004),
        (0.2, 0.012),
        (0.45, 0.030),
        (0.75, 0.046),
        (1.0, 0.052),
    ]);
    let (wing, rise) = (0.272, 0.030);
    let line = move |t: f32| {
        let x = mix(INNER, wing, t);
        if x < 0.17 {
            return vec2(x, UPPER.at(x));
        }
        let s = (x - 0.17) / (wing - 0.17);
        vec2(
            x,
            UPPER.at(0.17) + (x - 0.17) * -0.18 * (1.0 - s) + rise * s * s,
        )
    };
    let mut points = Vec::new();
    let rows = 64;
    for j in 0..rows {
        let t = j as f32 / (rows - 1) as f32;
        let (p, e) = (line(t), 0.004);
        let way = (line((t + e).min(1.0)) - line((t - e).max(0.0))).normalize();
        let k = 0.043 * band.at(t);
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
    // Single lashes: three small points at the outer corner, and three below.
    for (a, b, c, w) in [
        ([0.150, 0.078], [0.205, 0.088], [0.250, 0.112], 0.011),
        ([0.120, -0.094], [0.146, -0.112], [0.160, -0.134], 0.0075),
        ([0.155, -0.074], [0.184, -0.090], [0.202, -0.110], 0.0085),
        ([0.185, -0.046], [0.216, -0.058], [0.240, -0.074], 0.0080),
    ] {
        let (a, b, c) = (Vec2::from(a), Vec2::from(b), Vec2::from(c));
        let path = |t: f32| a.lerp(b, t).lerp(b.lerp(c, t), t);
        let mut points = Vec::new();
        for j in 0..14 {
            let t = j as f32 / 13.0;
            let way = (path(t + 0.01) - path(t - 0.01)).normalize();
            let k = w * (1.0 - t).powf(0.8) * step(-0.25, 0.25, t);
            for (h, out) in [(-k, 0.010), (0.0, 0.020), (k, 0.010), (0.0, 0.002)] {
                points.push(world(spot(
                    path(t).x - way.y * h,
                    path(t).y + way.x * h,
                    out + 0.012 * t,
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
    let (rows, cols) = (22, 28);
    let (mut points, mut uvs, mut lids) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..rows {
        for i in 0..cols {
            let u = i as f32 / (cols - 1) as f32;
            let v = j as f32 / (rows - 1) as f32;
            let x = mix(INNER - 0.03, OUTER + 0.014, u);
            let y = mix(LOWER.at(x) - 0.05, UPPER.at(x) + 0.05, v);
            let edge = (u.min(1.0 - u) * 4.0).min(v.min(1.0 - v) * 3.0).min(1.0);
            points.push(world(spot(x, y, -0.014 - 0.042 * step(0.0, 1.0, edge))));
            uvs.push(vec2(x + 0.004, y + 0.018));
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
    ball.normals.fill(vec3(0.16, 0.0, 1.0).normalize());
    ball.lines.fill(vec3(1.0, 0.0, -0.16).normalize());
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

const SKIN: u32 = 0xffe2d0;
pub const FACE_LOW: Vec2 = vec2(-0.85, -1.75);
pub const FACE_HIGH: Vec2 = vec2(0.85, 0.75);

/// `hair` says where the fringe throws its shadow on the face.
pub fn face_ink(p: Vec2, hair: &dyn Fn(Vec2) -> bool) -> Ink {
    let q = to_eye(p);
    let m = vec2(p.x.abs(), p.y);
    let side = p.x.signum();
    let mut c = rgb(SKIN);
    let mut bias = 0.5;
    let over = |c: &mut Vec3, color: u32, t: f32| *c = blend(*c, rgb(color), t);
    // Soft colour on the cheeks, with two small drawn strokes.
    let blush = ((m - vec2(0.40, -0.545)) / vec2(0.19, 0.085)).length();
    over(&mut c, 0xff9c8c, 0.30 * step(1.0, 0.0, blush));
    for i in 0..3 {
        let x = 0.355 + i as f32 * 0.045;
        let (d, t) = stroke(
            m,
            vec2(x + 0.012, -0.515),
            vec2(x, -0.535),
            vec2(x - 0.014, -0.560),
        );
        over(
            &mut c,
            0xf07f74,
            0.35 * step(0.0045, 0.002, d - 0.002 * (t * 3.1).sin()),
        );
    }
    // A warm breath of colour around the eyes.
    let lid = ((q - vec2(0.06, 0.07)) / vec2(0.28, 0.12)).length();
    over(&mut c, 0xf0917f, 0.34 * step(1.0, 0.2, lid));
    // The fold of the lid, and the thin lower line.
    let (d, t) = stroke(
        q,
        vec2(-0.120, 0.112),
        vec2(0.03, 0.172),
        vec2(0.190, 0.118),
    );
    over(
        &mut c,
        0xa5574f,
        0.9 * step(
            0.0015,
            0.0,
            d - 0.0042 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.7),
        ),
    );
    if q.x > INNER && q.x < OUTER {
        let below = LOWER.at(q.x) - q.y;
        let w = 0.010 * step(-0.10, 0.12, q.x) + 0.0035;
        if below > 0.0 && below < w {
            c = rgb(0x6d3436);
        }
        if q.y < UPPER.at(q.x) && q.y > LOWER.at(q.x) {
            return (c, 0.0);
        }
    }
    // Brows: short strokes, calm and a little firm.
    let (d, t) = stroke(
        m,
        vec2(0.135, -0.062),
        vec2(0.34, 0.040),
        vec2(0.535, -0.040),
    );
    let w = 0.0185 * step(-0.15, 0.20, t) * mix(1.0, 0.12, t.powf(1.5));
    over(&mut c, 0x6f86a8, step(0.002, 0.0, d - w));
    // The nose is only a small shadow under its tip, with a light on it.
    let (d, t) = stroke(
        p,
        vec2(0.016, -0.478),
        vec2(0.026, -0.505),
        vec2(-0.014, -0.512),
    );
    over(
        &mut c,
        0xc06a60,
        step(0.0015, 0.0, d - 0.0062 * (t * std::f32::consts::PI).sin()),
    );
    over(
        &mut c,
        0xfffaf4,
        0.9 * step(0.0125, 0.009, p.distance(vec2(-0.008, -0.462))),
    );
    // The mouth: one line with a light lower lip.
    let bow = |x: f32| {
        -0.738 + 0.9 * x * x + 0.006 * bell(x, 0.0, 0.02)
            - 0.006 * (1.0 - (x / 0.09).powi(2)).max(0.0)
    };
    let x = p.x / 0.098;
    if x.abs() < 1.0 {
        let w = 0.0078 * (1.0 - x * x).powf(0.5) + 0.0042 * bell(x.abs(), 0.97, 0.10);
        let lip = (((p - vec2(0.0, -0.764)) / vec2(0.056, 0.021)).length() - 1.0) * 0.02;
        over(&mut c, 0xf3968c, 0.62 * step(0.003, 0.0, lip));
        over(
            &mut c,
            0xffe9e0,
            0.8 * step(
                1.0,
                0.8,
                ((p - vec2(0.008, -0.758)) / vec2(0.020, 0.005)).length(),
            ),
        );
        over(
            &mut c,
            0x8c3138,
            step(0.0020, 0.0, (p.y - bow(p.x)).abs() - w),
        );
    }
    let (d, t) = stroke(
        p,
        vec2(-0.030, -0.798),
        vec2(0.0, -0.803),
        vec2(0.030, -0.798),
    );
    over(
        &mut c,
        0xdb9385,
        0.8 * step(0.002, 0.0, d - 0.004 * (t * std::f32::consts::PI).sin()),
    );
    // A small mole under her right eye: her mark.
    if side < 0.0 {
        over(
            &mut c,
            0x6b3c3c,
            step(0.0105, 0.0085, m.distance(vec2(0.442, -0.474))),
        );
    }
    if hair(p) {
        bias = 0.18;
    }
    (c, bias)
}

/// Her head. `hair` are the locks that throw a shadow on the face.
pub fn head(page: &mut Page, hair: &[Mesh]) -> Vec<Mesh> {
    let mask = Mask::new(hair);
    let size = FACE_HIGH - FACE_LOW;
    let tile = page.tile(1300, (1300.0 * size.y / size.x) as usize, |u, v| {
        face_ink(
            vec2(
                mix(FACE_LOW.x, FACE_HIGH.x, u),
                mix(FACE_HIGH.y, FACE_LOW.y, v),
            ),
            &|p| mask.at(p),
        )
    });
    let shape = |p: Vec3| bust((p - HEAD) / UNIT) * UNIT;
    let cut = |p: Vec3| {
        let q = (p - HEAD) / UNIT;
        both(shape(p), (q.y - 0.68).max(-1.72 - q.y) * UNIT, 0.001)
    };
    let mut skin = skin(
        "skin",
        &cut,
        world(vec3(-0.95, -1.78, -0.98)),
        world(vec3(0.95, 0.74, 1.06)),
        0.0017,
        &|_, _| Vec3::ONE,
    );
    skin.lines = skin.normals.clone();
    for i in 0..skin.points.len() {
        let q = (skin.points[i] - HEAD) / UNIT;
        skin.uvs[i] = tile.at(
            (q.x - FACE_LOW.x) / size.x,
            1.0 - (q.y - FACE_LOW.y) / size.y,
        );
        // On the face the light sees only an egg, so the nose and the cheeks make no dirty shade.
        let n = skin.normals[i];
        let egg = vec3(q.x * 0.95, q.y * 0.42 + 0.12, q.z * 0.95 + 0.12).normalize();
        let on = step(0.05, 0.35, q.z) * step(-0.35, 0.05, n.y + 0.45) * step(-1.08, -0.98, q.y);
        // Red says how much shadows of other things show. On the face they are painted instead.
        skin.colors[i] = vec3(
            1.0 - step(-1.12, -1.0, q.y) * step(-0.05, 0.15, q.z),
            1.0,
            1.0,
        );
        skin.normals[i] = n.lerp(egg, on).normalize_or(egg);
    }
    let skin = skin.lighter(0.00003);
    // The picture is only for the front. Behind the ears is plain skin.
    let back = |f: &[u32; 3]| {
        f.iter()
            .all(|i| skin.points[*i as usize].z < HEAD.z - 0.05 * UNIT)
    };
    let (mut front, mut behind) = (skin.clone(), skin.clone());
    front.faces.retain(|f| !back(f));
    behind.faces.retain(back);
    let plain = page.tile(8, 8, |_, _| (rgb(SKIN), 0.5));
    behind.uvs.fill(plain.at(0.5, 0.5));
    let mut all = vec![front, behind];
    let mut parts = vec![eyeball()];
    for mut lash in lashes() {
        lash.colors.fill(rgb(0x2b2233));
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

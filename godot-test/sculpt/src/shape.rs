//! Solid shapes as distance functions: each one says how far a point is from its surface (below 0 is
//! inside). Shapes can melt into each other, which is what makes skin, cloth and worn metal look sculpted.
use glam::{Mat3, Vec2, Vec3, vec2, vec3};

pub fn ellipsoid(p: Vec3, center: Vec3, r: Vec3) -> f32 {
    let p = p - center;
    let k0 = (p / r).length();
    let k1 = (p / (r * r)).length();
    if k1 < 1e-9 {
        -r.min_element()
    } else {
        k0 * (k0 - 1.0) / k1
    }
}

pub fn sphere(p: Vec3, center: Vec3, r: f32) -> f32 {
    p.distance(center) - r
}

/// A line with a round end of its own size on each side.
pub fn cone(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let ba = b - a;
    let l2 = ba.length_squared();
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    if a2 <= 0.0 {
        return (p.distance(a) - r1).min(p.distance(b) - r2);
    }
    let il2 = 1.0 / l2;
    let pa = p - a;
    let y = pa.dot(ba);
    let z = y - l2;
    let x2 = (pa * l2 - ba * y).length_squared();
    let (y2, z2) = (y * y * l2, z * z * l2);
    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k {
        (x2 + z2).sqrt() * il2 - r2
    } else if y.signum() * a2 * y2 < k {
        (x2 + y2).sqrt() * il2 - r1
    } else {
        ((x2 * a2 * il2).sqrt() + y * rr) * il2 - r1
    }
}

pub fn boxy(p: Vec3, center: Vec3, half: Vec3, round: f32) -> f32 {
    let q = (p - center).abs() - half + round;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - round
}

/// A cylinder with soft edges.
pub fn rod(p: Vec3, a: Vec3, b: Vec3, r: f32, round: f32) -> f32 {
    let axis = (b - a).normalize();
    let half = a.distance(b) / 2.0;
    let q = p - (a + b) / 2.0;
    let along = q.dot(axis);
    let d = vec2(
        (q - axis * along).length() - r + round,
        along.abs() - half + round,
    );
    d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - round
}

pub fn ring(p: Vec3, center: Vec3, axis: Vec3, big: f32, small: f32) -> f32 {
    let q = p - center;
    let along = q.dot(axis);
    vec2((q - axis * along).length() - big, along).length() - small
}

/// Joins two shapes with a soft seam of size `k`.
pub fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Cuts shape `b` out of shape `a` with a soft edge.
pub fn carve(a: f32, b: f32, k: f32) -> f32 {
    -melt(-a, b, k)
}

pub fn both(a: f32, b: f32, k: f32) -> f32 {
    -melt(-a, -b, k)
}

pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn turn(x: f32, y: f32, z: f32) -> Mat3 {
    Mat3::from_euler(
        glam::EulerRot::YXZ,
        y.to_radians(),
        x.to_radians(),
        z.to_radians(),
    )
}

pub fn random(p: Vec3) -> f32 {
    let q = (p * vec3(127.1, 311.7, 74.7)).element_sum();
    (q.sin() * 43758.547).rem_euclid(1.0)
}

/// Smooth random hills between 0 and 1.
pub fn noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: f32, y: f32, z: f32| random(i + vec3(x, y, z));
    let row = |y: f32, z: f32| mix(at(0.0, y, z), at(1.0, y, z), f.x);
    mix(
        mix(row(0.0, 0.0), row(1.0, 0.0), f.y),
        mix(row(0.0, 1.0), row(1.0, 1.0), f.y),
        f.z,
    )
}

pub fn clouds(p: Vec3) -> f32 {
    noise(p) * 0.55 + noise(p * 2.07 + 5.3) * 0.3 + noise(p * 4.13 + 1.7) * 0.15
}

/// A smooth curve through points.
pub fn curve(points: &[Vec3], t: f32) -> Vec3 {
    let n = points.len() - 1;
    let x = t.clamp(0.0, 1.0) * n as f32;
    let i = (x as usize).min(n - 1);
    let f = x - i as f32;
    let at = |j: isize| points[j.clamp(0, n as isize) as usize];
    let i = i as isize;
    let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
    0.5 * (2.0 * b
        + (c - a) * f
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
        + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}

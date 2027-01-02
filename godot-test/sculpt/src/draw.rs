//! Drawn surfaces: one big picture that code paints at full sharpness, grids of points that carry it,
//! and locks of hair. In the picture, colour is the colour in the light, and alpha says how easily a
//! place falls into shade: 0.5 is normal, less is earlier, and 0 is a hole.
use crate::model::*;
use crate::shape::*;
use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;

pub type Ink = (Vec3, f32);

pub struct Page {
    size: usize,
    pixels: Vec<[u8; 4]>,
    free: Vec<[usize; 4]>, // Empty places: x, y, width, height.
}

#[derive(Clone, Copy)]
pub struct Tile {
    from: Vec2,
    size: Vec2,
}

impl Tile {
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        self.from + self.size * vec2(u, v)
    }
}

const EDGE: usize = 6;

impl Page {
    pub fn new(size: usize) -> Page {
        Page {
            size,
            pixels: vec![[255, 255, 255, 128]; size * size],
            free: vec![[16, 0, size - 16, size]],
        }
    }

    /// A place that is only white, for meshes that bring their own colours.
    pub fn white(&self) -> Vec2 {
        Vec2::splat(6.0 / self.size as f32)
    }

    pub fn tile(&mut self, w: usize, h: usize, paint: impl Fn(f32, f32) -> Ink + Sync) -> Tile {
        let (full_w, full_h) = (w + EDGE * 2, h + EDGE * 2);
        // The smallest empty place that fits is cut into the tile and two smaller places.
        let fits = |f: &[usize; 4]| f[2] >= full_w && f[3] >= full_h;
        let best = (0..self.free.len())
            .filter(|i| fits(&self.free[*i]))
            .min_by_key(|i| (self.free[*i][2] - full_w).min(self.free[*i][3] - full_h))
            .expect("the picture is full");
        let [x0, y0, fw, fh] = self.free.swap_remove(best);
        if fw - full_w > fh - full_h {
            self.free.push([x0 + full_w, y0, fw - full_w, fh]);
            self.free.push([x0, y0 + full_h, full_w, fh - full_h]);
        } else {
            self.free.push([x0 + full_w, y0, fw - full_w, full_h]);
            self.free.push([x0, y0 + full_h, fw, fh - full_h]);
        }
        let rows: Vec<Vec<[u8; 4]>> = (0..full_h)
            .into_par_iter()
            .map(|y| {
                (0..full_w)
                    .map(|x| {
                        let (mut c, mut a) = (Vec3::ZERO, 0.0);
                        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                            let u = (x as f32 + dx - EDGE as f32) / w as f32;
                            let v = (y as f32 + dy - EDGE as f32) / h as f32;
                            let ink = paint(u.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
                            c += ink.0 / 4.0;
                            a += ink.1 / 4.0;
                        }
                        let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
                        let s = |x: f32| byte(x.max(0.0).powf(1.0 / 2.2));
                        [s(c.x), s(c.y), s(c.z), byte(a)]
                    })
                    .collect()
            })
            .collect();
        for (y, line) in rows.iter().enumerate() {
            let start = (y0 + y) * self.size + x0;
            self.pixels[start..start + full_w].copy_from_slice(line);
        }
        let s = self.size as f32;
        Tile {
            from: vec2((x0 + EDGE) as f32, (y0 + EDGE) as f32) / s,
            size: vec2(w as f32, h as f32) / s,
        }
    }

    /// The picture at half the size: each new dot is the middle of four.
    fn half(&self) -> Vec<[u8; 4]> {
        let n = self.size;
        (0..n * n / 4)
            .into_par_iter()
            .map(|i| {
                let at = i / (n / 2) * 2 * n + i % (n / 2) * 2;
                std::array::from_fn(|k| {
                    let sum: u32 = [at, at + 1, at + n, at + n + 1]
                        .iter()
                        .map(|a| self.pixels[*a][k] as u32)
                        .sum();
                    (sum / 4) as u8
                })
            })
            .collect()
    }

    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let (size, pixels) = if far() {
            (self.size / 2, self.half())
        } else {
            (self.size, self.pixels.clone())
        };
        let mut file = png::Encoder::new(&mut out, size as u32, size as u32);
        file.set_color(png::ColorType::Rgba);
        file.set_depth(png::BitDepth::Eight);
        file.set_compression(png::Compression::Fast);
        let mut writer = file.write_header().expect("the picture has a size");
        writer
            .write_image_data(pixels.as_flattened())
            .expect("all pixels are there");
        drop(writer);
        out
    }
}

/// A grid of points as a surface. With `closed`, the last column is joined to the first one.
pub fn grid(
    material: &str,
    (rows, cols): (usize, usize),
    closed: bool,
    points: Vec<Vec3>,
    uvs: Vec<Vec2>,
) -> Mesh {
    let n = points.len();
    let mut mesh = Mesh {
        material: material.into(),
        colors: vec![Vec3::ONE; n],
        shade: vec![1.0; n],
        normals: vec![Vec3::ZERO; n],
        points,
        uvs,
        ..Default::default()
    };
    for j in 0..rows - 1 {
        for i in 0..if closed { cols } else { cols - 1 } {
            let k = (i + 1) % cols;
            let q = [
                j * cols + i,
                j * cols + k,
                (j + 1) * cols + k,
                (j + 1) * cols + i,
            ];
            for f in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let [a, b, c] = f.map(|i| mesh.points[i]);
                let area = (b - a).cross(c - a);
                if area.length_squared() < 1e-20 {
                    continue;
                }
                for i in f {
                    mesh.normals[i] += area;
                }
                mesh.faces.push(f.map(|i| i as u32));
            }
        }
    }
    for n in &mut mesh.normals {
        *n = n.normalize_or(Vec3::Y);
    }
    mesh.lines = mesh.normals.clone();
    mesh
}

impl Mesh {
    /// Turns the surface inside out.
    pub fn flipped(mut self) -> Mesh {
        for f in &mut self.faces {
            f.swap(1, 2);
        }
        for n in self.normals.iter_mut().chain(&mut self.lines) {
            *n = -*n;
        }
        self
    }

    /// The light sees a simpler shape than the real one, so that shade stays calm.
    pub fn calm(mut self, big: impl Fn(Vec3) -> Vec3, much: f32) -> Mesh {
        for (n, p) in self.normals.iter_mut().zip(&self.points) {
            let c = big(*p);
            let t = much * step(-0.5, 0.3, n.dot(c));
            *n = n.lerp(c, t).normalize_or(c);
        }
        self
    }

    /// Makes a mesh of `skin` ready for the drawn look.
    pub fn inked(mut self, white: Vec2) -> Mesh {
        self.lines = self.normals.clone();
        self.uvs = vec![white; self.points.len()];
        self
    }
}

/// A smooth line through (x, y) points, without waves between them.
pub struct Table(Vec<(f32, f32)>);

impl Table {
    pub fn new(points: &[(f32, f32)]) -> Table {
        let mut p = points.to_vec();
        p.sort_by(|a, b| a.0.total_cmp(&b.0));
        Table(p)
    }

    pub fn at(&self, x: f32) -> f32 {
        let p = &self.0;
        let x = x.clamp(p[0].0, p[p.len() - 1].0);
        let i = p.partition_point(|q| q.0 <= x).clamp(1, p.len() - 1) - 1;
        let slope = |i: usize| (p[i + 1].1 - p[i].1) / (p[i + 1].0 - p[i].0);
        let way = |i: usize| {
            if i == 0 {
                return slope(0);
            }
            if i == p.len() - 1 {
                return slope(i - 1);
            }
            let (a, b) = (slope(i - 1), slope(i));
            if a * b <= 0.0 {
                0.0
            } else {
                2.0 * a * b / (a + b)
            }
        };
        let h = p[i + 1].0 - p[i].0;
        let t = (x - p[i].0) / h;
        let (a, b) = (way(i) * h, way(i + 1) * h);
        let (t2, t3) = (t * t, t * t * t);
        p[i].1 * (2.0 * t3 - 3.0 * t2 + 1.0)
            + a * (t3 - 2.0 * t2 + t)
            + p[i + 1].1 * (3.0 * t2 - 2.0 * t3)
            + b * (t3 - t2)
    }
}

/// How one lock of hair looks. Sizes are in metres; `v` runs along it from 0 to 1.
#[derive(Clone, Copy)]
pub struct Lock {
    pub wide: f32, // Half of its width.
    pub thick: f32,
    pub bulge: f32,
    pub root: f32,  // Width at the start, as a part of `wide`.
    pub taper: f32, // Where it begins to get narrow.
    pub tip: f32,   // Width at the end, as a part of `wide`.
    pub split: usize,
    pub step: f32,  // How unequal its pieces are.
    pub round: f32, // 0 is cut off straight, 1 is a point.
    pub slant: f32,
    pub seed: f32,
    pub rows: usize,
}

impl Default for Lock {
    fn default() -> Lock {
        Lock {
            wide: 0.02,
            thick: 0.005,
            bulge: 0.005,
            root: 1.0,
            taper: 0.5,
            tip: 0.35,
            split: 1,
            step: 0.1,
            round: 0.7,
            slant: 0.0,
            seed: 0.0,
            rows: 40,
        }
    }
}

/// Builds a lock. `at(v, side, up)` is a place beside and above its middle line.
pub fn strand(look: Lock, tile: Tile, at: impl Fn(f32, f32, f32) -> Vec3) -> Mesh {
    let own = |k: f32| random(vec3(look.seed * 7.13 + k, k * 1.7, look.seed));
    let n = look.split.max(1);
    let parts: Vec<f32> = (0..n).map(|i| 0.6 + 0.8 * own(i as f32 + 1.0)).collect();
    let sum: f32 = parts.iter().sum();
    let mut x = -1.0;
    // Each place around the lock: across, how far its end is cut back, the gap beside it, front or back.
    let mut half: Vec<(f32, f32, f32)> = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let (a, b) = (x, x + 2.0 * part / sum);
        x = b;
        let short = if n > 1 {
            look.step
                * if (i + usize::from(own(9.0) > 0.5)) % 2 == 1 {
                    0.6 + 0.4 * own(i as f32 + 20.0)
                } else {
                    0.3 * own(i as f32 + 20.0)
                }
        } else {
            0.0
        };
        let places: &[f32] = if look.wide < 0.05 {
            &[-1.0, -0.6, 0.0, 0.6, 1.0]
        } else if n > 1 {
            &[-1.0, -0.84, -0.45, 0.0, 0.45, 0.84, 1.0]
        } else {
            &[-1.0, -0.92, -0.72, -0.42, 0.0, 0.42, 0.72, 0.92, 1.0]
        };
        for &e in places {
            let power = mix(6.0, 1.6, look.round.sqrt());
            let deep = (0.01 + look.round * 0.16) * (b - a).min(1.0);
            let drop = short + deep * e.abs().powf(power) - look.slant * mix(a, b, (e + 1.0) / 2.0);
            let inner = if (e < 0.0 && a > -0.999) || (e > 0.0 && b < 0.999) {
                e.abs().powi(3) * e.signum()
            } else {
                0.0
            };
            half.push((mix(a, b, (e + 1.0) / 2.0), drop, inner));
        }
    }
    let ring: Vec<(f32, f32, f32, bool)> = half
        .iter()
        .map(|h| (h.0, h.1, h.2, true))
        .chain(half.iter().rev().map(|h| (h.0, h.1, h.2, false)))
        .collect();
    let (mut points, mut uvs) = (Vec::new(), Vec::new());
    for j in 0..look.rows {
        let v = j as f32 / (look.rows - 1) as f32;
        for (x, drop, inner, front) in &ring {
            let d = v * (1.0 - drop);
            let open = step(0.62, 1.0, v);
            let narrow = step(look.taper, 1.0, v);
            let w = look.wide
                * mix(look.root, 1.0, step(0.0, 0.25, v))
                * mix(1.0, look.tip, narrow.powf(1.2));
            let side = (x - inner * open * 0.10) * w;
            let arch = look.bulge * (1.0 - x.abs().powf(2.4)) * mix(1.0, 0.40, narrow)
                - inner.abs() * step(0.3, 0.9, v) * look.thick * 0.6;
            let end = v >= 1.0;
            let up = if end {
                arch * 0.4 - look.thick * 0.2
            } else if *front {
                arch
            } else {
                -look.thick * mix(1.0, 0.25, narrow) - arch * 0.3
            };
            points.push(at(d, side, up));
            uvs.push(tile.at((x + 1.0) / 2.0, v));
        }
    }
    grid("hair", (look.rows, ring.len()), true, points, uvs)
}

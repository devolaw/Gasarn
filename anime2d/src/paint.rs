//! A small painter. Everything is in "page units" (1200 x 1600) and is drawn at any size.
//! Shapes give a mask, ribbons give a place along (t) and across (s), and a small colour
//! function decides what each point looks like.
use rayon::prelude::*;

pub type P = (f32, f32);
pub type C = [f32; 4];

pub const W: f32 = 1200.0;
pub const H: f32 = 1600.0;

pub fn hex(h: u32) -> C {
    [(h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0, 1.0]
}
pub fn al(c: C, a: f32) -> C { [c[0], c[1], c[2], c[3] * a] }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)]
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn gauss(x: f32, w: f32) -> f32 { (-(x / w) * (x / w)).exp() }

// ---------- chance and noise ----------
pub fn hash(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(1274126177)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h = (h ^ (h >> 16)).wrapping_mul(2246822519);
    ((h ^ (h >> 15)) & 0xffffff) as f32 / 16777215.0
}
pub fn noise(x: f32, y: f32, s: i32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (xi as i32, yi as i32);
    lerp(lerp(hash(i, j, s), hash(i + 1, j, s), u), lerp(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v)
}
pub fn fbm(x: f32, y: f32, s: i32, oct: i32) -> f32 {
    let (mut a, mut f, mut r, mut n) = (0.5, 1.0, 0.0, 0.0);
    for o in 0..oct {
        r += a * noise(x * f + o as f32 * 17.3, y * f - o as f32 * 9.1, s + o);
        n += a;
        a *= 0.5;
        f *= 2.03;
    }
    r / n
}
pub struct Rng(pub i32, pub i32);
impl Rng {
    pub fn n(&mut self) -> f32 { self.1 += 1; hash(self.1, self.1 >> 3, self.0) }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { lerp(a, b, self.n()) }
}

// ---------- curves ----------
/// A smooth line through all points.
pub fn sp(p: &[P]) -> Vec<P> { spn(p, 14) }
pub fn spn(p: &[P], n: usize) -> Vec<P> {
    if p.len() < 3 { return p.to_vec(); }
    let g = |i: isize| -> P {
        let l = p.len() as isize;
        if i < 0 { (2.0 * p[0].0 - p[1].0, 2.0 * p[0].1 - p[1].1) }
        else if i >= l { let (a, b) = (p[p.len() - 1], p[p.len() - 2]); (2.0 * a.0 - b.0, 2.0 * a.1 - b.1) }
        else { p[i as usize] }
    };
    let mut o = vec![];
    for i in 0..p.len() - 1 {
        let (a, b, c, d) = (g(i as isize - 1), g(i as isize), g(i as isize + 1), g(i as isize + 2));
        // centripetal, so that close points do not make loops
        let k = |p: P, q: P| ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).powf(0.25).max(1e-3);
        let t1 = k(a, b); let t2 = t1 + k(b, c); let t3 = t2 + k(c, d);
        let l = |p: P, q: P, x: f32, y: f32, t: f32| { let u = (t - x) / (y - x); (lerp(p.0, q.0, u), lerp(p.1, q.1, u)) };
        for j in 0..n {
            let t = lerp(t1, t2, j as f32 / n as f32);
            let (a1, a2, a3) = (l(a, b, 0.0, t1, t), l(b, c, t1, t2, t), l(c, d, t2, t3, t));
            let (b1, b2) = (l(a1, a2, 0.0, t2, t), l(a2, a3, t1, t3, t));
            o.push(l(b1, b2, t1, t2, t));
        }
    }
    o.push(p[p.len() - 1]);
    o
}
/// A closed smooth shape.
pub fn blob(p: &[P]) -> Vec<P> {
    let n = p.len();
    let mut q = vec![p[n - 2], p[n - 1]];
    q.extend_from_slice(p);
    q.push(p[0]); q.push(p[1]);
    let s = spn(&q, 14);
    s[28..28 + n * 14].to_vec()
}
/// Smooth pieces with a corner where they meet.
pub fn join(parts: &[&[P]]) -> Vec<P> { parts.iter().flat_map(|p| sp(p)).collect() }
pub fn ellipse(c: P, rx: f32, ry: f32, rot: f32) -> Vec<P> {
    let (s, k) = rot.to_radians().sin_cos();
    (0..72).map(|i| {
        let a = i as f32 / 72.0 * std::f32::consts::TAU;
        let (x, y) = (a.cos() * rx, a.sin() * ry);
        (c.0 + x * k - y * s, c.1 + x * s + y * k)
    }).collect()
}
/// Turn, scale and move.
#[derive(Clone, Copy)]
pub struct Xf { pub rot: f32, pub k: f32, pub at: P }
impl Xf {
    pub fn p(&self, p: P) -> P {
        let (s, c) = self.rot.to_radians().sin_cos();
        (self.at.0 + (p.0 * c - p.1 * s) * self.k, self.at.1 + (p.0 * s + p.1 * c) * self.k)
    }
    pub fn inv(&self, p: P) -> P {
        let (s, c) = self.rot.to_radians().sin_cos();
        let (x, y) = ((p.0 - self.at.0) / self.k, (p.1 - self.at.1) / self.k);
        (x * c + y * s, -x * s + y * c)
    }
    pub fn v(&self, p: &[P]) -> Vec<P> { p.iter().map(|q| self.p(*q)).collect() }
}

// ---------- masks ----------
/// How much of each dot is covered, for the whole page.
#[derive(Clone)]
pub struct Mask { pub w: usize, pub h: usize, pub s: f32, pub d: Vec<f32> }
impl Mask {
    pub fn empty(s: f32) -> Mask {
        let (w, h) = ((W * s) as usize, (H * s) as usize);
        Mask { w, h, s, d: vec![0.0; w * h] }
    }
    pub fn poly(s: f32, pts: &[P]) -> Mask {
        let mut m = Mask::empty(s);
        let mut b = tiny_skia::PathBuilder::new();
        for (i, p) in pts.iter().enumerate() {
            if i == 0 { b.move_to(p.0, p.1) } else { b.line_to(p.0, p.1) }
        }
        b.close();
        if let Some(path) = b.finish() {
            let mut k = tiny_skia::Mask::new(m.w as u32, m.h as u32).unwrap();
            k.fill_path(&path, tiny_skia::FillRule::Winding, true, tiny_skia::Transform::from_scale(s, s));
            m.d.par_iter_mut().zip(k.data().par_iter()).for_each(|(a, b)| *a = *b as f32 / 255.0);
        }
        m
    }
    pub fn zip(&self, o: &Mask, f: impl Fn(f32, f32) -> f32 + Sync) -> Mask {
        let mut m = self.clone();
        m.d.par_iter_mut().zip(o.d.par_iter()).for_each(|(a, b)| *a = f(*a, *b));
        m
    }
    pub fn and(&self, o: &Mask) -> Mask { self.zip(o, |a, b| a * b) }
    pub fn or(&self, o: &Mask) -> Mask { self.zip(o, |a, b| a.max(b)) }
    pub fn not(&self, o: &Mask) -> Mask { self.zip(o, |a, b| a * (1.0 - b)) }
    pub fn map(&self, f: impl Fn(f32) -> f32 + Sync) -> Mask {
        let mut m = self.clone();
        m.d.par_iter_mut().for_each(|a| *a = f(*a));
        m
    }
    pub fn moved(&self, dx: f32, dy: f32) -> Mask {
        let (ix, iy) = ((dx * self.s).round() as isize, (dy * self.s).round() as isize);
        let mut m = Mask::empty(self.s);
        let w = self.w;
        m.d.par_chunks_mut(w).enumerate().for_each(|(y, r)| {
            let sy = y as isize - iy;
            if sy < 0 || sy >= self.h as isize { return; }
            for x in 0..w {
                let sx = x as isize - ix;
                if sx >= 0 && sx < w as isize { r[x] = self.d[sy as usize * w + sx as usize]; }
            }
        });
        m
    }
    pub fn blur(&self, r: f32) -> Mask {
        let mut m = self.clone();
        m.d = blur1(&self.d, self.w, self.h, r * self.s);
        m
    }
}
fn box_row(src: &[f32], dst: &mut [f32], r: usize) {
    let n = src.len();
    let k = 1.0 / (2 * r + 1) as f32;
    let at = |i: isize| src[i.clamp(0, n as isize - 1) as usize];
    let mut a: f32 = (-(r as isize)..=r as isize).map(at).sum();
    for i in 0..n {
        dst[i] = a * k;
        a += at(i as isize + r as isize + 1) - at(i as isize - r as isize);
    }
}
fn flip(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut o = vec![0.0; w * h];
    o.par_chunks_mut(h).enumerate().for_each(|(x, c)| for y in 0..h { c[y] = src[y * w + x]; });
    o
}
pub fn blur1(d: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    let r = ((sigma * sigma + 0.08).sqrt() - 0.28).round().max(0.0) as usize;
    if r == 0 { return d.to_vec(); }
    let pass = |v: &[f32], w: usize| -> Vec<f32> {
        let mut o = vec![0.0; v.len()];
        o.par_chunks_mut(w).zip(v.par_chunks(w)).for_each(|(o, v)| {
            let mut t = vec![0.0; w];
            box_row(v, o, r); box_row(o, &mut t, r); box_row(&t, o, r);
        });
        o
    };
    let a = pass(d, w);
    let b = pass(&flip(&a, w, h), h);
    flip(&b, h, w)
}

// ---------- layers ----------
#[derive(Clone, Copy, PartialEq)]
pub enum B { Normal, Mul, Screen, Add, Soft }

/// Colour times cover, so layers can be put on each other.
#[derive(Clone)]
pub struct Layer { pub w: usize, pub h: usize, pub s: f32, pub d: Vec<C> }

pub struct Tile { x0: usize, y0: usize, w: usize, d: Vec<C> }

fn put(d: &mut C, c: C, a: f32, b: B) {
    if a <= 0.0 { return; }
    match b {
        B::Normal => { for i in 0..3 { d[i] = d[i] * (1.0 - a) + c[i] * a; } d[3] += a * (1.0 - d[3]); }
        B::Add => for i in 0..3 { d[i] += c[i] * a; },
        _ => {
            if d[3] <= 0.0 { return; }
            for i in 0..3 {
                let u = d[i] / d[3];
                let m = match b {
                    B::Mul => u * c[i],
                    B::Screen => 1.0 - (1.0 - u) * (1.0 - c[i]),
                    _ => if c[i] < 0.5 { 2.0 * u * c[i] + u * u * (1.0 - 2.0 * c[i]) } else { 2.0 * u * (1.0 - c[i]) + u.max(0.0).sqrt() * (2.0 * c[i] - 1.0) },
                };
                d[i] = lerp(u, m, a) * d[3];
            }
        }
    }
}

/// A line with a place along (t, 0 to 1) and across (s, -1 to 1).
pub struct Ribbon<'a> {
    pub line: Vec<P>,
    pub wide: Box<dyn Fn(f32) -> f32 + Sync + Send + 'a>,
    pub look: Box<dyn Fn(&At) -> C + Sync + Send + 'a>,
}
pub struct At { pub t: f32, pub s: f32, pub edge: f32, pub w: f32, pub p: P, pub len: f32 }

impl<'a> Ribbon<'a> {
    pub fn tile(&self, s: f32) -> Option<Tile> {
        let l = &self.line;
        if l.len() < 2 { return None; }
        let mut acc = vec![0.0];
        for i in 1..l.len() { acc.push(acc[i - 1] + ((l[i].0 - l[i - 1].0).powi(2) + (l[i].1 - l[i - 1].1).powi(2)).sqrt()); }
        let len = acc[l.len() - 1].max(1e-3);
        let wm = (0..=32).map(|i| (self.wide)(i as f32 / 32.0)).fold(0.0, f32::max) + 2.0 / s;
        let (mut x0, mut y0, mut x1, mut y1) = (1e9f32, 1e9f32, -1e9f32, -1e9f32);
        for p in l { x0 = x0.min(p.0); y0 = y0.min(p.1); x1 = x1.max(p.0); y1 = y1.max(p.1); }
        let cl = |v: f32, m: f32| (v * s).clamp(0.0, m * s) as usize;
        let (ax, ay, bx, by) = (cl(x0 - wm, W), cl(y0 - wm, H), cl(x1 + wm + 1.0, W), cl(y1 + wm + 1.0, H));
        if bx <= ax || by <= ay { return None; }
        let (w, h) = (bx - ax, by - ay);
        let mut best = vec![(1e9f32, 0.0f32, 0.0f32); w * h];
        for i in 1..l.len() {
            let (a, b) = (l[i - 1], l[i]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let q = (dx * dx + dy * dy).max(1e-6);
            let lx = ((a.0.min(b.0) - wm) * s) as isize - ax as isize;
            let hx = ((a.0.max(b.0) + wm) * s) as isize + 1 - ax as isize;
            let ly = ((a.1.min(b.1) - wm) * s) as isize - ay as isize;
            let hy = ((a.1.max(b.1) + wm) * s) as isize + 1 - ay as isize;
            for y in ly.max(0)..hy.min(h as isize) {
                for x in lx.max(0)..hx.min(w as isize) {
                    let (px, py) = ((x as f32 + ax as f32 + 0.5) / s - a.0, (y as f32 + ay as f32 + 0.5) / s - a.1);
                    let u = ((px * dx + py * dy) / q).clamp(0.0, 1.0);
                    let (ex, ey) = (px - u * dx, py - u * dy);
                    let d = ex * ex + ey * ey;
                    let e = &mut best[y as usize * w + x as usize];
                    if d < e.0 { *e = (d, (acc[i - 1] + u * q.sqrt()) / len, if dx * py - dy * px > 0.0 { 1.0 } else { -1.0 }); }
                }
            }
        }
        let mut d = vec![[0.0; 4]; w * h];
        for y in 0..h { for x in 0..w {
            let (q, t, sg) = best[y * w + x];
            if q > 1e8 { continue; }
            let r = q.sqrt();
            let wd = (self.wide)(t);
            // thinner than a dot: keep it, but fainter
            let cov = if wd * s < 0.5 { ((wd * s + 0.5 - r * s).clamp(0.0, 1.0)) * (wd * s * 2.0).min(1.0) } else { (0.5 + (wd - r) * s).clamp(0.0, 1.0) };
            if cov <= 0.0 { continue; }
            let p = ((x as f32 + ax as f32 + 0.5) / s, (y as f32 + ay as f32 + 0.5) / s);
            let c = (self.look)(&At { t, s: sg * (r / wd.max(1e-3)).min(1.0), edge: wd - r, w: wd, p, len });
            d[y * w + x] = [c[0], c[1], c[2], c[3] * cov];
        } }
        Some(Tile { x0: ax, y0: ay, w, d })
    }
}

impl Layer {
    pub fn new(s: f32) -> Layer {
        let (w, h) = ((W * s) as usize, (H * s) as usize);
        Layer { w, h, s, d: vec![[0.0; 4]; w * h] }
    }
    pub fn poly(&self, p: &[P]) -> Mask { Mask::poly(self.s, p) }
    pub fn fill(&mut self, m: &Mask, b: B, f: impl Fn(P) -> C + Sync) {
        let (w, s) = (self.w, self.s);
        self.d.par_chunks_mut(w).zip(m.d.par_chunks(w)).enumerate().for_each(|(y, (r, k))| for x in 0..w {
            if k[x] > 0.0 {
                let c = f(((x as f32 + 0.5) / s, (y as f32 + 0.5) / s));
                put(&mut r[x], c, c[3] * k[x], b);
            }
        });
    }
    pub fn all(&mut self, b: B, f: impl Fn(P) -> C + Sync) {
        let m = Mask::empty(self.s).map(|_| 1.0);
        self.fill(&m, b, f);
    }
    pub fn stamp(&mut self, t: &Tile, clip: Option<&Mask>, b: B) {
        let w = self.w;
        self.d.par_chunks_mut(w).skip(t.y0).zip(t.d.par_chunks(t.w)).enumerate().for_each(|(y, (r, k))| {
            for (x, c) in k.iter().enumerate() {
                if c[3] <= 0.0 { continue; }
                let a = match clip { Some(m) => c[3] * m.d[(y + t.y0) * w + x + t.x0], None => c[3] };
                put(&mut r[x + t.x0], *c, a, b);
            }
        });
    }
    /// Many ribbons, in order, made on all cores.
    pub fn ribbons(&mut self, v: &[Ribbon], clip: Option<&Mask>, b: B) {
        for ch in v.chunks(24) {
            let t: Vec<_> = ch.par_iter().map(|r| r.tile(self.s)).collect();
            for t in t.iter().flatten() { self.stamp(t, clip, b); }
        }
    }
    /// An ink line that is thin at both ends.
    pub fn ink(&mut self, pts: &[P], w: f32, c: C, clip: Option<&Mask>) { self.inkv(&sp(pts), w, 0.0, 0.0, c, clip) }
    /// `a` and `z` say how thick the start and the end are (0 to 1).
    pub fn inkv(&mut self, line: &[P], w: f32, a: f32, z: f32, c: C, clip: Option<&Mask>) {
        let r = Ribbon { line: line.to_vec(), wide: Box::new(move |t| w * 0.5 * lerp(a, 1.0, smooth(0.0, 0.35, t)) * lerp(z, 1.0, smooth(1.0, 0.6, t))), look: Box::new(move |_| c) };
        if let Some(t) = r.tile(self.s) { self.stamp(&t, clip, B::Normal); }
    }
    pub fn alpha(&self) -> Mask {
        let mut m = Mask::empty(self.s);
        m.d.par_iter_mut().zip(self.d.par_iter()).for_each(|(a, c)| *a = c[3]);
        m
    }
    pub fn over(&mut self, o: &Layer) {
        self.d.par_iter_mut().zip(o.d.par_iter()).for_each(|(d, c)| for i in 0..4 { d[i] = d[i] * (1.0 - c[3]) + c[i]; });
    }
    pub fn add(&mut self, o: &Layer, k: f32) {
        self.d.par_iter_mut().zip(o.d.par_iter()).for_each(|(d, c)| for i in 0..3 { d[i] += c[i] * k; });
    }
    pub fn blur(&self, r: f32) -> Layer {
        let mut o = self.clone();
        for ch in 0..4 {
            let v: Vec<f32> = self.d.par_iter().map(|c| c[ch]).collect();
            let v = blur1(&v, self.w, self.h, r * self.s);
            o.d.par_iter_mut().zip(v.par_iter()).for_each(|(c, v)| c[ch] = *v);
        }
        o
    }
    /// Save a part of the page: x, y, w, h in page units.
    pub fn save(&self, name: &str, cut: Option<[f32; 4]>) {
        let c = cut.unwrap_or([0.0, 0.0, W, H]);
        let (x0, y0) = ((c[0] * self.s) as usize, (c[1] * self.s) as usize);
        let (w, h) = (((c[2] * self.s) as usize).min(self.w - x0), ((c[3] * self.s) as usize).min(self.h - y0));
        let mut o = vec![0u8; w * h * 3];
        o.par_chunks_mut(w * 3).enumerate().for_each(|(y, r)| for x in 0..w {
            let c = self.d[(y + y0) * self.w + x + x0];
            let g = (hash(x as i32, y as i32, 5) + hash(x as i32, y as i32, 6) - 1.0) * 0.9;
            for i in 0..3 { r[x * 3 + i] = (c[i].clamp(0.0, 1.0) * 255.0 + 0.5 + g).clamp(0.0, 255.0) as u8; }
        });
        let f = std::io::BufWriter::new(std::fs::File::create(name).unwrap());
        let mut e = png::Encoder::new(f, w as u32, h as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&o).unwrap();
    }
}

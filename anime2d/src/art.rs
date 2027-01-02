//! Ways to put paint down: flat shapes, soft tints, dry brushes, ink and hatching.
use crate::paint::*;

pub type Pt<'a> = &'a [P];
/// A smooth line that keeps its sharp corners.
pub fn sc(p: Pt) -> Vec<P> {
    let mut o = vec![];
    let mut from = 0;
    for i in 1..p.len() {
        let corner = i + 1 < p.len() && {
            let (a, b) = ((p[i].0 - p[i - 1].0, p[i].1 - p[i - 1].1), (p[i + 1].0 - p[i].0, p[i + 1].1 - p[i].1));
            let n = ((a.0 * a.0 + a.1 * a.1) * (b.0 * b.0 + b.1 * b.1)).sqrt().max(1e-3);
            (a.0 * b.0 + a.1 * b.1) / n < 0.50
        };
        if corner || i + 1 == p.len() { o.extend(sp(&p[from..=i])); from = i; }
    }
    o
}
pub struct Art { pub l: Layer, pub n: i32, /// How much the hand shakes.
    pub shake: f32 }

impl Art {
    /// A flat shape.
    pub fn shape(&mut self, p: Pt, f: impl Fn(P) -> C + Sync) -> Mask {
        let m = self.l.poly(&sc(&closed(p)));
        self.l.fill(&m, B::Normal, f);
        m
    }
    /// Shade or light with a soft edge, only inside `m`.
    pub fn tint(&mut self, m: &Mask, p: Pt, c: C, soft: f32) {
        let k = self.l.poly(&sc(&closed(p))).blur(soft).and(m);
        self.l.fill(&k, B::Normal, |_| c);
    }
    /// A wide dry brush: streaks along the line, soft ends.
    pub fn brush(&mut self, m: &Mask, p: Pt, w: f32, c: C) {
        self.n += 1;
        let s = self.n as f32 * 7.3;
        let r = Ribbon { line: sp(p), wide: Box::new(move |t| w * smooth(-0.05, 0.25, t) * smooth(1.05, 0.55, t)), look: Box::new(move |a| {
            let x = a.s * a.w;
            let n = fbm(x * 0.16 + s, a.t * a.len * 0.006 + s, 5, 3);
            al(c, smooth(0.30, 0.62, n + 0.25 * (1.0 - a.s.abs())) * smooth(1.0, 0.55, a.s.abs()) * smooth(0.0, 0.15, a.t) * smooth(1.0, 0.6, a.t))
        }) };
        self.l.ribbons(&[r], Some(m), B::Normal);
    }
    /// Ink with a hand in it: the width and the strength change along the line.
    pub fn pen(&mut self, p: Pt, w: f32, c: C) { self.penm(p, w, c, None) }
    pub fn penm(&mut self, p: Pt, w: f32, c: C, m: Option<&Mask>) {
        self.n += 1;
        let s = self.n as f32 * 3.1;
        let k = self.shake;
        // the shake follows the length of the line, so short lines do not get rough
        let (mut far, mut last) = (0.0f32, p[0]);
        let q: Vec<P> = sc(p).iter().map(|q| { far += ((q.0 - last.0).powi(2) + (q.1 - last.1).powi(2)).sqrt(); last = *q; (q.0 + (noise(far * 0.03, s, 3) - 0.5) * k, q.1 + (noise(far * 0.03, s, 4) - 0.5) * k) }).collect();
        let r = Ribbon { line: q, wide: Box::new(move |t| w * 0.5 * smooth(-0.03, 0.10, t) * smooth(1.03, 0.90, t) * (0.55 + 0.9 * noise(t * 9.0, s, 7))), look: Box::new(move |a| al(c, 0.72 + 0.28 * noise(a.t * 14.0, s, 8))) };
        self.l.ribbons(&[r], m, B::Normal);
    }
}
pub fn closed(p: Pt) -> Vec<P> { let mut v = p.to_vec(); v.push(p[0]); v }
pub fn hx(h: u32, a: f32) -> C { al(hex(h), a) }
pub fn dist(p: P, c: P) -> f32 { ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt() }
/// Large soft changes of tone, like paint that was mixed on the page.
pub fn mottle(p: P, s: i32) -> f32 { fbm(p.0 * 0.011, p.1 * 0.011, s, 3) - 0.5 }

impl Art {
    pub fn new(s: f32, seed: i32) -> Art { Art { l: Layer::new(s), n: seed, shake: 1.1 } }
    /// Light on the edge that faces `to`, `w` wide, broken up a little like a brush would.
    pub fn rim(&mut self, m: &Mask, to: P, w: f32, c: C, soft: f32, power: impl Fn(P) -> f32 + Sync) {
        let r = m.not(&m.moved(-to.0 * w, -to.1 * w)).blur(soft).and(m);
        self.l.fill(&r, B::Normal, |p| al(c, (power(p) * (0.55 + 0.9 * noise(p.0 * 0.05, p.1 * 0.05, 31))).clamp(0.0, 1.0)));
    }
}

impl Art {
    /// Shade with one clean edge that wanders like the edge of a shadow on cloth.
    pub fn shade(&mut self, m: &Mask, p: Pt, c: C, wander: f32) {
        self.n += 1;
        let mut k = self.l.poly(&sc(&closed(p))).blur(8.0);
        let (w, s, z) = (k.w, k.s, self.n as f32 * 5.3);
        use rayon::prelude::*;
        k.d.par_chunks_mut(w).enumerate().for_each(|(y, r)| for (x, v) in r.iter_mut().enumerate() {
            if *v <= 0.02 { *v = 0.0; continue; }
            let (x, y) = (x as f32 / s, y as f32 / s);
            // long waves across the sleeve, short ones along it
            let n = (noise(x * 0.010 + z, y * 0.026 + x * 0.008, 24) - 0.5) * 0.9 + (noise(x * 0.03 + z, y * 0.07, 25) - 0.5) * 0.22;
            *v = smooth(0.44, 0.54, *v + n * wander);
        });
        let k = k.and(m);
        self.l.fill(&k, B::Normal, |_| c);
    }
    /// A piece of shade beside a crease: hard at the crease, a clean far edge, thin ends. `side` is 1 or -1.
    pub fn fold(&mut self, m: &Mask, p: Pt, w: f32, side: f32, c: C) {
        self.n += 1;
        let k = self.n as f32 * 2.7;
        let r = Ribbon { line: sp(p), wide: Box::new(move |_| w * 1.5), look: Box::new(move |a| {
            let s = a.s * side * 1.5;
            let end = smooth(0.0, 0.5, a.t) * smooth(1.0, 0.5, a.t);
            let far = end * (0.65 + 0.55 * noise(a.t * 3.0, k, 22));
            al(c, if s < 0.0 { 0.0 } else { smooth(far + 0.14, far - 0.10, s) * smooth(0.0, 0.1, a.t) * smooth(1.0, 0.9, a.t) })
        }) };
        self.l.ribbons(&[r], Some(m), B::Normal);
    }
    /// A whole fold: shade, a darker core, and ink along a part of it.
    pub fn crease(&mut self, m: &Mask, p: Pt, w: f32, side: f32, shade: C, ink: C) {
        self.fold(m, p, w * 1.25, side, shade);
        self.fold(m, p, w * 0.42, side, mix(shade, [0.27, 0.22, 0.44, 1.0], 0.55));
        let n = p.len().max(3) - 1;
        self.penm(&p[..n], 1.7, ink, Some(m));
    }
}

/// The colours of one head of hair, from light to dark.
#[derive(Clone, Copy)]
pub struct Tone { pub light: C, pub mid: C, pub dark: C, pub shine: C, pub tip: C, pub ink: C }

/// One lock of hair: wide in the middle, pointed at the tip, with a dark side, strands and a broken shine.
pub fn lock<'a>(p: Pt, w: f32, k: Tone, shine: f32, at: f32, seed: f32) -> Ribbon<'a> {
    Ribbon {
        line: sp(p),
        wide: Box::new(move |t| w * lerp(0.10, 1.0, smooth(-0.02, 0.26, t)) * (1.0 - t).max(0.0).powf(0.62).min(1.0) * 1.15 + 0.2),
        look: Box::new(move |a| {
            let hair = noise(a.s * 4.0 + seed, a.t * 1.3, 11);
            let fine = noise(a.s * 6.5 + seed * 3.0, a.t * 1.5, 12);
            let side = a.s + (hair - 0.5) * 0.9;
            let mut c = mix(k.mid, k.dark, smooth(0.22, 0.34, side));
            c = mix(c, k.light, smooth(-0.30, -0.42, side) * 0.85);
            c = mix(c, k.tip, smooth(0.55, 1.0, a.t) * 0.55);
            // deep between the roots
            c = mix(c, mix(k.dark, k.ink, 0.25), smooth(0.20, 0.02, a.t) * 0.85);
            // the shine: teeth of light that follow the strands
            let d = a.t - at - (noise(a.s * 6.0 + seed * 2.0, 0.0, 13) - 0.5) * 0.16 - a.s * a.s * 0.05;
            let sh = smooth(-0.075, -0.045, d) * smooth(0.10, 0.02, d) * smooth(0.25, 0.45, fine) * smooth(0.95, 0.7, a.s.abs());
            c = mix(c, k.shine, sh * shine);
            c = mix(c, k.ink, smooth(0.74, 0.84, noise(a.s * 9.0 + seed * 5.0, a.t * 0.9, 14)) * 0.5);
            let line = (0.55 + 1.5 * noise(a.t * 7.0, seed, 15)) * smooth(-0.05, 0.1, a.t);
            mix(c, k.ink, smooth(line + 0.55, line - 0.25, a.edge) * 0.92 * smooth(0.0, 0.14, a.t))
        }),
    }
}
/// A line that grows jagged, for lightning.
pub fn bolt(a: P, b: P, rough: f32, seed: i32) -> Vec<P> {
    let mut v = vec![a, b];
    let mut r = rough;
    for o in 0..6 {
        let mut n = vec![v[0]];
        for i in 1..v.len() {
            let (p, q) = (v[i - 1], v[i]);
            let k = (hash(i as i32, o, seed) - 0.5) * 2.0 * r;
            n.push(((p.0 + q.0) * 0.5 - (q.1 - p.1) * k, (p.1 + q.1) * 0.5 + (q.0 - p.0) * k));
            n.push(q);
        }
        v = n;
        r *= 0.82;
    }
    v
}

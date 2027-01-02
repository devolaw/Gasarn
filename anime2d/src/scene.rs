//! The storm behind her, the lightning, and the last light over everything.
use crate::{art::*, paint::*, SPARK, SUN};
use rayon::prelude::*;

/// One round heap of cloud, lit from the gap in the sky.
struct Puff { c: P, r: f32, near: f32 }

fn puff(l: &mut Layer, q: &Puff) {
    let (w, s) = (l.w, l.s);
    let r = q.r * 1.25;
    let (x0, x1) = (((q.c.0 - r) * s).max(0.0) as usize, ((q.c.0 + r) * s).clamp(0.0, w as f32) as usize);
    let (y0, y1) = (((q.c.1 - r) * s).max(0.0) as usize, ((q.c.1 + r) * s).clamp(0.0, l.h as f32) as usize);
    if x1 <= x0 || y1 <= y0 { return; }
    let d = dist(q.c, SUN);
    let (lx, ly) = ((SUN.0 - q.c.0) / d, (SUN.1 - q.c.1) / d - 0.35);
    let near = smooth(900.0, 130.0, d);
    // far clouds lose their contrast in the air
    let air = mix(hex(0x3a4680), hex(0xe7a98c), near);
    let f = |h: u32, g: u32| mix(mix(hex(h), hex(g), near), air, q.near);
    let (deep, dark, mid, lit) = (f(0x0f1535, 0x6d4664), f(0x1d2654, 0xa8697a), f(0x3a4784, 0xe9a584), f(0x7c82c4, 0xffe6ba));
    l.d[y0 * w..y1 * w].par_chunks_mut(w).enumerate().for_each(|(y, row)| for x in x0..x1 {
        let p = ((x as f32 + 0.5) / s, ((y + y0) as f32 + 0.5) / s);
        let (u, v) = ((p.0 - q.c.0) / q.r, (p.1 - q.c.1) / q.r);
        let n = fbm(p.0 * 0.026, p.1 * 0.030, 300, 5) - 0.5;
        let e = (u * u + v * v).sqrt() + n * 0.42;
        let cov = smooth(1.0, 1.0 - 3.5 / q.r.max(10.0), e);
        if cov <= 0.0 { continue; }
        let z = (1.0 - (e * e).min(1.0)).sqrt();
        let g = (u * lx + v * ly) * 0.95 + z * 0.10 + n * 0.75;
        let c = mix(deep, dark, smooth(-0.60, -0.15, g));
        let c = mix(c, mid, smooth(0.00, 0.32, g));
        let c = mix(c, lit, smooth(0.48, 0.72, g));
        // the lower side melts into the heaps below
        let a = cov * smooth(0.95, 0.0, v);
        let t = &mut row[x];
        for i in 0..3 { t[i] = lerp(t[i], c[i], a); }
    });
}
pub fn sky(a: &mut Art) {
    a.l.all(B::Normal, |p| {
        let d = dist((p.0, SUN.1 + (p.1 - SUN.1) * 1.2), SUN) + (fbm(p.0 * 0.004, p.1 * 0.009, 40, 4) - 0.5) * 130.0;
        let c = mix(hex(0xfff4d6), hex(0xffd49a), smooth(60.0, 230.0, d));
        let c = mix(c, hex(0xe9967c), smooth(200.0, 430.0, d));
        let c = mix(c, hex(0x8a6796), smooth(380.0, 640.0, d));
        let c = mix(c, hex(0x3c4a8c), smooth(560.0, 860.0, d));
        mix(c, hex(0x1b2552), smooth(800.0, 1200.0, d))
    });
    let m = Mask::empty(a.l.s).map(|_| 1.0);
    // thin high cloud, in long dry strokes
    let mut rn = Rng(77, 2);
    for i in 0..44 {
        let (x, y) = (rn.r(-100.0, 1250.0), rn.r(-20.0, 420.0));
        let (l, w) = (rn.r(130.0, 330.0), rn.r(5.0, 24.0));
        let up = -0.30 + rn.r(-0.05, 0.05);
        let near = smooth(800.0, 200.0, dist((x, y), SUN));
        let c = if i % 3 == 0 { mix(hex(0x5560a0), hex(0xc9787c), near) } else { mix(hex(0x6f79ba), hex(0xffe3b0), near) };
        a.brush(&m, &[(x - l, y - l * up + 14.0), (x - l * 0.3, y - l * 0.3 * up - 6.0), (x + l * 0.4, y + l * 0.4 * up - 4.0), (x + l, y + l * up + 12.0)], w, al(c, 0.5));
    }
    // banks of cloud: a line on the page, with big heaps low and small heaps on top
    let banks: [(&[P], f32, f32, usize, i32); 5] = [
        (&[(-60.0, 330.0), (120.0, 260.0), (300.0, 330.0), (470.0, 480.0), (640.0, 560.0)], 62.0, 0.50, 130, 1),
        (&[(1260.0, 560.0), (1120.0, 620.0), (980.0, 700.0), (860.0, 760.0), (600.0, 700.0)], 62.0, 0.40, 130, 2),
        (&[(-80.0, 520.0), (60.0, 470.0), (190.0, 540.0), (330.0, 700.0), (520.0, 860.0)], 84.0, 0.20, 150, 3),
        (&[(1290.0, 800.0), (1160.0, 850.0), (1040.0, 960.0), (900.0, 1050.0), (600.0, 950.0)], 84.0, 0.16, 150, 4),
        (&[(-80.0, 900.0), (150.0, 960.0), (400.0, 1080.0), (700.0, 1130.0), (1000.0, 1160.0), (1290.0, 1120.0)], 110.0, 0.0, 170, 5),
    ];
    for (line, size, near, n, seed) in banks {
        let l = sp(line);
        let mut rn = Rng(seed * 71, 11);
        let mut v: Vec<Puff> = (0..n).map(|_| {
            let p = l[(rn.n() * (l.len() - 1) as f32) as usize];
            let down = rn.n();
            Puff { c: (p.0 + rn.r(-30.0, 30.0), p.1 + down * size * 2.6), r: size * lerp(0.28, 1.25, down) * rn.r(0.6, 1.35), near }
        }).collect();
        v.sort_by(|a, b| a.c.1.total_cmp(&b.c.1));
        // what is under the heaps
        let mut under = l.clone();
        under.push((1300.0, 1700.0)); under.push((-100.0, 1700.0));
        if line[0].0 > 600.0 { under.reverse(); }
        let k = a.l.poly(&under).moved(0.0, size * 1.4).blur(size * 0.4);
        a.l.fill(&k, B::Normal, |p| al(mix(mix(hex(0x141b40), hex(0x7a506e), smooth(900.0, 130.0, dist(p, SUN))), hex(0x3a4680), near * 0.6), 0.9));
        for q in &v { puff(&mut a.l, q); }
    }
    a.l.all(B::Normal, |p| {
        let low = smooth(950.0, 1600.0, p.1) * 0.72;
        hx(0x090d24, low)
    });
    a.l.all(B::Normal, |p| al(hex(0x9a90f0), gauss(dist(p, SPARK), 260.0) * 0.40));
    // the eye rests on her: everything far away is a little out of focus
    a.l = a.l.blur(2.2);
    // far lightning
    for (i, (p, q, w)) in [((120.0, -10.0), (205.0, 420.0), 2.2), ((165.0, 190.0), (60.0, 470.0), 1.2)].into_iter().enumerate() {
        glow(&mut a.l, &[(bolt(p, q, 0.17, 90 + i as i32), w)], hex(0xb9b4ff), 0.5);
    }
}
fn glow(l: &mut Layer, v: &[(Vec<P>, f32)], c: C, k: f32) {
    let mut g = Layer::new(l.s);
    for (p, w) in v { g.inkv(p, *w * 2.4, 1.0, 0.3, c, None); }
    let (a, b) = (g.blur(5.0), g.blur(22.0));
    l.add(&b, 2.2 * k);
    l.add(&a, 1.5 * k);
    for (p, w) in v { l.inkv(p, *w * 1.4, 1.0, 0.25, mix(c, hex(0xffffff), 0.85), None); }
}
pub fn spark(a: &mut Art) {
    let c = SPARK;
    let mut v = vec![];
    // from the ball of light to each finger tip, and up into the sky
    for (i, (q, w)) in [((262.0, 872.0), 2.6), ((340.0, 872.0), 2.4), ((246.0, 900.0), 1.8), ((380.0, 905.0), 2.0), ((350.0, 938.0), 1.6), ((395.0, 560.0), 3.0), ((215.0, 640.0), 2.4), ((440.0, 720.0), 1.6), ((180.0, 800.0), 1.6)].into_iter().enumerate() {
        v.push((bolt(c, q, 0.24, 120 + i as i32 * 7), w));
    }
    v.push((bolt((395.0, 560.0), (330.0, 300.0), 0.2, 201), 2.2));
    v.push((bolt((395.0, 560.0), (470.0, 430.0), 0.2, 202), 1.1));
    v.push((bolt((215.0, 640.0), (120.0, 560.0), 0.2, 203), 1.2));
    v.push((bolt((330.0, 300.0), (385.0, -20.0), 0.16, 204), 1.6));
    glow(&mut a.l, &v, hex(0xa99bff), 0.75);
    let s = a.l.s;
    let w = a.l.w;
    a.l.d.par_chunks_mut(w).enumerate().for_each(|(y, r)| for (x, d) in r.iter_mut().enumerate() {
        let p = (x as f32 / s, y as f32 / s);
        let q = dist(p, c);
        let an = (p.1 - c.1).atan2(p.0 - c.0);
        let ray = noise(an * 5.0 + 20.0, 0.0, 77).powi(3);
        let k = [0.86, 0.84, 1.0];
        let g = gauss(q, 15.0) * 1.2 + gauss(q, 50.0) * (0.30 + 0.5 * ray) + gauss(q, 170.0) * 0.16;
        for i in 0..3 { d[i] += k[i] * g; }
    });
    // sparks that fly off
    let mut rn = Rng(5, 9);
    let mut v = vec![];
    for _ in 0..70 {
        let (an, r) = (rn.r(0.0, 6.283), rn.r(40.0, 1.0f32).abs() + 260.0 * rn.n() * rn.n());
        let p = (c.0 + an.cos() * r, c.1 + an.sin() * r * 0.9 - 20.0);
        let (l, w) = (rn.r(2.0, 9.0), rn.r(0.7, 2.0));
        v.push((vec![p, (p.0 + an.cos() * l, p.1 + an.sin() * l)], w));
    }
    glow(&mut a.l, &v, hex(0xc9beff), 0.5);
}

pub fn finish(pg: &mut Layer) {
    let mut b = pg.clone();
    b.d.par_iter_mut().for_each(|c| { let y = c[0] * 0.3 + c[1] * 0.5 + c[2] * 0.2; let k = smooth(0.74, 1.05, y); for i in 0..3 { c[i] *= k; } });
    let (b1, b2) = (b.blur(8.0), b.blur(46.0));
    let (w, s) = (pg.w, pg.s);
    pg.d.par_chunks_mut(w).zip(b1.d.par_chunks(w)).zip(b2.d.par_chunks(w)).enumerate().for_each(|(y, ((r, g), h))| for x in 0..w {
        let p = (x as f32 / s, y as f32 / s);
        let sun = gauss(dist(p, SUN), 330.0) * 0.20;
        let low = smooth(1180.0, 1640.0, p.1) * 0.55;
        let warm = [1.0, 0.80, 0.55];
        for i in 0..3 {
            let add = (sun * warm[i] + g[x][i] * 0.14 + h[x][i] * 0.26).min(1.0);
            let u = 1.0 - (1.0 - r[x][i].clamp(0.0, 1.0)) * (1.0 - add);
            r[x][i] = u * (1.0 - low * [1.0, 0.95, 0.75][i]) + (noise(p.0 * 1.3, p.1 * 1.3, 9) - 0.5) * 0.012;
        }
    });
}

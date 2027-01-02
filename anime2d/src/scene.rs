//! Sky, moon, sea, lightning, the ball of storm and the last light.
use crate::paint::*;

pub const MOON: (f32, f32, f32) = (690.0, 520.0, 418.0);
pub const ORB: P = (152.0, 712.0);

fn sky(p: P) -> C {
    let c = mix(hex(0x0f1036), hex(0x2c2670), smooth(-50.0, 560.0, p.1));
    let c = mix(c, hex(0x6a4fbc), smooth(420.0, 980.0, p.1));
    let c = mix(c, hex(0xffb0b4), smooth(860.0, 1290.0, p.1));
    let d = ((p.0 - MOON.0).powi(2) + (p.1 - MOON.1).powi(2)).sqrt();
    mix(c, hex(0x9fb0ff), smooth(900.0, 380.0, d) * 0.55)
}
/// One round heap of cloud, lit on the side of the moon.
fn puff(c: P, r: f32, seed: i32, tint: [C; 4], up: f32) -> Ribbon<'static> {
    let (dx, dy) = (MOON.0 - c.0, (MOON.1 - 260.0 - c.1) * up.abs());
    let n = (dx * dx + dy * dy).sqrt().max(1.0);
    let (lx, ly) = (dx / n * 0.75, if up > 0.0 { (dy / n).min(-0.55) } else { 0.8 });
    Ribbon { line: vec![c, (c.0 + 0.1, c.1)], wide: Box::new(move |_| r * 1.3), look: Box::new(move |a| {
        let (u, v) = ((a.p.0 - c.0) / r, (a.p.1 - c.1) / (r * 0.86));
        let n = fbm(a.p.0 * 1.9 / r + 7.0, a.p.1 * 1.9 / r, seed, 2) - 0.5;
        // small round bumps on the rim
        let b = (noise(a.p.0 * 5.5 / r, a.p.1 * 5.5 / r, seed + 5) - 0.5).abs();
        let d = (u * u + v * v).sqrt() + n * 0.50 + b * 0.26;
        let al0 = smooth(1.0, 1.0 - 2.2 / r, d);
        if al0 <= 0.0 { return [0.0; 4]; }
        let t = 0.42 + 0.46 * (u * lx + v * ly) + n * 0.45 - b * 0.25;
        let c = mix(tint[0], tint[1], smooth(0.20, 0.34, t));
        let c = mix(c, tint[2], smooth(0.46, 0.58, t));
        let c = mix(c, tint[3], smooth(0.70, 0.80, t));
        // the far side of each heap melts into the next one
        al(c, al0 * if up > 0.0 { smooth(1.05, 0.35, v * 1.0 + n) } else { smooth(1.05, 0.35, -v + n) })
    }) }
}
/// Many heaps under a line, from the back to the front.
fn bank(l: &mut Layer, top: &[P], low: f32, r0: f32, seed: i32, tint: [C; 4]) {
    let mut rn = Rng(seed, 1);
    let line = sp(top);
    let at = |x: f32| { let i = line.iter().position(|p| p.0 >= x).unwrap_or(line.len() - 1); line[i].1 };
    let mut v = vec![];
    let mut row = 0;
    loop {
        let r1 = r0 * (1.0 + row as f32 * 0.16);
        let mut x = -60.0 + rn.r(0.0, r1);
        let mut any = false;
        while x < W + 80.0 {
            let r = r1 * rn.r(0.65, 1.35);
            let y = at(x) + r * 0.7 + row as f32 * r0 * 0.72 + rn.r(-0.3, 0.3) * r1;
            if y < low + r { any = true; v.push(puff((x, y), r, rn.r(0.0, 9999.0) as i32, tint, 1.0)); }
            x += r * 0.85;
        }
        row += 1;
        if !any || row > 14 { break; }
    }
    l.ribbons(&v, None, B::Normal);
}

pub fn back(s: f32) -> Layer {
    let mut l = Layer::new(s);
    l.all(B::Normal, sky);
    // stars
    let mut rn = Rng(301, 2);
    for _ in 0..170 {
        let (x, y, r) = (rn.r(0.0, W), rn.r(0.0, 620.0), rn.r(0.5, 1.9));
        let a = rn.r(0.3, 0.95);
        l.ribbons(&[Ribbon { line: vec![(x, y), (x + 0.1, y)], wide: Box::new(move |_| r), look: Box::new(move |_| al(hex(0xe8eaff), a)) }], None, B::Normal);
    }
    // the moon: a big, pale disc with flat seas on it
    let m = l.poly(&ellipse((MOON.0, MOON.1), MOON.2, MOON.2, 0.0));
    l.fill(&m.blur(60.0), B::Add, |_| al(hex(0x8f9cff), 0.34));
    l.fill(&m, B::Normal, |p| {
        let c = mix(hex(0xf6ecea), hex(0xc9bdf2), smooth(MOON.1 - 380.0, MOON.1 + 420.0, p.1 + (p.0 - MOON.0) * 0.35));
        let n = fbm(p.0 * 0.0052, p.1 * 0.0052, 77, 4);
        let c = mix(c, hex(0xb3a8e6), smooth(0.52, 0.545, n) * 0.62);
        mix(c, hex(0xa196dc), smooth(0.60, 0.62, n) * 0.5)
    });
    l.inkv(&{ let mut e = ellipse((MOON.0, MOON.1), MOON.2 - 2.0, MOON.2 - 2.0, 0.0); e.push(e[0]); e }, 4.0, 1.0, 1.0, al(hex(0xffffff), 0.8), None);

    bank(&mut l, &[(-90.0, 800.0), (60.0, 850.0), (220.0, 960.0), (420.0, 1060.0), (640.0, 1130.0), (820.0, 1020.0), (960.0, 850.0), (1080.0, 690.0), (1300.0, 560.0)], 1310.0, 52.0, 41, [hex(0x6a50b0), hex(0xa078d0), hex(0xe6a8d6), hex(0xffe2d2)]);
    for (i, (a, b)) in [((1096.0, 120.0), (1040.0, 1200.0)), ((1150.0, 420.0), (1180.0, 1190.0))].into_iter().enumerate() { bolt(&mut l, a, b, 4.0 - i as f32 * 1.6, 600 + i as i32 * 5, 0.6, 110.0); }
    bank(&mut l, &[(-90.0, 1020.0), (100.0, 1060.0), (300.0, 1140.0), (600.0, 1210.0), (860.0, 1160.0), (1020.0, 1050.0), (1140.0, 930.0), (1300.0, 860.0)], 1310.0, 46.0, 97, [hex(0x2c2468), hex(0x4a3a93), hex(0x8262c2), hex(0xe0a8e0)]);
    // the storm hangs in from above
    let mut rn = Rng(55, 2);
    let mut v = vec![];
    for row in 0..4 {
        let mut x = -70.0;
        while x < W + 90.0 {
            let r = rn.r(55.0, 110.0) * (1.0 + row as f32 * 0.1);
            let side = smooth(260.0, 700.0, (x - 640.0f32).abs()) * 130.0;
            v.push(puff((x, 64.0 + side - row as f32 * 50.0 - r * 0.7), r, rn.r(0.0, 9999.0) as i32, [hex(0x17133f), hex(0x251e5c), hex(0x3e3385), hex(0x7a67c8)], -1.0));
            x += r * 0.8;
        }
    }
    l.ribbons(&v, None, B::Normal);

    // the sea
    let m = l.poly(&[(0.0, 1300.0), (W, 1300.0), (W, H + 9.0), (0.0, H + 9.0)]);
    l.fill(&m, B::Normal, |p| {
        let f = (p.1 - 1300.0) / 300.0;
        let z = 1.0 / (0.07 + f * 0.30);
        let n = fbm((p.0 - 600.0) * 0.010 * z * 0.35, z * 3.4, 90, 3);
        let n2 = fbm((p.0 - 600.0) * 0.022 * z * 0.35 + 40.0, z * 7.0, 95, 2);
        let c = mix(hex(0x7d60c9), hex(0x1a1548), smooth(0.0, 0.75, f));
        let c = mix(c, hex(0x3a2f86), smooth(0.50, 0.54, n) * 0.8);
        let c = mix(c, hex(0xb79cf5), smooth(0.60, 0.63, n2) * 0.65 * (1.0 - f * 0.6));
        let path = smooth(330.0, 40.0, (p.0 - MOON.0 - 150.0).abs() * (1.0 - f * 0.3));
        mix(c, hex(0xffe6da), smooth(0.50, 0.56, n2) * path * 0.85)
    });
    l.fill(&l.poly(&[(0.0, 1297.0), (W, 1297.0), (W, 1302.0), (0.0, 1302.0)]).blur(1.5), B::Normal, |_| hex(0xffe9ff));
    l
}

/// A lightning line that breaks again and again.
pub fn path(a: P, b: P, seed: i32, rough: f32) -> Vec<P> {
    let mut v = vec![a, b];
    let mut r = rough;
    let mut rn = Rng(seed, 1);
    for _ in 0..7 {
        let mut o = vec![v[0]];
        for q in v.windows(2) {
            let (dx, dy) = (q[1].0 - q[0].0, q[1].1 - q[0].1);
            let n = (dx * dx + dy * dy).sqrt().max(1e-3);
            let k = rn.r(-1.0, 1.0) * r;
            o.push((lerp(q[0].0, q[1].0, 0.5) - dy / n * k, lerp(q[0].1, q[1].1, 0.5) + dx / n * k));
            o.push(q[1]);
        }
        v = o;
        r *= 0.52;
    }
    v
}
pub fn bolt(l: &mut Layer, a: P, b: P, w: f32, seed: i32, k: f32, rough: f32) {
    let main = path(a, b, seed, rough);
    let mut g = Layer::new(l.s);
    let mut lines = vec![(main.clone(), w, 0.55)];
    let mut rn = Rng(seed + 77, 4);
    let n = main.len();
    for i in 0..9 {
        let j = (rn.r(0.08, 0.86) * n as f32) as usize;
        let p = main[j];
        let d = rn.r(90.0, 260.0);
        let an = rn.r(0.35, 1.0) * if rn.n() < 0.5 { -1.0 } else { 1.0 };
        let q = (p.0 + d * an, p.1 + d * rn.r(0.5, 1.0));
        let c = path(p, q, seed + 200 + i, d * 0.16);
        let m = c[c.len() / 2];
        lines.push((path(m, (m.0 + d * an * 0.2, m.1 + d * 0.5), seed + 300 + i, d * 0.09), w * 0.22, 0.0));
        lines.push((c, w * 0.42, 0.0));
    }
    for (p, w, z) in &lines { g.inkv(p, *w * 2.6, 1.0, *z, al(hex(0xb47cff), k), None); }
    let wide = g.blur(20.0);
    let near = g.blur(5.0);
    l.add(&wide, 0.75);
    l.add(&near, 0.55);
    for (p, w, z) in &lines { l.inkv(p, *w, 1.0, *z, al(hex(0xfdf6ff), k.sqrt()), None); }
}

pub fn orb(l: &mut Layer) {
    let (c, r) = (ORB, 50.0);
    let d = move |p: P| ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt();
    l.all(B::Add, |p| al(hex(0x8d4dff), 0.10 * gauss(d(p), 80.0) + 0.10 * gauss(d(p), 220.0)));
    l.fill(&l.poly(&ellipse(c, r, r, 0.0)), B::Normal, |p| {
        let q = d(p) / r;
        let n = fbm(p.0 * 0.05, p.1 * 0.05, 15, 3);
        let v = q + (n - 0.5) * 0.7;
        let k = mix(hex(0xffffff), hex(0xe7c4ff), smooth(0.25, 0.45, v));
        let k = mix(k, hex(0xa35cff), smooth(0.60, 0.68, v));
        let k = mix(k, hex(0x5a22c9), smooth(0.86, 0.92, v) * 0.8);
        al(mix(k, hex(0xf7e6ff), smooth(0.90, 0.97, q)), 0.95)
    });
    // arcs that run around it, and down to the fingers
    let mut g = Layer::new(l.s);
    let mut v = vec![];
    for i in 0..7 {
        let a = i as f32 * 0.9 + 0.3;
        let (r0, r1) = (r * (1.02 + 0.10 * (i % 3) as f32), r * (1.20 + 0.16 * (i % 2) as f32));
        let pt = |x: f32, r: f32| (c.0 + x.cos() * r, c.1 + x.sin() * r);
        let base = spn(&[pt(a, r0), pt(a + 0.5, r1), pt(a + 1.1, r1 * 0.98), pt(a + 1.6, r0)], 5);
        let mut o = vec![];
        for (j, w) in base.windows(2).enumerate() { o.extend(path(w[0], w[1], 900 + i * 31 + j as i32, 3.5)); }
        v.push((o, 2.6));
    }
    for (i, t) in crate::body::tips().into_iter().enumerate() {
        let n = ((t.0 - c.0).powi(2) + (t.1 - c.1).powi(2)).sqrt();
        v.push((path((c.0 + (t.0 - c.0) / n * r * 0.9, c.1 + (t.1 - c.1) / n * r * 0.9), t, 950 + i as i32, 9.0), 3.0));
    }
    for (p, w) in &v { g.inkv(p, w * 2.6, 0.6, 0.6, hex(0xb070ff), None); }
    let gl = g.blur(5.0);
    l.add(&gl, 0.85);
    for (p, w) in &v { l.inkv(p, *w, 0.5, 0.4, hex(0xfff8ff), None); }
}

pub fn sparks_and_rain(l: &mut Layer) {
    let mut rn = Rng(808, 6);
    let mut v = vec![];
    for _ in 0..150 {
        let (x, y, n) = (rn.r(-60.0, W), rn.r(-80.0, H), rn.r(40.0, 130.0));
        let (a, w) = (rn.r(0.08, 0.30), rn.r(0.5, 1.2));
        v.push(Ribbon { line: vec![(x, y), (x + n * 0.20, y + n)], wide: Box::new(move |t| w * smooth(0.0, 0.5, t) * smooth(1.0, 0.8, t)), look: Box::new(move |_| al(hex(0xdfe3ff), a)) });
    }
    l.ribbons(&v, None, B::Normal);
    let mut g = Layer::new(l.s);
    let mut v = vec![];
    for _ in 0..90 {
        let a = rn.r(0.0, 6.28);
        let d = rn.r(0.2, 1.0).powf(1.5) * 560.0 + 50.0;
        let (x, y, r) = (ORB.0 + a.cos() * d, ORB.1 + a.sin() * d * 0.9, rn.r(0.9, 3.2));
        if (x - 590.0).powi(2) + (y - 560.0).powi(2) > 250.0 * 250.0 && !(y > 700.0 && x > 400.0) && (x - MOON.0).powi(2) + (y - MOON.1).powi(2) > (MOON.2 + 14.0).powi(2) { v.push((x, y, r)); }
    }
    let mk = |k: f32, c: u32| -> Vec<Ribbon> { v.iter().map(|&(x, y, r)| Ribbon { line: vec![(x - r * k * 0.4, y - r * k * 1.9), (x + r * k * 0.4, y + r * k * 1.9)], wide: Box::new(move |t| r * k * (1.0 - (t * 2.0 - 1.0).abs()).powf(0.8)), look: Box::new(move |_| hex(c)) }).collect() };
    g.ribbons(&mk(3.0, 0xa25cff), None, B::Normal);
    l.add(&g.blur(5.0), 1.2);
    l.ribbons(&mk(1.3, 0xfbefff), None, B::Normal);
}

/// Light that comes from behind and from the storm, only on the edge of the figure.
pub fn edge_light(ch: &mut Layer) {
    let a = ch.alpha();
    let right = a.not(&a.moved(-5.0, 3.0).blur(0.8));
    ch.fill(&right, B::Screen, |p| al(hex(0xa9c0ff), 0.5 * smooth(520.0, 760.0, p.0) * smooth(0.30, 0.50, fbm(p.0 * 0.01, p.1 * 0.012, 7, 2))));
    let left = a.not(&a.moved(6.0, 1.0).blur(1.0));
    let near = |p: P, r: f32| gauss(((p.0 - ORB.0).powi(2) + (p.1 - ORB.1).powi(2)).sqrt(), r);
    ch.fill(&left, B::Screen, |p| al(hex(0xc98aff), near(p, 560.0) * 0.85));
    let soft = a.not(&a.moved(30.0, 6.0).blur(16.0));
    ch.fill(&soft, B::Screen, |p| al(hex(0x9a55ff), near(p, 480.0) * 0.45));
    // the lower part falls into the shade of the storm
    ch.fill(&a, B::Mul, |p| al(hex(0x8f83d8), smooth(1080.0, 1640.0, p.1) * 0.55));
}

pub fn finish(pg: &mut Layer) {
    let mut b = pg.clone();
    use rayon::prelude::*;
    b.d.par_iter_mut().for_each(|c| {
        let y = c[0] * 0.3 + c[1] * 0.5 + c[2] * 0.2;
        let k = smooth(0.90, 1.12, y);
        for i in 0..3 { c[i] = c[i].min(1.6) * k; }
    });
    let (b1, b2) = (b.blur(7.0), b.blur(34.0));
    pg.add(&b1, 0.12);
    pg.add(&b2, 0.16);
    let (w, s) = (pg.w, pg.s);
    pg.d.par_chunks_mut(w).enumerate().for_each(|(y, r)| for (x, c) in r.iter_mut().enumerate() {
        let (px, py) = (x as f32 / s / W - 0.5, y as f32 / s / H - 0.5);
        let v = 1.0 - 0.42 * smooth(0.42, 0.80, (px * px * 1.1 + py * py).sqrt());
        let g = (fbm(px * 900.0, py * 1200.0, 3, 1) - 0.5) * 0.012;
        for i in 0..3 {
            let u = (c[i] * v + g).max(0.0);
            // a little more contrast, no film look
            c[i] = lerp(u, u * u * (3.0 - 2.0 * u.min(1.0)), 0.16);
        }
    });
}

//! Hair: every lock is one ribbon. The look works along and across the lock, so shine and
//! shade break up in strands by themselves.
use crate::paint::*;

pub struct Tones { pub deep: C, pub dark: C, pub mid: C, pub lit: C, pub shine: C, pub line: C, pub tip: C, pub tip_dark: C }
pub fn tones() -> Tones {
    Tones {
        deep: hex(0x1c1a44), dark: hex(0x2d2b66), mid: hex(0x474a98), lit: hex(0x6f78cb), shine: hex(0xd4defd),
        line: hex(0x15123a), tip: hex(0xa66cff), tip_dark: hex(0x6a3bd0),
    }
}

/// The shape of a lock: how wide it is at the root, and how long the point is.
pub fn lockw(w: f32, root: f32, sharp: f32) -> impl Fn(f32) -> f32 + Sync + Send {
    move |t| w * lerp(root, 1.0, smooth(0.0, 0.42, t)) * (1.0 - t.powf(sharp)).max(0.0).powf(0.85)
}

#[derive(Clone, Copy)]
pub struct Opt { pub seed: f32, pub shade: f32, pub ring: f32, pub tip: (f32, f32), pub line: f32, pub xf: Xf, pub bend: f32 }

pub fn lock<'a>(line: Vec<P>, w: f32, root: f32, sharp: f32, o: Opt) -> Ribbon<'a> {
    Ribbon { line, wide: Box::new(lockw(w, root, sharp)), look: Box::new(move |a| look(a, &o)) }
}

fn look(a: &At, o: &Opt) -> C {
    let k = tones();
    let along = a.t * a.len;
    let sd = o.seed * 13.7;
    // strands: fine across, slow along. Across is in page units, so all locks have equal strands.
    let x = a.s * a.w;
    let n1 = fbm(x * 0.085 + sd, along * 0.0045 + sd, 11, 2);
    let n2 = fbm(x * 0.30 + sd * 1.7, along * 0.006 + sd, 23, 2);
    let round = -a.s * 0.30 * o.bend - a.s * a.s * 0.16;
    let light = 0.56 + round + (n1 - 0.5) * 0.85 + (n2 - 0.5) * 0.35 - o.shade;
    let mut c = k.deep;
    c = mix(c, k.dark, smooth(0.16, 0.26, light));
    c = mix(c, k.mid, smooth(0.38, 0.47, light));
    c = mix(c, k.lit, smooth(0.66, 0.80, light) * 0.85);
    // the ring of shine around the head
    let q = o.xf.inv(a.p);
    if o.ring > 0.0 {
        let base = -128.0 + 0.0026 * (q.0 - 5.0) * (q.0 - 5.0);
        let v = q.1 - base + (n2 - 0.5) * 62.0 + (n1 - 0.5) * 34.0;
        let gate = smooth(0.34, 0.5, n2 + (1.0 - a.s * a.s) * 0.12);
        c = mix(c, k.lit, smooth(40.0, 20.0, v.abs()) * 0.75 * o.ring);
        c = mix(c, k.shine, smooth(15.0, 8.0, (v + 3.0).abs()) * gate * 0.92 * o.ring);
        let v2 = v - 34.0;
        c = mix(c, mix(k.lit, k.shine, 0.3), smooth(5.0, 2.0, v2.abs()) * gate * 0.6 * o.ring * smooth(0.3, 0.5, light));
    }
    // soft long shine on free hair
    let fl = fbm(along * 0.0075 + sd, sd, 31, 2);
    let st = smooth(0.58, 0.70, n2) * smooth(0.50, 0.62, fl) * (1.0 - o.shade * 2.2).max(0.0);
    c = mix(c, mix(k.lit, k.shine, 0.55), st * 0.75);
    if o.tip.1 == 1.5 { c = mix(c, hex(0x9a78d6), smooth(0.58, 1.0, a.t) * 0.42 * smooth(0.25, 0.5, light)); }
    // violet tips
    let tp = smooth(o.tip.0, o.tip.1, a.t + (n2 - 0.5) * 0.16);
    let tc = mix(k.tip_dark, k.tip, smooth(0.28, 0.62, light));
    let tc = mix(tc, hex(0xe3ccff), smooth(0.72, 0.95, light) * 0.7);
    c = mix(c, tc, tp * 0.92);
    // thin lines inside
    let ridge = smooth(0.022, 0.0, (n1 - 0.47).abs()) * 0.55;
    let ln = mix(k.line, hex(0x3c1d86), tp);
    c = mix(c, ln, ridge * o.line);
    // ink at the edge, thicker on the shade side
    let lw = (1.0 + 0.9 * noise(along * 0.02 + sd, sd, 41)) * if a.s * o.bend > 0.0 { 1.25 } else { 0.8 };
    c = mix(c, ln, smooth(lw + 0.5, lw - 0.5, a.edge) * 0.9 * o.line);
    c
}

/// A lock between a row of guide lines (u from 0 to 1).
pub fn between(g: &[Vec<P>], u: f32) -> Vec<P> {
    let f = u.clamp(0.0, 1.0) * (g.len() - 1) as f32;
    let i = (f as usize).min(g.len() - 2);
    let t = f - i as f32;
    g[i].iter().zip(&g[i + 1]).map(|(a, b)| (lerp(a.0, b.0, t), lerp(a.1, b.1, t))).collect()
}

pub fn back(l: &mut Layer, xf: Xf) {
    // head units for the roots, page units for the flow
    let r = |x: f32, y: f32| xf.p((x, y));
    let g: Vec<Vec<P>> = vec![
        vec![r(-90.0, -150.0), r(-160.0, -50.0), (372.0, 720.0), (330.0, 940.0), (372.0, 1120.0), (300.0, 1290.0)],
        vec![r(-70.0, -150.0), r(-140.0, -40.0), (420.0, 740.0), (400.0, 960.0), (430.0, 1180.0), (380.0, 1400.0)],
        vec![r(0.0, -140.0), r(0.0, 0.0), (600.0, 760.0), (640.0, 960.0), (700.0, 1180.0), (660.0, 1420.0)],
        vec![r(60.0, -150.0), r(125.0, -50.0), (765.0, 700.0), (830.0, 900.0), (960.0, 1090.0), (1010.0, 1330.0)],
        vec![r(90.0, -150.0), r(165.0, -60.0), (830.0, 640.0), (930.0, 800.0), (1090.0, 920.0), (1180.0, 1120.0)],
        vec![r(100.0, -150.0), r(178.0, -70.0), (850.0, 590.0), (960.0, 690.0), (1100.0, 730.0), (1215.0, 850.0)],
    ];
    let mut rn = Rng(71, 3);
    let mut v = vec![];
    for layer in 0..3 {
        let n = [26, 24, 20][layer];
        for i in 0..n {
            let u = ((i as f32 + rn.r(0.1, 0.9)) / n as f32).clamp(0.0, 1.0);
            let mut p = between(&g, u);
            let k = rn.r(0.74, 1.02);
            let (jx, jy) = (rn.r(-34.0, 34.0), rn.r(-30.0, 30.0));
            let m = p.len();
            for (j, q) in p.iter_mut().enumerate() {
                let f = (j as f32 / (m - 1) as f32).powi(2);
                q.0 += jx * f + 14.0 * f * ((j as f32) * 1.9 + jx).sin();
                q.1 += jy * f;
            }
            let root = p[1];
            for q in p.iter_mut().skip(2) { q.0 = lerp(root.0, q.0, k); q.1 = lerp(root.1, q.1, k); }
            let o = Opt { seed: rn.r(0.0, 90.0), shade: [0.34, 0.20, 0.10][layer] + rn.r(-0.05, 0.05), ring: 0.0, tip: (0.56, 0.98), line: 0.85, xf, bend: 1.0 };
            v.push(lock(sp(&p), rn.r(22.0, 40.0) * [1.5, 1.05, 0.8][layer], 0.8, 2.2, o));
        }
    }
    l.ribbons(&v, None, B::Normal);
    wisps(l, &g, 46, 5, xf);
}

/// Single hairs that left the big locks.
pub fn wisps(l: &mut Layer, g: &[Vec<P>], n: usize, seed: i32, _xf: Xf) {
    let mut rn = Rng(seed, 9);
    let k = tones();
    for _ in 0..n {
        let u = rn.n();
        let mut p = between(g, u);
        let (jx, jy, c) = (rn.r(-60.0, 70.0), rn.r(-50.0, 40.0), rn.r(-1.0, 1.0));
        let m = p.len() as f32 - 1.0;
        for (j, q) in p.iter_mut().enumerate() {
            let f = (j as f32 / m).powi(2);
            q.0 += jx * f + c * 20.0 * f * (j as f32 * 1.4).sin();
            q.1 += jy * f;
        }
        let (a, b, d) = (mix(k.mid, k.lit, rn.n()), k.tip, rn.r(0.9, 2.1));
        l.ribbons(&[Ribbon { line: sp(&p), wide: Box::new(move |t| d * (1.0 - t * 0.85)), look: Box::new(move |x| mix(a, b, smooth(0.5, 0.95, x.t))) }], None, B::Normal);
    }
}

pub fn front(l: &mut Layer, xf: Xf) {
    let mut rn = Rng(19, 5);
    // the cap: short wide locks from the crown, under the fringe
    let cap: Vec<Vec<P>> = vec![
        vec![(0.0, -217.0), (-84.0, -201.0), (-152.0, -128.0), (-166.0, -10.0), (-158.0, 70.0)],
        vec![(0.0, -217.0), (-62.0, -200.0), (-122.0, -128.0), (-140.0, -40.0), (-144.0, 30.0)],
        vec![(4.0, -219.0), (0.0, -180.0), (-6.0, -140.0), (-8.0, -90.0), (-8.0, -60.0)],
        vec![(8.0, -217.0), (72.0, -203.0), (126.0, -130.0), (146.0, -40.0), (152.0, 30.0)],
        vec![(8.0, -217.0), (96.0, -203.0), (172.0, -128.0), (188.0, -6.0), (180.0, 80.0)],
    ];
    let o = |seed: f32, shade: f32, tip: (f32, f32)| Opt { seed, shade, ring: 1.0, tip, line: 1.0, xf, bend: 1.0 };
    let none = (2.0, 3.0);
    let mut v = vec![];
    for i in 0..22 {
        let u = (i as f32 + 0.5) / 22.0;
        v.push(lock(sp(&xf.v(&between(&cap, u))), rn.r(30.0, 40.0), 0.25, 3.0, Opt { line: 0.55, ..o(rn.r(0.0, 99.0), 0.10, none) }));
    }
    l.ribbons(&v, None, B::Normal);

    // long locks in front of the ears, from the back to the front
    let side: Vec<(Vec<P>, f32, f32, f32, f32)> = vec![
        // right of the picture
        (vec![xf.p((6.0, -217.0)), xf.p((90.0, -198.0)), xf.p((150.0, -120.0)), xf.p((182.0, 0.0)), (806.0, 660.0), (842.0, 800.0), (826.0, 940.0), (880.0, 1060.0)], 30.0, 0.16, 11.0, 0.60),
        (vec![xf.p((6.0, -217.0)), xf.p((90.0, -198.0)), xf.p((136.0, -120.0)), xf.p((160.0, 0.0)), (768.0, 640.0), (776.0, 760.0), (748.0, 900.0), (776.0, 1020.0)], 30.0, 0.08, 21.0, 0.60),
        (vec![xf.p((6.0, -217.0)), xf.p((90.0, -198.0)), xf.p((124.0, -120.0)), xf.p((146.0, -10.0)), (742.0, 600.0), (738.0, 700.0), (712.0, 800.0)], 25.0, 0.0, 33.0, 0.55),
        // left
        (vec![xf.p((-4.0, -217.0)), xf.p((-82.0, -197.0)), xf.p((-140.0, -110.0)), xf.p((-162.0, 0.0)), (402.0, 690.0), (404.0, 830.0), (376.0, 960.0), (398.0, 1070.0)], 27.0, 0.14, 43.0, 0.60),
        (vec![xf.p((-4.0, -217.0)), xf.p((-82.0, -197.0)), xf.p((-132.0, -110.0)), xf.p((-150.0, 0.0)), (426.0, 660.0), (440.0, 770.0), (420.0, 880.0)], 22.0, 0.04, 57.0, 0.55),
    ];
    let mut v = vec![];
    for (p, w, sh, seed, tp) in side { v.push(lock(sp(&p), w, 0.12, 2.6, o(seed, sh, (tp, 0.98)))); }
    l.ribbons(&v, None, B::Normal);

    // the fringe: end point, width, how it bends
    let under: [(f32, f32, f32, f32); 8] = [(-126.0, 6.0, 21.0, -4.0), (-88.0, -20.0, 20.0, -3.0), (-58.0, -4.0, 18.0, -3.0), (-22.0, -14.0, 20.0, 3.0), (26.0, -10.0, 20.0, 4.0), (62.0, -18.0, 20.0, 5.0), (96.0, -2.0, 20.0, 6.0), (126.0, 14.0, 20.0, 8.0)];
    let over: [(f32, f32, f32, f32); 11] = [(-146.0, 76.0, 19.0, 0.0), (-130.0, 34.0, 20.0, -8.0), (140.0, 58.0, 22.0, 8.0), (156.0, 104.0, 21.0, 2.0), (-102.0, -2.0, 23.0, -10.0), (112.0, 16.0, 22.0, 10.0), (-74.0, -14.0, 19.0, -8.0), (80.0, -6.0, 23.0, 12.0), (-44.0, 14.0, 23.0, -9.0), (44.0, -12.0, 21.0, 10.0), (-4.0, 30.0, 25.0, 9.0)];
    let mk = |e: (f32, f32, f32, f32), seed: f32, sh: f32| {
        let c = 0.0;
        let d = e.0 - c;
        let p = [(c + d * 0.08, -217.0 + d.abs() * 0.04), (c + d * 0.60 + e.3 * 0.5, -194.0 + d.abs() * 0.20), (c + d * 0.93 + e.3, -112.0 + d.abs() * 0.12), (c + d + e.3 * 0.8, lerp(-104.0, e.1, 0.62)), (e.0 - e.3 * 0.5, e.1)];
        lock(sp(&xf.v(&p)), e.2 * xf.k * 1.02, 0.07, 2.1, o(seed, sh, (0.93, 1.5)))
    };
    let v: Vec<_> = under.iter().enumerate().map(|(i, e)| mk(*e, 3.0 + i as f32 * 5.3, 0.17)).collect();
    l.ribbons(&v, None, B::Normal);
    let v: Vec<_> = over.iter().enumerate().map(|(i, e)| mk(*e, 50.0 + i as f32 * 7.7, 0.0)).collect();
    l.ribbons(&v, None, B::Normal);

    // loose hairs over the fringe and the crown
    let k = tones();
    let loose: [&[P]; 9] = [
        &[(-6.0, -217.0), (-50.0, -217.0), (-100.0, -190.0)], &[(0.0, -217.0), (40.0, -236.0), (92.0, -217.0), (130.0, -170.0)],
        &[(2.0, -212.0), (18.0, -244.0), (-10.0, -262.0)], &[(30.0, -130.0), (40.0, -60.0), (26.0, 14.0)], &[(-20.0, -130.0), (-28.0, -60.0), (-22.0, 30.0)],
        &[(-90.0, -130.0), (-112.0, -60.0), (-104.0, 6.0)], &[(110.0, -130.0), (122.0, -50.0), (112.0, 24.0)], &[(150.0, -90.0), (200.0, -40.0), (214.0, 40.0)], &[(-150.0, -90.0), (-186.0, -20.0), (-190.0, 50.0)],
    ];
    for (i, p) in loose.iter().enumerate() {
        l.inkv(&sp(&xf.v(p)), if i == 2 { 5.0 } else { 2.6 }, 0.8, 0.0, if i % 2 == 0 { k.mid } else { k.lit }, None);
    }
}

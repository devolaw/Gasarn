//! The face, in head units: between the eyes is (-18, 14), the chin is at y = 162.
use crate::paint::*;

pub fn outline() -> Vec<P> {
    join(&[
        &[(-120.0, -120.0), (-138.0, -60.0), (-137.0, -14.0), (-129.0, 16.0), (-130.0, 44.0), (-119.0, 82.0), (-92.0, 120.0), (-56.0, 150.0), (-26.0, 163.0), (0.0, 157.0), (40.0, 132.0), (84.0, 94.0), (120.0, 50.0), (138.0, 0.0), (148.0, -60.0), (130.0, -130.0), (60.0, -190.0), (-60.0, -190.0), (-120.0, -120.0)],
    ])
}

struct Eye { c: P, rx: f32, ry: f32, top: Vec<P>, low: Vec<P>, lash: Vec<P>, crease: [P; 4], far: f32 }

pub fn face(l: &mut Layer, xf: Xf) -> Mask {
    let sk = [hex(0xffece3), hex(0xffdcd2), hex(0xf0b3b4), hex(0xcf88a6)];
    let line = hex(0x7a3350);
    let m = l.poly(&xf.v(&outline()));
    l.fill(&m, B::Normal, |p| {
        let q = xf.inv(p);
        // cheek, nose and chin get a little warmth, the far side turns away
        let mut c = sk[0];
        c = mix(c, sk[1], smooth(60.0, 150.0, q.0) * 0.9 + smooth(-105.0, -138.0, q.0) * 0.8);
        c = mix(c, sk[1], smooth(110.0, 170.0, q.1) * 0.7);
        let blush = gauss(q.0 + 92.0, 30.0) * gauss(q.1 - 66.0, 19.0) + gauss(q.0 - 62.0, 40.0) * gauss(q.1 - 68.0, 20.0);
        c = mix(c, hex(0xff9ca0), blush * 0.42);
        c = mix(c, hex(0xffb7ae), gauss(q.0 + 29.0, 11.0) * gauss(q.1 - 70.0, 10.0) * 0.45);
        c
    });
    // form shade on the near side of the jaw, one clean edge
    let turned = m.not(&m.moved(-13.0, -8.0).blur(5.0));
    l.fill(&turned.and(&l.poly(&xf.v(&[(20.0, 20.0), (200.0, -60.0), (200.0, 200.0), (-10.0, 200.0)])).blur(14.0)), B::Mul, |_| hex(0xf6ccd2));

    for e in eyes() { eye(l, xf, &e, &m); }

    // blush lines
    for (x, y) in [(50.0, 69.0), (60.0, 70.0), (70.0, 69.0), (-100.0, 68.0), (-92.0, 69.0)] {
        l.ink(&xf.v(&[(x + 4.0, y - 5.0), (x - 3.0, y + 6.0)]), 2.0, al(hex(0xf0788a), 0.55), None);
    }
    // nose: a dot of shade, a tiny line, a light on the tip
    let n = l.poly(&xf.v(&blob(&[(-34.0, 74.0), (-27.0, 71.0), (-20.0, 76.0), (-26.0, 80.0)]))).blur(1.6);
    l.fill(&n, B::Mul, |_| al(hex(0xf0aeb0), 0.6));
    l.ink(&xf.v(&[(-36.0, 77.0), (-32.0, 80.0), (-27.0, 79.5)]), 2.2, al(line, 0.85), None);
    l.ink(&xf.v(&[(-26.0, 24.0), (-29.0, 44.0), (-34.0, 62.0)]), 1.5, al(hex(0xe79a9c), 0.55), None);
    let hl = l.poly(&xf.v(&ellipse((-31.0, 68.0), 2.6, 3.4, 20.0))).blur(0.5);
    l.fill(&hl, B::Normal, |_| al(hex(0xffffff), 0.9));

    // mouth: a small closed smile
    let xf0 = xf;
    let xf = Xf { rot: xf.rot, k: xf.k * 0.84, at: { let (a, b) = (xf.p((-25.0, 109.0)), Xf { at: (0.0, 0.0), k: xf.k * 0.84, rot: xf.rot }.p((-25.0, 109.0))); (a.0 - b.0, a.1 - b.1) } };
    let up = l.poly(&xf.v(&join(&[&[(-51.0, 107.0), (-40.0, 104.5), (-30.0, 102.5), (-26.0, 104.0), (-21.0, 102.5), (-10.0, 104.0), (3.0, 105.5)], &[(3.0, 105.5), (-12.0, 109.0), (-27.0, 110.5), (-42.0, 110.0), (-51.0, 107.0)]])));
    l.fill(&up.blur(0.5), B::Normal, |_| al(hex(0xd9707f), 0.75));
    let lo = l.poly(&xf.v(&join(&[&[(-46.0, 109.0), (-27.0, 111.5), (-3.0, 107.5)], &[(-3.0, 107.5), (-12.0, 117.0), (-26.0, 120.5), (-38.0, 117.0), (-46.0, 109.0)]])));
    l.fill(&lo.blur(0.8), B::Normal, |_| al(hex(0xf2929a), 0.7));
    l.fill(&l.poly(&xf.v(&ellipse((-29.0, 114.5), 7.0, 1.8, -3.0))).blur(0.7), B::Normal, |_| al(hex(0xffffff), 0.75));
    l.inkv(&sp(&xf.v(&[(-53.0, 105.5), (-43.0, 109.0), (-28.0, 110.3), (-12.0, 108.6), (5.0, 103.5)])), 2.9, 0.5, 0.3, hex(0x6e2440), None);
    l.fill(&l.poly(&xf.v(&ellipse((-27.0, 129.0), 12.0, 2.6, -4.0))).blur(2.0), B::Mul, |_| al(hex(0xf0a6a8), 0.8));

    // the outline of the jaw
    let xf = xf0;
    l.inkv(&sp(&xf.v(&[(-137.0, -14.0), (-129.0, 16.0), (-130.0, 44.0), (-119.0, 82.0), (-92.0, 120.0), (-56.0, 150.0), (-26.0, 163.0), (0.0, 157.0), (40.0, 132.0), (84.0, 94.0), (120.0, 50.0), (138.0, 0.0)])), 3.0, 0.4, 0.4, line, None);
    m
}

pub fn brows(l: &mut Layer, xf: Xf, a: f32) {
    let c = al(hex(0x2c2860), a);
    l.inkv(&sp(&xf.v(&[(14.0, -40.0), (34.0, -52.0), (62.0, -57.0), (96.0, -46.0)])), 6.0, 0.75, 0.0, c, None);
    l.inkv(&sp(&xf.v(&[(-52.0, -41.0), (-68.0, -52.0), (-90.0, -56.0), (-116.0, -45.0)])), 5.4, 0.75, 0.0, c, None);
}

fn eyes() -> Vec<Eye> {
    vec![
        Eye { c: (51.0, 14.0), rx: 29.5, ry: 34.0,
            top: vec![(11.0, 27.0), (17.0, 11.0), (29.0, -2.0), (50.0, -8.0), (72.0, -7.0), (89.0, 1.0), (99.0, 11.0)],
            low: vec![(99.0, 11.0), (92.0, 28.0), (77.0, 40.0), (55.0, 45.0), (34.0, 42.5), (21.0, 36.0), (11.0, 27.0)],
            lash: vec![(7.0, 32.0), (12.0, 12.0), (26.0, -6.0), (49.0, -14.5), (75.0, -15.0), (96.0, -6.0), (116.0, -9.0), (107.0, 4.0), (101.0, 17.0), (92.0, 7.0), (72.0, -2.5), (50.0, -4.0), (30.0, 1.5), (18.0, 14.0)],
            crease: [(14.0, -9.0), (38.0, -24.0), (66.0, -27.0), (96.0, -18.0)], far: 1.0 },
        Eye { c: (-85.0, 14.0), rx: 25.0, ry: 33.5,
            top: vec![(-48.0, 26.0), (-54.0, 10.0), (-66.0, -2.0), (-84.0, -8.0), (-102.0, -7.0), (-115.0, 1.0), (-122.0, 11.0)],
            low: vec![(-122.0, 11.0), (-117.0, 27.0), (-105.0, 39.0), (-87.0, 44.0), (-69.0, 41.0), (-57.0, 35.0), (-48.0, 26.0)],
            lash: vec![(-45.0, 30.0), (-49.0, 11.0), (-63.0, -6.0), (-83.0, -14.0), (-104.0, -14.5), (-120.0, -6.0), (-135.0, -9.0), (-128.0, 3.0), (-124.0, 15.0), (-116.0, 6.0), (-101.0, -2.5), (-84.0, -4.0), (-68.0, 1.0), (-56.0, 12.0)],
            crease: [(-51.0, -10.0), (-70.0, -24.0), (-94.0, -26.0), (-119.0, -17.0)], far: -1.0 },
    ]
}

fn eye(l: &mut Layer, xf: Xf, e: &Eye, face: &Mask) {
    let mut o = sp(&e.top);
    o.extend(sp(&e.low));
    let m = l.poly(&xf.v(&o));
    // soft warm shade around the eye
    l.fill(&m.blur(7.0).and(face), B::Mul, |_| al(hex(0xf7b9bb), 0.55));
    // the white, with the shade of the lid
    l.fill(&m, B::Normal, |p| {
        let q = xf.inv(p);
        mix(hex(0xa993cc), hex(0xf4effa), smooth(-4.0, 20.0, q.1 - 0.004 * (q.0 - e.c.0).powi(2)))
    });
    let im = l.poly(&xf.v(&ellipse(e.c, e.rx, e.ry, 0.0))).and(&m);
    let seed = if e.far > 0.0 { 3 } else { 8 };
    l.fill(&im, B::Normal, |p| {
        let q = xf.inv(p);
        let (u, v) = ((q.0 - e.c.0) / e.rx, (q.1 - e.c.1) / e.ry);
        let r = (u * u + v * v).sqrt();
        let an = v.atan2(u);
        let mut c = mix(hex(0x35197e), hex(0x7b3df0), smooth(-0.55, 0.15, v));
        c = mix(c, hex(0xd684ff), smooth(0.10, 0.62, v));
        c = mix(c, hex(0xffd2fb), smooth(0.50, 0.95, v) * 0.9);
        // rays
        let ray = noise(an * 9.0 + 40.0, r * 1.5, seed);
        c = mix(c, hex(0x4a1fb0), smooth(0.55, 0.85, ray) * smooth(0.25, 0.6, r) * 0.45);
        c = mix(c, hex(0xf6c8ff), smooth(0.62, 0.9, noise(an * 11.0 + 7.0, r, seed + 1)) * smooth(0.35, 0.6, r) * smooth(-0.1, 0.5, v) * 0.7);
        // pupil with a soft ring around it
        let pr = ((u / 0.40).powi(2) + ((v + 0.02) / 0.42).powi(2)).sqrt();
        c = mix(c, hex(0x2b0f6b), smooth(1.45, 1.0, pr) * 0.7);
        c = mix(c, hex(0x12062f), smooth(1.05, 0.93, pr));
        // dark rim
        c = mix(c, hex(0x260f5c), smooth(0.84, 0.97, r) * lerp(1.0, 0.72, smooth(0.2, 1.0, v)));
        // shade of the lid
        let lid = smooth(-0.15, -0.55, v - 0.18 * u * u);
        mix(c, hex(0x1b0c4a), lid * 0.72)
    });
    // light: a half moon glow below, then the big light on the same side in both eyes
    let glow = l.poly(&xf.v(&ellipse((e.c.0 + 1.0, e.c.1 + 15.0), e.rx * 0.62, e.ry * 0.34, 0.0))).blur(2.4).and(&im);
    l.fill(&glow, B::Screen, |_| al(hex(0xff9df5), 0.55));
    for (dx, dy, rx, ry, ro, a) in [(-9.5, -11.0, 7.4, 9.6, 18.0, 1.0), (10.5, 15.5, 4.2, 5.2, 18.0, 0.95), (11.0, -6.0, 2.0, 2.6, 0.0, 0.85), (-13.0, 9.0, 1.7, 2.1, 0.0, 0.8)] {
        let k = l.poly(&xf.v(&ellipse((e.c.0 + dx * e.rx / 25.0, e.c.1 + dy), rx * e.rx / 25.0, ry, ro)));
        l.fill(&k, B::Normal, |_| al(hex(0xffffff), a));
    }
    // lower lid
    let lo: Vec<P> = e.low[0..5].to_vec();
    l.inkv(&sp(&xf.v(&lo)), 2.4, 0.9, 0.0, al(hex(0x7b2f5c), 0.9), None);
    for (x, y, dx) in [(90.0, 31.0, 8.0), (82.0, 38.0, 6.0)] {
        let (bx, d) = if e.far > 0.0 { (x, dx) } else { (-85.0 - (x - 51.0) * 0.8, -dx * 0.8) };
        l.inkv(&sp(&xf.v(&[(bx, y - 1.0), (bx + d * 0.5, y + 2.0), (bx + d, y + 7.0)])), 2.2, 1.0, 0.0, hex(0x4a1f52), None);
    }
    // upper lashes: one solid shape that turns red near the ends
    let la = l.poly(&xf.v(&blob(&e.lash)));
    l.fill(&la, B::Normal, |p| {
        let q = xf.inv(p);
        let d = (q.0 - e.c.0).abs() / (e.rx * 1.9);
        mix(hex(0x1a0f33), hex(0x6a2450), smooth(0.55, 1.1, d) * 0.6)
    });
    let w: [(P, P, P); 4] = [((100.0, -4.0), (112.0, -10.0), (121.0, -20.0)), ((90.0, -8.0), (100.0, -15.0), (107.0, -24.0)), ((76.0, -12.0), (84.0, -18.0), (89.0, -26.0)), ((102.0, 9.0), (112.0, 5.0), (122.0, -1.0))];
    for (a, b, c) in w {
        let f = |p: P| if e.far > 0.0 { p } else { (-85.0 - (p.0 - 51.0) * 0.75, p.1) };
        l.inkv(&sp(&xf.v(&[f(a), f(b), f(c)])), 5.0, 1.0, 0.0, hex(0x1a0f33), None);
    }
    l.inkv(&sp(&xf.v(&e.crease)), 2.4, 0.2, 0.2, al(hex(0x8c3b58), 0.9), None);
}

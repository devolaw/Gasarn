//! Body, clothes and hands, in page units.
use crate::paint::*;

struct Cloth { lit: C, base: C, shade: C, deep: C, line: C }
const TURN: f32 = -14.0;
fn hand() -> Xf { Xf { rot: TURN, k: 1.2, at: (172.0, 1000.0) } }
/// The hand is made around its wrist at (196, 980).
fn hp(p: &[P]) -> Vec<P> { p.iter().map(|q| hand().p((q.0 - 196.0, q.1 - 980.0))).collect() }
pub fn tips() -> Vec<P> { hp(&[(120.0, 806.0), (150.0, 766.0), (186.0, 752.0), (228.0, 768.0), (258.0, 848.0)]) }
fn white() -> Cloth { Cloth { lit: hex(0xffffff), base: hex(0xf1eefb), shade: hex(0xbdb2e4), deep: hex(0x8a7cc4), line: hex(0x3a2c66) } }
fn suit() -> Cloth { Cloth { lit: hex(0x6d57a8), base: hex(0x46336f), shade: hex(0x2e2050), deep: hex(0x1f1539), line: hex(0x150c2a) } }
fn skin() -> Cloth { Cloth { lit: hex(0xfff6f0), base: hex(0xffe6dc), shade: hex(0xf0b4b6), deep: hex(0xcf88a6), line: hex(0x7a3350) } }

fn tone(c: &Cloth, v: f32) -> C {
    let a = mix(c.deep, c.shade, smooth(0.16, 0.22, v));
    let a = mix(a, c.base, smooth(0.40, 0.46, v));
    mix(a, c.lit, smooth(0.70, 0.82, v))
}
/// A fold: hard on one side, soft on the other.
fn fold(p: &[P], w: f32, c: C, side: f32) -> Ribbon<'static> {
    Ribbon {
        line: sp(p),
        wide: Box::new(move |t| w * smooth(0.0, 0.45, t) * smooth(1.0, 0.5, t)),
        look: Box::new(move |a| { let k = ((a.s * side + 1.0) * 0.5).clamp(0.0, 1.0); al(c, k.powf(0.8)) }),
    }
}
fn outline(l: &mut Layer, p: &[P], w: f32, c: C) { l.inkv(p, w, 0.55, 0.55, c, None); }

/// A filled piece of cloth: a light from the upper left and its own form shade.
fn cloth(l: &mut Layer, pts: &[P], c: &Cloth, soft: f32, seed: i32) -> Mask {
    let m = l.poly(pts);
    let b = m.blur(soft);
    // light comes from the height of the soft edge: left and top edges are lit, right and low ones shaded
    let (w, s) = (b.w, b.s);
    let d = (soft * 0.5 * s) as usize + 1;
    l.fill(&m, B::Normal, |p| {
        let (x, y) = (((p.0 * s) as usize).clamp(d, w - d - 1), ((p.1 * s) as usize).clamp(d, b.h - d - 1));
        let gx = b.d[y * w + x + d] - b.d[y * w + x - d];
        let gy = b.d[(y + d) * w + x] - b.d[(y - d) * w + x];
        let n = fbm(p.0 * 0.010 + p.1 * 0.006, p.1 * 0.011, seed, 2) - 0.5;
        tone(c, 0.60 + gx * 0.75 + gy * 0.45 + n * 0.20)
    });
    m
}

fn sleeve<'a>(line: Vec<P>, wide: impl Fn(f32) -> f32 + Sync + Send + 'a, seed: i32, bands: Vec<(f32, f32, u32)>, turn: f32) -> Ribbon<'a> {
    Ribbon {
        line,
        wide: Box::new(wide),
        look: Box::new(move |a| {
            let c = white();
            let y = a.t * a.len;
            let x = a.s * a.w;
            // folds run across the sleeve as long tongues, and gather at the elbow and the cuff
            let lean = x * x.abs() * 0.00010 * turn - x * 0.006;
            let n = noise(y * 0.026 + lean, x * 0.004 + 3.0, seed) - 0.5;
            let n2 = noise(y * 0.062 + lean * 2.2, x * 0.006, seed + 9) - 0.5;
            let busy = 0.35 + gauss(a.t - 0.55, 0.12) + gauss(a.t - 0.90, 0.07);
            let v = 0.58 + a.s * 0.40 * turn - a.s * a.s * 0.12 + n * 0.55 + n2 * 0.55 * busy;
            let mut o = tone(&c, v);
            let bt = a.t + a.s * a.s * 0.022;
            for (f, t, h) in &bands {
                let k = smooth(f - 0.002, f + 0.002, bt) * smooth(t + 0.002, t - 0.002, bt);
                let b = mix(mix(hex(*h), hex(0x2a1a58), 0.45), hex(*h), smooth(0.38, 0.46, v));
                o = mix(o, b, k);
            }
            mix(o, c.line, smooth(2.1, 1.1, a.edge))
        }),
    }
}

pub fn back_collar(l: &mut Layer) {
    let p = join(&[&[(470.0, 800.0), (452.0, 740.0), (462.0, 682.0), (530.0, 664.0), (620.0, 660.0), (700.0, 664.0), (752.0, 690.0), (752.0, 760.0), (730.0, 820.0)], &[(730.0, 820.0), (600.0, 850.0), (470.0, 800.0)]]);
    let m = l.poly(&p);
    l.fill(&m, B::Normal, |p| mix(hex(0x54409a), hex(0x2c1f5c), smooth(690.0, 790.0, p.1)));
    outline(l, &p, 3.0, white().line);
}

pub fn torso(l: &mut Layer) {
    let (wh, su, sk) = (white(), suit(), skin());
    // neck
    let n = join(&[&[(540.0, 650.0), (545.0, 720.0), (532.0, 790.0)], &[(532.0, 790.0), (676.0, 790.0)], &[(676.0, 790.0), (660.0, 720.0), (664.0, 640.0)]]);
    let m = l.poly(&n);
    l.fill(&m, B::Normal, |p| mix(sk.shade, sk.base, smooth(738.0, 760.0, p.1 - (p.0 - 600.0) * 0.12) * smooth(650.0, 620.0, p.0)));

    // the suit, from the neck to the hips
    let p = join(&[
        &[(520.0, 770.0), (440.0, 830.0), (424.0, 960.0), (446.0, 1080.0), (474.0, 1190.0), (482.0, 1280.0), (462.0, 1380.0), (428.0, 1480.0), (408.0, 1610.0)],
        &[(408.0, 1610.0), (800.0, 1610.0)],
        &[(800.0, 1610.0), (790.0, 1490.0), (752.0, 1380.0), (728.0, 1280.0), (742.0, 1190.0), (778.0, 1080.0), (806.0, 960.0), (790.0, 830.0), (680.0, 770.0)],
    ]);
    let sm = cloth(l, &p, &su, 46.0, 5);
    // form of the chest and the waist
    let mut f = vec![];
    for (pts, w, side) in [
        (vec![(498.0, 1230.0), (560.0, 1262.0), (612.0, 1262.0)], 9.0, 1.0),
        (vec![(706.0, 1210.0), (668.0, 1256.0), (618.0, 1274.0)], 11.0, -1.0),
        (vec![(504.0, 1290.0), (552.0, 1316.0), (600.0, 1318.0)], 8.0, 1.0),
        (vec![(712.0, 1268.0), (676.0, 1306.0), (630.0, 1322.0)], 9.0, -1.0),
        (vec![(724.0, 1060.0), (700.0, 1160.0), (706.0, 1280.0), (740.0, 1390.0)], 26.0, 1.0),
    ] { f.push(fold(&pts, w, al(su.deep, 0.85), side)); }
    l.ribbons(&f, Some(&sm), B::Normal);
    let hi = [(vec![(520.0, 1120.0), (528.0, 1180.0), (524.0, 1240.0)], 5.0), (vec![(470.0, 1470.0), (456.0, 1530.0), (448.0, 1600.0)], 8.0)];
    let h: Vec<_> = hi.iter().map(|(p, w)| fold(p, *w, al(hex(0x9a82dc), 0.8), -1.0)).collect();
    l.ribbons(&h, Some(&sm), B::Normal);
    // seams with a soft violet light in them
    let seams: [&[P]; 5] = [
        &[(600.0, 800.0), (606.0, 940.0), (604.0, 1060.0), (610.0, 1200.0), (612.0, 1400.0)],
        &[(560.0, 800.0), (556.0, 880.0), (520.0, 960.0), (500.0, 1050.0)],
        &[(650.0, 800.0), (662.0, 880.0), (706.0, 960.0), (722.0, 1050.0)],
        &[(506.0, 1100.0), (532.0, 1200.0), (530.0, 1300.0), (500.0, 1400.0)],
        &[(706.0, 1100.0), (684.0, 1200.0), (690.0, 1300.0), (722.0, 1400.0)],
    ];
    for (i, s) in seams.iter().enumerate() {
        l.inkv(&sp(s), 4.6, 0.8, 0.8, su.line, Some(&sm));
        if i > 0 { l.inkv(&sp(s), 1.9, 0.6, 0.6, hex(0xb98cff), Some(&sm)); }
    }
    outline(l, &p, 3.4, su.line);

    // side panels, and a harness with a clasp
    for p in [
        join(&[&[(560.0, 800.0), (556.0, 880.0), (520.0, 960.0), (500.0, 1050.0), (506.0, 1100.0), (532.0, 1200.0), (530.0, 1300.0), (500.0, 1400.0)], &[(500.0, 1400.0), (380.0, 1400.0)], &[(380.0, 1400.0), (380.0, 800.0)]]),
        join(&[&[(650.0, 800.0), (662.0, 880.0), (706.0, 960.0), (722.0, 1050.0), (706.0, 1100.0), (684.0, 1200.0), (690.0, 1300.0), (722.0, 1400.0)], &[(722.0, 1400.0), (860.0, 1400.0)], &[(860.0, 1400.0), (860.0, 800.0)]]),
    ] { let m = l.poly(&p).and(&sm); l.fill(&m, B::Screen, |_| al(hex(0x7a5ad0), 0.42)); }
    for (q, w) in [(vec![(572.0, 806.0), (556.0, 880.0), (550.0, 980.0), (586.0, 1092.0)], 6.0), (vec![(642.0, 806.0), (662.0, 880.0), (674.0, 980.0), (638.0, 1092.0)], 6.0), (vec![(490.0, 1066.0), (550.0, 1092.0), (612.0, 1100.0), (674.0, 1092.0), (740.0, 1062.0)], 9.0)] {
        let sh = Ribbon { line: sp(&q).iter().map(|p| (p.0 + 4.0, p.1 + 8.0)).collect(), wide: Box::new(move |_| w), look: Box::new(|_| al(hex(0x150c2a), 0.55)) };
        let r = Ribbon { line: sp(&q), wide: Box::new(move |_| w), look: Box::new(move |a| {
            let c = mix(hex(0xe6e0f8), hex(0xa294d4), smooth(0.45, 0.62, a.t + 0.1 * a.s));
            let c = mix(c, hex(0x8a6cf0), smooth(0.35, 0.25, a.s.abs()) * if w > 8.0 { 1.0 } else { 0.0 });
            mix(c, hex(0x2a1a50), smooth(1.9, 1.0, a.edge))
        }) };
        l.ribbons(&[sh, r], Some(&sm), B::Normal);
    }
    let r = blob(&[(594.0, 1084.0), (612.0, 1078.0), (630.0, 1084.0), (634.0, 1100.0), (612.0, 1122.0), (590.0, 1100.0)]);
    l.fill(&l.poly(&r), B::Normal, |p| mix(hex(0xffe9a0), hex(0xb06a20), smooth(1082.0, 1120.0, p.1 + (p.0 - 612.0) * 0.4)));
    l.inkv(&{ let mut r = r.clone(); r.push(r[0]); r }, 2.6, 1.0, 1.0, hex(0x4d2710), None);
    bolt_mark(l, (612.0, 1098.0), 0.42, hex(0x4a2390));

    // neck band
    let p = join(&[&[(534.0, 734.0), (560.0, 754.0), (600.0, 762.0), (640.0, 752.0), (668.0, 728.0)], &[(668.0, 728.0), (678.0, 760.0), (682.0, 792.0)], &[(682.0, 792.0), (650.0, 812.0), (602.0, 820.0), (556.0, 812.0), (522.0, 790.0)], &[(522.0, 790.0), (528.0, 760.0), (534.0, 734.0)]]);
    let m = cloth(l, &p, &Cloth { lit: hex(0xb592ff), base: hex(0x8256dc), shade: hex(0x5a37ab), deep: hex(0x3f2483), line: su.line }, 16.0, 8);
    l.ink(&[(526.0, 776.0), (560.0, 796.0), (602.0, 804.0), (648.0, 796.0), (680.0, 777.0)], 2.2, hex(0x3f2483), Some(&m));
    outline(l, &p, 3.2, su.line);
    brooch(l, (603.0, 850.0), 1.0);

    // legs and the tails of the coat
    let p = join(&[&[(560.0, 1420.0), (552.0, 1500.0), (538.0, 1630.0)], &[(538.0, 1630.0), (690.0, 1630.0)], &[(690.0, 1630.0), (674.0, 1500.0), (664.0, 1420.0)]]);
    l.fill(&l.poly(&p).moved(8.0, 6.0).blur(3.0).and(&sm), B::Mul, |_| al(hex(0x6c5a9c), 0.8));
    let m = cloth(l, &p, &Cloth { lit: hex(0x8d74d8), base: hex(0x5c44a6), shade: hex(0x41307e), deep: hex(0x2f2160), line: su.line }, 24.0, 90);
    l.ribbons(&[fold(&[(590.0, 1450.0), (584.0, 1530.0), (572.0, 1650.0)], 9.0, al(hex(0x2f2160), 0.8), 1.0), fold(&[(640.0, 1450.0), (650.0, 1540.0), (658.0, 1650.0)], 9.0, al(hex(0x2f2160), 0.8), -1.0)], Some(&m), B::Normal);
    for e in [[(570.0, 1420.0), (562.0, 1500.0), (548.0, 1640.0)], [(654.0, 1420.0), (664.0, 1500.0), (680.0, 1640.0)]] { l.inkv(&sp(&e), 5.0, 1.0, 1.0, hex(0xe9a83a), Some(&m)); }
    bolt_mark(l, (614.0, 1540.0), 1.25, hex(0xe7c9ff));
    outline(l, &p, 3.4, su.line);
    for (i, p) in [
        join(&[&[(459.0, 1388.0), (404.0, 1480.0), (346.0, 1550.0), (310.0, 1630.0)], &[(310.0, 1630.0), (486.0, 1630.0)], &[(486.0, 1630.0), (506.0, 1540.0), (532.0, 1470.0), (544.0, 1424.0)], &[(544.0, 1424.0), (490.0, 1412.0), (459.0, 1388.0)]]),
        join(&[&[(684.0, 1420.0), (706.0, 1480.0), (742.0, 1550.0), (766.0, 1630.0)], &[(766.0, 1630.0), (912.0, 1630.0)], &[(912.0, 1630.0), (880.0, 1540.0), (818.0, 1460.0), (757.0, 1384.0)], &[(757.0, 1384.0), (730.0, 1406.0), (684.0, 1420.0)]]),
    ].into_iter().enumerate() {
        l.fill(&l.poly(&p).moved(if i == 0 { 14.0 } else { -4.0 }, 8.0).blur(3.0).and(&sm), B::Mul, |_| al(hex(0x6c5a9c), 0.85));
        let m = cloth(l, &p, &wh, 30.0, 71 + i as i32);
        let fs: Vec<(Vec<P>, f32, f32)> = if i == 0 { vec![(vec![(500.0, 1424.0), (474.0, 1510.0), (446.0, 1640.0)], 15.0, 1.0), (vec![(470.0, 1414.0), (426.0, 1500.0), (380.0, 1640.0)], 13.0, 1.0)] }
            else { vec![(vec![(722.0, 1420.0), (768.0, 1520.0), (800.0, 1650.0)], 15.0, -1.0), (vec![(758.0, 1404.0), (820.0, 1510.0), (862.0, 1650.0)], 15.0, -1.0)] };
        let v: Vec<_> = fs.iter().map(|(q, w, s)| fold(q, *w, al(wh.shade, 0.95), *s)).collect();
        l.ribbons(&v, Some(&m), B::Normal);
        let e: Vec<P> = if i == 0 { vec![(530.0, 1420.0), (518.0, 1470.0), (492.0, 1540.0), (472.0, 1640.0)] } else { vec![(698.0, 1414.0), (720.0, 1478.0), (756.0, 1550.0), (780.0, 1640.0)] };
        l.inkv(&sp(&e), 11.0, 1.0, 1.0, hex(0x9a6df0), Some(&m));
        outline(l, &p, 3.4, wh.line);
    }

    // belt
    let b = sp(&[(458.0, 1392.0), (530.0, 1424.0), (614.0, 1432.0), (700.0, 1420.0), (758.0, 1392.0)]);
    l.ribbons(&[Ribbon { line: b.clone(), wide: Box::new(|_| 19.0), look: Box::new(|a| {
        let c = mix(hex(0x17102b), hex(0x3b2c5e), smooth(0.1, 0.5, -a.s) * smooth(1.0, 0.7, -a.s));
        let c = mix(c, hex(0x8a74c0), gauss(a.s + 0.72, 0.10) * smooth(0.9, 0.2, a.t));
        mix(c, hex(0x0c0718), smooth(2.4, 1.4, a.edge))
    }) }], Some(&sm), B::Normal);
    let gold = |p: P| mix(hex(0xfff0b0), mix(hex(0xe9a83a), hex(0x9a5a1c), smooth(0.5, 1.0, p.1)), smooth(0.05, 0.45, p.1));
    for (x, y, w, h, hole) in [(613.0, 1432.0, 33.0, 26.0, true), (506.0, 1417.0, 7.0, 21.0, false), (712.0, 1416.0, 7.0, 21.0, false)] {
        let r = blob(&[(x - w, y - h * 0.8), (x - w * 0.7, y - h), (x + w * 0.7, y - h), (x + w, y - h * 0.8), (x + w, y + h * 0.8), (x + w * 0.7, y + h), (x - w * 0.7, y + h), (x - w, y + h * 0.8)]);
        let m = l.poly(&r);
        l.fill(&m, B::Normal, |p| gold(((p.0 - x + w) / (2.0 * w), (p.1 - y + h) / (2.0 * h))));
        outline(l, &r, 2.6, hex(0x4d2710));
        if hole {
            let r = ellipse((x, y), w * 0.58, h * 0.58, 0.0);
            let m = l.poly(&r);
            l.fill(&m, B::Normal, |p| mix(hex(0x2b1a52), hex(0x6a46c4), (p.1 - y + h) / (2.0 * h)));
            l.inkv(&r, 2.0, 1.0, 1.0, hex(0x4d2710), None);
            bolt_mark(l, (x, y), 0.42, hex(0xf3d5ff));
        }
    }

    // jacket, two sides that hang open
    let lp = join(&[
        &[(522.0, 776.0), (452.0, 806.0), (404.0, 850.0), (388.0, 950.0), (402.0, 1080.0), (430.0, 1200.0)],
        &[(430.0, 1200.0), (480.0, 1228.0), (538.0, 1240.0)],
        &[(538.0, 1240.0), (528.0, 1150.0), (506.0, 1040.0), (508.0, 920.0), (540.0, 826.0), (522.0, 776.0)],
    ]);
    let rp = join(&[
        &[(684.0, 776.0), (770.0, 800.0), (836.0, 846.0), (852.0, 950.0), (832.0, 1080.0), (800.0, 1200.0)],
        &[(800.0, 1200.0), (744.0, 1234.0), (682.0, 1246.0)],
        &[(682.0, 1246.0), (704.0, 1150.0), (726.0, 1040.0), (716.0, 920.0), (668.0, 830.0), (684.0, 776.0)],
    ]);
    // the jacket throws a shadow on the suit
    let jm = l.poly(&lp).or(&l.poly(&rp));
    let sh = jm.moved(15.0, 14.0).blur(1.5).and(&sm).not(&jm);
    l.fill(&sh, B::Mul, |_| al(hex(0x6c5a9c), 0.85));
    for (i, p) in [&lp, &rp].into_iter().enumerate() {
        let m = cloth(l, p, &wh, 34.0, 21 + i as i32 * 7);
        let mut v = vec![];
        let fs: Vec<(Vec<P>, f32, f32)> = if i == 0 { vec![
            (vec![(410.0, 930.0), (452.0, 980.0), (500.0, 1000.0)], 13.0, 1.0), (vec![(404.0, 1000.0), (448.0, 1066.0), (508.0, 1094.0)], 12.0, 1.0),
            (vec![(430.0, 1130.0), (474.0, 1160.0), (526.0, 1158.0)], 10.0, 1.0), (vec![(448.0, 842.0), (462.0, 900.0), (496.0, 940.0)], 9.0, 1.0),
        ] } else { vec![
            (vec![(826.0, 930.0), (784.0, 990.0), (722.0, 1016.0)], 15.0, -1.0), (vec![(826.0, 1020.0), (780.0, 1080.0), (718.0, 1100.0)], 13.0, -1.0),
            (vec![(806.0, 1130.0), (760.0, 1166.0), (702.0, 1168.0)], 10.0, -1.0), (vec![(790.0, 846.0), (770.0, 910.0), (722.0, 950.0)], 10.0, -1.0),
            (vec![(838.0, 880.0), (822.0, 1010.0), (796.0, 1190.0)], 26.0, 1.0),
        ] };
        for (q, w, side) in fs { v.push(fold(&q, w, al(wh.shade, 0.95), side)); }
        l.ribbons(&v, Some(&m), B::Normal);
        // violet band and dark hem
        let hem: Vec<P> = if i == 0 { vec![(420.0, 1196.0), (480.0, 1222.0), (548.0, 1236.0)] } else { vec![(670.0, 1242.0), (744.0, 1228.0), (812.0, 1192.0)] };
        let up: Vec<P> = hem.iter().map(|p| (p.0, p.1 - 46.0)).collect();
        let band = |q: &[P], w: f32, a: u32, b: u32| Ribbon { line: sp(q), wide: Box::new(move |_| w), look: Box::new(move |k| {
            let n = fbm(k.p.0 * 0.02, 3.0, 12, 2);
            mix(mix(hex(b), hex(a), smooth(0.42, 0.50, n + (k.p.0 - 620.0).abs() * 0.0)), hex(0x3a2c66), smooth(1.5, 0.6, k.edge))
        }) };
        l.ribbons(&[band(&up, 10.0, 0xb48cff, 0x7f5bd6), band(&hem, 15.0, 0x46336f, 0x2e2050)], Some(&m), B::Normal);
        let rib: Vec<_> = (0..26).map(|j| { let x = if i == 0 { 424.0 } else { 676.0 } + j as f32 * 5.0; let y = if i == 0 { 1196.0 + (x - 424.0) * 0.32 } else { 1242.0 - (x - 676.0) * 0.32 }; fold(&[(x, y - 15.0), (x - 1.0, y), (x, y + 16.0)], 1.3, al(hex(0x0f0820), 0.7), 1.0) }).collect();
        l.ribbons(&rib, Some(&m), B::Normal);
        // trim on the open edge
        let tr: Vec<P> = if i == 0 { vec![(532.0, 800.0), (512.0, 920.0), (511.0, 1040.0), (533.0, 1150.0), (542.0, 1244.0)] } else { vec![(676.0, 800.0), (711.0, 920.0), (721.0, 1040.0), (699.0, 1150.0), (677.0, 1250.0)] };
        l.ribbons(&[band(&tr, 8.0, 0x5a4490, 0x3a2a66)], Some(&m), B::Normal);
        outline(l, p, 3.4, wh.line);
    }
    // pocket on the near side
    l.ink(&[(744.0, 1108.0), (772.0, 1100.0), (800.0, 1086.0)], 3.0, wh.line, None);
    l.ink(&[(745.0, 1117.0), (772.0, 1109.0), (799.0, 1095.0)], 2.0, al(wh.deep, 0.8), None);
}

pub fn collar(l: &mut Layer) {
    // the wide collar that stands open
    let wh = white();
    for (i, (p, inner)) in [
        (join(&[&[(530.0, 838.0), (484.0, 812.0), (440.0, 768.0), (428.0, 716.0)], &[(428.0, 716.0), (466.0, 706.0), (500.0, 712.0)], &[(500.0, 712.0), (514.0, 760.0), (534.0, 800.0), (530.0, 838.0)]]),
         vec![(442.0, 724.0), (456.0, 764.0), (494.0, 802.0), (528.0, 824.0)]),
        (join(&[&[(674.0, 842.0), (730.0, 816.0), (782.0, 766.0), (796.0, 706.0)], &[(796.0, 706.0), (754.0, 698.0), (714.0, 708.0)], &[(714.0, 708.0), (700.0, 756.0), (676.0, 800.0), (674.0, 842.0)]]),
         vec![(782.0, 716.0), (766.0, 762.0), (722.0, 804.0), (678.0, 828.0)]),
    ].into_iter().enumerate() {
        let under = l.poly(&p).moved(8.0, 20.0).blur(3.0).and(&l.alpha());
        l.fill(&under, B::Mul, |_| al(hex(0x8d7cc6), 0.75));
        let m = cloth(l, &p, &wh, 18.0, 31 + i as i32);
        l.inkv(&sp(&inner), 9.0, 1.0, 1.0, hex(0xa47cf5), Some(&m));
        outline(l, &p, 3.4, wh.line);
    }
}

pub fn brooch(l: &mut Layer, c: P, k: f32) {
    let r = ellipse(c, 21.0 * k, 23.0 * k, 0.0);
    let m = l.poly(&r);
    l.fill(&m, B::Normal, |p| { let a = (p.1 - c.1).atan2(p.0 - c.0); mix(hex(0xa8661c), hex(0xffe8a0), 0.5 + 0.5 * (a * 2.0 + 1.9).cos()) });
    l.inkv(&r, 2.6, 1.0, 1.0, hex(0x4d2710), None);
    let g = ellipse(c, 13.5 * k, 15.5 * k, 0.0);
    let m = l.poly(&g);
    l.fill(&m, B::Normal, |p| { let v = (p.1 - c.1) / (15.5 * k); mix(mix(hex(0x0b4a78), hex(0x1fa7c9), smooth(-0.9, 0.3, v)), hex(0xa8fff2), smooth(0.25, 1.0, v)) });
    l.inkv(&g, 2.0, 1.0, 1.0, hex(0x4d2710), None);
    l.fill(&l.poly(&ellipse((c.0 - 4.5 * k, c.1 - 6.0 * k), 3.4 * k, 4.6 * k, 20.0)), B::Normal, |_| hex(0xffffff));
}
fn bolt_mark(l: &mut Layer, c: P, k: f32, col: C) {
    let p: Vec<P> = [(6.0, -30.0), (-14.0, 4.0), (-1.0, 4.0), (-8.0, 30.0), (16.0, -8.0), (3.0, -8.0), (14.0, -30.0)].iter().map(|q| (c.0 + q.0 * k, c.1 + q.1 * k)).collect();
    l.fill(&l.poly(&p), B::Normal, |_| col);
}

fn flesh(line: Vec<P>, w0: f32, w1: f32, glove: f32, storm: f32) -> Ribbon<'static> {
    Ribbon {
        line: { let d = spn(&line, 20); d.iter().enumerate().map(|(i, p)| { let n = d.len() - 1; let f = i as f32 / n as f32 * 3.0; let k = (f as usize).min(2); let u = f - k as f32; let q = (lerp(line[k].0, line[k + 1].0, u), lerp(line[k].1, line[k + 1].1, u)); (lerp(p.0, q.0, 0.6), lerp(p.1, q.1, 0.6)) }).collect() },
        wide: Box::new(move |t| lerp(w0, w1, t) * (1.0 - 0.10 * gauss(t - 0.36, 0.09) - 0.08 * gauss(t - 0.68, 0.08)) * smooth(1.06, 0.93, t).powf(0.5)),
        look: Box::new(move |a| {
            let (k, g) = (skin(), suit());
            let v = 0.60 - a.s * 0.34 - a.s * a.s * 0.10 + 0.10 * (a.t - 0.5) - 0.10 * gauss(a.t - 0.40, 0.05) - 0.10 * gauss(a.t - 0.71, 0.05);
            let mut c = tone(&k, v);
            c = mix(c, hex(0xffa9a4), gauss(a.t - 1.0, 0.22) * 0.55);
            // the lines at the finger joints
            c = mix(c, mix(hex(0xb877c8), hex(0xe9b4d6), smooth(0.35, 0.50, v)), storm * smooth(0.72, 0.48, v));
            for j in [0.38, 0.69] { c = mix(c, k.deep, gauss(a.t - j - a.s * a.s * 0.02, 0.012) * 0.6 * smooth(0.9, 0.3, a.s.abs())); }
            let gl = mix(tone(&g, v + 0.05), hex(0xb98cff), smooth(glove - 0.035, glove - 0.03, a.t));
            c = if a.t < glove { gl } else { c };
            mix(c, if a.t < glove { g.line } else { k.line }, smooth(1.9, 1.0, a.edge))
        }),
    }
}

/// The arm that holds the storm.
pub fn raised_arm(l: &mut Layer) {
    let wh = white();
    let g = suit();
    // the hand first, so that the cuff covers the wrist
    let fi: [(&[P], f32, f32, f32); 4] = [
        (&[(150.0, 912.0), (124.0, 874.0), (112.0, 840.0), (119.0, 808.0)], 11.5, 8.6, 0.30),
        (&[(166.0, 900.0), (146.0, 856.0), (136.0, 812.0), (144.0, 774.0)], 12.6, 9.4, 0.30),
        (&[(187.0, 896.0), (177.0, 846.0), (172.0, 798.0), (180.0, 756.0)], 13.2, 9.8, 0.30),
        (&[(209.0, 900.0), (212.0, 852.0), (214.0, 808.0), (226.0, 772.0)], 12.8, 9.4, 0.30),
    ];
    let v: Vec<_> = fi.iter().map(|(p, a, b, c)| flesh(hp(p), *a * 1.32, *b * 1.32, *c, 0.85)).collect();
    l.ribbons(&v, None, B::Normal);
    let palm = blob(&hp(&[(140.0, 914.0), (150.0, 896.0), (184.0, 884.0), (218.0, 890.0), (232.0, 920.0), (234.0, 956.0), (226.0, 1010.0), (182.0, 1016.0), (164.0, 980.0), (146.0, 944.0)]));
    let pm = cloth(l, &palm, &g, 18.0, 44);
    let f = [fold(&hp(&[(158.0, 916.0), (190.0, 922.0), (222.0, 912.0)]), 5.0, al(g.deep, 0.9), 1.0), fold(&hp(&[(228.0, 926.0), (204.0, 944.0), (196.0, 984.0)]), 8.0, al(g.deep, 0.9), 1.0), fold(&hp(&[(154.0, 926.0), (168.0, 954.0), (176.0, 980.0)]), 5.0, al(g.lit, 0.9), -1.0)];
    l.ribbons(&f, Some(&pm), B::Normal);
    outline(l, &palm, 3.0, g.line);
    l.ribbons(&[flesh(hp(&[(212.0, 962.0), (246.0, 926.0), (262.0, 888.0), (258.0, 848.0)]), 22.0, 12.6, 0.42, 0.85)], None, B::Normal);
    // strap with a small plate
    l.ribbons(&[Ribbon { line: sp(&hp(&[(162.0, 966.0), (196.0, 978.0), (232.0, 966.0)])), wide: Box::new(|_| 8.0), look: Box::new(|a| mix(mix(hex(0xb48cff), hex(0x7f5bd6), smooth(0.45, 0.55, a.t)), hex(0x150c2a), smooth(2.0, 1.0, a.edge))) }], None, B::Normal);

    // one sleeve from the shoulder to the wrist, bent at the elbow
    let arm = spn(&[(452.0, 862.0), (420.0, 950.0), (376.0, 1066.0), (338.0, 1158.0), (308.0, 1186.0), (272.0, 1160.0), (232.0, 1092.0), (174.0, 1010.0)], 70);
    let r = sleeve(arm, |t| 62.0 - 8.0 * gauss(t - 0.56, 0.10) + 4.0 * (t * 46.0).sin() * (gauss(t - 0.5, 0.14) + gauss(t - 0.84, 0.06)) - 6.0 * smooth(0.6, 1.0, t) + 7.0 * gauss(t - 0.89, 0.05), 41, vec![(0.25, 0.32, 0xb48cff), (0.335, 0.348, 0x5a4490), (0.78, 0.80, 0xb48cff), (0.815, 0.827, 0xb48cff), (0.925, 1.2, 0x5a4490)], 1.0);
    l.ribbons(&[r], None, B::Normal);
    let m = l.alpha();
    let fs = [
        (vec![(322.0, 1098.0), (318.0, 1142.0), (296.0, 1184.0)], 8.0, 1.0), (vec![(322.0, 1096.0), (340.0, 1140.0), (338.0, 1190.0)], 9.0, -1.0),
        (vec![(318.0, 1092.0), (286.0, 1128.0), (242.0, 1140.0)], 8.0, 1.0), (vec![(326.0, 1086.0), (364.0, 1104.0), (398.0, 1096.0)], 8.0, 1.0),
        (vec![(430.0, 868.0), (398.0, 900.0), (384.0, 950.0)], 8.0, 1.0),
    ];
    l.inkv(&sp(&[(318.0, 1070.0), (322.0, 1100.0), (319.0, 1142.0)]), 4.0, 0.3, 0.0, wh.line, Some(&m));
    let v: Vec<_> = fs.iter().map(|(p, w, s)| fold(p, *w, al(wh.deep, 0.75), *s)).collect();
    l.ribbons(&v, Some(&m), B::Normal);
}

/// The arm with the hand on the hip.
pub fn hip_arm(l: &mut Layer) {
    let g = suit();
    let wh = white();
    // hand
    let h = blob(&[(806.0, 1362.0), (772.0, 1362.0), (730.0, 1382.0), (696.0, 1412.0), (686.0, 1440.0), (708.0, 1454.0), (752.0, 1448.0), (816.0, 1424.0)]);
    let m = cloth(l, &h, &g, 14.0, 61);
    for d in [0.0, 17.0, 34.0] { l.ink(&[(742.0 + d, 1404.0 + d * 0.1), (722.0 + d, 1424.0 + d * 0.1), (712.0 + d, 1446.0)], 2.4, g.line, Some(&m)); }
    outline(l, &h, 3.0, g.line);
    l.ribbons(&[flesh(vec![(784.0, 1368.0), (748.0, 1362.0), (712.0, 1374.0), (682.0, 1396.0)], 15.0, 10.5, 0.45, 0.3)], None, B::Normal);

    let arm = spn(&[(802.0, 864.0), (852.0, 954.0), (904.0, 1066.0), (940.0, 1160.0), (932.0, 1222.0), (892.0, 1290.0), (846.0, 1340.0), (792.0, 1388.0)], 70);
    let r = sleeve(arm, |t| 62.0 - 6.0 * gauss(t - 0.56, 0.10) + 4.0 * (t * 46.0).sin() * (gauss(t - 0.55, 0.14) + gauss(t - 0.84, 0.06)) - 8.0 * smooth(0.6, 1.0, t) + 7.0 * gauss(t - 0.89, 0.05), 53, vec![(0.25, 0.32, 0xb48cff), (0.335, 0.348, 0x5a4490), (0.78, 0.80, 0xb48cff), (0.815, 0.827, 0xb48cff), (0.925, 1.2, 0x5a4490)], 1.0);
    l.ribbons(&[r], None, B::Normal);
    let m = l.alpha();
    let fs = [
        (vec![(880.0, 1196.0), (922.0, 1186.0), (972.0, 1156.0)], 9.0, 1.0), (vec![(880.0, 1200.0), (930.0, 1210.0), (978.0, 1206.0)], 9.0, 1.0),
        (vec![(878.0, 1206.0), (912.0, 1236.0), (956.0, 1254.0)], 8.0, 1.0), (vec![(868.0, 1120.0), (904.0, 1136.0), (950.0, 1118.0)], 7.0, 1.0),
    ];
    let v: Vec<_> = fs.iter().map(|(p, w, s)| fold(p, *w, al(wh.deep, 0.75), *s)).collect();
    l.ribbons(&v, Some(&m), B::Normal);
    // badge with a bolt
    let c = (884.0, 956.0);
    let r = ellipse(c, 27.0, 31.0, -24.0);
    let m = l.poly(&r);
    l.fill(&m, B::Normal, |p| mix(hex(0x6a46c4), hex(0x3a2470), smooth(c.1 - 20.0, c.1 + 24.0, p.1)));
    l.inkv(&r, 3.4, 1.0, 1.0, hex(0xe9a83a), None);
    bolt_mark(l, c, 0.62, hex(0xfff0c0));
}

/// Golden lightning rods in the hair.
pub fn pins(l: &mut Layer, xf: Xf) {
    for (a, b) in [((118.0, -138.0), (206.0, -214.0)), ((140.0, -112.0), (240.0, -148.0))] {
        let (a, b) = (xf.p(a), xf.p(b));
        let gold = |v: f32| mix(mix(hex(0x8a4a18), hex(0xe9a83a), smooth(-0.5, 0.1, v)), hex(0xfff3c0), smooth(0.35, 0.6, v) * smooth(0.95, 0.75, v));
        l.ribbons(&[Ribbon { line: vec![a, b], wide: Box::new(|t| lerp(6.5, 4.0, t)), look: Box::new(move |k| mix(gold(k.s), hex(0x4d2710), smooth(1.9, 1.0, k.edge))) }], None, B::Normal);
        let n = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let (dx, dy) = ((b.0 - a.0) / n, (b.1 - a.1) / n);
        for (i, t) in [0.02, 0.16, 0.30, 0.44].iter().enumerate() {
            let c = (lerp(a.0, b.0, *t), lerp(a.1, b.1, *t));
            let w = 14.5 - i as f32 * 2.2;
            let e = ellipse(c, 4.6, w, dy.atan2(dx).to_degrees());
            l.fill(&l.poly(&e), B::Normal, |p| gold(0.75 - ((p.0 - c.0) * -dy + (p.1 - c.1) * dx) / w * 0.9 * dx.signum()));
            l.inkv(&{ let mut e = e.clone(); e.push(e[0]); e }, 2.0, 1.0, 1.0, hex(0x4d2710), None);
        }
        let e = ellipse(b, 12.5, 12.5, 0.0);
        l.fill(&l.poly(&e), B::Normal, |p| { let d = ((p.0 - b.0 + 3.0).powi(2) + (p.1 - b.1 + 4.0).powi(2)).sqrt() / 12.5; mix(hex(0xfbeaff), mix(hex(0xc79bff), hex(0x7a45dc), smooth(0.7, 1.1, d)), smooth(0.15, 0.7, d)) });
        l.inkv(&{ let mut e = e.clone(); e.push(e[0]); e }, 2.4, 1.0, 1.0, hex(0x3c1d86), None);
    }
}

mod body;
mod face;
mod hair;
mod paint;
mod scene;
use paint::*;

/// Usage: anime2d SCALE OUT.png [x,y,w,h]   (scale 1 is 1200 x 1600 dots)
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s: f32 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(2.5);
    let out = a.get(2).cloned().unwrap_or("ione.png".into());
    let cut: Option<[f32; 4]> = a.get(3).map(|v| { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); [q[0], q[1], q[2], q[3]] });
    let xf = Xf { rot: -5.0, k: 1.2, at: (592.0, 500.0) };

    let mut pg = scene::back(s);
    scene::bolt(&mut pg, (250.0, -20.0), (scene::ORB.0, scene::ORB.1 - 40.0), 9.0, 711, 1.0, 120.0);

    // every part on its own layer, so that it can throw a shadow on the ones below
    let mut hb = Layer::new(s);
    hair::back(&mut hb, xf);
    let mut bd = Layer::new(s);
    body::back_collar(&mut bd);
    body::torso(&mut bd);
    body::collar(&mut bd);
    body::hip_arm(&mut bd);
    body::raised_arm(&mut bd);
    let mut hd = Layer::new(s);
    let fm = face::face(&mut hd, xf);
    let mut fh = Layer::new(s);
    hair::front(&mut fh, xf);
    body::pins(&mut fh, xf);

    let fa = fh.alpha();
    let sh = fa.moved(5.0, 17.0).blur(1.2).and(&fm);
    hd.fill(&sh, B::Mul, |_| hex(0xe3a3bb));
    let ba = bd.alpha();
    let on = fa.or(&hd.alpha()).moved(10.0, 16.0).blur(2.5).and(&ba);
    bd.fill(&on, B::Mul, |_| hex(0xa596d2));
    let ha = hb.alpha();
    let on = fa.or(&ba).or(&hd.alpha()).moved(12.0, 14.0).blur(13.0).and(&ha);
    hb.fill(&on, B::Mul, |_| al(hex(0x5a4c98), 0.85));

    let mut ch = hb;
    ch.over(&bd);
    ch.over(&hd);
    ch.over(&fh);
    let mut br = Layer::new(s);
    face::brows(&mut br, xf, 0.78);
    ch.over(&br);
    scene::edge_light(&mut ch);
    pg.over(&ch);
    scene::orb(&mut pg);
    scene::sparks_and_rain(&mut pg);
    scene::finish(&mut pg);
    pg.save(&out, cut);
}

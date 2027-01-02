//! Puts our own 3D figure in a pose and draws it in grey, as a base to draw over.
//! poser model.glb pose.txt out.png [size]
//! pose.txt: "cam yaw pitch dist fov lookx looky lookz roll" then "bone axis deg [axis deg ...]" (x, y or z, in order)
use glam::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let n = u32::from_le_bytes(d[12..16].try_into().unwrap()) as usize;
    let j: serde_json::Value = serde_json::from_slice(&d[20..20 + n]).unwrap();
    let bin = &d[28 + n..];
    let us = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
    let read = |i: usize| -> Vec<Vec<f32>> {
        let c = &j["accessors"][i];
        let v = &j["bufferViews"][us(&c["bufferView"])];
        let off = us(&v["byteOffset"]) + us(&c["byteOffset"]);
        let k = match c["type"].as_str().unwrap() { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" => 4, _ => 16 };
        let (sz, ct) = match us(&c["componentType"]) { 5120 | 5121 => (1, us(&c["componentType"])), 5122 | 5123 => (2, us(&c["componentType"])), t => (4, t) };
        let st = if us(&v["byteStride"]) > 0 { us(&v["byteStride"]) } else { k * sz };
        let norm = c["normalized"].as_bool().unwrap_or(false);
        (0..us(&c["count"])).map(|e| (0..k).map(|q| { let p = off + e * st + q * sz; match ct {
            5121 => bin[p] as f32 / if norm { 255.0 } else { 1.0 }, 5120 => bin[p] as i8 as f32 / if norm { 127.0 } else { 1.0 },
            5123 => u16::from_le_bytes([bin[p], bin[p + 1]]) as f32 / if norm { 65535.0 } else { 1.0 }, 5122 => i16::from_le_bytes([bin[p], bin[p + 1]]) as f32 / if norm { 32767.0 } else { 1.0 },
            5125 => u32::from_le_bytes(bin[p..p + 4].try_into().unwrap()) as f32, _ => f32::from_le_bytes(bin[p..p + 4].try_into().unwrap()) } }).collect()).collect()
    };
    let txt = std::fs::read_to_string(&a[2]).unwrap();
    let nodes = j["nodes"].as_array().unwrap();
    let mut rot = vec![Quat::IDENTITY; nodes.len()];
    let mut aim: Vec<Option<(Vec3, f32)>> = vec![None; nodes.len()];
    let mut cam = vec![0.0f32; 8];
    for l in txt.lines() {
        let w: Vec<&str> = l.split('#').next().unwrap().split_whitespace().collect();
        if w.is_empty() { continue; }
        if w[0] == "aim" { let i = nodes.iter().position(|x| x["name"].as_str() == Some(w[1])).expect(w[1]); let g: Vec<f32> = w[2..].iter().map(|v| v.parse().unwrap()).collect(); aim[i] = Some((Vec3::new(g[0], g[1], g[2]).normalize(), g.get(3).copied().unwrap_or(0.0).to_radians())); continue; }
        if w[0] == "cam" { for i in 1..w.len() { cam[i - 1] = w[i].parse().unwrap(); } continue; }
        let mut hit = false;
        for (i, x) in nodes.iter().enumerate() {
            let nm = x["name"].as_str().unwrap_or("");
let ok = match w[0].split_once('*') { Some((p, q)) => nm.starts_with(p) && nm.ends_with(q), None => nm == w[0] };
            if ok { hit = true; let mut q = Quat::IDENTITY; for c in w[1..].chunks(2) { let d: f32 = c[1].parse::<f32>().unwrap().to_radians(); q = (match c[0] { "x" => Quat::from_rotation_x(d), "y" => Quat::from_rotation_y(d), _ => Quat::from_rotation_z(d) }) * q; } rot[i] = q; }
        }
        assert!(hit, "no bone {}", w[0]);
    }
    // parents come before children in the file
    let mut parent = vec![usize::MAX; nodes.len()];
    for (i, x) in nodes.iter().enumerate() { if let Some(c) = x["children"].as_array() { for k in c { parent[us(k)] = i; } } }
    let tr: Vec<Vec3> = nodes.iter().map(|x| { let t = &x["translation"]; Vec3::new(t[0].as_f64().unwrap_or(0.0) as f32, t[1].as_f64().unwrap_or(0.0) as f32, t[2].as_f64().unwrap_or(0.0) as f32) }).collect();
    let name = |i: usize| nodes[i]["name"].as_str().unwrap_or("").to_string();
    let half = [("deltoid", "upper_arm"), ("elbow", "forearm"), ("twist", "hand"), ("groin", "thigh"), ("knee", "shin")];
    let mut order: Vec<usize> = vec![]; let mut st: Vec<usize> = (0..nodes.len()).filter(|i| parent[*i] == usize::MAX).collect();
    while let Some(i) = st.pop() { order.push(i); for k in (0..nodes.len()).filter(|k| parent[*k] == i) { st.push(k); } }
    let mut world = vec![Mat4::IDENTITY; nodes.len()]; let mut wr = vec![Quat::IDENTITY; nodes.len()];
    for pass in 0..2 { for &i in &order {
        let (pm, pq) = if parent[i] == usize::MAX { (Mat4::IDENTITY, Quat::IDENTITY) } else { (world[parent[i]], wr[parent[i]]) };
        if pass == 1 { if let Some(h) = half.iter().find(|h| name(i).starts_with(h.0)) { let m = name(i).replace(h.0, h.1); let k = (0..nodes.len()).find(|k| name(*k) == m).unwrap(); rot[i] = Quat::IDENTITY.slerp(pq.inverse() * wr[k], 0.5); } }
        let mut q = pq * rot[i];
        if let Some((d, t)) = aim[i] { let c = (0..nodes.len()).find(|k| parent[*k] == i && !half.iter().any(|h| name(*k).starts_with(h.0))).unwrap(); q = Quat::from_axis_angle(d, t) * Quat::from_rotation_arc((pq * tr[c]).normalize(), d) * pq * rot[i]; }
        wr[i] = q; world[i] = pm * Mat4::from_translation(tr[i]); world[i] = Mat4::from_rotation_translation(q, world[i].w_axis.truncate());
    } }
    let sk = &j["skins"][0];
    let ib = read(us(&sk["inverseBindMatrices"]));
    let jm: Vec<Mat4> = sk["joints"].as_array().unwrap().iter().zip(&ib).map(|(b, m)| world[us(b)] * Mat4::from_cols_slice(m)).collect();
    let (w, h) = (a.get(4).map(|s| s.parse().unwrap()).unwrap_or(900usize), 0usize);
    let h = if h == 0 { w * 4 / 3 } else { h };
    let ss = 2; let (ww, hh) = (w * ss, h * ss);
    let look = Vec3::new(cam[4], cam[5], cam[6]);
    let (y, p) = (cam[0].to_radians(), cam[1].to_radians());
    let eye = look + cam[2] * Vec3::new(y.sin() * p.cos(), p.sin(), y.cos() * p.cos());
    let view = Mat4::from_rotation_z(cam[7].to_radians()) * Mat4::look_at_rh(eye, look, Vec3::Y);
    let f = hh as f32 / 2.0 / (cam[3].to_radians() / 2.0).tan();
    let pr = |v: Vec3| { let q = view.transform_point3(v); Vec3::new(ww as f32 / 2.0 + f * q.x / -q.z, hh as f32 / 2.0 - f * q.y / -q.z, -q.z) };
    let mut z = vec![1e9f32; ww * hh];
    let mut col = vec![Vec3::new(0.30, 0.34, 0.42); ww * hh];
    let mut id = vec![255u8; ww * hh];
    let li = (Mat4::from_rotation_y(y) * Vec4::new(-0.55, 0.75, 0.55, 0.0)).truncate().normalize();
    let mats = j["materials"].as_array().unwrap();
    for m in j["meshes"].as_array().unwrap() { for q in m["primitives"].as_array().unwrap() {
        let at = &q["attributes"];
        let (ps, ns, js, ws) = (read(us(&at["POSITION"])), read(us(&at["NORMAL"])), read(us(&at["JOINTS_0"])), read(us(&at["WEIGHTS_0"])));
        let ix: Vec<usize> = read(us(&q["indices"])).iter().map(|v| v[0] as usize).collect();
        let name = mats[us(&q["material"])]["name"].as_str().unwrap().to_string();
        let base = match &name[..] { "skin" => Vec3::new(0.98, 0.80, 0.72), "hair" => Vec3::new(0.45, 0.42, 0.75), "eye" => Vec3::new(0.35, 0.15, 0.5), "lash" => Vec3::splat(0.1), _ => Vec3::splat(0.82) };
        let v: Vec<(Vec3, Vec3)> = (0..ps.len()).into_par_iter().map(|i| {
            let mut mm = Mat4::ZERO; for k in 0..4 { mm += jm[js[i][k] as usize] * ws[i][k]; }
            (mm.transform_point3(Vec3::from_slice(&ps[i])), mm.transform_vector3(Vec3::from_slice(&ns[i])).normalize_or_zero())
        }).collect();
        let sp: Vec<Vec3> = v.iter().map(|q| pr(q.0)).collect();
        for t in ix.chunks(3) {
            let (a, b, c) = (sp[t[0]], sp[t[1]], sp[t[2]]);
            if a.z < 0.05 || b.z < 0.05 || c.z < 0.05 { continue; }
            let ar = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if ar.abs() < 1e-6 { continue; }
            let (x0, x1) = (a.x.min(b.x).min(c.x).max(0.0) as usize, a.x.max(b.x).max(c.x).min(ww as f32 - 1.0).max(0.0) as usize);
            let (y0, y1) = (a.y.min(b.y).min(c.y).max(0.0) as usize, a.y.max(b.y).max(c.y).min(hh as f32 - 1.0).max(0.0) as usize);
            for py in y0..=y1 { for px in x0..=x1 {
                let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5);
                let u = ((b.x - fx) * (c.y - fy) - (b.y - fy) * (c.x - fx)) / ar;
                let s = ((c.x - fx) * (a.y - fy) - (c.y - fy) * (a.x - fx)) / ar;
                let r = 1.0 - u - s;
                if u < 0.0 || s < 0.0 || r < 0.0 { continue; }
                let d = 1.0 / (u / a.z + s / b.z + r / c.z);
                let i = py * ww + px;
                if d < z[i] { z[i] = d;
                    let mut nn = (v[t[0]].1 * u + v[t[1]].1 * s + v[t[2]].1 * r).normalize_or_zero();
                    if nn.dot(eye - v[t[0]].0) < 0.0 { nn = -nn; }
                    let l = nn.dot(li) * 0.5 + 0.5;
                    col[i] = base * (0.28 + 0.78 * l); id[i] = name.len() as u8 + name.as_bytes()[0]; }
            } }
        }
    } }
    let mut o = vec![0u8; w * h * 3];
    o.par_chunks_mut(w * 3).enumerate().for_each(|(y, r)| for x in 0..w {
        let mut c = Vec3::ZERO;
        for sy in 0..ss { for sx in 0..ss { let (px, py) = (x * ss + sx, y * ss + sy); let i = py * ww + px; let mut k = col[i];
            if px + 2 < ww && py + 2 < hh { for q in [i + 2, i + 2 * ww] { if (z[q] - z[i]).abs() > 0.02 || id[q] != id[i] { k *= 0.25; break; } } }
            c += k; } }
        c /= (ss * ss) as f32;
        for i in 0..3 { r[x * 3 + i] = (c[i].clamp(0.0, 1.0) * 255.0) as u8; }
    });
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap()), w as u32, h as u32);
    e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&o).unwrap();
}

//! The place: a broken sea wall to hide behind, things on the pier, and the drowned city far away.
use crate::model::*;
use crate::shape::*;
use glam::{Mat3, Vec3, vec3};

fn stone(p: Vec3, _: Vec3) -> Vec3 {
    let c = blend(rgb(0x59616a), rgb(0x2c3238), clouds(p * 5.0));
    let c = blend(c, rgb(0x7b7c74), 0.5 * step(0.6, 0.75, clouds(p * 17.0)));
    blend(
        c,
        rgb(0x2b3a22),
        0.8 * step(
            0.50,
            0.70,
            clouds(p * 3.1 + 8.0) + 0.15 * step(0.5, 0.0, p.y),
        ),
    )
}

fn block(p: Vec3, half: Vec3, seed: f32) -> f32 {
    let q = p + seed * 7.3;
    let chips = (clouds(q * 6.0) - 0.5) * 0.05 + (noise(q * 24.0) - 0.5) * 0.010;
    let broken = 0.05 * step(0.62, 0.80, clouds(q * 3.0));
    boxy(p, Vec3::ZERO, half, 0.035) + chips + broken
}

fn place(mesh: Mesh, by: Mat3, to: Vec3) -> Mesh {
    mesh.moved(by, to)
}

pub fn pier() -> Vec<Mesh> {
    let mut all = Vec::new();
    // The wall, in rows of cut stone. A bite is missing where she looks out.
    for row in 0..3 {
        for i in 0..9 {
            let seed = (row * 20 + i) as f32;
            let wide = 0.62 + 0.10 * random(vec3(seed, 1.0, 0.0));
            let x = (i as f32 - 4.0) * 0.70 + if row % 2 == 1 { 0.34 } else { 0.0 };
            let missing =
                row == 2 && ((-0.75..1.0).contains(&x) || random(vec3(seed, 4.0, 2.0)) > 0.62);
            if missing {
                continue;
            }
            let half = vec3(wide / 2.0, 0.185, 0.25);
            let mesh = skin(
                "stone",
                &|p| block(p, half, seed),
                -half - 0.08,
                half + 0.08,
                0.014,
                &|p, n| stone(p + seed * 3.0, n),
            )
            .lighter(0.0025);
            let turned = turn(
                0.0,
                (random(vec3(seed, 2.0, 2.0)) - 0.5) * 5.0,
                (random(vec3(seed, 3.0, 2.0)) - 0.5) * 2.5,
            );
            all.push(place(
                mesh,
                turned,
                vec3(x, 0.18 + row as f32 * 0.365, 0.95),
            ));
        }
    }
    for i in 0..16 {
        // Fallen stones.
        let r = |k: f32| random(vec3(i as f32, k, 5.5));
        let size = mix(0.06, 0.20, r(1.0) * r(2.0));
        let half = vec3(size * 1.3, size, size);
        let mesh = skin(
            "stone",
            &|p| block(p, half, i as f32 + 70.0),
            -half - 0.07,
            half + 0.07,
            0.014,
            &|p, n| stone(p + i as f32, n),
        )
        .lighter(0.0025);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        all.push(place(
            mesh,
            turn(r(3.0) * 50.0, r(4.0) * 360.0, r(5.0) * 30.0),
            vec3(
                side * mix(0.9, 3.3, r(6.0)),
                size * 0.6,
                mix(1.35, 2.4, r(7.0)),
            ),
        ));
    }
    // Sandbags on the wall.
    for (i, (x, y, a)) in [
        (-1.25, 0.615, 4.0),
        (1.40, 0.98, -6.0),
        (2.10, 0.615, 9.0),
        (-2.15, 0.98, 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        let bag = move |p: Vec3| {
            // Full in the middle and folded where it is sewn shut. It also sinks under its own weight.
            let end = step(0.10, 0.27, p.x.abs());
            let folds = (p.z * 95.0 + clouds(p * 6.0) * 5.0).sin() * 0.009 * end;
            let wrinkle =
                (clouds(vec3(p.x * 16.0, p.y * 7.0, p.z * 5.0) + i as f32 * 5.0) - 0.5) * 0.045;
            let thick = 0.088 - 0.045 * end * end;
            let d = boxy(
                p,
                Vec3::ZERO,
                vec3(0.27, thick, 0.175 - 0.02 * end),
                thick * 0.92,
            ) - wrinkle
                + folds;
            let seam = boxy(p, vec3(0.0, 0.0, 0.0), vec3(0.325, 0.014, 0.135), 0.012) + folds * 0.5;
            melt(d, seam, 0.018)
        };
        let sack = |p: Vec3, n: Vec3| {
            let wet = step(0.35, 0.62, clouds(p * 9.0 + i as f32));
            let base = blend(rgb(0x5d5240), rgb(0x2f2a20), wet);
            let thread = step(0.004, 0.0, (p.z.abs() - 0.118).abs())
                * step(0.0, 0.3, (p.x * 260.0).sin())
                * step(0.2, 0.6, n.y);
            blend(
                blend(base, rgb(0x232418), 0.6 * step(0.1, -0.7, n.y)),
                rgb(0x8d8266),
                thread,
            )
        };
        let mesh = skin(
            "cloth",
            &bag,
            vec3(-0.37, -0.16, -0.24),
            vec3(0.37, 0.16, 0.24),
            0.008,
            &sack,
        )
        .lighter(0.0015);
        all.push(place(mesh, turn(0.0, a, 0.0), vec3(x, y + 0.20, 0.93)));
    }
    // Iron posts with a chain along the edge, and one old lamp.
    for side in [1.0f32, -1.0] {
        for i in 0..5 {
            let at = vec3(side * 4.3, 0.0, 1.5 + i as f32 * 3.0);
            let post = |p: Vec3| {
                let d = melt(
                    cone(p, Vec3::ZERO, vec3(0.0, 0.52, 0.0), 0.17, 0.11),
                    ellipsoid(p, vec3(0.0, 0.60, 0.0), vec3(0.20, 0.09, 0.20)),
                    0.05,
                );
                d.min(ring(p, vec3(0.0, 0.38, 0.0), Vec3::Y, 0.14, 0.025))
                    + (clouds(p * 9.0) - 0.5) * 0.02
            };
            let iron = |p: Vec3, _: Vec3| {
                blend(
                    blend(rgb(0x1f2a30), rgb(0x10161a), clouds(p * 8.0)),
                    rgb(0x6d3419),
                    0.85 * step(0.5, 0.66, clouds(p * 7.0 + i as f32)),
                )
            };
            all.push(place(
                skin(
                    "rust",
                    &post,
                    vec3(-0.25, -0.05, -0.25),
                    vec3(0.25, 0.75, 0.25),
                    0.014,
                    &iron,
                )
                .lighter(0.002),
                Mat3::IDENTITY,
                at,
            ));
            if i < 4 {
                for k in 0..22 {
                    let t = (k as f32 + 0.5) / 22.0;
                    let at = at + vec3(0.0, 0.40 - (t * (1.0 - t)) * 1.35, t * 3.0);
                    let link =
                        |p: Vec3| ring(p * vec3(1.0, 1.0, 0.62), Vec3::ZERO, Vec3::X, 0.045, 0.013);
                    let roll = if k % 2 == 0 { 0.0 } else { 90.0 };
                    let pitch = (t - 0.5) * -42.0;
                    all.push(place(
                        skin(
                            "rust",
                            &link,
                            Vec3::splat(-0.11),
                            Vec3::splat(0.11),
                            0.010,
                            &iron,
                        )
                        .lighter(0.001),
                        turn(pitch, 0.0, roll),
                        at,
                    ));
                }
            }
        }
    }
    let solid = |p: Vec3| p.y;
    for mesh in &mut all {
        mesh.bake(&solid, 0.25);
    }
    all
}

pub fn city() -> Vec<Mesh> {
    let mut all = Vec::new();
    // Houses stand in the sea up to their windows. The rows get smaller and further away.
    for i in 0..44 {
        let r = |k: f32| random(vec3(i as f32, k, 9.1));
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let far = (i / 2) as f32;
        let half = vec3(
            mix(2.0, 4.2, r(1.0)),
            mix(4.0, 9.5, r(2.0)),
            mix(2.0, 4.0, r(3.0)),
        );
        let at = vec3(
            side * mix(9.0, 20.0, r(4.0)) + side * far * 0.9,
            mix(-3.5, -1.0, r(5.0)),
            14.0 + far * 4.6,
        );
        let roof = mix(1.6, 4.5, r(6.0));
        let house = |p: Vec3| {
            let walls = boxy(p - vec3(0.0, half.y, 0.0), Vec3::ZERO, half, 0.05);
            let high = (p.y - half.y * 2.0) / roof;
            let gable = (p.x.abs() - (half.x + 0.3) * (1.0 - high))
                .max(p.z.abs() - half.z - 0.25)
                .max(half.y * 2.0 - 0.1 - p.y)
                * 0.7;
            let chimney = boxy(
                p,
                vec3(half.x * 0.5, half.y * 2.0 + roof * 0.7, half.z * 0.4),
                vec3(0.35, roof * 0.6, 0.35),
                0.03,
            );
            let hole = ellipsoid(
                p,
                vec3(half.x * 0.6, half.y * 2.0 + roof * 0.3, half.z * -0.7),
                vec3(1.6, 1.8, 1.8) * r(7.0).max(0.1),
            ) + (clouds(p * 2.0) - 0.5) * 0.8;
            let pane = vec3(
                (p.x / 1.15 + 100.5).fract() - 0.5,
                (p.y / 2.0 + 100.0).fract() - 0.5,
                0.0,
            ) * vec3(1.15, 2.0, 1.0);
            let window = boxy(
                vec3(pane.x, pane.y, p.z.abs() - half.z),
                Vec3::ZERO,
                vec3(0.26, 0.52, 0.16),
                0.02,
            )
            .max(p.x.abs() - half.x + 0.3);
            let body = carve(walls.min(gable).min(chimney), hole, 0.05);
            let ledge = boxy(
                vec3(pane.x, pane.y + 0.60, p.z.abs() - half.z),
                Vec3::ZERO,
                vec3(0.34, 0.045, 0.10),
                0.02,
            )
            .max(p.x.abs() - half.x + 0.2)
            .max(p.y - half.y * 2.0);
            body.min(ledge).max(-window)
        };
        let paint = |p: Vec3, _: Vec3| {
            blend(rgb(0x39424c), rgb(0x1d242c), clouds(p * 0.7))
                * if p.y > half.y * 2.0 { 0.55 } else { 1.0 }
        };
        let (low, high) = (
            vec3(-half.x - 0.5, 1.0, -half.z - 0.5),
            vec3(half.x + 0.5, half.y * 2.0 + roof * 1.5, half.z + 0.5),
        );
        let mut mesh = skin("stone", &house, low, high, 0.13, &paint).lighter(0.03);
        mesh.bake(&house, 0.8);
        let turned = turn(
            (r(8.0) - 0.5) * 7.0,
            (r(9.0) - 0.5) * 30.0,
            (r(10.0) - 0.5) * 9.0,
        );
        all.push(mesh.moved(turned, at));
        // A few lights still burn.
        for k in 0..5 {
            if random(vec3(i as f32, k as f32, 3.0)) > 0.45 {
                continue;
            }
            let column = (random(vec3(i as f32, k as f32, 4.0)) * 5.0).floor() - 2.0;
            let level = (random(vec3(i as f32, k as f32, 6.0)) * (half.y - 2.0)).floor() + 2.0;
            let c = vec3(column * 1.15 + 0.0, (level + 0.5) * 2.0, -half.z + 0.10);
            if c.x.abs() > half.x - 0.6 || c.y > half.y * 2.0 - 0.5 {
                continue;
            }
            let lamp = skin(
                "glow",
                &move |p: Vec3| boxy(p, c, vec3(0.25, 0.5, 0.05), 0.01),
                c - 0.7,
                c + 0.7,
                0.09,
                &|_, _| rgb(0xc87a2a) * 0.5,
            );
            all.push(lamp.moved(turned, at));
        }
    }
    // The lighthouse.
    let tower = |p: Vec3| {
        let wall = cone(p, vec3(0.0, 0.0, 0.0), vec3(0.0, 23.0, 0.0), 3.3, 2.1).max(p.y - 23.2);
        let walk = rod(p, vec3(0.0, 23.0, 0.0), vec3(0.0, 23.7, 0.0), 3.2, 0.1);
        let rail = ring(p, vec3(0.0, 24.7, 0.0), Vec3::Y, 3.0, 0.07);
        let q = {
            let a = p.z.atan2(p.x);
            let w = std::f32::consts::TAU / 16.0;
            let b = (a + w / 2.0).rem_euclid(w) - w / 2.0;
            let r = vec3(p.x, 0.0, p.z).length();
            vec3(r * b.cos(), p.y, r * b.sin())
        };
        let posts = cone(q, vec3(3.0, 23.5, 0.0), vec3(3.0, 24.7, 0.0), 0.06, 0.06);
        let cage = cone(q, vec3(1.75, 23.6, 0.0), vec3(1.75, 26.6, 0.0), 0.08, 0.08);
        let roof = cone(p, vec3(0.0, 26.6, 0.0), vec3(0.0, 28.6, 0.0), 2.0, 0.25).max(26.5 - p.y);
        wall.min(walk).min(rail).min(posts).min(cage).min(roof)
    };
    let bands = |p: Vec3, _: Vec3| {
        if p.y > 23.0 {
            rgb(0x20262c)
        } else if (p.y / 4.6).rem_euclid(2.0) < 1.0 {
            blend(rgb(0xb3ada0), rgb(0x6e6a60), clouds(p * 0.8))
        } else {
            blend(rgb(0x8a3a22), rgb(0x4a2218), clouds(p * 0.8))
        }
    };
    let at = vec3(-9.0, -2.0, 62.0);
    let mut mesh = skin(
        "stone",
        &tower,
        vec3(-3.6, 1.0, -3.6),
        vec3(3.6, 29.0, 3.6),
        0.11,
        &bands,
    )
    .lighter(0.02);
    mesh.bake(&tower, 0.8);
    all.push(mesh.moved(Mat3::IDENTITY, at));
    let lamp = skin(
        "glow",
        &|p: Vec3| ellipsoid(p, vec3(0.0, 25.0, 0.0), vec3(0.9, 1.1, 0.9)),
        vec3(-1.2, 23.6, -1.2),
        vec3(1.2, 26.4, 1.2),
        0.15,
        &|_, _| rgb(0xffdca0),
    );
    all.push(lamp.moved(Mat3::IDENTITY, at));
    all
}

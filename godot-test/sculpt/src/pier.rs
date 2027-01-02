//! The place: a broken sea wall to hide behind, things on the pier, and the drowned city far away.
use crate::model::*;
use crate::shape::*;
use glam::{Mat3, Vec2, Vec3, vec3};

/// Cut stone. Its patches and moss are drawn by the shader, where their edges stay clean.
fn stone(_: Vec3, _: Vec3) -> Vec3 {
    rgb(0x8a8f9a)
}

fn block(p: Vec3, half: Vec3, seed: f32) -> f32 {
    // Broken corners are flat cuts, so that they catch the light as one piece.
    let mut d = boxy(p, Vec3::ZERO, half, 0.022);
    for i in 0..5 {
        let r = |k: f32| random(vec3(seed, i as f32, k)) * 2.0 - 1.0;
        let way = vec3(r(1.0).signum(), r(2.0).signum(), r(3.0).signum())
            * vec3(1.0, 0.7 + 0.5 * r(4.0), 0.8 + 0.4 * r(5.0));
        let way = way.normalize();
        let far = (way.abs() * half).element_sum() - 0.035 - 0.055 * r(6.0).abs();
        d = both(d, p.dot(way) - far, 0.006);
    }
    d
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
                (clouds(vec3(p.x * 16.0, p.y * 7.0, p.z * 5.0) + i as f32 * 5.0) - 0.5) * 0.030;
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
            let wet = step(0.49, 0.51, clouds(p * 9.0 + i as f32));
            let base = blend(rgb(0xb59e70), rgb(0x8a7450), wet);
            let thread = step(0.004, 0.0, (p.z.abs() - 0.118).abs())
                * step(0.0, 0.3, (p.x * 260.0).sin())
                * step(0.2, 0.6, n.y);
            blend(
                blend(base, rgb(0x6b5a44), 0.6 * step(0.1, -0.7, n.y)),
                rgb(0xe3d3a6),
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
            };
            let iron = |p: Vec3, _: Vec3| {
                blend(
                    rgb(0x3a4a63),
                    rgb(0xa85a34),
                    step(0.57, 0.59, clouds(p * 7.0 + i as f32)),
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

/// Walls, windows and roofs are flat, so they are built from boxes with clean edges.
struct Kit {
    wall: Mesh,
    glow: Mesh,
}

fn empty(material: &str) -> Mesh {
    Mesh {
        material: material.into(),
        ..Default::default()
    }
}

/// Adds a flat shape with corners `c`. Its ink line grows away from `heart`.
fn plate(mesh: &mut Mesh, c: &[Vec3], heart: Vec3, paint: &dyn Fn(Vec3) -> Vec3) {
    let mut n = (c[1] - c[0]).cross(c[2] - c[0]).normalize_or(Vec3::Y);
    let turned = n.dot(c[0] - heart) < 0.0;
    if turned {
        n = -n;
    }
    let first = mesh.points.len() as u32;
    for p in c {
        mesh.points.push(*p);
        mesh.normals.push(n);
        let out = *p - heart;
        mesh.lines.push(
            vec3(
                out.x.signum() * f32::from(out.x.abs() > 1e-4),
                out.y.signum() * f32::from(out.y.abs() > 1e-4),
                out.z.signum() * f32::from(out.z.abs() > 1e-4),
            )
            .normalize_or(n),
        );
        mesh.colors.push(paint(*p));
        mesh.shade.push(1.0);
        mesh.uvs.push(Vec2::ZERO);
    }
    for i in 1..c.len() as u32 - 1 {
        mesh.faces.push(if turned {
            [first, first + i + 1, first + i]
        } else {
            [first, first + i, first + i + 1]
        });
    }
}

fn cube(mesh: &mut Mesh, c: Vec3, half: Vec3, paint: &dyn Fn(Vec3) -> Vec3) {
    for axis in 0..3 {
        for s in [-1.0f32, 1.0] {
            let corner = |a: f32, b: f32| {
                let mut p = Vec3::ZERO;
                p[axis] = s;
                p[(axis + 1) % 3] = a;
                p[(axis + 2) % 3] = b;
                c + p * half
            };
            let four = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            plate(mesh, &four, c, paint);
        }
    }
}

const WALLS: [u32; 7] = [
    0xb98f72, 0x8c9ba6, 0xa86f5c, 0xc2b08f, 0x7d8a95, 0x9c7f86, 0xb5a59a,
];
const ROOFS: [u32; 4] = [0x54607e, 0x7a4a4c, 0x46566c, 0x6a5560];

/// An old merchant house by the water, `half` wide and deep and `tall` high, which looks to -z.
fn house(kit: &mut Kit, seed: f32, wide: f32, tall: f32, deep: f32, roof: f32, lit: f32) {
    let r = |k: f32| random(vec3(seed, k, 9.1));
    let base = rgb(WALLS[(r(20.0) * 7.0) as usize % 7]);
    let trim = blend(rgb(0xe9dfcb), base, 0.25);
    let tiles = rgb(ROOFS[(r(21.0) * 4.0) as usize % 4]);
    // Under the old water line everything is dark and green, and higher up it is lighter.
    let age = move |c: Vec3| {
        move |p: Vec3| {
            let c = c * mix(0.62, 1.08, step(2.0, tall, p.y));
            blend(c, rgb(0x2c463f), 0.75 * step(4.2, 2.6, p.y))
        }
    };
    // A wall in several bands, so that the colour can change along it.
    let bands = 5;
    for i in 0..bands {
        let h = tall / bands as f32 / 2.0;
        cube(
            &mut kit.wall,
            vec3(0.0, h * (2 * i + 1) as f32, 0.0),
            vec3(wide, h, deep),
            &age(base),
        );
    }
    let floor = 2.5;
    let floors = (tall / floor).floor() as i32;
    for k in 1..=floors {
        let y = k as f32 * floor;
        if k % 2 == 1 || k == floors {
            cube(
                &mut kit.wall,
                vec3(0.0, y.min(tall), 0.0),
                vec3(wide + 0.10, 0.09, deep + 0.10),
                &age(trim),
            );
        }
    }
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            cube(
                &mut kit.wall,
                vec3(sx * (wide - 0.10), tall / 2.0, sz * (deep - 0.10)),
                vec3(0.17, tall / 2.0, 0.17),
                &age(trim),
            );
        }
    }
    // Windows on three sides. Each has a frame, glass with a light stripe, a cross, a sill and shutters.
    let shutter = rgb([0x3f6f73, 0x8b3f36, 0x3b4f74, 0x6d7a4a][(r(22.0) * 4.0) as usize % 4]);
    for side in 0..3 {
        let (out, across, half, far) = [
            (-Vec3::Z, Vec3::X, wide, deep),
            (Vec3::X, Vec3::Z, deep, wide),
            (-Vec3::X, Vec3::Z, deep, wide),
        ][side];
        let n = ((half * 2.0 - 0.8) / 1.55).floor().max(1.0);
        for k in 1..floors {
            for i in 0..n as i32 {
                let id = vec3(seed * 3.0 + side as f32, k as f32, i as f32);
                let q = |j: f32| random(id + j * 17.3);
                let c = out * far
                    + across * ((i as f32 - (n - 1.0) / 2.0) * 1.55)
                    + Vec3::Y * (k as f32 * floor + 1.25);
                let size = |a: f32, h: f32, o: f32| across.abs() * a + Vec3::Y * h + out.abs() * o;
                let burning = q(1.0) < lit;
                cube(&mut kit.wall, c, size(0.44, 0.72, 0.07), &age(trim));
                let glass = blend(rgb(0x24334a), rgb(0x3a5470), q(2.0));
                let mesh = if burning {
                    &mut kit.glow
                } else {
                    &mut kit.wall
                };
                let warm = blend(rgb(0xffb04a), rgb(0xffd98a), q(3.0)) * 0.55;
                let pane = move |p: Vec3| {
                    if burning {
                        warm * mix(0.75, 1.1, (p.y - c.y) + 0.5)
                    } else {
                        glass * mix(1.3, 0.8, (p.y - c.y) + 0.5)
                    }
                };
                cube(mesh, c, size(0.34, 0.62, 0.085), &pane);
                cube(&mut kit.wall, c, size(0.025, 0.62, 0.11), &age(trim));
                cube(
                    &mut kit.wall,
                    c + Vec3::Y * 0.18,
                    size(0.34, 0.025, 0.11),
                    &age(trim),
                );
                cube(
                    &mut kit.wall,
                    c - Vec3::Y * 0.78,
                    size(0.56, 0.06, 0.20),
                    &age(trim),
                );
                if q(4.0) < 0.62 && r(23.0) < 0.7 {
                    for s in [-1.0f32, 1.0] {
                        if q(5.0 + s) < 0.15 {
                            continue; // This one fell into the sea.
                        }
                        cube(
                            &mut kit.wall,
                            c + across * s * 0.60 + out * 0.03,
                            size(0.15, 0.68, 0.07),
                            &age(shutter),
                        );
                    }
                }
            }
        }
    }
    // The gable in front goes up in steps, and behind it lies the roof in rows of tiles.
    let steps = 6;
    for side in [-1.0f32, 1.0] {
        for i in 0..steps {
            let h = roof / steps as f32;
            let w = wide * (1.0 - i as f32 / steps as f32) + 0.12;
            let c = vec3(0.0, tall + h * (i as f32 + 0.5), side * (deep - 0.12));
            cube(&mut kit.wall, c, vec3(w, h / 2.0, 0.16), &age(base));
            cube(
                &mut kit.wall,
                c + Vec3::Y * h / 2.0,
                vec3(w + 0.06, 0.06, 0.22),
                &age(trim),
            );
        }
        // A round-looking window high in the gable.
        let c = vec3(0.0, tall + roof * 0.32, side * deep);
        cube(&mut kit.wall, c, vec3(0.34, 0.44, 0.08), &age(trim));
        let burning = r(24.0) < lit * 1.5;
        let mesh = if burning {
            &mut kit.glow
        } else {
            &mut kit.wall
        };
        cube(mesh, c, vec3(0.24, 0.34, 0.10), &|_| {
            if burning {
                rgb(0xffc060) * 0.55
            } else {
                rgb(0x2a3c55)
            }
        });
    }
    let rows = 7;
    for side in [-1.0f32, 1.0] {
        for i in 0..rows {
            let (a, b) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
            let at = |t: f32, up: f32| {
                vec3(
                    side * (wide + 0.35) * (1.0 - t),
                    tall + (roof - 0.25) * t + up - 0.12,
                    0.0,
                )
            };
            let c = tiles * mix(0.85, 1.12, random(vec3(seed, i as f32, 31.0)));
            let (p, q) = (at(a, 0.16), at(b, 0.02));
            let z = Vec3::Z * (deep - 0.2);
            let low = Vec3::Y * 0.16;
            let heart = vec3(0.0, tall - 3.0, 0.0);
            plate(&mut kit.wall, &[p - z, p + z, q + z, q - z], heart, &|_| c);
            plate(
                &mut kit.wall,
                &[p - z, p + z, p + z - low, p - z - low],
                vec3(0.0, p.y, 0.0),
                &|_| c * 0.55,
            );
        }
    }
    // Chimneys with pots.
    for k in 0..2 {
        if r(25.0 + k as f32) < 0.3 {
            continue;
        }
        let x = wide * (0.25 + 0.3 * r(27.0 + k as f32)) * if k == 0 { 1.0 } else { -1.0 };
        let z = deep * (r(29.0 + k as f32) - 0.5);
        let top = tall + roof * 1.05;
        let c = vec3(x, top - roof * 0.35, z);
        cube(&mut kit.wall, c, vec3(0.34, roof * 0.42, 0.30), &|_| {
            rgb(0x8a5a4c)
        });
        let c = vec3(x, top + roof * 0.07, z);
        cube(&mut kit.wall, c, vec3(0.42, 0.08, 0.38), &|_| trim);
        for s in [-0.17, 0.17] {
            cube(
                &mut kit.wall,
                c + vec3(s, 0.28, 0.0),
                vec3(0.10, 0.22, 0.10),
                &|_| rgb(0xa8674c),
            );
        }
    }
    // A sign on an iron arm, a rain pipe, and a balcony.
    if r(33.0) < 0.5 && tall > 8.0 {
        let side = if r(34.0) < 0.5 { 1.0 } else { -1.0 };
        let c = vec3(side * (wide + 0.75), floor * 2.0 + 0.3, -deep * 0.6);
        let iron = rgb(0x28303c);
        cube(
            &mut kit.wall,
            c + Vec3::Y * 0.55,
            vec3(0.75, 0.04, 0.04),
            &|_| iron,
        );
        cube(&mut kit.wall, c, vec3(0.45, 0.42, 0.05), &|_| shutter);
        cube(&mut kit.wall, c, vec3(0.33, 0.07, 0.07), &|_| trim);
    }
    let x = wide + 0.10;
    cube(
        &mut kit.wall,
        vec3(x, tall / 2.0, -deep + 0.55),
        vec3(0.08, tall / 2.0, 0.08),
        &age(rgb(0x4b5a66)),
    );
    if r(35.0) < 0.6 && floors > 3 {
        let y = floor * (2.0 + (r(36.0) * (floors - 3) as f32).floor());
        let c = vec3(0.0, y + 0.1, -deep - 0.45);
        cube(&mut kit.wall, c, vec3(wide * 0.62, 0.08, 0.5), &age(trim));
        let iron = rgb(0x28303c);
        cube(
            &mut kit.wall,
            c + vec3(0.0, 0.85, -0.42),
            vec3(wide * 0.62, 0.035, 0.035),
            &|_| iron,
        );
        for i in 0..9 {
            let x = wide * 0.62 * (i as f32 / 4.0 - 1.0);
            cube(
                &mut kit.wall,
                c + vec3(x, 0.45, -0.42),
                vec3(0.022, 0.42, 0.022),
                &|_| iron,
            );
        }
    }
}

pub fn city() -> Vec<Mesh> {
    let mut all = Vec::new();
    // Houses stand in the sea up to their windows. The rows get smaller and further away.
    for i in 0..44 {
        let r = |k: f32| random(vec3(i as f32, k, 9.1));
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let far = (i / 2) as f32;
        let (wide, tall, deep) = (
            mix(2.2, 3.8, r(1.0)),
            mix(8.0, 17.0, r(2.0)),
            mix(2.2, 3.8, r(3.0)),
        );
        let at = vec3(
            side * mix(9.5, 19.0, r(4.0)) + side * far * 0.9,
            mix(-3.6, -2.0, r(5.0)),
            14.0 + far * 4.6,
        );
        let mut kit = Kit {
            wall: empty("wall"),
            glow: empty("glow"),
        };
        house(
            &mut kit,
            i as f32,
            wide,
            tall,
            deep,
            mix(2.4, 4.6, r(6.0)),
            0.26,
        );
        let turned = turn(
            (r(8.0) - 0.5) * 5.0,
            (r(9.0) - 0.5) * 30.0,
            (r(10.0) - 0.5) * 6.5,
        );
        for mesh in [kit.wall, kit.glow] {
            if !mesh.points.is_empty() {
                all.push(mesh.moved(turned, at));
            }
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
            rgb(0x33415c)
        } else if (p.y / 4.6).rem_euclid(2.0) < 1.0 {
            rgb(0xefe6d6)
        } else {
            rgb(0xd0523c)
        }
    };
    let at = vec3(-9.0, -2.0, 62.0);
    let mut mesh = skin(
        "wall",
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

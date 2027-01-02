//! Turns shapes into triangles, paints them, bakes soft shadows, ties them to bones and saves a .glb file.
use crate::shape::{mix, step};
use glam::{Mat3, Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

pub type Shape<'a> = dyn Fn(Vec3) -> f32 + Sync + 'a;
pub type Paint<'a> = dyn Fn(Vec3, Vec3) -> Vec3 + Sync + 'a;

/// With `FAR=1` a person is made with far fewer triangles, for the two who stand beside the player.
pub fn far() -> bool {
    std::env::var_os("FAR").is_some()
}

#[derive(Clone, Default)]
pub struct Mesh {
    pub material: String,
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub colors: Vec<Vec3>,
    pub shade: Vec<f32>, // 1 is open to the light, 0 is deep in a corner.
    pub uvs: Vec<Vec2>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub faces: Vec<[u32; 3]>,
    /// Where ink lines grow to. Light uses `normals`, which may be calmer than the real surface.
    pub lines: Vec<Vec3>,
    /// How far each point moves for each expression in `FACES`, and empty for things without a face.
    pub moves: [Vec<Vec3>; 4],
}

/// The expressions of a face. Play mixes them.
pub const FACES: [&str; 4] = ["open", "smile", "strain", "lift"];

#[derive(Clone)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub at: Vec3,
    pub end: Vec3,
}

pub fn slope(shape: &Shape, p: Vec3, e: f32) -> Vec3 {
    let (a, b, c, d) = (
        vec3(1.0, -1.0, -1.0),
        vec3(-1.0, -1.0, 1.0),
        vec3(-1.0, 1.0, -1.0),
        Vec3::ONE,
    );
    let sum =
        a * shape(p + a * e) + b * shape(p + b * e) + c * shape(p + c * e) + d * shape(p + d * e);
    sum.normalize_or(Vec3::Y)
}

const BLOCK: usize = 8;

/// Wraps a shape in triangles. `cell` is the size of the smallest detail, in metres.
pub fn skin(
    material: &str,
    shape: &Shape,
    low: Vec3,
    high: Vec3,
    cell: f32,
    paint: &Paint,
) -> Mesh {
    let size = ((high - low) / cell).ceil();
    let n = [0, 1, 2].map(|i| (size[i] as usize / BLOCK + 1) * BLOCK + 1);
    let blocks = n.map(|n| (n - 1) / BLOCK);
    let at = |x: usize, y: usize, z: usize| low + vec3(x as f32, y as f32, z as f32) * cell;
    // Most blocks are far from the surface, so only the near ones are measured in detail.
    let layers: Vec<Vec<f32>> = (0..n[2])
        .into_par_iter()
        .map(|z| {
            let bz = (z / BLOCK).min(blocks[2] - 1);
            let mut layer = vec![0.0; n[0] * n[1]];
            for by in 0..blocks[1] {
                for bx in 0..blocks[0] {
                    let half = BLOCK / 2;
                    let middle = shape(at(bx * BLOCK + half, by * BLOCK + half, bz * BLOCK + half));
                    let far = middle.abs() > cell * BLOCK as f32 * 1.6;
                    let end = |b: usize, max: usize| if b + 1 == max { BLOCK + 1 } else { BLOCK };
                    for y in 0..end(by, blocks[1]) {
                        for x in 0..end(bx, blocks[0]) {
                            let (x, y) = (bx * BLOCK + x, by * BLOCK + y);
                            layer[y * n[0] + x] = if far { middle } else { shape(at(x, y, z)) };
                        }
                    }
                }
            }
            layer
        })
        .collect();
    let value = |x: usize, y: usize, z: usize| layers[z][y * n[0] + x];
    let mut ids = vec![u32::MAX; n[0] * n[1] * n[2]];
    let id = |x: usize, y: usize, z: usize| (z * n[1] + y) * n[0] + x;
    let mut points = Vec::new();
    for z in 0..n[2] - 1 {
        for y in 0..n[1] - 1 {
            for x in 0..n[0] - 1 {
                let corner = |i: usize| (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2 & 1));
                let values: [f32; 8] = std::array::from_fn(|i| {
                    let (x, y, z) = corner(i);
                    value(x, y, z)
                });
                let inside = values.iter().filter(|v| **v < 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut sum, mut count) = (Vec3::ZERO, 0.0);
                for i in 0..8usize {
                    for axis in [1, 2, 4] {
                        let j = i | axis;
                        if i == j || (values[i] < 0.0) == (values[j] < 0.0) {
                            continue;
                        }
                        let (a, b) = (corner(i), corner(j));
                        let t = values[i] / (values[i] - values[j]);
                        sum += at(a.0, a.1, a.2).lerp(at(b.0, b.1, b.2), t);
                        count += 1.0;
                    }
                }
                ids[id(x, y, z)] = points.len() as u32;
                points.push(sum / count);
            }
        }
    }
    let mut faces = Vec::new();
    for z in 1..n[2] - 1 {
        for y in 1..n[1] - 1 {
            for x in 1..n[0] - 1 {
                let here = value(x, y, z) < 0.0;
                let mut quad = |other: f32, ring: [(usize, usize, usize); 4]| {
                    if here == (other < 0.0) {
                        return;
                    }
                    let r = ring.map(|(a, b, c)| ids[id(a, b, c)]);
                    if r.contains(&u32::MAX) {
                        return;
                    }
                    let r = if here { r } else { [r[3], r[2], r[1], r[0]] };
                    faces.push([r[0], r[1], r[2]]);
                    faces.push([r[0], r[2], r[3]]);
                };
                quad(
                    value(x + 1, y, z),
                    [(x, y - 1, z - 1), (x, y, z - 1), (x, y, z), (x, y - 1, z)],
                );
                quad(
                    value(x, y + 1, z),
                    [(x - 1, y, z - 1), (x - 1, y, z), (x, y, z), (x, y, z - 1)],
                );
                quad(
                    value(x, y, z + 1),
                    [(x - 1, y - 1, z), (x, y - 1, z), (x, y, z), (x - 1, y, z)],
                );
            }
        }
    }
    let solved: Vec<(Vec3, Vec3, Vec3)> = points
        .par_iter()
        .map(|start| {
            let mut p = *start;
            for _ in 0..4 {
                let n = slope(shape, p, cell * 0.25);
                p -= n * shape(p).clamp(-cell * 0.4, cell * 0.4);
            }
            if p.distance(*start) > cell {
                p = *start;
            }
            let n = slope(shape, p, cell * 0.5);
            (p, n, paint(p, n))
        })
        .collect();
    Mesh {
        material: material.into(),
        points: solved.iter().map(|s| s.0).collect(),
        normals: solved.iter().map(|s| s.1).collect(),
        colors: solved.iter().map(|s| s.2).collect(),
        uvs: solved.iter().map(|s| vec2(s.0.x, s.0.y)).collect(),
        shade: vec![1.0; solved.len()],
        faces,
        ..Default::default()
    }
}

/// A sheet of points, `wide` in one direction. Gives cloth its two sides with `thick`.
pub fn sheet(
    material: &str,
    wide: usize,
    long: usize,
    at: impl Fn(f32, f32) -> Vec3,
    color: impl Fn(f32, f32) -> Vec3,
) -> Mesh {
    let mut mesh = Mesh {
        material: material.into(),
        ..Default::default()
    };
    for j in 0..long {
        for i in 0..wide {
            let (u, v) = (i as f32 / (wide - 1) as f32, j as f32 / (long - 1) as f32);
            let e = 0.002;
            let du = at(u + e, v) - at(u - e, v);
            let dv = at(u, v + e) - at(u, v - e);
            mesh.points.push(at(u, v));
            mesh.normals.push(du.cross(dv).normalize_or(Vec3::Y));
            mesh.colors.push(color(u, v));
            mesh.uvs.push(vec2(u, v));
            mesh.shade.push(1.0);
            if i + 1 < wide && j + 1 < long {
                let a = (j * wide + i) as u32;
                let b = a + wide as u32;
                mesh.faces.push([a, a + 1, b + 1]);
                mesh.faces.push([a, b + 1, b]);
            }
        }
    }
    mesh
}

/// A strand or lock along a path: `size` gives half its width and half its thickness at each place,
/// and `face` the direction that its flat side looks to.
pub fn lock(
    material: &str,
    path: impl Fn(f32) -> Vec3,
    face: impl Fn(f32) -> Vec3,
    size: impl Fn(f32) -> (f32, f32),
    (around, long): (usize, usize),
    color: impl Fn(f32, f32) -> Vec3,
) -> Mesh {
    sheet(
        material,
        around + 1,
        long,
        |u, v| {
            let e = 0.01;
            let along = (path((v + e).min(1.0)) - path((v - e).max(0.0))).normalize_or(Vec3::Y);
            let out = (face(v) - along * face(v).dot(along)).normalize_or(Vec3::Z);
            let side = out.cross(along);
            let angle = u * std::f32::consts::TAU;
            let (w, t) = size(v.clamp(0.0, 1.0));
            path(v.clamp(0.0, 1.0)) + side * angle.cos() * w + out * angle.sin() * t
        },
        color,
    )
}

impl Mesh {
    pub fn join(&mut self, other: Mesh) {
        let base = self.points.len() as u32;
        if self.material.is_empty() {
            self.material = other.material;
        }
        self.points.extend(other.points);
        self.normals.extend(other.normals);
        self.colors.extend(other.colors);
        self.shade.extend(other.shade);
        self.uvs.extend(other.uvs);
        self.joints.extend(other.joints);
        self.weights.extend(other.weights);
        self.lines.extend(other.lines);
        for (a, b) in self.moves.iter_mut().zip(other.moves) {
            a.extend(b);
        }
        self.faces
            .extend(other.faces.iter().map(|f| f.map(|i| i + base)));
    }

    pub fn moved(mut self, by: Mat3, to: Vec3) -> Mesh {
        for p in &mut self.points {
            *p = by * *p + to;
        }
        for n in &mut self.normals {
            *n = (by * *n).normalize();
        }
        for l in &mut self.lines {
            *l = (by * *l).normalize();
        }
        for m in self.moves.iter_mut().flatten() {
            *m = by * *m;
        }
        self
    }

    /// The same mesh on the other side of the body.
    pub fn mirrored(mut self) -> Mesh {
        for p in self
            .points
            .iter_mut()
            .chain(&mut self.normals)
            .chain(&mut self.lines)
            .chain(self.moves.iter_mut().flatten())
        {
            p.x = -p.x;
        }
        for f in &mut self.faces {
            f.swap(1, 2);
        }
        self
    }

    /// Leaves out triangles where the surface is smooth. `error` is how far it may move, in metres.
    /// Play needs light models: with `LIGHT` the same picture is drawn with a third of the triangles.
    pub fn lighter(mut self, error: f32) -> Mesh {
        let error = error * if far() { 14.0 } else { 3.0 };
        let indices: Vec<u32> = self.faces.iter().flatten().copied().collect();
        let bytes: Vec<u8> = self
            .points
            .iter()
            .flat_map(|p| p.to_array())
            .flat_map(f32::to_le_bytes)
            .collect();
        let place = meshopt::VertexDataAdapter::new(&bytes, 12, 0).expect("points are 12 bytes");
        // Colours and normals count too, so that painted lines and folds stay.
        let extra: Vec<f32> = (0..self.points.len())
            .flat_map(|i| {
                (self.normals[i] * 0.35)
                    .to_array()
                    .into_iter()
                    .chain((self.colors[i] * 0.8).to_array())
            })
            .collect();
        let locks = vec![false; self.points.len()];
        let kept = meshopt::simplify_with_attributes_and_locks(
            &indices,
            &place,
            &extra,
            &[1.0; 6],
            24,
            &locks,
            indices.len() / 200 * 3,
            error,
            meshopt::SimplifyOptions::ErrorAbsolute,
            None,
        );
        let mut new = vec![u32::MAX; self.points.len()];
        let mut order = Vec::new();
        for i in &kept {
            if new[*i as usize] == u32::MAX {
                new[*i as usize] = order.len() as u32;
                order.push(*i as usize);
            }
        }
        self.faces = kept
            .chunks(3)
            .map(|f| [new[f[0] as usize], new[f[1] as usize], new[f[2] as usize]])
            .collect();
        self.points = order.iter().map(|i| self.points[*i]).collect();
        self.normals = order.iter().map(|i| self.normals[*i]).collect();
        self.colors = order.iter().map(|i| self.colors[*i]).collect();
        self.shade = order.iter().map(|i| self.shade[*i]).collect();
        self.uvs = order.iter().map(|i| self.uvs[*i]).collect();
        for m in &mut self.moves {
            if !m.is_empty() {
                *m = order.iter().map(|i| m[*i]).collect();
            }
        }
        if !self.lines.is_empty() {
            self.lines = order.iter().map(|i| self.lines[*i]).collect();
        }
        self
    }

    /// Darkens places that other shapes close off from the light.
    pub fn bake(&mut self, world: &Shape, reach: f32) {
        self.shade = (0..self.points.len())
            .into_par_iter()
            .map(|i| {
                let (p, n) = (self.points[i], self.normals[i]);
                let side = n.any_orthonormal_vector();
                let other = n.cross(side);
                let mut closed = 0.0;
                let mut total = 0.0;
                for (dir, weight) in [
                    (n, 1.0),
                    (n + side, 0.7),
                    (n - side, 0.7),
                    (n + other, 0.7),
                    (n - other, 0.7),
                ] {
                    let dir = dir.normalize();
                    for k in 1..=5 {
                        let far = reach * (k as f32 / 5.0).powf(1.6);
                        let fade = weight / (1.0 + k as f32 * 0.35);
                        let free = world(p + dir * far);
                        let free = if free.is_nan() { far } else { free };
                        closed += fade * ((far * 0.8 - free) / far).clamp(0.0, 1.0);
                        total += fade;
                    }
                }
                (1.0 - 1.35 * closed / total).clamp(0.0, 1.0)
            })
            .collect();
    }

    /// Ties every point to the bones that `carried` names for its place. At most four count.
    pub fn tie_by(&mut self, carried: impl Fn(Vec3) -> Vec<(usize, f32)> + Sync) {
        let tied: Vec<([u16; 4], [f32; 4])> = self
            .points
            .par_iter()
            .map(|p| {
                let mut all: Vec<(usize, f32)> = Vec::new();
                for (bone, share) in carried(*p) {
                    match all.iter_mut().find(|a| a.0 == bone) {
                        Some(a) => a.1 += share,
                        None => all.push((bone, share)),
                    }
                }
                all.sort_by(|a, b| b.1.total_cmp(&a.1));
                all.resize(4, (all[0].0, 0.0));
                let sum: f32 = all.iter().map(|a| a.1).sum();
                (
                    std::array::from_fn(|i| all[i].0 as u16),
                    std::array::from_fn(|i| all[i].1 / sum),
                )
            })
            .collect();
        (self.joints, self.weights) = tied.into_iter().unzip();
    }

    /// Ties every point to the nearest of these bones. A higher `grip` bends more sharply.
    pub fn tie(&mut self, bones: &[Bone], names: &[&str], grip: f32) {
        let list: Vec<usize> = names.iter().map(|name| find(bones, name)).collect();
        // Cloth on the chest follows a lifted arm only near the shoulder, or its hem would tear.
        let chest = names.contains(&"chest");
        let tied: Vec<([u16; 4], [f32; 4])> = self
            .points
            .par_iter()
            .map(|p| {
                let mut near: Vec<(usize, f32)> = list
                    .iter()
                    .map(|b| {
                        let (a, e) = (bones[*b].at, bones[*b].end);
                        let t = ((*p - a).dot(e - a) / (e - a).length_squared().max(1e-9))
                            .clamp(0.0, 1.0);
                        let arm = chest && bones[*b].name.starts_with("upper_arm");
                        let share = if arm {
                            1e-4 + step(1.25, 1.36, p.y)
                        } else {
                            1.0
                        };
                        (*b, share * (p.distance(a.lerp(e, t)) + 0.004).powf(-grip))
                    })
                    .collect();
                near.sort_by(|a, b| b.1.total_cmp(&a.1));
                near.resize(4, (near[0].0, 0.0));
                let sum: f32 = near.iter().map(|n| n.1).sum();
                (
                    std::array::from_fn(|i| near[i].0 as u16),
                    std::array::from_fn(|i| near[i].1 / sum),
                )
            })
            .collect();
        (self.joints, self.weights) = tied.into_iter().unzip();
    }
}

pub fn find(bones: &[Bone], name: &str) -> usize {
    bones
        .iter()
        .position(|b| b.name == name)
        .unwrap_or_else(|| panic!("no bone {name}"))
}

pub fn rgb(hex: u32) -> Vec3 {
    let part = |shift: u32| ((hex >> shift & 255) as f32 / 255.0).powf(2.2);
    vec3(part(16), part(8), part(0))
}

pub fn blend(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, mix(0.0, 1.0, t.clamp(0.0, 1.0)))
}

/// Saves the meshes as one .glb file. Meshes with the same material become one surface.
pub fn save(
    path: &Path,
    meshes: Vec<Mesh>,
    bones: &[Bone],
    pictures: &[Vec<u8>],
) -> std::io::Result<()> {
    // Parts with expressions become a second mesh, because all parts of one mesh need the same ones.
    let mut groups: BTreeMap<(bool, String), Mesh> = BTreeMap::new();
    for mesh in meshes {
        let face = !mesh.moves[0].is_empty();
        groups
            .entry((face, mesh.material.clone()))
            .or_default()
            .join(mesh);
    }
    let mut file = Buffer::default();
    let mut primitives = [Vec::new(), Vec::new()];
    let mut total = 0;
    for (i, ((face, _), mesh)) in groups.iter().enumerate() {
        total += mesh.faces.len();
        let (low, high) = mesh
            .points
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let points = file.floats(mesh.points.iter().flat_map(|p| p.to_array()), "VEC3", 3);
        file.accessors[points]["min"] = json!(low.to_array());
        file.accessors[points]["max"] = json!(high.to_array());
        let mut attributes = json!({
            "POSITION": points,
            "NORMAL": file.floats(mesh.normals.iter().flat_map(|p| p.to_array()), "VEC3", 3),
            "TEXCOORD_0": file.floats(mesh.uvs.iter().flat_map(|p| p.to_array()), "VEC2", 2),
            "COLOR_0": file.floats(
                mesh.colors.iter().zip(&mesh.shade).flat_map(|(c, s)| [c.x, c.y, c.z, *s]), "VEC4", 4),
        });
        if !mesh.lines.is_empty() {
            assert_eq!(mesh.lines.len(), mesh.points.len());
            attributes["TANGENT"] = json!(file.floats(
                mesh.lines.iter().flat_map(|l| [l.x, l.y, l.z, 1.0]),
                "VEC4",
                4
            ));
        }
        if !bones.is_empty() {
            assert_eq!(
                mesh.joints.len(),
                mesh.points.len(),
                "{} is not tied to bones",
                mesh.material
            );
            let joints: Vec<u8> = mesh
                .joints
                .iter()
                .flatten()
                .flat_map(|j| j.to_le_bytes())
                .collect();
            attributes["JOINTS_0"] =
                json!(file.add(&joints, 5123, "VEC4", mesh.points.len(), 34962));
            attributes["WEIGHTS_0"] =
                json!(file.floats(mesh.weights.iter().flatten().copied(), "VEC4", 4));
        }
        let faces: Vec<u8> = mesh
            .faces
            .iter()
            .flatten()
            .copied()
            .flat_map(u32::to_le_bytes)
            .collect();
        let indices = file.add(&faces, 5125, "SCALAR", mesh.faces.len() * 3, 34963);
        let mut one = json!({"attributes": attributes, "indices": indices, "material": i});
        if *face {
            one["targets"] = mesh
                .moves
                .iter()
                .map(|m| json!({"POSITION": file.floats(m.iter().flat_map(|p| p.to_array()), "VEC3", 3)}))
                .collect();
        }
        primitives[usize::from(*face)].push(one);
    }
    // Hair has its own picture, if there are two.
    let mut materials: Vec<Value> = groups.keys().map(|k| json!({"name": k.1})).collect();
    for png in pictures {
        let view = file.add_raw(png);
        file.pictures.push(view);
    }
    if !pictures.is_empty() {
        for (m, key) in materials.iter_mut().zip(groups.keys()) {
            let i = usize::from(key.1 == "hair").min(pictures.len() - 1);
            m["pbrMetallicRoughness"] = json!({"baseColorTexture": {"index": i}});
        }
    }
    let mut shapes = vec![json!({"primitives": primitives[0]})];
    let mut nodes = vec![json!({"name": "model", "mesh": 0})];
    let mut top = vec![json!(0)];
    let mut skins = json!(null);
    if !bones.is_empty() {
        for (i, bone) in bones.iter().enumerate() {
            let start = bone.parent.map_or(Vec3::ZERO, |p| bones[p].at);
            let children: Vec<usize> = (0..bones.len())
                .filter(|c| bones[*c].parent == Some(i))
                .map(|c| c + 1)
                .collect();
            let mut node = json!({"name": bone.name, "translation": (bone.at - start).to_array()});
            if !children.is_empty() {
                node["children"] = json!(children);
            }
            if bone.parent.is_none() {
                top.push(json!(i + 1));
            }
            nodes.push(node);
        }
        let back = bones.iter().flat_map(|b| {
            let p = -b.at;
            [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, p.x, p.y, p.z, 1.0,
            ]
        });
        let back = file.floats(back, "MAT4", 16);
        skins =
            json!([{"joints": (1..=bones.len()).collect::<Vec<_>>(), "inverseBindMatrices": back}]);
        nodes[0]["skin"] = json!(0);
    }
    if !primitives[1].is_empty() {
        shapes.push(
            json!({"primitives": primitives[1], "weights": vec![0.0; FACES.len()],
            "extras": {"targetNames": FACES}}),
        );
        top.push(json!(nodes.len()));
        nodes.push(json!({"name": "face", "mesh": 1, "skin": 0}));
    }
    let mut document = json!({
        "asset": {"version": "2.0", "generator": "Gasarn sculpt"},
        "scene": 0, "scenes": [{"nodes": top}], "nodes": nodes,
        "meshes": shapes, "materials": materials,
        "accessors": file.accessors, "bufferViews": file.views, "buffers": [{"byteLength": file.bytes.len()}],
    });
    if !file.pictures.is_empty() {
        document["images"] = file
            .pictures
            .iter()
            .map(|view| json!({"bufferView": view, "mimeType": "image/png"}))
            .collect();
        document["textures"] = (0..file.pictures.len())
            .map(|i| json!({"source": i}))
            .collect();
    }
    if !skins.is_null() {
        document["skins"] = skins;
    }
    let mut text = serde_json::to_vec(&document)?;
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut out = Vec::new();
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(((28 + text.len() + file.bytes.len()) as u32).to_le_bytes());
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(b"JSON");
    out.extend(&text);
    out.extend((file.bytes.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(&file.bytes);
    println!("{}: {total} triangles", path.display());
    std::fs::write(path, out)
}

#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    pictures: Vec<usize>,
}

impl Buffer {
    fn add_raw(&mut self, bytes: &[u8]) -> usize {
        self.views
            .push(json!({"buffer": 0, "byteOffset": self.bytes.len(), "byteLength": bytes.len()}));
        self.bytes.extend(bytes);
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self.views.len() - 1
    }

    fn add(&mut self, bytes: &[u8], kind: u32, shape: &str, count: usize, target: u32) -> usize {
        self.views.push(json!({"buffer": 0, "byteOffset": self.bytes.len(), "byteLength": bytes.len(), "target": target}));
        self.bytes.extend(bytes);
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self.accessors.push(json!({"bufferView": self.views.len() - 1, "componentType": kind, "count": count, "type": shape}));
        self.accessors.len() - 1
    }

    fn floats(&mut self, values: impl Iterator<Item = f32>, shape: &str, wide: usize) -> usize {
        let bytes: Vec<u8> = values.flat_map(f32::to_le_bytes).collect();
        self.add(&bytes, 5126, shape, bytes.len() / 4 / wide, 34962)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::ellipsoid;

    fn ball() -> Mesh {
        skin(
            "coat",
            &|p| ellipsoid(p, Vec3::ZERO, Vec3::splat(0.5)),
            Vec3::splat(-0.6),
            Vec3::splat(0.6),
            0.05,
            &|_, _| Vec3::ONE,
        )
    }

    #[test]
    fn skin_lies_on_the_shape_and_looks_outward() {
        let ball = ball();
        assert!(ball.points.len() > 300);
        for (p, n) in ball.points.iter().zip(&ball.normals) {
            assert!((p.length() - 0.5).abs() < 0.002, "{p} is not on the ball");
            assert!(p.normalize().dot(*n) > 0.99, "{n} doesn't look outward");
        }
    }

    #[test]
    fn lighter_keeps_the_shape() {
        let full = ball();
        let small = full.clone().lighter(0.01);
        assert!(small.faces.len() < full.faces.len());
        assert!(small.points.iter().all(|p| (p.length() - 0.5).abs() < 0.03));
    }

    #[test]
    fn points_follow_the_nearest_bone() {
        let bone = |name: &str, x: f32| Bone {
            name: name.into(),
            parent: None,
            at: vec3(x, -1.0, 0.0),
            end: vec3(x, 1.0, 0.0),
        };
        let mut ball = ball();
        ball.tie(
            &[bone("left", -0.5), bone("right", 0.5)],
            &["left", "right"],
            6.0,
        );
        for (i, p) in ball.points.iter().enumerate() {
            assert!((ball.weights[i].iter().sum::<f32>() - 1.0).abs() < 0.001);
            if p.x.abs() > 0.1 {
                assert_eq!(ball.joints[i][0], u16::from(p.x > 0.0));
            }
        }
    }
}

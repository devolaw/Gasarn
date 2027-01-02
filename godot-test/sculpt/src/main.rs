//! Makes the models of the game from code. No model, picture or texture comes from anywhere else.
//!   sculpt <output folder> [keeper] [rifle] [bellcrab] [pier] [city]
mod draw;
mod dress;
mod face;
mod hair;
mod machine;
mod model;
mod pier;
mod shape;

use std::path::Path;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .expect("usage: sculpt <output folder> [model] ...");
    let out = Path::new(&out);
    let wanted: Vec<String> = args.collect();
    let wants = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    if wants("keeper") {
        keeper(&out.join("keeper.glb"))?;
    }
    if wants("rifle") {
        model::save(&out.join("rifle.glb"), lined(machine::rifle()), &[], None)?;
    }
    if wants("bellcrab") {
        bellcrab(&out.join("bellcrab.glb"))?;
    }
    for (name, make) in [
        ("pier", pier::pier as fn() -> Vec<model::Mesh>),
        ("city", pier::city),
    ] {
        if wants(name) {
            model::save(&out.join(format!("{name}.glb")), lined(make()), &[], None)?;
        }
    }
    Ok(())
}

/// Where nothing else is said, ink lines grow away from the surface.
fn lined(mut all: Vec<model::Mesh>) -> Vec<model::Mesh> {
    for mesh in &mut all {
        if mesh.lines.is_empty() {
            mesh.lines = mesh.normals.clone();
        }
    }
    all
}

fn keeper(out: &Path) -> std::io::Result<()> {
    let bones = dress::bones();
    let mut page = draw::Page::new(4096);
    let mut all = Vec::new();
    let fringe = hair::fringe(&mut page);
    for mut mesh in face::head(&mut page, &fringe) {
        let names: &[&str] = if mesh.material == "skin" {
            &["neck", "head"]
        } else {
            &["head"]
        };
        mesh.tie(&bones, names, 8.0);
        all.push(mesh);
    }
    for mut mesh in fringe
        .into_iter()
        .chain(hair::hair(&mut page))
        .chain(dress::ears(&page))
    {
        if mesh.material == "hair" {
            mesh = mesh.lighter(0.00005);
        }
        mesh.tie(&bones, &["head"], 8.0);
        all.push(mesh);
    }
    let chain = dress::tail_bones();
    for mesh in hair::tail(&mut page) {
        let mut mesh = mesh.lighter(0.00005);
        mesh.tie(
            &bones,
            &chain.iter().map(String::as_str).collect::<Vec<_>>(),
            5.0,
        );
        all.push(mesh);
    }
    let skirts: Vec<&str> = bones
        .iter()
        .map(|b| b.name.as_str())
        .filter(|n| n.starts_with("skirt") || *n == "hips")
        .collect();
    for (mut mesh, names) in dress::dress(&mut page) {
        mesh.bake(&dress::closed, 0.05);
        if names.iter().any(|n| n.starts_with("upper_arm")) {
            // The shade of the armpit is only right while the arms hang, so most of it is taken away.
            mesh.shade.iter_mut().for_each(|s| *s = 0.7 + 0.3 * *s);
        }
        let skirt = names == ["skirt"];
        mesh.tie(
            &bones,
            if skirt { &skirts } else { &names },
            if skirt { 3.5 } else { 6.0 },
        );
        if names.contains(&"thigh.l") {
            // Above the waist the suit has to move exactly as the jacket over it.
            let mut upper = mesh.clone();
            upper.tie(&bones, dress::TRUNK, 6.0);
            for i in 0..mesh.points.len() {
                if mesh.points[i].y > 1.10 {
                    (mesh.joints[i], mesh.weights[i]) = (upper.joints[i], upper.weights[i]);
                }
            }
        }
        all.push(mesh);
    }
    let png = page.png();
    if let Ok(copy) = std::env::var("PAGE") {
        std::fs::write(copy, &png)?;
    }
    model::save(out, all, &bones, Some(&png))
}

fn bellcrab(out: &Path) -> std::io::Result<()> {
    let bones = machine::crab_bones();
    let mut all = Vec::new();
    for (mesh, names) in machine::crab() {
        let mut mesh = mesh.lighter(0.0016);
        mesh.tie(
            &bones,
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
            9.0,
        );
        all.push(mesh);
    }
    model::save(out, lined(all), &bones, None)
}

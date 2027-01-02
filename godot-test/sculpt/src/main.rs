//! Makes the models of the game from code. No model, picture or texture comes from anywhere else.
//!   sculpt <output folder> [keeper] [rifle] [bellcrab] [pier] [city]
mod draw;
mod dress;
mod face;
mod hair;
mod hand;
mod machine;
mod model;
mod pier;
mod shape;

use crate::model::find;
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
        model::save(&out.join("rifle.glb"), lined(machine::rifle()), &[], &[])?;
    }
    if wants("bellcrab") {
        bellcrab(&out.join("bellcrab.glb"))?;
    }
    for (name, make) in [
        ("pier", pier::pier as fn() -> Vec<model::Mesh>),
        ("city", pier::city),
    ] {
        if wants(name) {
            model::save(&out.join(format!("{name}.glb")), lined(make()), &[], &[])?;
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
    let mut locks = draw::Page::new(4096); // Hair has a picture of its own.
    let mut all = Vec::new();
    let fringe = hair::fringe(&mut locks);
    // Only the big locks throw a shadow that one can read.
    for mut mesh in face::head(&mut page, &fringe[..12]) {
        let (neck, head) = (find(&bones, "neck"), find(&bones, "head"));
        mesh.tie_by(|p| {
            let low = face::on_neck(p);
            vec![(head, 1.0 - low), (neck, low)]
        });
        all.push(mesh);
    }
    for mut mesh in fringe
        .into_iter()
        .chain(hair::hair(&mut locks))
        .chain(dress::ears(&page))
    {
        if mesh.material == "hair" {
            mesh = mesh.lighter(0.00009);
        }
        mesh.tie(&bones, &["head"], 8.0);
        all.push(mesh);
    }
    let chain = dress::tail_bones();
    for mesh in hair::tail(&mut locks) {
        let mut mesh = mesh.lighter(0.00009);
        mesh.tie(
            &bones,
            &chain.iter().map(String::as_str).collect::<Vec<_>>(),
            5.0,
        );
        all.push(mesh);
    }
    all.extend(hand::hands(&mut page, &bones));
    let skirts: Vec<&str> = bones
        .iter()
        .map(|b| b.name.as_str())
        .filter(|n| n.starts_with("skirt") || *n == "hips")
        .collect();
    for (mut mesh, names) in dress::dress(&mut page) {
        mesh.bake(&dress::closed, 0.05);
        if names
            .iter()
            .any(|n| n.starts_with("upper_arm") || n.starts_with("forearm"))
        {
            // The shade of the armpit is only right while the arms hang, so most of it is taken away.
            mesh.shade.iter_mut().for_each(|s| *s = 0.7 + 0.3 * *s);
        }
        if names == ["skirt"] {
            mesh.shade.iter_mut().for_each(|s| *s = 0.65 + 0.35 * *s); // It flies away from her legs.
        }
        let has = |part: &str| names.iter().any(|n| n.starts_with(part));
        if names == ["skirt"] {
            mesh.tie(&bones, &skirts, 3.5);
        } else {
            let part = if has("upper_arm") && !has("chest")
                || names == ["forearm.l"]
                || names == ["forearm.r"]
            {
                dress::Part::Sleeve
            } else if has("shin") || has("foot") {
                dress::Part::Leg
            } else {
                dress::Part::Trunk
            };
            let part = if has("chest") {
                dress::Part::Trunk
            } else {
                part
            };
            mesh.tie_by(|p| {
                dress::carried(p, part)
                    .into_iter()
                    .map(|(name, w)| (model::find(&bones, &name), w))
                    .collect()
            });
        }
        all.push(mesh);
    }
    let (png, second) = rayon::join(|| page.png(), || locks.png());
    if let Ok(copy) = std::env::var("PAGE") {
        std::fs::write(&copy, &png)?;
        std::fs::write(copy + ".hair.png", &second)?;
    }
    model::save(out, all, &bones, &[png, second])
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
    model::save(out, lined(all), &bones, &[])
}

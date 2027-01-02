//! Makes the models of the game from code. No model, picture or texture comes from anywhere else.
//!   sculpt <output folder> [keeper] [berit] [ione] [rifle] [mortar] [lance] [bellcrab] [gull] [shellback] [pier] [city]
mod draw;
mod dress;
mod face;
mod fleet;
mod hair;
mod hand;
mod machine;
mod model;
mod pier;
mod shape;
mod who;

use crate::model::find;
use crate::who::{Hair, who};
use std::path::Path;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .expect("usage: sculpt <output folder> [model] ...");
    let out = Path::new(&out);
    let wanted: Vec<String> = args.collect();
    let wants = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    let people: Vec<&str> = who::PEOPLE
        .iter()
        .map(|p| p.name)
        .filter(|n| wants(n))
        .collect();
    if let ([one], 1) = (&people[..], wanted.len()) {
        who::choose(one);
        let far = if model::far() { "_far" } else { "" };
        keeper(&out.join(format!("{one}{far}.glb")))?;
    } else {
        // Each person is made by a run of its own.
        for one in people {
            let mut run = std::process::Command::new(std::env::current_exe()?);
            run.arg(out).arg(one);
            assert!(run.status()?.success(), "could not make {one}");
            assert!(
                run.env("FAR", "1").status()?.success(),
                "could not make a far {one}"
            );
        }
    }
    if wants("rifle") {
        model::save(&out.join("rifle.glb"), lined(machine::rifle()), &[], &[])?;
    }
    for (name, make) in [
        ("mortar", fleet::mortar as fn() -> Vec<model::Mesh>),
        ("lance", fleet::lance),
    ] {
        if wants(name) {
            model::save(&out.join(format!("{name}.glb")), lined(make()), &[], &[])?;
        }
    }
    if wants("bellcrab") {
        enemy(
            &out.join("bellcrab.glb"),
            machine::crab_bones(),
            machine::crab(),
            0.0016,
        )?;
    }
    if wants("gull") {
        enemy(
            &out.join("gull.glb"),
            fleet::gull_bones(),
            fleet::gull(),
            0.0006,
        )?;
    }
    if wants("shellback") {
        enemy(
            &out.join("shellback.glb"),
            fleet::shellback_bones(),
            fleet::shellback(),
            0.0010,
        )?;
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
    for mut mesh in
        fringe
            .into_iter()
            .chain(hair::hair(&mut locks))
            .chain(if who().hair == Hair::Tail {
                dress::ears(&page)
            } else {
                hair::worn(&page)
            })
    {
        if mesh.material == "hair" {
            mesh = mesh.lighter(0.00009);
        }
        if who().hair == Hair::Long {
            mesh.tie_by(|p| {
                hair::hang(p)
                    .into_iter()
                    .map(|(name, w)| (find(&bones, &name), w))
                    .collect()
            });
        } else {
            mesh.tie(&bones, &["head"], 8.0);
        }
        all.push(mesh);
    }
    let chain = dress::tail_bones();
    let tail = if who().hair == Hair::Tail {
        hair::tail(&mut locks)
    } else {
        Vec::new()
    };
    for mesh in tail {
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
        // Plates are hard, so one bone carries all of a plate.
        let hard = |n: &str| {
            ["knee.", "deltoid.", "thigh."]
                .iter()
                .any(|h| n.starts_with(h))
        };
        if names == ["skirt"] {
            mesh.tie(&bones, &skirts, 3.5);
        } else if names.len() == 1 && hard(names[0]) {
            mesh.tie(&bones, &names, 1.0);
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

fn enemy(
    out: &Path,
    bones: Vec<model::Bone>,
    parts: Vec<(model::Mesh, Vec<String>)>,
    error: f32,
) -> std::io::Result<()> {
    let mut all = Vec::new();
    for (mesh, names) in parts {
        let mut mesh = mesh.lighter(error);
        mesh.tie(
            &bones,
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
            9.0,
        );
        all.push(mesh);
    }
    model::save(out, lined(all), &bones, &[])
}

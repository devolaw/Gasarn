//! Makes the models of the game from code. No model, picture or texture comes from anywhere else.
//!   sculpt <output folder> [keeper] [rifle] [bellcrab] [pier] [city]
mod keeper;
mod machine;
mod model;
mod outfit;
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
        model::save(&out.join("rifle.glb"), machine::rifle(), &[])?;
    }
    if wants("bellcrab") {
        bellcrab(&out.join("bellcrab.glb"))?;
    }
    for (name, make) in [
        ("pier", pier::pier as fn() -> Vec<model::Mesh>),
        ("city", pier::city),
    ] {
        if wants(name) {
            model::save(&out.join(format!("{name}.glb")), make(), &[])?;
        }
    }
    Ok(())
}

fn keeper(out: &Path) -> std::io::Result<()> {
    let bones = outfit::bones();
    let mut all = Vec::new();
    for mut mesh in keeper::head() {
        if mesh.material == "skin" {
            mesh = mesh.lighter(0.00012);
        } else if mesh.material == "hair" {
            mesh = mesh.lighter(0.0003);
        }
        mesh.bake(
            &outfit::closed,
            if mesh.material == "eye" { 0.012 } else { 0.05 },
        );
        mesh.tie(
            &bones,
            if mesh.material == "skin" {
                &["neck", "head"]
            } else {
                &["head"]
            },
            8.0,
        );
        all.push(mesh);
    }
    let chain = outfit::braid_bones();
    for mesh in keeper::braid() {
        let mut mesh = mesh.lighter(0.0003);
        mesh.bake(&outfit::closed, 0.05);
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
    for (mesh, names) in outfit::outfit() {
        let mut mesh = mesh.lighter(0.0004);
        mesh.bake(&outfit::closed, 0.07);
        mesh.tie(
            &bones,
            if names == ["skirt"] { &skirts } else { &names },
            if names == ["skirt"] { 3.5 } else { 6.0 },
        );
        all.push(mesh);
    }
    model::save(out, all, &bones)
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
    model::save(out, all, &bones)
}

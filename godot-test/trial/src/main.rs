//! Prepares one fair pair of runs: the same brief and tools, with and without the studio process.
//! It never starts the AI. It prints the commands, so that a person decides when to spend money.
use std::{
    error::Error,
    fs,
    hash::{BuildHasher, RandomState},
    path::Path,
};

const USAGE: &str = "usage: trial <brief> <new folder> <godot program> <dollars per game> <model>";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [brief, out, godot, dollars, model] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let limit: f64 = dollars.parse()?;
    if !(limit.is_finite() && limit > 0.0) {
        return Err("the spending limit must be above 0".into());
    }
    let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // RandomState is seeded by the system, which is random enough to hide which game is which.
    let studio_is_blue = RandomState::new().hash_one(0u8).is_multiple_of(2);
    prepare(&kit, brief, Path::new(out), godot, studio_is_blue)?;
    println!("Run each command in its own shell:\n");
    for name in ["blue", "red"] {
        println!(
            "cd '{out}/{name}' && git init -q && GODOT='{godot}' claude -p \"$(cat TASK.md)\" \
             --model '{model}' --max-budget-usd {limit} --setting-sources project \
             --permission-mode auto --output-format json > '../{name}.json'\n"
        );
    }
    println!("Do not open {out}/key.txt before the judging is done.");
    Ok(())
}

fn prepare(
    kit: &Path,
    brief: &str,
    out: &Path,
    godot: &str,
    studio_is_blue: bool,
) -> Result<(), Box<dyn Error>> {
    let brief = fs::read_to_string(kit.join("briefs").join(format!("{brief}.md")))?;
    let screen = if cfg!(target_os = "macos") {
        ""
    } else {
        "xvfb-run -a "
    };
    let tools = fs::read_to_string(kit.join("TOOLS.md"))?
        .replace("GODOT_PATH", godot)
        .replace("SCREEN", screen);
    // create_dir fails if the folder exists, so an old run is never overwritten.
    fs::create_dir(out)?;
    for name in ["blue", "red"] {
        let dir = out.join(name);
        fs::create_dir(&dir)?;
        fs::write(
            dir.join("TASK.md"),
            format!(
                "Make this game as comprehensive and fun as you can:\n\n{brief}\nFollow CLAUDE.md.\n"
            ),
        )?;
        let mut rules = tools.clone();
        if (name == "blue") == studio_is_blue {
            rules += "\nFollow the process in `studio/STUDIO.md` in one-off mode.\n";
            copy_dir(&kit.join("studio"), &dir.join("studio"))?;
        }
        fs::write(dir.join("CLAUDE.md"), rules)?;
    }
    let studio = if studio_is_blue { "blue" } else { "red" };
    fs::write(out.join("key.txt"), format!("studio process: {studio}\n"))?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_process_differs_and_judging_stays_hidden() {
        let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let out = std::env::temp_dir().join(format!("gasarn-trial-{}", std::process::id()));
        let read = |p: &str| fs::read_to_string(out.join(p)).unwrap();
        for brief in ["zombie-island", "card-dungeon", "river-city"] {
            for studio_is_blue in [true, false] {
                let (with, without) = if studio_is_blue {
                    ("blue", "red")
                } else {
                    ("red", "blue")
                };
                prepare(&kit, brief, &out, "/bin/godot", studio_is_blue).unwrap();
                assert!(
                    prepare(&kit, brief, &out, "/bin/godot", true).is_err(),
                    "must not overwrite"
                );
                assert_eq!(read("blue/TASK.md"), read("red/TASK.md"));
                let plain = read(&format!("{without}/CLAUDE.md"));
                let studio = read(&format!("{with}/CLAUDE.md"));
                assert!(plain.contains("/bin/godot") && !plain.contains("SCREEN"));
                assert!(studio.starts_with(&plain) && studio.len() > plain.len());
                assert!(out.join(with).join("studio/know-how/common.md").exists());
                assert!(!out.join(without).join("studio").exists());
                assert!(!out.join(with).join("judging").exists());
                assert!(read("key.txt").contains(with));
                fs::remove_dir_all(&out).unwrap();
            }
        }
    }
}

//! Makes videos to share from a finished or growing game.
//!
//! The game's git history is the camera roll: each milestone is a saved version, and the game can
//! play itself with `--demo`. So any old version can be filmed later, and nothing has to be recorded
//! while the AI works. This never posts anything.
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const USAGE: &str =
    "usage: share <game folder> <milestones file> <new output folder> <godot program>
Each line of the milestones file is: <git version> <caption>";
const FPS: &str = "30";
const MAX_CLIP_SECONDS: &str = "60";
/// Seconds of each milestone in the making-of video.
const MAKING_OF_SECONDS: u32 = 4;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Shot {
    clip: PathBuf,
    caption: PathBuf,
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [game, milestones, out, godot] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let milestones = parse_milestones(&fs::read_to_string(milestones)?)?;
    fs::create_dir(out)?; // Fails if it exists, so earlier videos are never replaced.
    let out = fs::canonicalize(out)?;
    let work = out.join("work");
    fs::create_dir(&work)?;

    let mut shots = Vec::new();
    for (i, (version, caption)) in milestones.iter().enumerate() {
        println!("Filming {version}: {caption}");
        shots.push(film(
            Path::new(game),
            version,
            caption,
            godot,
            &work.join(i.to_string()),
        )?);
    }
    let last = shots.last().ok_or("the milestones file is empty")?;
    let blank = work.join("blank.png");
    draw_caption(" ", godot, &blank)?;
    let demo = Shot {
        clip: last.clip.clone(),
        caption: blank,
    };
    for (shape, filter) in [("wide", WIDE), ("tall", TALL)] {
        join(
            &shots,
            filter,
            Some(MAKING_OF_SECONDS),
            &out.join(format!("making-of-{shape}.mp4")),
        )?;
        join(
            std::slice::from_ref(&demo),
            filter,
            None,
            &out.join(format!("demo-{shape}.mp4")),
        )?;
    }
    run(Command::new("ffmpeg")
        .args(["-v", "error", "-sseof", "-1", "-i"])
        .arg(&last.clip)
        .args(["-frames:v", "1"])
        .arg(out.join("cover.png")))?;
    fs::remove_dir_all(&work)?;
    println!("Saved in {}", out.display());
    Ok(())
}

fn parse_milestones(text: &str) -> Result<Vec<(String, String)>> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (version, caption) = line
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("no caption in this line: {line}"))?;
            if version.starts_with('-') {
                return Err(format!("not a git version: {version}").into());
            }
            Ok((version.to_string(), caption.trim().to_string()))
        })
        .collect()
}

/// Copies one old version out of git, lets it play its demo, and records picture and sound.
fn film(game: &Path, version: &str, caption: &str, godot: &str, dir: &Path) -> Result<Shot> {
    let copy = dir.join("game");
    fs::create_dir_all(&copy)?;
    let tar = dir.join("game.tar");
    run(Command::new("git")
        .arg("-C")
        .arg(game)
        .args(["archive", "-o"])
        .arg(&tar)
        .arg(version))?;
    run(Command::new("tar")
        .arg("-xf")
        .arg(&tar)
        .arg("-C")
        .arg(&copy))?;
    run(Command::new(godot)
        .args(["--headless", "--path"])
        .arg(&copy)
        .arg("--import"))?;

    let clip = dir.join("clip.avi");
    // --quit-after counts frames. It stops a game whose demo never ends.
    let max_frames = (FPS.parse::<u32>()? * MAX_CLIP_SECONDS.parse::<u32>()?).to_string();
    run(windowed(godot)
        .arg("--path")
        .arg(&copy)
        .args([
            "--resolution",
            "1920x1080",
            "--fixed-fps",
            FPS,
            "--quit-after",
            &max_frames,
        ])
        .arg("--write-movie")
        .arg(&clip)
        .args(["--", "--demo"]))?;

    let picture = dir.join("caption.png");
    draw_caption(caption, godot, &picture)?;
    for file in [&clip, &picture] {
        if !file.exists() {
            return Err(format!("Godot did not write {}", file.display()).into());
        }
    }
    Ok(Shot {
        clip,
        caption: picture,
    })
}

fn draw_caption(text: &str, godot: &str, picture: &Path) -> Result<()> {
    let caption_game = Path::new(env!("CARGO_MANIFEST_DIR")).join("caption");
    run(windowed(godot)
        .arg("--path")
        .arg(caption_game)
        .arg("--")
        .arg(text)
        .arg(picture))
}

/// Godot needs a screen to draw. Linux servers have none, so xvfb-run gives it a virtual one.
fn windowed(godot: &str) -> Command {
    let mut command = if cfg!(target_os = "macos") {
        Command::new(godot)
    } else {
        let mut command = Command::new("xvfb-run");
        command.args(["-a", godot]);
        command
    };
    command.args([
        "--rendering-method",
        "gl_compatibility",
        "--audio-driver",
        "Dummy",
    ]);
    command
}

/// 1920x1080 with the caption at the bottom.
const WIDE: &str = "[{v}]scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:-1:-1,\
setsar=1[g{i}];[g{i}][{c}]overlay=(W-w)/2:H-h-40";
/// 1080x1920: the whole game picture in the middle of a blurred copy, and the caption above it.
const TALL: &str = "[{v}]split[a{i}][b{i}];\
[a{i}]scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920,boxblur=30,eq=brightness=-0.15[bg{i}];\
[b{i}]scale=1080:-2[fg{i}];[bg{i}][fg{i}]overlay=(W-w)/2:(H-h)/2,setsar=1[g{i}];\
[g{i}][{c}]overlay=(W-w)/2:400";

fn join(shots: &[Shot], shape: &str, seconds: Option<u32>, out: &Path) -> Result<()> {
    let mut command = Command::new("ffmpeg");
    command.args(["-v", "error"]);
    for shot in shots {
        if let Some(seconds) = seconds {
            command.args(["-t", &seconds.to_string()]);
        }
        command
            .arg("-i")
            .arg(&shot.clip)
            .arg("-i")
            .arg(&shot.caption);
    }
    run(command
        .args([
            "-filter_complex",
            &filter(shots.len(), shape),
            "-map",
            "[v]",
            "-map",
            "[a]",
        ])
        .args([
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20", "-c:a", "aac",
        ])
        .args(["-movflags", "+faststart"])
        .arg(out))
}

fn filter(shots: usize, shape: &str) -> String {
    let mut graph = String::new();
    let mut inputs = String::new();
    for i in 0..shots {
        let shot = shape
            .replace("{i}", &i.to_string())
            .replace("{v}", &format!("{}:v", i * 2))
            .replace("{c}", &format!("{}:v", i * 2 + 1));
        graph += &format!("{shot}[v{i}];");
        inputs += &format!("[v{i}][{}:a]", i * 2);
    }
    graph + &format!("{inputs}concat=n={shots}:v=1:a=1[v][a]")
}

fn run(command: &mut Command) -> Result<()> {
    let output = command.stdin(Stdio::null()).output()?;
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text);
    // Godot can exit with 0 after a script error.
    if !output.status.success() || text.contains("SCRIPT ERROR") {
        return Err(format!("{command:?} failed ({}):\n{text}", output.status).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_milestones_and_refuses_bad_lines() {
        let good = parse_milestones("v1 Grey version\n\nv2   The look\n").unwrap();
        assert_eq!(good[0], ("v1".into(), "Grey version".into()));
        assert_eq!(good[1], ("v2".into(), "The look".into()));
        assert!(parse_milestones("v1").is_err());
        assert!(parse_milestones("--output=x caption").is_err());
    }

    #[test]
    fn every_shot_has_its_own_inputs() {
        let graph = filter(2, WIDE);
        assert!(graph.contains("[0:v]") && graph.contains("[1:v]"));
        assert!(graph.contains("[2:v]") && graph.contains("[3:v]"));
        assert!(graph.ends_with("[v0][0:a][v1][2:a]concat=n=2:v=1:a=1[v][a]"));
    }
}

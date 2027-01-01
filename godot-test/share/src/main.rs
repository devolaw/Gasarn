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
/// Seconds of each milestone, and of each big moment, in the making-of video.
const SHOT_SECONDS: f32 = 2.5;
/// How long before a big moment its shot starts, so that people see it coming.
const LEAD_SECONDS: f32 = 0.9;
/// Big moments shown at the end of the making-of video.
const HIGHLIGHTS: usize = 3;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// One piece of a video: a part of a clip with a caption over it.
struct Shot {
    clip: PathBuf,
    caption: PathBuf,
    start: f32,
    /// None plays the clip to its end.
    seconds: Option<f32>,
}

/// Something worth showing, which the game printed while it played itself.
#[derive(Clone, Debug, PartialEq)]
struct Moment {
    second: f32,
    score: u32,
    text: String,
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

    let mut steps = Vec::new();
    let mut last = None;
    for (i, (version, caption)) in milestones.iter().enumerate() {
        println!("Filming {version}: {caption}");
        let dir = work.join(i.to_string());
        let (clip, moments) = film(Path::new(game), version, godot, &dir)?;
        let picture = dir.join("caption.png");
        draw_caption(caption, godot, &picture)?;
        // Every milestone starts at second 0, so a demo that always opens in the same place shows
        // that place changing from cut to cut.
        steps.push(Shot {
            clip: clip.clone(),
            caption: picture,
            start: 0.0,
            seconds: Some(SHOT_SECONDS),
        });
        last = Some((clip, moments));
    }
    let (clip, moments) = last.ok_or("the milestones file is empty")?;
    let best = best_moments(&moments);
    if best.is_empty() {
        println!("The last version printed no MOMENT lines, so the video has no highlights.");
    }

    let mut highlights = Vec::new();
    for (i, moment) in best.iter().enumerate() {
        println!("Highlight at {:.1} s: {}", moment.second, moment.text);
        let picture = work.join(format!("moment-{i}.png"));
        draw_caption(&moment.text, godot, &picture)?;
        highlights.push(Shot {
            clip: clip.clone(),
            caption: picture,
            start: shot_start(moment),
            seconds: Some(SHOT_SECONDS),
        });
    }
    // The best moment opens the video, because people decide in the first seconds if they stay.
    let top = (0..best.len()).max_by_key(|&i| best[i].score);
    let hook = top.map(|i| &highlights[i]);
    let making_of: Vec<&Shot> = hook.into_iter().chain(&steps).chain(&highlights).collect();

    let blank = work.join("blank.png");
    draw_caption(" ", godot, &blank)?;
    let demo = Shot {
        clip: clip.clone(),
        caption: blank,
        start: 0.0,
        seconds: None,
    };
    for (shape, filter) in [("wide", WIDE), ("tall", TALL)] {
        join(
            &making_of,
            filter,
            &out.join(format!("making-of-{shape}.mp4")),
        )?;
        join(&[&demo], filter, &out.join(format!("demo-{shape}.mp4")))?;
    }
    // Without moments, the cover is the start of the demo.
    let cover = top.map_or(0.0, |i| best[i].second + 0.2);
    run(Command::new("ffmpeg")
        .args(["-v", "error", "-ss", &cover.to_string(), "-i"])
        .arg(&clip)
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

/// Reads the lines `MOMENT <second> <score from 0 to 100> <what happened>`.
fn parse_moments(output: &str) -> Vec<Moment> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.trim().strip_prefix("MOMENT ")?.splitn(3, ' ');
            Some(Moment {
                second: parts.next()?.parse().ok()?,
                score: parts.next()?.parse().ok()?,
                text: parts.next()?.to_string(),
            })
        })
        .collect()
}

/// The moments with the highest scores whose shots don't overlap, in the order they happened.
fn best_moments(moments: &[Moment]) -> Vec<Moment> {
    let mut by_score = moments.to_vec();
    by_score.sort_by_key(|moment| std::cmp::Reverse(moment.score));
    let mut best: Vec<Moment> = Vec::new();
    for moment in by_score {
        let overlaps =
            |other: &Moment| (shot_start(&moment) - shot_start(other)).abs() < SHOT_SECONDS;
        if best.len() < HIGHLIGHTS && !best.iter().any(overlaps) {
            best.push(moment);
        }
    }
    best.sort_by(|a, b| a.second.total_cmp(&b.second));
    best
}

fn shot_start(moment: &Moment) -> f32 {
    (moment.second - LEAD_SECONDS).max(0.0)
}

/// Copies one old version out of git, lets it play its demo, and records picture and sound.
fn film(game: &Path, version: &str, godot: &str, dir: &Path) -> Result<(PathBuf, Vec<Moment>)> {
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
    full_hd(&copy)?;
    run(Command::new(godot)
        .args(["--headless", "--path"])
        .arg(&copy)
        .arg("--import"))?;

    let clip = dir.join("clip.avi");
    // --quit-after counts frames. It stops a game whose demo never ends.
    let max_frames = (FPS.parse::<u32>()? * MAX_CLIP_SECONDS.parse::<u32>()?).to_string();
    let output = run(windowed(godot)
        .arg("--path")
        .arg(&copy)
        .args(["--fixed-fps", FPS, "--quit-after", &max_frames])
        .arg("--write-movie")
        .arg(&clip)
        .args(["--", "--demo"]))?;

    if !clip.exists() {
        return Err(format!("Godot did not write {}", clip.display()).into());
    }
    Ok((clip, parse_moments(&output)))
}

/// Makes the copied game record at 1920x1080. Godot records at the size in the game's settings and
/// ignores `--resolution`, so a game made for a small window would give a small, blurry video.
fn full_hd(copy: &Path) -> Result<()> {
    let file = copy.join("override.cfg");
    let mut settings = fs::read_to_string(&file).unwrap_or_default();
    settings += "\n[display]\nwindow/size/window_width_override=1920\n\
                 window/size/window_height_override=1080\n";
    // Without a stretch mode, menus and 2D games would stay small in a corner.
    if !fs::read_to_string(copy.join("project.godot"))?.contains("window/stretch/mode") {
        settings += "window/stretch/mode=\"canvas_items\"\n";
    }
    Ok(fs::write(file, settings)?)
}

fn draw_caption(text: &str, godot: &str, picture: &Path) -> Result<()> {
    let caption_game = Path::new(env!("CARGO_MANIFEST_DIR")).join("caption");
    run(windowed(godot)
        .arg("--path")
        .arg(caption_game)
        .arg("--")
        .arg(text)
        .arg(picture))?;
    if !picture.exists() {
        return Err(format!("Godot did not write {}", picture.display()).into());
    }
    Ok(())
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
    command.args(["--audio-driver", "Dummy"]);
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

fn join(shots: &[&Shot], shape: &str, out: &Path) -> Result<()> {
    let mut command = Command::new("ffmpeg");
    command.args(["-v", "error"]);
    for shot in shots {
        command.args(["-ss", &shot.start.to_string()]);
        if let Some(seconds) = shot.seconds {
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
        .arg(out))?;
    Ok(())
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

/// Runs a command and returns everything it printed.
fn run(command: &mut Command) -> Result<String> {
    let output = command.stdin(Stdio::null()).output()?;
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    // Godot can exit with 0 after a script error.
    if !output.status.success() || text.contains("SCRIPT ERROR") {
        return Err(format!("{command:?} failed ({}):\n{text}", output.status).into());
    }
    Ok(text)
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
    fn picks_the_best_moments_that_do_not_overlap() {
        let moments = parse_moments(
            "Godot\nMOMENT 2.50 45 5 down\nMOMENT 6.80 55 15 down\nMOMENT 7.00 95 big blast\n\
             MOMENT 9.50 88 the boss\nMOMENT bad line\n",
        );
        assert_eq!(moments.len(), 4);
        let best: Vec<String> = best_moments(&moments).into_iter().map(|m| m.text).collect();
        assert_eq!(best, ["5 down", "big blast", "the boss"]);
        assert!(best_moments(&[]).is_empty());
    }

    #[test]
    fn every_shot_has_its_own_inputs() {
        let graph = filter(2, WIDE);
        assert!(graph.contains("[0:v]") && graph.contains("[1:v]"));
        assert!(graph.contains("[2:v]") && graph.contains("[3:v]"));
        assert!(graph.ends_with("[v0][0:a][v1][2:a]concat=n=2:v=1:a=1[v][a]"));
    }
}

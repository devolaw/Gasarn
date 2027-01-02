//! Makes videos to share from a finished or growing game.
//!
//! The game's git history is the camera roll: each milestone is a saved version, and the game can
//! play itself with `--demo`. So any old version can be filmed later, and nothing has to be recorded
//! while the AI works. This never posts anything.
//!
//! A game can do better and show its own making with `--making-of`: one unbroken shot of the same play,
//! in which the first sketch grows into the finished game (see studio/kit/making_of.gd). It says so with
//! `making_of=true` in project.godot. For other games the milestones are joined with soft changes.
//!
//! The video opens with the user's own prompt, which the game keeps in design/prompt.txt.
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const USAGE: &str =
    "usage: share <game folder> <milestones file> <new output folder> <godot program>
Each line of the milestones file is: <git version> <caption>";
const FPS: u32 = 30;
const MAX_CLIP_SECONDS: u32 = 60;
/// Seconds of each milestone, and of each big moment, when a game has no `--making-of`.
const SHOT_SECONDS: f32 = 3.0;
/// Seconds of the soft change between two shots.
const BLEND_SECONDS: f32 = 0.6;
/// How long before a big moment its shot starts, so that people see it coming.
const LEAD_SECONDS: f32 = 1.2;
/// Big moments shown at the end of the making-of video.
const HIGHLIGHTS: usize = 3;
/// Seconds that a title stays on the screen.
const TITLE_SECONDS: f32 = 2.4;
/// Seconds that the name of the game stays at the end.
const NAME_SECONDS: f32 = 2.0;
const PROMPT_FILE: &str = "design/prompt.txt";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// A part of a clip.
struct Shot {
    clip: PathBuf,
    start: f32,
}

/// Something worth showing, which the game printed while it played itself.
#[derive(Clone, Debug, PartialEq)]
struct Moment {
    second: f32,
    score: u32,
    text: String,
}

/// What Godot recorded, and what the game printed meanwhile.
struct Take {
    clip: PathBuf,
    seconds: f32,
    /// The second at which the picture starts to change into each milestone, counted from 1.
    looks: Vec<(f32, usize)>,
    moments: Vec<Moment>,
}

/// Words on the screen. Step 0 has no step line above the words.
#[derive(Debug, Default, PartialEq)]
struct Title {
    start: f32,
    end: f32,
    text: String,
    step: usize,
    /// The user's first words, which are typed into a box.
    prompt: bool,
}

/// What the video says apart from the milestones and the moments.
#[derive(Default)]
struct Words {
    prompt: String,
    name: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Wide,
    Tall,
}

impl Shape {
    fn name(self) -> &'static str {
        if self == Shape::Wide { "wide" } else { "tall" }
    }

    fn size(self) -> (u32, u32) {
        if self == Shape::Wide {
            (1920, 1080)
        } else {
            (1080, 1920)
        }
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [game, milestones, out, godot] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let milestones = parse_milestones(&fs::read_to_string(milestones)?)?;
    let (last, _) = milestones.last().ok_or("the milestones file is empty")?;
    fs::create_dir(out)?; // Fails if it exists, so earlier videos are never replaced.
    let out = fs::canonicalize(out)?;
    let work = out.join("work");
    fs::create_dir(&work)?;
    run(Command::new(godot)
        .args(["--headless", "--path"])
        .arg(caption_project())
        .arg("--import"))?;

    let newest = unpack(Path::new(game), last, godot, &work.join("newest"))?;
    let settings = fs::read_to_string(newest.join("project.godot"))?;
    let prompt = fs::read_to_string(newest.join(PROMPT_FILE)).unwrap_or_default();
    if prompt.trim().is_empty() {
        println!("There is no {PROMPT_FILE}, so the video can't show the user's prompt.");
    }
    let words = Words {
        prompt: prompt.split_whitespace().collect::<Vec<_>>().join(" "),
        name: game_name(&settings),
    };
    let on_top = has_setting(&settings, "titles_on_top=true");
    let captions: Vec<&str> = milestones.iter().map(|(_, text)| text.as_str()).collect();
    let mut demo = None;
    if has_setting(&settings, "making_of=true") {
        for shape in [Shape::Wide, Shape::Tall] {
            println!("Filming the making-of in one shot ({})", shape.name());
            let clip = work.join(format!("making-of-{}.avi", shape.name()));
            let take = film(&newest, shape, "--making-of", godot, &clip)?;
            let titles = one_shot_titles(&words, &captions, &take);
            let video = out.join(format!("making-of-{}.mp4", shape.name()));
            finish(
                &take.clip,
                (shape, on_top),
                &titles,
                captions.len(),
                godot,
                &work,
                &video,
            )?;
        }
    } else {
        let mut steps = Vec::new();
        for (i, (version, caption)) in milestones.iter().enumerate() {
            println!("Filming {version}: {caption}");
            let copy = unpack(Path::new(game), version, godot, &work.join(i.to_string()))?;
            let clip = work.join(format!("step-{i}.avi"));
            steps.push(film(&copy, Shape::Wide, "--demo", godot, &clip)?);
        }
        let (shots, titles) = joined_titles(&words, &steps, &captions);
        let joined = work.join("joined.mkv");
        join(&shots, &joined)?;
        for shape in [Shape::Wide, Shape::Tall] {
            let video = out.join(format!("making-of-{}.mp4", shape.name()));
            finish(
                &joined,
                (shape, on_top),
                &titles,
                captions.len(),
                godot,
                &work,
                &video,
            )?;
        }
        demo = steps.pop();
    }

    println!("Filming the demo");
    let demo = match demo {
        Some(take) => take,
        None => film(
            &newest,
            Shape::Wide,
            "--demo",
            godot,
            &work.join("demo.avi"),
        )?,
    };
    if demo.moments.is_empty() {
        println!("The demo printed no MOMENT lines, so the videos can't show its best moments.");
    }
    let titles: Vec<Title> = best_moments(&demo.moments)
        .iter()
        .map(moment_title)
        .collect();
    for shape in [Shape::Wide, Shape::Tall] {
        let video = out.join(format!("demo-{}.mp4", shape.name()));
        finish(
            &demo.clip,
            (shape, on_top),
            &titles,
            0,
            godot,
            &work,
            &video,
        )?;
    }
    // Without moments, the cover is the start of the demo.
    let best = demo.moments.iter().max_by_key(|moment| moment.score);
    let cover = best.map_or(0.0, |moment| moment.second + 0.2);
    run(Command::new("ffmpeg")
        .args(["-v", "error", "-ss", &cover.to_string(), "-i"])
        .arg(&demo.clip)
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

/// Reads the lines `LOOK <second> <number of the milestone>`.
fn parse_looks(output: &str) -> Vec<(f32, usize)> {
    output
        .lines()
        .filter_map(|line| {
            let (second, step) = line.trim().strip_prefix("LOOK ")?.split_once(' ')?;
            Some((second.parse().ok()?, step.parse().ok()?))
        })
        .collect()
}

fn has_setting(settings: &str, wanted: &str) -> bool {
    settings.lines().any(|line| line.trim() == wanted)
}

fn game_name(settings: &str) -> String {
    settings
        .lines()
        .find_map(|line| line.trim().strip_prefix("config/name="))
        .unwrap_or_default()
        .trim_matches('"')
        .to_string()
}

/// The moments with the highest scores whose shots don't overlap, in the order they happened.
fn best_moments(moments: &[Moment]) -> Vec<Moment> {
    let mut by_score = moments.to_vec();
    by_score.sort_by_key(|moment| std::cmp::Reverse(moment.score));
    let mut best: Vec<Moment> = Vec::new();
    for moment in by_score {
        let overlaps = |other: &Moment| (moment.second - other.second).abs() < SHOT_SECONDS - 1.0;
        if best.len() < HIGHLIGHTS && !best.iter().any(overlaps) {
            best.push(moment);
        }
    }
    best.sort_by(|a, b| a.second.total_cmp(&b.second));
    best
}

fn moment_title(moment: &Moment) -> Title {
    Title {
        start: moment.second,
        end: moment.second + TITLE_SECONDS - 0.4,
        text: moment.text.clone(),
        ..Title::default()
    }
}

/// The prompt, or the name of the game when there is no prompt.
fn opening(words: &Words, end: f32) -> Title {
    let prompt = !words.prompt.is_empty();
    Title {
        end,
        text: if prompt { &words.prompt } else { &words.name }.clone(),
        prompt,
        ..Title::default()
    }
}

fn closing(words: &Words, end: f32) -> Title {
    Title {
        start: (end - NAME_SECONDS).max(0.0),
        end,
        text: words.name.clone(),
        ..Title::default()
    }
}

/// The prompt, each milestone when the picture changes into it, the moments, and the name of the game.
fn one_shot_titles(words: &Words, captions: &[&str], take: &Take) -> Vec<Title> {
    let mut titles = Vec::new();
    if let Some((first, _)) = take.looks.first() {
        titles.push(opening(words, *first));
    }
    for (second, step) in &take.looks {
        if let Some(text) = step.checked_sub(1).and_then(|i| captions.get(i)) {
            titles.push(Title {
                start: *second,
                end: second + TITLE_SECONDS,
                text: text.to_string(),
                step: *step,
                ..Title::default()
            });
        }
    }
    titles.extend(best_moments(&take.moments).iter().map(moment_title));
    titles.push(closing(words, take.seconds));
    end_before_next(&mut titles);
    titles
}

/// The best moment, then every milestone, then the highlights. Each milestone goes on at the second
/// where the one before it stopped, so that the same scene seems to change.
fn joined_titles(words: &Words, steps: &[Take], captions: &[&str]) -> (Vec<Shot>, Vec<Title>) {
    let Some(newest) = steps.last() else {
        return (Vec::new(), Vec::new());
    };
    let best = best_moments(&newest.moments);
    let length = SHOT_SECONDS - BLEND_SECONDS;
    let mut shots = Vec::new();
    let mut titles = Vec::new();
    let show = |moment: &Moment, shots: &mut Vec<Shot>, titles: &mut Vec<Title>| {
        let start = (moment.second - LEAD_SECONDS).max(0.0);
        let at = shots.len() as f32 * length + moment.second - start;
        titles.push(Title {
            start: at,
            end: at + SHOT_SECONDS - LEAD_SECONDS,
            text: moment.text.clone(),
            ..Title::default()
        });
        shots.push(Shot {
            clip: newest.clip.clone(),
            start,
        });
    };
    // The prompt lies over the best moment of the finished game.
    let top = best.iter().max_by_key(|moment| moment.score);
    shots.push(Shot {
        clip: newest.clip.clone(),
        start: top.map_or(0.0, |moment| (moment.second - LEAD_SECONDS).max(0.0)),
    });
    titles.push(opening(words, SHOT_SECONDS - BLEND_SECONDS / 2.0));
    for (i, (take, text)) in steps.iter().zip(captions).enumerate() {
        let at = shots.len() as f32 * length;
        titles.push(Title {
            start: at + BLEND_SECONDS / 2.0,
            end: at + SHOT_SECONDS,
            text: text.to_string(),
            step: i + 1,
            ..Title::default()
        });
        shots.push(Shot {
            clip: take.clip.clone(),
            // A short demo shows its end again.
            start: (i as f32 * length).min((take.seconds - SHOT_SECONDS).max(0.0)),
        });
    }
    for moment in &best {
        show(moment, &mut shots, &mut titles);
    }
    let end = shots.len() as f32 * length + BLEND_SECONDS;
    if best.is_empty() {
        titles.push(closing(words, end));
    }
    end_before_next(&mut titles);
    (shots, titles)
}

fn end_before_next(titles: &mut [Title]) {
    titles.sort_by(|a, b| a.start.total_cmp(&b.start));
    for i in 1..titles.len() {
        titles[i - 1].end = titles[i - 1].end.min(titles[i].start);
    }
}

/// Copies one old version out of git and gets it ready for Godot.
fn unpack(game: &Path, version: &str, godot: &str, dir: &Path) -> Result<PathBuf> {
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
    Ok(copy)
}

/// Lets a copied game play by itself, and records picture and sound.
fn film(copy: &Path, shape: Shape, mode: &str, godot: &str, clip: &Path) -> Result<Take> {
    full_size(copy, shape)?;
    // --quit-after counts frames. It stops a game whose demo never ends.
    let output = run(windowed(godot)
        .arg("--path")
        .arg(copy)
        .args(["--fixed-fps", &FPS.to_string()])
        .args(["--quit-after", &(FPS * MAX_CLIP_SECONDS).to_string()])
        .arg("--write-movie")
        .arg(clip)
        .args(["--", mode]))?;
    if !clip.exists() {
        return Err(format!("Godot did not write {}", clip.display()).into());
    }
    let seconds = run(Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration"])
        .args(["-of", "csv=p=0"])
        .arg(clip))?;
    Ok(Take {
        clip: clip.to_path_buf(),
        seconds: seconds.trim().parse()?,
        looks: parse_looks(&output),
        moments: parse_moments(&output),
    })
}

/// Makes the copied game record in full size. Godot records at the size in the game's settings and
/// ignores `--resolution`, so a game made for a small window would give a small, blurry video.
fn full_size(copy: &Path, shape: Shape) -> Result<()> {
    let file = copy.join("override.cfg");
    let original = copy.join("override.cfg.original");
    if !original.exists() {
        fs::write(&original, fs::read(&file).unwrap_or_default())?;
    }
    let (width, height) = shape.size();
    let mut settings = fs::read_to_string(&original)?;
    settings += &format!(
        "\n[display]\nwindow/size/window_width_override={width}\n\
         window/size/window_height_override={height}\n"
    );
    // Without a stretch mode, menus and 2D games would stay small in a corner.
    if !fs::read_to_string(copy.join("project.godot"))?.contains("window/stretch/mode") {
        settings += "window/stretch/mode=\"canvas_items\"\n";
    }
    if shape == Shape::Tall {
        settings += "window/stretch/aspect=\"expand\"\n"; // No black bars.
    }
    Ok(fs::write(file, settings)?)
}

fn caption_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("caption")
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

/// Joins shots with soft changes. Each one lasts SHOT_SECONDS.
fn join(shots: &[Shot], out: &Path) -> Result<()> {
    let mut command = Command::new("ffmpeg");
    command.args(["-v", "error"]);
    for shot in shots {
        command
            .args(["-ss", &shot.start.to_string()])
            .args(["-t", &SHOT_SECONDS.to_string(), "-i"])
            .arg(&shot.clip);
    }
    run(command
        .args(["-filter_complex", &blend(shots.len())])
        .args(["-map", "[v]", "-map", "[a]"])
        .args(["-c:v", "libx264", "-crf", "12", "-c:a", "pcm_s16le"])
        .arg(out))?;
    Ok(())
}

fn blend(shots: usize) -> String {
    let mut graph = String::new();
    for i in 0..shots {
        // A demo can be shorter than its shot, so the last picture stays and the sound goes quiet.
        graph += &format!(
            "[{i}:v]scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:-1:-1,setsar=1,\
             tpad=stop_mode=clone:stop_duration={SHOT_SECONDS},trim=duration={SHOT_SECONDS},\
             setpts=PTS-STARTPTS,fps={FPS},format=yuv420p[v{i}];\
             [{i}:a]apad,atrim=duration={SHOT_SECONDS},asetpts=PTS-STARTPTS[a{i}];"
        );
    }
    let (mut video, mut audio) = ("v0".to_string(), "a0".to_string());
    for i in 1..shots {
        let offset = i as f32 * (SHOT_SECONDS - BLEND_SECONDS);
        graph += &format!(
            "[{video}][v{i}]xfade=transition=fade:duration={BLEND_SECONDS}:offset={offset}[vv{i}];\
             [{audio}][a{i}]acrossfade=d={BLEND_SECONDS}[aa{i}];"
        );
        (video, audio) = (format!("vv{i}"), format!("aa{i}"));
    }
    graph + &format!("[{video}]null[v];[{audio}]anull[a]")
}

/// Puts the titles on a clip and saves the finished video.
fn finish(
    clip: &Path,
    (shape, on_top): (Shape, bool),
    titles: &[Title],
    steps: usize,
    godot: &str,
    work: &Path,
    video: &Path,
) -> Result<()> {
    let end = titles
        .iter()
        .fold(0.1, |end: f32, title| end.max(title.end));
    let pictures = work.join("titles");
    if pictures.exists() {
        fs::remove_dir_all(&pictures)?;
    }
    fs::create_dir(&pictures)?;
    let spec = work.join("titles.json");
    fs::write(&spec, titles_json(titles, steps, (shape, on_top), end))?;
    let frames = (end * FPS as f32).ceil() as u32;
    run(windowed(godot)
        .arg("--path")
        .arg(caption_project())
        .args(["--quit-after", &(frames + 100).to_string(), "--"])
        .arg(&spec)
        .arg(&pictures))?;
    if !pictures.join(format!("{:05}.png", frames - 1)).exists() {
        return Err("Godot did not draw all the titles".into());
    }
    let (width, height) = shape.size();
    // A tall video of a wide clip shows the whole picture on a blurred copy of itself.
    let graph = format!(
        "[0:v]split[a][b];[a]scale={width}:{height}:force_original_aspect_ratio=increase,\
         crop={width}:{height},boxblur=30,eq=brightness=-0.15[back];\
         [b]scale={width}:{height}:force_original_aspect_ratio=decrease[front];\
         [back][front]overlay=(W-w)/2:(H-h)/2,setsar=1[game];\
         [game][1:v]overlay=0:0:eof_action=pass,format=yuv420p[v]"
    );
    run(Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(clip)
        .args(["-framerate", &FPS.to_string(), "-i"])
        .arg(pictures.join("%05d.png"))
        .args(["-filter_complex", &graph, "-map", "[v]", "-map", "0:a"])
        .args([
            "-c:v", "libx264", "-crf", "19", "-c:a", "aac", "-b:a", "192k",
        ])
        .args(["-movflags", "+faststart"])
        .arg(video))?;
    Ok(())
}

fn titles_json(
    titles: &[Title],
    steps: usize,
    (shape, on_top): (Shape, bool),
    seconds: f32,
) -> String {
    let (place, size) = match (shape, on_top) {
        (Shape::Tall, _) => ("center", 168),
        (Shape::Wide, true) => ("top", 140),
        (Shape::Wide, false) => ("bottom", 140),
    };
    let (width, height) = shape.size();
    let titles: Vec<String> = titles
        .iter()
        .map(|title| {
            format!(
                r#"{{"start":{},"end":{},"text":"{}","step":{},"steps":{steps},"prompt":{}}}"#,
                title.start,
                title.end,
                escape(&title.text),
                title.step,
                title.prompt
            )
        })
        .collect();
    format!(
        r#"{{"width":{width},"height":{height},"seconds":{seconds},"fps":{FPS},"place":"{place}","size":{size},"titles":[{}]}}"#,
        titles.join(",")
    )
}

fn escape(text: &str) -> String {
    text.chars()
        .filter(|letter| !letter.is_control())
        .flat_map(|letter| {
            let slash = matches!(letter, '"' | '\\').then_some('\\');
            slash.into_iter().chain([letter])
        })
        .collect()
}

/// Runs a command and returns everything it printed.
fn run(command: &mut Command) -> Result<String> {
    let output = command.stdin(Stdio::null()).output()?;
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text).into_owned();
    // Godot can exit with 0 after an error in a script or a shader.
    if !output.status.success() || text.contains("SCRIPT ERROR") || text.contains("SHADER ERROR") {
        return Err(format!("{command:?} failed ({}):\n{text}", output.status).into());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRINTED: &str = "Godot\nLOOK 1.5 1\nLOOK 4.3 2\nLOOK bad\nMOMENT 2.50 45 5 down\n\
        MOMENT 6.80 55 15 down\nMOMENT 7.00 95 big blast\nMOMENT 9.50 88 the boss\nMOMENT bad line\n";

    fn take() -> Take {
        Take {
            clip: "a.avi".into(),
            seconds: 12.0,
            looks: parse_looks(PRINTED),
            moments: parse_moments(PRINTED),
        }
    }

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
        assert_eq!(take().moments.len(), 4);
        let best: Vec<String> = best_moments(&take().moments)
            .into_iter()
            .map(|moment| moment.text)
            .collect();
        assert_eq!(best, ["5 down", "big blast", "the boss"]);
        assert!(best_moments(&[]).is_empty());
    }

    #[test]
    fn one_shot_names_each_change_when_it_starts() {
        let mut take = take();
        take.moments.remove(0);
        let words = Words {
            prompt: "Make a game".into(),
            name: "Last Torch".into(),
        };
        let titles = one_shot_titles(&words, &["Boxes", "People"], &take);
        assert!(titles[0].prompt);
        let shown: Vec<(f32, &str, usize)> = titles
            .iter()
            .map(|title| (title.start, title.text.as_str(), title.step))
            .collect();
        assert_eq!(shown[0], (0.0, "Make a game", 0));
        assert_eq!(shown[1], (1.5, "Boxes", 1));
        assert_eq!(shown[2], (4.3, "People", 2));
        assert_eq!(shown.last(), Some(&(10.0, "Last Torch", 0)));
        assert!(titles.windows(2).all(|pair| pair[0].end <= pair[1].start));
    }

    #[test]
    fn joined_milestones_continue_at_the_same_second() {
        let (shots, titles) = joined_titles(
            &Words::default(),
            &[take(), take(), take()],
            &["a", "b", "c"],
        );
        assert_eq!(shots.len(), 1 + 3 + 3);
        let length = SHOT_SECONDS - BLEND_SECONDS;
        assert_eq!(
            [shots[1].start, shots[2].start, shots[3].start],
            [0.0, length, 2.0 * length]
        );
        assert!(titles.windows(2).all(|pair| pair[0].end <= pair[1].start));
        assert!(joined_titles(&Words::default(), &[], &[]).0.is_empty());

        let mut short = take();
        short.seconds = 1.0;
        let (shots, _) = joined_titles(&Words::default(), &[take(), short], &["a", "b"]);
        assert_eq!(shots[2].start, 0.0);
    }

    #[test]
    fn quotes_in_a_caption_stay_valid() {
        assert_eq!(escape("Say \"hi\" \\ \n"), r#"Say \"hi\" \\ "#);
    }
}

//! Makes all sounds and the music of Tidebreakers from numbers. No recording comes from anywhere.
//!   tune <output folder>
mod effects;
mod music;
mod wave;

use crate::wave::Sound;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let out = std::env::args()
        .nth(1)
        .expect("usage: tune <output folder>");
    let out = Path::new(&out);
    std::fs::create_dir_all(out)?;
    let save = |name: &str, sound: Sound, ears| sound.save(&out.join(format!("{name}.wav")), ears);
    for k in 0..3 {
        save(&format!("rifle{k}"), effects::rifle(k), false)?;
        save(&format!("zap{k}"), effects::zap(k), false)?;
        save(&format!("weak{k}"), effects::weak(k), false)?;
        save(&format!("shield{k}"), effects::shield(k), false)?;
        save(&format!("blast{k}"), effects::blast(k, 1.0), false)?;
    }
    for (name, sound) in [
        ("mortar", effects::mortar()),
        ("burst", effects::blast(7, 2.2)),
        ("tear", effects::tear()),
        ("bolt", effects::bolt()),
        ("warn", effects::warn()),
        ("stomp", effects::stomp()),
        ("swap", effects::swap()),
        ("reload", effects::reload()),
        ("ready", effects::ready()),
        ("charge", effects::charge()),
        ("ray", effects::ray()),
        ("hurt", effects::hurt()),
        ("won", effects::ending(true)),
        ("lost", effects::ending(false)),
    ] {
        save(name, sound, false)?;
    }
    save("rain", effects::rain(16.0), true)?;
    let layers: Vec<Sound> = std::thread::scope(|all| {
        [music::calm, music::drive, music::lead]
            .map(|make| all.spawn(make))
            .into_iter()
            .map(|one| one.join().expect("a layer could not be made"))
            .collect()
    });
    for (name, layer) in ["calm", "drive", "lead"].iter().zip(layers) {
        save(
            &format!("music_{name}"),
            layer.clear(1.3).finish(1.25, 0.8),
            true,
        )?;
    }
    println!("{}: all sounds are made", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jump(sound: &Sound) -> f32 {
        (sound.left[0] - sound.left[sound.left.len() - 1]).abs()
    }

    #[test]
    fn loops_have_no_click_at_their_seam() {
        for sound in [music::calm(), music::drive(), effects::rain(4.0)] {
            let high = sound.left.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(jump(&sound) < high * 0.35, "{} of {high}", jump(&sound));
        }
    }

    #[test]
    fn short_sounds_end_in_silence() {
        for sound in [effects::rifle(0), effects::blast(0, 1.0), effects::ray()] {
            let n = sound.left.len();
            let end = sound.left[n - 400..]
                .iter()
                .fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(end < 0.03, "{end}");
        }
    }
}

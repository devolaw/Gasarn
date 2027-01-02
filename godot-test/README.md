# Godot test

We test the Gasarn studio process on Godot before we build our own engine.

| Path | What it is |
| --- | --- |
| [studio/](studio/STUDIO.md) | The process that the AI follows, and the know-how for each type of game |
| [TEST_PLAN.md](TEST_PLAN.md) | How we compare games made with and without it |
| [briefs/](briefs) | The game descriptions |
| [judging/](judging/checklists.md) | What the judges look for. The building AI never sees it |
| [trial/](trial/src/main.rs) | A Rust program that prepares a fair pair of runs |
| [share/](share/src/main.rs) | A Rust program that makes a making-of video, which opens with the user's prompt and shows a first sketch grow into the finished game in one shot, and a demo video. Needs ffmpeg |
| [sculpt/](sculpt/src/main.rs) | A Rust program that makes high quality 3D models from code only: a fighter in a drawn style, her rifle, a machine, a pier and a city |
| [tune/](tune/src/main.rs) | Rust program that makes the sounds and the music of that game from numbers |
| [tidebreakers/](tidebreakers/play/world.gd) | One fight made with those models, to check the quality before the full game. You can play it |
| [check.sh](check.sh) | Shows that Godot can play and take a picture without a window |

## Use it

```bash
./check.sh                      # Linux or macOS. Needs curl and unzip, and on Linux also xvfb-run
cargo test --manifest-path trial/Cargo.toml
./share/sample.sh ember-fox /tmp/share   # or last-torch, or dragon-table. Slow without a graphics card
./tidebreakers/start.sh         # Makes the models, then starts the fight. Needs Rust and a graphics card
cargo run --manifest-path trial/Cargo.toml -- zombie-island /tmp/pair-1 "$(./setup_godot.sh)" 25 opus
```

The last command makes two folders, `blue` and `red`, and prints how to start each run. It does not
start the AI or spend money. Run the printed commands on a computer where Claude Code is signed in.

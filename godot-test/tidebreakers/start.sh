#!/usr/bin/env bash
# Makes the models with the Rust program, if needed, and starts the scene.
#   ./start.sh                     play it: mouse aims, left button shoots, Space ducks, Esc quits
#   ./start.sh --film clip.mp4     record the fixed scene as 1920 x 1080 video (needs ffmpeg)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${2:-clip.mp4}"
[[ "$out" == /* ]] || out="$PWD/$out"
godot="$("$here/../setup_godot.sh" | tail -n 1)"
cd "$here"
if [[ ! -f models/keeper.glb || -n "$(find ../sculpt/src -name '*.rs' -newer models/keeper.glb)" ]]; then
	mkdir -p models
	touch models/.gdignore # The game reads the models itself, so Godot must not import them.
	cargo run --quiet --release --manifest-path ../sculpt/Cargo.toml -- models
fi
# Godot must also hear about new scripts before it can use them.
known=.godot/global_script_class_cache.cfg
if [[ ! -f "$known" || -n "$(find play look -name '*.gd' -newer "$known")" ]]; then
	"$godot" --headless --path . --import
	touch "$known"
fi
if [[ "${1:-}" == "--film" ]]; then
	frames="$(mktemp -d)"
	trap 'rm -rf "$frames"' EXIT
	"$godot" --path . --resolution 1920x1080 --audio-driver Dummy --fixed-fps 60 --write-movie "$frames/f.png" -- --film
	ffmpeg -loglevel error -y -framerate 60 -i "$frames/f%08d.png" -c:v libx264 -crf 16 -preset slow -pix_fmt yuv420p "$out"
	echo "$out"
else
	"$godot" --path . --resolution 1920x1080 -- "$@"
fi

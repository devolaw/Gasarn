#!/usr/bin/env bash
# Makes the models with the Rust program, if needed, and starts the scene.
#   ./start.sh                     play it: mouse aims, left button shoots, Space ducks, 1 2 3 change who you
#                                  lead, Q is the team attack, R starts again, Esc quits
#   ./start.sh --speed             how many pictures per second this computer makes
#   ./start.sh --film clip.mp4     record the fixed scene as 1920 x 1080 video (needs ffmpeg)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${2:-clip.mp4}"
[[ "$out" == /* ]] || out="$PWD/$out"
godot="$("$here/../setup_godot.sh" | tail -n 1)"
cd "$here"
ready=yes
for model in keeper berit ione keeper_far berit_far ione_far rifle mortar lance bellcrab gull shellback pier city; do
	if [[ ! -f "models/$model.glb" || -n "$(find ../sculpt/src -name '*.rs' -newer "models/$model.glb")" ]]; then
		ready=no
	fi
done
if [[ $ready == no ]]; then
	echo "Making the models. This takes some minutes the first time."
	mkdir -p models
	touch models/.gdignore # The game reads the models itself, so Godot must not import them.
	cargo run --quiet --release --manifest-path ../sculpt/Cargo.toml -- models
fi
if [[ ! -f sounds/rain.wav || -n "$(find ../tune/src -name '*.rs' -newer sounds/rain.wav)" ]]; then
	mkdir -p sounds
	touch sounds/.gdignore
	cargo run --quiet --release --manifest-path ../tune/Cargo.toml -- sounds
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
	ffmpeg -loglevel error -y -framerate 60 -i "$frames/f%08d.png" -i "$frames/f.wav" -c:v libx264 -crf 16 -preset slow \
		-pix_fmt yuv420p -c:a aac -b:a 192k -shortest "$out"
	echo "$out"
else
	"$godot" --path . --resolution 1920x1080 -- "$@"
fi

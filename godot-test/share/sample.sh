#!/usr/bin/env bash
# Saves a small staged game in its milestones and makes its share videos.
#   ./sample.sh <last-torch|ember-fox|dragon-table> <new folder>
# JOINED=1 hides that the game can show its own making, to test how other games are filmed.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
sample="$here/samples/$1"
out="$2"
godot="${GODOT:-$("$here/../setup_godot.sh")}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/game"
cp -R "$sample/." "$here"/../studio/kit/*.gd "$work/game"
start="$PWD"
cd "$work/game"
rm -rf .godot
if [ -n "${JOINED:-}" ]; then
  sed -i.old 's/^making_of=true/making_of=false/' project.godot
  rm project.godot.old
fi
git init -q
steps="$(grep -c . design/milestones.txt)"
for step in $(seq "$steps"); do
  sed "s/^const STEP := .*/const STEP := $step/" "$sample/main.gd" > main.gd
  git add -A
  git -c user.name=sample -c user.email=sample@example.com commit -qm "step$step"
  git tag "step$step"
done
cd "$start"
cargo run -q --manifest-path "$here/Cargo.toml" -- "$work/game" "$work/game/design/milestones.txt" "$out" "$godot"

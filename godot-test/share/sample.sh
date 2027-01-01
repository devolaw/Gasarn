#!/usr/bin/env bash
# Saves a small staged game in three milestones and makes its share videos: ./sample.sh <new folder>
# JOINED=1 hides that the game can show its own making, to test how other games are filmed.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
godot="${GODOT:-$("$here/../setup_godot.sh")}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp -r "$here/sample" "$work/game"
cd "$work/game"
if [ -n "${JOINED:-}" ]; then
  sed -i.old 's/^making_of=true/making_of=false/' project.godot
fi
git init -q
commit() {
  sed "s/^const STEP := 3/const STEP := $1/" "$here/sample/main.gd" > main.gd
  git add -- project.godot main.tscn ./*.gd ./*.gdshader
  git -c user.name=sample -c user.email=sample@example.com commit -qm "$2"
  git tag "$2"
}
commit 1 grey; commit 2 characters; commit 3 night
printf 'grey Grey boxes\ncharacters Real characters\nnight Night falls\n' > "$work/milestones.txt"
cd "$OLDPWD"
cargo run -q --manifest-path "$here/Cargo.toml" -- "$work/game" "$work/milestones.txt" "$1" "$godot"

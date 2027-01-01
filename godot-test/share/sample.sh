#!/usr/bin/env bash
# Builds a tiny game with three saved milestones and makes its share videos: ./sample.sh <new folder>
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
godot="${GODOT:-$("$here/../setup_godot.sh")}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp -r "$here/sample" "$work/game"
cd "$work/game"
git init -q
commit() {
  sed "s/^const STAGE := 1/const STAGE := $1/" "$here/sample/main.gd" > main.gd
  git add project.godot main.tscn main.gd
  git -c user.name=sample -c user.email=sample@example.com commit -qm "$2"
  git tag "$2"
}
commit 1 grey; commit 2 look; commit 3 full
printf 'grey Step 1: grey boxes\nlook Step 2: the look\nfull Step 3: night, and a lot more zombies\n' > "$work/milestones.txt"
cd "$OLDPWD"
cargo run -q --manifest-path "$here/Cargo.toml" -- "$work/game" "$work/milestones.txt" "$1" "$godot"

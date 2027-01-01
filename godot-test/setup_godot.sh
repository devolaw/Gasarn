#!/usr/bin/env bash
# Downloads Godot 4.8 for Linux, checks the file, and prints the path to the program.
set -euo pipefail
version=4.8-stable
dir="${GODOT_DIR:-$HOME/.cache/gasarn/godot-$version}"
file="Godot_v${version}_linux.x86_64"
if [ ! -x "$dir/$file" ]; then
  base="https://github.com/godotengine/godot/releases/download/$version"
  mkdir -p "$dir"
  cd "$dir"
  curl -sSfLO "$base/$file.zip"
  curl -sSfLO "$base/SHA512-SUMS.txt"
  grep " $file.zip\$" SHA512-SUMS.txt | sha512sum -c - >&2
  unzip -qo "$file.zip"
  rm "$file.zip"
fi
echo "$dir/$file"

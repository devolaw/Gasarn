#!/usr/bin/env bash
# Downloads Godot 4.8 for Linux or macOS, checks the file, and prints the path to the program.
set -euo pipefail
version=4.8-stable
dir="${GODOT_DIR:-$HOME/.cache/gasarn/godot-$version}"
case "$(uname -s)" in
  Darwin) arch="$(uname -m)"; zip="Godot_v${version}_macos.$arch.zip"; program="Godot.app/Contents/MacOS/Godot" ;;
  Linux) zip="Godot_v${version}_linux.x86_64.zip"; program="Godot_v${version}_linux.x86_64" ;;
  *) echo "Only Linux and macOS are supported" >&2; exit 1 ;;
esac
if [ ! -x "$dir/$program" ]; then
  base="https://github.com/godotengine/godot/releases/download/$version"
  mkdir -p "$dir"
  cd "$dir"
  curl -sSfLO "$base/$zip"
  curl -sSfLO "$base/SHA512-SUMS.txt"
  grep " $zip\$" SHA512-SUMS.txt | shasum -a 512 -c - >&2
  unzip -qo "$zip"
  rm "$zip"
fi
echo "$dir/$program"

#!/usr/bin/env bash
# Proves that Godot can play a scene without a window and take a picture of it.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
godot="${GODOT:-$("$here/setup_godot.sh")}"
out="${1:-$here/out}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
rm -f "$out/room.png"
run() { # Godot can exit with 0 after a script error, so the log is checked too.
  local log="$out/$1.log"; shift
  "$@" >"$log" 2>&1 || { cat "$log"; exit 1; }
  if grep -q "SCRIPT ERROR" "$log" || ! grep -q "CHECK PASSED" "$log"; then cat "$log"; exit 1; fi
  grep "CHECK PASSED" "$log"
}
run play "$godot" --headless --quit-after 600 --path "$here/check" --fixed-fps 60
screen=(); [ "$(uname -s)" = Darwin ] || screen=(xvfb-run -a) # Linux servers have no screen.
run picture ${screen[@]+"${screen[@]}"} "$godot" --quit-after 600 --path "$here/check" --rendering-method gl_compatibility \
  --audio-driver Dummy --fixed-fps 60 -- --picture="$out/room.png"
test -s "$out/room.png" && echo "Picture: $out/room.png"

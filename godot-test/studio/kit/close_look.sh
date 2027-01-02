#!/usr/bin/env bash
# Takes the same strict close pictures of a person each time, so that two versions can be compared.
#   close_look.sh <game folder> <person> <folder for the pictures>
# It makes face.png, hands.png, joints.png and body.png. Each row is one camera, and its four pictures are:
# grey aiming, painted aiming, grey ducking, painted ducking. Needs Godot in $GODOT, and ffmpeg.
set -euo pipefail
game="$(cd "$1" && pwd)"
who="$2"
mkdir -p "$3"
out="$(cd "$3" && pwd)"
godot="${GODOT:-godot}"
views=(
	face_1_front:head/0,0.06,0.62:head/0,0.06,0:26
	face_2_far:head/0.25,0.06,0.58:head/0,0.06,0:24
	face_3_between:head/0.44,0.08,0.46:head/0,0.06,0:26
	face_4_side:head/0.64,0.06,0.05:head/0,0.06,0:26
	hands_1_left:hand.l/0.45,0.10,0.10:hand.l/0,0,0:28
	hands_2_left_below:hand.l/0.20,-0.35,0.20:hand.l/0,0,0:28
	hands_3_right:hand.r/-0.42,0.05,0.10:hand.r/0,0,0:28
	joints_1_elbow_left:forearm.l/0.65,0.05,0.25:forearm.l/0,0,0:30
	joints_2_elbow_right:forearm.r/-0.60,0.05,-0.30:forearm.r/0,0,0:32
	joints_3_shoulder_left:upper_arm.l/0.55,0.15,-0.55:upper_arm.l/0,0,0:32
	joints_4_shoulder_right:upper_arm.r/-0.55,0.15,-0.55:upper_arm.r/0,0,0:32
	joints_5_knee:shin.l/0.8,0.1,0.9:shin.l/0,0,0:34
	body_1_front:0.3,1.0,3.1:0,0.85,0:36
	body_2_side:3.1,1.0,0.2:0,0.85,0:36
	body_3_back:-0.5,1.1,-3.0:0,0.85,0:36
)
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
n=0
for pose in 1 2; do
	for look in clay paint; do
		n=$((n + 1))
		mkdir "$work/$n"
		clay=()
		[[ $look == clay ]] && clay=(CLAY=1)
		# Godot can go on after an error, so its words have to be read.
		env ${clay[@]+"${clay[@]}"} POSE=$pose WHO="$who" "$godot" --path "$game" --resolution "${SIZE:-600x600}" \
			--audio-driver Dummy look/photo.tscn -- "res://models/$who.glb" "$work/$n" "${views[@]}" >"$work/log" 2>&1 || true
		if grep -q "ERROR" "$work/log" || [[ ! -f "$work/$n/body_3_back.png" ]]; then
			grep -A2 "ERROR" "$work/log" || cat "$work/log"
			exit 1
		fi
	done
done
for part in face hands joints body; do
	rows=()
	for picture in "$work/1/${part}"_*.png; do
		name="$(basename "$picture")"
		ffmpeg -loglevel error -y -i "$work/1/$name" -i "$work/2/$name" -i "$work/3/$name" -i "$work/4/$name" \
			-filter_complex hstack=inputs=4 "$work/row_$name"
		rows+=(-i "$work/row_$name")
	done
	ffmpeg -loglevel error -y "${rows[@]}" -filter_complex "vstack=inputs=$((${#rows[@]} / 2))" "$out/$part.png"
	echo "$out/$part.png"
done

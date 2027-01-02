class_name Grip
extends RefCounted
# Closes a hand around any thing. Each finger bends until it touches the surface: when the first bone
# touches, the other two go on, and so on. Nobody has to pose fingers by hand.

const FINGERS := ["index", "middle", "ring", "little", "thumb"]
const THICK := [[0.0077, 0.0070, 0.0062], [0.0079, 0.0072, 0.0064], [0.0076, 0.0068, 0.0060], [0.0067, 0.0060, 0.0053], [0.0100, 0.0088, 0.0074]]
const MOST := [[1.45, 1.75, 1.15], [1.50, 1.75, 1.15], [1.50, 1.75, 1.15], [1.50, 1.70, 1.10], [0.95, 0.75, 1.05]]
const STEPS := 70
const BIG := 200.0 # Godot misses triangles as small as ours, so the test is made larger.

var thing := TriangleMesh.new()
var dir: Vector3 # To the fingertips,
var back: Vector3 # out of the back of the hand,
var thumb: Vector3 # and to the thumb, all in the rest pose of her left hand.


func _init(model: Node3D, hand_way: Vector3) -> void:
	var all := PackedVector3Array()
	for node: Node in model.find_children("*", "MeshInstance3D", true, false):
		for p: Vector3 in node.mesh.get_faces():
			all.append(p * BIG)
	thing.create_from_faces(all)
	dir = hand_way.normalized()
	thumb = (Vector3.BACK - dir * dir.z).normalized()
	back = thumb.cross(dir)


# The turns of the 15 finger bones against the hand. `hand` is where the hand bone is, seen from the
# thing. `x` is 1 for the left hand and -1 for the right one. `limit` says how far a finger may close.
func close(rig: Rig, side: String, x: float, hand: Transform3D, limit: Dictionary) -> Array[Basis]:
	var mirror := Basis.from_scale(Vector3(x, 1, 1))
	var wrist: Vector3 = mirror * rig.rest[rig.ids["hand." + side]].origin
	# From the rest pose of a left hand to the thing.
	var to_thing := hand * Transform3D(mirror, Vector3.ZERO) * Transform3D(Basis(), -wrist)
	var out: Array[Basis] = []
	for f in 5:
		var at: Array[Vector3] = []
		for k in 3:
			at.append(mirror * rig.rest[rig.ids["%s_%d.%s" % [FINGERS[f], k + 1, side]]].origin)
		at.append(at[2] + (at[2] - at[1]).normalized() * 0.019)
		var most: Array = limit.get(FINGERS[f], MOST[f])
		var angles := [0.0, 0.0, 0.0]
		var free := 0 # Bones before this one already touch.
		for i in STEPS:
			var wish := angles.duplicate()
			for k in range(free, 3):
				wish[k] = most[k] * float(i + 1) / STEPS
			var touched := _touches(at, f, wish, to_thing)
			if touched < 0:
				angles = wish
				continue
			# The bone that touches stays, with all before it.
			while free <= touched and free < 3:
				free += 1
			if free >= 3:
				break
		var so_far := Basis()
		for k in 3:
			so_far = so_far * _bend(at, f, k, angles[k])
			out.append(mirror * so_far * mirror)
	return out


func _bend(at: Array[Vector3], f: int, k: int, angle: float) -> Basis:
	var way := (at[k + 1] - at[k]).normalized()
	if f == 4:
		if k == 0: # The thumb first comes around under the palm.
			return Basis(dir, angle)
		var up := (back * 0.62 + thumb * 0.78 - dir * 0.10).normalized()
		return Basis(way.cross(up).normalized(), -angle)
	var flat := (way - back * way.dot(back)).normalized()
	var turned := Basis(flat.cross(back).normalized(), -angle)
	if k == 0: # Closed fingers lie side by side.
		var fan := atan2(flat.dot(thumb), flat.dot(dir))
		return Basis(back, fan * smoothstep(0.0, 0.5, angle)) * turned
	return turned


# The last bone that is in the thing, or -1.
func _touches(at: Array[Vector3], f: int, angles: Array, to_thing: Transform3D) -> int:
	var so_far := Basis()
	var p := at[0]
	var last := -1
	for k in 3:
		so_far = so_far * _bend(at, f, k, angles[k])
		var bone := at[k + 1] - at[k]
		var way := bone.normalized()
		var up := back if f < 4 else (back * 0.62 + thumb * 0.78 - dir * 0.10).normalized()
		up = (up - way * up.dot(way)).normalized()
		var side := way.cross(up)
		var q := p + so_far * bone
		for s: float in [-0.5, 0.0, 0.5]:
			var off: Vector3 = so_far * ((-up * sqrt(1.0 - s * s) + side * s) * float(THICK[f][k]))
			var skip := 0.25 if k == 0 else 0.0 # The palm itself may press on the thing.
			if thing.intersect_segment(to_thing * (p.lerp(q, skip) + off) * BIG, to_thing * (q + off) * BIG):
				last = k
		p = q
	return last


# Sets the finger bones of a hand that already has its place.
static func pose(rig: Rig, side: String, turns: Array[Basis]) -> void:
	var hand := rig.at("hand." + side)
	for f in 5:
		for k in 3:
			var bone := "%s_%d.%s" % [FINGERS[f], k + 1, side]
			rig.place(bone, Transform3D(hand.basis * turns[f * 3 + k], rig.at(bone).origin))

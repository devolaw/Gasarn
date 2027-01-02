class_name Rig
extends RefCounted
# Poses a skeleton by saying where things should be. Arms and legs bend by themselves to reach their
# target, and hair and cloth swing behind the body. No recorded animation is needed.

static var asleep := false # Nothing is drawn now, so the models need not follow.

var skeleton: Skeleton3D
var rest: Array[Transform3D] = []
var now: Array[Transform3D] = []
var parents: PackedInt32Array = []
var set_by_hand: PackedByteArray = []
var ids := {}
var chains: Array[Dictionary] = []


func _init(model: Node3D) -> void:
	skeleton = model.find_children("*", "Skeleton3D", true, false)[0]
	for i in skeleton.get_bone_count():
		ids[skeleton.get_bone_name(i)] = i
		rest.append(skeleton.get_bone_global_rest(i))
		parents.append(skeleton.get_bone_parent(i))
	now = rest.duplicate()
	set_by_hand.resize(rest.size())


func start() -> void:
	set_by_hand.fill(0)


func at(bone: String) -> Transform3D:
	# Where a bone is, when only its parents have moved.
	var i: int = ids[bone]
	return _follow(i)


func _follow(i: int) -> Transform3D:
	if set_by_hand[i] == 1:
		return now[i]
	if parents[i] < 0:
		return rest[i]
	return _follow(parents[i]) * (rest[parents[i]].affine_inverse() * rest[i])


func place(bone: String, where: Transform3D) -> void:
	now[ids[bone]] = where
	set_by_hand[ids[bone]] = 1


func turn(bone: String, by: Basis) -> void:
	var here := at(bone)
	place(bone, Transform3D(here.basis * by, here.origin))


# Bends two bones so that the end of the second one reaches `target`. The joint points to `pole`.
func reach(first: String, second: String, end: Vector3, target: Vector3, pole: Vector3) -> void:
	var a := rest[ids[first]].origin
	var b := rest[ids[second]].origin
	var start_at := at(first).origin
	var l1 := a.distance_to(b)
	var l2 := b.distance_to(end)
	var way := target - start_at
	var far := clampf(way.length(), absf(l1 - l2) + 0.01, (l1 + l2) * 0.999)
	way = way.normalized()
	var along := (l1 * l1 - l2 * l2 + far * far) / (2.0 * far)
	var side := (pole - way * pole.dot(way)).normalized()
	var joint := start_at + way * along + side * sqrt(maxf(l1 * l1 - along * along, 0.0))
	var hand := start_at + way * far
	place(first, Transform3D(_swing(b - a, joint - start_at, pole), start_at))
	place(second, Transform3D(_swing(end - b, hand - joint, pole), joint))


func _swing(from: Vector3, to: Vector3, _pole: Vector3) -> Basis:
	from = from.normalized()
	to = to.normalized()
	var axis := from.cross(to)
	if axis.length() < 0.0001:
		return Basis()
	return Basis(axis.normalized(), from.angle_to(to))


# Helpers that keep joints full. `helper` takes half of the turn between two bones, and moves `out` a
# little as the joint closes, as an elbow or a kneecap does.
func ease(helper: String, first: String, second: String, out := Vector3.ZERO) -> void:
	var a := at(first).basis.get_rotation_quaternion()
	var b := at(second)
	var c := b.basis.get_rotation_quaternion()
	var half := Basis(a.slerp(c, 0.5))
	place(helper, Transform3D(half, b.origin + half * out * sin(a.angle_to(c) * 0.5)))


# The roll of a hand runs along the whole forearm. `way` is the direction of the forearm in the rest pose.
func roll(helper: String, arm: String, hand: String, way: Vector3) -> void:
	var q := (at(arm).basis.inverse() * at(hand).basis).get_rotation_quaternion()
	var angle := 2.0 * atan2(Vector3(q.x, q.y, q.z).dot(way), q.w)
	place(helper, Transform3D(at(arm).basis * Basis(way, wrapf(angle, -PI, PI) * 0.9), at(hand).origin))


# A row of bones that swings: a braid, or a part of a coat. `bend` is the most that one joint may turn.
func add_chain(bones: Array[String], tip: Vector3, stiff: float, heavy: float, bend := PI) -> void:
	var points: Array[Vector3] = []
	for bone in bones:
		points.append(rest[ids[bone]].origin)
	points.append(tip)
	chains.append({"bones": bones, "rest": points, "now": points.duplicate(), "old": points.duplicate(), "stiff": stiff, "heavy": heavy, "bend": bend})


# `body` moves points of the skeleton into the world, so that running and turning swing the chains too.
func swing(delta: float, body: Transform3D, wind: Vector3, push_out: Callable) -> void:
	for chain in chains:
		var bones: Array = chain.bones
		var root := at(bones[0])
		var base := root * rest[ids[bones[0]]].affine_inverse()
		var so_far := body.basis * base.basis # How the part before this one is turned.
		for i in range(chain.rest.size()):
			var wanted: Vector3 = body * (base * chain.rest[i])
			if i == 0:
				chain.now[0] = wanted
				chain.old[0] = wanted
				continue
			var speed: Vector3 = (chain.now[i] - chain.old[i]) * 0.94
			chain.old[i] = chain.now[i]
			var p: Vector3 = chain.now[i] + speed + (Vector3.DOWN * chain.heavy + wind * (0.4 + 0.3 * i)) * delta * delta
			p = p.lerp(wanted, 1.0 - exp(-chain.stiff * delta))
			p = body * push_out.call(body.affine_inverse() * p)
			var long: float = chain.rest[i].distance_to(chain.rest[i - 1])
			var way: Vector3 = (p - chain.now[i - 1]).normalized()
			# A joint that bends too far would push the inner hair through the outer hair.
			var straight: Vector3 = (so_far * (chain.rest[i] - chain.rest[i - 1])).normalized()
			var angle := straight.angle_to(way)
			if angle > chain.bend:
				way = straight.slerp(way, chain.bend / angle).normalized()
				# The limit may have put it back into her, so it has to come out once more.
				var free: Vector3 = body * push_out.call(body.affine_inverse() * (chain.now[i - 1] + way * long))
				way = (free - chain.now[i - 1]).normalized()
			so_far = _swing(straight, way, Vector3.UP) * so_far
			chain.now[i] = chain.now[i - 1] + way * long
		var back := body.affine_inverse()
		for i in range(bones.size()):
			var a: Vector3 = back * chain.now[i]
			var b: Vector3 = back * chain.now[i + 1]
			var was: Vector3 = base.basis * (chain.rest[i + 1] - chain.rest[i])
			place(bones[i], Transform3D(_swing(was, b - a, Vector3.UP) * base.basis, a))


func finish() -> void:
	for i in rest.size():
		now[i] = _follow(i)
	if asleep:
		return
	for i in rest.size():
		var local := now[i] if parents[i] < 0 else now[parents[i]].affine_inverse() * now[i]
		skeleton.set_bone_pose_position(i, local.origin)
		skeleton.set_bone_pose_rotation(i, local.basis.get_rotation_quaternion())

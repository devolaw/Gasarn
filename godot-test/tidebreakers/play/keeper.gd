class_name Keeper
extends Node3D
# One of the three keepers: aims, shoots, ducks and breathes. Everything follows from where she looks.

# What makes each of them different in play. `iris` is above, below, light threads, ring and rim.
const PEOPLE := {
	"keeper": {"name": "MAREN", "role": "Lamp rifle", "weapon": "rifle", "muzzle": Vector3(0, 0.052, 0.80), "size": 1.0,
		"color": Color(1.0, 0.58, 0.12), "rest": 0.17, "power": 1.0, "kick": 1.0, "magazine": 30, "smile": 1.0},
	"berit": {"name": "BERIT", "role": "Harpoon mortar", "weapon": "mortar", "muzzle": Vector3(0, 0.090, 0.68), "size": 1.065,
		"color": Color(0.20, 0.78, 0.60), "rest": 1.05, "power": 7.0, "kick": 2.0, "magazine": 6, "smile": 1.35, "grin": 0.40,
		"iris": [Vector3(0.010, 0.11, 0.075), Vector3(0.05, 0.52, 0.34), Vector3(0.42, 0.95, 0.60), Vector3(0.40, 0.26, 0.05), Vector3(0.006, 0.05, 0.05)]},
	"ione": {"name": "IONE", "role": "Arc lance", "weapon": "lance", "muzzle": Vector3(0, 0.055, 0.90), "size": 0.975,
		"color": Color(0.72, 0.46, 1.0), "rest": 0.62, "power": 2.6, "kick": 0.7, "magazine": 12, "smile": 0.05,
		"iris": [Vector3(0.060, 0.015, 0.20), Vector3(0.36, 0.14, 0.95), Vector3(0.80, 0.55, 1.0), Vector3(0.90, 0.20, 0.55), Vector3(0.035, 0.008, 0.10)]},
}

const WRIST := Vector3(0.400, 0.970, 0.008)
const SHOULDER := Vector3(0.122, 1.392, -0.022)
const ELBOW := Vector3(0.272, 1.170, -0.032)
const TRIGGER := {"index": [0.55, 0.80, 0.45]} # The first finger only lies on the trigger.
const ANKLE := Vector3(0.090, 0.092, -0.022)

var who := "keeper"
var about: Dictionary
var eyes: Array[ShaderMaterial] = [] # Her own eyes and lashes.
var rig: Rig
var bodies: Array[Node3D] = [] # The full model, and a light one for when she stands beside the player.
var face: MeshInstance3D # It has the expressions of FACES in the sculpt program.
var mood := {"open": 0.0, "smile": 0.0, "strain": 0.0, "lift": 0.0}
var rifle: Node3D
var aim := Vector3(0, 1.5, 10) # The place she aims at.
var ready_to_shoot := 1.0 # 0 = the rifle hangs low, 1 = at the shoulder.
var duck := 0.0
var ducking := false
var kick := 0.0
var clock := 0.0
var head_to := Vector3.INF # Where the eyes look. Infinite means along the rifle.
var flash := OmniLight3D.new()
var next_blink := 1.1
var blink := 9.0 # Seconds since the last blink began.
var was_to := Vector3.INF
var grips := {} # How the fingers of each hand lie on the rifle.
var closer: Grip
var gaze := Vector3.ZERO # Where the head looks now. The eyes are quicker than the head.


func _ready() -> void:
	about = PEOPLE[who]
	scale = Vector3.ONE * float(about.size)
	for more in ["", "_far"]:
		var path := "res://models/%s%s.glb" % [who, more]
		if FileAccess.file_exists(path):
			bodies.append(Looks.model(path))
			add_child(bodies[-1])
			_own_eyes(bodies[-1])
	rig = Rig.new(bodies[0])
	show_near(true)
	rifle = Looks.model("res://models/%s.glb" % about.weapon)
	add_child(rifle)
	closer = Grip.new(rifle, WRIST - ELBOW)
	var braid: Array[String] = ["braid_0", "braid_1", "braid_2", "braid_3", "braid_4"]
	var last: Vector3 = rig.rest[rig.ids["braid_4"]].origin
	rig.add_chain(braid, last + (last - rig.rest[rig.ids["braid_3"]].origin) * 0.9, 5.0, 5.0, 0.42)
	for i in 7:
		var bones: Array[String] = ["skirt_%d" % i, "skirt_mid_%d" % i, "skirt_low_%d" % i]
		var a: Vector3 = rig.rest[rig.ids[bones[1]]].origin
		var b: Vector3 = rig.rest[rig.ids[bones[2]]].origin
		rig.add_chain(bones, b + (b - a), 7.5, 9.0, 0.75)
	flash.light_color = Color(1.0, 0.72, 0.35) if who != "ione" else Color(0.75, 0.55, 1.0)
	flash.omni_range = 7.0
	flash.light_energy = 0.0
	rifle.add_child(flash)
	flash.position = about.muzzle + Vector3(0, 0, 0.06)
	if who != "keeper":
		return
	var lamp := OmniLight3D.new() # The lantern on her hip lights her coat and the stones.
	lamp.light_color = Color(1.0, 0.62, 0.25)
	lamp.light_energy = 0.22
	lamp.omni_range = 1.7
	lamp.position = Vector3(-0.30, 0.93, -0.18)
	add_child(lamp)


func _own_eyes(body: Node3D) -> void:
	for node: Node in body.find_children("*", "MeshInstance3D", true, false):
		for i in node.mesh.get_surface_count():
			var look: ShaderMaterial = node.mesh.surface_get_material(i)
			var file := look.shader.resource_path.get_file()
			if file in ["eye.gdshader", "lash.gdshader"] and look not in eyes:
				eyes.append(look)
				if file == "eye.gdshader" and about.has("iris"):
					for k in 5:
						look.set_shader_parameter("iris_" + ["up", "low", "light", "ring", "rim"][k], about.iris[k])


# The full model is only needed for the one whom the player leads, and for close pictures.
func show_near(near: bool) -> void:
	var body := bodies[0 if near else -1]
	for one in bodies:
		one.visible = one == body
	rig.skeleton = body.find_children("*", "Skeleton3D", true, false)[0]
	face = body.find_child("face", true, false)


# Hair and coat come to rest at once after she was put somewhere else.
func settle() -> void:
	for i in 40:
		pose(1.0 / 60.0)
	blink = 9.0
	next_blink = 1.9 + absf(position.x) * 0.5 - position.x * 0.3


func flinch() -> void:
	kick = maxf(kick, 0.6)


func muzzle() -> Vector3:
	return rifle.global_transform * about.muzzle


func shoot() -> void:
	kick = about.kick
	flash.light_energy = 7.0


func _physics_process(delta: float) -> void:
	clock += delta
	kick = maxf(kick - delta * (6.5 if about.kick <= 1.0 else 4.0), 0.0)
	flash.light_energy = maxf(flash.light_energy - delta * 70.0, 0.0)
	duck = move_toward(duck, 1.0 if ducking else 0.0, delta * 3.8)
	pose(delta)


# 0.075 s down, 0.10 s shut and 0.18 s up, at uneven times, and always when she looks elsewhere.
func _live(delta: float) -> void:
	next_blink -= delta
	blink += delta
	if next_blink < 0.0 or (head_to == Vector3.INF) != (was_to == Vector3.INF):
		blink = 0.0
		next_blink = 2.0 + 2.4 * absf(sin(clock * 7.7))
	was_to = head_to
	var shut := smoothstep(0.0, 0.075, blink) * (1.0 - smoothstep(0.175, 0.355, blink))
	# Her feelings follow what she does: she narrows her eyes to aim, clenches at each shot, and smiles
	# when the work is done.
	var calm := head_to != Vector3.INF
	var wish := {
		"open": clampf(kick * 0.55, 0.0, 0.55) if not calm else about.get("grin", 0.0),
		"smile": 0.75 * about.smile if calm else 0.0,
		"strain": 0.0 if calm else 0.45 * ready_to_shoot + 0.55 * kick + 0.5 * duck,
		"lift": 0.25 if calm else 0.0,
	}
	for name: String in mood:
		mood[name] = lerpf(mood[name], wish[name], 1.0 - exp(-14.0 * delta))
		if face and not Rig.asleep:
			face.set("blend_shapes/" + name, mood[name])
	shut = maxf(shut, 0.10 * minf(mood.strain, 1.0) + 0.10 * mood.smile)
	_tell("shut", shut)


func _tell(key: String, value: Variant) -> void:
	for look in eyes:
		look.set_shader_parameter(key, value)


func pose(delta: float) -> void:
	_live(delta)
	var low := duck * duck * (3.0 - 2.0 * duck)
	var breath := sin(clock * 1.7)
	var push := kick * kick
	var target := to_local(aim)
	var way := (target - Vector3(-0.1, 1.4 - low * 0.55, 0.1)).normalized()
	way = way.lerp(Vector3(0.25, -0.75, 0.6).normalized(), low * 0.55).normalized()
	way = way.lerp(Vector3(0.85, -0.30, 0.40).normalized(), 1.0 - ready_to_shoot).normalized()
	var yaw := atan2(way.x, way.z)
	var pitch := asin(clampf(way.y, -1.0, 1.0))
	rig.start()
	# Hips sink and turn sideways, as a person stands who holds a heavy rifle.
	var side := lerpf(0.10, 0.72, ready_to_shoot)
	var hips := Transform3D(Basis(Vector3.UP, yaw * 0.5 - side) * Basis(Vector3.RIGHT, 0.10 + 0.25 * low),
			Vector3(-0.01, 0.96 - 0.045 - low * 0.46 + breath * 0.003, -0.02 - push * 0.015 - low * 0.06))
	rig.place("hips", hips)
	rig.turn("spine", Basis(Vector3.UP, side * 0.05) * Basis(Vector3.RIGHT, 0.06 + 0.16 * low + breath * 0.006 - push * 0.05))
	rig.turn("chest", Basis(Vector3.UP, side * 0.05 + yaw * 0.15) * Basis(Vector3.RIGHT, 0.04 + 0.14 * low - pitch * 0.25 + breath * 0.010 - push * 0.07))
	# Feet stay on the ground.
	for foot: Array in [["l", 1.0, Vector3(0.17, 0.092, 0.20), 0.15], ["r", -1.0, Vector3(-0.20, 0.092, -0.24), -0.75]]:
		var name: String = foot[0]
		var ankle: Vector3 = foot[2]
		var heel := low * (0.10 if name == "r" else 0.0)
		ankle.y += heel
		var turned := Basis(Vector3.UP, foot[3])
		rig.reach("thigh." + name, "shin." + name, Vector3(ANKLE.x * foot[1], ANKLE.y, ANKLE.z), ankle, turned * Vector3(0.12 * foot[1], 0.1, 1.0))
		rig.ease("groin." + name, "hips", "thigh." + name)
		rig.ease("knee." + name, "thigh." + name, "shin." + name, Vector3(0, 0, 0.016))
		rig.place("foot." + name, Transform3D(turned * Basis(Vector3.RIGHT, heel * 4.0), ankle))
	# The rifle sits in the right shoulder.
	var shoulder := rig.at("chest") * (rig.rest[rig.ids["chest"]].affine_inverse() * Vector3(-0.118, 1.372, 0.085))
	var forward := Basis.looking_at(-way, Vector3.UP)
	forward = forward * Basis(Vector3.BACK, 0.10)
	var butt := Vector3(0.0, 0.020, -0.335)
	var hold := shoulder + way * (-0.045 * push) + Vector3(0, 0.004 * breath, 0)
	hold += Vector3(-0.32, -0.14, -0.01) * (1.0 - ready_to_shoot) + Vector3(0.05, -0.08, 0.02) * low
	forward = forward * Basis(Vector3.RIGHT, -0.055 * push)
	rifle.transform = Transform3D(forward, hold - forward * butt)
	_hold("r", -1.0, rifle.transform * Vector3(0, -0.030, -0.022), forward * Vector3(0, 0.95, 0.30), forward * Vector3(1, 0, 0), Vector3(-0.9, -0.62, -0.25), 0.033)
	_hold("l", 1.0, rifle.transform * Vector3(0, 0.022, 0.265), forward * Vector3(0.30, 0.10, 1), forward * Vector3(-0.28, 0.96, 0), Vector3(0.55, -0.9, 0.05), 0.0365)
	# She looks along the rifle, or at something else.
	var look := way.lerp((target - Vector3(0, 1.58 - low * 0.5, 0)).normalized(), 1.0 - ready_to_shoot).normalized()
	if head_to != Vector3.INF:
		look = (to_local(head_to) - rig.at("head").origin - Vector3(0, 0.06, 0)).normalized()
	look = look.lerp(Vector3(0.1, -0.2, 1.0).normalized(), low * 0.7).normalized()
	gaze = look if gaze == Vector3.ZERO else gaze.slerp(look, 1.0 - exp(-7.0 * delta)).normalized()
	var face := Basis.looking_at(-gaze, Vector3.UP)
	var ahead := face.inverse() * look
	_tell("ahead", Vector2(clampf(ahead.x * 0.16, -0.05, 0.05), clampf(ahead.y * 0.12, -0.03, 0.03)))
	var tilt := 0.13 * ready_to_shoot * (0.0 if head_to != Vector3.INF else 1.0)
	var neck := rig.at("neck")
	rig.place("neck", Transform3D(neck.basis.slerp(face, 0.45).orthonormalized(), neck.origin))
	var head := rig.at("head")
	rig.place("head", Transform3D((face * Basis(Vector3.BACK, -tilt)).orthonormalized(), head.origin))
	var gust := Vector3(1.0, 0.15, -0.5) * (3.0 + 2.2 * sin(clock * 1.1) + 1.4 * sin(clock * 2.7))
	rig.swing(delta, global_transform, gust, _outside)
	rig.finish()


# Puts a closed hand around something. `along` is the way from the little finger to the thumb, and
# `palm` is where the palm looks. `deep` is how far the middle of the thing is from the middle of the hand.
func _hold(side: String, x: float, place: Vector3, along: Vector3, palm: Vector3, elbow: Vector3, deep: float) -> void:
	var on := func(v: Vector3) -> Vector3: return Vector3(v.x * x, v.y, v.z)
	var dir := (WRIST - ELBOW).normalized()
	var thumb := (Vector3.BACK - dir * dir.z).normalized()
	var inside := dir.cross(thumb)
	if inside.x > 0.0:
		inside = -inside
	var was := Basis(on.call(dir), on.call(thumb), on.call(inside))
	along = along.normalized()
	palm = (palm - along * palm.dot(along)).normalized()
	var fingers := along.cross(palm) * signf(was.determinant())
	var turned := Basis(fingers, along, palm) * was.inverse()
	var middle: Vector3 = on.call(dir * 0.066 + inside * deep)
	var wrist := place - turned * middle
	# The collarbone goes a part of the way with the arm.
	var rest_way := on.call(ELBOW - SHOULDER) as Vector3
	var wish: Vector3 = rig.at("shoulder." + side).basis.inverse() * (wrist - rig.at("upper_arm." + side).origin)
	rig.turn("shoulder." + side, Basis(Quaternion(rest_way.normalized(), wish.normalized())).orthonormalized().slerp(Basis(), 0.80))
	rig.reach("upper_arm." + side, "forearm." + side, on.call(WRIST), wrist, elbow)
	rig.ease("deltoid." + side, "shoulder." + side, "upper_arm." + side)
	rig.ease("elbow." + side, "upper_arm." + side, "forearm." + side)
	rig.place("hand." + side, Transform3D(turned.orthonormalized(), rig.at("hand." + side).origin))
	rig.roll("twist." + side, "forearm." + side, "hand." + side, on.call(dir))
	if not grips.has(side):
		var seen := rifle.transform.affine_inverse() * Transform3D(turned.orthonormalized(), wrist)
		grips[side] = closer.close(rig, side, x, seen, TRIGGER if side == "r" else {})
	Grip.pose(rig, side, grips[side])


# Keeps the coat and the braid out of her legs and back.
func _outside(p: Vector3) -> Vector3:
	for side in ["l", "r"]:
		var joints := [rig.at("thigh." + side).origin, rig.at("shin." + side).origin, rig.at("foot." + side).origin]
		for i in 2:
			var thick := 0.136 if i == 0 else 0.105
			var bone: Vector3 = joints[i + 1] - joints[i]
			var t := clampf((p - joints[i]).dot(bone) / bone.length_squared(), 0.0, 1.0)
			var near: Vector3 = joints[i] + bone * t
			if p.distance_to(near) < thick:
				p = near + (p - near).normalized() * thick
	# Her back: the axis of the body, moved a little to the front.
	var base := rig.at("spine") * (rig.rest[rig.ids["spine"]].affine_inverse() * Vector3(0, 1.0, 0.0))
	var top := rig.at("chest") * (rig.rest[rig.ids["chest"]].affine_inverse() * Vector3(0, 1.44, -0.02))
	var up := (p - base).dot(top - base) / (top - base).length_squared()
	if up > 0.0 and up < 1.1:
		var middle := base.lerp(top, up)
		var behind := rig.at("chest").basis * Vector3(0, 0, -1)
		var depth := (p - middle).dot(behind)
		if depth < 0.158:
			p += behind * (0.158 - depth)
	p.y = maxf(p.y, 0.06)
	return p

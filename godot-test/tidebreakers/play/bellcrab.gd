class_name Bellcrab
extends Foe
# A diving bell that walked out of the sea. It walks on four legs that find their own steps.

var rig: Rig
var feet: Array[Vector3] = []
var from: Array[Vector3] = []
var to: Array[Vector3] = []
var moving: Array[float] = [1.0, 1.0, 1.0, 1.0]
var recoil := 0.0
var wound := 0.0
var goal := Vector3(-0.7, 0, 8.2)
var next := 3.0
var fall := 0.0
var lamp := SpotLight3D.new()
var fire := OmniLight3D.new()
var eye: ShaderMaterial


func _ready() -> void:
	title = "BELLCRAB"
	most = 130.0
	life = most
	var model := Looks.model("res://models/bellcrab.glb")
	add_child(model)
	rig = Rig.new(model)
	eye = Looks.material("furnace")
	for i in 4:
		feet.append(to_global(_home(i)))
	from = feet.duplicate()
	to = feet.duplicate()
	lamp.light_color = Color(1.0, 0.62, 0.34)
	lamp.light_energy = 3.2
	lamp.spot_range = 20.0
	lamp.spot_angle = 24.0
	lamp.light_volumetric_fog_energy = 3.0
	lamp.shadow_enabled = true
	add_child(lamp)
	fire.light_color = Color(1.0, 0.62, 0.22)
	fire.omni_range = 9.0
	fire.light_energy = 0.0
	add_child(fire)


func _home(i: int) -> Vector3:
	var foot := rig.rest[rig.ids["leg%d_2" % i]].origin
	return Vector3(foot.x * 1.06, 0.03, foot.z * 1.13)


func balls() -> Array:
	return [[weak(), 0.50, "weak"], [global_transform * Vector3(0, 1.55, 0), 0.92, "body"]]


func middle() -> Vector3:
	return weak()


func weak() -> Vector3:
	return eye_at()


func eye_at() -> Vector3:
	return rig.skeleton.global_transform * (rig.at("body") * (rig.rest[rig.ids["body"]].affine_inverse() * Vector3(0, 1.52, 0.68)))


func muzzle() -> Vector3:
	return rig.skeleton.global_transform * (rig.at("gun_1") * (rig.rest[rig.ids["gun_1"]].affine_inverse() * Vector3(-0.75, 1.235, 1.62)))


func _fight(delta: float) -> void:
	position.x = lerpf(position.x, goal.x + sin(clock * 0.35) * 1.8, 1.0 - exp(-delta))
	position.z = move_toward(position.z, goal.z, delta * 1.5)
	if position.z < goal.z + 2.0:
		next -= delta
	charge = clampf(1.0 - next / 1.5, 0.0, 1.0)
	if next <= 0.0:
		next = 3.6 if life > most * 0.5 else 2.4
		recoil = 1.0
		charge = 0.0
		fire.light_energy = 5.0
		fired.emit(self, muzzle(), "shell")


# It sinks, burns from inside, and then the whole bell bursts.
func _die(delta: float) -> void:
	charge = 0.0
	var was := fall
	fall += delta
	wound = smoothstep(0.0, 0.9, fall)
	if int(fall * 5.0) != int(was * 5.0) and fall < 1.9:
		effects.blast(middle() + effects.any() * 0.8, 0.45)
	if fall > 2.0 and not gone:
		gone = true
		effects.flash = 0.15
		effects.blast(middle(), 2.3)
		effects.pieces(middle(), 40, 0.34, [Color(0.10, 0.30, 0.34), Color(0.62, 0.40, 0.16), Color(0.45, 0.15, 0.10), Color(0.12, 0.14, 0.20)])


func _physics_process(delta: float) -> void:
	clock += delta
	if dead:
		_die(delta)
	else:
		_fight(delta)
	hurt = maxf(hurt - delta * 4.5, 0.0)
	recoil = maxf(recoil - delta * 2.6, 0.0)
	fire.light_energy = maxf(fire.light_energy - delta * 20.0, 0.0)
	eye.set_shader_parameter("anger", charge * 1.4 + hurt * 1.5)
	for i in 4:
		var home := to_global(_home(i))
		home.y = 0.03
		var other: int = [1, 0, 3, 2][i]
		if moving[i] >= 1.0 and feet[i].distance_to(home) > 0.34 and moving[other] >= 1.0:
			moving[i] = 0.0
			from[i] = feet[i]
			to[i] = home + (home - feet[i]) * 0.55
		if moving[i] < 1.0:
			moving[i] = minf(moving[i] + delta * 2.9, 1.0)
			if moving[i] >= 1.0:
				effects.sounds.play("stomp", feet[i])
			var t := moving[i] * moving[i] * (3.0 - 2.0 * moving[i])
			feet[i] = from[i].lerp(to[i], t) + Vector3.UP * sin(t * PI) * 0.34
	rig.start()
	var shake := Vector3(sin(clock * 61.0), sin(clock * 47.0), 0) * 0.035 * hurt
	var bob := Vector3(sin(clock * 1.3) * 0.03, sin(clock * 2.1) * 0.035, -0.12 * recoil * recoil)
	var lean := Basis(Vector3.RIGHT, -0.10 * recoil - 0.09 * hurt + 0.03 * sin(clock * 1.1) + 0.28 * wound) * Basis(Vector3.BACK, 0.04 * sin(clock * 1.7) + 0.22 * wound)
	rig.place("body", Transform3D(lean, Vector3(0, 1.1 - 0.35 * wound, 0) + bob + shake))
	for i in 4:
		var knee := rig.rest[rig.ids["leg%d_2" % i]].origin
		var foot := to_local(feet[i])
		var side := signf(knee.x)
		var ankle := foot + Vector3(-0.08 * side, 0.69, -0.10 * signf(knee.z))
		rig.reach("leg%d_0" % i, "leg%d_1" % i, knee, ankle, Vector3(0.55 * side, 1.0, 0.25 * signf(knee.z)))
		var down := rig.at("leg%d_2" % i)
		var tip := rig.rest[rig.ids["leg%d_2" % i]].origin
		var was := Vector3(1.42 * side, 0.03, tip.z * (1.20 / 1.06)) - tip
		rig.place("leg%d_2" % i, Transform3D(rig._swing(was, foot - down.origin, Vector3.UP), down.origin))
	var gun := rig.at("gun_1")
	var way := to_local(target) - gun.origin
	var straight := Vector3(0.16, 0.10, 0.64)
	rig.place("gun_1", Transform3D(rig._swing(straight, way, Vector3.UP), gun.origin - way.normalized() * 0.16 * recoil * recoil))
	rig.turn("claw_0", Basis(Vector3.UP, 0.10 * sin(clock * 1.9)) * Basis(Vector3.RIGHT, 0.12 * sin(clock * 1.4) - 0.25))
	rig.turn("claw_1", Basis(Vector3.UP, 0.18 * sin(clock * 2.3 + 1.0)))
	rig.finish()
	lamp.global_position = eye_at() + global_basis.z * 0.12
	lamp.look_at(target if target.distance_to(global_position) > 1.0 else global_position + global_basis.z * 5.0)
	lamp.light_energy = 3.2 * (1.0 - wound * 0.9) * (1.0 + 0.10 * sin(clock * 23.0) + charge)
	fire.global_position = muzzle()

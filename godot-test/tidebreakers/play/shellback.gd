class_name Shellback
extends Foe
# A boiler on wheels behind a piece of a ship. Shots bounce off the shield. It has to lift the shield to
# shoot, and then its burning core is open. Enough force breaks the shield off.

const GUN := Vector3(0, 0.92, 0.72)

var rig: Rig
var goal := Vector3(0, 0, 7.0)
var shield := 26.0
var up := 0.0 # How far the shield is lifted.
var next := 4.0
var open := 0.0 # Seconds that the shield stays up.
var ready_shot := false
var recoil := 0.0
var rolled := 0.0
var off := Transform3D() # The shield after it broke.
var off_speed := Vector3.ZERO
var steam := 0.0
var burn := 0.0


func _ready() -> void:
	title = "SHELLBACK"
	most = 26.0
	life = most
	var model := Looks.model("res://models/shellback.glb")
	add_child(model)
	rig = Rig.new(model)
	var fire := OmniLight3D.new()
	fire.light_color = Color(1.0, 0.45, 0.12)
	fire.omni_range = 2.6
	fire.light_energy = 1.4
	fire.position = Vector3(0, 0.92, 0.75)
	add_child(fire)


func balls() -> Array:
	var all := [[global_transform * Vector3(0, 0.92, -0.25), 0.56, "body"]]
	if shield > 0.0 and up < 0.5:
		for x in [-0.5, 0.0, 0.5]:
			for y in [0.50, 0.95, 1.40]:
				all.append([global_transform * Vector3(x, y, 0.62), 0.34, "shield"])
	else:
		all.append([weak(), 0.40, "weak"])
	return all


func middle() -> Vector3:
	return global_transform * Vector3(0, 0.95, 0.75)


func weak() -> Vector3:
	return global_transform * Vector3(0, 0.92, 0.42)


func take(power: float, kind: String, at: Vector3) -> float:
	if kind != "shield":
		return super(power, kind, at)
	shield -= power / hard
	hurt = 0.5
	if shield <= 0.0:
		_break(at)
	return power * 0.1


func _break(at: Vector3) -> void:
	shield = 0.0
	off = rig.at("shield")
	off_speed = Vector3(effects.rng.randf_range(-1.5, 1.5), 5.5, 1.0)
	effects.blast(middle(), 0.9, Color(0.5, 0.75, 1.0))
	effects.sounds.play("tear", middle())
	effects.pieces(at, 16, 0.20, [Color(0.12, 0.30, 0.36), Color(0.75, 0.70, 0.56), Color(0.40, 0.13, 0.09)])
	hurt = 1.0
	next = maxf(next, 2.2)


func _physics_process(delta: float) -> void:
	clock += delta
	hurt = maxf(hurt - delta * 4.0, 0.0)
	recoil = maxf(recoil - delta * 2.4, 0.0)
	var was := position
	if not dead:
		position.x = lerpf(position.x, goal.x + sin(clock * 0.5) * 0.3, 1.0 - exp(-delta))
		position.z = move_toward(position.z, goal.z, delta * (1.5 if up < 0.1 else 0.0))
		rotation.y = atan2(target.x - position.x, target.z - position.z)
		if position.distance_to(goal) < 2.5:
			next -= delta
		if next <= 0.0 and open <= 0.0:
			open = 2.3
			ready_shot = true
			next = effects.rng.randf_range(4.0, 5.5)
		open -= delta
		if ready_shot:
			charge = clampf((2.3 - open) / 1.3, 0.0, 1.0)
			if open < 1.0:
				ready_shot = false
				charge = 0.0
				recoil = 1.0
				fired.emit(self, global_transform * GUN, "shell")
	else:
		burn += delta
		if int(burn * 9.0) != int((burn - delta) * 9.0):
			effects.add("smoke", weak() + effects.any() * 0.3, Vector3.UP * 1.6, 0.8, 0.3, Color(0.15, 0.13, 0.16, 0.8), {"grow": 1.2, "hot": Color(1.0, 0.4, 0.1)})
		if burn > 1.0 and not gone:
			gone = true
			effects.blast(middle(), 1.5)
			effects.pieces(middle(), 22, 0.24, [Color(0.25, 0.18, 0.28), Color(0.62, 0.40, 0.16), Color(0.10, 0.14, 0.20), Color(0.45, 0.15, 0.10)])
	up = move_toward(up, 1.0 if open > 0.0 and not dead else 0.0, delta * 3.2)
	rolled += (position - was).dot(global_basis.z) / 0.43
	steam -= delta
	if steam < 0.0:
		steam = 0.16
		for side in [-1.0, 1.0]:
			effects.add("smoke", global_transform * Vector3(0.23 * side, 1.9, -0.6), Vector3(0.3, 1.5, 0), 0.7, 0.10, Color(0.42, 0.44, 0.52, 0.6), {"grow": 0.5})
	rig.start()
	var jolt := Vector3(sin(clock * 61.0), sin(clock * 47.0), 0) * 0.02 * hurt
	rig.place("body", rig.at("body") * Transform3D(Basis(Vector3.RIGHT, -0.10 * recoil + 0.02 * sin(clock * 9.0) + (0.25 * minf(burn, 1.0))), jolt + Vector3(0, 0.012 * sin(clock * 21.0), -0.20 * recoil * recoil)))
	rig.turn("wheel_l", Basis(Vector3.RIGHT, rolled))
	rig.turn("wheel_r", Basis(Vector3.RIGHT, rolled))
	if shield > 0.0:
		var lift := up * up * (3.0 - 2.0 * up)
		rig.turn("shield", Basis(Vector3.RIGHT, -1.45 * lift))
	else:
		off_speed.y -= 11.0 * delta
		off.origin += off_speed * delta
		if off.origin.y > -3.0:
			off.basis = Basis(Vector3(0.9, 0.2, 0.4).normalized(), delta * 6.0) * off.basis
		else:
			off.origin.y = -6.0
		rig.place("shield", off)
	rig.finish()
	if charge > 0.0:
		effects.add("spark", global_transform * GUN, Vector3.ZERO, 0.04, 0.5 + 1.6 * charge, Color(3.0, 1.0, 0.2))

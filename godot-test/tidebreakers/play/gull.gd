class_name Gull
extends Foe
# A buoy that flies on two fans. It circles with its friends, comes near, warns with its eye, and shoots.

var rig: Rig
var home := Vector3(0, 3.0, 10.0)
var place := 0.0 # Its place in the circle.
var next := 3.0
var near := 0.0
var speed := Vector3.ZERO
var spin := 0.0
var shots := 0
var wait := 0.0


func _ready() -> void:
	title = "GULL"
	most = 5.0
	life = most
	var model := Looks.model("res://models/gull.glb")
	model.scale = Vector3.ONE * 1.15
	add_child(model)
	rig = Rig.new(model)


func balls() -> Array:
	return [[weak(), 0.24, "weak"], [global_position, 0.42, "body"], [global_transform * Vector3(0.57, 0.07, -0.05), 0.26, "body"], [global_transform * Vector3(-0.57, 0.07, -0.05), 0.26, "body"]]


func weak() -> Vector3:
	return global_transform * Vector3(0, 0.035, 0.30)


func _physics_process(delta: float) -> void:
	clock += delta
	hurt = maxf(hurt - delta * 5.0, 0.0)
	spin += delta * (38.0 if not dead else 9.0)
	var fans := Basis(Vector3.UP, spin)
	rig.start()
	rig.turn("fan_l", fans)
	rig.turn("fan_r", fans.inverse())
	rig.finish()
	if dead:
		speed.y -= 9.0 * delta
		position += speed * delta
		rotate_object_local(Vector3.BACK, 9.0 * delta)
		rotate_y(4.0 * delta)
		effects.add("smoke", global_position, Vector3.UP * 0.5, 0.5, 0.20, Color(0.16, 0.14, 0.17, 0.8), {"grow": 0.7, "hot": Color(1.0, 0.4, 0.1)})
		if position.y < 0.25 and not gone:
			gone = true
			effects.blast(global_position, 0.75)
			effects.pieces(global_position, 7, 0.13, [Color(0.75, 0.16, 0.10), Color(0.85, 0.80, 0.68), Color(0.15, 0.20, 0.26)])
		return
	next -= delta
	near = move_toward(near, 1.0 if next < 1.4 or shots > 0 else 0.0, delta * 1.2)
	charge = clampf(1.0 - next / 0.9, 0.0, 1.0) if shots == 0 else 1.0
	if next <= 0.0 and shots == 0:
		shots = 3
		wait = 0.0
	if shots > 0:
		wait -= delta
		if wait <= 0.0:
			shots -= 1
			wait = 0.16
			fired.emit(self, global_transform * Vector3(0.10 * (1 if shots % 2 == 0 else -1), -0.22, 0.42), "bolt")
			if shots == 0:
				next = effects.rng.randf_range(3.2, 5.5)
				charge = 0.0
	var a := clock * 0.75 + place * TAU
	var wish := home + Vector3(sin(a) * 2.5, sin(a * 1.7) * 0.55, cos(a) * 1.5)
	wish = wish.lerp(Vector3(target.x + sin(place * 9.0) * 1.3, 2.1, target.z + 5.6), near * 0.55)
	var pull := (wish - position) * 4.5 - speed * 2.8
	speed += pull.limit_length(16.0) * delta
	position += speed * delta
	var face := Basis.looking_at(-(target - position).normalized(), Vector3.UP)
	var lean := Basis(Vector3.BACK, clampf(-speed.x * 0.16, -0.6, 0.6)) * Basis(Vector3.RIGHT, clampf(speed.z * 0.10, -0.4, 0.4) - hurt * 0.35)
	basis = face * lean
	if charge > 0.0:
		effects.add("spark", weak(), Vector3.ZERO, 0.04, 0.25 + 0.75 * charge, Color(3.0, 0.5, 0.15))

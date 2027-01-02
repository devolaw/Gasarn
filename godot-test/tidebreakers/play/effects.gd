class_name Effects
extends Node3D
# Everything short and bright: sparks, smoke, rings, stars, flying pieces, lightning and flashes of light.
# Nothing here changes the game. Others say what happened, and this shows it.

const KINDS := {"spark": 700, "smoke": 170, "ring": 24, "star": 24, "ray": 6, "chunk": 90}

var eye: Camera3D
var sounds := Sounds.new()
var rng := RandomNumberGenerator.new()
var shake := 0.0
var flash := 0.0 # White over the whole picture, for the largest blasts.
var bits: Array[Dictionary] = []
var meshes := {}
var lamps: Array[OmniLight3D] = []
var numbers: Array[Dictionary] = [] # How much each hit took. The display on the screen draws them.


func _ready() -> void:
	rng.seed = 5
	add_child(sounds)
	for kind: String in KINDS:
		var mesh := MultiMesh.new()
		mesh.transform_format = MultiMesh.TRANSFORM_3D
		mesh.use_colors = true
		mesh.mesh = QuadMesh.new()
		if kind == "chunk":
			mesh.mesh = PrismMesh.new()
			mesh.mesh.size = Vector3(1.0, 1.3, 0.35)
		mesh.instance_count = KINDS[kind]
		mesh.visible_instance_count = 0
		var show := MultiMeshInstance3D.new()
		show.multimesh = mesh
		show.material_override = ShaderMaterial.new()
		show.material_override.shader = load("res://look/%s.gdshader" % kind)
		show.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		show.custom_aabb = AABB(Vector3(-100, -50, -100), Vector3(200, 100, 200))
		add_child(show)
		meshes[kind] = mesh
	for i in 3:
		var lamp := OmniLight3D.new()
		lamp.light_energy = 0.0
		lamp.omni_range = 7.0
		lamp.shadow_enabled = false
		add_child(lamp)
		lamps.append(lamp)


func add(kind: String, at: Vector3, speed: Vector3, life: float, size: float, color: Color, more := {}) -> void:
	var bit := {"kind": kind, "at": at, "speed": speed, "life": life, "age": 0.0, "size": size, "color": color, "fall": 0.0, "long": 1.0, "grow": 0.0}
	bit.merge(more, true)
	bits.append(bit)


func any() -> Vector3:
	return Vector3(rng.randfn(), rng.randfn(), rng.randfn()) * 0.6


# Many small hits on one place become one number that grows, or nobody could read them.
func number(at: Vector3, much: float, weak: bool) -> void:
	for one in numbers:
		if one.age < 0.35 and one.from.distance_to(at) < 0.9 and one.weak == weak:
			one.much += int(much * 97.0 + rng.randi_range(0, 23))
			one.age = minf(one.age, 0.10)
			return
	numbers.append({"at": at + any() * 0.25 + Vector3.UP * (0.45 if weak else 0.0), "from": at, "much": int(much * 97.0 + rng.randi_range(0, 23)), "weak": weak, "age": 0.0})
	if numbers.size() > 24:
		numbers.pop_front()


func light(at: Vector3, color: Color, bright: float) -> void:
	var lamp: OmniLight3D = lamps.pop_front()
	lamp.position = at
	lamp.light_color = color
	lamp.light_energy = bright
	lamps.append(lamp)


# Fire at the end of a barrel. `big` is 1 for a rifle.
func muzzle(at: Vector3, way: Vector3, color: Color, big: float) -> void:
	shake = maxf(shake, 0.20 * big)
	var hot := Color(color.r * 3.0, color.g * 3.0, color.b * 3.0)
	add("spark", at, Vector3.ZERO, 0.06, 0.75 * sqrt(big), hot)
	add("star", at + way * 0.10 * big, Vector3.ZERO, 0.07, 0.62 * sqrt(big), hot)
	for i in int(9 * big):
		add("spark", at, way * rng.randf_range(3, 11) + any() * 2.2, rng.randf_range(0.08, 0.2), 0.05, hot, {"long": 5.0})
	for i in int(ceilf(big * 1.5)):
		add("smoke", at, way * 1.6 + any() * 0.6 * big + Vector3(0.3, 0.5, 0), 0.32 + 0.12 * big, 0.05 * big, Color(0.24, 0.27, 0.34, 0.5), {"grow": 0.45 * big})


func tracer(from: Vector3, to: Vector3, color: Color, thick := 0.07) -> void:
	add("spark", (from + to) / 2.0, (to - from).normalized() * 0.01, 0.07, thick, color, {"long": from.distance_to(to) / thick})


# What a shot does where it lands: on a weak point, on the body, on armour that stops it, or on the ground.
func hit(at: Vector3, way: Vector3, kind: String, color := Color(1.0, 0.5, 0.15)) -> void:
	sounds.play({"weak": "weak", "shield": "shield"}.get(kind, "shield"), at, 0.0 if kind in ["weak", "shield"] else -9.0)
	var hot := Color(color.r * 3.4, color.g * 3.0, color.b * 2.6)
	match kind:
		"weak":
			add("star", at, Vector3.ZERO, 0.13, 1.25, hot)
			add("ring", at, Vector3.ZERO, 0.22, 0.25, hot, {"grow": 5.0})
			for i in 22:
				add("spark", at, (any() - way * 1.1) * rng.randf_range(2, 7.5), rng.randf_range(0.2, 0.65), rng.randf_range(0.025, 0.06), hot, {"fall": 9.0, "long": 4.5})
			if rng.randf() < 0.4:
				_chunk(at, (any() - way) * 3.0, 0.07, Color(0.55, 0.33, 0.12))
			add("smoke", at, Vector3(0.4, 0.7, -0.3), 0.45, 0.16, Color(0.20, 0.18, 0.20, 0.6), {"grow": 1.0})
		"shield": # It bounces off: cold, flat and all to the sides.
			add("star", at, Vector3.ZERO, 0.08, 0.5, Color(1.3, 1.9, 2.4))
			for i in 12:
				var side := any()
				side -= way * side.dot(way)
				add("spark", at - way * 0.05, side * rng.randf_range(3, 7), rng.randf_range(0.1, 0.3), 0.03, Color(2.0, 2.4, 2.6), {"fall": 6.0, "long": 6.0})
		"body":
			add("star", at, Vector3.ZERO, 0.08, 0.6, hot)
			for i in 12:
				add("spark", at, (any() - way) * rng.randf_range(2, 6), rng.randf_range(0.2, 0.5), 0.035, hot, {"fall": 9.0, "long": 4.5})
		_:
			for i in 7:
				add("spark", at, any() * 2.5 + Vector3.UP * 2.5, rng.randf_range(0.2, 0.5), 0.028, Color(0.5, 0.6, 0.68), {"fall": 9.0, "long": 3.5})
			add("smoke", at, Vector3(0.1, 0.6, 0), 0.35, 0.10, Color(0.24, 0.25, 0.30, 0.6), {"grow": 0.7})


func blast(at: Vector3, big := 1.0, color := Color(1.0, 0.42, 0.10)) -> void:
	sounds.play("burst" if big >= 1.4 else "blast", at, minf(linear_to_db(big), 1.0), clampf(1.25 - 0.25 * big, 0.85, 1.2))
	sounds.dip = maxf(sounds.dip, big * 0.6)
	shake = maxf(shake, minf(0.75 * big, 1.2) * clampf(1.4 - eye.global_position.distance_to(at) / 22.0, 0.3, 1.0))
	light(at + Vector3.UP * 0.4, color, 6.0 * big)
	var hot := Color(color.r * 3.6, color.g * 3.2, color.b * 2.6)
	var near := clampf(eye.global_position.distance_to(at) / 9.0, 0.3, 1.0) # Or it would cover the whole picture.
	add("star", at, Vector3.ZERO, 0.13, 3.0 * big * near, hot)
	add("ring", at, Vector3.ZERO, 0.38, 0.5 * big, hot, {"grow": 12.0 * big})
	for i in int(58 * big):
		add("spark", at, any() * 8.0 * sqrt(big) + Vector3.UP * 3.0, rng.randf_range(0.3, 1.1), rng.randf_range(0.015, 0.05), hot, {"fall": 11.0, "long": 7.0})
	for i in int(13 * big):
		add("smoke", at + any() * 0.25 * big, any() * 1.6 * big + Vector3.UP * 1.9, rng.randf_range(0.35, 0.9), 0.40 * big, Color(0.17, 0.15, 0.18, 0.8), {"grow": 1.4 * big, "hot": color})
	for i in int(5 * big): # Trails of fire that draw the shape of the blast.
		var way := (any() + Vector3.UP * 0.5).normalized()
		_chunk(at, way * rng.randf_range(4, 8), rng.randf_range(0.05, 0.12), Color(0.20, 0.19, 0.24), true)


func pieces(at: Vector3, count: int, size: float, colors: Array) -> void:
	for i in count:
		_chunk(at + any() * 0.4, any() * 4.5 + Vector3.UP * 3.5, size * rng.randf_range(0.5, 1.3), colors[i % colors.size()], i % 3 == 0)


func _chunk(at: Vector3, speed: Vector3, size: float, color: Color, trail := false) -> void:
	add("chunk", at, speed, rng.randf_range(0.8, 1.5), size, color, {"fall": 11.0, "spin": any() * 9.0, "trail": trail})


# Lightning from a to b, with side branches. It is drawn again for some moments, so that it flickers.
func lightning(a: Vector3, b: Vector3, color: Color, thick := 0.09, branch := true) -> void:
	sounds.play("zap", b, 0.0 if branch else -6.0)
	var hot := Color(color.r * 3.2, color.g * 3.2, color.b * 3.2)
	for again in 3:
		var last := a
		var steps := maxi(int(a.distance_to(b) / 0.5), 4)
		for i in range(1, steps + 1):
			var t := float(i) / steps
			var next := a.lerp(b, t) + any() * 0.42 * sin(t * PI)
			add("spark", (last + next) / 2.0, (next - last) * 0.001, 0.07, thick, hot, {"long": last.distance_to(next) / thick * 1.25, "late": again * 0.06})
			if branch and again < 2 and rng.randf() < 0.3:
				var end := next + any() * 1.3
				add("spark", (next + end) / 2.0, (end - next) * 0.001, 0.06, thick * 0.5, hot, {"long": next.distance_to(end) / thick * 2.2, "late": again * 0.06})
			last = next
	add("star", b, Vector3.ZERO, 0.14, 1.0, hot)
	light(b, color, 3.5)


func move(delta: float) -> void:
	sounds.move(delta)
	shake = maxf(shake - delta * 2.2, 0.0)
	flash = maxf(flash - delta * 2.6, 0.0)
	for lamp in lamps:
		lamp.light_energy = maxf(lamp.light_energy - delta * 26.0, 0.0)
	for i in range(numbers.size() - 1, -1, -1):
		numbers[i].age += delta
		if numbers[i].age > 0.8:
			numbers.remove_at(i)
	var counts := {}
	for kind: String in KINDS:
		counts[kind] = 0
	var eye_at := eye.global_position
	var alive: Array[Dictionary] = []
	for bit in bits.duplicate():
		if bit.get("late", 0.0) > 0.0:
			bit.late -= delta
			alive.append(bit)
			continue
		bit.age += delta
		if bit.age >= bit.life:
			continue
		alive.append(bit)
		bit.speed.y -= bit.fall * delta
		bit.at += bit.speed * delta
		if bit.at.y < 0.02 and bit.fall > 0.0:
			bit.at.y = 0.02
			bit.speed = bit.speed * Vector3(0.5, -0.35, 0.5)
		var n: int = counts[bit.kind]
		var mesh: MultiMesh = meshes[bit.kind]
		if n >= mesh.instance_count:
			continue
		counts[bit.kind] = n + 1
		var left: float = 1.0 - bit.age / bit.life
		var size: float = bit.size + bit.grow * bit.age
		var color: Color = bit.color
		if bit.kind == "chunk":
			var turn: Vector3 = bit.spin * bit.age
			mesh.set_instance_transform(n, Transform3D(Basis.from_euler(turn) * Basis.from_scale(Vector3.ONE * size * minf(left * 4.0, 1.0)), bit.at))
			color.a = 1.0 if bit.trail and left > 0.5 else left * 0.9
			mesh.set_instance_color(n, color)
			if bit.trail and bit.speed.length() > 1.5:
				var step_long: float = bit.speed.length() * delta # As long as its way, so that the trail is one line.
				alive.append({"kind": "spark", "at": bit.at, "speed": bit.speed * 0.01, "life": 0.22, "age": 0.0, "size": size * 1.1, "color": Color(2.0, 0.7, 0.16), "fall": 0.0, "long": maxf(3.2 * step_long / (size * 1.1), 1.01), "grow": 0.0})
			continue
		var to_eye: Vector3 = (eye_at - bit.at).normalized()
		var up := Vector3.UP
		if bit.long > 1.0 and bit.speed.length() > 0.00001:
			up = bit.speed.normalized()
		var right := up.cross(to_eye).normalized()
		if right.length() < 0.5:
			right = Vector3.RIGHT
		if bit.long <= 1.0:
			up = to_eye.cross(right)
		mesh.set_instance_transform(n, Transform3D(Basis(right * size, up * size * bit.long, right.cross(up) * size), bit.at))
		if bit.has("hot"): # Fire lights the smoke from inside at first.
			var fire: Color = bit.hot
			color = color.lerp(Color(fire.r * 2.6, fire.g * 2.0, fire.b * 1.8, color.a), pow(maxf(1.0 - bit.age * 2.6, 0.0), 2.0))
		color.a *= left * minf(bit.age * 9.0, 1.0) if bit.kind == "smoke" else left
		mesh.set_instance_color(n, color)
	bits = alive
	for kind: String in KINDS:
		meshes[kind].visible_instance_count = counts[kind]

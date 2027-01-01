extends Node2D
# "Ember Fox": a staged 2D platformer that can show every step of its own making. It tests the share
# videos. A pencil sketch becomes pixel art, and then the forest gets dark. See studio/kit/making_of.gd.

const STEP := 3 # The newest step of this version: 1 = sketch, 2 = pixel art, 3 = night.
const SPEED := 80.0 # Art pixels in a second.
const KING := 14.8
const FINISH := 17.8
const GHOST_HIGH := 17.0

# The run, one move after the other: what, how many seconds, and how much higher it lands.
const MOVES := [
	["run", 0.7, 0], ["jump", 0.7, 16], ["run", 0.6, 0], ["stomp", 0.6, 0], ["jump", 0.7, 0], ["run", 0.8, 0],
	["jump", 0.7, -16], ["run", 1.0, 0], ["stomp", 0.8, 0], ["jump", 0.8, 14], ["run", 1.3, 0], ["stomp", 0.85, 0],
	["jump", 0.8, 0], ["run", 0.5, 0], ["stomp", 0.62, 0], ["stomp", 0.62, 0], ["stomp", 0.62, 0],
	["jump", 0.85, 0], ["run", 0.3, 0],
]

var show := MakingOf.new(STEP)
var synth := Synth.new()
var rng := RandomNumberGenerator.new()
var world := Node2D.new()
var forest := ColorRect.new()
var fox: Node2D
var king: Node2D
var moves: Array[Dictionary] = []
var ghosts: Array[Dictionary] = []
var flies: Array[Dictionary] = []
var bits: Array[Dictionary] = []
var floors: Array[Vector3] = []
var glow := GradientTexture2D.new()
var lights := Node2D.new()
var chain := 0
var now := 0
var shake := 0.0
var camera_y := 0.0
var king_seen := false


func _ready() -> void:
	rng.seed = 4
	for wave in ["look_art", "look_night", "seconds"]:
		RenderingServer.global_shader_parameter_add(wave, RenderingServer.GLOBAL_VAR_TYPE_FLOAT, 0.0)
	RenderingServer.global_shader_parameter_add("hero_at", RenderingServer.GLOBAL_VAR_TYPE_VEC2, Vector2.ZERO)
	_plan_level()
	add_child(world)
	forest.material = _material("res://forest.gdshader")
	forest.size = Vector2(700, 700)
	world.add_child(forest)
	var list := PackedVector3Array(floors)
	list.resize(24)
	forest.material.set_shader_parameter("floors", list)
	forest.material.set_shader_parameter("floor_count", floors.size())
	king = _sprite("res://ghost.gdshader", Rect2(-130, -330, 260, 360))
	king.material.set_shader_parameter("king", 1.0)
	king.material.set_shader_parameter("big", 3.4)
	king.visible = false
	for ghost in ghosts:
		ghost.node = _sprite("res://ghost.gdshader", Rect2(-30, -34, 60, 40))
	fox = _sprite("res://fox.gdshader", Rect2(-40, -46, 76, 56))
	var gradient := Gradient.new()
	gradient.colors = [Color.WHITE, Color(1, 1, 1, 0.36), Color(1, 1, 1, 0.09), Color(1, 1, 1, 0)]
	gradient.offsets = [0.0, 0.25, 0.6, 1.0]
	glow.gradient = gradient
	glow.fill = GradientTexture2D.FILL_RADIAL
	glow.fill_from = Vector2(0.5, 0.5)
	glow.fill_to = Vector2(0.5, 0.0)
	lights.material = CanvasItemMaterial.new()
	lights.material.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	lights.draw.connect(_draw_lights)
	world.add_child(lights)
	var front := Node2D.new()
	front.name = "Front"
	front.draw.connect(_draw_front.bind(front))
	world.add_child(front)
	var air := WorldEnvironment.new()
	air.environment = Environment.new()
	air.environment.background_mode = Environment.BG_CANVAS
	air.environment.glow_enabled = true
	air.environment.glow_intensity = 0.7
	air.environment.glow_bloom = 0.0
	air.environment.glow_hdr_threshold = 1.05
	add_child(air)
	_make_sounds()
	show.on_change = func(step: int) -> void: synth.play("change", 1.5 if step == 1 else 1.0)
	_physics_process(0.0)


func _physics_process(delta: float) -> void:
	var game_delta := show.advance(delta)
	synth.mix(show.look)
	while now < moves.size() - 1 and show.time >= moves[now].end:
		_land(moves[now])
		now += 1
		if moves[now].what != "run":
			synth.play("jump", lerpf(0.7, 1.0, show.speed()) * (1.0 + chain * 0.12))
	_move_fox()
	_move_ghosts(game_delta)
	_move_king()
	_move_flies()
	_move_bits(game_delta)
	shake = maxf(shake - delta * 1.6, 0.0)
	_set_look()
	_move_camera(delta)
	lights.queue_redraw()
	world.get_node("Front").queue_redraw()
	if show.ended(FINISH):
		get_tree().quit()


# Works out the ground, the ghosts and the fireflies from the run, so that every jump fits.
func _plan_level() -> void:
	var at := 0.0
	var high := 0.0 # How high the ground is.
	var from := 0.0 # Where the fox is at the start of the move.
	var left := -260.0
	for row: Array in MOVES:
		var land: float = high + row[2]
		var feet: float = land + (GHOST_HIGH if row[0] == "stomp" else 0.0)
		var move := {"what": row[0], "start": at, "end": at + row[1], "from": from, "to": feet}
		moves.append(move)
		var x: float = move.end * SPEED
		if row[0] == "stomp":
			ghosts.append({"at": Vector2(x, -land), "hit": move.end, "flat": 0.0, "phase": rng.randf() * 6.0})
		if row[0] == "jump":
			var middle: float = (move.start + move.end) * 0.5 * SPEED
			floors.append(Vector3(left, middle - 13.0, -high))
			left = middle + 9.0
			for i in 5:
				var part := 0.14 + i * 0.18
				var spot: float = _arc(move, part)
				flies.append({"at": Vector2(lerpf(move.start, move.end, part) * SPEED, -spot - 12.0), "phase": rng.randf() * 6.0, "home": true})
		at = move.end
		high = land
		from = feet
	floors.append(Vector3(left, left + 700.0, -high))
	for i in 46:
		flies.append({"at": Vector2(rng.randf_range(-150, 1400), rng.randf_range(-130, -14)), "phase": rng.randf() * 6.0, "home": false})


# How high the feet are. A jump is a smooth arc that goes at least 30 pixels up.
func _arc(move: Dictionary, part: float) -> float:
	if move.what == "run":
		return move.to
	var top: float = 30.0 + absf(move.to - move.from) * 0.4
	return lerpf(move.from, move.to, part) + top * 4.0 * part * (1.0 - part)


func _move_fox() -> void:
	var move := moves[now]
	var part := clampf((show.time - move.start) / (move.end - move.start), 0.0, 1.0)
	var last: float = moves[-1].end
	var x := minf(show.time, last) * SPEED
	var still := maxf(show.time - last, 0.0)
	x += 26.0 * (1.0 - exp(-still * 3.0))
	fox.position = Vector2(x, -_arc(move, part))
	var paint: ShaderMaterial = fox.material
	var jumping: bool = move.what != "run"
	paint.set_shader_parameter("at", fox.position)
	paint.set_shader_parameter("air", smoothstep(0.0, 0.12, minf(part, 1.0 - part)) if jumping else 0.0)
	paint.set_shader_parameter("lift", 1.0 - part * 2.0 if jumping else 0.0)
	paint.set_shader_parameter("stride", show.time * 15.0 if still == 0.0 else 0.35)


func _land(move: Dictionary) -> void:
	var at := Vector2(move.end * SPEED, -move.to)
	if move.what == "stomp":
		chain += 1
		_burst(at, 26, Color(0.55, 0.95, 0.95), 95.0)
		synth.play("stomp", 1.0 + chain * 0.1)
		shake = maxf(shake, 0.35)
		if chain == 3:
			show.moment(90, "3 ghosts in one jump")
	elif move.what == "jump":
		chain = 0
		_burst(at, 9, Color(0.75, 0.66, 0.5), 38.0)


func _move_ghosts(delta: float) -> void:
	for ghost in ghosts:
		if show.time >= ghost.hit:
			ghost.flat = minf(ghost.flat + delta * 3.4, 1.0)
		var calm := clampf((ghost.hit - show.time) * 1.5, 0.0, 1.0)
		var sway := Vector2(sin(show.time * 1.7 + ghost.phase) * 11.0, -2.0 - 2.0 * sin(show.time * 3.0 + ghost.phase)) * calm
		_place(ghost.node, ghost.at + sway)
		ghost.node.material.set_shader_parameter("squash", ghost.flat)
		ghost.node.visible = ghost.flat < 1.0


func _move_king() -> void:
	var age := show.time - KING
	king.visible = age > 0.0
	if age <= 0.0:
		return
	if not king_seen:
		king_seen = true
		show.moment(85, "Then their king wakes up")
		synth.play("king")
		shake = 1.0
	var rise := 1.0 - pow(1.0 - clampf(age / 1.1, 0.0, 1.0), 3.0)
	_place(king, Vector2(fox.position.x + 84.0, lerpf(150.0, 14.0, rise) + sin(show.time * 2.0) * 2.0))
	king.material.set_shader_parameter("rage", smoothstep(0.9, 1.4, age))
	shake = maxf(shake, 0.5 * (1.0 - clampf(absf(age - 1.3) / 0.7, 0.0, 1.0)))


func _move_flies() -> void:
	for i in range(flies.size() - 1, -1, -1):
		if flies[i].home and fox.position.x + 6.0 > flies[i].at.x:
			_burst(flies[i].at, 6, Color(1.0, 0.85, 0.35), 34.0)
			synth.play("fly", 1.0 + 0.06 * (i % 5))
			flies.remove_at(i)


func _move_bits(delta: float) -> void:
	if show.look > 1.8 and rng.randf() < 0.5:
		var tail := fox.position + Vector2(-25, -23)
		bits.append({"at": tail, "speed": Vector2(rng.randf_range(-26, -4), rng.randf_range(-34, -10)), "color": Color(1.0, 0.55, 0.16),
				"life": rng.randf_range(0.5, 1.1), "age": 0.0, "fall": -12.0})
	for i in range(bits.size() - 1, -1, -1):
		var bit := bits[i]
		bit.age += delta
		bit.speed.y += bit.fall * delta
		bit.at += bit.speed * delta
		if bit.age > bit.life:
			bits.remove_at(i)


func _burst(at: Vector2, count: int, color: Color, speed: float) -> void:
	for i in count:
		bits.append({"at": at, "speed": Vector2.from_angle(rng.randf() * TAU) * rng.randf_range(0.25, 1.0) * speed + Vector2(0, -24),
				"color": color, "life": rng.randf_range(0.35, 0.9), "age": 0.0, "fall": 150.0})


func _set_look() -> void:
	RenderingServer.global_shader_parameter_set("look_art", show.part(1))
	RenderingServer.global_shader_parameter_set("look_night", show.part(2))
	RenderingServer.global_shader_parameter_set("seconds", show.clock)
	RenderingServer.global_shader_parameter_set("hero_at", fox.position + Vector2(0, -12))


func _move_camera(delta: float) -> void:
	var screen := get_viewport_rect().size
	var tall := screen.y > screen.x
	var zoom := screen.x / (190.0 if tall else 280.0)
	var view := screen / zoom
	var ending := smoothstep(KING - 0.5, KING + 1.0, show.time)
	camera_y = lerpf(camera_y, fox.position.y * 0.45, minf(delta * 2.5, 1.0))
	var lead := lerpf(-62.0, -50.0, ending) if tall else lerpf(-112.0, -92.0, ending)
	var corner := Vector2(fox.position.x + lead, camera_y - view.y * (0.68 if tall else 0.66))
	corner += Vector2(sin(show.clock * 71.0), sin(show.clock * 83.0)) * shake * shake * 5.0
	world.scale = Vector2.ONE * zoom
	world.position = -corner * zoom
	forest.position = corner
	forest.material.set_shader_parameter("corner", corner)
	forest.material.set_shader_parameter("fear", ending * show.part(2))


func _draw_lights() -> void:
	var night := show.part(2)
	if night > 0.0:
		_light(fox.position + Vector2(-20, -20), 62.0, Color(1.0, 0.45, 0.12, 0.34 * night))
	for fly in flies:
		var dark := _night_at(fly.at)
		if dark > 0.0:
			_light(_float(fly), 13.0, Color(1.0, 0.82, 0.3, 0.55 * dark * (0.6 + 0.4 * sin(show.clock * 4.0 + fly.phase))))
	for ghost in ghosts:
		if ghost.flat < 0.5:
			_light(ghost.node.position + Vector2(0, -12), 34.0, Color(0.2, 0.75, 0.95, 0.3 * _night_at(ghost.at)))
	if king.visible:
		_light(king.position + Vector2(0, -50), 110.0, Color(1.0, 0.12, 0.1, 0.3 * night))


func _light(at: Vector2, radius: float, color: Color) -> void:
	lights.draw_texture_rect(glow, Rect2(at - Vector2.ONE * radius, Vector2.ONE * radius * 2.0), false, color)


# Fireflies and everything that flies for a moment.
func _draw_front(canvas: Node2D) -> void:
	for fly in flies:
		var art := _art_at(fly.at)
		var at := _float(fly)
		if art < 0.4:
			if fly.home:
				canvas.draw_arc(at, 1.6, 0.0, TAU, 10, Color(0.16, 0.17, 0.22, 0.85 - art * 2.0), 0.35, true)
		else:
			var size := 2.0 if fly.home else 1.0
			var bright := lerpf(1.0, 2.2, _night_at(fly.at))
			canvas.draw_rect(Rect2(at.floor(), Vector2(size, size)), Color(1.0 * bright, 0.85 * bright, 0.35 * bright, (art - 0.4) / 0.6))
	for bit in bits:
		var left: float = 1.0 - bit.age / bit.life
		if _art_at(bit.at) < 0.4:
			canvas.draw_line(bit.at, bit.at - bit.speed.normalized() * 2.4 * left, Color(0.16, 0.17, 0.22, 0.8), 0.4, true)
		else:
			var color: Color = bit.color * lerpf(1.0, 2.0, show.part(2))
			color.a = 1.0
			canvas.draw_rect(Rect2(bit.at.floor(), Vector2.ONE * (2.0 if left > 0.5 else 1.0)), color)


func _float(fly: Dictionary) -> Vector2:
	return fly.at + Vector2(sin(show.clock * 1.3 + fly.phase), cos(show.clock * 1.9 + fly.phase)) * (1.0 if fly.home else 6.0)


func _art_at(at: Vector2) -> float:
	return show.passed(1, at.distance_to(fox.position) / 230.0)


func _night_at(at: Vector2) -> float:
	return show.passed(2, at.distance_to(fox.position) / 230.0)


func _sprite(shader: String, area: Rect2) -> Node2D:
	var node := Polygon2D.new()
	node.polygon = [area.position, Vector2(area.end.x, area.position.y), area.end, Vector2(area.position.x, area.end.y)]
	node.material = _material(shader)
	world.add_child(node)
	return node


func _place(node: Node2D, at: Vector2) -> void:
	node.position = at
	node.material.set_shader_parameter("at", at)


func _material(shader: String) -> ShaderMaterial:
	var paint := ShaderMaterial.new()
	paint.shader = load(shader)
	return paint


func _make_sounds() -> void:
	add_child(synth)
	synth.add_change()
	synth.add("jump", 0.22, func(t: float) -> float: return signf(sin(TAU * (260.0 + 900.0 * t) * t)) * exp(-t * 14.0) * 0.16)
	synth.add("fly", 0.3, func(t: float) -> float: return signf(sin(TAU * (1046.5 if t < 0.06 else 1568.0) * t)) * exp(-t * 12.0) * 0.1)
	synth.add("stomp", 0.35, func(t: float) -> float:
		return signf(sin(TAU * (420.0 - 900.0 * t) * t)) * exp(-t * 12.0) * 0.28 + randf_range(-1, 1) * exp(-t * 30.0) * 0.25)
	synth.add("king", 2.4, func(t: float) -> float:
		return (tanh(sin(TAU * (62.0 - t * 9.0) * t + sin(t * 70.0) * 2.0) * 3.0) * 0.4 + randf_range(-1, 1) * 0.1) * sin(PI * minf(t / 2.4, 1.0)))
	var tune := func(t: float) -> float: # A plain little melody.
		var note: float = [440.0, 523.25, 659.25, 523.25, 392.0, 493.88, 587.33, 493.88][int(t * 4.0) % 8]
		return signf(sin(TAU * note * t)) * exp(-fmod(t, 0.25) * 9.0) * 0.08
	var bass := func(t: float) -> float:
		var note: float = [110.0, 110.0, 98.0, 98.0][int(t) % 4]
		var drum := sin(TAU * (60.0 - 60.0 * fmod(t, 0.5)) * fmod(t, 0.5)) * exp(-fmod(t, 0.5) * 12.0) * 0.45
		return signf(sin(TAU * note * t)) * exp(-fmod(t, 0.25) * 6.0) * 0.12 + drum
	var deep := func(t: float) -> float:
		var note: float = [55.0, 65.41][int(t / 2.0) % 2]
		return (sin(TAU * note * t) + sin(TAU * note * 1.5 * t) * 0.5 + sin(TAU * note * 4.02 * t) * 0.2) * 0.2
	for layer: Callable in [tune, bass, deep]:
		synth.add_layer(4.0, layer)

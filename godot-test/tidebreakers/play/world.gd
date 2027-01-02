extends Node3D
# The sea wall: three keepers against three waves of machines.
#   Play it: the mouse aims, the left button shoots, Space or the right button ducks, 1 2 3 change who
#   you lead, Q is the team attack, R starts again, and Esc quits.
#   --bot=hold and --bot=duck play by themselves and say who won, to check that ducking matters.
#     --seed=7 gives them another fight, and --hard=2.5 stronger machines.
#   --speed plays the fixed scene as fast as the computer can, and says how many pictures per second.
#   --film plays a fixed scene and quits. --still=<seconds>,... <folder> saves pictures of that scene.

const WAVES := [
	["WAVE 1", "Gulls. Shoot the red eye.", ["gull", "gull", "gull", "gull", "gull"]],
	["WAVE 2", "Shellbacks. Break the shield, or wait until it opens.", ["shellback", "shellback", "gull", "gull", "gull"]],
	["WAVE 3", "The Bellcrab. Duck when the ring closes.", ["bellcrab", "gull", "gull", "gull"]],
]
# The fixed scene: when each part begins. The fights in it are real, only led by the program.
const SCENES := [[0.0, "faces"], [4.5, "arrive"], [7.0, "maren"], [11.4, "berit"], [16.2, "ione"], [20.6, "crab"], [22.6, "both"], [26.6, "team"], [31.4, "last"]]
const END := 36.4
# How much more the machines take and give in play than in the clip. Found with --bot.
const HARD := 3.2

var squad := Squad.new()
var effects := Effects.new()
var hud := Hud.new()
var foes: Array[Foe] = []
var camera := Camera3D.new()
var air := Environment.new()
var sky := ShaderMaterial.new()
var ground_look := ShaderMaterial.new()
var bolt_light := DirectionalLight3D.new()
var beam := Node3D.new()
var face_light := OmniLight3D.new()
var film := false
var stills: PackedFloat64Array = []
var folder := ""
var bot := "" # "hold" only shoots, and "duck" also ducks at a warning.
var clock := 0.0
var bolt := 0.0
var balls: Array[Dictionary] = [] # Shells and bolts on their way to the keepers.
var wave := -1
var hard := HARD
var rest := 2.0 # Seconds until the next wave.
var over := false
var stand := Vector3.ZERO # Where the camera stands. It glides when the player changes the leader.
var away := Vector2.ZERO
var hold := 0.0 # The short stop after a hard hit.
var done := {}
var times: PackedFloat32Array = [] # How long each picture took.


func _ready() -> void:
	for arg in OS.get_cmdline_user_args():
		film = film or arg == "--film"
		if arg == "--speed":
			film = true
			DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
		if arg.begins_with("--bot="):
			bot = arg.trim_prefix("--bot=")
		if arg.begins_with("--still="):
			film = true
			stills = arg.trim_prefix("--still=").split_floats(",")
		elif not arg.begins_with("--"):
			folder = arg
	_make_air()
	_make_place()
	effects.eye = camera
	add_child(effects)
	squad.effects = effects
	for arg in OS.get_cmdline_user_args(): # Another seed gives the bots another fight.
		if arg.begins_with("--seed="):
			effects.rng.seed = int(arg.trim_prefix("--seed="))
		if arg.begins_with("--hard="):
			hard = float(arg.trim_prefix("--hard="))
	squad.foes = foes
	add_child(squad)
	Looks.set_air(Color(0.66, 0.72, 0.92), 0.92)
	add_child(camera)
	# A soft light beside the camera, so that a face can be read when it is close.
	face_light.light_color = Color(0.86, 0.92, 1.0)
	face_light.omni_range = 4.0
	face_light.position = Vector3(-1.5, 0.55, -0.5)
	face_light.shadow_enabled = false
	camera.add_child(face_light)
	face_light.light_energy = 0.0
	camera.near = 0.05
	camera.far = 260.0
	camera.make_current()
	var screen := CanvasLayer.new()
	add_child(screen)
	hud.squad = squad
	hud.effects = effects
	hud.camera = camera
	screen.add_child(hud)
	for one in squad.people:
		one.settle()
	stand = squad.leader().position
	squad.swapped.connect(func() -> void:
		hud.pop = 1.0
		effects.sounds.play("swap"))
	if not film or OS.get_cmdline_user_args().has("--speed"):
		_go_fast()
	if not film:
		Input.mouse_mode = Input.MOUSE_MODE_CONFINED_HIDDEN
		Input.warp_mouse(get_viewport().get_visible_rect().size / 2.0)
	await get_tree().create_timer(0.3).timeout
	hud.take_faces()


# A clip may take its time, but play has to be smooth. The picture is drawn smaller and then made
# sharp again, and the costly mirror effect on wet ground is off. Measured on an M1 Pro: 65 pictures
# per second instead of 32, together with lighter models.
func _go_fast() -> void:
	air.ssr_enabled = false
	var view := get_viewport()
	view.msaa_3d = Viewport.MSAA_2X
	view.scaling_3d_mode = Viewport.SCALING_3D_MODE_METALFX_SPATIAL if OS.get_name() == "macOS" else Viewport.SCALING_3D_MODE_FSR
	view.scaling_3d_scale = 0.67


func _make_air() -> void:
	var world := WorldEnvironment.new()
	sky.shader = load("res://look/storm.gdshader")
	air.background_mode = Environment.BG_SKY
	air.sky = Sky.new()
	air.sky.sky_material = sky
	air.sky.process_mode = Sky.PROCESS_MODE_REALTIME # The clouds move, so the cheap way is a must.
	air.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	air.ambient_light_energy = 1.0
	air.tonemap_mode = Environment.TONE_MAPPER_LINEAR # A film look would dull the flat colours.
	air.ssao_enabled = true
	air.ssao_radius = 0.5
	air.ssr_enabled = true
	air.ssr_max_steps = 24
	air.glow_enabled = true
	air.glow_intensity = 0.55
	air.glow_bloom = 0.03
	air.glow_hdr_threshold = 1.1
	air.fog_enabled = true
	air.fog_light_color = Color(0.20, 0.33, 0.42)
	air.fog_density = 0.017
	air.fog_sky_affect = 0.25
	air.adjustment_enabled = true
	air.adjustment_contrast = 1.04
	air.adjustment_saturation = 1.08
	world.environment = air
	add_child(world)
	# Cold light from the clouds, and a strong edge from behind her.
	for light: Array in [[Vector3(-42, 148, 0), Color(0.74, 0.82, 1.0), 0.62], [Vector3(-20, -28, 0), Color(1.0, 0.70, 0.42), 0.55]]:
		var sun := DirectionalLight3D.new()
		sun.rotation_degrees = light[0]
		sun.light_color = light[1]
		sun.light_energy = light[2]
		sun.shadow_enabled = true
		sun.shadow_normal_bias = 1.4
		sun.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
		sun.directional_shadow_max_distance = 16.0
		add_child(sun)
	bolt_light.rotation_degrees = Vector3(-35, 200, 0)
	bolt_light.light_color = Color(0.75, 0.86, 1.0)
	bolt_light.light_energy = 0.0
	add_child(bolt_light)


func _make_place() -> void:
	add_child(Looks.model("res://models/pier.glb"))
	var city := Looks.model("res://models/city.glb")
	add_child(city)
	var behind := Looks.model("res://models/city.glb") # The same houses, seen from the other end.
	behind.rotation_degrees.y = 168
	behind.position = Vector3(-10, 0, -16)
	add_child(behind)
	for house: GeometryInstance3D in city.find_children("*", "GeometryInstance3D", true, false) + behind.find_children("*", "GeometryInstance3D", true, false):
		house.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF # Too far away to see.
	var ground := MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(9.6, 34)
	ground.mesh = plane
	ground.position = Vector3(0, 0, 8)
	ground.material_override = ground_look
	ground_look.shader = load("res://look/ground.gdshader")
	add_child(ground)
	for side in [-1.0, 1.0]:
		var edge := MeshInstance3D.new()
		var box := BoxMesh.new()
		box.size = Vector3(0.45, 2.6, 34)
		edge.mesh = box
		edge.position = Vector3(4.8 * side, -1.22, 8)
		edge.material_override = ground.material_override
		add_child(edge)
	var sea := MeshInstance3D.new()
	var water := PlaneMesh.new()
	water.size = Vector2(300, 300)
	water.subdivide_width = 200
	water.subdivide_depth = 200
	sea.mesh = water
	sea.position = Vector3(0, -1.5, 15)
	sea.material_override = ShaderMaterial.new()
	sea.material_override.shader = load("res://look/sea.gdshader")
	add_child(sea)
	beam.position = Vector3(-9, 23, 62)
	add_child(beam)
	for turn in [0.0, PI]:
		var cone := MeshInstance3D.new()
		var shape := CylinderMesh.new()
		shape.top_radius = 0.7
		shape.bottom_radius = 6.5
		shape.height = 90.0
		shape.cap_top = false
		shape.cap_bottom = false
		cone.mesh = shape
		cone.material_override = ShaderMaterial.new()
		cone.material_override.shader = load("res://look/beam.gdshader")
		cone.basis = Basis(Vector3.UP, turn) * Basis(Vector3.RIGHT, -PI / 2)
		cone.position = cone.basis * Vector3(0, -45, 0)
		cone.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		beam.add_child(cone)
	var rain := MultiMeshInstance3D.new()
	var drops := MultiMesh.new()
	var quad := QuadMesh.new()
	quad.size = Vector2(0.007, 0.55)
	drops.transform_format = MultiMesh.TRANSFORM_3D
	drops.mesh = quad
	drops.instance_count = 2600
	rain.multimesh = drops
	rain.name = "Rain"
	rain.material_override = ShaderMaterial.new()
	rain.material_override.shader = load("res://look/rain.gdshader")
	rain.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	rain.custom_aabb = AABB(Vector3(-100, -50, -100), Vector3(200, 100, 200))
	add_child(rain)


func _once(name: String, at: float) -> bool:
	if clock < at or done.has(name):
		return false
	done[name] = true
	return true


func _physics_process(delta: float) -> void:
	if hold > 0.0: # Everything stands still for a moment, so that a hard hit is felt.
		hold -= delta
		delta *= 0.15
	clock += delta
	for foe in foes:
		foe.target = squad.leader().global_position + Vector3(0, 1.35, 0)
	if film:
		_play_scene(delta)
	else:
		_play(delta)
	_move_balls(delta)
	_warnings()
	_sweep()
	_wet_feet()
	effects.move(delta)
	beam.rotation = Vector3(0.05, clock * 0.55 + 2.2, 0)
	if effects.rng.randf() < delta * 0.16 or _once("bolt", 7.9) or _once("bolt2", 4.3):
		bolt = 0.5
	bolt = maxf(bolt - delta * 2.4, 0.0)
	var flicker := bolt * (0.6 + 0.4 * sin(clock * 70.0))
	sky.set_shader_parameter("bolt", flicker)
	bolt_light.light_energy = flicker * 1.5
	if film and clock >= END and stills.is_empty():
		if OS.get_cmdline_user_args().has("--speed"):
			_say_speed()
		get_tree().quit()


func _say_speed() -> void:
	var sum := 0.0
	for one in times:
		sum += one
	var slow := times.duplicate()
	slow.sort()
	print("%.0f pictures per second, and %.0f in the slowest hundredth" % [times.size() / sum, 1.0 / slow[int(slow.size() * 0.99)]])


# A heavy shot says that it comes, so that ears alone are enough to duck. Calm music before the fight, drums in
# it, and the tune when the Bellcrab is there.
func _warnings() -> void:
	var big := false
	for foe in foes:
		big = big or foe is Bellcrab
		if foe is Gull:
			continue
		if foe.charge > 0.05 and not foe.warned:
			effects.sounds.play("warn", foe.weak())
		foe.warned = foe.charge > 0.05
	var fight := not foes.is_empty() and foes.any(func(f: Foe) -> bool: return not f.dead)
	if film and clock < SCENES[1][0] + 1.5:
		effects.sounds.layers(1.7, 0.0, 0.0) # The clip has to be heard from its first second.
		return
	if film and clock > 32.3: # Only the last chord is left.
		effects.sounds.layers(0.35 if clock < 34.5 else 0.0, 0.0, 0.0)
		return
	effects.sounds.layers(1.0 if not fight else 0.55, 1.0 if fight else 0.0, 1.0 if big or squad.strike >= 0.0 or (film and clock > 31.0) else 0.0)


func _wet_feet() -> void:
	var feet: Array[Vector4] = []
	for foe in foes:
		if foe is Bellcrab:
			for foot: Vector3 in foe.feet:
				feet.append(Vector4(foot.x, foot.y, foot.z, 0.30))
	for side in ["l", "r"]:
		var one := squad.leader()
		var ankle := one.global_transform * one.rig.at("foot." + side).origin
		feet.append(Vector4(ankle.x, ankle.y - 0.09, ankle.z + 0.05, 0.22))
	while feet.size() < 6:
		feet.append(Vector4(0, -50, 0, 0.1))
	ground_look.set_shader_parameter("feet", feet.slice(0, 6))


func bring(kinds: Array) -> void:
	var counts := {}
	for kind: String in kinds:
		var n: int = counts.get(kind, 0)
		counts[kind] = n + 1
		var foe: Foe
		match kind:
			"gull":
				foe = Gull.new()
				foe.position = Vector3(-14.0 + n * 1.5, 7.0 + n, 30.0 + n * 2.0)
				foe.place = float(n) / 5.0
				foe.home = Vector3(-0.7, 3.5, 9.5)
				foe.next = 3.5 + n * 0.9
			"shellback":
				foe = Shellback.new()
				foe.goal = Vector3([-1.5, 2.0, 0.0][n % 3], 0, [6.8, 8.2, 10.0][n % 3])
				foe.position = foe.goal + Vector3(0.5, 0, 11.0)
				foe.next = 2.2 + n * 1.6
			"bellcrab":
				foe = Bellcrab.new()
				foe.position = Vector3(-0.5, 0, 17.0)
				foe.rotation.y = PI
		foe.effects = effects
		foe.hard = 1.0 if film else hard
		foe.fired.connect(_fired)
		foe.fell.connect(_fell)
		add_child(foe)
		foes.append(foe)
		if foe is Bellcrab:
			foe.feet.clear()
			for i in 4:
				foe.feet.append(foe.to_global(foe._home(i)))
	Looks.set_air(Color(0.66, 0.72, 0.92), 0.92)


func _fell(foe: Foe) -> void:
	hold = maxf(hold, 0.05 if foe is Gull else 0.10)
	if foe is Gull:
		effects.blast(foe.global_position, 0.5)


func _sweep() -> void:
	for i in range(foes.size() - 1, -1, -1):
		if foes[i].gone:
			foes[i].queue_free()
			foes.remove_at(i)


# A machine shoots at the leader, or sometimes at one of the others.
func _fired(foe: Foe, from: Vector3, kind: String) -> void:
	var at := squad.lead
	if effects.rng.randf() < 0.35:
		at = effects.rng.randi_range(0, 2)
	if squad.life[at] <= 0.0:
		at = squad.lead
	var to := squad.people[at].position + Vector3(effects.rng.randf_range(-0.25, 0.25), 1.25, 0.3)
	var shell := kind == "shell"
	if shell:
		to.z = 1.05
		to.y = 1.05
		effects.light(from, Color(1.0, 0.5, 0.15), 6.0)
		for i in 8:
			effects.add("smoke", from, (to - from).normalized() * effects.rng.randf_range(1, 5) + effects.any(), effects.rng.randf_range(0.5, 1.1), 0.25, Color(0.26, 0.24, 0.24, 0.5), {"grow": 1.1})
	effects.sounds.play("mortar" if shell else "bolt", from, -2.0 if shell else 0.0)
	effects.muzzle(from, (to - from).normalized(), Color(1.0, 0.45, 0.15), 1.5 if shell else 0.5)
	balls.append({"from": from, "to": to, "age": 0.0, "long": from.distance_to(to) / (9.5 if shell else 17.0), "shell": shell, "who": at, "hard": foe.hard})
	if shell and at != squad.lead or film:
		squad.hide[at] = maxf(squad.hide[at], balls[-1].long + 0.5) if shell else squad.hide[at]


func _move_balls(delta: float) -> void:
	for i in range(balls.size() - 1, -1, -1):
		var ball := balls[i]
		ball.age += delta
		var t: float = ball.age / ball.long
		var at: Vector3 = ball.from.lerp(ball.to, t)
		if ball.shell:
			at += Vector3.UP * sin(t * PI) * 1.1
			effects.add("spark", at, Vector3.ZERO, 0.05, 0.9, Color(3.4, 1.3, 0.3))
			effects.add("spark", at, effects.any(), 0.4, 0.10, Color(3, 1.0, 0.2), {"fall": 2.0})
			effects.add("smoke", at, effects.any() * 0.2, 0.6, 0.16, Color(0.22, 0.2, 0.2, 0.55), {"grow": 0.5})
		else:
			effects.add("spark", at, (ball.to - ball.from).normalized() * 0.01, 0.04, 0.16, Color(3.4, 0.9, 0.3), {"long": 6.0})
		if t < 1.0:
			continue
		balls.remove_at(i)
		if ball.shell:
			effects.blast(ball.to, 1.0)
			for who in 3:
				if absf(squad.people[who].position.x - ball.to.x) < 1.3:
					squad.damage(who, (34.0 if who == ball.who else 12.0) * ball.hard)
		else:
			effects.hit(ball.to, (ball.to - ball.from).normalized(), "body")
			squad.damage(ball.who, 7.0 * ball.hard)


func _unhandled_input(event: InputEvent) -> void:
	if film or not (event is InputEventKey and event.pressed and not event.echo):
		return
	match event.physical_keycode:
		KEY_ESCAPE:
			get_tree().quit()
		KEY_R:
			Looks.made.clear()
			get_tree().reload_current_scene()
		KEY_1, KEY_2, KEY_3:
			squad.swap(event.physical_keycode - KEY_1)
		KEY_Q, KEY_A:
			squad.team_attack()


func _bot(delta: float) -> void:
	if bot == "duck":
		for ball in balls:
			if ball.who == squad.lead or ball.shell:
				squad.hide[squad.lead] = 0.25
	squad.think(delta, true)
	squad.team_attack()
	_waves(delta)
	if over:
		print("%s: %s after %d seconds in wave %d, life %s" % [bot, hud.ending, clock, wave + 1, squad.life])
		get_tree().quit()


func _play(delta: float) -> void:
	if bot:
		_bot(delta)
		return
	var size := get_viewport().get_visible_rect().size
	hud.mark = get_viewport().get_mouse_position().clamp(Vector2.ZERO, size)
	var one := squad.leader()
	var from := camera.project_ray_origin(hud.mark)
	var way := camera.project_ray_normal(hud.mark)
	var seen := squad.seek(from + way * 2.5, way) # Not the wall right in front of her.
	if squad.strike < 0.0:
		one.aim = one.aim.lerp(seen.at, 1.0 - exp(-24.0 * delta))
		one.ducking = Input.is_key_pressed(KEY_SPACE) or Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT)
		if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) and squad.can_shoot(squad.lead):
			squad.shoot(squad.lead, seen.at)
			if seen.foe:
				hud.hit_time = 1.0
	squad.think(delta, false)
	hud.show_fight = 1.0
	away = away.lerp((hud.mark / size - Vector2(0.5, 0.5)) * 2.0, 1.0 - exp(-10.0 * delta))
	_waves(delta)
	if squad.strike >= 0.0:
		_strike_camera()
	else:
		_behind(delta, away)


func _waves(delta: float) -> void:
	if over:
		return
	if squad.lost():
		over = true
		hud.ending = "THE WALL HAS FALLEN"
		effects.sounds.play("lost")
	if foes.is_empty() and balls.is_empty():
		rest -= delta
		if rest <= 0.0:
			wave += 1
			rest = 2.5
			if wave >= WAVES.size():
				over = true
				hud.ending = "THE WALL HOLDS"
				effects.sounds.play("won")
				for one in squad.people:
					one.head_to = camera.global_position
				return
			hud.say(WAVES[wave][0], WAVES[wave][1])
			bring(WAVES[wave][2])
			for i in 3: # A short rest heals a little.
				if squad.life[i] > 0.0:
					squad.life[i] = minf(squad.life[i] + 25.0, Squad.LIFE)


# Over the shoulder of the one who is led. She stands at the side and never covers what she aims at.
func _behind(delta: float, look: Vector2) -> void:
	var one := squad.leader()
	stand = stand.lerp(one.position, 1.0 - exp(-7.0 * delta))
	_camera(stand + Vector3(-0.66 - look.x * 0.12, 1.93 - one.duck * 0.25, -2.15), Vector3(stand.x * 0.55 - 0.45 - look.x * 1.2, 1.95 - look.y * 0.7, 9.0), 52.0)


# First their faces, one after the other, and then the whole place.
func _strike_camera() -> void:
	var t := squad.strike
	if t < 1.75:
		var k := clampf(t / 1.75, 0.0, 1.0)
		var x := lerpf(-2.7, 2.5, smoothstep(0.0, 1.0, k))
		face_light.light_energy = 0.45
		_camera(Vector3(x + 0.55, 1.42, 1.72), Vector3(x - 0.1, 1.44, 0.0), 42.0)
	else:
		face_light.light_energy = 0.0
		_camera(Vector3(-1.15, 2.25 + (t - 1.75) * 0.10, -4.0 + (t - 1.75) * 0.25), Vector3(0.1, 1.75, 8.0), 52.0)


# The program leads the team here, but each shot and hit is real.
func _play_scene(delta: float) -> void:
	var name := ""
	var start := 0.0
	for scene: Array in SCENES:
		if clock >= scene[0]:
			name = scene[1]
			start = scene[0]
	var t := clock - start
	var fight := name in ["maren", "berit", "ione", "both"]
	face_light.light_energy = 0.45 if name in ["faces", "last"] else 0.0
	hud.show_fight = 1.0 if fight else 0.0
	if name not in ["faces", "arrive", "last"] and not (name == "crab" and t < 1.6):
		squad.think(delta, true)
	match name:
		"faces":
			var i := mini(int(t / 1.5), 2)
			var who: int = [1, 0, 2][i]
			var k := t - i * 1.5
			if _once("face%d" % i, i * 1.5):
				hud.name_of(who)
				effects.sounds.play("swap", Vector3.INF, 3.0)
				effects.sounds.play("stomp", Vector3.INF, 4.0)
				squad.lead = who
				for n in 3:
					squad.people[n].show_near(n == who)
			for one in squad.people:
				one.aim = Vector3(one.position.x * 0.5 + 1.0, 1.9, 10)
				one.ready_to_shoot = smoothstep(0.15, 0.75, k) if one == squad.people[who] else 1.0
				one.head_to = Vector3(one.position.x + 1.4, 1.75, 9) if k < 0.8 else Vector3.INF
				one.blink = 9.0 # A first picture with shut eyes is a pity.
				one.was_to = one.head_to
			var at := squad.people[who].position
			var big: float = squad.people[who].about.size
			var turn := lerpf(0.72, 0.48, k / 1.5)
			var far := lerpf(1.05, 1.35, smoothstep(0.0, 1.5, k))
			_camera(at + Vector3(sin(turn) * far, 1.50 * big, cos(turn) * far), at + Vector3(0.10, 1.45 * big, 0), 38.0)
		"arrive":
			if _once("come", start):
				squad.lead = 1
				for n in 3:
					squad.people[n].show_near(n == 1)
				stand = squad.leader().position
				bring(["gull", "gull", "gull", "gull", "gull", "shellback"])
				for foe in foes:
					foe.next += 1.5
				hud.say("WAVE 1", "They come from the sea.")
			_camera(Vector3(-1.2 + t * 0.15, 0.55 + t * 0.1, 2.4), Vector3(0.2, 2.2, 9.5), 50.0)
		"maren", "berit", "ione", "both":
			if _once("lead " + name, start):
				squad.swap({"maren": 1, "berit": 0, "ione": 2, "both": 1}[name])
			if name == "berit" and _once("more", start + 0.1):
				bring(["shellback", "shellback"])
				for foe in foes:
					if foe is Shellback:
						foe.position.z = minf(foe.position.z, foe.goal.z + 5.0)
			if name == "ione" and _once("gulls", start + 0.1):
				bring(["gull", "gull", "gull", "gull"])
				for foe in foes:
					if foe is Gull:
						foe.position.z -= 12.0
			var seen := camera.unproject_position(squad.leader().aim)
			hud.mark = hud.mark.lerp(seen, 1.0 - exp(-14.0 * delta))
			var size := get_viewport().get_visible_rect().size
			away = away.lerp(((seen / size - Vector2(0.5, 0.5)) * 1.2).clampf(-0.8, 0.8), 1.0 - exp(-2.5 * delta))
			_behind(delta, away)
		"crab":
			if _once("big", start):
				bring(["bellcrab"])
				hud.say("WARNING", "BELLCRAB")
				foes[-1].position.z = 12.5
				foes[-1].next = 2.4
			_camera(Vector3(-1.9 + t * 0.15, 0.42, 3.4), Vector3(0.7, 1.45, 8.8), 46.0)
		"team":
			if _once("attack", start):
				squad.gauge = 1.0
				squad.team_attack()
			if squad.strike >= 0.0:
				_strike_camera()
			if t < 3.9: # It has to stand until the last ray hits.
				for foe in foes:
					foe.life = maxf(foe.life, 20.0)
			if _once("finish", start + 4.0): # The clip has to end, so what is left falls now.
				for foe in foes:
					foe.take(999.0, "body", foe.middle())
		"last":
			# They turn their backs on the burning street and come together for the last picture.
			var eye := Vector3(0.10 - t * 0.10, 1.38, -4.75 + t * 0.10)
			if _once("turn", start):
				for i in 3:
					var one := squad.people[i]
					squad.life[i] = 0.0 # Nobody thinks about shooting any more.
					one.position = [Vector3(1.0, 0, -0.45), Vector3(0, 0, -0.75), Vector3(-1.2, 0, -0.45)][i]
					one.rotation.y = PI + [0.22, 0.0, -0.22][i]
					# Each stands in her own way: Berit with the mortar up, Maren calm, Ione with the lance to her side.
					one.ready_to_shoot = [0.30, 0.0, 0.30][i]
					one.aim = one.to_global([Vector3(11.0, 13.0, -1.0), Vector3(0, 1, 9), Vector3(9.0, -1.0, 2.0)][i])
					one.ducking = false
					one.head_to = eye
					one.show_near(true)
					one.settle()
			for one in squad.people:
				one.ducking = false
				one.head_to = eye
			if _once("name", start + 1.1):
				effects.sounds.play("won")
				hud.say("TIDEBREAKERS", "Three keepers. One wall.")
			if t > 1.2:
				hud.title_age = minf(hud.title_age, 1.5) # It stays.
			_camera(eye, Vector3(-0.15, 1.16, 0.0), 38.0)


func _camera(at: Vector3, to: Vector3, lens: float) -> void:
	var wobble := Vector3(sin(clock * 0.9), sin(clock * 1.3 + 1.0), 0) * 0.008
	wobble += Vector3(sin(clock * 53.0), sin(clock * 61.0), 0) * 0.055 * effects.shake * effects.shake
	camera.position = at + wobble
	camera.look_at(to + wobble * 2.0)
	camera.fov = lens


func _process(delta: float) -> void:
	if clock > 1.0:
		times.append(delta)
	# Between two stills nothing has to be drawn. This only works with --fixed-fps.
	if folder == "":
		_rain()
		return
	RenderingServer.render_loop_enabled = false
	get_viewport().disable_3d = true
	Rig.asleep = stills.is_empty() or clock < stills[0] - 0.05
	if stills.size() > 0 and clock >= stills[0]:
		_rain()
		set_process(false)
		RenderingServer.render_loop_enabled = true
		get_viewport().disable_3d = false
		get_tree().paused = true
		for i in 3:
			await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/still-%05.2f.png" % [folder, stills[0]])
		stills.remove_at(0)
		get_tree().paused = false
		set_process(true)
		if stills.is_empty():
			get_tree().quit()


# Rain falls in a box around the camera.
func _rain() -> void:
	var rain: MultiMesh = $Rain.multimesh
	var way := Vector3(0.14, -1.0, -0.05).normalized()
	var view := camera.global_basis.z
	var right := way.cross(view).normalized()
	var basis_now := Basis(right, way, right.cross(way))
	for i in rain.instance_count:
		var seed := Vector3(fposmod(i * 0.7548, 1.0), fposmod(i * 0.5698 + i * 0.00013, 1.0), fposmod(i * 0.3819 + i * 0.0007, 1.0))
		var box := Vector3(13, 8, 15)
		var p := seed * box + way * clock * (11.0 + 3.0 * seed.x)
		var near := camera.global_position - camera.global_basis.z * 7.0 - box / 2.0
		p = Vector3(fposmod(p.x - near.x, box.x), fposmod(p.y - near.y, box.y), fposmod(p.z - near.z, box.z)) + near
		rain.set_instance_transform(i, Transform3D(basis_now, p))

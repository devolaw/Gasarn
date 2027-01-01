extends Node3D
# "Last Torch": one staged fight that can show every step of its own making. It tests the share videos.
#
#   --demo       plays the fight as it looks now, then quits
#   --making-of  plays the same fight in one unbroken shot, while grey boxes grow into people and
#                day turns into night, then quits
#
# Both print what the share tool needs, in seconds of the video:
#   LOOK <second> <step>                              the game starts to change into this step
#   MOMENT <second> <score from 0 to 100> <what happened>

const STEP := 3 # The newest step of this version: 1 = grey boxes, 2 = characters, 3 = night.
const ISLAND := 15.0
const HUT := Vector3(-6.4, 0, -4.6)
const BARREL := Vector3(3.5, 0, -3.9)
const FIRE := Vector3(-3.9, 0, -1.7)
# Moments of the fight, in game seconds.
const BLAST := 9.0
const BOSS := 10.7
const FINISH := 13.2

var making_of := "--making-of" in OS.get_cmdline_user_args()
var rng := RandomNumberGenerator.new()
var clock := 0.0 # Seconds of video. It runs on while the fight goes into slow motion.
var time := 0.0 # Seconds of the fight.
var look := 1.0 # 1 = boxes, 2 = day, 3 = night. Everything in between is a change.
var announced := 0
var camera := Camera3D.new()
var sun := DirectionalLight3D.new()
var air := Environment.new()
var sky := ShaderMaterial.new()
var fire := OmniLight3D.new()
var flash := OmniLight3D.new()
var flames: Array[Node3D] = []
var hero: Node3D
var brute: Node3D
var boss: Node3D
var barrel: Node3D
var zombies: Array[Dictionary] = []
var bits: Array[Dictionary] = []
var next_shot := 0.25
var recoil := 0.0
var flinch := 0.0
var shake := 0.0
var blasted := false
var landed := false
var sounds: Dictionary = {}
var music: Array[AudioStreamPlayer] = []


func _ready() -> void:
	rng.seed = 11
	for wave in ["wave_look", "wave_night"]:
		RenderingServer.global_shader_parameter_add(wave, RenderingServer.GLOBAL_VAR_TYPE_FLOAT, 0.0)
	RenderingServer.global_shader_parameter_add("wave_center", RenderingServer.GLOBAL_VAR_TYPE_VEC3, Vector3.ZERO)
	_make_sky()
	_make_island()
	hero = _person({"cloth": Color(0.78, 0.3, 0.1), "legs": Color(0.13, 0.15, 0.21), "skin": Color(0.85, 0.58, 0.42),
			"grey": 0.72, "gun": true})
	brute = _person({"cloth": Color(0.24, 0.13, 0.12), "legs": Color(0.12, 0.12, 0.13), "skin": Color(0.4, 0.58, 0.28),
			"grey": 0.3, "armor": true})
	brute.scale = Vector3(1.75, 1.6, 1.75)
	boss = _person({"cloth": Color(0.1, 0.13, 0.1), "legs": Color(0.08, 0.09, 0.08), "skin": Color(0.26, 0.4, 0.2),
			"grey": 0.3, "armor": true})
	boss.scale = Vector3.ONE * 3.9
	boss.visible = false
	var glare := OmniLight3D.new() # Lights the boss from below.
	glare.light_color = Color(1.0, 0.35, 0.12)
	glare.light_energy = 9.0
	glare.omni_range = 11.0
	glare.position = Vector3(0.4, 0.3, -1.1)
	boss.add_child(glare)
	for i in 26:
		_add_zombie(i)
	flash.light_color = Color(1.0, 0.75, 0.4)
	flash.omni_range = 16.0
	flash.light_energy = 0.0
	add_child(flash)
	add_child(camera)
	_make_sounds()
	_set_look()


func _physics_process(delta: float) -> void:
	clock += delta
	if making_of:
		_follow_script(delta)
	else:
		look = STEP
		time += delta
	_set_look()
	_move_hero(delta)
	_move_brute()
	for zombie in zombies:
		_move_zombie(zombie, delta)
	if time >= next_shot and time < BLAST - 0.05:
		_shoot()
	if time >= BLAST and not blasted:
		_explode()
	if time >= BOSS:
		_move_boss()
	_move_bits(delta * _speed())
	recoil = maxf(recoil - delta * 6.0, 0.0)
	flinch = maxf(flinch - delta * 4.0, 0.0)
	shake = maxf(shake - delta * 1.2, 0.0)
	flash.light_energy = maxf(flash.light_energy - delta * 75.0, 0.0)
	_move_camera()
	if time >= FINISH and (making_of or "--demo" in OS.get_cmdline_user_args()):
		get_tree().quit()


# The making-of: when each change starts, and how long it takes. The fight slows down for it.

const CHANGES := [
	{"at": 1.5, "long": 0.9, "from": 3.0, "to": 1.0}, # The finished game falls back into boxes.
	{"at": 4.2, "long": 3.0, "from": 1.0, "to": 2.0},
	{"at": 9.0, "long": 3.0, "from": 2.0, "to": 3.0},
]


func _follow_script(delta: float) -> void:
	look = CHANGES[0].from
	for i in CHANGES.size():
		var change: Dictionary = CHANGES[i]
		if clock >= change.at:
			look = lerpf(change.from, change.to, minf((clock - change.at) / change.long, 1.0))
			if announced == i:
				announced += 1
				print("LOOK %.2f %d" % [clock, change.to])
				_play("change", 1.0 if i > 0 else 1.5)
	time += delta * _speed()


func _speed() -> float:
	if not making_of:
		return 1.0
	var slow := 0.0
	for change: Dictionary in CHANGES:
		var middle: float = change.at + change.long * 0.5
		slow = maxf(slow, 1.0 - smoothstep(change.long * 0.35, change.long * 0.7, absf(clock - middle)))
	return lerpf(1.0, 0.4, slow)


func _set_look() -> void:
	var changed := clampf(look - 1.0, 0.0, 1.0)
	var night := clampf(look - 2.0, 0.0, 1.0)
	RenderingServer.global_shader_parameter_set("wave_look", changed)
	RenderingServer.global_shader_parameter_set("wave_night", night)
	if hero:
		RenderingServer.global_shader_parameter_set("wave_center", hero.position)
	var soft := smoothstep(0.1, 0.9, night)
	sky.set_shader_parameter("look", smoothstep(0.1, 0.9, changed))
	sky.set_shader_parameter("night", soft)
	sun.rotation = Vector3(lerpf(-0.75, -0.55, soft), lerpf(0.7, 2.6, soft), 0)
	sun.light_color = Color.WHITE.lerp(Color(1.0, 0.9, 0.72), changed).lerp(Color(0.5, 0.65, 1.0), soft)
	sun.light_energy = lerpf(lerpf(0.75, 1.5, changed), 1.1, soft)
	air.ambient_light_color = Color(0.7, 0.7, 0.7).lerp(Color(0.6, 0.72, 0.9), changed).lerp(Color(0.22, 0.33, 0.6), soft)
	air.ambient_light_energy = lerpf(0.55, 0.6, soft)
	air.fog_light_color = Color(0.4, 0.4, 0.4).lerp(Color(0.7, 0.8, 0.88), changed).lerp(Color(0.05, 0.09, 0.19), soft)
	air.fog_density = lerpf(0.004, 0.016, soft)
	air.volumetric_fog_density = 0.02 * soft
	air.glow_intensity = lerpf(0.3, 0.95, soft)
	fire.light_energy = (3.4 + sin(clock * 17.0) * 0.5 + sin(clock * 29.0) * 0.4) * changed * lerpf(0.4, 1.0, soft)
	for i in flames.size():
		flames[i].scale = Vector3.ONE * lerpf(1.0, 0.85 + 0.3 * sin(clock * (11.0 + i * 1.7) + i), changed)
	for i in music.size():
		var loud: float = [1.0, changed, night][i]
		music[i].volume_db = linear_to_db(maxf(loud, 0.001)) - 7.0


# How far one body has changed, the same sum as in shape.gdshader.
func _passed(wave: float, at: Vector3) -> float:
	var away := minf(Vector2(at.x - hero.position.x, at.z - hero.position.z).length(), 16.0)
	return smoothstep(0.0, 1.0, wave * 2.0 - away / 16.0)


# The fight.

func _move_hero(delta: float) -> void:
	hero.position = Vector3(-0.5 + sin(time * 0.5) * 0.35, 0, 1.2 + time * 0.16)
	var target := brute.position
	if time > BLAST - 0.5:
		target = BARREL
	if time > BOSS - 0.2:
		target = boss.position
	var angle := atan2(hero.position.x - target.x, hero.position.z - target.z)
	hero.rotation.y = angle if clock < 0.1 else lerp_angle(hero.rotation.y, angle, minf(delta * 9.0, 1.0))
	var alive := _passed(clampf(look - 1.0, 0.0, 1.0), hero.position)
	_pose_walk(hero, -time * 5.0 if time < BLAST else 0.0, 0.42, alive)
	hero.get_node("ArmL").rotation = Vector3(1.28 - recoil * 0.2, -0.5, 0) * alive
	hero.get_node("ArmR").rotation = Vector3(0.95 - recoil * 0.25, 0.12, 0) * alive
	hero.get_node("ArmL/Low").rotation.x = 0.25 * alive
	hero.get_node("ArmR/Low").rotation.x = 0.85 * alive
	hero.get_node("Gun").position = Vector3(0.1, 1.28, -0.5 + recoil * 0.12)
	hero.get_node("Gun").rotation.x = recoil * 0.1


func _move_brute() -> void:
	if not brute.visible:
		return
	var walked := minf(time, BLAST) / BLAST
	brute.position = Vector3(lerpf(2.1, 2.0, walked), 0, lerpf(-5.4, -2.7, walked) - flinch * 0.15)
	var way := hero.position - brute.position
	brute.rotation = Vector3(flinch * 0.16, atan2(-way.x, -way.z), sin(time * 2.6) * 0.06)
	_pose_zombie(brute, time * 2.6, 0.5)


func _add_zombie(i: int) -> void:
	var body := _person({"cloth": Color(0.16, 0.22, 0.28).lerp(Color(0.3, 0.17, 0.14), rng.randf()),
			"legs": Color(0.1, 0.11, 0.14).lerp(Color(0.2, 0.15, 0.1), rng.randf()),
			"skin": Color(0.36, 0.55, 0.27).lerp(Color(0.5, 0.58, 0.4), rng.randf()), "grey": 0.4})
	var size := rng.randf_range(0.9, 1.12)
	body.scale = Vector3.ONE * size
	var early := i < 7 # These are in every step. The others climb out of the ground at night.
	var part := (i * 0.618) - floorf(i * 0.618)
	var angle := lerpf(-2.75, -0.35, part)
	var away := rng.randf_range(8.0, 9.5) if early else rng.randf_range(8.5, 12.0)
	body.position = Vector3(cos(angle) * away, 0, sin(angle) * away)
	zombies.append({"node": body, "speed": rng.randf_range(0.22, 0.42), "phase": rng.randf() * 6.0,
			"early": early, "way": Vector3.ZERO})


func _move_zombie(zombie: Dictionary, delta: float) -> void:
	var body: Node3D = zombie.node
	var way := hero.position - body.position
	way.y = 0.0
	var step: Vector3 = way.normalized() * zombie.speed * delta * _speed()
	body.position += step
	if Vector2(body.position.x - HUT.x, body.position.z - HUT.z).length() < 2.9: # Walk around the hut.
		body.position += Vector3(body.position.x - HUT.x, 0, body.position.z - HUT.z).normalized() * 0.03
	if not zombie.early:
		var risen := _passed(clampf(look - 2.0, 0.0, 1.0), body.position)
		body.visible = risen > 0.01
		body.position.y = -2.1 * (1.0 - risen)
	body.rotation = Vector3(0, atan2(-way.x, -way.z), sin(time * 2.2 + zombie.phase) * 0.09)
	_pose_zombie(body, time * 4.0 + zombie.phase, 0.4)


func _pose_zombie(body: Node3D, phase: float, width: float) -> void:
	var alive := _passed(clampf(look - 1.0, 0.0, 1.0), body.position)
	_pose_walk(body, phase, width, alive)
	body.get_node("ArmL").rotation = Vector3(1.35 + sin(phase * 0.7) * 0.12, 0.1, 0) * alive
	body.get_node("ArmR").rotation = Vector3(1.15 + cos(phase * 0.8) * 0.14, -0.1, 0) * alive
	body.get_node("ArmL/Low").rotation.x = 0.3 * alive
	body.get_node("ArmR/Low").rotation.x = 0.35 * alive
	body.get_node("Head").rotation = Vector3(-0.1, 0, sin(phase * 0.5) * 0.22) * alive


func _pose_walk(body: Node3D, phase: float, width: float, alive: float) -> void:
	for side in ["L", "R"]:
		var swing := sin(phase) * (1.0 if side == "L" else -1.0)
		var lift := maxf(cos(phase) * (1.0 if side == "L" else -1.0), 0.0)
		body.get_node("Leg" + side).rotation.x = swing * width * alive
		body.get_node("Leg%s/Low" % side).rotation.x = -lift * width * 1.5 * alive - 0.05 * alive


func _shoot() -> void:
	next_shot += 0.3
	recoil = 1.0
	var from: Vector3 = hero.to_global(Vector3(0.1, 1.33, -1.12))
	var to := brute.position + Vector3(rng.randf_range(-0.25, 0.25), rng.randf_range(1.7, 2.3), 0.4)
	if time > BLAST - 0.32:
		to = BARREL + Vector3(0, 0.7, 0)
	flash.position = from
	flash.light_energy = lerpf(3.0, 9.0, clampf(look - 1.0, 0.0, 2.0) * 0.5)
	shake = maxf(shake, 0.13)
	var way := (to - from).normalized()
	_burst(from, 6, Color(1.0, 0.72, 0.25), 5.0, 0.06, 0.16, way)
	var tracer := _bit(from, Vector3(0.035, 0.035, 1.3), Color(1.0, 0.8, 0.35), 5.0)
	tracer.look_at_from_position(from + way * 0.7, to)
	bits.append({"node": tracer, "speed": way * 46.0, "life": (to - from).length() / 46.0, "age": 0.0, "fall": 0.0,
			"shrink": false})
	flinch = 1.0
	_burst(to, 7, Color(0.36, 0.72, 0.2), 3.4, 0.085, 0.6, -way)
	_play("shot", rng.randf_range(0.94, 1.06) * lerpf(0.6, 1.0, _speed()))


func _explode() -> void:
	blasted = true
	var at := BARREL + Vector3(0, 0.8, 0)
	barrel.visible = false
	brute.visible = false
	flash.position = at + Vector3(0, 1.4, 0)
	flash.light_energy = 26.0
	shake = 1.0
	for i in 52: # The fireball: a hot bright middle and redder flames around it, which swell and go out.
		var out := rng.randf()
		var way := Vector3(rng.randfn(), absf(rng.randfn()) * 1.2, rng.randfn()).normalized()
		var ball := _bit(at + way * out * 2.6, Vector3.ONE * 2.0, Color(1.0, 0.62 - out * 0.5, 0.12 - out * 0.11), 6.0 - out * 4.0)
		ball.scale = Vector3.ONE * 0.3
		var swell := create_tween()
		swell.set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
		swell.tween_property(ball, "scale", Vector3.ONE * rng.randf_range(0.6, 1.1) * (1.25 - out * 0.8), 0.2)
		swell.tween_property(ball, "scale", Vector3.ZERO, rng.randf_range(0.3, 0.65))
		swell.tween_callback(ball.queue_free)
	_burst(at, 70, Color(1.0, 0.75, 0.3), 14.0, 0.1, 1.1, Vector3.UP)
	_burst(at, 46, Color(0.07, 0.065, 0.06), 5.0, 0.6, 2.2, Vector3.UP)
	_burst(brute.position + Vector3(0, 1.6, 0), 40, Color(0.36, 0.72, 0.2), 8.0, 0.16, 1.2, Vector3.UP)
	var hit := 1
	for i in range(zombies.size() - 1, -1, -1):
		var body: Node3D = zombies[i].node
		if body.visible and body.position.distance_to(BARREL) < 7.0:
			_burst(body.position + Vector3(0, 1.1, 0), 12, Color(0.36, 0.72, 0.2), 6.0, 0.12, 1.0,
					(body.position - BARREL).normalized() + Vector3.UP)
			body.queue_free()
			zombies.remove_at(i)
			hit += 1
	_play("blast", 1.0)
	_moment(95, "One barrel, %d zombies" % hit)


func _move_boss() -> void:
	var fall := minf((time - BOSS) / 0.4, 1.0)
	boss.visible = true
	boss.position = Vector3(1.6, 15.0 * (1.0 - fall * fall), -7.0)
	var way := hero.position - boss.position
	boss.rotation.y = atan2(-way.x, -way.z)
	_pose_zombie(boss, 0.0, 0.0)
	var roar := smoothstep(0.55, 1.0, time - BOSS)
	for side in ["ArmL", "ArmR"]:
		boss.get_node(side).rotation = Vector3(lerpf(0.5, 2.5, roar), 0, lerpf(0.25, 0.55, roar) * (1.0 if side == "ArmR" else -1.0))
	boss.get_node("Head").rotation.x = 0.35 * roar
	if fall == 1.0 and not landed:
		landed = true
		shake = 0.95
		_burst(boss.position + Vector3(0, 0.3, 0), 90, Color(0.3, 0.26, 0.2), 10.0, 0.32, 1.3, Vector3.ZERO)
		_play("land", 1.0)
		_play("roar", 1.0)
		_moment(88, "Then the boss lands")


# One camera move from start to end, without a cut. Each row: fight second, where the camera is and
# where it looks, seen from a point between the hero and the brute.
const PATH := [
	[0.0, Vector3(-3.0, 1.9, 6.4), Vector3(0.1, 1.25, 0.0)],
	[1.4, Vector3(-4.3, 1.7, 4.3), Vector3(0.1, 1.15, 0.3)],
	[3.2, Vector3(-4.5, 1.5, 2.8), Vector3(0.1, 1.1, 0.5)],
	[4.9, Vector3(-3.6, 1.7, 4.6), Vector3(0.1, 1.15, 0.3)],
	[6.2, Vector3(1.0, 2.1, 7.0), Vector3(0.2, 1.3, -0.3)],
	[7.6, Vector3(3.3, 1.7, 5.9), Vector3(0.1, 1.3, 0.4)],
	[8.8, Vector3(1.2, 2.5, 8.6), Vector3(0.7, 1.5, -1.0)],
	[10.2, Vector3(1.9, 1.9, 8.4), Vector3(0.6, 1.9, -1.0)],
	[11.2, Vector3(2.3, 1.1, 7.4), Vector3(0.3, 3.1, -3.0)],
	[13.3, Vector3(2.0, 1.0, 6.9), Vector3(0.3, 3.2, -3.0)],
]


func _move_camera() -> void:
	var i := 0
	while i < PATH.size() - 2 and time >= PATH[i + 1][0]:
		i += 1
	var before: Array = PATH[maxi(i - 1, 0)]
	var after: Array = PATH[mini(i + 2, PATH.size() - 1)]
	var part: float = clampf((time - PATH[i][0]) / (PATH[i + 1][0] - PATH[i][0]), 0.0, 1.0)
	var at: Vector3 = PATH[i][1].cubic_interpolate(PATH[i + 1][1], before[1], after[1], part)
	var target: Vector3 = PATH[i][2].cubic_interpolate(PATH[i + 1][2], before[2], after[2], part)
	var middle := Vector3(0.5, 0, lerpf(-2.0, 0.0, minf(time / BLAST, 1.0)))
	var shape := get_viewport().get_visible_rect().size
	camera.fov = 48.0
	if shape.y > shape.x: # A tall picture sees less to the sides, so look along the line of fire.
		at = Vector3(minf(at.x * 0.08, 0.0), at.y * 0.5 + 0.7, maxf(at.z, 4.6) * 0.5 + 4.3)
		target = Vector3(at.x - 0.1, target.y + 1.4, target.z)
		camera.fov = 62.0
	var push := Vector3(sin(clock * 71.0), sin(clock * 83.0), sin(clock * 97.0)) * shake * shake * 0.3
	camera.look_at_from_position(middle + at + push, middle + target + push * 0.5)


func _moment(score: int, text: String) -> void:
	print("MOMENT %.2f %d %s" % [clock, score, text])


# The world.

func _make_sky() -> void:
	sky.shader = preload("res://sky.gdshader")
	sky.set_shader_parameter("moon", Vector3(0.42, 0.42, -1.0))
	air.background_mode = Environment.BG_SKY
	air.sky = Sky.new()
	air.sky.sky_material = sky
	air.sky.radiance_size = Sky.RADIANCE_SIZE_32
	air.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	air.tonemap_mode = Environment.TONE_MAPPER_ACES
	air.tonemap_exposure = 1.1
	air.glow_enabled = true
	air.glow_bloom = 0.06
	air.ssao_enabled = true
	air.ssao_intensity = 3.0
	air.fog_enabled = true
	air.fog_sky_affect = 0.0
	air.volumetric_fog_enabled = true
	air.volumetric_fog_albedo = Color(0.55, 0.68, 0.9)
	var world := WorldEnvironment.new()
	world.environment = air
	add_child(world)
	sun.shadow_enabled = true
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS
	sun.directional_shadow_max_distance = 42.0
	add_child(sun)


func _make_island() -> void:
	var land := CylinderMesh.new()
	land.top_radius = ISLAND
	land.bottom_radius = ISLAND - 3.0
	land.height = 2.0
	land.radial_segments = 72
	_flat(land, Vector3(0, -1.0, 0), Color(0.19, 0.33, 0.1), 0.24, 0.0)
	var sand := CylinderMesh.new()
	sand.top_radius = ISLAND + 2.2
	sand.bottom_radius = ISLAND - 1.0
	sand.height = 1.0
	sand.radial_segments = 72
	_flat(sand, Vector3(0, -0.75, 0), Color(0.7, 0.57, 0.36), 0.3, 0.0)
	var sea := PlaneMesh.new()
	sea.size = Vector2(300, 300)
	_flat(sea, Vector3(0, -0.6, 0), Color(0.03, 0.2, 0.28), 0.25, 1.0)

	for i in 25: # Trees.
		var angle := lerpf(-3.5, 0.25, (i + rng.randf() * 0.7) / 25.0)
		var at := Vector3(cos(angle), 0, sin(angle)) * rng.randf_range(11.5, 14.2)
		_tree(at, rng.randf_range(0.95, 1.6))
	_grass()
	for i in 20:
		var angle := rng.randf() * TAU
		var size := rng.randf_range(0.3, 1.0)
		_part(self, Shapes.BALL, Vector3(size * 1.3, size * 0.8, size), Vector3(cos(angle), 0.02, sin(angle))
				* rng.randf_range(6.5, 14.0), Color(0.3, 0.31, 0.33), 0.4, Vector3.ZERO, Vector3.ONE * size * 0.9)

	var hut := Node3D.new()
	hut.position = HUT
	hut.rotation.y = 0.35
	add_child(hut)
	_part(hut, Shapes.BLOCK, Vector3(3.6, 2.4, 3.0), Vector3(0, 1.2, 0), Color(0.3, 0.18, 0.1), 0.45, Vector3.ZERO, Vector3(3.6, 2.4, 3.0))
	for i in 6: # Wall boards, a door, windows and a chimney hide inside the grey box.
		_part(hut, Shapes.BLOCK, Vector3(3.68, 0.07, 3.08), Vector3(0, 0.3 + i * 0.4, 0), Color(0.19, 0.11, 0.06), 0.45, Vector3.ZERO, Vector3(3.4, 0.05, 2.8))
	_part(hut, Shapes.ROOF, Vector3(4.7, 1.7, 3.8), Vector3(0, 3.25, 0), Color(0.36, 0.1, 0.07), 0.5, Vector3(0, -0.25, 0), Vector3(3.6, 1.2, 3.0))
	_part(hut, Shapes.BLOCK, Vector3(0.95, 1.8, 0.1), Vector3(-0.9, 0.9, 1.53), Color(0.14, 0.08, 0.05), 0.4, Vector3(0, 0, -0.4), Vector3(0.9, 1.7, 0.05))
	for x in [0.8]:
		_part(hut, Shapes.BLOCK, Vector3(1.05, 0.95, 0.08), Vector3(x, 1.4, 1.53), Color(0.16, 0.09, 0.05), 0.4, Vector3(0, 0, -0.4), Vector3(0.9, 0.8, 0.05))
		for side in [-0.23, 0.23]:
			var pane := _part(hut, Shapes.BLOCK, Vector3(0.38, 0.75, 0.06), Vector3(x + side, 1.4, 1.58), Color(1.0, 0.62, 0.22), 0.4, Vector3(0, 0, -0.5), Vector3(0.3, 0.6, 0.05))
			pane.set_shader_parameter("glow_night", 2.6)
	_part(hut, Shapes.BLOCK, Vector3(0.5, 1.5, 0.5), Vector3(1.2, 3.7, -0.6), Color(0.26, 0.24, 0.23), 0.45, Vector3(-0.6, -1.0, 0.3), Vector3.ONE * 0.4)

	barrel = Node3D.new()
	barrel.position = BARREL
	add_child(barrel)
	_part(barrel, Shapes.CONE, Vector3(1.0, 1.35, 1.0), Vector3(0, 0.68, 0), Color(0.72, 0.06, 0.03), 0.55, Vector3.ZERO, Vector3(1.0, 1.35, 1.0), 1.0)
	for y in [0.05, 0.45, 0.9, 1.33]:
		_part(barrel, Shapes.CONE, Vector3(1.08, 0.08, 1.08), Vector3(0, y, 0), Color(0.34, 0.05, 0.03), 0.5, Vector3(0, 0.68 - y, 0), Vector3.ONE * 0.6, 1.0)
	_part(barrel, Shapes.CONE, Vector3(1.03, 0.26, 1.03), Vector3(0, 0.68, 0), Color(0.95, 0.72, 0.12), 0.5, Vector3.ZERO, Vector3.ONE * 0.6, 1.0)

	for i in 6:
		var wood := _part(self, Shapes.CONE, Vector3(0.18, 1.2, 0.18), FIRE + Vector3(0, 0.14, 0), Color(0.16, 0.09, 0.05), 0.45, Vector3.ZERO, Vector3(0.1, 0.3, 0.1), 1.0, Vector3(PI / 2, i * TAU / 6, 0))
		wood.set_shader_parameter("glow_night", 0.3)
	for i in 9:
		var tall := rng.randf_range(0.5, 1.25)
		var at := Vector3(rng.randf_range(-0.24, 0.24), 0.1, rng.randf_range(-0.24, 0.24))
		var root := Node3D.new()
		root.position = FIRE + at
		add_child(root)
		flames.append(root)
		var flame := _part(root, Shapes.CONE, Vector3(0.34, tall, 0.34), Vector3(0, tall / 2, 0), Color(1.0, rng.randf_range(0.25, 0.5), 0.05), 0.6, Vector3(0, 0.3 - tall / 2, 0) - at, Vector3(0.9, 0.6, 0.9), 0.0, Vector3(0, 0, rng.randf_range(-0.14, 0.14)))
		flame.set_shader_parameter("glow", 3.2)
	fire.light_color = Color(1.0, 0.5, 0.18)
	fire.omni_range = 12.0
	fire.shadow_enabled = true
	fire.position = FIRE + Vector3(0, 1.1, 0)
	add_child(fire)


func _tree(at: Vector3, size: float) -> void:
	var tree := Node3D.new()
	tree.position = at
	tree.scale = Vector3.ONE * size
	add_child(tree)
	_part(tree, Shapes.CONE, Vector3(0.5, 1.6, 0.5), Vector3(0, 0.8, 0), Color(0.24, 0.14, 0.08), 0.42, Vector3.ZERO, Vector3(0.5, 1.6, 0.5), 0.6)
	var green := Color(0.06, 0.22, 0.1).lerp(Color(0.16, 0.36, 0.12), rng.randf())
	for i in 4:
		var wide := 2.9 - i * 0.62
		_part(tree, Shapes.CONE, Vector3(wide, 1.55, wide), Vector3(0, 1.75 + i * 0.82, 0), green.lightened(i * 0.035), 0.5,
				Vector3(0, 0.2 - i * 0.07, 0), Vector3(1.9, 0.75, 1.9), 0.06)


func _grass() -> void:
	var blade := Shapes.build(Shapes.CONE, Vector3(0.07, 1.0, 0.07), 0.0, Vector3(0, -0.6, 0), Vector3(0.05, 0.05, 0.05))
	for shade in 3:
		var field := MultiMesh.new()
		field.transform_format = MultiMesh.TRANSFORM_3D
		field.mesh = blade
		field.instance_count = 1500
		for i in field.instance_count:
			var angle := rng.randf() * TAU
			var away := sqrt(rng.randf()) * (ISLAND - 0.4)
			var tall := rng.randf_range(0.14, 0.4)
			var turn := Basis.from_euler(Vector3(rng.randf_range(-0.45, 0.45), rng.randf() * TAU, rng.randf_range(-0.45, 0.45)))
			field.set_instance_transform(i, Transform3D(turn.scaled_local(Vector3(1, tall, 1)),
					Vector3(cos(angle) * away, tall * 0.45, sin(angle) * away)))
		var node := MultiMeshInstance3D.new()
		node.multimesh = field
		node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		node.material_override = _paint(Color(0.16, 0.34, 0.08).lerp(Color(0.38, 0.5, 0.14), shade / 2.0), 0.24)
		add_child(node)


# A person grows out of one grey box: every part below owns a piece of that box.
func _person(how: Dictionary) -> Node3D:
	var body := Node3D.new()
	add_child(body)
	var cloth: Color = how.cloth
	var skin: Color = how.skin
	var grey: float = how.grey
	var undead := not how.has("gun")
	_part(body, Shapes.BALL, Vector3(0.52, 0.74, 0.34), Vector3(0, 1.2, 0), cloth, grey, Vector3(0, -0.02, 0), Vector3(0.44, 0.66, 0.5))
	_part(body, Shapes.BALL, Vector3(0.4, 0.34, 0.3), Vector3(0, 0.9, 0), how.legs, grey, Vector3(0, 0.1, 0), Vector3(0.4, 0.3, 0.4))
	_part(body, Shapes.CONE, Vector3(0.42, 0.07, 0.33), Vector3(0, 0.98, 0), Color(0.09, 0.06, 0.04), grey, Vector3.ZERO, Vector3(0.3, 0.05, 0.3), 1.0)
	var head := _joint(body, "Head", Vector3(0, 1.58, 0))
	_part(head, Shapes.BALL, Vector3(0.32, 0.38, 0.34), Vector3(0, 0.14, 0), skin, grey, Vector3(0, -0.07, 0), Vector3(0.72, 0.36, 0.5))
	_part(head, Shapes.PILL, Vector3(0.14, 0.2, 0.14), Vector3(0, -0.05, 0), skin, grey, Vector3(0, 0.1, 0), Vector3.ONE * 0.1)
	_part(head, Shapes.CONE, Vector3(0.07, 0.1, 0.08), Vector3(0, 0.12, -0.17), skin.darkened(0.12), grey, Vector3(0, 0, 0.17), Vector3.ONE * 0.05, 0.4)
	for side: float in [-1.0, 1.0]:
		var eye := _part(head, Shapes.BALL, Vector3.ONE * (0.075 if undead else 0.05), Vector3(side * 0.075, 0.17, -0.145),
				Color(1.0, 0.24, 0.05) if undead else Color(0.03, 0.03, 0.04), grey, Vector3(0, 0, 0.14), Vector3.ONE * 0.04)
		if undead:
			eye.set_shader_parameter("glow_night", 7.0)
		var mark := "L" if side < 0 else "R"
		var leg := _joint(body, "Leg" + mark, Vector3(side * 0.12, 0.85, 0))
		_part(leg, Shapes.PILL, Vector3(0.2, 0.5, 0.2), Vector3(0, -0.2, 0), how.legs, grey, Vector3(side * 0.06, 0, 0), Vector3(0.36, 0.44, 0.5))
		var shin := _joint(leg, "Low", Vector3(0, -0.42, 0))
		_part(shin, Shapes.PILL, Vector3(0.165, 0.46, 0.165), Vector3(0, -0.19, 0), how.legs, grey, Vector3(side * 0.06, -0.025, 0), Vector3(0.36, 0.43, 0.5))
		_part(shin, Shapes.BALL, Vector3(0.18, 0.16, 0.34), Vector3(0, -0.36, -0.06), Color(0.1, 0.065, 0.04), grey, Vector3(0, 0.1, 0.06), Vector3.ONE * 0.1)
		var arm := _joint(body, "Arm" + mark, Vector3(side * 0.28, 1.42, 0))
		_part(arm, Shapes.PILL, Vector3(0.16, 0.38, 0.16), Vector3(0, -0.14, 0), cloth, grey, Vector3(side * 0.01, 0.045, 0), Vector3(0.14, 0.4, 0.5))
		var low := _joint(arm, "Low", Vector3(0, -0.28, 0))
		_part(low, Shapes.PILL, Vector3(0.125, 0.34, 0.125), Vector3(0, -0.13, 0), skin if undead else cloth.darkened(0.1), grey, Vector3(side * 0.01, -0.02, 0), Vector3(0.14, 0.32, 0.5))
		_part(low, Shapes.BALL, Vector3(0.125, 0.15, 0.13), Vector3(0, -0.32, 0), skin, grey, Vector3(0, 0.15, 0), Vector3.ONE * 0.08)
		if how.has("armor"):
			_part(arm, Shapes.BALL, Vector3(0.34, 0.27, 0.34), Vector3(side * 0.03, 0.03, 0), Color(0.15, 0.15, 0.17), grey, Vector3.ZERO, Vector3.ONE * 0.1)
			for i in 2:
				_part(arm, Shapes.CONE, Vector3(0.1, 0.26, 0.1), Vector3(side * (0.05 + i * 0.07), 0.2 - i * 0.06, 0.02), Color(0.55, 0.5, 0.42), grey, Vector3(0, -0.2, 0), Vector3.ONE * 0.05, 0.0, Vector3(0, 0, -side * (0.25 + i * 0.6)))
	if undead:
		_part(head, Shapes.BALL, Vector3(0.14, 0.06, 0.06), Vector3(0, 0.04, -0.15), Color(0.12, 0.02, 0.02), grey, Vector3(0, 0, 0.14), Vector3.ONE * 0.04)
		if not how.has("armor"):
			_part(head, Shapes.BALL, Vector3(0.335, 0.24, 0.35), Vector3(0, 0.235, 0.02), Color(0.1, 0.09, 0.07), grey, Vector3(0, -0.1, 0), Vector3.ONE * 0.1)
		return body
	var leather := Color(0.17, 0.1, 0.055)
	_part(head, Shapes.BALL, Vector3(0.34, 0.3, 0.35), Vector3(0, 0.19, 0.035), Color(0.12, 0.07, 0.04), grey, Vector3(0, -0.1, 0), Vector3.ONE * 0.1)
	_part(head, Shapes.CONE, Vector3(0.72, 0.04, 0.72), Vector3(0, 0.25, 0), leather, grey, Vector3(0, -0.15, 0), Vector3(0.4, 0.04, 0.4), 0.94)
	_part(head, Shapes.CONE, Vector3(0.38, 0.22, 0.4), Vector3(0, 0.36, 0), leather, grey, Vector3(0, -0.25, 0), Vector3.ONE * 0.1, 0.78)
	_part(head, Shapes.CONE, Vector3(0.4, 0.05, 0.42), Vector3(0, 0.285, 0), Color(0.6, 0.12, 0.05), grey, Vector3(0, -0.2, 0), Vector3.ONE * 0.1, 0.97)
	_part(body, Shapes.CONE, Vector3(0.36, 0.14, 0.34), Vector3(0, 1.5, 0), Color(0.62, 0.5, 0.3), grey, Vector3(0, -0.2, 0), Vector3.ONE * 0.1, 0.6)
	_part(body, Shapes.BLOCK, Vector3(0.38, 0.46, 0.2), Vector3(0, 1.24, 0.24), Color(0.2, 0.23, 0.13), grey, Vector3(0, 0, -0.2), Vector3.ONE * 0.1)
	_part(body, Shapes.CONE, Vector3(0.19, 0.46, 0.19), Vector3(0, 1.53, 0.25), Color(0.5, 0.4, 0.24), grey, Vector3(0, -0.2, -0.2), Vector3.ONE * 0.1, 1.0, Vector3(0, 0, PI / 2))
	var gun := _joint(body, "Gun", Vector3(0.1, 1.28, -0.5))
	var steel := Color(0.09, 0.1, 0.12)
	_part(gun, Shapes.BLOCK, Vector3(0.08, 0.13, 0.42), Vector3.ZERO, steel, 0.25, Vector3(0, 0, -0.06), Vector3(0.12, 0.14, 0.72)).set_shader_parameter("shine", 0.6)
	_part(gun, Shapes.CONE, Vector3(0.05, 0.5, 0.05), Vector3(0, 0.03, -0.42), steel, 0.25, Vector3(0, 0, 0.3), Vector3.ONE * 0.05, 1.0, Vector3(PI / 2, 0, 0)).set_shader_parameter("shine", 0.7)
	_part(gun, Shapes.BLOCK, Vector3(0.07, 0.1, 0.22), Vector3(0, 0.0, -0.3), Color(0.25, 0.13, 0.06), 0.25, Vector3(0, 0, 0.2), Vector3.ONE * 0.05)
	_part(gun, Shapes.BLOCK, Vector3(0.06, 0.15, 0.28), Vector3(0, -0.04, 0.3), Color(0.25, 0.13, 0.06), 0.25, Vector3(0, 0, -0.2), Vector3.ONE * 0.05, 1.0, Vector3(-0.16, 0, 0))
	_part(gun, Shapes.BLOCK, Vector3(0.05, 0.22, 0.09), Vector3(0, -0.15, -0.08), steel, 0.25, Vector3(0, 0.12, 0), Vector3.ONE * 0.04, 1.0, Vector3(0.2, 0, 0))
	return body


func _joint(parent: Node3D, joint_name: String, at: Vector3) -> Node3D:
	var joint := Node3D.new()
	joint.name = joint_name
	joint.position = at
	parent.add_child(joint)
	return joint


# One part of a thing. It starts as a piece of a grey box (`box_at` is seen from the part).
func _part(parent: Node, kind: int, size: Vector3, at: Vector3, color: Color, grey: float, box_at: Vector3,
		box_size: Vector3, taper := 1.0, turn := Vector3.ZERO) -> ShaderMaterial:
	var node := MeshInstance3D.new()
	node.mesh = Shapes.build(kind, size, taper, box_at, box_size)
	node.position = at
	node.rotation = turn
	node.material_override = _paint(color, grey)
	parent.add_child(node)
	return node.material_override


func _flat(mesh: Mesh, at: Vector3, color: Color, grey: float, shine: float) -> void:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	var paint := _paint(color, grey)
	paint.set_shader_parameter("ground", true)
	paint.set_shader_parameter("shine", shine)
	node.material_override = paint
	add_child(node)


func _paint(color: Color, grey: float) -> ShaderMaterial:
	var paint := ShaderMaterial.new()
	paint.shader = preload("res://shape.gdshader")
	paint.set_shader_parameter("color", color)
	paint.set_shader_parameter("grey", grey)
	return paint


# Sparks, smoke and everything else that flies for a moment. They are little boxes in step 1.

func _bit(at: Vector3, size: Vector3, color: Color, glow: float) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	if look < 1.5 or size.z != size.x:
		node.mesh = BoxMesh.new()
		node.mesh.size = size
	else:
		node.mesh = SphereMesh.new()
		node.mesh.radius = size.x * 0.5
		node.mesh.height = size.x
		node.mesh.radial_segments = 12
		node.mesh.rings = 6
	var paint := StandardMaterial3D.new()
	paint.albedo_color = color if look >= 1.3 else Color(0.85, 0.85, 0.85).lerp(Color(0.25, 0.25, 0.25), 0.0 if glow > 0.0 else 1.0)
	paint.roughness = 1.0
	if glow > 0.0:
		paint.emission_enabled = true
		paint.emission = paint.albedo_color
		paint.emission_energy_multiplier = glow if look >= 1.3 else 0.6
	node.material_override = paint
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.position = at
	add_child(node)
	return node


func _burst(at: Vector3, count: int, color: Color, speed: float, size: float, life: float, push: Vector3) -> void:
	for i in count:
		var way := Vector3(rng.randfn(), rng.randfn() * 0.7 + 0.3, rng.randfn()).normalized()
		var node := _bit(at, Vector3.ONE * size * rng.randf_range(0.5, 1.3), color, 3.0 if color.r > 0.9 else 0.0)
		bits.append({"node": node, "speed": (way + push * 0.7) * speed * rng.randf_range(0.3, 1.0),
				"life": life * rng.randf_range(0.6, 1.0), "age": 0.0, "fall": 9.0, "shrink": true})


func _move_bits(delta: float) -> void:
	if look > 1.8 and rng.randf() < 0.35: # Embers from the camp fire.
		_burst(FIRE + Vector3(0, 0.8, 0), 1, Color(1.0, 0.5, 0.15), 1.2, 0.035, 1.6, Vector3.UP * 2.0)
		bits[-1].fall = -0.6
	for i in range(bits.size() - 1, -1, -1):
		var bit := bits[i]
		bit.age += delta
		if bit.age >= bit.life:
			bit.node.queue_free()
			bits.remove_at(i)
			continue
		bit.speed.y -= bit.fall * delta
		bit.node.position += bit.speed * delta
		bit.node.position.y = maxf(bit.node.position.y, 0.05)
		if bit.shrink:
			bit.node.scale = Vector3.ONE * (1.0 - bit.age / bit.life)


# Sound, made from numbers so that the sample needs no files. The music gains a layer with each step.

func _make_sounds() -> void:
	_add_sound("shot", 0.3, func(t: float) -> float:
		return (randf_range(-1, 1) * exp(-t * 30.0) + sin(TAU * (150.0 - 250.0 * t) * t) * exp(-t * 22.0)) * 0.42)
	_add_sound("blast", 2.2, func(t: float) -> float:
		return (randf_range(-1, 1) * 0.5 * exp(-t * 3.4) + sin(TAU * (46.0 - 6.0 * t) * t) * exp(-t * 2.2)) * 0.9)
	_add_sound("land", 1.0, func(t: float) -> float: return sin(TAU * (40.0 - 8.0 * t) * t) * exp(-t * 4.5) * 0.9)
	_add_sound("roar", 1.9, func(t: float) -> float:
		var late := maxf(t - 0.55, 0.0)
		return tanh(sin(TAU * (74.0 - late * 16.0) * late + sin(late * 95.0) * 2.4) * 2.5) * sin(PI * late / 1.35) * 0.34)
	_add_sound("change", 2.2, func(t: float) -> float: # A rising shimmer.
		var tone := sin(TAU * (180.0 + 260.0 * t) * t) + sin(TAU * (271.0 + 390.0 * t) * t) * 0.6
		return (tone * 0.1 + randf_range(-1, 1) * 0.05) * sin(PI * t / 2.2))
	var kick := func(t: float) -> float:
		var beat := fmod(t, 0.5)
		return sin(TAU * (52.0 * beat - 34.0 * beat * beat)) * exp(-beat * 11.0) * 0.55
	var bass := func(t: float) -> float:
		var note: float = [55.0, 55.0, 65.41, 49.0][int(t) % 4]
		var beat := fmod(t, 0.25)
		return tanh(sin(TAU * note * t) * 2.2) * exp(-beat * 7.0) * 0.26 + randf_range(-1, 1) * exp(-fmod(t + 0.25, 0.5) * 45.0) * 0.1
	var lead := func(t: float) -> float:
		var note: float = [220.0, 261.63, 329.63, 311.13, 220.0, 261.63, 392.0, 329.63][int(t * 4.0) % 8]
		var beat := fmod(t, 0.25)
		return (sin(TAU * note * t) + 0.4 * sin(TAU * note * 2.0 * t)) * exp(-beat * 6.0) * 0.13
	for layer: Callable in [kick, bass, lead]:
		var player := AudioStreamPlayer.new()
		player.stream = _wave(4.0, layer)
		player.stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
		player.stream.loop_end = int(4.0 * 22050)
		add_child(player)
		player.play()
		music.append(player)


func _add_sound(sound_name: String, length: float, shape: Callable) -> void:
	var player := AudioStreamPlayer.new()
	player.stream = _wave(length, shape)
	player.max_polyphony = 4
	add_child(player)
	sounds[sound_name] = player


func _wave(length: float, shape: Callable) -> AudioStreamWAV:
	seed(5)
	var data := PackedByteArray()
	data.resize(int(length * 22050) * 2)
	for i in int(length * 22050):
		data.encode_s16(i * 2, int(clampf(shape.call(i / 22050.0), -1.0, 1.0) * 30000))
	var wave := AudioStreamWAV.new()
	wave.format = AudioStreamWAV.FORMAT_16_BITS
	wave.mix_rate = 22050
	wave.data = data
	return wave


func _play(sound_name: String, pitch: float) -> void:
	sounds[sound_name].pitch_scale = pitch
	sounds[sound_name].play()

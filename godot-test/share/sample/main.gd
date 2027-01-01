extends Node3D
# "Last Torch", a small staged scene that grows over three milestones. It tests the share videos.
# `--demo` plays by itself and quits, as every Gasarn game must. It also prints its big moments:
#   MOMENT <second> <score from 0 to 100> <what happened>
# The share tool uses them to pick what to show.

const STAGE := 1 # 1 = grey version, 2 = look, 3 = full game
const LENGTH := 12.0
const BLAST := 7.0
const BOSS := 9.3
const HUT := Vector3(-6.2, 0, -4.2)
const ISLAND := 13.0

var rng := RandomNumberGenerator.new()
var camera := Camera3D.new()
var hero: Node3D
var hero_light := OmniLight3D.new()
var flash := OmniLight3D.new()
var fire := OmniLight3D.new()
var barrel: Node3D
var boss: Node3D
var zombies: Array[Dictionary] = []
var bits: Array[Dictionary] = []
var speaker := AudioStreamPlayer.new()
var sound := PackedFloat32Array()
var time := 0.0
var next_shot := 0.9
var kills := 0
var shake := 0.0
var blasted := false
var boss_landed := false


func _ready() -> void:
	rng.seed = 7
	_make_world()
	hero = _person(Color(0.75, 0.32, 0.16), Color(0.9, 0.66, 0.5), 1.0, false)
	hero_light.light_color = Color(1.0, 0.62, 0.3)
	hero_light.light_energy = 2.5
	hero_light.omni_range = 9.0
	hero_light.position = Vector3(0.4, 2.3, -0.4)
	hero_light.visible = STAGE == 3
	hero.add_child(hero_light)
	flash.light_color = Color(1.0, 0.8, 0.45)
	flash.omni_range = 14.0
	flash.light_energy = 0.0
	add_child(flash)
	barrel = Node3D.new()
	barrel.position = Vector3(4.2, 0, -3.2)
	add_child(barrel)
	_part(barrel, _cylinder(0.5, 0.5, 1.3), Vector3(0, 0.65, 0), Color(0.75, 0.1, 0.06), 0.3)
	_part(barrel, _cylinder(0.53, 0.53, 0.12), Vector3(0, 0.4, 0), Color(0.9, 0.75, 0.2))
	_part(barrel, _cylinder(0.53, 0.53, 0.12), Vector3(0, 0.95, 0), Color(0.9, 0.75, 0.2))
	for i: int in [4, 14, 34][STAGE - 1]:
		_add_zombie(i)
	boss = _person(Color(0.16, 0.24, 0.14), Color(0.3, 0.45, 0.22), 3.2, true)
	boss.visible = false
	var glare := OmniLight3D.new() # Lights the boss from below.
	glare.light_color = Color(1.0, 0.35, 0.12)
	glare.light_energy = 14.0
	glare.omni_range = 12.0
	glare.position = Vector3(0.5, 0.25, -1.3)
	boss.add_child(glare)
	add_child(camera)
	camera.fov = 50.0
	sound.resize(int(LENGTH * 22050))
	if STAGE > 1:
		_make_sound()


func _physics_process(delta: float) -> void:
	time += delta
	_move_hero()
	for zombie in zombies:
		_move_zombie(zombie, delta)
	if time >= next_shot and time < BLAST - 0.2:
		_shoot()
	if STAGE == 3 and time >= BLAST and not blasted:
		_explode()
	if STAGE == 3 and time >= BOSS:
		_move_boss()
	_move_bits(delta)
	flash.light_energy = maxf(flash.light_energy - delta * 90.0, 0.0)
	fire.light_energy = 3.0 + sin(time * 17.0) * 0.5 + sin(time * 29.0) * 0.4
	shake = maxf(shake - delta * 1.1, 0.0)
	_move_camera()
	if "--demo" in OS.get_cmdline_user_args() and time >= LENGTH:
		get_tree().quit()


# The story: what happens and when.

func _move_hero() -> void:
	var run := minf(time, BLAST - 1.0)
	hero.position = Vector3(sin(run * 0.8) * 1.6 - 0.4, 0, cos(run * 0.6) * 1.6 + 0.6)
	var target := _nearest()
	var look := target if target != Vector3.INF else Vector3(0, 0, -8)
	if time > BOSS - 0.3:
		look = Vector3(0.5, 0, -7)
	hero.rotation.y = lerp_angle(hero.rotation.y, atan2(hero.position.x - look.x, hero.position.z - look.z), 0.2)
	_walk(hero, time * 11.0 if time < BLAST - 1.0 else 0.0, 0.5)


func _add_zombie(i: int) -> void:
	var angle := PI + (i * 0.618 - floorf(i * 0.618)) * PI * 1.15 - 0.4
	var body := _person(Color(0.2, 0.26, 0.3).lerp(Color(0.34, 0.2, 0.18), rng.randf()),
			Color(0.42, 0.6, 0.32), rng.randf_range(0.9, 1.15), true)
	var away := 7.0 + i * 0.22
	body.position = Vector3(cos(angle) * away, 0, sin(angle) * away)
	zombies.append({"node": body, "speed": rng.randf_range(0.5, 0.85), "phase": rng.randf() * 6.0})


func _move_zombie(zombie: Dictionary, delta: float) -> void:
	var body: Node3D = zombie.node
	var way := hero.position - body.position
	if way.length() > 1.6:
		body.position += way.normalized() * zombie.speed * delta
	if body.position.distance_to(HUT) < 2.8: # Walk around the hut.
		body.position = HUT + (body.position - HUT).normalized() * 2.8
	body.rotation.y = atan2(-way.x, -way.z)
	body.rotation.z = sin(time * 3.0 + zombie.phase) * 0.1
	_walk(body, time * 6.0 + zombie.phase, 0.4)


func _nearest() -> Vector3:
	var best := Vector3.INF
	for zombie in zombies:
		if hero.position.distance_to(zombie.node.position) < hero.position.distance_to(best):
			best = zombie.node.position
	return best


func _shoot() -> void:
	next_shot += 0.42
	var target := _nearest()
	if target == Vector3.INF:
		return
	var aim := (target - hero.position).normalized()
	flash.position = hero.position + aim * 1.4 + Vector3(0, 1.3, 0)
	flash.light_energy = 12.0
	shake = maxf(shake, 0.12)
	_burst(flash.position, 7, Color(1.0, 0.75, 0.3), 5.0, 0.07, 0.2, aim)
	for i in zombies.size():
		if zombies[i].node.position == target:
			_kill(i, aim)
			break
	kills += 1
	if kills % 5 == 0:
		_moment(40 + kills, "%d zombies down" % kills)


func _kill(index: int, push: Vector3) -> void:
	var body: Node3D = zombies[index].node
	_burst(body.position + Vector3(0, 1.1, 0), 16, Color(0.35, 0.75, 0.2), 4.5, 0.13, 0.9, push)
	body.queue_free()
	zombies.remove_at(index)


func _explode() -> void:
	blasted = true
	var at := barrel.position + Vector3(0, 0.8, 0)
	barrel.visible = false
	flash.position = at + Vector3(0, 1.2, 0)
	flash.light_energy = 24.0
	shake = 1.0
	_burst(at, 90, Color(1.0, 0.45, 0.1), 9.0, 0.28, 1.1, Vector3.UP)
	for i in 46: # The fireball: a hot bright middle and redder flames around it, which swell and go out.
		var out := rng.randf()
		var way := Vector3(rng.randfn(), absf(rng.randfn()) * 1.2, rng.randfn()).normalized()
		var ball := _part(self, _ball(1.0), at + way * out * 2.3,
				Color(1.0, 0.62 - out * 0.5, 0.12 - out * 0.11), 6.0 - out * 4.0)
		ball.scale = Vector3.ONE * 0.3
		var swell := create_tween()
		swell.set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
		swell.tween_property(ball, "scale", Vector3.ONE * rng.randf_range(0.55, 1.0) * (1.25 - out * 0.8), 0.22)
		swell.tween_property(ball, "scale", Vector3.ZERO, rng.randf_range(0.3, 0.6))
		swell.tween_callback(ball.queue_free)
	_burst(at, 60, Color(1.0, 0.8, 0.35), 13.0, 0.12, 0.8, Vector3.UP)
	_burst(at, 40, Color(0.12, 0.11, 0.1), 4.0, 0.55, 1.9, Vector3.UP)
	var hit := 0
	for i in range(zombies.size() - 1, -1, -1):
		var way: Vector3 = zombies[i].node.position - barrel.position
		if way.length() < 7.5:
			_kill(i, way.normalized() * 2.0 + Vector3.UP)
			hit += 1
	_moment(95, "one barrel, %d zombies" % hit)


func _move_boss() -> void:
	var fall := minf((time - BOSS) / 0.45, 1.0)
	boss.visible = true
	boss.position = Vector3(0.5, 14.0 * (1.0 - fall * fall), -6.5)
	boss.rotation.y = PI
	if fall == 1.0 and not boss_landed:
		boss_landed = true
		shake = 0.9
		_burst(boss.position + Vector3(0, 0.3, 0), 70, Color(0.35, 0.3, 0.24), 9.0, 0.3, 1.2, Vector3.ZERO)
		_moment(88, "the boss lands")
	if boss_landed:
		var roar := clampf((time - BOSS - 0.7) * 3.0, 0.0, 1.0)
		boss.get_node("ArmL").rotation.x = lerpf(-1.2, -2.7, roar)
		boss.get_node("ArmR").rotation.x = lerpf(-1.2, -2.7, roar)
		boss.rotation.x = -0.15 * roar


func _move_camera() -> void:
	var at: Vector3
	var look: Vector3
	if time < 2.5: # Low and close behind the hero.
		at = hero.position + Vector3(1.9 - time * 0.25, 2.0, 4.6)
		look = hero.position + Vector3(0, 1.2, -3)
	elif time < 5.5: # A wide turn around the fight.
		var angle := 0.95 - (time - 2.5) * 0.22
		at = Vector3(sin(angle) * 10.5, 5.6, cos(angle) * 10.5)
		look = Vector3(0, 0.6, -1)
	elif time < BOSS - 0.2 or STAGE < 3: # The barrel in front of the crowd.
		at = Vector3(-4.6 + (time - 5.5) * 0.3, 2.3, 6.6)
		look = Vector3(1.9, 1.3, -2.8)
	else: # Looking up at the boss.
		at = hero.position + Vector3(2.2, 1.0, 4.4 - (time - BOSS) * 0.3)
		look = Vector3(0.3, 3.4, -6.5)
	var push := Vector3(sin(time * 71.0), sin(time * 83.0), sin(time * 97.0)) * shake * shake * 0.35
	camera.look_at_from_position(at + push, look + push * 0.5)


func _moment(score: int, text: String) -> void:
	print("MOMENT %.2f %d %s" % [time, score, text])


# Building the world.

func _make_world() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-38, 35, 0)
	sun.shadow_enabled = STAGE > 1
	sun.directional_shadow_max_distance = 45.0
	match STAGE:
		1:
			env.background_color = Color(0.55, 0.55, 0.55)
			env.ambient_light_color = Color(0.6, 0.6, 0.6)
			sun.light_energy = 0.7
		2:
			env.background_color = Color(0.5, 0.72, 0.9)
			env.ambient_light_color = Color(0.6, 0.7, 0.85)
			env.ambient_light_energy = 0.6
			env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
			sun.light_color = Color(1.0, 0.93, 0.8)
			sun.light_energy = 1.2
		3:
			env.background_color = Color(0.012, 0.025, 0.06)
			env.ambient_light_color = Color(0.16, 0.25, 0.5)
			env.ambient_light_energy = 0.55
			env.tonemap_mode = Environment.TONE_MAPPER_ACES
			env.tonemap_exposure = 1.15
			env.glow_enabled = true
			env.glow_intensity = 0.9
			env.glow_bloom = 0.12
			env.ssao_enabled = true
			env.volumetric_fog_enabled = true
			env.volumetric_fog_density = 0.022
			env.volumetric_fog_albedo = Color(0.6, 0.7, 0.9)
			sun.rotation_degrees = Vector3(-32, 155, 0)
			sun.light_color = Color(0.45, 0.6, 1.0)
			sun.light_energy = 0.9
			_part(self, _ball(2.6), Vector3(-15, 15, -38), Color(0.95, 0.95, 0.85), 2.5)
	var world := WorldEnvironment.new()
	world.environment = env
	add_child(world)
	add_child(sun)

	_part(self, _cylinder(ISLAND, ISLAND - 2.5, 2.0), Vector3(0, -1.0, 0), Color(0.2, 0.34, 0.15))
	_part(self, _cylinder(ISLAND + 2.0, ISLAND - 1.0, 1.0), Vector3(0, -1.15, 0), Color(0.72, 0.6, 0.4))
	if STAGE > 1:
		var sea := _part(self, _cylinder(70, 70, 0.1), Vector3(0, -1.3, 0), Color(0.03, 0.16, 0.25))
		sea.material_override.roughness = 0.12
		sea.material_override.metallic = 0.3
	for i: int in [5, 26, 30][STAGE - 1]:
		var angle := TAU * i * 0.381966
		var away := 8.8 + rng.randf() * 3.4
		var at := Vector3(cos(angle) * away, 0, sin(angle) * away)
		if at.z < 4.0 and not (at.x > 3.0 and at.z > -2.0): # Keep the camera's side open.
			_tree(at, rng.randf_range(0.8, 1.4))
	if STAGE > 1:
		for i in 1000:
			var angle := rng.randf() * TAU
			var away := sqrt(rng.randf()) * (ISLAND - 0.5)
			var tuft := _part(self, _cylinder(0.0, 0.05, rng.randf_range(0.2, 0.55)),
					Vector3(cos(angle) * away, 0.1, sin(angle) * away), Color(0.17, 0.33, 0.12).lerp(Color(0.34, 0.5, 0.18), rng.randf()))
			tuft.rotation = Vector3(rng.randf_range(-0.3, 0.3), 0, rng.randf_range(-0.3, 0.3))
		for i in 16:
			var angle := rng.randf() * TAU
			var rock := _part(self, _ball(rng.randf_range(0.2, 0.6), 5), Vector3(cos(angle), 0, sin(angle))
					* rng.randf_range(5.5, 12.0), Color(0.34, 0.35, 0.38))
			rock.scale.y = 0.7
	_part(self, _block(Vector3(3.4, 2.4, 2.8)), HUT + Vector3(0, 1.2, 0), Color(0.36, 0.23, 0.14))
	_part(self, _prism(Vector3(4.2, 1.6, 3.4)), HUT + Vector3(0, 3.2, 0), Color(0.42, 0.14, 0.1))
	_part(self, _block(Vector3(0.9, 0.8, 0.06)), HUT + Vector3(0.7, 1.4, 1.42), Color(1.0, 0.72, 0.3), 2.5)
	if STAGE > 1:
		for i in 5:
			var log_part := _part(self, _cylinder(0.09, 0.09, 1.1), Vector3(-3.4, 0.15, -0.6), Color(0.2, 0.12, 0.07))
			log_part.rotation = Vector3(PI / 2, i * TAU / 5, 0)
		fire.light_color = Color(1.0, 0.5, 0.18)
		fire.omni_range = 11.0
		fire.shadow_enabled = true
		fire.position = Vector3(-3.4, 1.0, -0.6)
		add_child(fire)
		for i in 7:
			var flame := _part(self, _cylinder(0.0, 0.16, rng.randf_range(0.5, 1.1)), Vector3(-3.4
					+ rng.randf_range(-0.2, 0.2), 0.5, -0.6 + rng.randf_range(-0.2, 0.2)), Color(1.0, 0.42, 0.08), 3.5)
			flame.rotation.z = rng.randf_range(-0.2, 0.2)


func _tree(at: Vector3, size: float) -> void:
	var tree := Node3D.new()
	tree.position = at
	tree.scale = Vector3.ONE * size
	add_child(tree)
	_part(tree, _cylinder(0.14, 0.22, 1.6), Vector3(0, 0.8, 0), Color(0.3, 0.19, 0.11))
	for i in 3:
		var green := Color(0.1, 0.27, 0.15).lerp(Color(0.2, 0.42, 0.18), rng.randf())
		_part(tree, _cylinder(0.0, 1.35 - i * 0.3, 1.7), Vector3(0, 1.9 + i * 0.95, 0), green)


func _person(cloth: Color, skin: Color, size: float, undead: bool) -> Node3D:
	var body := Node3D.new()
	body.scale = Vector3.ONE * size
	add_child(body)
	if STAGE == 1:
		_part(body, _block(Vector3(0.7, 1.7, 0.5)), Vector3(0, 0.85, 0), cloth)
		for limb in ["ArmL", "ArmR", "LegL", "LegR"]:
			_limb(body, limb, Vector3.ZERO)
		return body
	_part(body, _pill(0.3, 0.95), Vector3(0, 1.15, 0), cloth)
	_part(body, _ball(0.25), Vector3(0, 1.82, 0), skin)
	for side in [-1.0, 1.0]:
		var leg := _limb(body, "LegL" if side < 0 else "LegR", Vector3(side * 0.15, 0.8, 0))
		_part(leg, _pill(0.12, 0.8), Vector3(0, -0.4, 0), cloth.darkened(0.45))
		var arm := _limb(body, "ArmL" if side < 0 else "ArmR", Vector3(side * 0.36, 1.45, 0))
		arm.rotation.x = 1.35
		_part(arm, _pill(0.095, 0.75), Vector3(0, -0.33, 0), skin if undead else cloth)
		if undead:
			_part(body, _ball(0.05), Vector3(side * 0.09, 1.86, -0.22), Color(1.0, 0.25, 0.1), 5.0)
	if not undead:
		_part(body, _cylinder(0.2, 0.27, 0.16), Vector3(0, 2.02, 0), Color(0.18, 0.12, 0.09))
		_part(body, _cylinder(0.42, 0.42, 0.04), Vector3(0, 1.95, 0), Color(0.18, 0.12, 0.09))
		_part(body, _block(Vector3(0.08, 0.12, 1.1)), Vector3(0.2, 1.38, -0.75), Color(0.1, 0.1, 0.11))
	return body


func _limb(body: Node3D, limb_name: String, at: Vector3) -> Node3D:
	var limb := Node3D.new()
	limb.name = limb_name
	limb.position = at
	body.add_child(limb)
	return limb


func _walk(body: Node3D, phase: float, width: float) -> void:
	body.get_node("LegL").rotation.x = sin(phase) * width
	body.get_node("LegR").rotation.x = -sin(phase) * width


func _burst(at: Vector3, count: int, color: Color, speed: float, size: float, life: float, push: Vector3) -> void:
	if STAGE == 1:
		return
	for i in count:
		var way := Vector3(rng.randfn(), rng.randfn() * 0.7 + 0.3, rng.randfn()).normalized()
		var bright := 3.0 if color.r > 0.9 else 0.0
		var node := _part(self, _ball(size * rng.randf_range(0.5, 1.2), 6), at, color, bright)
		node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		bits.append({"node": node, "speed": (way + push * 0.7) * speed * rng.randf_range(0.3, 1.0),
				"life": life * rng.randf_range(0.6, 1.0), "age": 0.0})


func _move_bits(delta: float) -> void:
	for i in range(bits.size() - 1, -1, -1):
		var bit := bits[i]
		bit.age += delta
		if bit.age >= bit.life:
			bit.node.queue_free()
			bits.remove_at(i)
			continue
		bit.speed.y -= 9.0 * delta
		bit.node.position += bit.speed * delta
		bit.node.position.y = maxf(bit.node.position.y, 0.05)
		bit.node.scale = Vector3.ONE * (1.0 - bit.age / bit.life)


func _part(parent: Node, mesh: Mesh, at: Vector3, color: Color, glow := 0.0) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	var paint := StandardMaterial3D.new()
	paint.albedo_color = color if STAGE > 1 else Color.from_hsv(0, 0, 0.35 + color.get_luminance() * 0.5)
	paint.roughness = 0.85
	if glow > 0.0 and STAGE > 1:
		paint.emission_enabled = true
		paint.emission = color
		paint.emission_energy_multiplier = glow
	node.material_override = paint
	parent.add_child(node)
	return node


func _cylinder(top: float, bottom: float, height: float) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.top_radius = top
	mesh.bottom_radius = bottom
	mesh.height = height
	mesh.radial_segments = 40 if bottom > 3.0 else 9
	mesh.rings = 1
	return mesh


func _ball(radius: float, segments := 16) -> SphereMesh:
	var mesh := SphereMesh.new()
	mesh.radius = radius
	mesh.height = radius * 2.0
	mesh.radial_segments = segments
	mesh.rings = segments / 2
	return mesh


func _pill(radius: float, height: float) -> CapsuleMesh:
	var mesh := CapsuleMesh.new()
	mesh.radius = radius
	mesh.height = height
	mesh.radial_segments = 12
	mesh.rings = 4
	return mesh


func _block(size: Vector3) -> BoxMesh:
	var mesh := BoxMesh.new()
	mesh.size = size
	return mesh


func _prism(size: Vector3) -> PrismMesh:
	var mesh := PrismMesh.new()
	mesh.size = size
	return mesh


# Sound, made from numbers so that the sample needs no files.

func _make_sound() -> void:
	var beat := 0.0
	while beat < LENGTH:
		_add_sound(beat, 0.28, 0.5, func(t: float) -> float: return sin(TAU * (48.0 * t - 30.0 * t * t)) * exp(-t * 14.0))
		var note: float = [55.0, 55.0, 65.4, 49.0][int(beat / 1.0) % 4]
		_add_sound(beat, 0.24, 0.16, func(t: float) -> float: return signf(sin(TAU * note * 2.0 * t)) * exp(-t * 9.0))
		beat += 0.25 if STAGE == 3 else 0.5
	var shot := next_shot
	while shot < BLAST - 0.2:
		_add_sound(shot, 0.2, 0.4, func(t: float) -> float: return randf_range(-1, 1) * exp(-t * 28.0))
		shot += 0.42
	if STAGE == 3:
		_add_sound(BLAST, 1.8, 0.95, func(t: float) -> float:
			return (randf_range(-1, 1) * 0.5 + sin(TAU * 38.0 * t)) * exp(-t * 3.0))
		_add_sound(BOSS + 0.45, 0.9, 0.8, func(t: float) -> float: return sin(TAU * 34.0 * t) * exp(-t * 5.0))
		_add_sound(BOSS + 1.1, 1.3, 0.35, func(t: float) -> float:
			return signf(sin(TAU * (70.0 - t * 18.0) * t + sin(t * 90.0) * 2.0)) * sin(PI * t / 1.3))
	var data := PackedByteArray()
	data.resize(sound.size() * 2)
	for i in sound.size():
		data.encode_s16(i * 2, int(clampf(sound[i], -1.0, 1.0) * 26000))
	var wave := AudioStreamWAV.new()
	wave.format = AudioStreamWAV.FORMAT_16_BITS
	wave.mix_rate = 22050
	wave.data = data
	speaker.stream = wave
	add_child(speaker)
	speaker.play()


func _add_sound(start: float, length: float, volume: float, shape: Callable) -> void:
	seed(int(start * 100.0))
	var first := int(start * 22050)
	for i in int(length * 22050):
		if first + i < sound.size():
			sound[first + i] += shape.call(i / 22050.0) * volume

extends Node3D
# The quality check: Maren holds the sea wall against one Bellcrab.
#   Play it: aim with the mouse, hold the left button to shoot, hold Space or the right button to duck.
#   --film plays a fixed scene and quits. --still=<seconds>,... <folder> saves pictures of that scene.

const SCENES := [[0.0, "her"], [3.6, "it"], [6.4, "fight"], [14.2, "last"]]
const END := 17.0

var keeper := Keeper.new()
var crab := Bellcrab.new()
var camera := Camera3D.new()
var air := Environment.new()
var sky := ShaderMaterial.new()
var ground_look := ShaderMaterial.new()
var bolt_light := DirectionalLight3D.new()
var beam := Node3D.new()
var face_light := OmniLight3D.new()
var rng := RandomNumberGenerator.new()
var bits: Array[Dictionary] = []
var sparks := MultiMesh.new()
var smokes := MultiMesh.new()
var film := false
var stills: PackedFloat64Array = []
var folder := ""
var clock := 0.0
var shake := 0.0
var bolt := 0.0
var wait := 0.0
var shells: Array[Dictionary] = []
var next_shell := 4.0
var look_at_point := Vector3(0, 1.5, 11)
var health := 30
var done := {}


func _ready() -> void:
	rng.seed = 5
	for arg in OS.get_cmdline_user_args():
		film = film or arg == "--film"
		if arg.begins_with("--still="):
			film = true
			stills = arg.trim_prefix("--still=").split_floats(",")
		elif not arg.begins_with("--"):
			folder = arg
	_make_air()
	_make_place()
	add_child(keeper)
	
	add_child(crab)
	Looks.set_air(Color(0.66, 0.72, 0.92), 0.92)
	crab.position = Vector3(0.9, 0, 11.5)
	crab.rotation.y = PI
	crab.feet.clear()
	for i in 4:
		crab.feet.append(crab.to_global(crab._home(i)))
	add_child(camera)
	# A soft light beside the camera, so that her face can be read when she is close.
	face_light.light_color = Color(0.86, 0.92, 1.0)
	face_light.omni_range = 4.0
	face_light.position = Vector3(-1.5, 0.55, -0.5)
	face_light.shadow_enabled = false
	camera.add_child(face_light)
	face_light.light_energy = 0.0
	camera.near = 0.05
	camera.far = 260.0
	camera.make_current()
	_make_bits()
	if not film or OS.get_cmdline_user_args().has("--fast"):
		_go_fast()
	if not film:
		Input.mouse_mode = Input.MOUSE_MODE_CONFINED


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


func _make_bits() -> void:
	for pair: Array in [[sparks, "spark", 420], [smokes, "smoke", 130]]:
		var mesh: MultiMesh = pair[0]
		mesh.transform_format = MultiMesh.TRANSFORM_3D
		mesh.use_colors = true
		mesh.mesh = QuadMesh.new()
		mesh.instance_count = pair[2]
		var show := MultiMeshInstance3D.new()
		show.multimesh = mesh
		show.material_override = ShaderMaterial.new()
		show.material_override.shader = load("res://look/%s.gdshader" % pair[1])
		show.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		show.custom_aabb = AABB(Vector3(-100, -50, -100), Vector3(200, 100, 200))
		add_child(show)


func _add(kind: String, at: Vector3, speed: Vector3, life: float, size: float, color: Color, more := {}) -> void:
	var bit := {"kind": kind, "at": at, "speed": speed, "life": life, "age": 0.0, "size": size, "color": color, "fall": 0.0, "long": 1.0, "grow": 0.0}
	bit.merge(more, true)
	bits.append(bit)


func _any() -> Vector3:
	return Vector3(rng.randfn(), rng.randfn(), rng.randfn()) * 0.6


func _shoot() -> void:
	keeper.shoot()
	shake = maxf(shake, 0.22)
	var start := keeper.muzzle()
	var hit := look_at_point + _any() * 0.07
	var way := (hit - start).normalized()
	_add("spark", start, Vector3.ZERO, 0.06, 0.75, Color(3.0, 1.7, 0.6))
	for i in 9:
		_add("spark", start, way * rng.randf_range(3, 11) + _any() * 2.2, rng.randf_range(0.08, 0.2), 0.05, Color(3, 1.6, 0.5), {"long": 5.0})
	_add("spark", (start + hit) / 2.0, way * 0.01, 0.07, 0.07, Color(3.0, 1.9, 0.8), {"long": start.distance_to(hit) / 0.07})
	_add("smoke", start, way * 1.6 + Vector3(0.5, 0.5, 0), 0.32, 0.05, Color(0.24, 0.27, 0.34, 0.5), {"grow": 0.45})
	var close := hit.distance_to(crab.eye_at()) < 1.7
	if close:
		crab.hit()
		health -= 1
	for i in 26 if close else 8:
		_add("spark", hit, (_any() - way * 1.1) * rng.randf_range(2, 6.5), rng.randf_range(0.2, 0.65), rng.randf_range(0.025, 0.06), Color(3.4, 1.5, 0.35), {"fall": 9.0, "long": 4.5})
	_add("spark", hit, Vector3.ZERO, 0.09, 0.8, Color(3, 1.5, 0.5))
	_add("smoke", hit, Vector3(0.4, 0.7, -0.3), 0.5, 0.16, Color(0.20, 0.18, 0.20, 0.6), {"grow": 1.0})


func _fire_shell(target: Vector3) -> void:
	crab.shoot()
	var start := crab.muzzle()
	shells.append({"from": start, "to": target, "age": 0.0, "long": start.distance_to(target) / 17.0})
	shake = maxf(shake, 0.3)
	_add("spark", start, Vector3.ZERO, 0.12, 1.9, Color(1.8, 0.8, 0.2))
	for i in 10:
		_add("smoke", start, (target - start).normalized() * rng.randf_range(1, 5) + _any(), rng.randf_range(0.7, 1.5), 0.3, Color(0.26, 0.24, 0.24, 0.5), {"grow": 1.1})


func _blast(at: Vector3) -> void:
	shake = 1.0
	_add("spark", at, Vector3.ZERO, 0.16, 3.6, Color(1.5, 0.75, 0.25))
	for i in 90:
		_add("spark", at, _any() * 9.0 + Vector3.UP * 3.0, rng.randf_range(0.3, 1.1), rng.randf_range(0.015, 0.045), Color(3.8, 1.3, 0.22), {"fall": 11.0, "long": 7.0})
	for i in 20:
		_add("smoke", at + _any() * 0.25, _any() * 1.5 + Vector3.UP * 2.2, rng.randf_range(0.35, 0.85), 0.40, Color(0.17, 0.15, 0.18, 0.8), {"grow": 1.3, "hot": 1.0})
	for i in 30:
		_add("spark", at, _any() * 3.4 + Vector3.UP * 4.2, rng.randf_range(0.5, 1.0), 0.022, Color(0.34, 0.44, 0.50), {"fall": 9.0, "long": 5.0})


func _once(name: String, at: float) -> bool:
	if clock < at or done.has(name):
		return false
	done[name] = true
	return true


func _physics_process(delta: float) -> void:
	clock += delta
	wait -= delta
	shake = maxf(shake - delta * 2.2, 0.0)
	crab.target = keeper.global_position + Vector3(0, 1.35, 0)
	if film:
		_play_scene(delta)
	else:
		_play(delta)
	keeper.aim = look_at_point
	_move_shells(delta)
	var feet: Array[Vector4] = []
	for foot in crab.feet:
		feet.append(Vector4(foot.x, foot.y, foot.z, 0.30))
	for side in ["l", "r"]:
		var ankle := keeper.global_transform * keeper.rig.at("foot." + side).origin
		feet.append(Vector4(ankle.x, ankle.y - 0.09, ankle.z + 0.05, 0.22))
	ground_look.set_shader_parameter("feet", feet)
	_move_bits(delta)
	beam.rotation = Vector3(0.05, clock * 0.55 + 2.2, 0)
	if rng.randf() < delta * 0.16 or _once("bolt", 7.9) or _once("bolt2", 4.3):
		bolt = 0.5
	bolt = maxf(bolt - delta * 2.4, 0.0)
	var flicker := bolt * (0.6 + 0.4 * sin(clock * 70.0))
	sky.set_shader_parameter("bolt", flicker)
	bolt_light.light_energy = flicker * 1.5
	if film and clock >= END and stills.is_empty():
		get_tree().quit()


func _play(delta: float) -> void:
	var size := get_viewport().get_visible_rect().size
	var mouse := get_viewport().get_mouse_position()
	look_at_point = camera.project_position(mouse, 13.0)
	var away := (mouse / size - Vector2(0.5, 0.5)) * 2.0
	keeper.ducking = Input.is_key_pressed(KEY_SPACE) or Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT)
	if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) and wait <= 0.0 and keeper.duck < 0.1:
		_shoot()
		wait = 0.17
	crab.position.x = 0.7 + sin(clock * 0.35) * 2.2
	crab.position.z = move_toward(crab.position.z, 7.8, delta * 0.8)
	next_shell -= delta
	crab.charge = clampf(1.0 - next_shell / 1.6, 0.0, 1.0)
	if next_shell <= 0.0:
		next_shell = 4.5
		_fire_shell(Vector3(rng.randf_range(-0.6, 0.6), 1.0, 1.1))
	if Input.is_key_pressed(KEY_ESCAPE):
		get_tree().quit()
	_camera(Vector3(-0.72 - away.x * 0.12, 1.66 - keeper.duck * 0.20, -1.75), Vector3(-0.25 - away.x * 1.2, 1.55 - away.y * 0.7, 9.0), 52.0)


func _play_scene(delta: float) -> void:
	var name := ""
	var start := 0.0
	for scene: Array in SCENES:
		if clock >= scene[0]:
			name = scene[1]
			start = scene[0]
	var t := clock - start
	face_light.light_energy = 0.45 if name == "her" else 0.0
	match name:
		"her":
			keeper.ready_to_shoot = smoothstep(2.1, 2.9, t)
			keeper.head_to = Vector3(1.5, 1.7, 9) if t < 2.2 else Vector3.INF
			look_at_point = crab.eye_at()
			var turn := lerpf(0.75, 0.28, smoothstep(0.0, 3.6, t))
			var far := lerpf(0.92, 1.75, smoothstep(0.3, 3.6, t))
			var high := lerpf(1.545, 1.43, smoothstep(0.3, 3.6, t))
			_camera(Vector3(sin(turn) * far, high + 0.05, cos(turn) * far), Vector3(0.0, high, 0), 36.0)
		"it":
			crab.position.z = lerpf(11.5, 7.6, t / 2.8)
			_camera(Vector3(-1.9 + t * 0.15, 0.42, 3.4), Vector3(0.7, 1.45, 8.5), 46.0)
		"fight":
			keeper.ready_to_shoot = 1.0
			keeper.head_to = Vector3.INF
			crab.position = Vector3(0.9 + sin(t * 0.8) * 0.5, 0, 7.6)
			keeper.ducking = t > 2.75 and t < 4.7
			look_at_point = look_at_point.lerp(crab.eye_at() + Vector3(sin(t * 3.0) * 0.12, cos(t * 2.3) * 0.10, 0), 1.0 - exp(-9.0 * delta))
			if wait <= 0.0 and keeper.duck < 0.05 and ((t > 0.4 and t < 2.5) or (t > 5.3 and t < 7.5)):
				_shoot()
				wait = 0.17
			crab.charge = smoothstep(1.3, 2.9, t) if t < 3.0 else 0.0
			if _once("shell", start + 3.0):
				_fire_shell(Vector3(0.35, 1.15, 1.25))
			_camera(Vector3(-0.66, 1.62 - keeper.duck * 0.24, -1.50 + t * 0.03), Vector3(0.45, 1.42 - keeper.duck * 0.12, 7.0), 46.0)
		"last":
			if _once("end", start):
				for i in 3:
					_blast(crab.eye_at() + _any() * 0.4)
				bolt = 1.0
			crab.wound = smoothstep(0.0, 0.9, t)
			keeper.ready_to_shoot = 1.0 - smoothstep(0.8, 1.5, t)
			keeper.head_to = crab.eye_at()
			_camera(Vector3(1.35 - t * 0.05, 1.25, -1.9), Vector3(0.10, 1.38, 3.0), 42.0)


func _camera(at: Vector3, to: Vector3, lens: float) -> void:
	var wobble := Vector3(sin(clock * 0.9), sin(clock * 1.3 + 1.0), 0) * 0.008
	wobble += Vector3(sin(clock * 53.0), sin(clock * 61.0), 0) * 0.055 * shake * shake
	camera.position = at + wobble
	camera.look_at(to + wobble * 2.0)
	camera.fov = lens


func _move_shells(delta: float) -> void:
	for i in range(shells.size() - 1, -1, -1):
		var shell := shells[i]
		shell.age += delta
		var t: float = shell.age / shell.long
		var at: Vector3 = shell.from.lerp(shell.to, t) + Vector3.UP * sin(t * PI) * 1.1
		_add("spark", at, Vector3.ZERO, 0.05, 0.8, Color(3.4, 1.3, 0.3))
		_add("spark", at, _any(), 0.4, 0.10, Color(3, 1.0, 0.2), {"fall": 2.0})
		_add("smoke", at, _any() * 0.2, 0.9, 0.16, Color(0.22, 0.2, 0.2, 0.55), {"grow": 0.5})
		if t >= 1.0:
			_blast(shell.to)
			shells.remove_at(i)


func _move_bits(delta: float) -> void:
	var counts := {"spark": 0, "smoke": 0}
	var eye := camera.global_position
	for i in range(bits.size() - 1, -1, -1):
		var bit := bits[i]
		bit.age += delta
		if bit.age >= bit.life:
			bits.remove_at(i)
			continue
		bit.speed.y -= bit.fall * delta
		bit.at += bit.speed * delta
		if bit.at.y < 0.02 and bit.fall > 0.0:
			bit.at.y = 0.02
			bit.speed = bit.speed * Vector3(0.5, -0.35, 0.5)
		var mesh: MultiMesh = sparks if bit.kind == "spark" else smokes
		var n: int = counts[bit.kind]
		if n >= mesh.instance_count:
			continue
		counts[bit.kind] = n + 1
		var left: float = 1.0 - bit.age / bit.life
		var to_eye: Vector3 = (eye - bit.at).normalized()
		var size: float = bit.size + bit.grow * bit.age
		var up := Vector3.UP
		if bit.long > 1.0 and bit.speed.length() > 0.001:
			up = bit.speed.normalized()
		var right := up.cross(to_eye).normalized()
		if right.length() < 0.5:
			right = Vector3.RIGHT
		mesh.set_instance_transform(n, Transform3D(Basis(right * size, up * size * bit.long, right.cross(up) * size), bit.at))
		var color: Color = bit.color
		if bit.has("hot"): # Fire lights the smoke from inside at first.
			color = color.lerp(Color(2.6, 0.85, 0.18, color.a), pow(maxf(1.0 - bit.age * 2.6, 0.0), 2.0))
		color.a *= left if bit.kind == "spark" else left * minf(bit.age * 9.0, 1.0)
		mesh.set_instance_color(n, color)
	sparks.visible_instance_count = counts.spark
	smokes.visible_instance_count = counts.smoke


func _process(_delta: float) -> void:
	# Rain falls in a box around the camera.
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
	# Between two stills nothing has to be drawn. This only works with --fixed-fps.
	if folder != "":
		RenderingServer.render_loop_enabled = false
	if stills.size() > 0 and clock >= stills[0]:
		set_process(false)
		RenderingServer.render_loop_enabled = true
		get_tree().paused = true
		for i in 4:
			await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/still-%05.2f.png" % [folder, stills[0]])
		stills.remove_at(0)
		get_tree().paused = false
		set_process(true)
		if stills.is_empty():
			get_tree().quit()

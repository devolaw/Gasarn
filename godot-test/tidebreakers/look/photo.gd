extends Node3D
# Takes pictures of a model from some sides:
#   godot --path . look/photo.tscn -- <model> <folder> <name:x,y,z:x,y,z:lens> ...
# Each view is its name, where the camera is, what it looks at, and its lens in degrees.

func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	add_child(Looks.model(args[0]))
	var air := WorldEnvironment.new()
	var e := Environment.new()
	e.background_mode = Environment.BG_COLOR
	e.background_color = Color(0.20, 0.23, 0.28)
	e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	e.ambient_light_color = Color(0.62, 0.70, 0.86)
	e.ambient_light_energy = 0.6
	e.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	e.ssao_enabled = false
	e.ssao_radius = 0.12
	e.glow_enabled = false
	e.glow_intensity = 0.25
	air.environment = e
	add_child(air)
	for light: Array in [[Vector3(-32, 28, 0), Color(1.0, 0.98, 0.95), 1.0], [Vector3(-25, 205, 0), Color(0.75, 0.88, 1.0), 0.55]]:
		var sun := DirectionalLight3D.new()
		sun.rotation_degrees = light[0]
		sun.light_color = light[1]
		sun.light_energy = light[2]
		sun.shadow_enabled = true
		sun.directional_shadow_max_distance = 8.0
		sun.shadow_bias = 0.02
		sun.shadow_normal_bias = 1.6
		add_child(sun)
	var camera := Camera3D.new()
	camera.near = 0.02
	add_child(camera)
	for view in args.slice(2):
		var parts := view.split(":")
		camera.position = _point(parts[1])
		camera.look_at(_point(parts[2]))
		camera.fov = float(parts[3])
		for i in 2:
			await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/%s.png" % [args[1], parts[0]])
	get_tree().quit()


func _point(text: String) -> Vector3:
	var n := text.split_floats(",")
	return Vector3(n[0], n[1], n[2])

extends Node3D
# A grey room. A scripted player walks forward for 3 seconds and must be stopped by the wall.

const SPEED := 5.0
const WALL_Z := -6.0

var player := CharacterBody3D.new()
var ticks := 0


func _ready() -> void:
	_box(Vector3(0, -0.5, 0), Vector3(16, 1, 16), Color(0.45, 0.45, 0.45))
	_box(Vector3(0, 1, WALL_Z), Vector3(8, 2, 1), Color(0.6, 0.6, 0.6))
	var shape := CollisionShape3D.new()
	shape.shape = CapsuleShape3D.new()
	var mesh := MeshInstance3D.new()
	mesh.mesh = CapsuleMesh.new()
	player.add_child(shape)
	player.add_child(mesh)
	player.position = Vector3(0, 1.01, 4)
	add_child(player)
	var camera := Camera3D.new()
	add_child(camera)
	camera.look_at_from_position(Vector3(7, 6, 9), Vector3(0, 0, -1))
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50, 30, 0)
	sun.shadow_enabled = true
	add_child(sun)
	InputMap.add_action("walk")


func _physics_process(_delta: float) -> void:
	ticks += 1
	if ticks == 1:
		Input.action_press("walk")
	player.velocity = Vector3(0, 0, -SPEED if Input.is_action_pressed("walk") else 0.0)
	player.move_and_slide()
	if ticks == 180:
		_finish()


func _finish() -> void:
	set_physics_process(false)
	# The wall face is at -5.5 and the player is 0.5 thick, so it must stop near -5.0.
	var z := player.position.z
	if absf(z + 5.0) > 0.05:
		print("CHECK FAILED: player stopped at z=%.3f, expected about -5.0" % z)
		get_tree().quit(1)
		return
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--picture="):
			await RenderingServer.frame_post_draw
			get_viewport().get_texture().get_image().save_png(arg.trim_prefix("--picture="))
	print("CHECK PASSED: the wall stopped the player at z=%.3f" % z)
	get_tree().quit()


func _box(at: Vector3, size: Vector3, color: Color) -> void:
	var body := StaticBody3D.new()
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	shape.shape = box
	var mesh := MeshInstance3D.new()
	var cube := BoxMesh.new()
	cube.size = size
	var paint := StandardMaterial3D.new()
	paint.albedo_color = color
	cube.material = paint
	mesh.mesh = cube
	body.add_child(shape)
	body.add_child(mesh)
	body.position = at
	add_child(body)

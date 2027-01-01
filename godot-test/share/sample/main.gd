extends Node3D
# A tiny game that grows over three milestones, used to test the share videos.
# `--demo` plays by itself for 4 seconds and quits, as every Gasarn game must.

const STAGE := 1 # 1 = grey version, 2 = look, 3 = full game

var hero: Node3D
var chasers: Array[Node3D] = []
var ticks := 0


func _ready() -> void:
	var grey := Color(0.5, 0.5, 0.5)
	_box(Vector3(0, -0.5, 0), Vector3(18, 1, 18), grey if STAGE == 1 else Color(0.25, 0.5, 0.28))
	for i in 10:
		var angle := TAU * i / 10.0
		var height := 1.5 + (i * 7 % 5) * 0.4
		_box(Vector3(cos(angle) * 7.5, height / 2, sin(angle) * 7.5), Vector3(1, height, 1),
				grey if STAGE == 1 else Color(0.35, 0.28, 0.45))
	hero = _box(Vector3.ZERO, Vector3(0.9, 1.6, 0.9), grey if STAGE == 1 else Color(0.95, 0.65, 0.2))
	if STAGE == 3:
		for i in 6:
			chasers.append(_box(Vector3.ZERO, Vector3(0.7, 1.1, 0.7), Color(0.5, 0.85, 0.3)))
	var camera := Camera3D.new()
	add_child(camera)
	camera.look_at_from_position(Vector3(0, 11, 13), Vector3(0, 0, 0.5))
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-50, 30, 0)
	sun.shadow_enabled = STAGE > 1
	if STAGE == 3:
		sun.light_color = Color(0.55, 0.65, 1.0)
		var torch := OmniLight3D.new()
		torch.light_color = Color(1.0, 0.6, 0.25)
		torch.light_energy = 4.0
		torch.omni_range = 7.0
		torch.position.y = 2.5
		hero.add_child(torch)
	add_child(sun)
	if STAGE > 1:
		_play_tune()


func _physics_process(_delta: float) -> void:
	ticks += 1
	hero.position = _path(ticks)
	for i in chasers.size():
		chasers[i].position = _path(ticks - 22 - i * 13) + Vector3(0, -0.25, 0)
	if "--demo" in OS.get_cmdline_user_args() and ticks >= 4 * Engine.physics_ticks_per_second:
		get_tree().quit()


func _path(tick: int) -> Vector3:
	var t := tick / 60.0
	return Vector3(sin(t * 1.7) * 5.0, 0.8 + absf(sin(t * 9.0)) * 0.3, sin(t * 3.4) * 3.0)


func _play_tune() -> void:
	var data := PackedByteArray()
	var rate := 22050
	for i in rate * 4:
		var note: float = [220.0, 261.6, 329.6, 261.6][i * 4 / rate % 4]
		var fade := 1.0 - fmod(i * 4.0 / rate, 1.0)
		var value := int(sin(TAU * note * i / rate) * fade * 9000)
		data.append(value & 0xFF)
		data.append((value >> 8) & 0xFF)
	var wave := AudioStreamWAV.new()
	wave.format = AudioStreamWAV.FORMAT_16_BITS
	wave.mix_rate = rate
	wave.data = data
	var speaker := AudioStreamPlayer.new()
	speaker.stream = wave
	add_child(speaker)
	speaker.play()


func _box(at: Vector3, size: Vector3, color: Color) -> MeshInstance3D:
	var mesh := MeshInstance3D.new()
	var cube := BoxMesh.new()
	cube.size = size
	var paint := StandardMaterial3D.new()
	paint.albedo_color = color
	cube.material = paint
	mesh.mesh = cube
	mesh.position = at
	add_child(mesh)
	return mesh

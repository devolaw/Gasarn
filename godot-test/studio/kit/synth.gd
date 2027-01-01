class_name Synth
extends Node
# Sounds and music made from numbers, so that the samples need no sound files. The music gets one more
# layer with each step of the game.

const RATE := 22050

var sounds := {}
var layers: Array[AudioStreamPlayer] = []


func add(sound_name: String, seconds: float, shape: Callable) -> void:
	var player := AudioStreamPlayer.new()
	player.stream = _wave(seconds, shape)
	player.max_polyphony = 4
	add_child(player)
	sounds[sound_name] = player


func play(sound_name: String, pitch := 1.0) -> void:
	sounds[sound_name].pitch_scale = pitch
	sounds[sound_name].play()


# A layer repeats, so its length must be a whole number of bars.
func add_layer(seconds: float, shape: Callable) -> void:
	var player := AudioStreamPlayer.new()
	player.stream = _wave(seconds, shape)
	player.stream.loop_mode = AudioStreamWAV.LOOP_FORWARD
	player.stream.loop_end = int(seconds * RATE)
	add_child(player)
	player.play()
	layers.append(player)


func mix(look: float) -> void:
	for i in layers.size():
		layers[i].volume_db = linear_to_db(clampf(look - i, 0.001, 1.0)) - 7.0


func add_change() -> void: # A rising shimmer, for a change into the next step.
	add("change", 2.2, func(t: float) -> float:
		var tone := sin(TAU * (180.0 + 260.0 * t) * t) + sin(TAU * (271.0 + 390.0 * t) * t) * 0.6
		return (tone * 0.1 + randf_range(-1, 1) * 0.05) * sin(PI * t / 2.2))


func _wave(seconds: float, shape: Callable) -> AudioStreamWAV:
	seed(5)
	var data := PackedByteArray()
	data.resize(int(seconds * RATE) * 2)
	for i in int(seconds * RATE):
		data.encode_s16(i * 2, int(clampf(shape.call(i / float(RATE)), -1.0, 1.0) * 30000))
	var wave := AudioStreamWAV.new()
	wave.format = AudioStreamWAV.FORMAT_16_BITS
	wave.mix_rate = RATE
	wave.data = data
	return wave

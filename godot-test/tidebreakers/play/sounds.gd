class_name Sounds
extends Node3D
# Plays what the program `tune` made. A sound with a place comes from there, and gets lower behind other
# things only by distance. The music is three layers of the same length that always run together.

const LAYERS := ["calm", "drive", "lead"]
# How loud each sound is, in decibels. Nothing here changes what happens in the game.
const LOUD := {"rifle": -7.0, "zap": -6.0, "mortar": -2.0, "weak": -9.0, "shield": -10.0, "blast": -3.0, "burst": 4.0,
	"tear": -2.0, "bolt": -9.0, "warn": -8.0, "stomp": -6.0, "swap": -6.0, "reload": -8.0, "ready": -5.0, "charge": -4.0,
	"ray": -2.0, "hurt": -4.0, "won": -3.0, "lost": -3.0}

const IN_TUNE := ["weak", "warn", "swap", "ready", "charge", "ray", "won", "lost"]

var waves := {} # Name to all its versions.
var near: Array[AudioStreamPlayer] = []
var far: Array[AudioStreamPlayer3D] = []
var last := {}
var clock := 0.0
var music: Array[AudioStreamPlayer] = []
var want := [0.0, 0.0, 0.0] # How much of each layer is heard.
var dip := 0.0 # Large blasts press the music down for a moment.


func _ready() -> void:
	# Many sounds at once must never crackle.
	AudioServer.add_bus_effect(0, AudioEffectHardLimiter.new())
	AudioServer.get_bus_effect(0, 0).ceiling_db = -2.0 # Packing the clip adds up to 1 dB.
	for name: String in LOUD:
		waves[name] = []
		for file in [name, name + "0", name + "1", name + "2"]:
			var path := "res://sounds/%s.wav" % file
			if FileAccess.file_exists(path):
				waves[name].append(AudioStreamWAV.load_from_file(path))
	for i in 10:
		near.append(AudioStreamPlayer.new())
		add_child(near[-1])
	for i in 24:
		var one := AudioStreamPlayer3D.new()
		one.unit_size = 9.0
		one.max_db = 6.0
		one.panning_strength = 0.8
		one.attenuation_filter_cutoff_hz = 20500.0
		add_child(one)
		far.append(one)
	_loop("rain", -15.0)
	for layer: String in LAYERS:
		music.append(_loop("music_" + layer, -80.0))


func _loop(file: String, loud: float) -> AudioStreamPlayer:
	var one := AudioStreamPlayer.new()
	var wave := AudioStreamWAV.load_from_file("res://sounds/%s.wav" % file)
	wave.loop_mode = AudioStreamWAV.LOOP_FORWARD
	wave.loop_end = int(wave.get_length() * wave.mix_rate + 0.5)
	one.stream = wave
	one.volume_db = loud
	add_child(one)
	one.play()
	return one


# Without a place it is heard the same in both ears. The height changes a little each time.
func play(name: String, at := Vector3.INF, more := 0.0, height := 1.0) -> void:
	if clock - last.get(name, -1.0) < 0.035 or waves[name].is_empty(): # Two at once only sound harsh.
		return
	last[name] = clock
	var players: Array = near if at == Vector3.INF else far
	var one: Node = players.pop_front() # The one that began first is the best to take away.
	players.append(one)
	if at != Vector3.INF:
		one.position = at
	one.stream = waves[name][randi() % waves[name].size()]
	one.volume_db = LOUD[name] + more
	# Sounds with a clear note have to stay in tune with the music.
	one.pitch_scale = height * (1.0 if name in IN_TUNE else randf_range(0.96, 1.04))
	one.play()


func layers(calm: float, drive: float, lead: float) -> void:
	want = [calm, drive, lead]


func move(delta: float) -> void:
	clock += delta
	dip = maxf(dip - delta * 1.4, 0.0)
	for i in 3:
		var now := db_to_linear(music[i].volume_db)
		var goal: float = want[i] * (1.0 - 0.45 * minf(dip, 1.3)) * [0.42, 0.50, 0.36][i]
		music[i].volume_db = linear_to_db(maxf(lerpf(now, goal, 1.0 - exp(-4.0 * delta)), 0.0001))

extends Node2D
# "Dragon Table": a staged card game that can show every step of its own making. It tests the share
# videos. Paper cards become real art, and then the cave gets dark and hot. See studio/kit/making_of.gd.

const STEP := 3 # The newest step of this version: 1 = paper, 2 = art, 3 = fire and light.
const COMBO := 11.6 # When the long combo starts.
const ANGER := 15.0
const FINISH := 18.4
const CARD := Vector2(230, 330)

const KINDS := {
	"SPARK": {"color": Color(0.95, 0.72, 0.12), "hit": 4},
	"BLADE": {"color": Color(0.36, 0.52, 0.72), "hit": 6},
	"FLAME": {"color": Color(0.88, 0.3, 0.12), "hit": 7},
	"FROST": {"color": Color(0.2, 0.66, 0.82), "hit": 5},
	"STAR": {"color": Color(0.58, 0.32, 0.8), "hit": 9},
}

var show := MakingOf.new(STEP)
var synth := Synth.new()
var rng := RandomNumberGenerator.new()
var hand_font: Font = preload("res://fonts/caveat.woff2")
var print_font: Font = preload("res://fonts/anton.woff2")
var table := Node2D.new()
var room := ColorRect.new()
var front := Node2D.new()
var lights := Node2D.new()
var glow := GradientTexture2D.new()
var icons := {}
var plays: Array[Dictionary] = [] # Which card hits the dragon when.
var next_play := 0
var hand: Array[Dictionary] = []
var bits: Array[Dictionary] = []
var numbers: Array[Dictionary] = []
var health := 125
var shown_health := 125.0
var combo := 0
var last_hit := -9.0
var hurt := 0.0
var shake := 0.0
var angry := false
var page := Vector2(1920, 1080) # The size of the picture in drawing units.
var dragon_at := Vector2.ZERO


func _ready() -> void:
	rng.seed = 3
	add_child(table)
	room.material = ShaderMaterial.new()
	room.material.shader = preload("res://room.gdshader")
	table.add_child(room)
	front.draw.connect(_draw_front)
	front.material = ShaderMaterial.new()
	front.material.shader = preload("res://ink.gdshader")
	table.add_child(front)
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
	table.add_child(lights)
	var air := WorldEnvironment.new()
	air.environment = Environment.new()
	air.environment.background_mode = Environment.BG_CANVAS
	air.environment.glow_enabled = true
	air.environment.glow_intensity = 0.6
	air.environment.glow_bloom = 0.0
	air.environment.glow_hdr_threshold = 1.05
	add_child(air)
	_make_icons()
	var names := KINDS.keys()
	var at := 1.1
	var i := 0
	while at < COMBO - 0.5:
		plays.append({"at": at, "kind": names[(i * 2) % 5]})
		at += 1.05
		i += 1
	for j in 7:
		plays.append({"at": COMBO + j * 0.3, "kind": names[(j * 3 + 1) % 5]})
	for j in 5:
		_draw_card(j)
		hand[j].at = Vector2(0, 0)
	_make_sounds()
	show.on_change = func(step: int) -> void: synth.play("change", 1.5 if step == 1 else 1.0)
	_physics_process(0.0)
	for card in hand:
		card.at = _place_in_hand(card)


func _physics_process(delta: float) -> void:
	var game_delta := show.advance(delta)
	synth.mix(show.look)
	var screen := get_viewport_rect().size
	var tall := screen.y > screen.x
	page = Vector2(1080, 1080 * screen.y / screen.x) if tall else Vector2(1080 * screen.x / screen.y, 1080)
	dragon_at = Vector2(540, page.y * 0.53) if tall else Vector2(1270, 440)
	_play_cards()
	_move_cards(game_delta)
	_move_dragon(game_delta)
	_move_bits(game_delta)
	shake = maxf(shake - delta * 1.8, 0.0)
	var near := 1.0 + 0.05 * smoothstep(COMBO - 0.5, COMBO + 2.0, show.time) + 0.1 * smoothstep(ANGER, ANGER + 1.5, show.time)
	var zoom := screen.x / page.x * near
	var middle := page * 0.5 if tall else Vector2(1100, 500)
	var push := Vector2(sin(show.clock * 71.0), sin(show.clock * 83.0)) * shake * shake * 22.0
	table.scale = Vector2.ONE * zoom
	table.position = -(middle * zoom - middle * screen.x / page.x) + push
	room.position = Vector2(-60, -60)
	room.size = page + Vector2(120, 120)
	var paint: ShaderMaterial = room.material
	paint.set_shader_parameter("look_art", show.part(1))
	paint.set_shader_parameter("look_night", show.part(2))
	paint.set_shader_parameter("screen", page)
	paint.set_shader_parameter("dragon", dragon_at)
	paint.set_shader_parameter("table", _table_edge())
	paint.set_shader_parameter("seconds", show.clock)
	paint.set_shader_parameter("heat", _fire() * show.part(2) * (0.8 + 0.2 * sin(show.clock * 31.0)))
	front.queue_redraw()
	lights.queue_redraw()
	if show.ended(FINISH):
		get_tree().quit()


func _table_edge() -> float:
	return dragon_at.y + 300.0


func _fire() -> float:
	return smoothstep(ANGER + 0.65, ANGER + 1.0, show.time) * (1.0 - smoothstep(FINISH - 0.9, FINISH - 0.2, show.time))


func _art_at(at: Vector2) -> float:
	return show.passed(1, at.distance_to(dragon_at) / 1300.0)


func _night_at(at: Vector2) -> float:
	return show.passed(2, at.distance_to(dragon_at) / 1300.0)


# The fight.

func _draw_card(place: int) -> void:
	var index := next_play + place
	var kind: String = plays[index].kind if index < plays.size() else KINDS.keys()[index % 5]
	hand.append({"kind": kind, "at": page * 1.1, "turn": 0.5, "size": 0.9, "play": index, "fly": -1.0})


func _place_in_hand(card: Dictionary) -> Vector2:
	var place: int = hand.find(card)
	var tall := page.y > page.x
	var middle := Vector2(540 if tall else 1100, page.y - (185 if tall else 172))
	return middle + Vector2((place - 2) * 196, absf(place - 2) * absf(place - 2) * 13.0)


func _play_cards() -> void:
	if next_play >= plays.size():
		return
	var play := plays[next_play]
	var quick: bool = play.at >= COMBO
	var flight := 0.26 if quick else 0.45
	if show.time >= play.at - flight and hand[0].fly < 0.0:
		hand[0].fly = 0.0
		hand[0].from = hand[0].at
		hand[0].long = flight
		synth.play("card", rng.randf_range(0.9, 1.1))
	if show.time >= play.at:
		_hit(hand[0])
		hand.pop_front()
		next_play += 1
		_draw_card(4)


func _move_cards(delta: float) -> void:
	var soon := 99.0
	if next_play < plays.size():
		soon = plays[next_play].at - show.time
	for i in hand.size():
		var card := hand[i]
		if card.fly >= 0.0:
			card.fly = minf(card.fly + delta / card.long, 1.0)
			var part: float = card.fly * card.fly
			var bend: Vector2 = (card.from + dragon_at) * 0.5 + Vector2(-260, -140)
			card.at = card.from.lerp(bend, part).lerp(bend.lerp(dragon_at, part), part)
			card.size = lerpf(1.2, 0.35, part)
			card.turn = part * TAU * 1.0
			if _art_at(card.at) > 0.4:
				_spark(card.at, KINDS[card.kind].color, 60.0, 9.0)
			continue
		var to := _place_in_hand(card) + Vector2(0, sin(show.clock * 1.6 + i) * 4.0)
		var big := 0.94
		if i == 0 and soon < 0.85 and show.time < COMBO: # The next card lifts out of the hand at once.
			to.y -= 95.0
			big = 1.14
		var quick := minf(delta * 16.0, 1.0)
		card.at = card.at.lerp(to, quick)
		card.turn = lerp_angle(card.turn, 0.0 if big > 1.0 else (i - 2) * 0.07, quick)
		card.size = lerpf(card.size, big, quick)


func _hit(card: Dictionary) -> void:
	var damage: int = KINDS[card.kind].hit
	combo = combo + 1 if show.time - last_hit < 0.6 else 1
	last_hit = show.time
	health = maxi(health - damage, 1)
	hurt = 1.0
	shake = maxf(shake, 0.4 + minf(combo * 0.06, 0.45))
	var color: Color = KINDS[card.kind].color
	for i in 26:
		_spark(dragon_at + Vector2(0, 20), color, 720.0, rng.randf_range(8.0, 20.0))
	numbers.append({"at": dragon_at + Vector2(rng.randf_range(-170, 170), -40), "text": "-%d" % damage, "age": 0.0, "color": color})
	synth.play("hit", (1.0 + combo * 0.07) * lerpf(0.65, 1.0, show.speed()))
	if next_play == plays.size() - 1:
		show.moment(92, "%d cards, one combo" % combo)


func _move_dragon(delta: float) -> void:
	hurt = maxf(hurt - delta * 3.6, 0.0)
	shown_health = lerpf(shown_health, health, minf(delta * 9.0, 1.0))
	if show.time >= ANGER and not angry:
		angry = true
		show.moment(86, "Now it is angry")
		synth.play("roar")
	if _fire() > 0.1:
		shake = maxf(shake, 0.5)
		for i in 7:
			var side := rng.randf_range(-1.0, 1.0)
			bits.append({"at": dragon_at + Vector2(side * 34.0, 128), "speed": Vector2(side * 520.0, rng.randf_range(620, 1050)),
					"color": Color(1.0, rng.randf_range(0.25, 0.62), 0.08), "life": rng.randf_range(0.45, 0.95), "age": 0.0, "size": rng.randf_range(26, 60),
					"fall": -500.0, "grow": 2.4})


func _spark(at: Vector2, color: Color, speed: float, size: float) -> void:
	bits.append({"at": at, "speed": Vector2.from_angle(rng.randf() * TAU) * rng.randf_range(0.2, 1.0) * speed, "color": color,
			"life": rng.randf_range(0.3, 0.8), "age": 0.0, "size": size, "fall": 700.0 if speed > 100.0 else 60.0, "grow": 0.0})


func _move_bits(delta: float) -> void:
	if show.look > 2.3 and rng.randf() < 0.5: # Embers in the air.
		bits.append({"at": Vector2(rng.randf() * page.x, page.y), "speed": Vector2(rng.randf_range(-30, 30), rng.randf_range(-210, -90)),
				"color": Color(1.0, 0.5, 0.14), "life": rng.randf_range(2.0, 4.0), "age": 0.0, "size": rng.randf_range(3, 7), "fall": -20.0, "grow": 0.0})
	for list: Array in [bits, numbers]:
		for i in range(list.size() - 1, -1, -1):
			list[i].age += delta
			if list[i].age > list[i].get("life", 0.9):
				list.remove_at(i)
	for bit in bits:
		bit.speed.y += bit.fall * delta
		bit.at += bit.speed * delta


# Drawing. Everything asks how far its own change has gone.

func _draw_front() -> void:
	_draw_dragon()
	_draw_health()
	for bit in bits:
		if bit.grow > 0.0:
			continue
		var left: float = 1.0 - bit.age / bit.life
		var art := _art_at(bit.at)
		if art < 0.4:
			front.draw_line(bit.at, bit.at - bit.speed.normalized() * 15.0 * left, Color(Ink.PENCIL, 0.7), 2.4, true)
		else:
			var color: Color = bit.color * lerpf(1.1, 1.8, _night_at(bit.at))
			color.a = 1.0
			front.draw_circle(bit.at, bit.size * 0.5 * left, color, true, -1.0, true)
	for i in range(hand.size() - 1, -1, -1):
		if hand[i].fly < 0.0:
			_draw_one_card(hand[i])
	for card in hand:
		if card.fly >= 0.0:
			_draw_one_card(card)
	for number in numbers:
		var pop: float = minf(number.age / 0.12, 1.0) * (1.0 - smoothstep(0.65, 0.9, number.age))
		var at: Vector2 = number.at + Vector2(0, -110.0 * (1.0 - pow(1.0 - number.age / 0.9, 2.0)))
		Ink.words(front, number.text, at, 96.0 * pop, Color(1.0, 0.95, 0.85), _art_at(at), hand_font, print_font, 20.0)
	if combo > 1 and show.time - last_hit < 0.8:
		var since := show.time - last_hit
		var size := 150.0 * (1.0 + 0.5 * maxf(1.0 - since / 0.15, 0.0)) * (1.0 - smoothstep(0.55, 0.8, since))
		var at := dragon_at + (Vector2(0, -400) if page.y > page.x else Vector2(430, -240))
		Ink.words(front, "x%d" % combo, at, size, Color(1.0, 0.62, 0.16), _art_at(at), hand_font, print_font, 26.0)


func _draw_health() -> void:
	var at := Vector2(dragon_at.x, _table_edge() - 22.0)
	var art := _art_at(at)
	var wide := 430.0
	if art > 0.02:
		var seen := clampf(art * 2.0 - 0.6, 0.0, 1.0)
		front.draw_style_box(_plate(Color(0.08, 0.04, 0.06, 0.92 * seen), Color(0.85, 0.62, 0.25, seen)), Rect2(at - Vector2(wide / 2 + 8, 25), Vector2(wide + 16, 50)))
		front.draw_style_box(_plate(Color(0.85, 0.13, 0.12, seen), Color(0, 0, 0, 0)), Rect2(at - Vector2(wide / 2, 17), Vector2(maxf(wide * shown_health / 125.0, 30.0), 34)))
	Ink.words(front, "DRAGON  %d" % roundi(shown_health), at, 38.0, Color(1, 0.96, 0.9), art, hand_font, print_font, 8.0)


func _plate(color: Color, border: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = color
	style.border_color = border
	style.set_border_width_all(4 if border.a > 0.0 else 0)
	style.set_corner_radius_all(14)
	return style


func _draw_one_card(card: Dictionary) -> void:
	var at: Vector2 = card.at
	var art := _art_at(at)
	var night := _night_at(at)
	var kind: Dictionary = KINDS[card.kind]
	var color: Color = kind.color
	var pose := Transform2D(card.turn, Vector2.ONE * card.size, 0.0, at)
	var half := CARD / 2.0
	front.draw_set_transform_matrix(pose)
	var shade := StyleBoxFlat.new()
	shade.bg_color = Color(0, 0, 0, 0.0)
	shade.shadow_color = Color(0, 0, 0, lerpf(0.16, 0.42, art))
	shade.shadow_size = 18
	shade.shadow_offset = Vector2(6, 12)
	shade.set_corner_radius_all(20)
	front.draw_style_box(shade, Rect2(-half, CARD))
	var body := StyleBoxFlat.new()
	body.bg_color = Ink.PAPER.lerp(color.darkened(0.5), art)
	body.border_color = Color(0.8, 0.8, 0.78).lerp(Color(0.93, 0.75, 0.38), art)
	body.set_border_width_all(int(lerpf(2.0, 8.0, art)))
	body.set_corner_radius_all(int(lerpf(6.0, 20.0, art)))
	body.corner_detail = 10
	body.anti_aliasing = true
	front.draw_style_box(body, Rect2(-half, CARD))
	var window := Rect2(-half.x + 20, -half.y + 24, CARD.x - 40, 176)
	if art > 0.02: # The picture, with rays behind it.
		front.draw_rect(window, Color(color.lightened(0.45).lerp(color.darkened(0.35), night), art))
		for i in 9:
			var way := Vector2.from_angle(i * TAU / 9.0 + show.clock * 0.25)
			var wing := way.orthogonal() * 0.16
			var ray := PackedVector2Array([window.get_center(), window.get_center() + (way + wing) * 84.0, window.get_center() + (way - wing) * 84.0])
			front.draw_colored_polygon(ray, Color(color.lightened(0.75), 0.33 * art))
		front.draw_rect(window, Color(0.93, 0.75, 0.38, art), false, 4.0)
		var plate := StyleBoxFlat.new()
		plate.bg_color = Color(0.98, 0.93, 0.8, art)
		plate.set_corner_radius_all(8)
		front.draw_style_box(plate, Rect2(-half.x + 20, 48, CARD.x - 40, 94))
	front.draw_set_transform_matrix(Transform2D.IDENTITY)
	var middle := pose * Transform2D(0.0, window.get_center())
	for layer: Dictionary in icons[card.kind]:
		Ink.draw(front, middle, card.kind + layer.name, layer.points, layer.first, layer.box, layer.color, art, 4.0, 0.2)
	front.draw_set_transform_matrix(pose)
	Ink.words(front, card.kind, Vector2(0, 76), 40.0, Color(0.2, 0.1, 0.08), art, hand_font, print_font)
	Ink.words(front, "%d DAMAGE" % kind.hit, Vector2(0, 118), 25.0, Color(0.55, 0.2, 0.12), art, hand_font, print_font)
	front.draw_set_transform_matrix(Transform2D.IDENTITY)


func _make_icons() -> void:
	var white := Color(0.97, 0.98, 1.0)
	var bolt := PackedVector2Array([Vector2(14, -74), Vector2(-40, 10), Vector2(-6, 10), Vector2(-20, 74), Vector2(42, -18), Vector2(8, -18), Vector2(34, -74)])
	icons.SPARK = [_layer("bolt", bolt, Rect2(0, 0, 44, 44), true, Color(1.0, 0.9, 0.3))]
	var blade := PackedVector2Array([Vector2(0, -78), Vector2(13, -58), Vector2(13, 28), Vector2(-13, 28), Vector2(-13, -58)])
	var guard := PackedVector2Array([Vector2(-38, 26), Vector2(38, 26), Vector2(34, 40), Vector2(-34, 40)])
	var grip := PackedVector2Array([Vector2(-7, 40), Vector2(7, 40), Vector2(9, 72), Vector2(-9, 72)])
	icons.BLADE = [_layer("grip", grip, Rect2(0, 52, 9, 20), true, Color(0.45, 0.24, 0.14)), _layer("blade", blade, Rect2(0, -24, 12, 50), true, white),
			_layer("guard", guard, Rect2(0, 33, 36, 5), true, Color(0.95, 0.74, 0.28))]
	var flame := Ink.curve([Vector2(0, -78), Vector2(26, -34), Vector2(44, 10), Vector2(36, 52), Vector2(0, 72), Vector2(-36, 52), Vector2(-44, 12), Vector2(-26, -14), Vector2(-14, -40)])
	var core := Ink.curve([Vector2(2, -18), Vector2(20, 18), Vector2(18, 50), Vector2(0, 62), Vector2(-18, 50), Vector2(-20, 22)])
	icons.FLAME = [_layer("flame", flame, Rect2(0, 0, 46, 46), false, Color(1.0, 0.48, 0.12)), _layer("core", core, Rect2(0, 12, 20, 20), false, Color(1.0, 0.88, 0.4))]
	icons.FROST = [_layer("star", _star(6, 74, 24), Rect2(0, 0, 46, 46), false, Color(0.78, 0.95, 1.0)), _layer("middle", _star(6, 30, 15), Rect2(0, 0, 16, 16), false, white)]
	icons.STAR = [_layer("star", _star(5, 74, 32), Rect2(0, 0, 46, 46), false, Color(0.98, 0.8, 0.35)), _layer("middle", _star(5, 36, 16), Rect2(0, 0, 18, 18), false, Color(1.0, 0.95, 0.75))]


func _layer(layer_name: String, points: PackedVector2Array, first: Rect2, box: bool, color: Color) -> Dictionary:
	return {"name": layer_name, "points": points, "first": first, "box": box, "color": color}


func _star(tips: int, out: float, inner: float) -> PackedVector2Array:
	var points := PackedVector2Array()
	for i in tips * 2:
		points.append(Vector2.from_angle(i * PI / tips - PI / 2) * (out if i % 2 == 0 else inner))
	return points


func _draw_dragon() -> void:
	var art := _art_at(dragon_at)
	var night := _night_at(dragon_at)
	var roar := smoothstep(ANGER, ANGER + 0.5, show.time)
	var breath := sin(show.time * 2.0)
	var knock := hurt * hurt
	var at := dragon_at + Vector2(sin(show.time * 40.0) * 14.0 * knock, breath * 6.0 - knock * 22.0 - roar * 34.0)
	var size := 1.0 + roar * 0.12
	var body := Transform2D(0.0, Vector2(size, size * (1.0 + breath * 0.012)), 0.0, at)
	var head := Transform2D(sin(show.time * 1.3) * 0.05 + knock * 0.13 * sin(show.time * 37.0), Vector2(size, size), 0.0, at + Vector2(0, breath * 4.0))
	var skin := _lit(Color(0.16, 0.56, 0.4), night)
	var dark := _lit(Color(0.09, 0.34, 0.3), night)
	var belly := _lit(Color(0.93, 0.8, 0.5), night)
	var bone := _lit(Color(0.95, 0.88, 0.72), night)
	var web := _lit(Color(0.75, 0.27, 0.24), night)
	var wing := PackedVector2Array([Vector2(70, 20), Vector2(150, -150), Vector2(235, -270), Vector2(262, -262), Vector2(340, -200), Vector2(440, -60),
			Vector2(372, -74), Vector2(338, 24), Vector2(276, -28), Vector2(226, 92), Vector2(168, 40), Vector2(96, 130)])
	var bone_line := PackedVector2Array([Vector2(74, 30), Vector2(148, -162), Vector2(236, -292), Vector2(256, -284), Vector2(178, -140), Vector2(104, 40)])
	var horn := Ink.curve([Vector2(48, -120), Vector2(70, -205), Vector2(132, -282), Vector2(150, -276), Vector2(128, -200), Vector2(106, -104)])
	var frill := PackedVector2Array([Vector2(98, -84), Vector2(206, -132), Vector2(176, -74), Vector2(218, -42), Vector2(166, -28), Vector2(176, 14), Vector2(96, 14)])
	for side: float in [-1.0, 1.0]:
		var flap := (sin(show.time * 2.6) * 0.07 + roar * 0.22) * art
		var turn := body * Transform2D(-flap * side, Vector2(side * 60, 30)) * Transform2D(0.0, Vector2(-side * 60, -30))
		_half(turn, "wing", wing, Rect2(250, -60, 120, 90), true, web, art, side, 6.0)
		_half(turn, "arm", bone_line, Rect2(190, -130, 20, 60), true, dark, art, side, 5.0)
	Ink.draw(front, body, "body", Ink.curve([Vector2(-60, 40), Vector2(60, 40), Vector2(150, 150), Vector2(190, 300), Vector2(-190, 300), Vector2(-150, 150)]),
			Rect2(0, 190, 130, 105), true, skin, art, 6.0)
	for i in 4:
		var wide := 52.0 + i * 15.0
		Ink.draw(front, body, "belly%d" % i, Ink.oval(Vector2(0, 168 + i * 38), Vector2(wide, 27)), Rect2(0, 190, 40, 30), true, belly, art, 3.5 if art > 0.3 else 0.0)
	for side: float in [-1.0, 1.0]:
		_half(head, "frill", frill, Rect2(140, -40, 24, 24), true, web, art, side, 5.0)
		_half(head, "horn", horn, Rect2(90, -140, 20, 34), true, bone, art, side, 5.0)
	# The lower jaw opens for the roar.
	var open := 14.0 * (0.5 + 0.5 * breath) * art + 84.0 * roar + 24.0 * knock
	var jaw := head * Transform2D(0.0, Vector2(0, open))
	Ink.draw(front, jaw, "jaw", Ink.curve([Vector2(-66, 60), Vector2(66, 60), Vector2(54, 128), Vector2(0, 158), Vector2(-54, 128)]), Rect2(0, 90, 60, 30), true, dark, art, 5.0)
	if open > 6.0 and art > 0.5:
		var throat := Color(0.25, 0.03, 0.06).lerp(Color(3.0, 1.1, 0.2), _fire() * night)
		front.draw_set_transform_matrix(head)
		front.draw_colored_polygon(PackedVector2Array([Vector2(-58, 92), Vector2(58, 92), Vector2(48, 100 + open), Vector2(0, 122 + open), Vector2(-48, 100 + open)]), throat)
		for x: float in [-40.0, -20.0, 20.0, 40.0]:
			front.draw_colored_polygon(PackedVector2Array([Vector2(x - 8, 112 + open - absf(x) * 0.3), Vector2(x + 8, 112 + open - absf(x) * 0.3), Vector2(x, 86 + open - absf(x) * 0.3)]), bone)
		front.draw_set_transform_matrix(Transform2D.IDENTITY)
	Ink.draw(front, head, "head", Ink.curve([Vector2(0, -152), Vector2(66, -138), Vector2(112, -86), Vector2(116, -24), Vector2(88, 26), Vector2(82, 74), Vector2(52, 116),
			Vector2(0, 124), Vector2(-52, 116), Vector2(-82, 74), Vector2(-88, 26), Vector2(-116, -24), Vector2(-112, -86), Vector2(-66, -138)]),
			Rect2(0, -10, 132, 132), false, skin, art, 6.0)
	Ink.draw(front, head, "snout", Ink.curve([Vector2(0, 16), Vector2(50, 34), Vector2(68, 74), Vector2(42, 106), Vector2(0, 114), Vector2(-42, 106), Vector2(-68, 74), Vector2(-50, 34)]),
			Rect2(0, 58, 40, 20), false, skin.lightened(0.13), art, 3.0 if art > 0.3 else 0.0)
	for i in 3:
		var top := Vector2(0, -128 + i * 42)
		Ink.draw(front, head, "scale%d" % i, PackedVector2Array([top + Vector2(0, -24), top + Vector2(17 - i * 3, 0), top + Vector2(0, 22), top + Vector2(-17 + i * 3, 0)]),
				Rect2(top.x, top.y, 6, 6), true, dark, art, 3.0 if art > 0.3 else 0.0)
	for side: float in [-1.0, 1.0]:
		_half(head, "eye", Ink.curve([Vector2(26, -30), Vector2(54, -58), Vector2(92, -58), Vector2(74, -24)]), Rect2(50, -40, 15, 15), false,
				Color(1.0, 0.82, 0.2).lerp(Color(2.4, 1.3, 0.25), night).lerp(Color(3.0, 0.55, 0.15), roar * night), art, side, 4.0, 0.0)
		_half(head, "pupil", Ink.oval(Vector2(60, -42), Vector2(5, 15)), Rect2(50, -40, 5, 5), false, Color(0.08, 0.03, 0.05), art, side, 0.0, 0.0)
		_half(head, "brow", PackedVector2Array([Vector2(14, -38), Vector2(50, -76), Vector2(108, -84), Vector2(98, -62), Vector2(56, -56), Vector2(24, -24)]),
				Rect2(50, -72, 26, 3), true, dark, art, side, 4.0)
		_half(head, "nose", Ink.oval(Vector2(24, 54), Vector2(10, 7)), Rect2(16, 30, 4, 4), false, Color(0.04, 0.12, 0.12), art, side, 0.0, 0.0)
		if roar > 0.0 or art > 0.5:
			_half(head, "fang", PackedVector2Array([Vector2(30, 104), Vector2(50, 98), Vector2(44, 136)]), Rect2(30, 90, 4, 4), true, bone, art, side, 3.0)
	if art < 0.5:
		Ink.words(front, "GREEDY DRAGON", at + Vector2(0, 200), 42.0, Color.WHITE, art, hand_font, print_font)
	if knock > 0.05 and art > 0.4:
		front.draw_texture_rect(glow, Rect2(at - Vector2.ONE * 230, Vector2.ONE * 460), false, Color(1, 1, 1, knock * 0.5))


# Each side of the dragon is the same drawing, turned over.
func _half(pose: Transform2D, picture: String, points: PackedVector2Array, first: Rect2, box: bool, color: Color, art: float, side: float,
		line: float, tone := 0.28) -> void:
	if side < 0.0:
		points = Ink.mirror(points)
		first.position.x = -first.position.x
	Ink.draw(front, pose, "%s%d" % [picture, side], points, first, box, color, art, line, tone)


func _lit(color: Color, night: float) -> Color:
	var fire := Color(0.9, 0.72, 0.62).lerp(Color(1.3, 0.85, 0.6), _fire())
	return color.lerp(Color(color.r * fire.r + 0.03, color.g * fire.g, color.b * fire.b + 0.04), night)


func _draw_lights() -> void:
	var night := show.part(2)
	for bit in bits:
		var left: float = 1.0 - bit.age / bit.life
		if bit.grow > 0.0:
			var size: float = bit.size * (1.0 + bit.grow * (1.0 - left) * 2.0)
			_light(bit.at, size * 1.5, Color(bit.color * 1.5, minf(left * 1.4, 1.0) * 0.26 * maxf(night, 0.3)))
		elif _night_at(bit.at) > 0.1:
			_light(bit.at, bit.size * 2.6 * left + 4.0, Color(bit.color, 0.4 * _night_at(bit.at)))
	if night <= 0.0:
		return
	for side: float in [-1.0, 1.0]:
		_light(dragon_at + Vector2(side * 60, -46), 90.0, Color(1.0, 0.6, 0.15, 0.3 * night))
	for card in hand:
		var dark := _night_at(card.at)
		_light(card.at + Vector2(0, -50), 210.0 * card.size, Color(KINDS[card.kind].color, (0.55 if card.size > 1.0 or card.fly >= 0.0 else 0.2) * dark))
	_light(dragon_at + Vector2(0, 10), 520.0, Color(1.0, 0.45, 0.12, (0.1 + hurt * 0.35) * night))


func _light(at: Vector2, radius: float, color: Color) -> void:
	lights.draw_texture_rect(glow, Rect2(at - Vector2.ONE * radius, Vector2.ONE * radius * 2.0), false, color)


func _make_sounds() -> void:
	add_child(synth)
	synth.add_change()
	synth.add("card", 0.2, func(t: float) -> float: return randf_range(-1, 1) * sin(PI * minf(t / 0.16, 1.0)) * 0.2)
	synth.add("hit", 0.5, func(t: float) -> float:
		return tanh(sin(TAU * (170.0 - 190.0 * t) * t) * 2.0) * exp(-t * 11.0) * 0.5 + randf_range(-1, 1) * exp(-t * 22.0) * 0.3 + sin(TAU * 1320.0 * t) * exp(-t * 16.0) * 0.1)
	synth.add("roar", 3.2, func(t: float) -> float:
		var loud := sin(PI * minf(t / 3.2, 1.0))
		return (tanh(sin(TAU * (78.0 - t * 9.0) * t + sin(t * 88.0) * 2.6) * 2.6) * exp(-t * 1.1) * 0.6 + randf_range(-1, 1) * smoothstep(0.5, 0.9, t) * 0.3) * loud)
	var tap := func(t: float) -> float: # Fingers on a desk.
		var beat := fmod(t, 0.5)
		return sin(TAU * 190.0 * beat) * exp(-beat * 40.0) * 0.5 + sin(TAU * 260.0 * fmod(t, 0.25)) * exp(-fmod(t, 0.25) * 60.0) * 0.18
	var strings := func(t: float) -> float:
		var note: float = [146.83, 220.0, 174.61, 220.0, 130.81, 196.0, 164.81, 196.0][int(t * 4.0) % 8]
		return (sin(TAU * note * t) + sin(TAU * note * 2.0 * t) * 0.5 + sin(TAU * note * 3.0 * t) * 0.25) * exp(-fmod(t, 0.25) * 7.0) * 0.2
	var war := func(t: float) -> float:
		var beat := fmod(t, 1.0)
		var note: float = [73.42, 73.42, 65.41, 65.41][int(t) % 4]
		return sin(TAU * (62.0 - 20.0 * beat) * beat) * exp(-beat * 6.0) * 0.6 + tanh(sin(TAU * note * t) * 2.0) * 0.1
	for layer: Callable in [tap, strings, war]:
		synth.add_layer(4.0, layer)

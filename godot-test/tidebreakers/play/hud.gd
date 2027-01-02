class_name Hud
extends Control
# What the player has to know, drawn by code: who fights, life, shots, the mark, and the next danger.
# All is slanted a little and has hard edges, so that it belongs to the drawn world.

const DARK := Color(0.045, 0.065, 0.12, 0.82)
const PAPER := Color(0.97, 0.94, 0.86)
const RED := Color(1.0, 0.30, 0.16)
const SLANT := 0.22

var squad: Squad
var effects: Effects
var camera: Camera3D
var mark := Vector2(960, 540) # Where the player aims.
var hit_time := 0.0
var show_fight := 0.0 # 0 = only names and titles, 1 = all.
var title := ""
var subtitle := ""
var title_age := 9.0
var banner := -1 # Whose name is shown large, or -1.
var banner_age := 0.0
var pop := 0.0 # The card of the new leader jumps up when the player changes.
var faces: Array[Texture2D] = []
var font := FontVariation.new()
var clock := 0.0
var ending := ""


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	font.base_font = ThemeDB.fallback_font
	font.variation_embolden = 1.1
	font.variation_transform = Transform2D(Vector2(1, SLANT), Vector2(0, 1), Vector2.ZERO)


func say(big: String, small: String) -> void:
	title = big
	subtitle = small
	title_age = 0.0


func name_of(i: int) -> void:
	banner = i
	banner_age = 0.0


# A picture of each face, taken once in the game itself.
func take_faces() -> void:
	for one in squad.people:
		var view := SubViewport.new()
		view.size = Vector2i(220, 220)
		view.render_target_update_mode = SubViewport.UPDATE_ONCE
		var eye := Camera3D.new()
		view.add_child(eye)
		add_child(view)
		var head := one.global_transform * (one.rig.at("head").origin + Vector3(0, 0.075, 0))
		var ahead := one.rig.at("head").basis * (one.rig.rest[one.rig.ids["head"]].basis.inverse() * Vector3(0.42, 0.06, 0.9))
		eye.position = head + ahead.normalized() * 0.80
		eye.look_at(head)
		eye.fov = 23.0
		eye.near = 0.03
		one.blink = 9.0 # With open eyes.
		one.next_blink = 1.5
		one._tell("shut", 0.0)
		faces.append(view.get_texture())


func _process(delta: float) -> void:
	clock += delta
	title_age += delta
	banner_age += delta
	pop = maxf(pop - delta * 3.5, 0.0)
	hit_time = maxf(hit_time - delta * 5.0, 0.0)
	queue_redraw()


func _slab(at: Vector2, size_now: Vector2, color: Color) -> void:
	var s := size_now.y * SLANT
	draw_colored_polygon(PackedVector2Array([at + Vector2(s, 0), at + Vector2(size_now.x + s, 0), at + Vector2(size_now.x, size_now.y), at + Vector2(0, size_now.y)]), color)


func _text(at: Vector2, words: String, height: int, color: Color, align := HORIZONTAL_ALIGNMENT_LEFT, wide := -1.0) -> void:
	if align == HORIZONTAL_ALIGNMENT_CENTER and wide < 0.0:
		at.x -= font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, height).x / 2.0
		align = HORIZONTAL_ALIGNMENT_LEFT
	draw_string_outline(font, at, words, align, wide, height, maxi(height / 5, 4), Color(0.03, 0.04, 0.09, color.a))
	draw_string(font, at, words, align, wide, height, color)


func _bar(at: Vector2, size_now: Vector2, much: float, color: Color) -> void:
	_slab(at, size_now, DARK)
	if much > 0.0:
		_slab(at + Vector2(3, 3), Vector2((size_now.x - 6) * clampf(much, 0.0, 1.0), size_now.y - 6), color)


func _draw() -> void:
	if squad == null:
		return
	if effects.flash > 0.0:
		draw_rect(Rect2(Vector2.ZERO, size), Color(1.0, 0.96, 0.88, effects.flash))
	if show_fight > 0.01:
		_edges()
		_machines()
		_numbers()
		if squad.strike < 0.0:
			_mark()
		_team()
	_titles()


# Red corners when she is hit.
func _edges() -> void:
	if squad.hurt <= 0.0:
		return
	var red := Color(RED, squad.hurt * 0.45)
	var none := Color(RED, 0.0)
	var deep := 170.0
	for side: Array in [[Vector2(0, 0), Vector2(size.x, 0), Vector2(0, deep)], [Vector2(0, size.y), size, Vector2(0, -deep)],
			[Vector2(0, 0), Vector2(0, size.y), Vector2(deep, 0)], [Vector2(size.x, 0), size, Vector2(-deep, 0)]]:
		draw_polygon(PackedVector2Array([side[0], side[1], side[1] + side[2], side[0] + side[2]]), PackedColorArray([red, red, none, none]))


func _machines() -> void:
	for foe in squad.foes:
		if foe.dead or camera.is_position_behind(foe.middle()):
			continue
		var far := camera.global_position.distance_to(foe.middle())
		if far > 17.0:
			continue
		if foe is Bellcrab:
			var x := size.x / 2.0 - 380.0
			_bar(Vector2(x, 44), Vector2(760, 24), foe.life / foe.most, RED)
			_text(Vector2(x + 14, 36), foe.title, 26, PAPER)
		else:
			var at := camera.unproject_position(foe.global_position + Vector3.UP * (0.55 if foe is Gull else 2.15))
			if foe is Shellback and foe.shield > 0.0:
				_bar(at + Vector2(-58, -14), Vector2(116, 11), foe.shield / 26.0, Color(0.45, 0.80, 1.0))
			if foe.life < foe.most:
				_bar(at + Vector2(-44, 0), Vector2(88, 11), foe.life / foe.most, RED)
		if foe.charge > 0.05: # The warning: a ring that closes around the thing that will shoot.
			var eye := camera.unproject_position(foe.weak())
			var wide := lerpf(95.0, 26.0, foe.charge)
			draw_arc(eye, wide, 0, TAU, 40, Color(RED, 0.35 + 0.65 * foe.charge), 4.0, true)
			if foe.charge > 0.5 and int(clock * 9.0) % 2 == 0 and not foe is Gull:
				_text(eye + Vector2(0, -wide - 12), "!", 54, RED, HORIZONTAL_ALIGNMENT_CENTER)


func _numbers() -> void:
	for one in effects.numbers:
		if camera.is_position_behind(one.at):
			continue
		var t: float = one.age / 0.8
		var pop := 1.0 + 0.7 * maxf(1.0 - one.age * 9.0, 0.0)
		var at := camera.unproject_position(one.at) + Vector2(0, -46.0 * sqrt(t))
		var color := Color(1.0, 0.80, 0.25) if one.weak else PAPER
		color.a = clampf((1.0 - t) * 3.0, 0.0, 1.0)
		_text(at, str(one.much), int((34 if one.weak else 23) * pop), color, HORIZONTAL_ALIGNMENT_CENTER)


func _mark() -> void:
	var one := squad.leader()
	var i := squad.lead
	var color: Color = one.about.color.lerp(Color.WHITE, 0.35)
	var wide := 30.0 + 16.0 * one.kick
	for k in 4:
		var a := k * PI / 2.0 + PI / 4.0
		draw_arc(mark, wide, a - 0.42, a + 0.42, 10, Color(0.03, 0.04, 0.09, 0.8), 7.0, true)
		draw_arc(mark, wide, a - 0.40, a + 0.40, 10, color, 3.5, true)
	draw_circle(mark, 3.5, color)
	if hit_time > 0.0:
		for k in 4:
			var way := Vector2.from_angle(k * PI / 2.0 + PI / 4.0)
			draw_line(mark + way * 11, mark + way * (19 + 9 * hit_time), Color(1, 0.85, 0.3, hit_time), 4.0, true)
	# Each shot that is left is one short line around the mark.
	var most: int = one.about.magazine
	for k in most:
		var a := PI * 0.30 - PI * 0.60 * (k + 0.5) / most
		var way := Vector2.from_angle(a)
		var full: bool = k < squad.ammo[i]
		draw_line(mark + way * 62, mark + way * 74, color if full else Color(1, 1, 1, 0.18), clampf(96.0 / most, 2.5, 9.0))
	if squad.load_left[i] > 0.0:
		var t: float = 1.0 - squad.load_left[i] / Squad.RELOAD
		draw_arc(mark, 50, -PI / 2, -PI / 2 + TAU * t, 40, color, 6.0, true)
		_text(mark + Vector2(0, 96), "RELOAD", 22, color, HORIZONTAL_ALIGNMENT_CENTER)


func _team() -> void:
	var wide := 300.0
	var y := size.y - 128.0
	for i in 3:
		var led := i == squad.lead
		var x := size.x / 2.0 - wide * 1.5 - 24 + i * (wide + 24)
		var at := Vector2(x, y - ((14 + 26 * sin(pop * PI)) if led else 0.0))
		var color: Color = squad.people[i].about.color
		var alive: bool = squad.life[i] > 0.0
		_slab(at, Vector2(wide, 96), DARK.lerp(Color(color, 0.95), pop) if led else DARK)
		if led:
			_slab(at + Vector2(-9, 0), Vector2(9, 96), color)
			_slab(at + Vector2(-4, 96), Vector2(wide, 6), color)
		if i < faces.size():
			var s := 96 * SLANT
			var corners := PackedVector2Array([at + Vector2(s, 0), at + Vector2(104 + s, 0), at + Vector2(104, 96), at + Vector2(0, 96)])
			var uv := PackedVector2Array([Vector2(0.16, 0), Vector2(1, 0), Vector2(0.84, 1), Vector2(0, 1)])
			draw_colored_polygon(corners, Color.WHITE if alive else Color(0.35, 0.35, 0.42), uv, faces[i])
		_text(at + Vector2(128, 32), squad.people[i].about.name, 25, color.lerp(Color.WHITE, 0.45))
		_text(at + Vector2(wide - 14, 32), str(i + 1), 21, Color(1, 1, 1, 0.55))
		_bar(at + Vector2(118, 44), Vector2(wide - 128, 16), squad.life[i] / Squad.LIFE, Color(0.42, 0.92, 0.55) if squad.life[i] > 35.0 else RED)
		var shots: float = float(squad.ammo[i]) / squad.people[i].about.magazine
		if squad.load_left[i] > 0.0:
			shots = 1.0 - squad.load_left[i] / Squad.RELOAD
		_bar(at + Vector2(114, 66), Vector2(wide - 128, 12), shots, color if squad.load_left[i] <= 0.0 else Color(0.6, 0.6, 0.65))
	# The team attack.
	var at := Vector2(size.x / 2.0 - 260, size.y - 176.0)
	var full := squad.gauge >= 1.0
	_bar(at, Vector2(520, 14), squad.gauge, Color(1.0, 0.78, 0.25) if not full or int(clock * 6.0) % 2 == 0 else Color.WHITE)
	if full:
		_text(at + Vector2(260, -10), "Q   TEAM ATTACK", 26, Color(1.0, 0.85, 0.35), HORIZONTAL_ALIGNMENT_CENTER)


func _titles() -> void:
	if banner >= 0 and banner_age < 1.6:
		var one := squad.people[banner]
		var t := 1.0 - pow(1.0 - clampf(banner_age * 3.5, 0.0, 1.0), 3.0)
		var out := clampf((1.6 - banner_age) * 6.0, 0.0, 1.0)
		var color: Color = one.about.color
		var at := Vector2(lerpf(-900.0, 110.0, t), size.y * 0.77)
		_slab(at + Vector2(-400, 0), Vector2(1120 * out, 150), Color(DARK, 0.88 * out))
		_slab(at + Vector2(-400, 150), Vector2(1020 * out, 12), Color(color, out))
		_text(at + Vector2(10, 92), one.about.name, 104, Color(color.lerp(Color.WHITE, 0.55), out))
		_text(at + Vector2(6, 134), one.about.role.to_upper(), 30, Color(PAPER, out))
	if title_age < 2.4:
		var t := 1.0 - pow(1.0 - clampf(title_age * 3.5, 0.0, 1.0), 3.0)
		var out := clampf((2.4 - title_age) * 4.0, 0.0, 1.0)
		var y := size.y * 0.09
		_slab(Vector2(size.x / 2.0 - 460 * t, y), Vector2(900 * t, 104), Color(DARK, 0.8 * out))
		_slab(Vector2(size.x / 2.0 - 480 * t, y + 104), Vector2(900 * t, 7), Color(RED, out))
		_text(Vector2(size.x / 2.0, y + 62), title, 58, Color(PAPER, out * t), HORIZONTAL_ALIGNMENT_CENTER)
		_text(Vector2(size.x / 2.0, y + 93), subtitle, 24, Color(1.0, 0.78, 0.5, out * t), HORIZONTAL_ALIGNMENT_CENTER)
	if ending:
		_slab(Vector2(size.x / 2.0 - 500, size.y * 0.36), Vector2(980, 190), DARK)
		_text(Vector2(size.x / 2.0, size.y * 0.36 + 100), ending, 84, PAPER, HORIZONTAL_ALIGNMENT_CENTER)
		_text(Vector2(size.x / 2.0, size.y * 0.36 + 155), "Press R to play again", 28, Color(1.0, 0.78, 0.5), HORIZONTAL_ALIGNMENT_CENTER)

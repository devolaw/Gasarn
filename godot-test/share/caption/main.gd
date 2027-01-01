extends Control
# Draws the moving text of a video as see-through pictures, one for each frame:
#   godot --path caption -- <titles.json> <folder for the pictures>
# titles.json: {"width", "height", "seconds", "fps", "center", "size", "titles": [
#   {"start", "end", "text", "step", "steps"}]}. Step 0 means a title without the step line.

const IN := 0.55 # Seconds for a word to slide in.
const OUT := 0.3
const WHITE := Color(1.0, 0.97, 0.92)
const ACCENT := Color(1.0, 0.55, 0.16)

var big: Font = preload("res://fonts/anton.woff2")
var small: Font = preload("res://fonts/barlow.woff2")
var center := false
var margin := 110.0


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var spec: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args[0]))
	center = spec.center
	var canvas := SubViewport.new()
	canvas.size = Vector2i(int(spec.width), int(spec.height))
	canvas.transparent_bg = true
	canvas.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(canvas)
	var shade := _shade(Vector2(canvas.size))
	canvas.add_child(shade)
	var titles: Array[Dictionary] = []
	for title: Dictionary in spec.titles:
		titles.append(_build(canvas, title, float(spec.size)))
	for frame in int(ceilf(spec.seconds * spec.fps)):
		var time: float = frame / float(spec.fps)
		var dark := 0.0
		for title in titles:
			dark = maxf(dark, _pose(title, time))
		shade.modulate.a = dark
		await RenderingServer.frame_post_draw
		canvas.get_texture().get_image().save_png("%s/%05d.png" % [args[1], frame])
	get_tree().quit()


# A soft shadow behind the text, so that it reads on any picture without an outline.
func _shade(area: Vector2) -> TextureRect:
	var gradient := Gradient.new()
	var picture := GradientTexture2D.new()
	picture.gradient = gradient
	if center: # Darker at the top edge.
		gradient.offsets = [0.0, 0.55, 1.0]
		gradient.colors = [Color(0, 0, 0, 0.5), Color(0, 0, 0, 0.3), Color(0, 0, 0, 0)]
		picture.fill_to = Vector2(0.0, 1.0)
	else: # A soft corner.
		gradient.offsets = [0.0, 0.45, 1.0]
		gradient.colors = [Color(0, 0, 0, 0.5), Color(0, 0, 0, 0.26), Color(0, 0, 0, 0)]
		picture.fill = GradientTexture2D.FILL_RADIAL
		picture.fill_from = Vector2(0.0, 1.0)
		picture.fill_to = Vector2(0.72, 1.0)
	var shade := TextureRect.new()
	shade.texture = picture
	shade.size = area
	return shade


func _build(canvas: SubViewport, title: Dictionary, font_size: float) -> Dictionary:
	var width: float = canvas.size.x - margin * 2.0
	var words: PackedStringArray = str(title.text).to_upper().split(" ", false)
	var lines := _wrap(words, font_size, width)
	var room := canvas.size.y - 150.0
	while font_size > 40.0 and (lines.size() > 2 or _widest(lines, font_size) > width
			or lines.size() * font_size * 1.18 > room):
		font_size *= 0.92
		lines = _wrap(words, font_size, width)
	var line_height := font_size * 1.18
	var has_step: bool = title.step > 0
	var total := line_height * lines.size() + (70.0 if has_step else 0.0)
	var y: float = (canvas.size.y - total) / 2.0 if center else canvas.size.y - total - 70.0
	var root := Control.new()
	canvas.add_child(root)
	var built := {"start": title.start, "end": title.end, "root": root, "words": [], "bars": [], "label": null}
	if has_step:
		var label := _label("STEP %d" % title.step, small, 52.0, WHITE)
		var label_width := small.get_string_size(label.text, HORIZONTAL_ALIGNMENT_LEFT, -1, 52).x
		var bars := 84.0 * float(title.steps) - 12.0
		var x := (float(canvas.size.x) - label_width - 26.0 - bars) / 2.0 if center else margin
		label.position = Vector2(x, y)
		root.add_child(label)
		built.label = label
		for i in int(title.steps):
			var back := _bar(Vector2(x + label_width + 26.0 + i * 84.0, y + 29.0), Color(1, 1, 1, 0.45))
			root.add_child(back)
			if i < title.step:
				var front := _bar(back.position, ACCENT)
				front.set_meta("newest", i == title.step - 1)
				root.add_child(front)
				built.bars.append(front)
		y += 70.0
	for line in lines:
		var x := (float(canvas.size.x) - _width(line, font_size)) / 2.0 if center else margin
		for word in line.split(" "):
			var window := Control.new() # Words slide up from behind the edge of their window.
			window.clip_contents = true
			window.position = Vector2(x - 6.0, y)
			window.size = Vector2(_width(word, font_size) + 12.0, line_height)
			var number: bool = word[0] >= "0" and word[0] <= "9"
			var label := _label(word, big, font_size, ACCENT if number else WHITE)
			label.position.x = 6.0
			label.set_meta("rest", (line_height - big.get_height(int(font_size))) / 2.0)
			window.add_child(label)
			root.add_child(window)
			built.words.append(label)
			x += _width(word + " ", font_size)
		y += line_height
	return built


# Returns how dark the shade must be.
func _pose(title: Dictionary, time: float) -> float:
	var age: float = time - title.start
	var left: float = title.end - time
	title.root.visible = age >= 0.0 and left > 0.0
	if not title.root.visible:
		return 0.0
	var leaving := 1.0 - clampf(left / OUT, 0.0, 1.0)
	for i in title.words.size():
		var label: Label = title.words[i]
		var arrive := clampf((age - 0.08 - i * 0.07) / IN, 0.0, 1.0)
		var hidden := pow(1.0 - arrive, 4.0) - leaving * leaving
		label.position.y = label.get_meta("rest") + hidden * label.get_parent().size.y * 1.05
	var fade := clampf(age / 0.25, 0.0, 1.0) * (1.0 - leaving)
	if title.label:
		title.label.modulate.a = fade
		title.label.visible_ratio = clampf(age / 0.3, 0.0, 1.0)
	for bar: ColorRect in title.bars:
		var grow := clampf((age - 0.15) / 0.5, 0.0, 1.0) if bar.get_meta("newest") else 1.0
		bar.size.x = 72.0 * (1.0 - pow(1.0 - grow, 3.0))
	for child in title.root.get_children():
		if child is ColorRect:
			child.modulate.a = fade
	return fade


func _label(text: String, font: Font, font_size: float, color: Color) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_font_override("font", font)
	label.add_theme_font_size_override("font_size", int(font_size))
	label.add_theme_color_override("font_color", color)
	label.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.3))
	label.add_theme_constant_override("shadow_offset_x", 0)
	label.add_theme_constant_override("shadow_offset_y", int(font_size * 0.04))
	return label


func _bar(at: Vector2, color: Color) -> ColorRect:
	var bar := ColorRect.new()
	bar.position = at
	bar.size = Vector2(72, 9)
	bar.color = color
	return bar


func _wrap(words: PackedStringArray, font_size: float, width: float) -> PackedStringArray:
	var lines := PackedStringArray()
	for word in words:
		if lines.size() > 0 and _width(lines[-1] + " " + word, font_size) <= width:
			lines[-1] += " " + word
		else:
			lines.append(word)
	return lines


func _widest(lines: PackedStringArray, font_size: float) -> float:
	var widest := 0.0
	for line in lines:
		widest = maxf(widest, _width(line, font_size))
	return widest


func _width(text: String, font_size: float) -> float:
	return big.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, int(font_size)).x

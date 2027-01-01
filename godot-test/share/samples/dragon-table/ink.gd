class_name Ink
extends RefCounted
# Draws pictures that hold two shapes at once. Each one starts as a simple outline by hand (a circle or
# a box on paper), and its points move to the finished drawing. `art` goes from 0 to 1.

const POINTS := 64
const PENCIL := Color(0.15, 0.17, 0.27)
const PAPER := Color(0.985, 0.98, 0.965)

static var made := {}


# `first` is the simple shape: its middle and half size. `as_box` makes a box of it, and not a circle.
# `tone` makes the bottom of the picture darker.
static func draw(on: CanvasItem, pose: Transform2D, picture: String, finished: PackedVector2Array, first: Rect2, as_box: bool,
		color: Color, art: float, line := 5.0, tone := 0.28) -> void:
	if not made.has(picture):
		made[picture] = _pair(finished, first, as_box)
	var pair: Array = made[picture]
	var points := PackedVector2Array()
	points.resize(POINTS)
	var top := INF
	var bottom := -INF
	var redraw := floorf(Engine.get_physics_frames() / 5.0)
	for i in POINTS:
		var shake := Vector2(sin(i * 1.7 + redraw * 2.1), cos(i * 1.3 + redraw * 1.3)) * 1.6 * (1.0 - art)
		points[i] = pair[0][i].lerp(pair[1][i], art) + shake
		top = minf(top, points[i].y)
		bottom = maxf(bottom, points[i].y)
	var triangles := Geometry2D.triangulate_polygon(points)
	if triangles.is_empty(): # Half way, a shape can cross itself for a moment.
		points = Geometry2D.convex_hull(points)
		points.remove_at(points.size() - 1)
		triangles = Geometry2D.triangulate_polygon(points)
	var colors := PackedColorArray()
	for point in points:
		var low := (point.y - top) / maxf(bottom - top, 1.0)
		colors.append(PAPER.lerp(color.lightened(0.1 * (1.0 - low)).darkened(tone * low), art))
	points = pose * points
	if not triangles.is_empty():
		RenderingServer.canvas_item_add_triangle_array(on.get_canvas_item(), triangles, points, colors)
	points.append(points[0])
	if line > 0.0:
		var ink := PENCIL.lerp(color.darkened(0.78), art)
		on.draw_polyline(points, Color(ink, lerpf(0.85, 1.0, art)), lerpf(2.6, line, art) * pose.get_scale().x, true)


# Gives both shapes the same number of points, and starts them at the same side.
static func _pair(finished: PackedVector2Array, first: Rect2, as_box: bool) -> Array:
	var to := _spread(finished)
	var simple := PackedVector2Array()
	for i in 48:
		var way := Vector2.from_angle(i * TAU / 48.0)
		if as_box:
			way /= maxf(absf(way.x), absf(way.y))
		simple.append(first.position + way * first.size)
	if Geometry2D.is_polygon_clockwise(simple) != Geometry2D.is_polygon_clockwise(finished):
		simple.reverse()
	var from := _spread(simple)
	var middle := Vector2.ZERO
	for point in to:
		middle += point / POINTS
	var best := 0
	var least := INF
	for turn in POINTS:
		var far := 0.0
		for i in range(0, POINTS, 4):
			far += (from[(i + turn) % POINTS] - first.position).distance_squared_to(to[i] - middle)
		if far < least:
			least = far
			best = turn
	var turned := PackedVector2Array()
	for i in POINTS:
		turned.append(from[(i + best) % POINTS])
	return [turned, to]


static func _spread(points: PackedVector2Array) -> PackedVector2Array:
	var total := 0.0
	for i in points.size():
		total += points[i].distance_to(points[(i + 1) % points.size()])
	var even := PackedVector2Array()
	var side := 0
	var passed := 0.0
	for i in POINTS:
		var want := total * i / POINTS
		while passed + points[side].distance_to(points[(side + 1) % points.size()]) < want and side < points.size() - 1:
			passed += points[side].distance_to(points[(side + 1) % points.size()])
			side += 1
		var next := points[(side + 1) % points.size()]
		even.append(points[side].lerp(next, (want - passed) / maxf(points[side].distance_to(next), 0.001)))
	return even


# A smooth closed line through some points.
static func curve(points: Array) -> PackedVector2Array:
	var smooth := PackedVector2Array()
	var count := points.size()
	for i in count:
		for j in 6:
			smooth.append(points[i].cubic_interpolate(points[(i + 1) % count], points[(i - 1 + count) % count], points[(i + 2) % count], j / 6.0))
	return smooth


static func oval(middle: Vector2, half: Vector2) -> PackedVector2Array:
	var points := PackedVector2Array()
	for i in 40:
		points.append(middle + Vector2.from_angle(i * TAU / 40.0) * half)
	return points


static func mirror(points: PackedVector2Array) -> PackedVector2Array:
	var other := PackedVector2Array()
	for point in points:
		other.append(Vector2(-point.x, point.y))
	return other


# Words by hand turn into printed words.
static func words(on: CanvasItem, text: String, middle: Vector2, size: float, color: Color, art: float, hand: Font, print_font: Font,
		edge := 0.0) -> void:
	for step in 2:
		var font := hand if step == 0 else print_font
		var seen := clampf(1.0 - art * 2.0, 0.0, 1.0) if step == 0 else clampf(art * 2.0 - 1.0, 0.0, 1.0)
		if seen <= 0.0 or size < 3.0:
			continue
		var big := int(size * (1.25 if step == 0 else 1.0))
		var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, big).x
		var at := middle + Vector2(-wide / 2.0, big * 0.34)
		if step == 1 and edge > 0.0:
			on.draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, big, int(edge), Color(0.08, 0.03, 0.05, seen))
		on.draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, big, Color(PENCIL if step == 0 else color, seen))

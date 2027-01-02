class_name Shapes
# Makes meshes that hold two shapes at once: the final one, and the piece of a grey box that it
# grows out of. All of them come from the same grid on a cube, so each point has a place in both.

enum { BALL, PILL, CONE, BLOCK, ROOF }

static var made := {}


# `size` is the final width, height and depth. `taper` is how wide the top of a CONE is (0 to 1).
# The grey box piece has its middle at `box_at`, seen from the final middle, and is `box_size` big.
static func build(kind: int, size: Vector3, taper: float, box_at: Vector3, box_size: Vector3) -> ArrayMesh:
	var key := [kind, size, taper, box_at, box_size]
	if made.has(key):
		return made[key]
	var steps := 2 if kind >= BLOCK or size.x < 0.08 else (4 if size.x < 0.25 else 8)
	var points := PackedVector3Array()
	var normals := PackedVector3Array()
	var box_points := PackedFloat32Array()
	var box_normals := PackedFloat32Array()
	var order := PackedInt32Array()
	for side in [Vector3.RIGHT, Vector3.LEFT, Vector3.UP, Vector3.DOWN, Vector3.BACK, Vector3.FORWARD]:
		var across := Vector3(side.y, side.z, side.x)
		var along: Vector3 = side.cross(across)
		var first := points.size()
		for i in steps + 1:
			for j in steps + 1:
				var cube: Vector3 = side + across * (i * 2.0 / steps - 1.0) + along * (j * 2.0 / steps - 1.0)
				var shaped := _shape(kind, cube, side, size, taper)
				points.append(shaped[0])
				normals.append(shaped[1])
				var boxed := box_at + cube * box_size * 0.5
				box_points.append_array([boxed.x, boxed.y, boxed.z])
				box_normals.append_array([side.x, side.y, side.z])
		for i in steps:
			for j in steps:
				var a := first + i * (steps + 1) + j
				var b := a + steps + 1
				order.append_array([a, a + 1, b, b, a + 1, b + 1])
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = points
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_CUSTOM0] = box_points
	arrays[Mesh.ARRAY_CUSTOM1] = box_normals
	arrays[Mesh.ARRAY_INDEX] = order
	var format := (Mesh.ARRAY_CUSTOM_RGB_FLOAT << Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT) \
			| (Mesh.ARRAY_CUSTOM_RGB_FLOAT << Mesh.ARRAY_FORMAT_CUSTOM1_SHIFT)
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], {}, format)
	mesh.custom_aabb = AABB(-size * 0.5, size).merge(AABB(box_at - box_size * 0.5, box_size)).grow(0.05)
	made[key] = mesh
	return mesh


# Returns the final place and the final normal of one point of the cube.
static func _shape(kind: int, cube: Vector3, side: Vector3, size: Vector3, taper: float) -> Array:
	var half := size * 0.5
	match kind:
		BALL:
			var way := cube.normalized()
			return [way * half, (way / half).normalized()]
		PILL:
			var way := cube.normalized()
			var middle := maxf(half.y - half.x, 0.0) * signf(roundf(cube.y * 100.0))
			return [way * Vector3(half.x, half.x, half.z) + Vector3(0, middle, 0), way]
		CONE:
			var flat := Vector2(cube.x, cube.z)
			var ring := flat.normalized() * maxf(absf(flat.x), absf(flat.y))
			var wide := lerpf(1.0, taper, cube.y * 0.5 + 0.5)
			var at := Vector3(ring.x * wide, cube.y, ring.y * wide) * half
			if side.y != 0.0:
				return [at, side]
			var slope := half.x * (1.0 - taper) / size.y
			return [at, Vector3(ring.x, slope, ring.y).normalized()]
		ROOF:
			var wide := (1.0 - cube.y) * 0.5
			var slope := Vector3(side.x * size.y, absf(side.x) * half.x, side.z).normalized()
			return [Vector3(cube.x * wide, cube.y, cube.z) * half, side if side.x == 0.0 else slope]
	return [cube * half, side]

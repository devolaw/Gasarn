class_name Looks
extends RefCounted
# Loads a model that the sculpt program made, and gives each part its material.

# These are drawn: flat steps of light with ink lines around them.
const DRAWN := ["toon", "hair", "skin", "eye", "plain"]

const THINGS := {
	"coat": {"rough": 0.86, "weave": 2300.0, "grain": 0.20, "wet": 0.05, "soft": 0.19},
	"lining": {"rough": 0.85, "weave": 2600.0, "soft": 0.22},
	"knit": {"rough": 0.95, "weave": 1500.0, "grain": 0.1, "soft": 0.24},
	"cloth": {"rough": 0.9, "weave": 3200.0, "grain": 0.06, "soft": 0.22},
	"leather": {"rough": 0.5, "grain": 0.24, "soft": 0.14},
	"lash": {"rough": 0.8},
	"brass": {"rough": 0.3, "metal": 1.0, "grain": 0.07},
	"steel": {"rough": 0.36, "metal": 1.0, "grain": 0.10},
	"wood": {"rough": 0.45, "grain": 0.16},
	"rust": {"rough": 0.72, "metal": 0.35, "grain": 0.34},
	"stone": {"rough": 0.8, "grain": 0.35, "wet": 0.35},
	"weed": {"rough": 0.35, "grain": 0.2, "wet": 0.6, "soft": 0.3},
	"glow": {"rough": 0.3, "glow": 6.0},
}

static var made := {}


# How much light the drawn things get from the air around them, and how bright their own colours are.
static func set_air(color: Color, bright: float) -> void:
	for key: String in made:
		var one: ShaderMaterial = made[key]
		one.set_shader_parameter("air", color)
		one.set_shader_parameter("most", bright * (1.14 if one.shader.resource_path.ends_with("skin.gdshader") else 1.0))
		if one.shader.resource_path.ends_with("eye.gdshader"):
			one.set_shader_parameter("bright", bright * 1.25)
		if one.next_pass:
			one.next_pass.set_shader_parameter("bright", bright)


static func material(name: String) -> ShaderMaterial:
	if not made.has(name):
		var new := ShaderMaterial.new()
		var own := "res://look/%s.gdshader" % name
		new.shader = load(own if ResourceLoader.exists(own) else "res://look/thing.gdshader")
		if THINGS.has(name):
			for key: String in THINGS[name]:
				new.set_shader_parameter(key, THINGS[name][key])
		made[name] = new
	return made[name]


static func drawn(name: String, picture: Texture2D) -> ShaderMaterial:
	var key := name + str(picture.get_instance_id() if picture else 0)
	if not made.has(key):
		var new := ShaderMaterial.new()
		new.shader = load("res://look/%s.gdshader" % ("toon" if name == "hair" else name))
		new.set_shader_parameter("paint", picture)
		if name == "hair":
			new.set_shader_parameter("receive", 0.0) # Thin locks would only get noise from each other.
		if name in ["toon", "hair", "skin"]:
			var ink := ShaderMaterial.new()
			ink.shader = load("res://look/ink.gdshader")
			ink.set_shader_parameter("paint", picture)
			new.next_pass = ink
		made[key] = new
	return made[key]


static func model(path: String) -> Node3D:
	var file := GLTFDocument.new()
	var state := GLTFState.new()
	const EXACT := 64 # No packing of normals: ink lines need the exact numbers.
	var error := file.append_from_file(path, state, EXACT)
	assert(error == OK, "can't read " + path)
	var root: Node3D = file.generate_scene(state)
	var picture: Texture2D = state.images[0] if state.images.size() > 0 else null
	if picture and not picture.get_image().has_mipmaps():
		var image := picture.get_image()
		image.generate_mipmaps()
		picture = ImageTexture.create_from_image(image)
	for node: Node in root.find_children("*", "MeshInstance3D", true, false):
		var mesh: Mesh = node.mesh
		for i in mesh.get_surface_count():
			var name := mesh.surface_get_material(i).resource_name
			mesh.surface_set_material(i, drawn(name, picture) if name in DRAWN else material(name))
	return root

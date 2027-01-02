class_name Looks
extends RefCounted
# Loads a model that the sculpt program made, and gives each part its material.

# These are drawn: flat steps of light with ink lines around them.
const DRAWN := ["toon", "hair", "skin", "eye", "lash", "plain"]

# All other things share one drawn material. The numbers say what is special about them.
const THINGS := {
	"brass": {"metal": 1.0},
	"steel": {"metal": 1.0},
	"glow": {"glow": 2.6},
	"stone": {"worn": 1.0},
}

static var made := {}


# How much light the drawn things get from the air around them, and how bright their own colours are.
static func set_air(color: Color, bright: float) -> void:
	for key: String in made:
		var one: ShaderMaterial = made[key]
		one.set_shader_parameter("air", color)
		one.set_shader_parameter("most", bright * (1.04 if one.shader.resource_path.ends_with("skin.gdshader") else 1.0))
		if one.shader.resource_path.ends_with("eye.gdshader"):
			one.set_shader_parameter("bright", bright * 1.25)
		if one.next_pass:
			one.next_pass.set_shader_parameter("bright", bright)


# Changes one number of a drawn material, such as how far the eyes are shut.
static func tell(name: String, key: String, value: Variant) -> void:
	for one: String in made:
		if one.begins_with(name):
			made[one].set_shader_parameter(key, value)


static func material(name: String) -> ShaderMaterial:
	if not made.has(name):
		var new := ShaderMaterial.new()
		var own := "res://look/%s.gdshader" % name
		new.shader = load(own if ResourceLoader.exists(own) else "res://look/thing.gdshader")
		if THINGS.has(name):
			for key: String in THINGS[name]:
				new.set_shader_parameter(key, THINGS[name][key])
		if name not in ["glow", "furnace", "wall"]: # Houses are too far away for ink lines.
			var ink := ShaderMaterial.new()
			ink.shader = load("res://look/ink.gdshader")
			new.next_pass = ink
		made[name] = new
	return made[name]


static func drawn(name: String, picture: Texture2D) -> ShaderMaterial:
	var key := name + str(picture.get_instance_id() if picture else 0)
	if not made.has(key):
		var new := ShaderMaterial.new()
		new.shader = load("res://look/%s.gdshader" % name)
		new.set_shader_parameter("paint", picture)
		if name in ["hair", "toon"]:
			new.set_shader_parameter("receive", 0.0) # Shadows on her are baked or painted. Live ones have rough edges.
		if name in ["toon", "hair", "skin"]:
			var ink := ShaderMaterial.new()
			ink.shader = load("res://look/ink.gdshader")
			ink.set_shader_parameter("paint", picture)
			ink.set_shader_parameter("plain", name == "skin")
			ink.set_shader_parameter("back", 0.022 if name == "hair" else 0.003)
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
	var pictures: Array[Texture2D] = []
	for picture: Texture2D in state.images:
		var image := picture.get_image()
		if not image.has_mipmaps():
			image.generate_mipmaps()
			picture = ImageTexture.create_from_image(image)
		pictures.append(picture)
	for node: Node in root.find_children("*", "MeshInstance3D", true, false):
		var mesh: Mesh = node.mesh
		for i in mesh.get_surface_count():
			var name := mesh.surface_get_material(i).resource_name
			var picture: Texture2D = null
			if pictures:
				picture = pictures[-1] if name == "hair" else pictures[0]
			mesh.surface_set_material(i, drawn(name, picture) if name in DRAWN else material(name))
	return root

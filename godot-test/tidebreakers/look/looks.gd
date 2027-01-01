class_name Looks
extends RefCounted
# Loads a model that the sculpt program made, and gives each part its material.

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


static func model(path: String) -> Node3D:
	var file := GLTFDocument.new()
	var state := GLTFState.new()
	var error := file.append_from_file(path, state)
	assert(error == OK, "can't read " + path)
	var root: Node3D = file.generate_scene(state)
	for node: Node in root.find_children("*", "MeshInstance3D", true, false):
		var mesh: Mesh = node.mesh
		for i in mesh.get_surface_count():
			mesh.surface_set_material(i, material(mesh.surface_get_material(i).resource_name))
	return root

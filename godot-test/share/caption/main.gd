extends Control
# Draws one caption on a clear background: godot --path caption -- <text> <picture.png>
# Godot draws the text because many ffmpeg builds can't.


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var label := Label.new()
	label.text = args[0]
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	label.size = Vector2(1040, 200)
	label.position = Vector2(20, 0)
	label.add_theme_font_size_override("font_size", 76)
	label.add_theme_color_override("font_outline_color", Color.BLACK)
	label.add_theme_constant_override("outline_size", 24)
	add_child(label)
	for i in 3:
		await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(args[1])
	get_tree().quit()

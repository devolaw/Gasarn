shader_type spatial;
render_mode unshaded, cull_disabled;
// Ink itself: lashes and drawn marks.
uniform float bright = 1.0;

void fragment() {
	ALBEDO = COLOR.rgb * bright;
}

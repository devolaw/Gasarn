shader_type spatial;
render_mode unshaded, cull_disabled;
// Lashes. UV.x is how far a place goes down when she blinks, and NORMAL is her up.
uniform float bright = 1.0;
uniform float shut = 0.0;

void vertex() {
	VERTEX -= NORMAL * UV.x * shut;
}

void fragment() {
	ALBEDO = COLOR.rgb * bright;
}

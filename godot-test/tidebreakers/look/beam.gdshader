shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
// Light that hangs in the wet air. UV.y runs along the beam.
uniform vec3 tint : source_color = vec3(1.0, 0.86, 0.62);
uniform float power = 0.35;

void fragment() {
	float edge = pow(abs(dot(NORMAL, VIEW)), 2.2);
	ALBEDO = tint * power * edge * pow(1.0 - UV.y, 1.6);
}

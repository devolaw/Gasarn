shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;
// The ring of a blast. It starts thick and gets thin while it grows.

void fragment() {
	float r = length(UV * 2.0 - 1.0);
	float thick = 0.05 + 0.30 * COLOR.a;
	float edge = smoothstep(1.0, 0.97, r) * smoothstep(1.0 - thick, 1.0 - thick * 0.25, r);
	ALBEDO = COLOR.rgb * edge * COLOR.a * 1.6;
}

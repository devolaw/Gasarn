shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;
// Every short light: sparks, the flash of a shot, and its bright path. INSTANCE_CUSTOM isn't needed.

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float near = max(1.0 - length(p), 0.0);
	ALBEDO = COLOR.rgb * (pow(near, 2.0) * 2.0 + pow(near, 9.0) * 8.0) * COLOR.a;
}

shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;

void fragment() {
	ALBEDO = vec3(0.50, 0.62, 0.72) * 0.16 * smoothstep(0.5, 0.0, abs(UV.x - 0.5)) * sin(UV.y * PI) * smoothstep(0.9, 3.0, length(VERTEX));
}

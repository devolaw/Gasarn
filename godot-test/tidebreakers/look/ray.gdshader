shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;
// A thick ray of light. Unlike a spark it is as bright at its ends as in its middle.

void fragment() {
	float x = abs(UV.x * 2.0 - 1.0);
	float run = 0.85 + 0.15 * sin(UV.y * 70.0 + TIME * 60.0);
	float core = smoothstep(0.42, 0.34, x);
	float glow = pow(max(1.0 - x, 0.0), 1.6) * 0.55;
	ALBEDO = (COLOR.rgb * glow + vec3(1.9, 1.7, 1.35) * core) * run;
}

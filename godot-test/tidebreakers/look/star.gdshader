shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;
// The hard flash of a good hit: a star with long points, as it is drawn in a comic.
varying float seed;

void vertex() {
	seed = float(INSTANCE_ID) * 2.4;
}

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float a = atan(p.y, p.x) + seed;
	float point = pow(abs(cos(a * 2.0)), 9.0) * 0.72 + pow(abs(cos(a * 3.5 + 1.0)), 5.0) * 0.34 + 0.15;
	float in_star = smoothstep(0.0, 0.05, point * (0.35 + 0.65 * COLOR.a) - length(p));
	ALBEDO = mix(COLOR.rgb, vec3(3.0), smoothstep(0.10, 0.22, point * COLOR.a - length(p))) * in_star;
}

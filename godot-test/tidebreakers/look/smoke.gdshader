shader_type spatial;
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, shadows_disabled;
#include "light.gdshaderinc"
varying float seed;

void vertex() {
	seed = float(INSTANCE_ID) * 3.7;
}

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float n = noise3(vec3(p * 2.2, seed + TIME * 0.4)) * 0.6 + noise3(vec3(p * 5.0, seed - TIME * 0.5)) * 0.4;
	// The sky lights each cloud from above, and its lower side stays dark.
	float top = clamp(0.5 - p.y * 0.55 + (n - 0.5) * 1.3, 0.0, 1.0);
	ALBEDO = COLOR.rgb * mix(vec3(0.45), vec3(1.55, 1.75, 1.95), top);
	ALPHA = COLOR.a * smoothstep(0.0, 0.55, (1.0 - length(p)) * (0.35 + 1.1 * n));
}

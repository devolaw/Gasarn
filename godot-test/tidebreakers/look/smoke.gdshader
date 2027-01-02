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
	// Two tones with a clean edge, like a painted cloud.
	float top = clamp(0.5 - p.y * 0.55 + (n - 0.5) * 1.3, 0.0, 1.0);
	ALBEDO = COLOR.rgb * mix(vec3(0.60, 0.58, 0.72), vec3(1.55, 1.65, 1.80), smoothstep(0.50, 0.55, top));
	// A puff is solid. When it gets old it does not get thin like glass, it breaks up and shrinks.
	float left = mix(0.62, 0.16, clamp(COLOR.a * 1.6, 0.0, 1.0));
	ALPHA = 0.97 * smoothstep(0.0, 0.30, COLOR.a) * smoothstep(left, left + 0.03, (1.0 - length(p)) * (0.35 + 1.1 * n));
}

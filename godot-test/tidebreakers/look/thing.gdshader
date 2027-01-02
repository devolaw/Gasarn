shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "toon.gdshaderinc"
#include "light.gdshaderinc"
// Stone, wood, metal and walls, drawn like the people who stand between them.
uniform float metal = 0.0;
uniform float glow = 0.0;
uniform float worn = 0.0; // Patches and moss, as a painter puts them on old stone.
varying vec3 place;
varying vec3 up;

float clouds(vec3 p) {
	return noise3(p) * 0.6 + noise3(p * 2.3 + 5.0) * 0.28 + noise3(p * 5.1) * 0.12;
}

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	up = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
}

void fragment() {
	base = max(COLOR.rgb, vec3(0.0));
	if (metal > 0.5) { // Metal is drawn as bands: a dark one, its colour, and a hard light.
		float m = NORMAL.y * 0.85 - NORMAL.x * 0.35;
		base = mix(base * vec3(0.50, 0.42, 0.52), base, smoothstep(-0.34, -0.28, m));
		base = mix(base, min(base * 1.5 + 0.10, vec3(1.0)), smoothstep(0.66, 0.70, m));
	}
	if (worn > 0.5) {
		float n = clouds(place * 2.3);
		float w = max(fwidth(n), 0.004);
		base *= mix(0.80, 1.0, smoothstep(0.40 - w, 0.40 + w, n));
		base *= mix(1.0, 1.28, smoothstep(0.60 - w, 0.60 + w, n));
		float moss = clouds(place * 1.9 + 8.0) + 0.17 * smoothstep(0.3, 0.9, up.y) + 0.05 * (noise3(place * 22.0) - 0.5);
		base = mix(base, vec3(0.085, 0.170, 0.080), smoothstep(0.635 - w, 0.635 + w, moss));
		base = mix(base, vec3(0.200, 0.330, 0.105), smoothstep(0.665 - w, 0.665 + w, moss));
	}
	dark = shaded(base);
	ease = -(1.0 - COLOR.a) * 0.40;
	float deep = smoothstep(0.62, 0.52, COLOR.a);
	ALBEDO = vec3(1.0);
	EMISSION = dark * air * dim * mix(1.0, 0.70, deep) + base * glow;
}

void light() {
	DIFFUSE_LIGHT = drawn(NORMAL, LIGHT, ATTENUATION, LIGHT_COLOR, DIFFUSE_LIGHT);
}

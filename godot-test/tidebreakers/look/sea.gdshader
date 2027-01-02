shader_type spatial;
render_mode specular_disabled; // A low sun would pour a glaring river of light over flat colours.
#include "light.gdshaderinc"
varying vec3 world;

float wave(vec2 p, float t) {
	float h = 0.0;
	float size = 0.42;
	vec2 q = p * 0.16;
	for (int i = 0; i < 5; i++) {
		vec2 way = vec2(cos(float(i) * 1.9 + 0.7), sin(float(i) * 1.9 + 0.7));
		float s = sin(dot(q, way) * 2.2 + t * (1.0 + 0.25 * float(i)) + noise3(vec3(q * 0.9, 1.0)) * 4.0);
		h += (1.0 - abs(s)) * size;
		size *= 0.5;
		q *= 1.9;
	}
	return h;
}

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	VERTEX.y += wave(world.xz, TIME) * 0.8 - 0.4;
}

void fragment() {
	vec2 p = world.xz;
	float e = 0.35;
	float h = wave(p, TIME);
	vec3 n = normalize(vec3(h - wave(p + vec2(e, 0.0), TIME), e / 0.5, h - wave(p + vec2(0.0, e), TIME)));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	// Water in flat colours: deep, middle, the thin green top of a wave, and foam as white strokes.
	float w = clamp(fwidth(h), 0.004, 0.2);
	vec3 color = mix(vec3(0.010, 0.060, 0.095), vec3(0.018, 0.105, 0.140), smoothstep(0.38 - w, 0.38 + w, h));
	color = mix(color, vec3(0.050, 0.210, 0.225), smoothstep(0.58 - w, 0.58 + w, h));
	float line = h + 0.10 * (noise3(vec3(p * 2.2, TIME * 0.4)) - 0.5);
	float foam = smoothstep(0.735 - w, 0.735 + w, line);
	ALBEDO = mix(color, vec3(0.62, 0.72, 0.74), foam);
	ROUGHNESS = mix(0.22, 0.95, foam);
	SPECULAR = 0.35;
}

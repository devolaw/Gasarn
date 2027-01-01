shader_type spatial;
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
	float e = 0.10;
	float h = wave(p, TIME);
	vec3 n = normalize(vec3(h - wave(p + vec2(e, 0.0), TIME), e / 0.8, h - wave(p + vec2(0.0, e), TIME)));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	float foam = smoothstep(0.62, 0.86, h + 0.25 * (noise3(vec3(p * 3.0, TIME * 0.5)) - 0.5));
	ALBEDO = mix(vec3(0.008, 0.030, 0.036), vec3(0.42, 0.50, 0.52), foam * 0.55);
	ROUGHNESS = mix(0.10, 0.8, foam);
	SPECULAR = 0.6;
}

shader_type spatial;
#include "light.gdshaderinc"
// Old wet paving with pools of rain.
uniform vec4 feet[6]; // Where feet press on the stone, with their width.
varying vec3 world;

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

float clouds(vec2 p) {
	return noise3(vec3(p, 0.0)) * 0.55 + noise3(vec3(p * 2.1, 3.0)) * 0.3 + noise3(vec3(p * 4.3, 7.0)) * 0.15;
}

float height(vec2 p) {
	vec2 size = vec2(1.15, 0.72);
	float row = floor(p.y / size.y);
	vec2 q = vec2(p.x / size.x + 0.5 * mod(row, 2.0) + 0.2 * sin(row * 4.1), p.y / size.y);
	vec2 f = abs(fract(q) - 0.5) * size;
	float gap = min(size.x * 0.5 - f.x, size.y * 0.5 - f.y) + (clouds(p * 7.0) - 0.5) * 0.045;
	float tilt = hash(vec3(floor(q), 1.0)) * 0.014;
	return smoothstep(0.0, 0.035, gap) * 0.028 + tilt + clouds(p * 5.0) * 0.012 + clouds(p * 26.0) * 0.003;
}

void fragment() {
	vec2 p = world.xz;
	float h = height(p);
	float e = 0.006;
	vec3 stone = normalize(vec3(h - height(p + vec2(e, 0.0)), e, h - height(p + vec2(0.0, e))));
	float pool = smoothstep(0.47, 0.60, clouds(p * 0.55 + 4.0) + (0.030 - h) * 4.0);
	vec3 drops = vec3(0.0);
	for (int i = 0; i < 2; i++) { // Rings where rain falls into the water.
		vec2 cell = floor(p * 3.2 + float(i) * 0.5);
		float start = hash(vec3(cell, float(i) + 2.0));
		float age = fract(TIME * 1.1 + start);
		vec2 middle = (cell + 0.3 + 0.4 * vec2(hash(vec3(cell, 5.0)), hash(vec3(cell, 8.0))) - float(i) * 0.5) / 3.2;
		vec2 away = p - middle;
		float r = length(away);
		float ring = sin((r - age * 0.16) * 260.0) * smoothstep(0.02, 0.0, abs(r - age * 0.16)) * (1.0 - age);
		drops.xz += away / max(r, 0.001) * ring * 0.16;
	}
	vec3 normal = normalize(mix(stone, normalize(vec3(0.0, 1.0, 0.0) + drops), pool * 0.96));
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	vec3 color = mix(vec3(0.105, 0.115, 0.125), vec3(0.045, 0.052, 0.060), clouds(p * 2.0));
	color = mix(color, vec3(0.035, 0.055, 0.025), 0.7 * smoothstep(0.55, 0.7, clouds(p * 1.3 + 9.0)) * smoothstep(0.03, 0.008, h));
	color *= mix(0.45, 1.0, smoothstep(0.004, 0.030, h));
	ALBEDO = mix(color, vec3(0.012, 0.018, 0.022), pool * 0.85);
	ROUGHNESS = mix(0.36 + 0.25 * clouds(p * 9.0), 0.045, pool);
	SPECULAR = mix(0.5, 0.65, pool);
	float free = 1.0;
	for (int i = 0; i < 6; i++) {
		float far = length(p - feet[i].xz) / max(feet[i].w, 0.01);
		free *= 1.0 - 0.85 * exp(-far * far * 3.0) * smoothstep(0.35, 0.0, feet[i].y);
	}
	ALBEDO *= free;
	AO = free;
	AO_LIGHT_AFFECT = 0.8;
	SPECULAR *= free;
}

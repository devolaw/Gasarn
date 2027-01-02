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

// How far a place is from the gap between the stones, and which stone it is.
vec3 slab(vec2 p) {
	vec2 size = vec2(1.15, 0.72);
	float row = floor(p.y / size.y);
	vec2 q = vec2(p.x / size.x + 0.5 * mod(row, 2.0) + 0.2 * sin(row * 4.1), p.y / size.y);
	vec2 f = abs(fract(q) - 0.5) * size;
	float gap = min(size.x * 0.5 - f.x, size.y * 0.5 - f.y) + (clouds(p * 5.0) - 0.5) * 0.030;
	return vec3(gap, floor(q));
}

void fragment() {
	vec2 p = world.xz;
	vec3 one = slab(p);
	float soft = max(fwidth(one.x), 0.002);
	float deep = clouds(p * 0.55 + 4.0) + 0.03 * smoothstep(0.03, 0.0, one.x);
	float pool = smoothstep(0.545, 0.550, deep);
	float shore = smoothstep(0.530, 0.535, deep) - pool; // A light edge around the water.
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
	NORMAL = normalize((VIEW_MATRIX * vec4(normalize(vec3(0.0, 1.0, 0.0) + drops * pool * 0.5), 0.0)).xyz);
	// Each stone has its own flat colour, with a few worn patches.
	float own = hash(vec3(one.yz, 1.0));
	vec3 color = mix(vec3(0.150, 0.165, 0.215), vec3(0.235, 0.240, 0.285), floor(own * 4.0) / 3.0);
	color *= mix(1.0, 1.18, step(0.58, clouds(p * 3.0 + own * 9.0)));
	color = mix(color, vec3(0.120, 0.185, 0.085), step(0.64, clouds(p * 1.3 + 9.0) + 0.10 * smoothstep(0.05, 0.0, one.x)));
	color *= mix(1.25, 1.0, smoothstep(0.030 - soft, 0.030 + soft, one.x)); // The worn edge is lighter.
	color = mix(vec3(0.030, 0.030, 0.050), color, smoothstep(0.012 - soft, 0.012 + soft, one.x));
	color = mix(color, vec3(0.40, 0.46, 0.54), shore * 0.6);
	ALBEDO = mix(color, vec3(0.020, 0.040, 0.060), pool);
	ROUGHNESS = mix(0.95, 0.03, pool);
	SPECULAR = mix(0.1, 0.9, pool);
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

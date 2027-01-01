shader_type sky;
#include "light.gdshaderinc"
uniform float bolt = 0.0;

float clouds(vec3 p) {
	return noise3(p) * 0.5 + noise3(p * 2.1 + 3.0) * 0.28 + noise3(p * 4.4 + 9.0) * 0.15 + noise3(p * 9.1) * 0.07;
}

void sky() {
	vec3 d = normalize(EYEDIR);
	float up = max(d.y, 0.0);
	vec2 p = d.xz / (up + 0.16);
	float a = clouds(vec3(p * 1.3 + vec2(TIME * 0.02, 0.0), TIME * 0.01));
	float b = clouds(vec3(p * 1.3 + vec2(TIME * 0.02, 0.0) + vec2(0.12, 0.10), TIME * 0.01));
	float thick = smoothstep(0.34, 0.68, a);
	vec3 gap = mix(vec3(0.16, 0.27, 0.33), vec3(0.055, 0.10, 0.16), smoothstep(0.0, 0.5, up));
	vec3 dark = mix(vec3(0.060, 0.082, 0.105), vec3(0.020, 0.029, 0.042), thick);
	vec3 color = mix(gap, dark, thick) + vec3(0.11, 0.16, 0.19) * clamp((a - b) * 2.2, 0.0, 1.0);
	// A last strip of evening behind the city.
	color += vec3(0.95, 0.40, 0.13) * 0.55 * exp(-pow((d.y - 0.05) * 9.0, 2.0)) * smoothstep(0.35, 1.0, dot(normalize(d.xz), normalize(vec2(-0.25, 1.0)))) * (1.0 - 0.6 * thick);
	color += vec3(0.55, 0.68, 0.9) * bolt * (0.3 + 1.2 * smoothstep(0.3, 0.7, a)) * smoothstep(0.1, 0.9, dot(d, normalize(vec3(0.5, 0.35, 1.0))));
	color = mix(vec3(0.13, 0.19, 0.225), color, smoothstep(-0.01, 0.14, d.y));
	COLOR = color;
}

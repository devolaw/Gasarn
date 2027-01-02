shader_type sky;
#include "light.gdshaderinc"
uniform float bolt = 0.0;

float clouds(vec3 p) {
	return noise3(p) * 0.5 + noise3(p * 2.1 + 3.0) * 0.28 + noise3(p * 4.4 + 9.0) * 0.15 + noise3(p * 9.1) * 0.07;
}

// An evening sky in flat colours: clouds have clean edges, a lit rim and a dark belly.
void sky() {
	vec3 d = normalize(EYEDIR);
	float up = max(d.y, 0.0);
	vec2 p = d.xz / (up + 0.22);
	vec3 at = vec3(p * 1.05 + vec2(TIME * 0.015, 0.0), TIME * 0.008);
	float a = clouds(at);
	float b = clouds(at + vec3(-0.05, -0.16, 0.0)); // The same clouds a step toward the evening light.
	float evening = smoothstep(-0.2, 1.0, dot(normalize(d.xz + vec2(0.0001)), normalize(vec2(-0.25, 1.0))));
	vec3 high = vec3(0.040, 0.115, 0.215);
	vec3 low = mix(vec3(0.130, 0.300, 0.390), vec3(0.95, 0.47, 0.25), evening * 0.85);
	vec3 color = mix(low, mix(vec3(0.15, 0.27, 0.36), high, smoothstep(0.15, 0.6, up)), smoothstep(0.02, 0.26, up));
	float e = 0.012;
	float cloud = smoothstep(0.50 - e, 0.50 + e, a);
	vec3 belly = mix(vec3(0.060, 0.105, 0.165), vec3(0.155, 0.120, 0.185), evening * smoothstep(0.5, 0.05, up));
	vec3 middle = mix(vec3(0.105, 0.180, 0.255), vec3(0.34, 0.21, 0.24), evening * smoothstep(0.5, 0.05, up));
	vec3 rim = mix(vec3(0.33, 0.47, 0.56), vec3(1.0, 0.66, 0.42), evening * smoothstep(0.6, 0.05, up));
	vec3 body = mix(middle, belly, smoothstep(0.56 - e, 0.56 + e, a));
	body = mix(body, rim, smoothstep(0.045, 0.060, a - b) * smoothstep(0.62, 0.56, a));
	color = mix(color, body, cloud * smoothstep(0.015, 0.08, up));
	color += vec3(0.45, 0.58, 0.8) * bolt * (0.25 + 0.9 * cloud) * smoothstep(0.1, 0.9, dot(d, normalize(vec3(0.5, 0.35, 1.0))));
	color = mix(mix(vec3(0.11, 0.24, 0.31), vec3(0.62, 0.38, 0.28), evening * 0.8), color, smoothstep(-0.01, 0.05, d.y));
	COLOR = color;
}

shader_type spatial;
#include "light.gdshaderinc"

varying float open;
// Cloth, leather, metal and glass. The numbers say which one it is.
uniform float rough = 0.7;
uniform float metal = 0.0;
uniform float weave = 0.0; // Threads per metre.
uniform float grain = 0.0;
uniform float wet = 0.0;
uniform float glow = 0.0;
uniform float soft = 0.16;

varying vec3 place;

void vertex() {
	place = VERTEX;
}

void fragment() {
	vec3 normal = NORMAL;
	float fine = noise3(place * 95.0) * 0.6 + noise3(place * 310.0) * 0.4;
	if (weave > 0.0) {
		float near = smoothstep(2.4, 0.5, -VERTEX.z);
		vec2 thread = vec2(sin((place.x + place.z) * weave), sin(place.y * weave));
		normal = normalize(normal + (TANGENT * thread.x + BINORMAL * thread.y) * 0.10 * near);
	}
	normal = normalize(normal + (TANGENT * (fine - 0.5) + BINORMAL * (noise3(place * 120.0 + 9.0) - 0.5)) * grain);
	NORMAL = normal;
	ALBEDO = COLOR.rgb * mix(1.0, mix(0.82, 1.12, fine), clamp(grain * 3.0, 0.0, 1.0));
	open = mix(0.18, 1.0, COLOR.a);
	AO = mix(0.18, 1.0, COLOR.a);
	AO_LIGHT_AFFECT = 0.5;
	ROUGHNESS = clamp(mix(rough, 0.16, wet) + (fine - 0.5) * 0.25, 0.06, 1.0);
	METALLIC = metal;
	SPECULAR = mix(0.5, 0.2, smoothstep(0.6, 0.85, rough));
	EMISSION = COLOR.rgb * glow;
}

void light() {
	float facing = max(dot(NORMAL, LIGHT), 0.0);
	vec3 lit = stepped(NORMAL, LIGHT, open, vec3(0.05, 0.03, 0.02), soft);
	DIFFUSE_LIGHT += lit * (1.0 - METALLIC) * ATTENUATION * LIGHT_COLOR / PI;
	vec3 tint = mix(vec3(0.04 + 0.05 * wet), ALBEDO, METALLIC);
	SPECULAR_LIGHT += shine(NORMAL, LIGHT, VIEW, ROUGHNESS) * tint * 3.0 * facing * open * ATTENUATION * LIGHT_COLOR;
}

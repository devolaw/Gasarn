shader_type spatial;
#include "light.gdshaderinc"

varying float open;

void fragment() {
	ALBEDO = COLOR.rgb;
	open = mix(0.35, 1.0, COLOR.a);
	AO = mix(0.35, 1.0, COLOR.a);
	AO_LIGHT_AFFECT = 0.25;
	ROUGHNESS = 0.62;
	SPECULAR = 0.28;
	float edge = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.5);
	EMISSION = ALBEDO * vec3(1.0, 0.45, 0.32) * edge * 0.10 * COLOR.a;
}

void light() {
	vec3 lit = stepped(NORMAL, LIGHT, open, vec3(0.30, 0.07, 0.035), 0.20);
	DIFFUSE_LIGHT += lit * ATTENUATION * LIGHT_COLOR / PI;
	SPECULAR_LIGHT += shine(NORMAL, LIGHT, VIEW, 0.58) * 0.08 * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * LIGHT_COLOR;
}

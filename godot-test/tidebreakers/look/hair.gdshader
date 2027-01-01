shader_type spatial;
#include "light.gdshaderinc"

varying float open;
// UV.x goes around a lock of hair and UV.y along it.

varying vec3 along;

void vertex() {
	along = normalize((MODELVIEW_MATRIX * vec4(BINORMAL, 0.0)).xyz);
}

void fragment() {
	float fine = noise3(vec3(UV.x * 90.0, UV.y * 3.0, COLOR.r * 20.0));
	ALBEDO = COLOR.rgb * mix(0.72, 1.18, fine);
	open = mix(0.25, 1.0, COLOR.a);
	AO = mix(0.25, 1.0, COLOR.a);
	AO_LIGHT_AFFECT = 0.55;
	ROUGHNESS = 0.42;
	SPECULAR = 0.3;
	NORMAL = normalize(NORMAL + along * 0.0 + TANGENT * (fine - 0.5) * 0.5);
}

float streak(vec3 strand, vec3 middle, float sharp) {
	float d = dot(strand, middle);
	return pow(sqrt(max(1.0 - d * d, 0.0)), sharp);
}

void light() {
	vec3 lit = stepped(NORMAL, LIGHT, open, vec3(0.16, 0.05, 0.02), 0.26);
	DIFFUSE_LIGHT += lit * ATTENUATION * LIGHT_COLOR / PI;
	vec3 middle = normalize(LIGHT + VIEW);
	float facing = smoothstep(-0.1, 0.5, dot(NORMAL, LIGHT));
	float first = streak(normalize(along - NORMAL * 0.12), middle, 130.0);
	float second = streak(normalize(along + NORMAL * 0.18), middle, 26.0);
	SPECULAR_LIGHT += (first * vec3(0.45, 0.62, 1.0) * 0.06 + second * ALBEDO * 0.35) * facing * open * ATTENUATION * LIGHT_COLOR;
}

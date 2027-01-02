shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "toon.gdshaderinc"
// Hair. The edge of the shade is softer than on cloth, a sheen follows the eye, and light from behind
// shines through the edge.

void fragment() {
	vec4 ink = texture(paint, UV);
	base = max(COLOR.rgb, vec3(0.0)) * ink.rgb;
	dark = base * vec3(0.62, 0.66, 0.84);
	ease = (ink.a - 0.502) * 1.6 - (1.0 - COLOR.a) * 0.34;
	float edge = pow(1.0 - clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0), 3.0);
	ALBEDO = vec3(1.0);
	EMISSION = dark * air * dim * mix(1.0, 1.35, edge);
}

void light() {
	vec3 n = normalize(NORMAL);
	float x = dot(n, LIGHT) * 0.5 + 0.5 + ease;
	float w = max(fwidth(x), 0.006);
	float lit = mix(smoothstep(0.38, 0.72, x), smoothstep(0.53 - w, 0.53 + w, x), 0.45);
	float high = max(max(LIGHT_COLOR.r, LIGHT_COLOR.g), max(LIGHT_COLOR.b, 0.001));
	float much = clamp(high / PI * 1.6, 0.0, 1.0);
	vec3 tint = mix(vec3(1.0), LIGHT_COLOR / high, 0.10);
	vec3 after = max(base * most * tint - dark * air * dim, vec3(0.0));
	float sheen = pow(max(dot(n, normalize(LIGHT + VIEW)), 0.0), 18.0);
	after += vec3(0.09, 0.11, 0.15) * sheen;
	DIFFUSE_LIGHT = mix(DIFFUSE_LIGHT, after, lit * much);
}

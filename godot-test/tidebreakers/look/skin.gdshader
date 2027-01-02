shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "toon.gdshaderinc"
// Skin. Light goes a little way into it: the shade is warm, its edge is soft and red, and ears, fingers and
// the edge against the light glow.

varying float shadowed;

void fragment() {
	vec4 ink = texture(paint, UV);
	if (ink.a < 0.12) {
		discard;
	}
	base = ink.rgb;
	shadowed = COLOR.r;
	dark = base * vec3(0.84, 0.56, 0.56);
	ease = (ink.a - 0.502) * 1.6 - (1.0 - COLOR.a) * 0.45;
	float deep = smoothstep(0.62, 0.25, COLOR.a);
	float edge = pow(1.0 - clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0), 3.5);
	ALBEDO = vec3(1.0);
	EMISSION = dark * air * dim * (mix(1.0, 0.72, deep) + edge * vec3(0.34, 0.22, 0.20));
}

void light() {
	float x = dot(normalize(NORMAL), LIGHT) * 0.5 + 0.5 + ease;
	float w = max(fwidth(x), 0.006);
	// Half of the edge is crisp, as a drawing has it, and half is soft, as skin has it.
	float crisp = smoothstep(0.50 - w, 0.50 + w, x);
	float soft = smoothstep(0.36, 0.72, x);
	float lit = mix(soft, crisp, 0.42) * mix(1.0, mix(1.0, smoothstep(0.20, 0.75, ATTENUATION), receive), shadowed);
	float high = max(max(LIGHT_COLOR.r, LIGHT_COLOR.g), max(LIGHT_COLOR.b, 0.001));
	float much = clamp(high / PI * 1.6, 0.0, 1.0);
	vec3 tint = mix(vec3(1.0), LIGHT_COLOR / high, 0.10);
	DIFFUSE_LIGHT += dark * air * dim * vec3(0.30, 0.06, 0.03) * lit * (1.0 - lit) * 2.6 * much;
	vec3 after = max(base * most * tint - dark * air * dim, vec3(0.0));
	// A soft sheen where the light meets her at a flat angle, and on round places.
	vec3 h = normalize(LIGHT + VIEW);
	after += vec3(0.10, 0.085, 0.08) * pow(max(dot(normalize(NORMAL), h), 0.0), 26.0) * lit;
	DIFFUSE_LIGHT = mix(DIFFUSE_LIGHT, after, lit * much);
}

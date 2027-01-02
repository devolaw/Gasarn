shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "toon.gdshaderinc"
// Skin. Its shade is warm and light.

varying float shadowed;

void fragment() {
	vec4 ink = texture(paint, UV);
	if (ink.a < 0.12) {
		discard;
	}
	base = ink.rgb;
	shadowed = COLOR.r;
	dark = base * vec3(0.80, 0.50, 0.50);
	ease = (ink.a - 0.502) * 1.6 - (1.0 - COLOR.a) * 0.34;
	float deep = smoothstep(0.50, 0.46, COLOR.a); // The closed corners get a second, darker step.
	ALBEDO = vec3(1.0);
	EMISSION = dark * air * dim * mix(1.0, 0.72, deep);
}

void light() {
	DIFFUSE_LIGHT = drawn(NORMAL, LIGHT, mix(1.0, ATTENUATION, shadowed), LIGHT_COLOR, DIFFUSE_LIGHT);
}

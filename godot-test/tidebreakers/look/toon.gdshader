shader_type spatial;
render_mode ambient_light_disabled, specular_disabled;
#include "toon.gdshaderinc"
// Cloth, leather and hair.

void fragment() {
	vec4 ink = texture(paint, UV);
	if (ink.a < 0.12) {
		discard;
	}
	base = max(COLOR.rgb, vec3(0.0)) * ink.rgb; // Edges can give a little less than 0.
	// Whatever the lamps do, folds and undersides stay a little darker than places that see the sky.
	float sky = (INV_VIEW_MATRIX * vec4(normalize(NORMAL), 0.0)).y;
	base *= mix(0.80, 1.04, smoothstep(-0.9, 0.7, sky)) * mix(0.80, 1.0, COLOR.a);
	dark = shaded(base);
	ease = (ink.a - 0.502) * 1.6 - (1.0 - COLOR.a) * 0.34;
	float deep = smoothstep(0.50, 0.46, COLOR.a); // The closed corners get a second, darker step.
	ALBEDO = vec3(1.0);
	EMISSION = dark * air * dim * mix(1.0, 0.72, deep);
}

void light() {
	DIFFUSE_LIGHT = drawn(NORMAL, LIGHT, ATTENUATION, LIGHT_COLOR, DIFFUSE_LIGHT);
}

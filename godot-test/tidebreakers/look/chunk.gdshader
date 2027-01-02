shader_type spatial;
render_mode unshaded;
// Pieces that fly off a broken machine: two flat tones, and a hot edge while they are new.

void fragment() {
	float up = (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).y;
	ALBEDO = COLOR.rgb * mix(0.45, 1.0, step(0.15, up)) + vec3(2.2, 0.6, 0.1) * max(COLOR.a - 0.72, 0.0) * 3.0;
}

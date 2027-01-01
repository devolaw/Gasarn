shader_type canvas_item;
render_mode blend_mix;
// On very thin triangles the graphics card can stretch a colour far past its real value. In a game with
// glow, one such pixel becomes a big white dot for one frame. So the colours are kept inside their range.

varying flat float brightest;

void vertex() {
	brightest = max(1.0, max(COLOR.r, max(COLOR.g, COLOR.b)));
}

void fragment() {
	if (any(isnan(COLOR)) || any(isinf(COLOR))) {
		discard;
	}
	COLOR = clamp(COLOR, vec4(0.0), vec4(vec3(brightest), 1.0));
}

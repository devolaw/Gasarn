shader_type spatial;
render_mode unshaded, cull_front, shadows_disabled, ambient_light_disabled;
// Ink lines: the same model once more, a little larger and seen from inside. TANGENT is the way to grow.
uniform sampler2D paint : source_color, filter_linear_mipmap, repeat_disable;
uniform float wide = 0.0016; // Part of the height of the picture.
uniform float bright = 1.0;
// How far the lines step back. Lines between things that are closer than this vanish, so many locks of
// hair get one outline together (a trick from the Guilty Gear games by Arc System Works).
uniform float back = 0.0;
uniform bool plain = false; // On skin the red of COLOR is not a colour.

void vertex() {
	float far = -(MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).z;
	VERTEX += TANGENT * clamp(far * wide * 2.0 / abs(PROJECTION_MATRIX[1][1]), 0.00025, 0.006);
	vec3 eye = (inverse(MODEL_MATRIX) * vec4(CAMERA_POSITION_WORLD, 1.0)).xyz;
	VERTEX += normalize(VERTEX - eye) * back;
}

void fragment() {
	vec4 ink = texture(paint, UV);
	if (ink.a < 0.12) {
		discard;
	}
	vec3 c = plain ? ink.rgb : max(COLOR.rgb, vec3(0.0)) * ink.rgb;
	float high = max(max(c.r, c.g), max(c.b, 0.001));
	ALBEDO = (c * pow(c / high, vec3(1.6)) * 0.14 + vec3(0.010, 0.008, 0.016)) * bright;
}

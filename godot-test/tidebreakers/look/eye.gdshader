shader_type spatial;
render_mode unshaded;
// A drawn eye. UV is the place on the eye, NORMAL is where it looks, and TANGENT is its left.
// COLOR says how far the upper and the lower lid are. The iris lies deeper than the white, so the lids
// cover it when one walks around her. The order of the layers follows the MIT licensed skill in
// https://github.com/andrewtdiz/anime-pilot: white, flat bands, shade of the lid, lights.
uniform vec2 ahead = vec2(0.0); // Where the eyes look before the head has turned there: to her left, and up.
uniform float bright = 1.0;
uniform float shut = 0.0;
uniform vec3 skin : source_color = vec3(1.0, 0.87, 0.80);
const vec2 SIZE = vec2(0.134, 0.154);

float cut(float d) {
	float w = max(fwidth(d), 0.0005);
	return smoothstep(w, -w, d);
}

float oval(vec2 p, vec2 at, vec2 r) {
	return (length((p - at) / r) - 1.0) * min(r.x, r.y);
}

void fragment() {
	vec3 up = normalize(cross(NORMAL, TANGENT));
	vec3 v = normalize(VIEW);
	vec2 slide = vec2(dot(v, TANGENT), dot(v, up)) / max(dot(v, NORMAL), 0.35);
	float upper = (COLOR.r - 0.5) * 0.5;
	float lower = (COLOR.g - 0.5) * 0.5;
	float brim = 0.046 + 0.4 * UV.x * UV.x; // How far down the lid throws its shade.
	float under = cut(upper - brim);
	float side = sign(COLOR.b - 0.5); // Her left eye or her right one.
	vec2 look = ahead * vec2(side, 1.0);
	vec3 color = mix(vec3(0.95, 0.96, 1.0), vec3(0.60, 0.60, 0.76), under);
	vec2 p = (UV - slide * 0.020 - look) / SIZE;
	vec2 q = (UV - slide * 0.040 - look) / SIZE; // The pupil is deeper still.
	float r = length(p);
	// Amber, like the lamp of her lighthouse: dark above, and full of light below.
	vec3 iris = mix(vec3(0.93, 0.36, 0.03), vec3(0.50, 0.10, 0.025), smoothstep(-0.20, 0.65, p.y));
	iris = mix(iris, vec3(1.0, 0.58, 0.08), cut(p.y + 0.16 + 0.30 * p.x * p.x));
	iris = mix(iris, vec3(1.0, 0.82, 0.30), cut(p.y + 0.50 + 0.20 * p.x * p.x));
	iris = mix(iris, vec3(0.20, 0.03, 0.03), smoothstep(0.84, 0.93, r));
	iris = mix(iris, vec3(0.16, 0.022, 0.03), cut(oval(q, vec2(0.0, 0.06), vec2(0.30, 0.36))));
	color = mix(color, iris, cut(r - 1.0));
	color = mix(color, color * vec3(0.52, 0.44, 0.60), under * cut(r - 1.0) * 0.85);
	vec2 g = (UV + slide * 0.012 - look) / SIZE; // Lights lie on the clear dome, and run the other way.
	float flare = 0.5 + 0.5 * sin(slide.x * 5.2 + slide.y * 3.1 + 0.6);
	color = mix(color, vec3(1.0), cut(oval(g, vec2(0.38 * side, 0.34), vec2(0.27, 0.24))));
	color = mix(color, vec3(1.0, 0.97, 0.86), cut(oval(g, vec2(-0.44 * side, -0.44), vec2(0.13, 0.11))) * mix(0.55, 1.0, flare));
	color = mix(color, vec3(1.0, 0.95, 0.80), cut(oval(g, vec2(-0.16 * side, -0.68), vec2(0.07, 0.05))) * (1.0 - 0.6 * flare));
	// The lid comes down as skin with a dark edge.
	float t = upper - shut * (upper + lower);
	color = mix(color, skin * 0.86, cut(t) * step(0.01, shut));
	ALBEDO = color * bright;
}

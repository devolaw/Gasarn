shader_type spatial;
render_mode unshaded;
// A drawn eye. UV is the place on the eye, NORMAL is where it looks, and TANGENT is its left.
// COLOR says how far the upper and the lower lid are. The iris lies deeper than the white, so the lids
// cover it when one walks around her. The order of the layers follows the MIT licensed skill in
// https://github.com/andrewtdiz/anime-pilot: white, flat bands, shade of the lid, lights.
uniform vec2 ahead = vec2(0.0); // Where the eyes look before the head has turned there: to her left, and up.
uniform float bright = 1.0;
// The iris: above, below, its light threads, the ring around the pupil, and the rim. Maren's is amber.
uniform vec3 iris_up = vec3(0.30, 0.045, 0.012);
uniform vec3 iris_low = vec3(0.98, 0.42, 0.03);
uniform vec3 iris_light = vec3(1.0, 0.66, 0.16);
uniform vec3 iris_ring = vec3(0.62, 0.13, 0.03);
uniform vec3 iris_rim = vec3(0.13, 0.018, 0.025);
uniform float shut = 0.0;
uniform vec3 skin : source_color = vec3(1.0, 0.87, 0.80);
const vec2 SIZE = vec2(0.120, 0.127);

float cut(float d) {
	float w = max(fwidth(d), 0.0005);
	return smoothstep(w, -w, d);
}

float oval(vec2 p, vec2 at, vec2 r) {
	return (length((p - at) / r) - 1.0) * min(r.x, r.y);
}

float rough(float x) {
	return fract(sin(x * 91.7) * 4375.5);
}

// Fine threads that run from the pupil to the rim, each with its own length.
float threads(float angle, float r, float many) {
	float x = angle / TAU * many;
	float k = floor(x);
	float f = abs(fract(x) - 0.5) * 2.0;
	float reach = mix(0.55, 0.98, rough(k + 3.0));
	return (1.0 - f) * smoothstep(reach, reach - 0.35, r) * mix(0.3, 1.0, rough(k));
}

void fragment() {
	vec3 up = normalize(cross(NORMAL, TANGENT));
	vec3 v = normalize(VIEW);
	vec2 slide = vec2(dot(v, TANGENT), dot(v, up)) / max(dot(v, NORMAL), 0.35);
	float upper = (COLOR.r - 0.5) * 0.5;
	float lower = (COLOR.g - 0.5) * 0.5;
	float side = sign(COLOR.b - 0.5); // Her left eye or her right one.
	vec2 look = ahead * vec2(side, 1.0);
	// The white is a ball: a little grey, darker to its corners and under the lid.
	vec3 color = mix(vec3(0.93, 0.92, 0.95), vec3(0.62, 0.56, 0.68), smoothstep(0.085, 0.20, abs(UV.x)) * 0.75);
	float under = 1.0 - smoothstep(0.014, 0.060, upper - 0.25 * UV.x * UV.x);
	color *= mix(vec3(1.0), vec3(0.52, 0.47, 0.64), under);
	color = mix(color, color * vec3(1.0, 0.80, 0.78), (1.0 - smoothstep(0.0, 0.022, lower)) * 0.5);
	vec2 p = (UV - slide * 0.016 - look) / SIZE;
	vec2 q = (UV - slide * 0.034 - look) / SIZE; // The pupil is deeper still.
	float r = length(p);
	float angle = atan(p.y, p.x) + PI;
	// Amber, like the lamp of her lighthouse: dark above, and full of light below.
	float fall = smoothstep(0.75, -0.75, p.y);
	vec3 iris = mix(iris_up, iris_low, fall);
	iris = mix(iris, iris_light, threads(angle, r, 34.0) * mix(0.15, 0.75, fall));
	iris = mix(iris, iris * vec3(0.55, 0.38, 0.32), threads(angle + 0.7, r, 23.0) * 0.55);
	// Light that came through the iris gathers opposite to the lamp, as in a glass ball.
	float pool = smoothstep(0.95, 0.35, length((p - vec2(-0.06 * side, -0.52)) / vec2(0.72, 0.46)));
	iris = mix(iris, mix(iris_light, vec3(1.0), 0.25), pool * 0.80);
	// A ring of another colour close around the pupil, and a dark rim with a soft inner side.
	iris = mix(iris, iris_ring, smoothstep(0.56, 0.40, length(q)) * 0.75);
	iris = mix(iris, iris_rim, smoothstep(0.74, 0.97, r));
	iris = mix(iris, vec3(0.045, 0.008, 0.018), cut(oval(q, vec2(0.0, 0.02), vec2(0.33, 0.37))));
	float soft = max(fwidth(r), 0.02);
	float on = smoothstep(1.0 + soft, 1.0 - soft, r);
	color = mix(color, iris * mix(vec3(1.0), vec3(0.34, 0.26, 0.40), under * 0.9), on);
	vec2 g = (UV + slide * 0.012 - look) / SIZE; // Lights lie on the clear dome, and run the other way.
	float flare = 0.5 + 0.5 * sin(slide.x * 5.2 + slide.y * 3.1 + 0.6);
	// The sky mirrors in the upper half, and the lamp as one bright spot.
	color = mix(color, color + vec3(0.16, 0.22, 0.34), on * smoothstep(0.0, 0.5, g.y) * smoothstep(0.95, 0.6, length(g)) * 0.55);
	color = mix(color, vec3(1.0), cut(oval(g, vec2(0.34, 0.40), vec2(0.23, 0.20))));
	color = mix(color, vec3(1.0, 0.97, 0.90), cut(oval(g, vec2(-0.40, -0.40), vec2(0.10, 0.085))) * mix(0.55, 1.0, flare));
	color = mix(color, vec3(1.0, 0.95, 0.85), cut(oval(g, vec2(0.10, 0.62), vec2(0.07, 0.055))) * 0.8);
	// A wet line of light on the lower lid.
	color = mix(color, vec3(1.0), smoothstep(0.010, 0.004, abs(lower - 0.010)) * smoothstep(0.14, 0.02, abs(UV.x - 0.02)) * 0.45);
	// The lid comes down as skin with a dark edge.
	float t = upper - shut * (upper + lower);
	color = mix(color, mix(skin * vec3(0.86, 0.66, 0.62), skin * vec3(0.94, 0.82, 0.78), smoothstep(0.0, -0.06, t)), cut(t) * step(0.01, shut));
	ALBEDO = color * bright;
}

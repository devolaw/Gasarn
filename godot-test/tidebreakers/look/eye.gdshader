shader_type spatial;
render_mode unshaded;
// A drawn eye. UV is the place on the eye, NORMAL is where it looks, and TANGENT is its left.
// The iris lies deeper than the white, so the lids cover it when one walks around her.
uniform vec2 look = vec2(0.0);
uniform float bright = 1.0;
const vec2 SIZE = vec2(0.152, 0.168);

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
	vec3 white = mix(vec3(0.97, 0.96, 0.98), vec3(0.62, 0.62, 0.80), cut(0.056 - UV.y + 0.35 * UV.x * UV.x));
	vec2 p = (UV - slide * 0.020 - look) / SIZE;
	vec2 q = (UV - slide * 0.045 - look) / SIZE; // The pupil is deeper still.
	float r = length(p);
	float a = atan(p.y, p.x);
	// Amber, like the lamp of her lighthouse: dark above, and full of light below.
	vec3 iris = mix(vec3(1.0, 0.60, 0.10), vec3(0.62, 0.13, 0.02), smoothstep(-0.55, 0.55, p.y));
	float rays = abs(fract(a * 14.0 / TAU) - 0.5) * 2.0;
	iris = mix(iris, vec3(1.0, 0.80, 0.30), cut(r - 0.50 - 0.16 * rays) * step(p.y, 0.25) * 0.75);
	iris = mix(iris, vec3(0.45, 0.08, 0.02), cut(0.80 + 0.05 * rays - r) * 0.85);
	float moon = max(oval(p, vec2(0.0, 0.0), vec2(0.80)), -oval(p, vec2(0.0, 0.16), vec2(0.86)));
	iris = mix(iris, vec3(1.0, 0.94, 0.62), cut(moon));
	iris = mix(iris, vec3(0.24, 0.035, 0.03), cut(0.10 + 0.05 * abs(rays - 0.5) + 0.12 * p.x * p.x - p.y) * 0.72);
	iris = mix(iris, vec3(0.12, 0.018, 0.03), cut(0.90 - r));
	iris = mix(iris, vec3(0.05, 0.008, 0.02), cut(oval(q, vec2(0.0), vec2(0.41, 0.40))));
	// A small lamp burns in the pupil.
	vec2 s = abs(q - vec2(0.0, -0.02));
	iris = mix(iris, vec3(1.0, 0.72, 0.25), cut(pow(s.x, 0.5) + pow(s.y * 0.9, 0.5) - 0.34));
	vec3 color = mix(white, iris, cut(r - 1.0));
	color = mix(color, color * vec3(0.55, 0.45, 0.62), cut(0.052 - UV.y + 0.6 * UV.x * UV.x) * 0.8); // The shade of the lashes.
	vec2 g = (UV - slide * 0.004 - look) / SIZE;
	color = mix(color, vec3(1.0), cut(oval(g, vec2(-0.36, 0.36), vec2(0.21, 0.20))));
	color = mix(color, vec3(1.0), cut(oval(g, vec2(0.40, -0.36), vec2(0.095, 0.09))));
	color = mix(color, vec3(1.0, 0.9, 0.7), cut(oval(g, vec2(0.20, -0.56), vec2(0.05, 0.045))));
	ALBEDO = color * bright;
}

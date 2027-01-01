shader_type sky;

uniform float look = 0.0;
uniform float night = 0.0;
uniform vec3 moon = vec3(0.0, 0.4, -1.0);

float random(vec3 p) {
	return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453);
}

void sky() {
	float up = clamp(EYEDIR.y, 0.0, 1.0);
	vec3 grey = mix(vec3(0.42), vec3(0.3), sqrt(up));
	vec3 day = mix(vec3(0.85, 0.87, 0.82), vec3(0.16, 0.42, 0.74), pow(up, 0.45));
	vec3 dark = mix(vec3(0.075, 0.13, 0.24), vec3(0.006, 0.012, 0.045), pow(up, 0.5));
	vec3 cell = floor(EYEDIR * 130.0);
	float star = step(0.9975, random(cell)) * smoothstep(0.5, 0.1, length(fract(EYEDIR * 130.0) - 0.5));
	dark += star * vec3(0.9, 0.95, 1.1) * smoothstep(0.05, 0.3, up);
	float near = dot(EYEDIR, normalize(moon));
	dark += smoothstep(0.9968, 0.9973, near) * vec3(2.2, 2.1, 1.8) + pow(max(near, 0.0), 60.0) * vec3(0.1, 0.14, 0.22);
	COLOR = mix(mix(grey, day, look), dark, night);
}

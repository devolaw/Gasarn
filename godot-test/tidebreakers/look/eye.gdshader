shader_type spatial;
render_mode unshaded;
// UV is the place on the eye in centimetres from its middle.
uniform vec3 iris_dark : source_color = vec3(0.16, 0.045, 0.01);
uniform vec3 iris_light : source_color = vec3(1.0, 0.56, 0.10);
uniform vec3 surround : source_color = vec3(0.55, 0.6, 0.7); // The light around her.
uniform vec2 look = vec2(0.0);

void fragment() {
	vec2 p = UV - look;
	float r = length(p * vec2(1.06, 0.96));
	float angle = atan(p.y, p.x);
	vec3 white = mix(vec3(0.93, 0.92, 0.92), vec3(0.62, 0.55, 0.60), smoothstep(1.0, 1.9, abs(UV.x)));
	float rays = 0.5 + 0.5 * sin(angle * 23.0 + sin(angle * 7.0) * 2.0);
	vec3 iris = mix(iris_light, iris_dark, smoothstep(-0.55, 0.75, p.y));
	iris = mix(iris, iris_light * 1.35, (1.0 - smoothstep(0.25, 0.62, r)) * 0.35 * rays);
	iris *= mix(0.25, 1.0, smoothstep(0.92, 0.74, r)); // The dark ring.
	iris += iris_light * 0.5 * smoothstep(0.42, 0.0, distance(p, vec2(0.0, -0.46)));
	iris = mix(iris, vec3(0.008, 0.012, 0.02), smoothstep(0.36, 0.30, r));
	vec3 color = mix(white, iris, smoothstep(0.92, 0.87, r));
	color *= mix(0.36, 1.0, smoothstep(0.95, 0.30, UV.y)); // The shadow of the upper lid.
	color *= surround * 1.35;
	color = mix(color, vec3(1.0), smoothstep(0.20, 0.15, distance(p * vec2(1.0, 0.85), vec2(0.24, 0.34))));
	color = mix(color, vec3(0.9), 0.8 * smoothstep(0.10, 0.06, distance(p, vec2(-0.30, -0.28))));
	ALBEDO = color * mix(0.55, 1.0, COLOR.a);
}

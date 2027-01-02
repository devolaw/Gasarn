shader_type spatial;
render_mode unshaded, cull_disabled;
// Plain grey from the real surface, to check forms without paint. TANGENT has the real normal where the
// light of the drawn look uses a calmer one.
varying vec3 real;

void vertex() {
	real = TANGENT;
}

void fragment() {
	vec3 n = normalize(mat3(VIEW_MATRIX) * mat3(MODEL_MATRIX) * real);
	float key = max(dot(n, normalize(vec3(-0.55, 0.65, 0.55))), 0.0);
	float fill = max(dot(n, normalize(vec3(0.8, 0.1, 0.4))), 0.0);
	float rim = pow(1.0 - max(n.z, 0.0), 3.0);
	ALBEDO = vec3(0.055, 0.06, 0.075) + vec3(0.50, 0.47, 0.44) * key + vec3(0.07, 0.09, 0.13) * fill + 0.10 * rim;
}

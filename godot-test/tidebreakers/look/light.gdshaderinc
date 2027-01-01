// The light of the whole game: soft steps from light to shadow, warm colour where skin lets light
// through, and a bright edge. Everything uses it, so all things look like one world.

vec3 stepped(vec3 normal, vec3 light, float closed, vec3 through, float softness) {
	float w = dot(normal, light) * 0.5 + 0.5;
	float lit = smoothstep(0.5 - softness, 0.5 + softness, w * mix(0.82, 1.0, closed));
	float band = lit * (1.0 - lit) * 4.0; // Where light turns into shadow.
	return vec3(lit) + through * band;
}

float shine(vec3 normal, vec3 light, vec3 view, float rough) {
	vec3 middle = normalize(light + view);
	float a = rough * rough;
	float nh = max(dot(normal, middle), 0.0);
	float d = nh * nh * (a * a - 1.0) + 1.0;
	return min(a * a / (d * d * 3.14159) * 0.25, 30.0);
}

float hash(vec3 p) {
	return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453);
}

float noise3(vec3 p) {
	vec3 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
			mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}

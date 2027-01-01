// Shared by all pictures of the game. `p` is always a place in the world, in art pixels.
// Step 1 is pencil on squared paper, step 2 is pixel art, and step 3 adds the night and its lights.

global uniform float look_art;
global uniform float look_night;
global uniform vec2 hero_at;
global uniform float seconds;

const vec3 GRAPHITE = vec3(0.16, 0.17, 0.22);
const vec3 FLAME = vec3(1.0, 0.42, 0.1);

// The same sum as in studio/kit/making_of.gd.
float passed(float wave, vec2 p) {
	return smoothstep(0.0, 1.0, wave * 2.0 - min(distance(p, hero_at) / 230.0, 1.0));
}

// Fine lines turn into big art pixels in a few jumps, like a picture that loads backwards.
vec2 to_pixels(vec2 p, float art) {
	if (art < 0.02) {
		return p;
	}
	float size = exp2(floor(min(art * 5.0, 3.0)) - 3.0);
	return (floor(p / size) + 0.5) * size;
}

// A hand never draws the same line twice.
vec2 by_hand(vec2 p) {
	float redraw = floor(seconds * 7.0);
	return p + 0.45 * vec2(sin(p.y * 0.45 + redraw * 1.7), sin(p.x * 0.4 + redraw * 2.3));
}

float random(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float pencil(float d, float width, vec2 p) {
	float grain = 0.72 + 0.28 * random(floor(p * 5.0));
	return (1.0 - smoothstep(width * 0.5, width * 0.5 + 0.3, abs(d))) * grain;
}

float box(vec2 p, vec2 middle, vec2 half_size) {
	vec2 q = abs(p - middle) - half_size;
	return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0);
}

float limb(vec2 p, vec2 a, vec2 b, float wide_a, float wide_b) {
	float along = clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0);
	return length(p - a - along * (b - a)) - mix(wide_a, wide_b, along);
}

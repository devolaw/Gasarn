shader_type canvas_item;
render_mode unshaded;
#include "look.gdshaderinc"
// A ghost. Step 1 is a box with crosses for eyes. The king is the same ghost, much bigger, with a crown
// of horns.

uniform vec2 at;
uniform float big = 1.0;
uniform float squash = 0.0; // 1 when something landed on it.
uniform float king = 0.0;
uniform float rage = 0.0;

varying vec2 place;

void vertex() {
	place = at + VERTEX;
}

float ghost(vec2 p) {
	float hem = 2.0 + 1.6 * sin(p.x * 0.95 + seconds * 7.0);
	float d = min(length(p - vec2(0.0, 14.0)) - 9.0, box(p, vec2(0.0, 8.0), vec2(9.0, 6.5)));
	d = max(d, hem - p.y);
	float wave = sin(seconds * 5.0) * 1.5 + rage * 7.0;
	d = min(d, limb(p, vec2(-8.0, 11.0), vec2(-14.0, 11.0 + wave), 2.4, 1.5));
	d = min(d, limb(p, vec2(8.0, 11.0), vec2(14.0, 11.0 - wave * (1.0 - 2.0 * rage)), 2.4, 1.5));
	if (king > 0.5) {
		for (float side = -1.0; side <= 1.0; side += 2.0) {
			vec2 q = vec2(p.x * side, p.y);
			d = min(d, limb(q, vec2(4.0, 21.0), vec2(9.0, 29.0), 1.1, 0.7));
			d = min(d, limb(q, vec2(9.0, 29.0), vec2(8.0, 36.0), 0.7, 0.2));
			d = min(d, limb(q, vec2(6.5, 25.0), vec2(13.0, 27.0), 0.8, 0.2));
			d = min(d, limb(q, vec2(9.0, 29.0), vec2(14.5, 33.0), 0.7, 0.2));
		}
	}
	return d;
}

vec2 inside(vec2 world) {
	vec2 p = (world - at) * vec2(1.0, -1.0) / big;
	return p / vec2(1.0 + squash * 0.7, 1.0 - squash * 0.75);
}

void fragment() {
	float art = passed(look_art, at);
	float night = passed(look_night, at);
	vec2 p = inside(to_pixels(place, art));
	vec2 drawn = inside(by_hand(place));
	float grown = smoothstep(0.1, 0.9, art);
	float d = mix(box(p, vec2(0.0, 11.0), vec2(9.5, 10.0)), ghost(p), grown) * big;

	float d_drawn = mix(box(drawn, vec2(0.0, 11.0), vec2(9.5, 10.0)), ghost(drawn), grown) * big;
	float stroke = pencil(d_drawn, 1.2, place);
	for (float side = -1.0; side <= 1.0; side += 2.0) {
		vec2 eye = drawn - vec2(-1.5 + side * 3.5, 14.0);
		stroke = max(stroke, pencil(max(abs(abs(eye.x) - abs(eye.y)) * 0.7, max(abs(eye.x), abs(eye.y)) - 1.6), 0.8, place));
	}
	vec4 sketch = vec4(mix(vec3(0.97, 0.965, 0.94), GRAPHITE, stroke), max(stroke, step(d_drawn, 0.0)));

	vec3 color = mix(vec3(0.8, 0.94, 0.88), vec3(0.2, 0.75, 0.85), night);
	color = mix(color, color * mix(0.78, 0.42, night), step(p.x * 0.4 + 11.0, 22.0 - p.y) * step(p.y, 12.0));
	color = mix(color, mix(vec3(1.0), vec3(0.75, 1.35, 1.4), night), step(-1.6, d) * step(10.0, p.y));
	color = mix(color, vec3(0.5, 0.07, 0.12) * (0.55 + p.y * 0.045), king * night * 0.92);
	vec2 look_to = vec2(-1.2, 0.0);
	float eyes = min(length((p - vec2(-3.6, 14.5) - look_to) * vec2(1.0, 0.72)), length((p - vec2(3.2, 14.5) - look_to) * vec2(1.0, 0.72))) - 2.0;
	float mouth = length((p - vec2(-1.0, 8.4)) * vec2(0.8, mix(1.0, 0.42, rage))) - 1.9;
	if (king > 0.5) {
		eyes = max(eyes, (p.y - 15.6) - abs(p.x + 1.4) * 0.35);
	}
	color = mix(color, mix(vec3(0.17, 0.2, 0.3), vec3(0.01, 0.05, 0.1), night), step(min(eyes, mouth), 0.0));
	color = mix(color, vec3(2.0, 1.25, 0.45), king * step(eyes + 0.55, 0.0) * night);
	float shape = step(d, 0.0);
	float edge = step(d, 1.0) - shape;
	vec4 pixel = vec4(mix(color, mix(vec3(0.24, 0.38, 0.42), vec3(0.02, 0.1, 0.18), night), edge), max(shape, edge));
	pixel.a *= mix(1.0, 0.9, night);
	COLOR = mix(sketch, pixel, smoothstep(0.15, 0.7, art));
	COLOR.rgb += FLAME * 4.0 * art * (1.0 - art) * 0.3;
	COLOR.a *= 1.0 - smoothstep(0.6, 1.0, squash);
	COLOR.rgb = pow(COLOR.rgb, vec3(2.2)); // The game draws in linear light, so that lights can glow.
}

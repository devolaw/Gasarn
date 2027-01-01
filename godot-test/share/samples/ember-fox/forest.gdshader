shader_type canvas_item;
render_mode unshaded;
#include "look.gdshaderinc"
// The paper, the sky, three rows of trees and the ground.

uniform vec2 corner; // The place in the world at the top left of the screen.
uniform vec3 floors[24]; // Left, right and top of each piece of ground.
uniform int floor_count = 0;
uniform float fear = 0.0; // Red light when the king wakes up.

varying vec2 place;

void vertex() {
	place = corner + VERTEX;
}

// The distance to the trees of one row. `simple` trees are triangles on a line.
float trees(vec2 p, float every, float foot, float tall, float simple, float seed) {
	float d = 99.0;
	float cell = floor(p.x / every);
	for (float i = -1.0; i <= 1.0; i += 1.0) {
		float pick = random(vec2(cell + i, seed));
		float middle = (cell + i + 0.25 + pick * 0.5) * every;
		float high = tall * (0.65 + 0.5 * random(vec2(cell + i, seed + 3.0)));
		float down = (p.y - (foot - high)) / high;
		float saw = (fract(down * 5.0) * 0.45 + 0.55) * down;
		float wide = mix(saw, down, simple) * high * 0.3;
		float crown = max(abs(p.x - middle) - wide, max(-down, down - 0.86) * high);
		float trunk = max(abs(p.x - middle) - high * 0.035 - 0.6, (0.8 - down) * high);
		d = min(d, min(crown, trunk));
	}
	return min(d, foot - p.y + 2.0 * sin(p.x * 0.05 + seed) + 3.0);
}

float ground(vec2 p) {
	float d = 99.0;
	for (int i = 0; i < floor_count; i++) {
		vec3 f = floors[i];
		d = min(d, box(p, vec2((f.x + f.y) * 0.5, f.z + 200.0), vec2((f.y - f.x) * 0.5, 200.0)));
	}
	return d;
}

void fragment() {
	float art = passed(look_art, place);
	float night = passed(look_night, place);
	vec2 p = to_pixels(place, art);
	vec2 screen = p - corner;
	vec2 far = vec2(corner.x, 0.0);

	// Step 1.
	vec2 drawn = by_hand(place);
	vec2 cell = abs(fract(place / 8.0) - 0.5) * 8.0;
	float lines = smoothstep(3.75, 3.95, max(cell.x, cell.y));
	vec3 paper = vec3(0.93, 0.915, 0.86) - vec3(0.13, 0.07, 0.015) * lines;
	paper -= 0.03 * random(floor(place * 3.0));
	float stroke = pencil(trees(drawn - far * 0.5, 62.0, 4.0, 86.0, 1.0, 5.0), 0.7, place) * 0.5;
	float d_drawn = ground(drawn);
	if (d_drawn < 0.6) {
		float hatch = abs(fract((place.x + place.y) / 7.0) - 0.5) * 7.0;
		paper = mix(paper, vec3(0.9, 0.885, 0.83), step(d_drawn, 0.0));
		stroke = max(pencil(d_drawn, 1.1, place), step(d_drawn, -1.0) * pencil(hatch, 0.35, place) * 0.5);
	}
	vec3 sketch = mix(paper, GRAPHITE, stroke);

	// Steps 2 and 3. Few colours, with a checker pattern between two steps of the sky.
	float checker = mod(floor(p.x) + floor(p.y), 2.0);
	float up = clamp((40.0 - p.y) / 170.0, 0.0, 1.0);
	float band = (floor(up * 7.0 + checker * 0.5)) / 7.0;
	vec3 day = mix(vec3(0.98, 0.72, 0.5), vec3(0.3, 0.52, 0.68), smoothstep(0.0, 0.85, band));
	vec3 dark = mix(vec3(0.1, 0.16, 0.3), vec3(0.018, 0.02, 0.075), band);
	vec2 moon_at = vec2(corner.x * 0.97 + 232.0, -84.0);
	float moon = distance(p, moon_at);
	vec3 moon_color = vec3(1.25, 1.2, 1.0) - 0.22 * step(0.72, random(floor((p - moon_at) / 4.0)));
	dark += vec3(0.1, 0.14, 0.24) * floor(clamp(1.0 - moon / 105.0, 0.0, 1.0) * 5.0 + checker * 0.5) / 5.0;
	float star = step(0.9965, random(floor(p - far * 0.97)));
	dark += star * (0.5 + 0.5 * sin(seconds * 3.0 + p.x)) * vec3(0.6, 0.7, 0.9);
	dark = mix(dark, moon_color, step(moon, 17.0));
	dark = mix(dark, dark * 0.5 + vec3(0.34, 0.02, 0.05), fear * 0.75);
	day = mix(day, vec3(1.0, 0.93, 0.74), step(distance(p, moon_at + vec2(-20.0, 26.0)), 15.0));
	vec3 color = mix(day, dark, night);

	float glow = clamp(1.0 - distance(p, hero_at + vec2(-12.0, -14.0)) / 74.0, 0.0, 1.0);
	glow = floor(glow * glow * 7.0 + checker * 0.6) / 7.0;
	for (int i = 0; i < 3; i++) {
		float near = float(i);
		float d = trees(p - far * (0.82 - near * 0.2), 34.0 + near * 17.0, 2.0 + near * 3.0, 78.0 + near * 30.0, 0.0, near * 7.0 + 1.0);
		vec3 leaf_day = mix(vec3(0.55, 0.62, 0.55), vec3(0.12, 0.33, 0.3), near / 2.0);
		vec3 leaf_night = mix(vec3(0.085, 0.15, 0.27), vec3(0.018, 0.045, 0.085), near / 2.0);
		leaf_night = mix(leaf_night, leaf_night + vec3(0.16, 0.0, 0.015) * (1.0 - near * 0.4), fear);
		leaf_night *= 1.45;
		leaf_night += FLAME * glow * (0.05 + 0.1 * near);
		vec3 leaf = mix(leaf_day, leaf_night, night);
		leaf *= 1.0 + 0.16 * step(-1.5, d) * step(random(floor(p)), 0.6);
		color = mix(color, leaf, step(d, 0.0));
		float mist = clamp(1.0 - abs(p.y + 4.0 - near * 6.0) / 26.0, 0.0, 1.0);
		mist *= 0.6 + 0.4 * sin(p.x * 0.04 + seconds * 0.6 + near * 2.0);
		color += floor(mist * 4.0 + checker * 0.5) / 4.0 * mix(vec3(0.05, 0.04, 0.03), vec3(0.03, 0.065, 0.11), night);
	}

	float d = ground(p);
	float blade = step(random(vec2(floor(p.x), 4.0)), 0.55) * 2.0 + step(random(vec2(floor(p.x), 9.0)), 0.25) * 2.0;
	float top = ground(p + vec2(0.0, blade));
	if (top < 0.0) {
		float deep = -d;
		vec3 dirt = mix(vec3(0.42, 0.26, 0.2), vec3(0.24, 0.14, 0.15), step(9.0 + 3.0 * random(vec2(floor(p.x / 3.0), 2.0)), deep));
		vec2 brick = vec2(p.x + 7.0 * mod(floor(p.y / 7.0), 2.0), p.y);
		vec2 stone = abs(fract(brick / vec2(14.0, 7.0)) - 0.5) * vec2(14.0, 7.0);
		float pick = random(floor(brick / vec2(14.0, 7.0)));
		if (pick > 0.62 && stone.x < 4.5 && stone.y < 2.5 && deep > 5.0) {
			dirt *= stone.y < 1.5 && mod(p.y, 7.0) < 3.0 ? 1.5 : 1.25;
		}
		dirt = mix(dirt, dirt * vec3(0.32, 0.36, 0.58), night);
		vec3 grass = mix(vec3(0.38, 0.62, 0.24), vec3(0.055, 0.2, 0.2), night);
		vec3 tip = mix(vec3(0.66, 0.82, 0.34), vec3(0.16, 0.48, 0.44), night);
		float from_top = ground(p + vec2(0.0, -3.0 - 2.0 * random(vec2(floor(p.x / 2.0), 7.0))));
		color = dirt;
		if (d > -5.0 && ground(p - vec2(0.0, 6.0)) > -0.5 - 0.0 * from_top) {
			color = grass;
		}
		if (d > -1.0) {
			color = tip;
		}
		color += FLAME * glow * night * 0.5 * (color + 0.06);
		color = mix(color, color + vec3(0.1, 0.0, 0.01), fear * step(-4.0, d));
	}

	float front = 4.0 * art * (1.0 - art);
	float front_night = 4.0 * night * (1.0 - night);
	COLOR = vec4(mix(sketch, color, smoothstep(0.1, 0.75, art)) + FLAME * (front * 0.1 + front_night * 0.16), 1.0);
	COLOR.rgb = pow(COLOR.rgb, vec3(2.2)); // The game draws in linear light, so that lights can glow.
}

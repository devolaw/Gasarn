shader_type canvas_item;
render_mode unshaded;
// A white desk (step 1), the dragon's cave with a wooden table (step 2), and the same cave by firelight
// (step 3).

uniform float look_art;
uniform float look_night;
uniform vec2 screen;
uniform vec2 dragon;
uniform float table; // Where the table starts.
uniform float seconds;
uniform float heat = 0.0; // The dragon's fire.

varying vec2 place;

void vertex() {
	place = VERTEX;
}

// The same sum as in studio/kit/making_of.gd.
float passed(float wave) {
	return smoothstep(0.0, 1.0, wave * 2.0 - min(distance(place, dragon) / 1300.0, 1.0));
}

float random(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float soft(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(random(i), random(i + vec2(1.0, 0.0)), f.x), mix(random(i + vec2(0.0, 1.0)), random(i + vec2(1.0, 1.0)), f.x), f.y);
}

float cloud(vec2 p) {
	return soft(p) * 0.55 + soft(p * 2.1 + 7.0) * 0.3 + soft(p * 4.3) * 0.15;
}

void fragment() {
	float art = passed(look_art);
	float night = passed(look_night);

	// Step 1. A desk with the shadow of a window on it.
	vec3 desk = vec3(0.83, 0.84, 0.85) + 0.05 * cloud(place / vec2(420.0, 300.0));
	desk -= 0.02 * random(floor(place / 2.0));
	float pane = place.x + place.y * 0.6;
	desk += 0.045 * smoothstep(0.0, 30.0, abs(mod(pane, 620.0) - 310.0) - 40.0);

	// Steps 2 and 3. Rows of rock with teeth of stone, a hill of gold, and the table.
	vec3 color = mix(vec3(0.36, 0.5, 0.56), vec3(0.05, 0.035, 0.085), night);
	color += mix(vec3(0.3, 0.26, 0.14), vec3(0.34, 0.1, 0.03), night) * exp(-distance(place, dragon + vec2(0.0, -60.0)) / 330.0);
	for (int i = 0; i < 3; i++) {
		float near = float(i);
		float every = 190.0 - near * 25.0;
		float x = place.x + near * 77.0;
		float pick = random(vec2(floor(x / every), near));
		float tooth = max(1.0 - abs(fract(x / every) - 0.5) * 2.0, 0.0); // pow() breaks below 0.
		float side = abs(place.x - dragon.x) / screen.x;
		float roof = 30.0 - near * 40.0 + side * side * (500.0 + near * 420.0) + pow(tooth, 2.2) * (80.0 + pick * 170.0) + 16.0 * cloud(vec2(x / 40.0, near));
		vec3 rock = mix(mix(vec3(0.3, 0.38, 0.45), vec3(0.16, 0.2, 0.28), near / 2.0), mix(vec3(0.09, 0.055, 0.1), vec3(0.05, 0.034, 0.07), near / 2.0), night);
		rock *= 0.86 + 0.3 * cloud(place / vec2(30.0, 70.0) + near);
		rock += vec3(1.0, 0.42, 0.12) * night * 0.2 * smoothstep(26.0, 0.0, abs(roof - place.y)) * exp(-abs(place.x - dragon.x) / 420.0);
		color = mix(color, rock, smoothstep(1.5, -1.5, place.y - roof));
	}
	for (int i = 0; i < 2; i++) {
		float near = float(i);
		float hill = table - 150.0 + near * 75.0 + 46.0 * sin(place.x * 0.006 + near * 2.0 + 1.0) - 24.0 * cloud(vec2(place.x / 36.0, near * 9.0));
		if (place.y > hill) {
			vec2 coin = place / vec2(30.0, 15.0) + vec2(mod(floor(place.y / 15.0), 2.0) * 0.5, 0.0);
			float round_coin = length(fract(coin) - 0.5);
			float pick = random(floor(coin) + near * 31.0);
			vec3 gold = mix(vec3(0.72, 0.47, 0.13), vec3(1.0, 0.8, 0.32), smoothstep(0.5, 0.2, round_coin) * (0.35 + 0.65 * pick));
			gold *= mix(0.72 + near * 0.28, 1.0, smoothstep(0.0, 12.0, place.y - hill));
			float wink = step(0.965, pick) * pow(max(sin(seconds * 2.6 + pick * 900.0), 0.0), 12.0) * smoothstep(0.3, 0.0, round_coin);
			gold *= mix(vec3(1.0), vec3(0.34, 0.2, 0.15) + vec3(0.9, 0.4, 0.12) * exp(-distance(place, dragon + vec2(0.0, 160.0)) / 230.0), night);
			color = gold + wink * mix(0.4, 1.6, night);
		}
	}
	if (place.y > table) {
		float deep = (place.y - table) / (screen.y - table);
		float lean = (place.x - screen.x * 0.5) / (0.72 + deep * 0.5);
		float plank = floor(lean / 210.0);
		float seam = abs(fract(lean / 210.0) - 0.5) * 210.0;
		float grain = cloud(vec2(lean / 15.0 + plank * 13.0, place.y / 210.0 + plank));
		vec3 wood = mix(vec3(0.45, 0.25, 0.15), vec3(0.64, 0.39, 0.22), grain) * (0.88 + 0.2 * random(vec2(plank, 3.0)));
		wood *= 1.0 - 0.55 * smoothstep(102.5, 105.0, seam);
		wood = mix(wood * 1.35, wood, smoothstep(0.0, 9.0, place.y - table));
		float pool = exp(-distance(place * vec2(0.6, 1.0), vec2(dragon.x * 0.6, table - 30.0)) / 260.0);
		vec3 dark = wood * (vec3(0.27, 0.19, 0.28) + vec3(1.15, 0.5, 0.16) * pool);
		color = mix(wood, dark, night);
	} else {
		color *= 1.0 - 0.35 * smoothstep(60.0, 0.0, table - place.y);
	}
	color += vec3(1.0, 0.33, 0.06) * heat * (0.15 + 0.5 * exp(-distance(place, vec2(dragon.x, table)) / 480.0));
	vec2 edge = (place / screen - 0.5) * 2.0;
	color *= 1.0 - mix(0.14, 0.42, night) * smoothstep(0.5, 1.6, dot(edge, edge));

	vec3 front = vec3(1.0, 0.5, 0.15) * 4.0 * (art * (1.0 - art) * 0.1 + night * (1.0 - night) * 0.16);
	COLOR = vec4(pow(max(mix(desk, color, art) + front, 0.0), vec3(2.2)), 1.0);
}

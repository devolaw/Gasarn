shader_type canvas_item;
render_mode unshaded;
#include "look.gdshaderinc"
// The hero. Step 1 is a box with an eye, and the same box grows into the fox.

uniform vec2 at;
uniform float stride = 0.0;
uniform float air = 0.0; // 0 on the ground, 1 in a jump.
uniform float lift = 0.0; // 1 going up, -1 coming down.

varying vec2 place;

void vertex() {
	place = at + VERTEX;
}

const int NONE = 0, FUR = 1, DARK = 2, WHITE = 3, SCARF = 4, FIRE = 5, EYE = 6, FAR = 7;

void add(inout float d, inout int id, float part, int kind) {
	if (part < 0.0) {
		id = kind;
	}
	d = min(d, part);
}

void leg(inout float d, inout int id, vec2 p, vec2 hip, float phase, vec2 jump, int kind) {
	vec2 run = vec2(hip.x + sin(phase) * 6.0, max(0.0, cos(phase)) * 4.0 + 0.9);
	vec2 foot = mix(run, jump, air);
	vec2 knee = mix((hip + foot) * 0.5, hip + vec2(-1.0, -3.0), 0.4);
	add(d, id, limb(p, hip, knee, 2.4, 1.7), kind);
	add(d, id, limb(p, knee, foot, 1.7, 1.3), DARK);
}

float fox(vec2 p, out int id) {
	id = NONE;
	float d = 99.0;
	float bounce = (1.0 - air) * abs(sin(stride)) * 1.4;
	float lean = lift * 0.22 * air;
	float c = cos(lean), s = sin(lean);
	p = vec2(c * p.x + s * (p.y - 9.0), -s * p.x + c * (p.y - 9.0) + 9.0);
	p.y -= bounce;
	float wag = sin(seconds * 9.0) * 1.4;
	leg(d, id, p, vec2(-6.0, 8.0), stride + 0.7, vec2(-13.0, 4.0), FAR);
	leg(d, id, p, vec2(6.0, 8.5), stride + 3.8, vec2(13.0, 7.0), FAR);
	add(d, id, limb(p, vec2(-8.0, 11.0), vec2(-16.0, 14.0 + wag * 0.5), 2.4, 4.2), FUR);
	add(d, id, limb(p, vec2(-16.0, 14.0 + wag * 0.5), vec2(-23.0, 20.0 + wag), 4.3, 3.0), FIRE);
	add(d, id, limb(p, vec2(-22.0, 19.0 + wag), vec2(-27.0, 26.0 + wag * 1.8), 2.6, 0.3), FIRE);
	add(d, id, limb(p, vec2(7.0, 14.0), vec2(-4.0, 16.0 + wag), 1.5, 1.0), SCARF);
	add(d, id, limb(p, vec2(-6.0, 10.5), vec2(6.0, 11.5), 4.7, 4.9), FUR);
	add(d, id, limb(p, vec2(-3.0, 7.6), vec2(7.0, 8.8), 1.6, 2.6), WHITE);
	leg(d, id, p, vec2(-6.0, 8.5), stride, vec2(-12.0, 2.5), FUR);
	leg(d, id, p, vec2(6.5, 8.5), stride + 3.1, vec2(14.0, 4.5), FUR);
	add(d, id, limb(p, vec2(10.0, 21.0), vec2(8.0, 28.0), 2.3, 0.3), FAR);
	add(d, id, limb(p, vec2(7.0, 13.0), vec2(11.0, 18.0), 3.6, 3.4), FUR);
	add(d, id, length((p - vec2(12.0, 18.5)) * vec2(0.95, 1.0)) - 5.6, FUR);
	add(d, id, limb(p, vec2(14.0, 17.0), vec2(21.0, 15.8), 2.9, 1.0), FUR);
	add(d, id, limb(p, vec2(13.0, 15.0), vec2(19.5, 14.9), 1.9, 0.5), WHITE);
	add(d, id, limb(p, vec2(13.5, 22.0), vec2(13.5, 30.0), 2.5, 0.3), FUR);
	add(d, id, limb(p, vec2(6.0, 13.6), vec2(13.0, 12.8), 1.7, 1.7), SCARF);
	add(d, id, box(p, vec2(15.0, 19.5), vec2(0.8, 1.4)), EYE);
	add(d, id, box(p, vec2(21.5, 16.4), vec2(0.9, 0.9)), EYE);
	return d;
}

void fragment() {
	float art = passed(look_art, at);
	float night = passed(look_night, at);
	vec2 p = (to_pixels(place, art) - at) * vec2(1.0, -1.0);
	vec2 drawn = (by_hand(place) - at) * vec2(1.0, -1.0);
	float grown = smoothstep(0.1, 0.9, art);
	int id;
	float d = mix(box(p, vec2(0.0, 12.0), vec2(13.0, 11.0)), fox(p, id), grown);

	// Step 1.
	float d_drawn = mix(box(drawn, vec2(0.0, 12.0), vec2(13.0, 11.0)), fox(drawn, id), grown);
	float stroke = pencil(d_drawn, 1.3, place);
	stroke = max(stroke, pencil(length(drawn - vec2(7.0, 15.0)) - 1.0, 1.4, place));
	stroke = max(stroke, pencil(limb(drawn, vec2(15.5, 12.0), vec2(20.0, 12.0), 0.0, 0.0), 0.9, place));
	vec4 sketch = vec4(mix(vec3(0.96, 0.9, 0.8), GRAPHITE, stroke), max(stroke, step(d_drawn, 0.0)));

	// Steps 2 and 3.
	fox(p, id);
	vec3 color = vec3(0.95, 0.47, 0.16);
	if (id == DARK) color = vec3(0.27, 0.13, 0.13);
	if (id == FAR) color = vec3(0.62, 0.25, 0.12);
	if (id == WHITE) color = vec3(1.0, 0.91, 0.78);
	if (id == SCARF) color = vec3(0.13, 0.66, 0.62);
	if (id == EYE) color = vec3(0.08, 0.05, 0.09);
	int other;
	if (id != EYE && fox(p + vec2(0.5, -2.6), other) > 0.0) color *= 0.72; // Shadow from below.
	bool rim = fox(p + vec2(0.8, 1.4), other) > 0.0;
	if (rim && id != EYE) color = mix(color * 1.25 + 0.05, color * 0.8 + vec3(0.3, 0.45, 0.62), night);
	color *= mix(1.0, rim ? 0.9 : 0.62, night);
	if (id == FIRE) {
		float heat = clamp((-p.x - 12.0) / 15.0 + 0.3 * sin(seconds * 21.0 + p.x), 0.0, 1.0);
		vec3 fire = mix(vec3(1.0, 0.45, 0.1), vec3(1.0, 0.86, 0.36), step(0.5, heat));
		color = mix(mix(color, fire, step(0.3, heat)), fire * 1.7, night);
	}
	float shape = step(d, 0.0);
	float edge = step(d, 1.0) - shape;
	vec4 pixel = vec4(mix(color, mix(vec3(0.17, 0.07, 0.1), vec3(0.02, 0.015, 0.05), night), edge), max(shape, edge));
	COLOR = mix(sketch, pixel, smoothstep(0.15, 0.7, art));
	COLOR.rgb += FLAME * 4.0 * art * (1.0 - art) * 0.35;
	COLOR.rgb = pow(COLOR.rgb, vec3(2.2)); // The game draws in linear light, so that lights can glow.
}

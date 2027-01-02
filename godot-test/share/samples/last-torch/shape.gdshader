shader_type spatial;
// Every mesh knows two shapes: its final one, and its piece of the grey box (CUSTOM0, normal in
// CUSTOM1). The change spreads from the fight like a wave. `wave_look` turns boxes into things, and
// `wave_night` turns the day into night.

global uniform float wave_look;
global uniform float wave_night;
global uniform vec3 wave_center;

uniform vec3 color : source_color = vec3(0.5);
uniform float grey = 0.5;
uniform float glow = 0.0;       // Glows as soon as it has colour.
uniform float glow_night = 0.0; // Glows only at night.
uniform bool ground = false;
uniform float shine = 0.0;

varying float look;
varying vec3 place;

float passed(float wave, vec2 at) {
	return smoothstep(0.0, 1.0, wave * 2.0 - min(distance(at, wave_center.xz), 16.0) / 16.0);
}

void vertex() {
	look = passed(wave_look, MODEL_MATRIX[3].xz);
	if (!ground) {
		VERTEX = mix(CUSTOM0.xyz, VERTEX, look);
		NORMAL = normalize(mix(CUSTOM1.xyz, NORMAL, look) + vec3(0.0, 0.0001, 0.0));
	}
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	float here = ground ? passed(wave_look, place.xz) : look;
	float night = passed(wave_night, place.xz);
	vec3 up = abs(INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz;
	// The thin lines of a test level, drawn on the sides that face each way.
	vec3 cell = abs(fract(place * (ground ? 0.5 : 2.0) - 0.5) - 0.5) / (fwidth(place) * (ground ? 0.5 : 2.0) + 0.0001);
	float line = 1.0 - min(min(cell.x + up.x * 9.0, cell.z + up.z * 9.0), ground ? 9.0 : cell.y + up.y * 9.0);
	vec3 box = vec3(grey) + vec3(0.13) * clamp(line, 0.0, 1.0);
	vec3 paint = color;
	if (ground) {
		float patchy = sin(place.x * 1.7 + sin(place.z * 1.1)) * sin(place.z * 1.9 + sin(place.x * 0.7));
		paint *= 0.9 + patchy * 0.16;
	}
	ALBEDO = mix(box, paint, here);
	ROUGHNESS = mix(0.9, 0.85 - shine * 0.7, here);
	METALLIC = shine * 0.4 * here;
	RIM = 0.35 * here * (1.0 - shine);
	RIM_TINT = 0.4;
	float front = 4.0 * here * (1.0 - here) + (ground ? 2.0 : 1.2) * night * (1.0 - night);
	EMISSION = color * (glow * here + glow_night * night) + vec3(1.0, 0.45, 0.12) * front * (ground ? 0.5 : 0.1);
}

shader_type spatial;
render_mode unshaded;
#include "light.gdshaderinc"
// Fire behind the window of a machine. UV is the place from the middle of the big window.
uniform float anger = 0.0;

void fragment() {
	float fire = noise3(vec3(UV * 3.0 + vec2(0.0, -TIME * 1.1), TIME * 0.5)) * 0.6 + noise3(vec3(UV * 8.0 + vec2(0.0, -TIME * 2.0), TIME)) * 0.4;
	float middle = exp(-dot(UV, UV) * 2.2);
	vec3 color = mix(vec3(0.9, 0.07, 0.01), vec3(1.0, 0.50, 0.10), clamp(fire * 1.1 + middle * 0.6 - 0.25, 0.0, 1.0));
	ALBEDO = color * (1.2 + 3.2 * fire * fire + 3.5 * middle) * (1.0 + anger * 1.5);
}

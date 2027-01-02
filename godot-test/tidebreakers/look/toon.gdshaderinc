// Light as in a drawing: flat steps with a clean edge. Shade gets another colour, not only less light.
uniform sampler2D paint : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform vec3 air : source_color = vec3(0.92, 0.94, 1.0); // The light that is everywhere.
uniform float dim = 1.0; // How bright the shade is.
uniform float most = 1.0;
uniform float receive = 1.0; // How much shadows of other things show.

varying vec3 base;
varying vec3 dark;
varying float ease;

// Strong colours get deeper and warmer in the shade, and pale ones get cooler.
vec3 shaded(vec3 c) {
	float high = max(max(c.r, c.g), max(c.b, 0.001));
	float low = min(min(c.r, c.g), c.b);
	float strong = clamp((high - low) / high, 0.0, 1.0);
	float warm = step(c.b, c.r);
	vec3 pure = pow(c / high, vec3(mix(0.22, 0.75, warm)));
	vec3 tint = mix(vec3(0.52, 0.54, 0.70), vec3(0.74, 0.52, 0.56), smoothstep(0.15, 0.55, strong) * warm);
	return c * mix(vec3(1.0), pure, strong) * tint;
}

// Each light paints over the shade, so many lights together never make a colour brighter than it was
// painted, and a coloured light changes it only a little.
vec3 drawn(vec3 normal, vec3 to_light, float through, vec3 color, vec3 before) {
	normal /= max(length(normal), 0.001);
	float x = dot(normal, to_light) * 0.5 + 0.5 + ease;
	float w = max(fwidth(x), 0.006);
	// Most of the edge is crisp, as in a drawing, and a part is soft, so that folds look round.
	float lit = mix(smoothstep(0.34, 0.74, x), smoothstep(0.53 - w, 0.53 + w, x), 0.55) * mix(1.0, smoothstep(0.20, 0.75, through), receive);
	float high = max(max(color.r, color.g), max(color.b, 0.001));
	vec3 tint = mix(vec3(1.0), color / high, 0.10);
	// Where light turns into shade, a thin strip of stronger colour, as a brush leaves it.
	float strip = smoothstep(0.495 - w, 0.495 + w, x) * (1.0 - lit) * clamp(high / PI * 1.6, 0.0, 1.0);
	before += dark * air * dim * vec3(0.30, 0.10, 0.06) * strip;
	vec3 after = max(base * most * tint - dark * air * dim, vec3(0.0));
	return mix(before, after, lit * clamp(high / PI * 1.6, 0.0, 1.0));
}

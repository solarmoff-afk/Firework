// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#version 150

in vec2 v_local_pos;
out vec4 fragColor;

uniform vec2 u_rect_size;
uniform vec4 u_rounding;

uniform vec4 u_color;
uniform vec4 u_composite_1;
uniform vec2 u_center;
uniform float u_max_radius;
uniform vec2 u_resolution_scale;
uniform vec2 u_noise_scale;
uniform float u_noise_phase;
uniform vec2 u_circle1;
uniform vec2 u_circle2;
uniform vec2 u_circle3;
uniform vec2 u_rotation1;
uniform vec2 u_rotation2;
uniform vec2 u_rotation3;

const float PI = 3.1415926535897932384626;
const vec2 TURBULENCE_SCALE = vec2(0.8);

float triangle_noise(vec2 n) {
    n = fract(n * vec2(5.3987, 5.4421));
    n += dot(n.yx, n.xy + vec2(21.5351, 14.3137));
    float xy = n.x * n.y;
    return fract(xy * 95.4307) + fract(xy * 75.04961) - 1.0;
}

float threshold(float v, float l, float h) {
    return step(l, v) * (1.0 - step(h, v));
}

mat2 rotate2d(vec2 rad) {
    return mat2(rad.x, -rad.y, rad.y, rad.x);
}

float soft_circle(vec2 uv, vec2 xy, float radius, float blur) {
    float blur_half = blur * 0.5;
    float d = distance(uv, xy);
    return 1.0 - smoothstep(1.0 - blur_half, 1.0 + blur_half, d / max(radius, 0.0001));
}

float soft_ring(vec2 uv, vec2 xy, float radius, float thickness, float blur) {
    float circle_outer = soft_circle(uv, xy, radius + thickness, blur);
    float circle_inner = soft_circle(uv, xy, max(radius - thickness, 0.0), blur);
    return clamp(circle_outer - circle_inner, 0.0, 1.0);
}

float circle_grid(vec2 resolution, vec2 p, vec2 xy, vec2 rotation, float cell_diameter) {
    p = rotate2d(rotation) * (xy - p) + xy;
    p = mod(p, cell_diameter) / resolution;
    float cell_uv = cell_diameter / resolution.y * 0.5;
    float r = 0.65 * cell_uv;
    return soft_circle(p, vec2(cell_uv), r, r * 50.0);
}

float sparkle_fn(vec2 uv, float t) {
    float n = triangle_noise(uv);
    float s = threshold(n, 0.0, 0.05);
    s += threshold(n + sin(PI * (t + 0.35)), 0.1, 0.15);
    s += threshold(n + sin(PI * (t + 0.7)), 0.2, 0.25);
    s += threshold(n + sin(PI * (t + 1.05)), 0.3, 0.35);
    return clamp(s, 0.0, 1.0) * 0.55;
}

float turbulence_fn(vec2 uv) {
    vec2 uv_scale = uv * TURBULENCE_SCALE;
    float g1 = circle_grid(TURBULENCE_SCALE, uv_scale, u_circle1, u_rotation1, 0.17);
    float g2 = circle_grid(TURBULENCE_SCALE, uv_scale, u_circle2, u_rotation2, 0.2);
    float g3 = circle_grid(TURBULENCE_SCALE, uv_scale, u_circle3, u_rotation3, 0.275);
    float v = (g1 * g1 + g2 - g3) * 0.5;
    return clamp(0.45 + 0.8 * v, 0.0, 1.0);
}

float sd_rounded_box(vec2 p, vec2 size, vec4 radius) {
    vec2 half_size = size * 0.5;
    vec2 q = p - half_size;
    float r = (q.x > 0.0)
        ? ((q.y > 0.0) ? radius.z : radius.y)
        : ((q.y > 0.0) ? radius.w : radius.x);
    r = min(r, min(half_size.x, half_size.y));
    vec2 d = abs(q) - half_size + vec2(r);
    return min(max(d.x, d.y), 0.0) + length(max(d, 0.0)) - r;
}

void main() {
    float u_alpha = u_composite_1.x;
    float u_sparkle_alpha = u_composite_1.y;
    float u_blur = u_composite_1.z;
    float u_radius_scale = u_composite_1.w;

    vec2 p = v_local_pos;
    vec2 uv = p * u_resolution_scale;
    vec2 density_uv = uv - mod(p, u_noise_scale);
    float radius = u_max_radius * u_radius_scale;
    float turb = turbulence_fn(uv);
    float ring = soft_ring(p, u_center, radius, 0.05 * u_max_radius, u_blur);
    float sp = sparkle_fn(density_uv, u_noise_phase) * ring * turb * u_sparkle_alpha;
    float wave_alpha = soft_circle(p, u_center, radius, u_blur) * u_alpha * u_color.a;
    vec4 wave_color = vec4(u_color.rgb * wave_alpha, wave_alpha);

    float box_mask = 1.0 - smoothstep(-0.75, 0.75, sd_rounded_box(p, u_rect_size, u_rounding));
    fragColor = mix(wave_color, vec4(1.0), sp) * box_mask;
}


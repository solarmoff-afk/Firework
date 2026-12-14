// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

struct Uniforms {
    v0: vec4<f32>,
    v1: vec4<f32>,
    v2: vec4<f32>,
    v3: vec4<f32>,
    v4: vec4<f32>,
    v5: vec4<f32>,
    v6: vec4<f32>,
    v7: vec4<f32>,
    v8: vec4<f32>,
    v9: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    let unit = vec2<f32>(f32((vid >> 1u) & 1u), f32(vid & 1u));
    let x = mix(u.v0.x, u.v0.z, unit.x);
    let y = mix(u.v0.y, u.v0.w, unit.y);
    var out: VsOut;
    out.pos = vec4<f32>(x, y, 0.0, 1.0);
    out.local_pos = unit * u.v1.xy;
    return out;
}

const PI: f32 = 3.1415926535897932384626;
const TURBULENCE_SCALE: vec2<f32> = vec2<f32>(0.8, 0.8);

fn glsl_mod(x: vec2<f32>, y: vec2<f32>) -> vec2<f32> {
    return x - y * floor(x / y);
}

fn triangle_noise(n_in: vec2<f32>) -> f32 {
    var n = fract(n_in * vec2<f32>(5.3987, 5.4421));
    n += dot(n.yx, n.xy + vec2<f32>(21.5351, 14.3137));
    let xy = n.x * n.y;
    return fract(xy * 95.4307) + fract(xy * 75.04961) - 1.0;
}

fn threshold(v: f32, l: f32, h: f32) -> f32 {
    return step(l, v) * (1.0 - step(h, v));
}

fn rotate2d(rad: vec2<f32>) -> mat2x2<f32> {
    return mat2x2<f32>(rad.x, -rad.y, rad.y, rad.x);
}

fn soft_circle(uv: vec2<f32>, xy: vec2<f32>, radius: f32, blur: f32) -> f32 {
    let blur_half = blur * 0.5;
    let d = distance(uv, xy);
    return 1.0 - smoothstep(1.0 - blur_half, 1.0 + blur_half, d / max(radius, 0.0001));
}

fn soft_ring(uv: vec2<f32>, xy: vec2<f32>, radius: f32, thickness: f32, blur: f32) -> f32 {
    let circle_outer = soft_circle(uv, xy, radius + thickness, blur);
    let circle_inner = soft_circle(uv, xy, max(radius - thickness, 0.0), blur);
    return clamp(circle_outer - circle_inner, 0.0, 1.0);
}

fn circle_grid(
    resolution: vec2<f32>,
    p_in: vec2<f32>,
    xy: vec2<f32>,
    rotation: vec2<f32>,
    cell_diameter: f32,
) -> f32 {
    var p = rotate2d(rotation) * (xy - p_in) + xy;
    p = glsl_mod(p, vec2<f32>(cell_diameter, cell_diameter)) / resolution;
    let cell_uv = cell_diameter / resolution.y * 0.5;
    let r = 0.65 * cell_uv;
    return soft_circle(p, vec2<f32>(cell_uv, cell_uv), r, r * 50.0);
}

fn sparkle_fn(uv: vec2<f32>, t: f32) -> f32 {
    let n = triangle_noise(uv);
    var s = threshold(n, 0.0, 0.05);
    s += threshold(n + sin(PI * (t + 0.35)), 0.1, 0.15);
    s += threshold(n + sin(PI * (t + 0.7)), 0.2, 0.25);
    s += threshold(n + sin(PI * (t + 1.05)), 0.3, 0.35);
    return clamp(s, 0.0, 1.0) * 0.55;
}

fn turbulence_fn(uv: vec2<f32>) -> f32 {
    let uv_scale = uv * TURBULENCE_SCALE;
    let g1 = circle_grid(TURBULENCE_SCALE, uv_scale, u.v6.zw, u.v8.xy, 0.17);
    let g2 = circle_grid(TURBULENCE_SCALE, uv_scale, u.v7.xy, u.v8.zw, 0.2);
    let g3 = circle_grid(TURBULENCE_SCALE, uv_scale, u.v7.zw, u.v9.xy, 0.275);
    let v = (g1 * g1 + g2 - g3) * 0.5;
    return clamp(0.45 + 0.8 * v, 0.0, 1.0);
}

fn sd_rounded_box(p: vec2<f32>, size: vec2<f32>, radius: vec4<f32>) -> f32 {
    let half_size = size * 0.5;
    let q = p - half_size;
    let r_top_bottom_right = select(radius.y, radius.z, q.y > 0.0);
    let r_top_bottom_left = select(radius.x, radius.w, q.y > 0.0);
    var r = select(r_top_bottom_left, r_top_bottom_right, q.x > 0.0);
    r = min(r, min(half_size.x, half_size.y));
    let d = abs(q) - half_size + vec2<f32>(r, r);
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0, 0.0))) - r;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let rect_size = u.v1.xy;
    let center = u.v1.zw;
    let rounding = u.v2;
    let u_color = u.v3;
    let u_alpha = u.v4.x;
    let u_sparkle_alpha = u.v4.y;
    let u_blur = u.v4.z;
    let u_radius_scale = u.v4.w;
    let u_max_radius = u.v5.x;
    let u_noise_phase = u.v5.y;
    let u_resolution_scale = u.v5.zw;
    let u_noise_scale = u.v6.xy;

    let p = in.local_pos;
    let uv = p * u_resolution_scale;
    let density_uv = uv - glsl_mod(p, u_noise_scale);
    let radius = u_max_radius * u_radius_scale;
    let turb = turbulence_fn(uv);
    let ring = soft_ring(p, center, radius, 0.05 * u_max_radius, u_blur);
    let sp = sparkle_fn(density_uv, u_noise_phase) * ring * turb * u_sparkle_alpha;
    let wave_alpha = soft_circle(p, center, radius, u_blur) * u_alpha * u_color.a;
    let wave_color = vec4<f32>(u_color.rgb * wave_alpha, wave_alpha);

    let box_mask = 1.0 - smoothstep(-0.75, 0.75, sd_rounded_box(p, rect_size, rounding));
    return mix(wave_color, vec4<f32>(1.0, 1.0, 1.0, 1.0), sp) * box_mask;
}


// Soft summer clouds, drawn on a dome around the garden.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> sun: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let d = dot(q, q.yx + 33.33);
    return fract((q.x + q.y + 2.0 * d) * (q.x + d) * 7.13);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y);
}

fn fbm(p0: vec2<f32>) -> f32 {
    var p = p0;
    var sum = 0.0;
    var amp = 0.5;
    for (var i = 0; i < 6; i++) {
        sum += amp * noise(p);
        p = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * p + vec2<f32>(3.1, 1.7);
        amp *= 0.5;
    }
    return sum;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position.xyz - view.world_position.xyz);
    let up = max(dir.y, 0.001);
    // Project onto a flat cloud layer, softened towards the horizon.
    let p = dir.xz / (up + 0.16) * 1.15 + vec2<f32>(globals.time * 0.0035, 4.0);
    let density = fbm(p * 1.5) + 0.22 * fbm(p * 0.5 + vec2<f32>(9.0, 9.0)) - 0.10;
    let threshold = 1.0 - sun.w;
    let cover = smoothstep(threshold, threshold + 0.20, density);
    // A second sample towards the sun tells which side is lit.
    let towards = fbm((p + sun.xz * 0.16) * 1.5) + 0.22 * fbm(p * 0.5 + vec2<f32>(9.0, 9.0)) - 0.10;
    let lit = clamp(0.72 + (density - towards) * 2.2, 0.35, 1.0);
    let shade = mix(vec3<f32>(0.60, 0.68, 0.82), vec3<f32>(1.0, 0.975, 0.93), lit);
    let glow = pow(max(dot(dir, normalize(sun.xyz)), 0.0), 12.0) * 0.5;
    let fade = smoothstep(0.015, 0.16, dir.y);
    let brightness = 17500.0;
    return vec4<f32>(shade * (1.0 + glow) * brightness * view.exposure, cover * fade * 0.92);
}

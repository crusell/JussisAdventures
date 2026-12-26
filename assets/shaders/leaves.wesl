// The normal surface shader, except that leaves which would hide Jussi from
// the camera dissolve. Grass skips that part, because `discard` is not free.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Wind {
    visitor: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> wind: Wind;

// Fixed 4x4 pattern, so the dissolving edge looks soft.
fn dither(pixel: vec2<f32>) -> f32 {
    let p = vec2<u32>(pixel) % 4u;
    var pattern = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (pattern[p.y * 4u + p.x] + 0.5) / 16.0;
}

fn visible(p: vec3<f32>) -> f32 {
    let eye = view.world_position;
    let line = wind.visitor.xyz + vec3<f32>(0.0, 0.45, 0.0) - eye;
    let reach = length(line);
    let along = dot(p - eye, line / reach);
    let aside = length(p - eye - line / reach * along);
    // Everything in a tube from the camera to just in front of him goes.
    let tube = smoothstep(0.45, 0.75, aside);
    let behind = smoothstep(reach - 0.45, reach - 0.2, along);
    let lens = smoothstep(0.5, 0.9, distance(p, eye));
    return min(max(tube, behind), lens);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(SEE_THROUGH) {
    if visible(in.world_position.xyz) < dither(in.position.xy) {
        discard;
    }
}
    let input = pbr_input_from_standard_material(in, is_front);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(input, apply_pbr_lighting(input));
    return out;
}

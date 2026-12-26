// Wind for grass and leaves. The vertex colour's alpha says how far each
// vertex may move, in metres: 0 at the root, more at the tip.

import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip,
};
import bevy_render::globals::Globals;

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_view_bindings::globals,
};

// The shadow pass keeps the clock in a different slot than the main pass.
@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> globals: Globals;

struct Wind {
    visitor: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> wind: Wind;

fn sway(p: vec3<f32>, bend: f32) -> vec3<f32> {
    let t = globals.time;
    // Broad gusts travel across the garden, small flutter rides on top.
    let gust = 0.55 + 0.45 * sin(p.x * 0.22 + p.z * 0.13 - t * 1.1);
    let slow = sin(p.x * 0.7 + p.z * 0.45 - t * 1.7);
    let quick = sin(p.x * 5.1 + p.y * 3.0 + p.z * 4.3 + t * 4.6);
    let push = bend * gust * (0.55 + 0.45 * slow + 0.22 * quick);
    var moved = p + vec3<f32>(push * 0.85, -abs(push) * 0.25, push * 0.4);

    // Grass leans away from Jussi's paws.
    let away = moved.xz - wind.visitor.xz;
    let d = length(away);
    let close = 1.0 - smoothstep(wind.visitor.w * 0.35, max(wind.visitor.w, 0.001), d);
    let near_ground = 1.0 - smoothstep(0.25, 0.6, abs(p.y - wind.visitor.y));
    let press = close * near_ground * min(bend * 4.0, 1.0);
    moved.x += away.x / max(d, 0.05) * press * 0.10;
    moved.z += away.y / max(d, 0.05) * press * 0.10;
    moved.y -= press * 0.06;
    return moved;
}

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let i = vertex_in.instance_index;
    let v = decompress_vertex(vertex_in, i);
    let world_from_local = mesh_functions::get_world_from_local(i);
    var world = mesh_functions::mesh_position_local_to_world(
        world_from_local, vec4<f32>(v.position, 1.0));
@if(VERTEX_COLORS)
    world = vec4<f32>(sway(world.xyz, v.color.a), 1.0);

    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
@if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(!PREPASS_PIPELINE && VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, i);
@if(VERTEX_UVS_A)
    out.uv = v.uv;
@if(VERTEX_COLORS)
    out.color = vec4<f32>(v.color.rgb, 1.0);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = i;
    return out;
}

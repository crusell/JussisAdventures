// One shell of fur. uv.xy and uv_b.x tell where on the resting body the hair
// is rooted, so the coat never swims when the animal moves. uv_b.y is the
// height of this shell: 0 at the skin, 1 at the tip of the longest hair.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Fur {
    hairs: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> fur: Fur;

fn hash3(p: vec3<f32>) -> vec3<f32> {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x = vec3<f32>(1.0, 0.0, 0.0);
    let y = vec3<f32>(0.0, 1.0, 0.0);
    let z = vec3<f32>(0.0, 0.0, 1.0);
    return mix(
        mix(mix(hash3(i).x, hash3(i + x).x, u.x), mix(hash3(i + y).x, hash3(i + x + y).x, u.x), u.y),
        mix(mix(hash3(i + z).x, hash3(i + x + z).x, u.x), mix(hash3(i + y + z).x, hash3(i + x + y + z).x, u.x), u.y),
        u.z);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var input = pbr_input_from_standard_material(in, is_front);
@if(VERTEX_UVS_B) {
    let height = in.uv_b.y;
    let place = vec3<f32>(in.uv, in.uv_b.x) * fur.hairs.x + 400.0;
    let random = hash3(floor(place));
    let offset = fract(place) - 0.5 - (random - 0.5) * 0.4;
    let tall = 0.45 + 0.55 * random.x;
    // Hairs taper towards the tip.
    let radius = 0.74 * sqrt(max(1.0 - height / tall, 0.0));
    let blur = max(length(fwidth(place)), 0.02);
    let hair = clamp((radius - length(offset)) / blur + 0.5, 0.0, 1.0);
    // Too far away to see single hairs: use how much they cover on average.
    let average = pow(max(1.0 - height, 0.0), 0.8) * 0.92;
    let far = smoothstep(0.6, 1.6, blur);
    let cover = mix(hair, average, far);
    if cover < 0.03 {
        discard;
    }
    // Locks: hair lies in streaks from nose to tail, seen from any distance.
    let lock = noise(vec3<f32>(in.uv, in.uv_b.x) * vec3<f32>(170.0, 170.0, 46.0) + 40.0);
    let tone = mix(0.76 + 0.48 * random.y, 1.0, far) * (0.80 + 0.40 * lock);
    input.material.base_color = vec4<f32>(input.material.base_color.rgb * tone, cover);
}
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(input, apply_pbr_lighting(input));
    out.color.a = input.material.base_color.a;
    return out;
}

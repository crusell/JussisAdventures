//! TEMPORARY stand-in Boxer, generated in code.
//!
//! This is not a portrait of Jussi. It is a neutral, breed-typical fawn dog
//! that lets us build the game until his photographs have been supplied. Do not
//! add personal markings here; the real model replaces this file's mesh and
//! can keep the same bone names.

use crate::{
    core::math::fbm,
    player::Jussi,
    rendering::{
        mesh_builder::{MeshBuilder, rgb},
        sdf::{round_cone, smooth_union, surface_nets},
        textures,
    },
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{
        Indices, PrimitiveTopology, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Bone {
    Pelvis,
    Spine,
    Chest,
    Neck,
    Head,
    Jaw,
    EarL,
    EarR,
    Tail1,
    Tail2,
    Tail3,
    /// Upper, lower and paw bone for each leg follow in [`LEGS`] order.
    LegStart,
}

pub const BONES: usize = Bone::LegStart as usize + 12;

/// Joint positions of one leg in the resting pose (left side is -x).
#[derive(Clone, Copy)]
pub struct Leg {
    pub top: Vec3,
    pub knee: Vec3,
    pub ankle: Vec3,
    pub paw: Vec3,
    pub front: bool,
}

/// Front left, front right, hind left, hind right.
pub const LEGS: [Leg; 4] = [
    leg(-1.0, true),
    leg(1.0, true),
    leg(-1.0, false),
    leg(1.0, false),
];

const fn leg(s: f32, front: bool) -> Leg {
    if front {
        Leg {
            top: Vec3::new(s * 0.095, 0.455, -0.205),
            knee: Vec3::new(s * 0.112, 0.315, -0.155),
            ankle: Vec3::new(s * 0.112, 0.105, -0.185),
            paw: Vec3::new(s * 0.112, 0.032, -0.215),
            front,
        }
    } else {
        Leg {
            top: Vec3::new(s * 0.080, 0.460, 0.235),
            knee: Vec3::new(s * 0.112, 0.300, 0.150),
            ankle: Vec3::new(s * 0.108, 0.150, 0.300),
            paw: Vec3::new(s * 0.108, 0.030, 0.255),
            front,
        }
    }
}

pub fn leg_bone(leg: usize, part: usize) -> usize {
    Bone::LegStart as usize + leg * 3 + part
}

/// Resting position and parent of every bone.
pub fn bind_pose() -> [(Vec3, Option<usize>); BONES] {
    use Bone::*;
    let mut b = [(Vec3::ZERO, None); BONES];
    b[Pelvis as usize] = (Vec3::new(0.0, 0.49, 0.22), None);
    b[Spine as usize] = (Vec3::new(0.0, 0.51, 0.04), Some(Pelvis as usize));
    b[Chest as usize] = (Vec3::new(0.0, 0.50, -0.12), Some(Spine as usize));
    b[Neck as usize] = (Vec3::new(0.0, 0.565, -0.25), Some(Chest as usize));
    b[Head as usize] = (Vec3::new(0.0, 0.725, -0.365), Some(Neck as usize));
    b[Jaw as usize] = (Vec3::new(0.0, 0.695, -0.415), Some(Head as usize));
    b[EarL as usize] = (
        enlarge(Vec3::new(-0.058, 0.830, -0.366)),
        Some(Head as usize),
    );
    b[EarR as usize] = (
        enlarge(Vec3::new(0.058, 0.830, -0.366)),
        Some(Head as usize),
    );
    b[Tail1 as usize] = (Vec3::new(0.0, 0.535, 0.325), Some(Pelvis as usize));
    b[Tail2 as usize] = (Vec3::new(0.0, 0.585, 0.415), Some(Tail1 as usize));
    b[Tail3 as usize] = (Vec3::new(0.0, 0.655, 0.485), Some(Tail2 as usize));
    for (i, l) in LEGS.iter().enumerate() {
        let parent = if l.front { Chest } else { Pelvis } as usize;
        b[leg_bone(i, 0)] = (l.top, Some(parent));
        b[leg_bone(i, 1)] = (l.knee, Some(leg_bone(i, 0)));
        b[leg_bone(i, 2)] = (l.ankle, Some(leg_bone(i, 1)));
    }
    b
}

/// One soft shape in the body, tied to a bone and a coat colour.
struct Part {
    a: Vec3,
    b: Vec3,
    ra: f32,
    rb: f32,
    bone: usize,
    color: Vec3,
    blend: f32,
}

/// The head is a touch larger than life, as in an animated film.
const HEAD: f32 = 1.13;

fn enlarge(p: Vec3) -> Vec3 {
    let pivot = Vec3::new(0.0, 0.725, -0.365);
    pivot + (p - pivot) * HEAD
}

fn parts() -> Vec<Part> {
    use Bone::*;
    let fawn = rgb(176, 126, 82);
    let light = rgb(212, 176, 134);
    let deep = rgb(150, 100, 62);
    let mask = rgb(50, 41, 38);
    let mut v = Vec::new();
    let mut add = |a: [f32; 3], b: [f32; 3], ra, rb, bone: usize, color, blend| {
        v.push(Part {
            a: a.into(),
            b: b.into(),
            ra,
            rb,
            bone,
            color,
            blend,
        });
    };
    // Trunk: deep chest, tucked-up waist, strong hindquarters.
    add(
        [0.0, 0.470, -0.175],
        [0.0, 0.490, -0.03],
        0.142,
        0.138,
        Chest as usize,
        fawn,
        0.09,
    );
    add(
        [0.0, 0.415, -0.170],
        [0.0, 0.430, -0.02],
        0.108,
        0.098,
        Chest as usize,
        light,
        0.08,
    );
    add(
        [0.0, 0.500, -0.02],
        [0.0, 0.515, 0.12],
        0.128,
        0.108,
        Spine as usize,
        fawn,
        0.09,
    );
    add(
        [0.0, 0.510, 0.14],
        [0.0, 0.500, 0.265],
        0.108,
        0.100,
        Pelvis as usize,
        fawn,
        0.09,
    );
    // Forechest, neck with a proud arch.
    add(
        [0.0, 0.480, -0.265],
        [0.0, 0.460, -0.25],
        0.085,
        0.09,
        Chest as usize,
        light,
        0.07,
    );
    add(
        [0.0, 0.560, -0.225],
        [0.0, 0.700, -0.345],
        0.104,
        0.078,
        Neck as usize,
        fawn,
        0.07,
    );
    // Head: rounded skull, clear stop, short square muzzle, soft cheeks.
    let mut head = |a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, bone: Bone, color, blend: f32| {
        let (a, b) = (enlarge(a.into()), enlarge(b.into()));
        add(
            a.into(),
            b.into(),
            ra * HEAD,
            rb * HEAD,
            bone as usize,
            color,
            blend * HEAD,
        );
    };
    head(
        [0.0, 0.770, -0.372],
        [0.0, 0.772, -0.408],
        0.079,
        0.075,
        Head,
        fawn,
        0.04,
    );
    for s in [-1.0, 1.0] {
        head(
            [s * 0.038, 0.735, -0.395],
            [s * 0.043, 0.727, -0.424],
            0.050,
            0.044,
            Head,
            fawn,
            0.035,
        );
        // Brows, always a little worried.
        head(
            [s * 0.022, 0.820, -0.450],
            [s * 0.046, 0.812, -0.440],
            0.015,
            0.014,
            Head,
            deep,
            0.022,
        );
        // Flews: the hanging upper lips that make a Boxer a Boxer.
        head(
            [s * 0.030, 0.716, -0.455],
            [s * 0.034, 0.700, -0.492],
            0.038,
            0.036,
            Head,
            mask,
            0.018,
        );
    }
    head(
        [0.0, 0.738, -0.450],
        [0.0, 0.742, -0.500],
        0.046,
        0.044,
        Head,
        mask,
        0.026,
    );
    // The strong chin reaches past the upper lip.
    head(
        [0.0, 0.684, -0.425],
        [0.0, 0.664, -0.507],
        0.034,
        0.030,
        Jaw,
        mask,
        0.010,
    );
    // Legs.
    for (i, l) in LEGS.iter().enumerate() {
        let s = l.top.x.signum();
        let (u, k, p) = (leg_bone(i, 0), leg_bone(i, 1), leg_bone(i, 2));
        if l.front {
            add(
                [s * 0.082, 0.470, -0.190],
                l.knee.into(),
                0.076,
                0.047,
                u,
                fawn,
                0.06,
            );
            add(l.knee.into(), l.ankle.into(), 0.045, 0.031, k, fawn, 0.02);
            add(
                l.ankle.into(),
                [l.paw.x, 0.040, l.paw.z + 0.012],
                0.030,
                0.030,
                p,
                fawn,
                0.02,
            );
        } else {
            add(
                [s * 0.072, 0.465, 0.225],
                [s * 0.106, 0.335, 0.170],
                0.094,
                0.066,
                u,
                fawn,
                0.06,
            );
            add(l.knee.into(), l.ankle.into(), 0.054, 0.028, k, fawn, 0.03);
            add(
                l.ankle.into(),
                [l.paw.x, 0.040, l.paw.z + 0.012],
                0.027,
                0.029,
                p,
                fawn,
                0.02,
            );
        }
        add(
            [l.paw.x, 0.031, l.paw.z + 0.008],
            [l.paw.x, 0.028, l.paw.z - 0.030],
            0.034,
            0.030,
            p,
            deep,
            0.015,
        );
        for t in [-1.0, 0.0, 1.0] {
            add(
                [l.paw.x + t * 0.019, 0.024, l.paw.z - 0.030],
                [l.paw.x + t * 0.021, 0.018, l.paw.z - 0.052],
                0.0165,
                0.0145,
                p,
                deep,
                0.006,
            );
        }
    }
    // Tail.
    add(
        [0.0, 0.530, 0.310],
        [0.0, 0.585, 0.415],
        0.034,
        0.024,
        Tail1 as usize,
        fawn,
        0.03,
    );
    add(
        [0.0, 0.585, 0.415],
        [0.0, 0.655, 0.485],
        0.023,
        0.018,
        Tail2 as usize,
        fawn,
        0.02,
    );
    add(
        [0.0, 0.655, 0.485],
        [0.0, 0.730, 0.520],
        0.018,
        0.011,
        Tail3 as usize,
        deep,
        0.02,
    );
    v
}

fn body_distance(parts: &[Part], p: Vec3) -> f32 {
    let mut d = f32::MAX;
    for q in parts {
        let e = round_cone(p, q.a, q.b, q.ra, q.rb);
        // Far away parts cannot change the result; skipping them is quick.
        if e < d + q.blend {
            d = if d == f32::MAX {
                e
            } else {
                smooth_union(d, e, q.blend)
            };
        }
    }
    d
}

/// Walks from `from` along `dir` until it meets the skin.
fn skin_point(parts: &[Part], from: Vec3, dir: Vec3) -> Vec3 {
    let mut p = from;
    for _ in 0..80 {
        p += dir * body_distance(parts, p) * 0.8;
    }
    p
}

const EYE_RADIUS: f32 = 0.0215;

/// Where an eye looks, and where its centre sits: mostly inside the skull.
fn eye(parts: &[Part], s: f32) -> (Vec3, Vec3) {
    let look = Vec3::new(s * 0.36, 0.04, -1.0).normalize();
    let aim = enlarge(Vec3::new(s * 0.0405, 0.784, -0.40));
    let skin = skin_point(parts, aim + Vec3::NEG_Z * 0.25, Vec3::Z);
    (skin - look * EYE_RADIUS * 0.50, look)
}

fn body_mesh(parts: &[Part]) -> Mesh {
    let eyes = [eye(parts, -1.0).0, eye(parts, 1.0).0];
    let s = surface_nets(
        Vec3::new(-0.24, -0.02, -0.66),
        Vec3::new(0.24, 0.94, 0.56),
        0.0098,
        |p| body_distance(parts, p),
    );

    let count = s.positions.len();
    let (mut colors, mut uvs) = (Vec::with_capacity(count), Vec::with_capacity(count));
    let (mut joints, mut weights) = (Vec::with_capacity(count), Vec::with_capacity(count));
    for (p, n) in s.positions.iter().zip(&s.normals) {
        let mut color = Vec3::ZERO;
        let mut sum = 0.0;
        let mut by_bone = [0.0f32; BONES];
        for q in parts {
            let d = round_cone(*p, q.a, q.b, q.ra, q.rb).max(0.0);
            let w = (-d * 90.0).exp();
            color += q.color * w;
            sum += w;
            let soft = (-d * 55.0).exp();
            by_bone[q.bone] = by_bone[q.bone].max(soft);
        }
        color /= sum;
        // Darker along the back, paler underneath, never quite even.
        let soft = fbm(*p * 9.0, 3);
        color *= 0.80 + 0.34 * soft - 0.10 * n.y;
        // Dark rims around the eyes.
        let rim = eyes.iter().map(|e| e.distance(*p)).fold(f32::MAX, f32::min);
        color = color.lerp(
            rgb(44, 34, 31),
            1.0 - crate::core::math::smoothstep(0.022, 0.034, rim),
        );
        colors.push([color.x, color.y, color.z, 1.0]);
        // Short hair lies from nose to tail; the texture is stretched that way.
        uvs.push([(p.y + p.x * 0.8) * 9.0, p.z * 3.0]);

        let mut order: Vec<usize> = (0..BONES).collect();
        order.sort_by(|a, b| by_bone[*b].total_cmp(&by_bone[*a]));
        let top = [order[0], order[1], order[2], order[3]];
        // Left and right legs must never pull on each other.
        let w = top.map(|i| by_bone[i].powi(3));
        let total: f32 = w.iter().sum();
        joints.push(top.map(|i| i as u16));
        weights.push(w.map(|x| x / total));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(joints),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
    .with_inserted_indices(Indices::U32(s.indices))
}

/// Folded, velvety ear. `s` is -1 for left, 1 for right.
fn ear_mesh(s: f32) -> Mesh {
    let mut m = MeshBuilder::default();
    let dark = rgb(92, 58, 38);
    m.blob(
        18,
        18,
        |d| {
            // Broad at the root, hanging forward and down to a rounded tip.
            let y = d.y;
            let w = 0.044 * (0.72 + 0.42 * y).max(0.1);
            let t = 0.5 - y * 0.5;
            let x = s * (0.006 + 0.042 * (t * 1.8).min(1.0)) + d.x * 0.0075;
            Vec3::new(x, 0.016 - t * 0.108 + d.x * s * 0.004, d.z * w - 0.022 * t)
        },
        |p, _| dark * (0.8 + 0.4 * fbm(p * 90.0, 2)),
    );
    m.build()
}

/// Marks the eyelids, which close when he blinks.
#[derive(Component)]
pub struct Eyelid {
    /// Centre of the eye, relative to the head bone.
    pub eye: Vec3,
    pub radius: f32,
}

#[derive(Component)]
pub struct Tongue;

/// The skeleton, in [`Bone`] order.
#[derive(Component)]
pub struct Skeleton(pub Vec<Entity>);

pub fn spawn_jussi(
    mut commands: Commands,
    jussi: Single<Entity, With<Jussi>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut poses: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let coat = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(textures::coat())),
        perceptual_roughness: 0.78,
        reflectance: 0.25,
        ..default()
    });
    let gloss = |c: Vec3, roughness: f32| StandardMaterial {
        base_color: Color::linear_rgb(c.x, c.y, c.z),
        perceptual_roughness: roughness,
        reflectance: 0.6,
        ..default()
    };
    let white = materials.add(gloss(rgb(168, 146, 128), 0.25));
    let iris = materials.add(StandardMaterial {
        reflectance: 0.2,
        ..gloss(rgb(70, 38, 20), 0.4)
    });
    let glint = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    });
    let pupil = materials.add(gloss(rgb(8, 6, 6), 0.25));
    let nose = materials.add(gloss(rgb(14, 12, 12), 0.55));
    let lid = materials.add(gloss(rgb(58, 42, 34), 1.0));
    let pink = materials.add(gloss(rgb(226, 118, 124), 0.38));

    let parts = parts();
    let bind = bind_pose();
    let bones: Vec<Entity> = bind
        .iter()
        .map(|(p, parent)| {
            let local = *p - parent.map_or(Vec3::ZERO, |i| bind[i].0);
            commands
                .spawn((Transform::from_translation(local), Visibility::default()))
                .id()
        })
        .collect();
    for (i, (_, parent)) in bind.iter().enumerate() {
        let parent = parent.map_or(*jussi, |p| bones[p]);
        commands.entity(parent).add_child(bones[i]);
    }

    let inverse: Vec<Mat4> = bind
        .iter()
        .map(|(p, _)| Mat4::from_translation(-*p))
        .collect();
    let skin = commands
        .spawn((
            Name::new("Temporary Boxer"),
            Mesh3d(meshes.add(body_mesh(&parts))),
            MeshMaterial3d(coat.clone()),
            SkinnedMesh {
                inverse_bindposes: poses.add(SkinnedMeshInverseBindposes::from(inverse)),
                joints: bones.clone(),
            },
            NoFrustumCulling,
        ))
        .id();
    commands.entity(*jussi).add_child(skin);

    let head = bind[Bone::Head as usize].0;
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(28, 18));
    commands
        .entity(bones[Bone::Head as usize])
        .with_children(|h| {
            for s in [-1.0f32, 1.0] {
                let (eye, look) = eye(&parts, s);
                let eye = eye - head;
                let r = EYE_RADIUS;
                let mut orb = |m: &Handle<StandardMaterial>, forward: f32, size: f32| {
                    h.spawn((
                        Mesh3d(ball.clone()),
                        MeshMaterial3d(m.clone()),
                        Transform::from_translation(eye + look * forward)
                            .with_scale(Vec3::splat(size)),
                    ));
                };
                orb(&white, 0.0, r);
                orb(&iris, r * 0.16, r * 0.95);
                orb(&pupil, r * 0.50, r * 0.68);
                // The spark of light that makes eyes look alive.
                h.spawn((
                    Mesh3d(ball.clone()),
                    MeshMaterial3d(glint.clone()),
                    Transform::from_translation(
                        eye + (look + Vec3::new(0.22, 0.34, 0.0)).normalize() * r * 1.08,
                    )
                    .with_scale(Vec3::splat(r * 0.13)),
                ));
                h.spawn((
                    Eyelid { eye, radius: r },
                    Mesh3d(ball.clone()),
                    MeshMaterial3d(lid.clone()),
                    Transform::from_translation(eye).with_scale(Vec3::splat(r)),
                ));
            }
            let mut n = MeshBuilder::default();
            n.blob(
                16,
                24,
                |d| {
                    // Broad leathery nose with two nostrils.
                    let nostril = (d - Vec3::new(d.x.signum() * 0.46, -0.05, -0.88)).length();
                    let dent = 1.0 - 0.30 * (1.0 - (nostril / 0.30).min(1.0)).powi(2);
                    d * Vec3::new(0.0300, 0.0205, 0.0185) * dent
                },
                |_, _| Vec3::ONE,
            );
            let tip = skin_point(&parts, enlarge(Vec3::new(0.0, 0.766, -0.70)), Vec3::Z);
            h.spawn((
                Mesh3d(meshes.add(n.build())),
                MeshMaterial3d(nose),
                Transform::from_translation(tip + Vec3::Z * 0.006 - head),
            ));
        });

    let jaw = bind[Bone::Jaw as usize].0;
    let mut t = MeshBuilder::default();
    t.blob(
        14,
        18,
        |d| {
            let p = d * Vec3::new(0.021, 0.0055, 0.058);
            // Curls down over the lower teeth.
            p - Vec3::Y * ((-p.z - 0.005).max(0.0) * 0.55)
        },
        |_, _| Vec3::ONE,
    );
    commands
        .entity(bones[Bone::Jaw as usize])
        .with_children(|j| {
            j.spawn((
                Tongue,
                Mesh3d(meshes.add(t.build())),
                MeshMaterial3d(pink),
                Transform::from_translation(enlarge(Vec3::new(0.0, 0.696, -0.478)) - jaw),
            ));
        });
    for (bone, s) in [(Bone::EarL, -1.0), (Bone::EarR, 1.0)] {
        commands.entity(bones[bone as usize]).with_children(|e| {
            e.spawn((
                Mesh3d(meshes.add(ear_mesh(s))),
                MeshMaterial3d(coat.clone()),
            ));
        });
    }
    commands
        .entity(*jussi)
        .insert((Skeleton(bones), super::animation::Motion::default()));
}

//! Stand-ins for the two Boxers, sculpted in code from the approved
//! turnarounds (see `ART_DIRECTION.md`).
//!
//! These are honest approximations of proportions and markings, not the final
//! characters. A real model replaces the meshes and can keep the bone names.

use super::sculpt::{Coat, Sculpture, body};
use crate::{
    core::{
        config::Tuning,
        math::{fbm, smoothstep},
    },
    player::Jussi,
    rendering::{
        GraphicsSettings,
        fur::{FurMaterial, fur_material},
        mesh_builder::{MeshBuilder, rgb},
    },
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    ecs::system::SystemParam,
    light::NotShadowCaster,
    mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dog {
    Jussi,
    Selma,
}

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
            top: Vec3::new(s * 0.080, 0.460, 0.270),
            knee: Vec3::new(s * 0.108, 0.315, 0.205),
            ankle: Vec3::new(s * 0.104, 0.160, 0.385),
            paw: Vec3::new(s * 0.104, 0.030, 0.362),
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
    b[Pelvis as usize] = (Vec3::new(0.0, 0.49, 0.25), None);
    b[Spine as usize] = (Vec3::new(0.0, 0.51, 0.04), Some(Pelvis as usize));
    b[Chest as usize] = (Vec3::new(0.0, 0.50, -0.12), Some(Spine as usize));
    b[Neck as usize] = (Vec3::new(0.0, 0.565, -0.25), Some(Chest as usize));
    b[Head as usize] = (Vec3::new(0.0, 0.725, -0.365), Some(Neck as usize));
    b[Jaw as usize] = (Vec3::new(0.0, 0.695, -0.415), Some(Head as usize));
    b[EarL as usize] = (
        enlarge(Vec3::new(-0.062, 0.834, -0.358)),
        Some(Head as usize),
    );
    b[EarR as usize] = (
        enlarge(Vec3::new(0.062, 0.834, -0.358)),
        Some(Head as usize),
    );
    b[Tail1 as usize] = (Vec3::new(0.0, 0.535, 0.345), Some(Pelvis as usize));
    b[Tail2 as usize] = (Vec3::new(0.0, 0.635, 0.466), Some(Tail1 as usize));
    b[Tail3 as usize] = (Vec3::new(0.0, 0.745, 0.490), Some(Tail2 as usize));
    for (i, l) in LEGS.iter().enumerate() {
        let parent = if l.front { Chest } else { Pelvis } as usize;
        b[leg_bone(i, 0)] = (l.top, Some(parent));
        b[leg_bone(i, 1)] = (l.knee, Some(leg_bone(i, 0)));
        b[leg_bone(i, 2)] = (l.ankle, Some(leg_bone(i, 1)));
    }
    b
}

/// The head is a touch larger than life, as in an animated film.
const HEAD: f32 = 1.18;
const HEAD_PIVOT: Vec3 = Vec3::new(0.0, 0.725, -0.365);

fn enlarge(p: Vec3) -> Vec3 {
    HEAD_PIVOT + (p - HEAD_PIVOT) * HEAD
}

fn sculpture(dog: Dog) -> Sculpture {
    use Bone::*;
    // Selma is built like Jussi, only lighter.
    let (build, jowl) = match dog {
        Dog::Jussi => (1.0, 1.0),
        Dog::Selma => (0.88, 0.45),
    };
    let mut s = Sculpture::default();
    let v = Vec3::new;
    let mut add = |bone: Bone, a: Vec3, b: Vec3, ra: f32, rb: f32, blend: f32| {
        let slim = Vec3::new(build, 1.0, 1.0);
        s.add(
            bone as usize,
            a * slim,
            b * slim,
            ra * build,
            rb * build,
            blend,
        );
    };
    // Trunk: deep chest, tucked-up waist, strong hindquarters.
    add(
        Chest,
        v(0.0, 0.452, -0.165),
        v(0.0, 0.466, -0.02),
        0.134,
        0.134,
        0.08,
    );
    add(
        Chest,
        v(0.0, 0.396, -0.160),
        v(0.0, 0.425, 0.01),
        0.098,
        0.094,
        0.08,
    );
    add(
        Spine,
        v(0.0, 0.495, 0.00),
        v(0.0, 0.512, 0.13),
        0.121,
        0.100,
        0.09,
    );
    add(
        Pelvis,
        v(0.0, 0.505, 0.17),
        v(0.0, 0.482, 0.285),
        0.102,
        0.096,
        0.09,
    );
    add(
        Chest,
        v(0.0, 0.480, -0.225),
        v(0.0, 0.425, -0.215),
        0.090,
        0.086,
        0.06,
    );
    // Thick neck that rises in one line from the withers to the skull.
    add(
        Neck,
        v(0.0, 0.545, -0.205),
        v(0.0, 0.715, -0.345),
        0.100,
        0.074,
        0.06,
    );
    add(
        Neck,
        v(0.0, 0.520, -0.10),
        v(0.0, 0.725, -0.295),
        0.056,
        0.064,
        0.07,
    );
    for x in [-1.0, 1.0] {
        // Shoulder blade, upper arm and the big muscles of the thigh.
        add(
            Chest,
            v(x * 0.074, 0.510, -0.130),
            v(x * 0.098, 0.420, -0.200),
            0.066,
            0.060,
            0.03,
        );
        add(
            Pelvis,
            v(x * 0.052, 0.488, 0.290),
            v(x * 0.070, 0.420, 0.300),
            0.074,
            0.072,
            0.03,
        );
    }
    for (i, l) in LEGS.iter().enumerate() {
        let x = l.top.x.signum();
        let (u, k, p) = (leg_bone(i, 0), leg_bone(i, 1), leg_bone(i, 2));
        let mut limb = |bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, blend: f32| {
            let r = 0.5 + 0.5 * build;
            s.add(bone, a, b, ra * r, rb * r, blend);
        };
        if l.front {
            limb(u, v(x * 0.092, 0.430, -0.190), l.knee, 0.064, 0.047, 0.035);
            limb(k, l.knee, l.ankle, 0.045, 0.031, 0.02);
            limb(
                k,
                l.knee + v(0.0, -0.02, -0.012),
                l.knee.lerp(l.ankle, 0.55),
                0.036,
                0.030,
                0.02,
            );
            // Wrist, then the slightly sloping pastern.
            limb(
                p,
                l.ankle + v(0.0, 0.004, -0.004),
                v(l.paw.x, 0.046, l.paw.z + 0.014),
                0.033,
                0.030,
                0.015,
            );
        } else {
            limb(
                u,
                v(x * 0.070, 0.455, 0.255),
                v(x * 0.100, 0.345, 0.225),
                0.094,
                0.068,
                0.05,
            );
            limb(k, l.knee, l.knee.lerp(l.ankle, 0.5), 0.060, 0.040, 0.03);
            limb(k, l.knee.lerp(l.ankle, 0.45), l.ankle, 0.042, 0.026, 0.02);
            // The point of the hock and the straight bone below it.
            limb(
                p,
                l.ankle + v(0.0, 0.006, 0.010),
                l.ankle,
                0.022,
                0.026,
                0.015,
            );
            limb(
                p,
                l.ankle,
                v(l.paw.x, 0.044, l.paw.z + 0.010),
                0.027,
                0.028,
                0.015,
            );
        }
        limb(
            p,
            l.paw + v(0.0, 0.002, 0.012),
            l.paw + v(0.0, 0.0, -0.026),
            0.032,
            0.030,
            0.014,
        );
        for t in TOES {
            let out = v(t, 0.0, -0.030 - (0.028 - t.abs()) * 0.45);
            limb(
                p,
                l.paw + out + v(0.0, -0.003, 0.004),
                l.paw + out + v(t * 0.10, -0.013, -0.018),
                0.0150,
                0.0128,
                0.0035,
            );
        }
    }
    // Head. Coordinates are before `enlarge`.
    let mut head = |bone: Bone, a: Vec3, b: Vec3, ra: f32, rb: f32, blend: f32| {
        s.add(
            bone as usize,
            enlarge(a),
            enlarge(b),
            ra * HEAD,
            rb * HEAD,
            blend * HEAD,
        );
    };
    head(
        Head,
        v(0.0, 0.768, -0.362),
        v(0.0, 0.775, -0.402),
        0.078,
        0.074,
        0.04,
    );
    let muzzle = if dog == Dog::Jussi { 1.0 } else { 0.90 };
    for x in [-1.0, 1.0] {
        // Flat, square top of the skull and full cheeks.
        head(
            Head,
            v(x * 0.026, 0.796, -0.372),
            v(x * 0.028, 0.793, -0.408),
            0.052,
            0.050,
            0.03,
        );
        head(
            Head,
            v(x * 0.043, 0.735, -0.385),
            v(x * 0.042, 0.728, -0.424),
            0.049,
            0.042,
            0.03,
        );
        // Brows, always a little worried.
        head(
            Head,
            v(x * 0.018, 0.822, -0.448),
            v(x * 0.046, 0.812, -0.438),
            0.0125,
            0.0125,
            0.018,
        );
        // Broad, short, padded muzzle.
        head(
            Head,
            v(x * 0.024 * muzzle, 0.738, -0.440),
            v(x * 0.025 * muzzle, 0.741, -0.506),
            0.038,
            0.034,
            0.018,
        );
        // Flews: the hanging upper lips that make a Boxer a Boxer.
        let drop = 0.052 * jowl;
        head(
            Head,
            v(x * 0.041 * muzzle, 0.722, -0.440),
            v(x * 0.045 * muzzle, 0.702 - drop, -0.448),
            0.030,
            0.021,
            0.018,
        );
        head(
            Head,
            v(x * 0.029 * muzzle, 0.722, -0.502),
            v(x * 0.037 * muzzle, 0.704 - drop * 0.8, -0.498),
            0.029,
            0.020,
            0.014,
        );
    }
    // The strong chin reaches past the upper lip.
    head(
        Jaw,
        v(0.0, 0.690, -0.425),
        v(0.0, 0.673, -0.505),
        0.033,
        0.021,
        0.006,
    );
    // Tail: a sickle that curls up and forward.
    let curve = CubicCardinalSpline::new(
        0.5,
        [
            v(0.0, 0.515, 0.315),
            v(0.0, 0.575, 0.418),
            v(0.0, 0.660, 0.480),
            v(0.0, 0.750, 0.494),
            v(0.0, 0.825, 0.455),
            v(0.0, 0.858, 0.375),
        ],
    )
    .to_curve()
    .expect("six points make a curve");
    let points: Vec<Vec3> = curve.iter_positions(20).collect();
    for (i, w) in points.windows(2).enumerate() {
        let radius = |i: usize| 0.034 - 0.024 * (i as f32 / 20.0).powf(0.75);
        let bone = [Tail1, Tail2, Tail3][(i / 7).min(2)];
        s.add(bone as usize, w[0], w[1], radius(i), radius(i + 1), 0.008);
    }
    s
}

/// Sideways position of the four toes on each paw.
const TOES: [f32; 4] = [-0.028, -0.0095, 0.0095, 0.028];

const EYE_RADIUS: f32 = 0.0180;

/// Where an eye looks, and where its centre sits: mostly inside the skull.
fn eye(s: &Sculpture, side: f32) -> (Vec3, Vec3) {
    let look = Vec3::new(side * 0.26, 0.02, -1.0).normalize();
    let aim = enlarge(Vec3::new(side * 0.0365, 0.783, -0.40));
    let skin = s.skin_point(aim + Vec3::NEG_Z * 0.25, Vec3::Z);
    (skin - look * EYE_RADIUS * 0.62, look)
}

/// 1 inside the interval, falling to 0 over `soft` outside it.
fn within(x: f32, a: f32, b: f32, soft: f32) -> f32 {
    smoothstep(a - soft, a, x) * (1.0 - smoothstep(b, b + soft, x))
}

/// The markings, one fact at a time, read from the turnarounds.
fn coat(dog: Dog, eyes: [Vec3; 2], p: Vec3, n: Vec3) -> Coat {
    let jussi = dog == Dog::Jussi;
    let noise = |f: f32| fbm(p * f, 3) - 0.5;
    let (fawn, back, pale, black, white) = if jussi {
        (
            rgb(134, 87, 55),
            rgb(82, 52, 36),
            rgb(172, 126, 86),
            rgb(68, 62, 61),
            rgb(238, 230, 220),
        )
    } else {
        (
            rgb(178, 128, 80),
            rgb(136, 92, 56),
            rgb(204, 166, 122),
            rgb(66, 58, 56),
            rgb(240, 232, 222),
        )
    };
    let mut hair = 0.0045;
    // Darker saddle, paler belly and inside of the legs, never quite even.
    let mut c = fawn.lerp(
        back,
        (smoothstep(0.25, 1.0, n.y) * 0.62 + noise(7.0) * 0.5).clamp(0.0, 1.0),
    );
    c = c.lerp(pale, (smoothstep(0.1, 0.9, -n.y) * 0.55).min(1.0));
    c *= 1.0 + noise(26.0) * 0.30;

    let q = HEAD_PIVOT + (p - HEAD_PIVOT) / HEAD;
    let x = q.x.abs();
    let on_head = 1.0 - smoothstep(0.125, 0.150, q.distance(Vec3::new(0.0, 0.74, -0.425)));
    if on_head > 0.0 {
        // Forehead: darker, with worried wrinkles.
        let brow = within(q.y, 0.80, 0.90, 0.02) * on_head;
        let fold = ((q.y * 1.0 - x * 0.35) * 420.0 + noise(20.0) * 5.0).sin();
        c = c.lerp(back * 0.75, brow * (0.35 + 0.25 * fold.max(0.0)));
        // The mask: whole muzzle, and up around the eyes.
        let edge = noise(38.0) * 0.022;
        let near_eye = eyes.iter().map(|e| e.distance(p)).fold(f32::MAX, f32::min);
        let muzzle =
            smoothstep(0.418, 0.446, -q.z + edge) * (1.0 - smoothstep(0.768, 0.792, q.y + edge));
        let around = 1.0 - smoothstep(0.026, 0.044, near_eye + edge);
        let mask = muzzle.max(around) * on_head;
        c = c.lerp(black, mask);
        hair = 0.0045 - 0.0030 * mask;
        if jussi {
            // Silver on the jowls.
            let fleck = smoothstep(0.35, 0.8, fbm(p * 330.0, 2));
            let jowls = within(q.y, 0.640, 0.716, 0.016) * smoothstep(0.022, 0.040, x) * muzzle;
            c = c.lerp(rgb(150, 144, 140), jowls * (0.22 + 0.42 * fleck));
            c = c.lerp(
                rgb(150, 138, 130),
                within(q.y, 0.60, 0.688, 0.006)
                    * within(x, -1.0, 0.018, 0.006)
                    * smoothstep(0.484, 0.500, -q.z)
                    * 0.8,
            );
        } else {
            c = c.lerp(
                rgb(226, 206, 196),
                within(q.y, 0.60, 0.682, 0.006)
                    * within(x, -1.0, 0.014, 0.005)
                    * smoothstep(0.490, 0.504, -q.z),
            );
        }
        // White on the forehead: a leaf for Jussi, a fine stripe for Selma.
        let up = (q.y - 0.788) / (0.850 - 0.788);
        if (0.0..1.0).contains(&up) && q.z < -0.36 {
            let half = if jussi {
                0.0016 + 0.0105 * (up.powf(1.5) * std::f32::consts::PI).sin().max(0.0)
            } else {
                0.0032 * (1.0 - up * 0.6)
            };
            let stripe = 1.0 - smoothstep(half, half + 0.0045, x + noise(60.0) * 0.005);
            c = c.lerp(white, stripe);
        }
        // A thin white line where the nose begins.
        let line = within(q.y, 0.770, 0.777, 0.004)
            * within(x, -1.0, 0.018, 0.008)
            * smoothstep(0.450, 0.462, -q.z);
        c = c.lerp(white, line * if jussi { 0.6 } else { 0.35 });
        // Bare lips.
        hair *= 1.0 - 0.7 * muzzle * on_head;
    }

    // Bib. Facing the dog, Jussi's larger lobe is on the viewer's left (+x).
    if p.y > 0.30 && p.y < 0.72 && p.z < -0.17 {
        let t = (p.y - 0.36) / (0.66 - 0.36);
        let (left, right) = if jussi {
            (
                0.030 + 0.062 * (-((t - 0.36) / 0.20).powi(2)).exp(),
                0.034 + 0.026 * (-((t - 0.42) / 0.30).powi(2)).exp(),
            )
        } else {
            let w = 0.022 + 0.022 * (-((t - 0.40) / 0.28).powi(2)).exp();
            (w, w)
        };
        // Ragged towards the bottom, where it ends in two points.
        let foot = 0.05 + 0.16 * (p.x * 60.0).cos().abs();
        let edge = noise(30.0) * 0.030 + noise(90.0) * 0.012;
        let side = if p.x > 0.0 { p.x - left } else { -p.x - right };
        let bib = (1.0 - smoothstep(-0.003, 0.006, side + edge))
            * smoothstep(foot - 0.04, foot + 0.04, t + noise(40.0) * 0.15)
            * (1.0 - smoothstep(0.98, 1.12, t))
            * smoothstep(0.05, 0.35, -n.z);
        c = c.lerp(white, bib);
        if jussi {
            for speck in [Vec2::new(0.012, 0.560), Vec2::new(-0.010, 0.532)] {
                c = c.lerp(
                    fawn,
                    (1.0 - smoothstep(0.003, 0.007, p.xy().distance(speck))) * bib,
                );
            }
        }
    }

    // White toes, reaching a little higher in front.
    if p.y < 0.10 {
        let front = p.z < 0.0;
        let top = if front { 0.052 } else { 0.038 };
        let paw = 1.0 - smoothstep(top - 0.006, top + 0.008, p.y + noise(55.0) * 0.030);
        c = c.lerp(white, paw);
        hair *= 1.0 - 0.6 * paw;
        for l in LEGS {
            if (l.paw.z < 0.0) != front || l.paw.x * p.x < 0.0 {
                continue;
            }
            for t in TOES {
                // Dark creases between the toes, dark nails in front of them.
                let nail = l.paw + Vec3::new(t * 1.10, -0.016, -0.061 - (0.028 - t.abs()) * 0.45);
                c = c.lerp(
                    rgb(52, 42, 38),
                    1.0 - smoothstep(0.004, 0.0075, nail.distance(p)),
                );
            }
        }
    }
    // White tip of the tail.
    let tip = smoothstep(0.802, 0.826, p.y + noise(60.0) * 0.02) * smoothstep(0.30, 0.34, p.z);
    c = c.lerp(white, tip);
    Coat { color: c, hair }
}

/// Large folded ear, set high and hanging to the corner of the mouth.
fn ear_mesh(side: f32, color: Vec3) -> Mesh {
    let mut m = MeshBuilder::default();
    m.blob(
        28,
        28,
        |d| {
            let t = 0.5 - d.y * 0.5;
            // Broad where it folds, narrowing to a rounded tip.
            let w = 0.050 * (1.05 - 0.42 * t);
            let fold = (t * 5.0).min(1.0);
            let x = side * (0.004 + 0.036 * fold.sqrt() + 0.006 * t + 0.004 * (d.z * 3.0).cos())
                + d.x * 0.0062;
            Vec3::new(
                x,
                0.014 - t * 0.130 + d.z * 0.010,
                d.z * w - 0.016 * t - 0.004,
            )
        },
        |p, n| {
            let edge = smoothstep(0.02, 0.05, p.z.abs());
            color * (0.75 + 0.5 * fbm(p * 90.0, 3)) * (1.0 - 0.25 * edge) * (1.0 + 0.25 * n.y)
        },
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

/// The harness is separate from the body, so it can always be taken off.
#[derive(Component)]
pub struct Harness;

/// The skeleton, in [`Bone`] order.
#[derive(Component)]
pub struct Skeleton(pub Vec<Entity>);

/// Everything needed to make an animal appear.
#[derive(SystemParam)]
pub struct Studio<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
    pub furs: ResMut<'w, Assets<FurMaterial>>,
    pub poses: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    pub graphics: Res<'w, GraphicsSettings>,
    pub tuning: Res<'w, Tuning>,
}

impl Studio<'_, '_> {
    pub fn gloss(&mut self, c: Vec3, roughness: f32) -> Handle<StandardMaterial> {
        self.materials.add(StandardMaterial {
            base_color: Color::linear_rgb(c.x, c.y, c.z),
            perceptual_roughness: roughness,
            reflectance: 0.5,
            ..default()
        })
    }

    /// White, iris, pupil and the spark of light that makes eyes look alive.
    pub fn eye(&mut self, parent: Entity, at: Vec3, look: Vec3, r: f32, iris: Vec3, pupil: f32) {
        let ball = self.meshes.add(Sphere::new(1.0).mesh().uv(32, 20));
        let layers = [
            (self.gloss(rgb(92, 72, 62), 0.25), 0.0, r),
            (self.gloss(iris, 0.18), r * 0.16, r * 0.95),
            (
                self.gloss(rgb(7, 5, 5), 0.12),
                r * (1.14 - pupil),
                r * pupil,
            ),
        ];
        for (material, forward, size) in layers {
            self.commands.spawn((
                ChildOf(parent),
                Mesh3d(ball.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(at + look * forward).with_scale(Vec3::splat(size)),
            ));
        }
        let glint = self.materials.add(StandardMaterial {
            base_color: Color::WHITE,
            unlit: true,
            ..default()
        });
        self.commands.spawn((
            ChildOf(parent),
            Mesh3d(ball),
            MeshMaterial3d(glint),
            Transform::from_translation(
                at + (look + Vec3::new(0.24, 0.36, 0.0)).normalize() * r * 1.09,
            )
            .with_scale(Vec3::splat(r * 0.12)),
        ));
    }
}

/// Height of the withers above the ground, without hair.
pub fn shoulder_height(dog: Dog) -> f32 {
    sculpture(dog)
        .skin_point(Vec3::new(0.0, 0.9, -0.09), Vec3::NEG_Y)
        .y
}

/// Builds a dog as children of `root` and returns its bones.
pub fn spawn_dog(studio: &mut Studio, root: Entity, dog: Dog) -> Vec<Entity> {
    let shape = sculpture(dog);
    let bind = bind_pose();
    let bones: Vec<Entity> = bind
        .iter()
        .map(|(p, parent)| {
            let local = *p - parent.map_or(Vec3::ZERO, |i| bind[i].0);
            studio
                .commands
                .spawn((Transform::from_translation(local), Visibility::default()))
                .id()
        })
        .collect();
    for (i, (_, parent)) in bind.iter().enumerate() {
        let parent = parent.map_or(root, |p| bones[p]);
        studio.commands.entity(parent).add_child(bones[i]);
    }
    let inverse: Vec<Mat4> = bind
        .iter()
        .map(|(p, _)| Mat4::from_translation(-*p))
        .collect();
    let skeleton = SkinnedMesh {
        inverse_bindposes: studio.poses.add(SkinnedMeshInverseBindposes::from(inverse)),
        joints: bones.clone(),
    };

    let eyes = [-1.0, 1.0].map(|side| eye(&shape, side));
    let surface = shape.surface(
        Vec3::new(-0.23, -0.02, -0.62),
        Vec3::new(0.23, 0.92, 0.56),
        0.0056,
    );
    let made = body(
        &shape,
        surface,
        |p, n| coat(dog, eyes.map(|e| e.0), p, n),
        studio.graphics.fur_layers,
        Some(BONES),
    );
    let skin = studio.materials.add(StandardMaterial {
        perceptual_roughness: 0.72,
        reflectance: 0.22,
        ..default()
    });
    let mesh = studio.meshes.add(made.skin);
    studio.commands.spawn((
        ChildOf(root),
        Name::new("Boxer stand-in"),
        Mesh3d(mesh),
        MeshMaterial3d(skin.clone()),
        skeleton.clone(),
        NoFrustumCulling,
    ));
    if let Some(fur) = made.fur {
        let mesh = studio.meshes.add(fur);
        let material = studio.furs.add(fur_material(620.0));
        studio.commands.spawn((
            ChildOf(root),
            Name::new("Coat"),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            skeleton.clone(),
            NoFrustumCulling,
            NotShadowCaster,
        ));
    }

    let head_bone = bones[Bone::Head as usize];
    let head = bind[Bone::Head as usize].0;
    let lid = studio.gloss(rgb(36, 28, 26), 1.0);
    let ball = studio.meshes.add(Sphere::new(1.0).mesh().uv(28, 18));
    let iris = if dog == Dog::Jussi {
        rgb(82, 44, 20)
    } else {
        rgb(74, 42, 24)
    };
    for (at, look) in eyes {
        let at = at - head;
        studio.eye(head_bone, at, look, EYE_RADIUS, iris, 0.66);
        studio.commands.spawn((
            ChildOf(head_bone),
            Eyelid {
                eye: at,
                radius: EYE_RADIUS,
            },
            Mesh3d(ball.clone()),
            MeshMaterial3d(lid.clone()),
            // Open until the animation says otherwise.
            Transform::from_translation(at + Vec3::new(0.0, 0.42, 0.34) * EYE_RADIUS)
                .with_scale(Vec3::splat(EYE_RADIUS * 1.06)),
        ));
    }

    let mut n = MeshBuilder::default();
    n.blob(
        24,
        32,
        |d| {
            // Broad leathery nose with two nostrils and a groove between them.
            let nostril = (d - Vec3::new(d.x.signum() * 0.48, -0.10, -0.86)).length();
            let dent = 1.0 - 0.34 * (1.0 - (nostril / 0.30).min(1.0)).powi(2);
            let groove = 1.0 - 0.10 * (1.0 - (d.x.abs() / 0.10).min(1.0)) * (-d.z).max(0.0);
            d * Vec3::new(0.0315, 0.0215, 0.0200) * dent * groove
        },
        |_, _| Vec3::ONE,
    );
    let tip = shape.skin_point(enlarge(Vec3::new(0.0, 0.757, -0.70)), Vec3::Z);
    let nose = (
        studio.meshes.add(n.build()),
        studio.gloss(rgb(20, 18, 19), 0.42),
    );
    studio.commands.spawn((
        ChildOf(head_bone),
        Mesh3d(nose.0),
        MeshMaterial3d(nose.1),
        Transform::from_translation(tip + Vec3::Z * 0.004 - head),
    ));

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
    let tongue = (
        studio.meshes.add(t.build()),
        studio.gloss(rgb(226, 118, 124), 0.38),
    );
    studio.commands.spawn((
        ChildOf(bones[Bone::Jaw as usize]),
        Tongue,
        Mesh3d(tongue.0),
        MeshMaterial3d(tongue.1),
        Transform::from_translation(
            enlarge(Vec3::new(0.0, 0.698, -0.445)) - bind[Bone::Jaw as usize].0,
        )
        .with_scale(Vec3::new(1.0, 1.0, 0.35)),
    ));
    let ear = if dog == Dog::Jussi {
        rgb(62, 43, 35)
    } else {
        rgb(104, 72, 48)
    };
    for (bone, side) in [(Bone::EarL, -1.0), (Bone::EarR, 1.0)] {
        let mesh = studio.meshes.add(ear_mesh(side, ear));
        studio.commands.spawn((
            ChildOf(bones[bone as usize]),
            Mesh3d(mesh),
            MeshMaterial3d(skin.clone()),
            // The flap opens forward, so it shows from the front.
            Transform::from_translation(Vec3::new(side * 0.012, 0.0, 0.0)).with_rotation(
                Quat::from_rotation_y(side * 0.62) * Quat::from_rotation_z(side * 0.10),
            ),
        ));
    }
    if dog == Dog::Jussi && studio.tuning.characters.jussi_wears_harness {
        let straps = studio.meshes.add(harness_mesh(&shape));
        let webbing = studio.gloss(rgb(24, 24, 26), 0.75);
        studio.commands.spawn((
            ChildOf(root),
            Harness,
            Name::new("Harness"),
            Mesh3d(straps),
            MeshMaterial3d(webbing),
            skeleton,
            NoFrustumCulling,
        ));
        let ring = studio.meshes.add(Torus::new(0.0125, 0.0175));
        let steel = studio.materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.72, 0.74),
            metallic: 1.0,
            perceptual_roughness: 0.28,
            ..default()
        });
        let at = shape.skin_point(RING_CENTER + Vec3::NEG_Z * 0.4, Vec3::Z);
        studio.commands.spawn((
            ChildOf(bones[Bone::Chest as usize]),
            Harness,
            Mesh3d(ring),
            MeshMaterial3d(steel),
            Transform::from_translation(at - Vec3::Z * 0.012 - bind[Bone::Chest as usize].0)
                .with_rotation(Quat::from_rotation_x(1.45)),
        ));
    }
    bones
}

/// Height of the ring in front of the chest.
const RING_CENTER: Vec3 = Vec3::new(0.0, 0.490, -0.10);

/// A black Y-harness that follows the shape of the body.
fn harness_mesh(shape: &Sculpture) -> Mesh {
    let mut m = MeshBuilder::default();
    // Points on the skin, found by looking at the body from outside.
    let mut strap = |points: Vec<(Vec3, Vec3)>, width: f32| {
        let path: Vec<(Vec3, Vec3)> = points
            .into_iter()
            .map(|(center, dir)| {
                let dir = dir.normalize();
                let p = shape.skin_point(center + dir * 0.35, -dir);
                let e = 0.004;
                let g = |a: Vec3| shape.distance(p + a * e) - shape.distance(p - a * e);
                (
                    p,
                    Vec3::new(g(Vec3::X), g(Vec3::Y), g(Vec3::Z)).normalize_or(dir),
                )
            })
            .collect();
        let base = m.positions.len() as u32;
        for (i, (p, n)) in path.iter().enumerate() {
            let along = path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0;
            let side = along.cross(*n).normalize_or(Vec3::X) * width * 0.5;
            let top = *p + *n * 0.0085;
            for (at, normal) in [
                (*p - side, -side),
                (top - side * 0.85, *n - side * 20.0),
                (top + side * 0.85, *n + side * 20.0),
                (*p + side, side),
            ] {
                m.vertex(at, normal.normalize(), Vec2::ZERO, Vec3::ONE);
            }
        }
        for i in 0..path.len() as u32 - 1 {
            for k in 0..3 {
                let a = base + i * 4 + k;
                m.indices.extend([a, a + 1, a + 4, a + 1, a + 5, a + 4]);
            }
        }
    };
    let steps = |n: usize| (0..=n).map(move |i| i as f32 / n as f32);
    // Around the ribs, behind the elbows.
    strap(
        steps(56)
            .map(|t| {
                let (s, c) = (t * TAU).sin_cos();
                (Vec3::new(0.0, 0.47, 0.035), Vec3::new(s, c, 0.0))
            })
            .collect(),
        0.030,
    );
    let chest = RING_CENTER;
    for side in [-1.0, 1.0] {
        // From the ring, over the shoulder, to the withers.
        strap(
            steps(26)
                .map(|t| {
                    let (s, c) = (t * std::f32::consts::PI).sin_cos();
                    let dir = Vec3::new(
                        side * s,
                        (0.55 * t).max(1.0 - 2.2 * (1.0 - t)),
                        -c * (1.0 - 0.62 * t),
                    );
                    (chest + Vec3::Z * 0.02 * t, dir)
                })
                .collect(),
            0.030,
        );
    }
    // Along the back, and between the front legs.
    strap(
        steps(12)
            .map(|t| (Vec3::new(0.0, 0.47, -0.04 + 0.08 * t), Vec3::Y))
            .collect(),
        0.034,
    );
    strap(
        steps(20)
            .map(|t| {
                let (s, c) = (t * TAU * 0.25).sin_cos();
                (
                    chest + Vec3::new(0.0, -0.04 * t, 0.135 * t),
                    Vec3::new(0.0, -s, -c),
                )
            })
            .collect(),
        0.030,
    );
    let (joints, weights): (Vec<_>, Vec<_>) = m
        .positions
        .iter()
        .map(|p| shape.weights((*p).into(), BONES))
        .unzip();
    m.build()
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
}

pub fn spawn_jussi(mut studio: Studio, jussi: Single<Entity, With<Jussi>>) {
    let bones = spawn_dog(&mut studio, *jussi, Dog::Jussi);
    studio
        .commands
        .entity(*jussi)
        .insert((Skeleton(bones), super::animation::Motion::default()));
}

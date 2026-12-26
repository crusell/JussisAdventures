//! Stand-in for Mjauritz: a long-haired brown tabby, sculpted in code from his
//! turnaround. He has no skeleton yet, so he can only stand still. He is used
//! in the lineup preview and is not part of the game.

use super::{
    boxer::Studio,
    sculpt::{Coat, Sculpture, body},
};
use crate::{
    core::math::{fbm, smoothstep},
    rendering::{
        fur::fur_material,
        mesh_builder::{MeshBuilder, rgb},
    },
};
use bevy::{light::NotShadowCaster, prelude::*};

/// Built larger than life and scaled by the lineup.
const HEAD: Vec3 = Vec3::new(0.0, 0.392, -0.205);

fn sculpture() -> Sculpture {
    let mut s = Sculpture::default();
    let v = Vec3::new;
    let mut add = |a: Vec3, b: Vec3, ra: f32, rb: f32, blend: f32| s.add(0, a, b, ra, rb, blend);
    add(
        v(0.0, 0.232, -0.105),
        v(0.0, 0.232, 0.03),
        0.068,
        0.068,
        0.05,
    );
    add(
        v(0.0, 0.230, 0.03),
        v(0.0, 0.232, 0.150),
        0.068,
        0.070,
        0.05,
    );
    add(
        v(0.0, 0.255, -0.125),
        v(0.0, 0.350, -0.180),
        0.056,
        0.048,
        0.05,
    );
    // Head: round skull, full cheeks, short muzzle.
    add(HEAD, HEAD + v(0.0, -0.004, -0.022), 0.058, 0.054, 0.02);
    for x in [-1.0, 1.0] {
        add(
            HEAD + v(x * 0.026, -0.022, -0.012),
            HEAD + v(x * 0.024, -0.026, -0.030),
            0.034,
            0.030,
            0.02,
        );
        add(
            HEAD + v(x * 0.0135, -0.028, -0.066),
            HEAD + v(x * 0.0145, -0.030, -0.072),
            0.0165,
            0.0155,
            0.008,
        );
    }
    add(
        HEAD + v(0.0, -0.010, -0.052),
        HEAD + v(0.0, -0.016, -0.076),
        0.016,
        0.011,
        0.012,
    );
    add(
        HEAD + v(0.0, -0.046, -0.050),
        HEAD + v(0.0, -0.047, -0.066),
        0.015,
        0.012,
        0.008,
    );
    for x in [-1.0, 1.0] {
        add(
            v(x * 0.040, 0.215, -0.110),
            v(x * 0.045, 0.120, -0.112),
            0.040,
            0.024,
            0.03,
        );
        add(
            v(x * 0.045, 0.120, -0.112),
            v(x * 0.045, 0.026, -0.118),
            0.023,
            0.020,
            0.01,
        );
        add(
            v(x * 0.045, 0.020, -0.120),
            v(x * 0.045, 0.018, -0.146),
            0.021,
            0.019,
            0.01,
        );
        add(
            v(x * 0.042, 0.215, 0.135),
            v(x * 0.050, 0.130, 0.110),
            0.052,
            0.036,
            0.03,
        );
        add(
            v(x * 0.050, 0.130, 0.110),
            v(x * 0.048, 0.075, 0.175),
            0.032,
            0.020,
            0.015,
        );
        add(
            v(x * 0.048, 0.075, 0.175),
            v(x * 0.048, 0.024, 0.152),
            0.020,
            0.019,
            0.01,
        );
        add(
            v(x * 0.048, 0.020, 0.150),
            v(x * 0.048, 0.018, 0.118),
            0.021,
            0.019,
            0.01,
        );
    }
    let tail = TAIL;
    for w in tail.windows(2) {
        add(w[0], w[1], 0.022, 0.022, 0.02);
    }
    s
}

const TAIL: [Vec3; 6] = [
    Vec3::new(0.0, 0.255, 0.190),
    Vec3::new(0.0, 0.300, 0.262),
    Vec3::new(0.0, 0.375, 0.300),
    Vec3::new(0.0, 0.455, 0.305),
    Vec3::new(0.0, 0.525, 0.280),
    Vec3::new(0.0, 0.570, 0.235),
];

/// How far along the tail a point is (0..1), and how far from its middle.
fn along_tail(p: Vec3) -> (f32, f32) {
    let mut best = (0.0, f32::MAX);
    for (i, w) in TAIL.windows(2).enumerate() {
        let ab = w[1] - w[0];
        let t = ((p - w[0]).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        let d = p.distance(w[0] + ab * t);
        if d < best.1 {
            best = ((i as f32 + t) / 5.0, d);
        }
    }
    best
}

fn coat(p: Vec3, n: Vec3) -> Coat {
    let (warm, dark, pale) = (rgb(136, 106, 74), rgb(46, 36, 29), rgb(208, 190, 160));
    let noise = fbm(p * 14.0, 3) - 0.5;
    let q = p - HEAD;
    let head = 1.0 - smoothstep(0.066, 0.080, q.distance(Vec3::new(0.0, -0.010, -0.020)));
    let bands = |x: f32| smoothstep(0.1, 0.75, x.sin());
    // Mackerel stripes over the ribs, a dark line along the back.
    let mut c = warm.lerp(dark, bands(p.z * 105.0 + p.y * 24.0 + noise * 7.0) * 0.72);
    c = c.lerp(dark, smoothstep(0.55, 0.95, n.y) * 0.55 * (1.0 - head));
    c = c.lerp(pale, smoothstep(0.45, 1.0, -n.y) * 0.6);
    let mut hair = 0.026 + 0.022 * smoothstep(0.1, 0.9, -n.y);
    // Banded legs with short hair and pale toes.
    let leg = 1.0 - smoothstep(0.120, 0.160, p.y);
    c = c.lerp(
        warm.lerp(dark, bands(p.y * 190.0 + noise * 5.0) * 0.85),
        leg,
    );
    c = c.lerp(
        pale,
        (1.0 - smoothstep(0.018, 0.034, p.y + noise * 0.02)) * 0.6,
    );
    hair += (0.007 - hair) * leg;
    // The ruff: long, wavy and pale, from ear to chest.
    let ruff =
        (1.0 - smoothstep(0.085, 0.130, p.distance(Vec3::new(0.0, 0.300, -0.185)))) * (1.0 - head);
    let wave = 0.5 + 0.5 * (p.y * 170.0 + noise * 16.0).sin();
    c = c.lerp(
        pale.lerp(warm, 0.25 + 0.35 * wave),
        ruff * smoothstep(-0.2, 0.7, -n.z + 0.3) * 0.9,
    );
    hair += (0.040 + 0.012 * wave - hair) * ruff;

    let (t, from_middle) = along_tail(p);
    let tail = smoothstep(0.02, 0.12, t) * (1.0 - smoothstep(0.028, 0.040, from_middle));
    // Dark upper side and rings, pale tip.
    let mut plume = warm.lerp(dark, 0.35 + 0.55 * bands(t * 34.0 + noise * 4.0));
    plume = plume.lerp(pale, smoothstep(0.90, 0.99, t) * 0.7);
    c = c.lerp(plume, tail);
    hair += (0.018 + 0.052 * (t * std::f32::consts::PI * 0.80).sin() - hair) * tail;

    if head > 0.0 {
        let x = q.x.abs();
        // Forehead stripes that join into an M above the eyes.
        let top = smoothstep(0.012, 0.022, q.y);
        let m = bands(x * 430.0 + 1.6 + noise * 2.0) * top;
        let cheek = bands(q.y * 260.0 - x * 160.0 + noise * 3.0)
            * smoothstep(0.034, 0.044, x)
            * (1.0 - top);
        let mut f = warm.lerp(dark, m.max(cheek) * 0.88);
        // White around the mouth and chin, and pale spectacles.
        let mouth =
            (1.0 - smoothstep(0.022, 0.032, q.distance(Vec3::new(0.0, -0.040, -0.074)))).max(0.0);
        f = f.lerp(rgb(236, 226, 210), mouth);
        c = c.lerp(f, head);
        let short = 0.0045 + 0.022 * smoothstep(0.036, 0.058, x) * (1.0 - top);
        hair += (short * (1.0 - 0.6 * mouth) - hair) * head;
        // Dark rims.
        for side in [-1.0, 1.0] {
            let e = p.distance(EYE * Vec3::new(side, 1.0, 1.0) + HEAD);
            c = c.lerp(rgb(34, 26, 22), 1.0 - smoothstep(0.0165, 0.0205, e));
            hair *= smoothstep(0.012, 0.022, e);
        }
    }
    Coat {
        color: c * (0.9 + 0.5 * noise),
        hair,
    }
}

const EYE: Vec3 = Vec3::new(0.0250, 0.000, -0.063);

/// Tall ear with a pale tuft of hair at the tip.
fn ear(side: f32) -> Mesh {
    let mut m = MeshBuilder::default();
    let back = rgb(92, 70, 50);
    let inside = rgb(196, 160, 140);
    let (left, right) = (
        Vec3::new(-0.034, -0.014, 0.004),
        Vec3::new(0.034, -0.014, 0.004),
    );
    let tip = Vec3::new(side * 0.010, 0.066, 0.002);
    let rows = 12;
    for (offset, normal, color) in [(0.006, Vec3::Z, back), (0.0, Vec3::NEG_Z, inside)] {
        let base = m.positions.len() as u32;
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            for j in 0..=8 {
                let u = j as f32 / 8.0;
                let edge = left.lerp(right, u).lerp(tip, t.powf(1.15));
                // Cupped: the middle lies further back than the edges.
                let cup = (u * std::f32::consts::PI).sin() * (1.0 - t) * 0.016 + offset * (1.0 - t);
                let rim = smoothstep(0.30, 0.5, (u - 0.5).abs());
                let c = color.lerp(back * 0.6, rim.max(t * 0.6));
                let bend = Vec3::new((u - 0.5) * 1.2 * normal.z.signum(), 0.1, 0.0);
                m.vertex(
                    edge + Vec3::Z * cup,
                    (normal + bend).normalize(),
                    Vec2::ZERO,
                    c,
                );
            }
        }
        for i in 0..rows {
            for j in 0..8 {
                let a = base + i * 9 + j;
                m.indices.extend([
                    a,
                    a + 1,
                    a + 9,
                    a + 1,
                    a + 10,
                    a + 9,
                    a,
                    a + 9,
                    a + 1,
                    a + 1,
                    a + 9,
                    a + 10,
                ]);
            }
        }
    }
    // Tufts: at the tip, and pale hair growing out of the ear.
    let pale = rgb(222, 206, 180);
    for k in 0..26 {
        let f = (k as f32 * 0.618).fract() - 0.5;
        let g = (k as f32 * 0.377).fract();
        let (at, along, length) = if k < 12 {
            (
                tip - Vec3::Y * 0.006,
                Vec3::new(f * 0.5 + side * 0.15, 1.0, g * 0.2),
                0.026 + 0.012 * g,
            )
        } else {
            (
                Vec3::new(f * 0.030, -0.006 + g * 0.024, 0.006),
                Vec3::new(f * 1.4, 0.9, -0.7),
                0.017,
            )
        };
        m.leaf(
            at,
            along.normalize(),
            Vec3::X,
            length,
            0.0018,
            Vec3::new(0.0, 0.4, -1.0).normalize(),
            pale,
            0.0,
        );
    }
    m.build()
}

/// Height of the withers without hair, before scaling.
pub fn shoulder_height() -> f32 {
    sculpture()
        .skin_point(Vec3::new(0.0, 0.7, -0.085), Vec3::NEG_Y)
        .y
}

pub fn spawn_cat(studio: &mut Studio, root: Entity) {
    let shape = sculpture();
    let surface = shape.surface(
        Vec3::new(-0.14, -0.01, -0.33),
        Vec3::new(0.14, 0.62, 0.35),
        0.0044,
    );
    // Long hair needs more layers than a Boxer's.
    let made = body(&shape, surface, coat, studio.graphics.fur_layers * 3, None);
    let skin = studio.materials.add(StandardMaterial {
        perceptual_roughness: 0.8,
        reflectance: 0.2,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let mesh = studio.meshes.add(made.skin);
    studio.commands.spawn((
        ChildOf(root),
        Name::new("Cat stand-in"),
        Mesh3d(mesh),
        MeshMaterial3d(skin.clone()),
    ));
    if let Some(fur) = made.fur {
        let mesh = studio.meshes.add(fur);
        let material = studio.furs.add(fur_material(560.0));
        studio.commands.spawn((
            ChildOf(root),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            NotShadowCaster,
        ));
    }
    for side in [-1.0f32, 1.0] {
        let look = Vec3::new(side * 0.26, 0.02, -1.0).normalize();
        let at = HEAD + EYE * Vec3::new(side, 1.0, 1.0);
        let skin_at = shape.skin_point(at + Vec3::NEG_Z * 0.1, Vec3::Z);
        studio.eye(
            root,
            skin_at - look * 0.0092,
            look,
            0.0140,
            rgb(140, 146, 56),
            0.78,
        );
        let mesh = studio.meshes.add(ear(side));
        studio.commands.spawn((
            ChildOf(root),
            Mesh3d(mesh),
            MeshMaterial3d(skin.clone()),
            Transform::from_translation(HEAD + Vec3::new(side * 0.036, 0.044, 0.004))
                .with_rotation(
                    Quat::from_rotation_z(side * -0.24) * Quat::from_rotation_y(side * -0.25),
                ),
        ));
    }
    let mut n = MeshBuilder::default();
    n.blob(
        12,
        16,
        |d| d * Vec3::new(0.0072 * (1.0 + 0.3 * d.y), 0.0050, 0.0050),
        |_, _| Vec3::ONE,
    );
    // Long white whiskers, drooping a little.
    let mut w = MeshBuilder::default();
    for side in [-1.0f32, 1.0] {
        for k in 0..6 {
            let f = k as f32 / 5.0;
            let from = HEAD + Vec3::new(side * 0.022, -0.026 - 0.010 * f, -0.080);
            let out = Vec3::new(side, 0.22 - 0.40 * f, 0.15 + 0.2 * f).normalize();
            let point = |t: f32| {
                (
                    from + out * 0.085 * t - Vec3::Y * 0.018 * t * t,
                    0.00045 * (1.05 - t),
                )
            };
            w.tube(
                &[point(0.0), point(0.4), point(0.7), point(1.0)],
                4,
                |_, _| Vec3::splat(0.9),
            );
        }
    }
    let nose_at = shape.skin_point(HEAD + Vec3::new(0.0, -0.016, -0.2), Vec3::Z);
    for (mesh, color, at) in [
        (n.build(), rgb(168, 92, 78), nose_at),
        (w.build(), rgb(240, 236, 228), Vec3::ZERO),
    ] {
        let mesh = studio.meshes.add(mesh);
        let material = studio.gloss(color, 0.5);
        studio.commands.spawn((
            ChildOf(root),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(at),
        ));
    }
}

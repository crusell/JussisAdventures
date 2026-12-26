//! Trees, bushes, flowers, rocks and the vegetable garden's greenery.

use crate::{
    core::{
        config::{BushKind, TreeKind},
        math::{Rng, fbm},
    },
    rendering::mesh_builder::{MeshBuilder, rgb},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Wood and leaves are separate because they use different materials.
pub struct Plant {
    pub wood: MeshBuilder,
    pub leaves: MeshBuilder,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Detail {
    Near,
    Far,
}

pub fn trunk_radius(kind: TreeKind) -> f32 {
    match kind {
        TreeKind::Apple => 0.17,
        TreeKind::Birch => 0.13,
        TreeKind::Pine => 0.17,
        TreeKind::Oak => 0.26,
    }
}

pub fn tree(kind: TreeKind, detail: Detail, seed: u64) -> Plant {
    let mut rng = Rng::new(seed);
    let mut wood = MeshBuilder::default();
    let mut leaves = MeshBuilder::default();
    let far = detail == Detail::Far;
    // Distant trees use fewer, larger leaves.
    let (few, big) = if far { (0.16, 2.3) } else { (1.0, 1.0) };
    let sides = if far { 6 } else { 12 };
    match kind {
        TreeKind::Apple => {
            let bark = |t: f32, f: f32| {
                rgb(112, 92, 74) * (0.7 + 0.5 * fbm(Vec3::new(f * 9.0, t * 12.0, 1.0), 2))
            };
            let fork = Vec3::new(0.05, 1.25, 0.0);
            wood.tube(
                &[
                    (Vec3::new(0.0, -0.2, 0.0), 0.27),
                    (Vec3::new(0.0, 0.12, 0.0), 0.185),
                    (Vec3::new(0.04, 0.7, 0.03), 0.15),
                    (fork, 0.15),
                ],
                sides,
                bark,
            );
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU + rng.range(-0.3, 0.3);
                let reach = rng.range(0.95, 1.45);
                let tip = fork + Vec3::new(a.cos() * reach, rng.range(0.75, 1.55), a.sin() * reach);
                let mid = fork.lerp(tip, 0.5) + Vec3::Y * 0.14;
                wood.tube(
                    &[(fork, 0.10), (mid, 0.065), (tip, 0.02)],
                    sides / 2 + 1,
                    bark,
                );
                leaves.leaf_cloud(
                    &mut rng,
                    tip + Vec3::Y * 0.1,
                    Vec3::new(0.92, 0.68, 0.92),
                    (820.0 * few) as u32,
                    (0.105 * big, 0.062 * big),
                    rgb(42, 72, 24),
                    rgb(134, 170, 62),
                    0.045,
                );
                if !far {
                    for _ in 0..7 {
                        let d = rng.direction();
                        let p = tip + d * Vec3::new(0.85, 0.62, 0.85) + Vec3::Y * 0.02;
                        leaves.ellipsoid(
                            Transform::from_translation(p),
                            Vec3::splat(0.042),
                            rgb(178, 26, 30).lerp(rgb(206, 96, 44), rng.unit().powi(2) * 0.6),
                        );
                    }
                }
            }
            leaves.leaf_cloud(
                &mut rng,
                fork + Vec3::Y * 1.45,
                Vec3::new(1.1, 0.8, 1.1),
                (1100.0 * few) as u32,
                (0.105 * big, 0.062 * big),
                rgb(42, 72, 24),
                rgb(148, 182, 70),
                0.05,
            );
        }
        TreeKind::Birch => {
            let height = 7.2;
            let lean = rng.range(-0.25, 0.25);
            let at = |t: f32| Vec3::new(lean * t * t, t * height, (t * 5.0).sin() * 0.09);
            // White bark with the dark horizontal scars every birch has.
            let bark = |t: f32, f: f32| {
                let y = t * height;
                let scar = fbm(Vec3::new(f * 3.0, y * 9.0, 2.0), 2);
                let base = fbm(Vec3::new(f * 5.0, y * 1.4, 7.0), 3);
                let white = rgb(232, 226, 214) * (0.86 + 0.2 * base);
                let dark = rgb(48, 42, 38);
                let rough = 1.0 - crate::core::math::smoothstep(0.1, 1.0, y);
                let amount = crate::core::math::smoothstep(0.60, 0.68, scar + rough * 0.2);
                white.lerp(dark, amount)
            };
            let rings = if far { 6 } else { 90 };
            let trunk: Vec<_> = (0..=rings)
                .map(|i| {
                    let t = i as f32 / rings as f32;
                    let flare = 0.07 * (1.0 - t * 14.0).max(0.0);
                    (
                        at(t) - Vec3::Y * 0.15 * (1.0 - t),
                        0.125 * (1.0 - t * 0.88) + flare,
                    )
                })
                .collect();
            wood.tube(&trunk, sides + 2, bark);
            let whorls = 15;
            for k in 0..whorls {
                let t = 0.34 + 0.62 * k as f32 / whorls as f32;
                let a = k as f32 * 2.4 + rng.range(-0.3, 0.3);
                let reach = (1.75 * (1.0 - (t - 0.42).abs() * 1.25)).max(0.4);
                let from = at(t);
                let tip = from + Vec3::new(a.cos() * reach, reach * 0.55, a.sin() * reach);
                wood.tube(
                    &[
                        (from, 0.035),
                        (from.lerp(tip, 0.6) + Vec3::Y * 0.1, 0.02),
                        (tip, 0.006),
                    ],
                    5,
                    |_, _| rgb(92, 78, 70),
                );
                // Birch foliage hangs in soft curtains.
                leaves.leaf_cloud(
                    &mut rng,
                    from.lerp(tip, 0.75) - Vec3::Y * 0.12,
                    Vec3::new(0.62, 0.78, 0.62) * (0.62 + reach * 0.32),
                    (640.0 * few) as u32,
                    (0.075 * big, 0.055 * big),
                    rgb(62, 92, 30),
                    rgb(172, 192, 80),
                    0.085,
                );
            }
        }
        TreeKind::Oak => {
            let bark = |t: f32, f: f32| {
                rgb(98, 84, 70) * (0.6 + 0.7 * fbm(Vec3::new(f * 14.0, t * 9.0, 5.0), 3))
            };
            let fork = Vec3::new(0.1, 2.4, 0.0);
            wood.tube(
                &[
                    (Vec3::Y * -0.2, 0.42),
                    (Vec3::Y * 0.25, 0.28),
                    (Vec3::new(0.05, 1.3, 0.03), 0.23),
                    (fork, 0.24),
                ],
                sides,
                bark,
            );
            let boughs = 11;
            for k in 0..boughs {
                let a = k as f32 * 2.4 + rng.range(-0.3, 0.3);
                let t = k as f32 / (boughs - 1) as f32;
                // A round crown: widest a third of the way up.
                let y = 2.7 + t * 4.3;
                let reach = 2.3 * (1.0 - ((t - 0.3) / 0.85).powi(2)).max(0.05).sqrt();
                let tip = Vec3::new(a.cos() * reach, y, a.sin() * reach);
                wood.tube(
                    &[
                        (fork, 0.13),
                        (fork.lerp(tip, 0.5) + Vec3::Y * 0.2, 0.08),
                        (tip, 0.025),
                    ],
                    sides / 2,
                    bark,
                );
                leaves.leaf_cloud(
                    &mut rng,
                    tip,
                    Vec3::new(1.55, 1.15, 1.55),
                    if far { 130 } else { 1500 },
                    if far { (0.50, 0.34) } else { (0.17, 0.11) },
                    rgb(34, 58, 22),
                    rgb(128, 160, 58),
                    0.05,
                );
            }
        }
        TreeKind::Pine => {
            let height = 8.5;
            wood.tube(
                &[
                    (Vec3::Y * -0.2, 0.25),
                    (Vec3::Y * 0.2, 0.17),
                    (Vec3::Y * height * 0.6, 0.09),
                    (Vec3::Y * height, 0.015),
                ],
                sides,
                |t, f| rgb(104, 78, 60) * (0.6 + 0.7 * fbm(Vec3::new(f * 12.0, t * 40.0, 3.0), 2)),
            );
            let layers = if far { 17 } else { 24 };
            for k in 0..layers {
                let t = k as f32 / layers as f32;
                let y = 0.75 + t * (height - 0.9);
                let reach = (1.0 - t).powf(0.8) * 2.1 + 0.12;
                let arms = if far { 6 } else { 9 };
                for j in 0..arms {
                    let a =
                        (j as f32 + k as f32 * 0.37) / arms as f32 * TAU + rng.range(-0.15, 0.15);
                    let out = Vec3::new(a.cos(), 0.0, a.sin());
                    let r = reach * rng.range(0.82, 1.12);
                    let from = Vec3::Y * y;
                    let tip = from + out * r - Vec3::Y * r * 0.24;
                    let needles = if far { 12 } else { 44 };
                    for q in 0..needles {
                        let u = (q as f32 + rng.unit()) / needles as f32;
                        let p = from.lerp(tip, 0.12 + 0.88 * u) + Vec3::Y * (u * u * 0.12 * r);
                        let side =
                            Vec3::new(-out.z, 0.0, out.x) * if q % 2 == 0 { 1.0 } else { -1.0 };
                        let along = (out * 0.65 + side * rng.range(0.25, 1.0)
                            - Vec3::Y * rng.range(0.1, 0.5))
                        .normalize();
                        let c = rgb(24, 48, 28).lerp(rgb(86, 116, 58), u * rng.range(0.6, 1.0));
                        leaves.leaf(
                            p,
                            along,
                            along.cross(Vec3::Y).normalize_or(Vec3::X),
                            if far { 0.62 } else { 0.27 } * (1.0 - t * 0.45),
                            if far { 0.30 } else { 0.07 },
                            (out * 0.7 + Vec3::Y * 0.7).normalize(),
                            c,
                            0.03 * (u + t),
                        );
                    }
                }
            }
        }
    }
    Plant { wood, leaves }
}

pub fn bush(kind: BushKind, seed: u64) -> MeshBuilder {
    let mut rng = Rng::new(seed);
    let mut m = MeshBuilder::default();
    let (height, dark, light) = match kind {
        BushKind::Green => (0.62, rgb(34, 62, 26), rgb(108, 142, 56)),
        BushKind::Lilac => (1.0, rgb(38, 68, 32), rgb(116, 152, 72)),
        BushKind::Rose => (0.58, rgb(34, 60, 30), rgb(98, 130, 60)),
    };
    for k in 0..5 {
        let a = k as f32 * 1.26;
        let off = if k == 0 { 0.0 } else { 0.36 };
        m.leaf_cloud(
            &mut rng,
            Vec3::new(
                a.cos() * off,
                height * (0.78 + 0.12 * (k % 2) as f32),
                a.sin() * off,
            ),
            Vec3::new(0.62, height * 0.84, 0.62),
            900,
            (0.085, 0.052),
            dark,
            light,
            0.03,
        );
    }
    let blossom = |m: &mut MeshBuilder, rng: &mut Rng, p: Vec3, r: f32, n: u32, c: Vec3| {
        for _ in 0..n {
            let d = rng.direction();
            let side = d.any_orthonormal_vector();
            let q = p + d * r * Vec3::new(0.6, 1.35, 0.6) * rng.range(0.6, 1.0);
            let shade = c * rng.range(0.75, 1.2);
            m.leaf(
                q,
                side,
                d.cross(side),
                0.034,
                0.034,
                (d + Vec3::Y * 0.4).normalize(),
                shade,
                0.03,
            );
        }
    };
    let (count, r, petals) = match kind {
        BushKind::Green => (0, 0.0, 0),
        BushKind::Lilac => (34, 0.085, 75),
        BushKind::Rose => (38, 0.04, 34),
    };
    for _ in 0..count {
        let mut d = rng.direction();
        d.y = d.y.abs() * 0.9 + 0.05;
        let p = Vec3::Y * height * 0.72 + d.normalize() * Vec3::new(0.92, height * 0.98, 0.92);
        let c = match kind {
            BushKind::Lilac => rgb(168, 122, 198).lerp(rgb(206, 172, 224), rng.unit()),
            _ => rgb(222, 92, 122).lerp(rgb(248, 190, 200), rng.unit()),
        };
        blossom(&mut m, &mut rng, p, r, petals, c);
    }
    m
}

/// A weathered granite boulder, `size` wide and `height` tall, flat enough to stand on.
pub fn rock(seed: u64, size: f32, height: f32) -> MeshBuilder {
    let mut m = MeshBuilder::default();
    let o = Vec3::splat((seed % 97) as f32 * 1.7);
    let shape = |d: Vec3| {
        let lump = 0.82 + 0.36 * fbm(d * 1.3 + o, 3);
        // Squared-off form: steep sides and a gently rounded top.
        let q =
            d / (d.x.abs().powf(3.0) + d.y.abs().powf(3.0) + d.z.abs().powf(3.0)).powf(1.0 / 3.0);
        let mut p = q * Vec3::new(size * lump, height, size * lump);
        p.y = p.y.min(height * (0.97 + 0.05 * fbm(p * 2.0 + o, 2)));
        p + d * 0.035 * (fbm(d * 7.0 + o, 2) - 0.5)
    };
    m.blob(40, 56, shape, |p, n| {
        let speck = fbm(p * 26.0 + o, 2);
        let tone = fbm(p * 2.6 + o, 3);
        let stone = rgb(126, 122, 118).lerp(rgb(176, 162, 150), tone) * (0.72 + 0.5 * speck);
        let moss = rgb(92, 112, 44) * (0.7 + 0.5 * speck);
        let mossy = crate::core::math::smoothstep(0.52, 0.66, tone + n.y * 0.12) * n.y.max(0.0);
        stone.lerp(moss, mossy * 0.85)
    });
    m
}

#[derive(Clone, Copy, PartialEq)]
pub enum Flower {
    Daisy,
    Buttercup,
    Bluebell,
    Poppy,
    Lupin,
    Tulip,
    Clover,
}

/// Adds one flower standing at `at`.
pub fn flower(m: &mut MeshBuilder, rng: &mut Rng, kind: Flower, at: Vec3, scale: f32) {
    let (tall, petals, r, color) = match kind {
        Flower::Daisy => (0.20, 10, 0.034, rgb(250, 248, 240)),
        Flower::Buttercup => (0.18, 6, 0.024, rgb(250, 206, 36)),
        Flower::Bluebell => (0.24, 6, 0.028, rgb(98, 118, 214)),
        Flower::Poppy => (0.36, 6, 0.050, rgb(222, 50, 34)),
        Flower::Lupin => (0.62, 0, 0.0, rgb(134, 92, 190)),
        Flower::Clover => (0.15, 0, 0.0, rgb(206, 120, 164)),
        Flower::Tulip => (0.34, 6, 0.046, rgb(236, 92, 74)),
    };
    let tall = tall * scale * rng.range(0.8, 1.2);
    let color = match kind {
        Flower::Lupin => color.lerp(
            rgb(226, 130, 172),
            if rng.unit() < 0.45 { 0.9 } else { 0.1 },
        ),
        Flower::Tulip => color.lerp(rgb(250, 196, 70), if rng.unit() < 0.4 { 0.95 } else { 0.0 }),
        _ => color,
    } * rng.range(0.85, 1.1);
    let lean = Vec3::new(rng.range(-0.12, 0.12), 1.0, rng.range(-0.12, 0.12)).normalize();
    let head = at + lean * tall;
    let green = rgb(74, 112, 42);
    let bend = 0.03 + tall * 0.12;
    let spin = rng.range(0.0, TAU);
    let ring = |a: f32| Vec3::new((a + spin).cos(), 0.0, (a + spin).sin());

    // Stem: two crossed slivers.
    for s in [ring(0.0), ring(TAU / 4.0)] {
        let w = s * 0.004;
        let i = m.vertex_bend(at - w, Vec3::Y, Vec2::ZERO, green * 0.6, 0.0);
        m.vertex_bend(at + w, Vec3::Y, Vec2::ZERO, green * 0.6, 0.0);
        m.vertex_bend(head + w, Vec3::Y, Vec2::ZERO, green, bend);
        m.vertex_bend(head - w, Vec3::Y, Vec2::ZERO, green, bend);
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    let blades = if tall > 0.28 { 5 } else { 2 };
    for k in 0..blades {
        let out = ring(k as f32 * 2.3);
        let along = (out * 0.6 + Vec3::Y).normalize();
        let side = Vec3::new(-out.z, 0.0, out.x);
        m.leaf(
            at,
            along,
            side,
            tall * 0.55,
            0.022,
            Vec3::Y,
            green,
            bend * 0.4,
        );
    }
    if kind == Flower::Clover {
        // A round head of many small florets.
        for _ in 0..26 {
            let mut d = rng.direction();
            d.y = d.y.abs() * 1.2 - 0.25;
            let d = d.normalize();
            let c = color.lerp(rgb(244, 222, 232), (1.0 - d.y) * 0.4);
            m.leaf(
                head,
                d,
                d.any_orthonormal_vector(),
                0.017 * scale,
                0.008 * scale,
                d,
                c,
                bend,
            );
        }
        return;
    }
    if kind == Flower::Lupin {
        for k in 0..46 {
            let t = k as f32 / 46.0;
            let d = ring(k as f32 * 2.4);
            let p = at + lean * tall * (0.45 + 0.6 * t);
            let c = color.lerp(Vec3::splat(0.85), 0.25 * t);
            m.leaf(
                p,
                (d + Vec3::Y * 0.5).normalize(),
                Vec3::new(-d.z, 0.0, d.x),
                0.05 * (1.15 - t),
                0.034 * (1.15 - t),
                (d + Vec3::Y * 0.5).normalize(),
                c,
                bend,
            );
        }
        return;
    }
    let cup = match kind {
        Flower::Tulip => 2.2,
        Flower::Bluebell => 1.0,
        Flower::Poppy => 0.7,
        _ => 0.18,
    };
    for k in 0..petals {
        let out = ring(k as f32 / petals as f32 * TAU);
        let along = (out + Vec3::Y * cup).normalize();
        m.leaf(
            head,
            along,
            Vec3::new(-out.z, 0.0, out.x),
            r * scale * if kind == Flower::Tulip { 1.5 } else { 1.0 },
            r * scale * if petals > 8 { 0.45 } else { 1.05 },
            (Vec3::Y + out * 0.4).normalize(),
            color,
            bend,
        );
    }
    if matches!(kind, Flower::Daisy | Flower::Poppy | Flower::Buttercup) {
        let c = if kind == Flower::Poppy {
            rgb(36, 28, 32)
        } else {
            rgb(244, 190, 40)
        };
        let o = head + Vec3::Y * 0.004;
        for k in 0..3 {
            let d = ring(k as f32 * TAU / 6.0);
            let s = Vec3::new(-d.z, 0.0, d.x);
            m.leaf(o - d * r * 0.3, d, s, r * 0.6, r * 0.5, Vec3::Y, c, bend);
        }
    }
}

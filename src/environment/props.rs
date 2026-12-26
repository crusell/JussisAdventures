//! Garden objects, each built in its own local space: standing on y = 0 and
//! facing +Z. Every object brings its own colliders.

use super::plants::{Flower, flower};
use crate::{
    core::{config::PropKind, math::Rng},
    physics::{Collider, Shape},
    rendering::mesh_builder::{MeshBuilder, rgb},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub struct Prop {
    pub solid: MeshBuilder,
    pub glass: MeshBuilder,
    pub leaves: MeshBuilder,
    pub colliders: Vec<Collider>,
}

impl Prop {
    fn block_collider(
        &mut self,
        center: (f32, f32),
        half: (f32, f32),
        y: (f32, f32),
        camera: bool,
    ) {
        self.colliders.push(Collider {
            center: center.into(),
            shape: Shape::Box {
                half: half.into(),
                yaw: 0.0,
            },
            bottom: y.0,
            top: y.1,
            blocks_camera: camera,
        });
    }

    fn round_collider(&mut self, center: (f32, f32), radius: f32, y: (f32, f32)) {
        self.colliders.push(Collider {
            center: center.into(),
            shape: Shape::Cylinder { radius },
            bottom: y.0,
            top: y.1,
            blocks_camera: false,
        });
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

struct Paint {
    red: Vec3,
    white: Vec3,
    stone: Vec3,
    roof: Vec3,
    wood: Vec3,
}

fn paint() -> Paint {
    Paint {
        // Falu red, the colour of the Swedish countryside.
        red: rgb(142, 44, 32),
        white: rgb(238, 234, 224),
        stone: rgb(138, 132, 126),
        roof: rgb(156, 80, 56),
        wood: rgb(176, 138, 98),
    }
}

pub fn build(kind: PropKind, seed: u64) -> Prop {
    let mut rng = Rng::new(seed);
    let mut p = Prop::default();
    match kind {
        PropKind::House => house(&mut p, &mut rng),
        PropKind::Shed => shed(&mut p, &mut rng),
        PropKind::Crates => crates(&mut p, &mut rng),
        PropKind::Sandpit => sandpit(&mut p),
        PropKind::VegBeds => veg_beds(&mut p, &mut rng),
        PropKind::Table => table(&mut p),
        PropKind::Bench => bench(&mut p),
        PropKind::Flagpole => flagpole(&mut p),
        PropKind::Birdhouse => birdhouse(&mut p),
        PropKind::WaterBowl => water_bowl(&mut p),
        PropKind::Hose => hose(&mut p),
        PropKind::ToyBone => toy_bone(&mut p),
        PropKind::ToyRope => toy_rope(&mut p),
        PropKind::Wheelbarrow => wheelbarrow(&mut p),
        PropKind::Lamp => lamp(&mut p),
    }
    p
}

/// Vertical red boards with narrow battens over the joints, on one wall.
/// `right` runs along the wall; the wall faces `right x up`... outward `n`.
fn board_wall(
    m: &mut MeshBuilder,
    rng: &mut Rng,
    origin: Vec3,
    right: Vec3,
    n: Vec3,
    width: f32,
    top: impl Fn(f32) -> f32,
    color: Vec3,
) {
    let count = (width / 0.2).round() as i32;
    let w = width / count as f32;
    for i in 0..count {
        let a = i as f32 * w - width * 0.5;
        let mid = a + w * 0.5;
        let shade = color * rng.range(0.88, 1.1);
        let base = origin + right * a;
        m.quad(
            [
                base,
                base + right * w,
                base + right * w + Vec3::Y * top(a + w),
                base + Vec3::Y * top(a),
            ],
            shade,
        );
        let h = top(mid);
        let c = origin + right * a + Vec3::Y * h * 0.5 + n * 0.012;
        let half = (right.abs() * 0.024 + n.abs() * 0.014) + Vec3::Y * h * 0.5;
        m.boxed(Transform::from_translation(c), half, shade * 0.94);
    }
}

/// White framed window with muntins, curtains and a sill.
fn window(p: &mut Prop, c: Vec3, right: Vec3, n: Vec3, w: f32, h: f32) {
    let k = paint();
    let size = |a: f32, y: f32, d: f32| right.abs() * a + Vec3::Y * y + n.abs() * d;
    p.glass
        .block(c + n * 0.02, size(w, h, 0.02), rgb(66, 92, 112));
    // Curtains are painted just in front of the dark glass.
    for s in [-1.0, 1.0] {
        p.solid.block(
            c + right * s * w * 0.38 + n * 0.032 + Vec3::Y * h * 0.02,
            size(w * 0.17, h * 0.92, 0.004),
            rgb(226, 220, 206),
        );
    }
    let t = 0.085;
    for s in [-1.0, 1.0] {
        p.solid.block(
            c + right * s * (w * 0.5 + t * 0.4) + n * 0.045,
            size(t, h + 2.0 * t, 0.07),
            k.white,
        );
        p.solid.block(
            c + Vec3::Y * s * (h * 0.5 + t * 0.4) + n * 0.045,
            size(w + 2.0 * t, t, 0.07),
            k.white,
        );
    }
    p.solid.block(c + n * 0.045, size(0.04, h, 0.045), k.white);
    p.solid.block(
        c + Vec3::Y * h * 0.14 + n * 0.045,
        size(w, 0.035, 0.045),
        k.white,
    );
    p.solid.block(
        c - Vec3::Y * (h * 0.5 + 0.09) + n * 0.08,
        size(w + 0.28, 0.04, 0.16),
        k.white,
    );
    p.solid.block(
        c + Vec3::Y * (h * 0.5 + 0.12) + n * 0.07,
        size(w + 0.3, 0.05, 0.13),
        k.white,
    );
}

/// A pitched roof along x, with rows of clay tiles and white verge boards.
fn gable_roof(
    m: &mut MeshBuilder,
    rng: &mut Rng,
    hx: f32,
    hz: f32,
    eave: f32,
    ridge: f32,
    over: f32,
    tile: Vec3,
) {
    let k = paint();
    let slope = (ridge - eave) / hz;
    let edge = eave - slope * over;
    for s in [-1.0f32, 1.0] {
        let low = v(0.0, edge, s * (hz + over));
        let high = v(0.0, ridge, 0.0);
        let down = (low - high).normalize();
        let up = v(0.0, -down.z * s, down.y * s) * s;
        let up = if up.y < 0.0 { -up } else { up };
        let len = high.distance(low);
        let rows = (len / 0.30).round() as i32;
        let cols = ((hx + over) * 2.0 / 0.26).round() as i32;
        // Solid deck underneath.
        m.beam(
            high + up * -0.02,
            low + up * -0.02,
            (hx + over) * 2.0 - 0.02,
            0.07,
            rgb(120, 92, 68),
        );
        for r in 0..rows {
            let d = (r as f32 + 0.5) / rows as f32 * len;
            for c in 0..cols {
                let x = ((c as f32 + 0.5) / cols as f32 - 0.5) * (hx + over) * 2.0;
                let center = high + down * d + up * 0.045 + Vec3::X * x;
                let half_w = (hx + over) / cols as f32;
                let shade = tile * rng.range(0.80, 1.14);
                // A tile is a shallow arch in three facets.
                let a = down * (len / rows as f32 * 0.56);
                let arch = [(-1.0, -0.012), (-0.45, 0.032), (0.45, 0.032), (1.0, -0.012)];
                for w in arch.windows(2) {
                    let p0 = center + Vec3::X * w[0].0 * half_w + up * w[0].1;
                    let p1 = center + Vec3::X * w[1].0 * half_w + up * w[1].1;
                    let lift = up * 0.022;
                    let q = [p0 + a + lift, p1 + a + lift, p1 - a, p0 - a];
                    if s > 0.0 {
                        m.quad(q, shade);
                    } else {
                        m.quad([q[1], q[0], q[3], q[2]], shade);
                    }
                }
            }
        }
        for e in [-1.0, 1.0] {
            let x = Vec3::X * e * (hx + over + 0.02);
            m.beam(high + x, low + x, 0.045, 0.22, k.white);
        }
        m.block(
            low + v(0.0, -0.05, 0.0),
            v((hx + over) * 2.0, 0.16, 0.04),
            k.white,
        );
        // Gutter.
        let g = low + v(0.0, 0.0, s * 0.08);
        m.cylinder(
            g - Vec3::X * (hx + over),
            g + Vec3::X * (hx + over),
            0.055,
            0.055,
            8,
            rgb(206, 204, 198),
        );
    }
    m.cylinder(
        v(-hx - over, ridge + 0.05, 0.0),
        v(hx + over, ridge + 0.05, 0.0),
        0.085,
        0.085,
        10,
        tile * 0.85,
    );
}

fn house(p: &mut Prop, rng: &mut Rng) {
    let k = paint();
    let (hx, hz) = (5.5, 3.25);
    let (base, eave, ridge) = (0.42, 3.15, 5.55);
    p.solid.block(
        v(0.0, base * 0.5 - 0.1, 0.0),
        v(hx * 2.0 + 0.06, base + 0.2, hz * 2.0 + 0.06),
        k.stone,
    );
    for i in 0..46 {
        // Individual foundation stones along the front and back.
        let x = -hx + 0.2 + (i / 2) as f32 * 0.485;
        let z = if i % 2 == 0 { hz } else { -hz };
        let r = v(0.225, 0.17, 0.07) * rng.range(0.85, 1.05);
        p.solid.ellipsoid(
            Transform::from_xyz(x, 0.2, z),
            r,
            k.stone * rng.range(0.75, 1.2),
        );
    }
    let wall = eave - base;
    let at = |x: f32, z: f32| v(x, base, z);
    let gable = |a: f32| wall + (ridge - eave) * (1.0 - a.abs() / hz);
    let m = &mut p.solid;
    board_wall(
        m,
        rng,
        at(0.0, hz),
        Vec3::X,
        Vec3::Z,
        hx * 2.0,
        |_| wall,
        k.red,
    );
    board_wall(
        m,
        rng,
        at(0.0, -hz),
        -Vec3::X,
        -Vec3::Z,
        hx * 2.0,
        |_| wall,
        k.red,
    );
    board_wall(
        m,
        rng,
        at(hx, 0.0),
        -Vec3::Z,
        Vec3::X,
        hz * 2.0,
        gable,
        k.red,
    );
    board_wall(
        m,
        rng,
        at(-hx, 0.0),
        Vec3::Z,
        -Vec3::X,
        hz * 2.0,
        gable,
        k.red,
    );
    for (sx, sz) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        m.block(
            v(sx * hx, base + wall * 0.5, sz * hz),
            v(0.24, wall, 0.24),
            k.white,
        );
    }
    for s in [-1.0, 1.0] {
        m.block(
            v(0.0, base + 0.03, s * (hz + 0.03)),
            v(hx * 2.0, 0.09, 0.07),
            k.white,
        );
        m.block(
            v(s * (hx + 0.03), eave - 0.02, 0.0),
            v(0.06, 0.13, hz * 2.0),
            k.white,
        );
    }
    gable_roof(m, rng, hx, hz, eave, ridge, 0.42, k.roof);

    // Chimney.
    m.block(v(1.9, 5.45, -0.6), v(0.62, 1.7, 0.62), rgb(150, 84, 66));
    m.block(v(1.9, 6.32, -0.6), v(0.78, 0.14, 0.78), rgb(110, 104, 100));

    for x in [-4.2, -2.1, 3.0] {
        window(p, v(x, 1.95, hz), Vec3::X, Vec3::Z, 1.0, 1.15);
        window(p, v(x, 1.95, -hz), -Vec3::X, -Vec3::Z, 1.0, 1.15);
    }
    for s in [-1.0, 1.0] {
        for z in [-1.4, 1.4] {
            window(p, v(s * hx, 1.95, z), -Vec3::Z * s, Vec3::X * s, 0.95, 1.15);
        }
        window(
            p,
            v(s * hx, 3.95, 0.0),
            -Vec3::Z * s,
            Vec3::X * s,
            0.8,
            0.85,
        );
    }

    // Front door with a small porch roof.
    let door = v(0.55, base + 1.02, hz);
    p.solid.block(
        door + v(0.0, 0.0, 0.04),
        v(0.94, 2.04, 0.06),
        rgb(62, 98, 92),
    );
    for (dx, dy, w, h) in [(-0.22, -0.55, 0.3, 0.6), (0.22, -0.55, 0.3, 0.6)] {
        p.solid
            .block(door + v(dx, dy, 0.075), v(w, h, 0.02), rgb(74, 114, 106));
    }
    p.glass.block(
        door + v(0.0, 0.42, 0.075),
        v(0.56, 0.72, 0.02),
        rgb(70, 96, 112),
    );
    p.solid
        .block(door + v(0.0, 0.42, 0.085), v(0.035, 0.72, 0.03), k.white);
    p.solid
        .block(door + v(0.0, 0.42, 0.085), v(0.56, 0.035, 0.03), k.white);
    p.solid.ellipsoid(
        Transform::from_translation(door + v(0.38, -0.08, 0.12)),
        Vec3::splat(0.035),
        rgb(214, 172, 84),
    );
    for s in [-1.0, 1.0] {
        p.solid
            .block(door + v(s * 0.53, 0.04, 0.05), v(0.13, 2.14, 0.09), k.white);
        p.solid.block(
            v(0.55 + s * 0.98, 1.35, hz + 1.12),
            v(0.11, 2.4, 0.11),
            k.white,
        );
        p.solid.beam(
            v(0.55 + s * 0.98, 2.1, hz + 1.1),
            v(0.55 + s * 0.98, 2.52, hz + 0.65),
            0.07,
            0.07,
            k.white,
        );
    }
    p.solid
        .block(door + v(0.0, 1.12, 0.05), v(1.24, 0.14, 0.1), k.white);
    for s in [-1.0f32, 1.0] {
        let (hi, lo) = (
            v(0.55, 3.08, hz + 0.64),
            v(0.55 + s * 1.28, 2.52, hz + 0.64),
        );
        p.solid.beam(hi, lo, 1.35, 0.07, k.roof * 0.9);
        let f = Vec3::Z * 0.68;
        p.solid.beam(hi + f, lo + f, 0.05, 0.15, k.white);
    }
    p.solid
        .block(v(0.55, 2.56, hz + 1.12), v(2.1, 0.1, 0.1), k.white);
    // Doorstep.
    p.solid
        .block(v(0.55, 0.32, hz + 0.3), v(1.3, 0.2, 0.6), k.stone * 1.1);

    // Wooden terrace: x -4.6..4.6, z in front of the house.
    let (tx, z0, z1, top) = (4.6, hz + 0.02, hz + 3.15, 0.22);
    let planks = 24;
    for i in 0..planks {
        let w = (z1 - z0) / planks as f32;
        let z = z0 + (i as f32 + 0.5) * w;
        p.solid.block(
            v(0.0, top - 0.02, z),
            v(tx * 2.0, 0.04, w - 0.012),
            k.wood * rng.range(0.82, 1.12),
        );
    }
    p.solid.block(
        v(0.0, top * 0.5 - 0.09, (z0 + z1) * 0.5),
        v(tx * 2.0 - 0.06, top + 0.1, z1 - z0 - 0.06),
        k.wood * 0.5,
    );

    // White railing on both short sides and part of the front.
    let mut rail = |a: Vec3, b: Vec3| {
        let n = (a.distance(b) / 0.13) as i32;
        p.solid
            .beam(a + Vec3::Y * 0.74, b + Vec3::Y * 0.74, 0.09, 0.05, k.white);
        p.solid
            .beam(a + Vec3::Y * 0.12, b + Vec3::Y * 0.12, 0.05, 0.05, k.white);
        for i in 0..=n {
            let q = a.lerp(b, i as f32 / n as f32);
            let post = i == 0 || i == n;
            let (w, h) = if post { (0.1, 0.86) } else { (0.035, 0.72) };
            p.solid.block(q + Vec3::Y * h * 0.5, v(w, h, w), k.white);
        }
        let c = (a + b) * 0.5;
        let half = ((b - a).abs() * 0.5).max(Vec3::splat(0.05));
        p.colliders.push(Collider {
            center: c.xz(),
            shape: Shape::Box {
                half: half.xz(),
                yaw: 0.0,
            },
            bottom: 0.0,
            top: 1.05,
            blocks_camera: false,
        });
    };
    let z = z1 - 0.07;
    rail(v(-tx + 0.06, top, z0 + 0.1), v(-tx + 0.06, top, z));
    rail(v(-tx + 0.06, top, z), v(-1.9, top, z));
    rail(v(2.6, top, z), v(tx - 0.06, top, z));

    // Steps down to the lawn, between two pots of geraniums.
    for i in 0..2 {
        p.solid.block(
            v(0.35, 0.05 - 0.09 * i as f32, z1 + 0.14 + 0.24 * i as f32),
            v(3.6, 0.2, 0.3),
            k.wood * 0.95,
        );
    }
    for x in [-1.70, 2.40, -4.2, 4.2] {
        let at = v(x, top, z1 - 0.32);
        p.solid.lathe(
            at,
            &[
                (0.10, 0.0),
                (0.16, 0.22),
                (0.18, 0.22),
                (0.18, 0.27),
                (0.14, 0.26),
                (0.0, 0.25),
            ],
            20,
            rgb(178, 98, 66),
        );
        geranium(&mut p.leaves, rng, at + Vec3::Y * 0.36, 0.23);
    }
    // White roses climbing the porch.
    for s in [-1.0f32, 1.0] {
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let at = v(
                0.55 + s * (0.98 + 0.06 * (t * 9.0).sin()),
                0.5 + 2.1 * t,
                hz + 1.16,
            );
            climbing_rose(&mut p.leaves, rng, at, 0.17 + 0.09 * t);
        }
        for i in 0..4 {
            let t = (i as f32 + 0.5) / 4.0;
            let at = v(0.55 + s * 1.25 * (1.0 - t), 2.62 + 0.52 * t, hz + 1.28);
            climbing_rose(&mut p.leaves, rng, at, 0.22);
        }
    }

    // Window boxes full of flowers.
    for x in [-4.2, -2.1, 3.0] {
        let c = v(x, 1.22, hz + 0.2);
        p.solid.block(c, v(1.1, 0.2, 0.22), k.white);
        for _ in 0..34 {
            let q = c + v(rng.range(-0.5, 0.5), 0.08, rng.range(-0.08, 0.08));
            let f = if rng.unit() < 0.6 {
                Flower::Poppy
            } else {
                Flower::Daisy
            };
            flower(&mut p.leaves, rng, f, q, 0.75);
        }
    }

    p.block_collider((0.0, 0.0), (hx + 0.05, hz + 0.05), (-1.0, 4.6), true);
    p.block_collider(
        (0.0, (z0 + z1) * 0.5),
        (tx, (z1 - z0) * 0.5),
        (-1.0, top),
        false,
    );
    for s in [-1.0, 1.0] {
        p.block_collider(
            (0.55 + s * 0.98, hz + 1.12),
            (0.08, 0.08),
            (0.0, 2.5),
            false,
        );
    }
}

fn blossoms(m: &mut MeshBuilder, rng: &mut Rng, at: Vec3, r: f32, count: u32, size: f32, c: Vec3) {
    for _ in 0..count {
        let mut d = rng.direction();
        d.y = d.y * 0.7 + 0.35;
        d.z = d.z.abs() * 0.8 + 0.1;
        let d = d.normalize();
        let center = at + d * r;
        let side = d.any_orthonormal_vector();
        let c = c * rng.range(0.85, 1.05);
        for k in 0..6 {
            let a = k as f32 / 6.0 * std::f32::consts::TAU;
            let out = side * a.cos() + d.cross(side) * a.sin();
            m.leaf(
                center,
                (out + d * 0.5).normalize(),
                d.cross(out),
                size,
                size * 0.9,
                d,
                c,
                0.01,
            );
        }
    }
}

fn geranium(m: &mut MeshBuilder, rng: &mut Rng, at: Vec3, r: f32) {
    m.leaf_cloud(
        rng,
        at,
        Vec3::splat(r),
        260,
        (0.07, 0.065),
        rgb(40, 72, 30),
        rgb(110, 150, 66),
        0.01,
    );
    blossoms(m, rng, at, r * 1.02, 46, 0.026, rgb(226, 78, 116));
}

fn climbing_rose(m: &mut MeshBuilder, rng: &mut Rng, at: Vec3, r: f32) {
    m.leaf_cloud(
        rng,
        at,
        Vec3::splat(r),
        230,
        (0.06, 0.036),
        rgb(34, 62, 28),
        rgb(104, 140, 62),
        0.01,
    );
    blossoms(m, rng, at, r * 1.02, 13, 0.030, rgb(250, 244, 232));
}

fn shed(p: &mut Prop, rng: &mut Rng) {
    let k = paint();
    let (hx, hz) = (1.9, 1.4);
    let (eave, ridge) = (1.85, 2.75);
    let m = &mut p.solid;
    m.block(
        v(0.0, 0.02, 0.0),
        v(hx * 2.0 + 0.04, 0.2, hz * 2.0 + 0.04),
        k.stone,
    );
    let at = |x: f32, z: f32| v(x, 0.1, z);
    let wall = eave - 0.1;
    let gable = |a: f32| wall + (ridge - eave) * (1.0 - a.abs() / hz);
    board_wall(
        m,
        rng,
        at(0.0, hz),
        Vec3::X,
        Vec3::Z,
        hx * 2.0,
        |_| wall,
        k.red,
    );
    board_wall(
        m,
        rng,
        at(0.0, -hz),
        -Vec3::X,
        -Vec3::Z,
        hx * 2.0,
        |_| wall,
        k.red,
    );
    board_wall(
        m,
        rng,
        at(hx, 0.0),
        -Vec3::Z,
        Vec3::X,
        hz * 2.0,
        gable,
        k.red,
    );
    board_wall(
        m,
        rng,
        at(-hx, 0.0),
        Vec3::Z,
        -Vec3::X,
        hz * 2.0,
        gable,
        k.red,
    );
    for (sx, sz) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        m.block(
            v(sx * hx, 0.1 + wall * 0.5, sz * hz),
            v(0.15, wall, 0.15),
            k.white,
        );
    }
    gable_roof(m, rng, hx, hz, eave, ridge, 0.25, rgb(74, 72, 74));
    // Double door with diagonal braces.
    for s in [-1.0f32, 1.0] {
        let c = v(-0.55 + s * 0.4, 0.93, hz + 0.045);
        m.block(c, v(0.78, 1.6, 0.05), k.red * 0.72);
        for y in [-0.68, 0.68] {
            m.block(c + v(0.0, y, 0.035), v(0.76, 0.1, 0.03), k.white);
        }
        m.beam(
            c + v(-0.34, -0.62 * s, 0.035),
            c + v(0.34, 0.62 * s, 0.035),
            0.03,
            0.09,
            k.white,
        );
        m.block(
            c + v(-s * 0.32, 0.0, 0.06),
            v(0.03, 0.16, 0.05),
            rgb(40, 38, 38),
        );
    }
    window(p, v(1.15, 1.2, hz), Vec3::X, Vec3::Z, 0.62, 0.62);
    // A rake and a spade lean against the wall.
    let m = &mut p.solid;
    m.cylinder(
        v(hx + 0.42, 0.0, 0.3),
        v(hx + 0.08, 1.5, 0.36),
        0.016,
        0.016,
        7,
        k.wood,
    );
    m.cylinder(
        v(hx + 0.38, 0.3, -0.3),
        v(hx + 0.08, 1.3, -0.32),
        0.018,
        0.018,
        7,
        k.wood,
    );
    m.beam(
        v(hx + 0.44, 0.02, -0.3),
        v(hx + 0.37, 0.32, -0.3),
        0.2,
        0.012,
        rgb(96, 100, 106),
    );
    p.block_collider((0.0, 0.0), (hx + 0.05, hz + 0.05), (-1.0, 2.6), true);
}

fn crates(p: &mut Prop, rng: &mut Rng) {
    let k = paint();
    let mut one = |c: Vec3, s: Vec3| {
        let slats = 4;
        for i in 0..slats {
            let y = c.y - s.y * 0.5 + (i as f32 + 0.5) * s.y / slats as f32;
            let h = s.y / slats as f32 - 0.018;
            let shade = k.wood * rng.range(0.72, 1.05);
            for e in [-1.0, 1.0] {
                p.solid.block(
                    v(c.x, y, c.z + e * (s.z * 0.5 - 0.01)),
                    v(s.x, h, 0.022),
                    shade,
                );
                p.solid.block(
                    v(c.x + e * (s.x * 0.5 - 0.01), y, c.z),
                    v(0.022, h, s.z),
                    shade * 0.95,
                );
            }
        }
        for i in 0..6 {
            let x = c.x - s.x * 0.5 + (i as f32 + 0.5) * s.x / 6.0;
            let shade = k.wood * rng.range(0.85, 1.12);
            p.solid.block(
                v(x, c.y + s.y * 0.5 - 0.012, c.z),
                v(s.x / 6.0 - 0.012, 0.024, s.z),
                shade,
            );
        }
        for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            p.solid.block(
                v(
                    c.x + a * (s.x * 0.5 - 0.03),
                    c.y,
                    c.z + b * (s.z * 0.5 - 0.03),
                ),
                v(0.075, s.y, 0.075),
                k.wood * 0.7,
            );
        }
        p.colliders.push(Collider {
            center: c.xz(),
            shape: Shape::Box {
                half: s.xz() * 0.5,
                yaw: 0.0,
            },
            bottom: -0.5,
            top: c.y + s.y * 0.5,
            blocks_camera: false,
        });
    };
    one(v(-0.42, 0.24, 0.0), v(0.84, 0.48, 0.84));
    one(v(0.52, 0.45, 0.0), v(0.96, 0.90, 0.92));
}

fn sandpit(p: &mut Prop) {
    let k = paint();
    let h = 1.75;
    for (c, half) in [
        ((0.0, h), (h + 0.1, 0.1)),
        ((0.0, -h), (h + 0.1, 0.1)),
        ((h, 0.0), (0.1, h)),
        ((-h, 0.0), (0.1, h)),
    ] {
        p.solid.block(
            v(c.0, 0.08, c.1),
            v(half.0 * 2.0, 0.26, half.1 * 2.0),
            k.wood,
        );
        p.block_collider(c, half, (-0.5, 0.21), false);
    }
    // Bucket, spade and a proud sand castle.
    p.solid.lathe(
        v(-0.9, 0.0, 0.7),
        &[
            (0.0, 0.01),
            (0.09, 0.01),
            (0.125, 0.22),
            (0.14, 0.23),
            (0.125, 0.21),
            (0.08, 0.05),
        ],
        16,
        rgb(58, 122, 190),
    );
    p.solid.beam(
        v(-0.45, 0.02, 0.95),
        v(-0.2, 0.05, 0.75),
        0.03,
        0.02,
        rgb(226, 78, 58),
    );
    p.solid.beam(
        v(-0.2, 0.05, 0.75),
        v(-0.08, 0.02, 0.66),
        0.1,
        0.012,
        rgb(226, 78, 58),
    );
    let sand = rgb(214, 186, 142);
    for (x, z, r, y) in [
        (-0.7, -0.8, 0.2, 0.3),
        (-1.0, -0.62, 0.13, 0.2),
        (-0.98, -1.02, 0.13, 0.22),
        (-0.46, -1.05, 0.12, 0.19),
    ] {
        p.solid
            .lathe(v(x, 0.0, z), &[(r, 0.0), (r * 0.82, y), (0.0, y)], 14, sand);
        for i in 0..5 {
            let (s, c) = (i as f32 / 5.0 * TAU).sin_cos();
            p.solid.block(
                v(x + c * r * 0.68, y + 0.02, z + s * r * 0.68),
                v(0.045, 0.05, 0.045),
                sand,
            );
        }
    }
    p.solid.cylinder(
        v(-0.7, 0.3, -0.8),
        v(-0.7, 0.56, -0.8),
        0.006,
        0.006,
        5,
        k.white,
    );
    p.solid.quad(
        [
            v(-0.7, 0.45, -0.79),
            v(-0.54, 0.5, -0.79),
            v(-0.7, 0.55, -0.79),
            v(-0.7, 0.5, -0.79),
        ],
        rgb(222, 60, 48),
    );
}

fn veg_beds(p: &mut Prop, rng: &mut Rng) {
    let k = paint();
    for (row, x) in [-1.6f32, 0.0, 1.6].into_iter().enumerate() {
        let (hx, hz, top) = (0.5, 1.8, 0.24);
        for s in [-1.0, 1.0] {
            p.solid.block(
                v(x + s * hx, top * 0.5, 0.0),
                v(0.05, top, hz * 2.0),
                k.wood * 0.85,
            );
            p.solid.block(
                v(x, top * 0.5, s * hz),
                v(hx * 2.0 + 0.05, top, 0.05),
                k.wood * 0.85,
            );
        }
        p.solid.block(
            v(x, top * 0.5 - 0.02, 0.0),
            v(hx * 2.0 - 0.04, top - 0.04, hz * 2.0 - 0.04),
            rgb(84, 60, 42),
        );
        p.block_collider((x, 0.0), (hx + 0.02, hz + 0.02), (-0.5, top), false);
        for i in 0..14 {
            for side in [-0.24f32, 0.24] {
                let at = v(x + side, top - 0.02, -hz + 0.2 + i as f32 * 0.255)
                    + v(rng.range(-0.03, 0.03), 0.0, rng.range(-0.03, 0.03));
                match row {
                    0 => {
                        // Lettuce.
                        for q in 0..14 {
                            let a = q as f32 * 2.4;
                            let out = v(a.cos(), 0.25 + q as f32 * 0.11, a.sin()).normalize();
                            let c = rgb(96, 142, 48).lerp(rgb(172, 204, 92), q as f32 / 14.0);
                            p.leaves.leaf(
                                at,
                                out,
                                v(-a.sin(), 0.0, a.cos()),
                                0.15,
                                0.12,
                                (out + Vec3::Y).normalize(),
                                c,
                                0.006,
                            );
                        }
                    }
                    1 => {
                        // Carrots: feathery tops, orange shoulders.
                        p.solid.ellipsoid(
                            Transform::from_translation(at),
                            v(0.024, 0.03, 0.024),
                            rgb(232, 122, 38),
                        );
                        for q in 0..16 {
                            let a = q as f32 * 2.4;
                            let out = v(a.cos() * 0.4, 1.0, a.sin() * 0.4).normalize();
                            p.leaves.leaf(
                                at,
                                out,
                                v(-a.sin(), 0.0, a.cos()),
                                rng.range(0.16, 0.27),
                                0.02,
                                Vec3::Y,
                                rgb(98, 146, 58),
                                0.03,
                            );
                        }
                    }
                    _ => {
                        // Strawberries.
                        p.leaves.leaf_cloud(
                            rng,
                            at + Vec3::Y * 0.07,
                            v(0.12, 0.08, 0.12),
                            34,
                            (0.06, 0.055),
                            rgb(48, 84, 34),
                            rgb(118, 158, 66),
                            0.01,
                        );
                        for _ in 0..3 {
                            let a = rng.range(0.0, TAU);
                            p.leaves.ellipsoid(
                                Transform::from_translation(
                                    at + v(a.cos() * 0.12, 0.045, a.sin() * 0.12),
                                ),
                                v(0.017, 0.022, 0.017),
                                rgb(212, 30, 34),
                            );
                        }
                    }
                }
            }
        }
    }
}

fn chair(p: &mut Prop, at: Vec3, yaw: f32, c: Vec3) {
    let t = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
    let mut part = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32| {
        let mut q = t;
        q.translation = t.transform_point(v(x, y, z));
        p.solid.boxed(q, v(sx, sy, sz) * 0.5, c);
    };
    for i in 0..4 {
        part(0.0, 0.44, -0.165 + i as f32 * 0.11, 0.44, 0.025, 0.095);
        part(-0.165 + i as f32 * 0.11, 0.70, 0.22, 0.05, 0.46, 0.022);
    }
    part(0.0, 0.93, 0.22, 0.46, 0.07, 0.03);
    for (x, z) in [(-0.19, -0.19), (0.19, -0.19), (-0.19, 0.2), (0.19, 0.2)] {
        part(x, 0.22, z, 0.04, 0.44, 0.04);
    }
    p.round_collider((at.x, at.z), 0.24, (0.0, 0.95));
}

fn table(p: &mut Prop) {
    let k = paint();
    p.solid.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.70),
            (0.55, 0.70),
            (0.57, 0.72),
            (0.55, 0.74),
            (0.0, 0.74),
        ],
        32,
        k.white,
    );
    p.solid.cylinder(
        v(0.0, 0.04, 0.0),
        v(0.0, 0.7, 0.0),
        0.045,
        0.045,
        12,
        k.white,
    );
    for i in 0..3 {
        let (s, c) = (i as f32 / 3.0 * TAU).sin_cos();
        p.solid.beam(
            v(0.0, 0.12, 0.0),
            v(c * 0.36, 0.02, s * 0.36),
            0.05,
            0.04,
            k.white,
        );
    }
    // Coffee time: a pot, cups and cinnamon buns.
    p.solid.lathe(
        v(0.05, 0.74, -0.1),
        &[
            (0.075, 0.0),
            (0.085, 0.09),
            (0.05, 0.18),
            (0.055, 0.2),
            (0.0, 0.215),
        ],
        18,
        rgb(58, 96, 142),
    );
    p.solid.beam(
        v(0.12, 0.82, -0.1),
        v(0.2, 0.92, -0.1),
        0.02,
        0.02,
        rgb(58, 96, 142),
    );
    for (x, z) in [(-0.28, 0.12), (0.26, 0.22)] {
        p.solid.lathe(
            v(x, 0.74, z),
            &[
                (0.075, 0.004),
                (0.08, 0.012),
                (0.03, 0.008),
                (0.03, 0.012),
                (0.042, 0.07),
                (0.036, 0.07),
                (0.02, 0.02),
            ],
            16,
            k.white,
        );
    }
    p.solid.lathe(
        v(-0.12, 0.74, -0.28),
        &[(0.10, 0.0), (0.15, 0.02), (0.14, 0.024), (0.0, 0.012)],
        20,
        rgb(206, 220, 226),
    );
    for (x, z) in [(-0.18, -0.3), (-0.07, -0.24), (-0.08, -0.34)] {
        p.solid.ellipsoid(
            Transform::from_xyz(x, 0.775, z),
            v(0.048, 0.026, 0.048),
            rgb(184, 118, 58),
        );
    }
    p.colliders.push(Collider {
        center: Vec2::ZERO,
        shape: Shape::Cylinder { radius: 0.5 },
        bottom: 0.0,
        top: 0.74,
        blocks_camera: false,
    });
    let c = rgb(120, 158, 160);
    chair(p, v(-0.92, 0.0, 0.1), PI * 0.5 + PI, c);
    chair(p, v(0.92, 0.0, -0.05), PI * 0.5, c);
}

fn bench(p: &mut Prop) {
    let k = paint();
    let c = k.wood * 0.9;
    for i in 0..4 {
        p.solid.block(
            v(0.0, 0.43, -0.18 + i as f32 * 0.115),
            v(1.5, 0.035, 0.1),
            c,
        );
    }
    for i in 0..3 {
        p.solid.block(
            v(0.0, 0.58 + i as f32 * 0.13, -0.25 - i as f32 * 0.02),
            v(1.5, 0.1, 0.03),
            c,
        );
    }
    for x in [-0.62, 0.62] {
        p.solid
            .block(v(x, 0.21, 0.13), v(0.07, 0.42, 0.07), c * 0.8);
        p.solid
            .beam(v(x, 0.0, -0.18), v(x, 0.9, -0.3), 0.07, 0.07, c * 0.8);
        p.solid
            .block(v(x, 0.62, -0.02), v(0.07, 0.04, 0.46), c * 0.8);
        p.solid.block(v(x, 0.52, 0.14), v(0.06, 0.2, 0.06), c * 0.8);
    }
    p.block_collider((0.0, 0.0), (0.75, 0.24), (0.0, 0.45), false);
    p.block_collider((0.0, -0.27), (0.75, 0.05), (0.0, 0.95), false);
}

fn flagpole(p: &mut Prop) {
    let k = paint();
    p.solid.lathe(
        Vec3::ZERO,
        &[(0.28, -0.1), (0.26, 0.14), (0.0, 0.16)],
        16,
        k.stone,
    );
    p.solid
        .cylinder(Vec3::ZERO, v(0.0, 7.6, 0.0), 0.055, 0.03, 12, k.white);
    p.solid.ellipsoid(
        Transform::from_xyz(0.0, 7.66, 0.0),
        Vec3::splat(0.075),
        rgb(222, 178, 70),
    );
    // A long blue and yellow pennant that flutters in the wind shader.
    let n = 26;
    let len = 2.7;
    for (y0, y1, c) in [(0.0, 1.0, rgb(24, 92, 160)), (-1.0, 0.0, rgb(250, 204, 40))] {
        let mut last: Option<u32> = None;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let w = 0.17 * (1.0 - t);
            let x = 0.05 + t * len;
            let drop = -0.55 * t * t;
            let z = (t * 9.0).sin() * 0.10 * t;
            let a = p.leaves.vertex_bend(
                v(x, 7.2 + drop + y0 * w, z),
                Vec3::Z,
                Vec2::ZERO,
                c,
                0.18 * t,
            );
            p.leaves.vertex_bend(
                v(x, 7.2 + drop + y1 * w, z),
                Vec3::Z,
                Vec2::ZERO,
                c,
                0.18 * t,
            );
            if let Some(b) = last {
                p.leaves.indices.extend([b, a, a + 1, b, a + 1, b + 1]);
            }
            last = Some(a);
        }
    }
    p.round_collider((0.0, 0.0), 0.2, (-0.5, 8.0));
}

fn birdhouse(p: &mut Prop) {
    let k = paint();
    p.solid.cylinder(
        v(0.0, -0.1, 0.0),
        v(0.0, 2.1, 0.0),
        0.045,
        0.04,
        10,
        k.wood * 0.8,
    );
    p.solid
        .block(v(0.0, 2.27, 0.0), v(0.26, 0.34, 0.24), rgb(74, 122, 148));
    for s in [-1.0f32, 1.0] {
        p.solid
            .beam(v(0.0, 2.56, 0.0), v(s * 0.22, 2.4, 0.0), 0.36, 0.025, k.red);
    }
    p.solid.cylinder(
        v(0.0, 2.3, 0.10),
        v(0.0, 2.3, 0.123),
        0.042,
        0.042,
        16,
        rgb(22, 18, 16),
    );
    p.solid
        .cylinder(v(0.0, 2.2, 0.1), v(0.0, 2.2, 0.19), 0.01, 0.01, 6, k.wood);
    p.round_collider((0.0, 0.0), 0.08, (-0.5, 2.6));
}

fn water_bowl(p: &mut Prop) {
    p.solid.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.0),
            (0.19, 0.0),
            (0.155, 0.095),
            (0.142, 0.095),
            (0.12, 0.03),
        ],
        28,
        rgb(196, 202, 208),
    );
    p.glass.lathe(
        Vec3::ZERO,
        &[(0.137, 0.075), (0.0, 0.075)],
        28,
        rgb(108, 148, 166),
    );
}

fn hose(p: &mut Prop) {
    let c = rgb(62, 132, 78);
    let pts: Vec<_> = (0..150)
        .map(|i| {
            let t = i as f32 / 149.0;
            let a = t * TAU * 5.0;
            let r = 0.27 + 0.03 * (t * 9.0).sin();
            (v(a.cos() * r, 0.03 + t * 0.12, a.sin() * r), 0.016)
        })
        .chain((1..24).map(|i| {
            let t = i as f32 / 23.0;
            (
                v(
                    0.27 + t * 1.1,
                    0.15 - 0.13 * (t * 3.0).min(1.0),
                    (t * 6.0).sin() * 0.22,
                ),
                0.016,
            )
        }))
        .collect();
    p.solid.tube(&pts, 7, |_, _| c);
    p.solid.cylinder(
        v(1.37, 0.02, -0.06),
        v(1.52, 0.03, -0.1),
        0.022,
        0.012,
        8,
        rgb(232, 178, 48),
    );
}

fn toy_bone(p: &mut Prop) {
    let c = rgb(224, 92, 84);
    p.solid
        .cylinder(v(-0.1, 0.045, 0.0), v(0.1, 0.045, 0.0), 0.026, 0.026, 12, c);
    for (x, z) in [
        (-0.115, -0.03),
        (-0.115, 0.03),
        (0.115, -0.03),
        (0.115, 0.03),
    ] {
        p.solid
            .ellipsoid(Transform::from_xyz(x, 0.045, z), Vec3::splat(0.04), c);
    }
}

fn toy_rope(p: &mut Prop) {
    let pts: Vec<_> = (0..40)
        .map(|i| {
            let t = i as f32 / 39.0;
            let knot = if !(0.12..=0.88).contains(&t) {
                0.022
            } else {
                0.0
            };
            (
                v((t - 0.5) * 0.5, 0.035, (t * 4.0).sin() * 0.06),
                0.02 + knot,
            )
        })
        .collect();
    p.solid.tube(&pts, 10, |t, f| {
        if ((t * 14.0 + f * 2.0).fract()) < 0.5 {
            rgb(236, 230, 214)
        } else {
            rgb(56, 104, 170)
        }
    });
}

fn wheelbarrow(p: &mut Prop) {
    let green = rgb(66, 112, 84);
    let steel = rgb(70, 72, 76);
    let m = &mut p.solid;
    // Tub: four slanted sides and a floor.
    let (lo, hi) = (
        [(-0.2, -0.3), (0.2, -0.3), (0.2, 0.25), (-0.2, 0.25)],
        [(-0.32, -0.5), (0.32, -0.5), (0.32, 0.38), (-0.32, 0.38)],
    );
    for i in 0..4 {
        let j = (i + 1) % 4;
        let q = [
            v(lo[i].0, 0.32, lo[i].1),
            v(hi[i].0, 0.62, hi[i].1),
            v(hi[j].0, 0.62, hi[j].1),
            v(lo[j].0, 0.32, lo[j].1),
        ];
        m.quad(q, green);
        m.quad([q[3], q[2], q[1], q[0]], green * 0.7);
    }
    m.block(v(0.0, 0.32, -0.02), v(0.4, 0.02, 0.55), green * 0.8);
    m.ellipsoid(
        Transform::from_xyz(0.0, 0.50, -0.05),
        v(0.27, 0.14, 0.36),
        rgb(82, 58, 40),
    );
    for s in [-1.0f32, 1.0] {
        m.beam(
            v(s * 0.08, 0.2, -0.62),
            v(s * 0.27, 0.5, 0.95),
            0.035,
            0.035,
            rgb(176, 138, 98),
        );
        m.beam(
            v(s * 0.2, 0.34, 0.2),
            v(s * 0.24, 0.0, 0.34),
            0.03,
            0.03,
            steel,
        );
    }
    let wheel: Vec<_> = (0..=24)
        .map(|i| {
            let (s, c) = (i as f32 / 24.0 * TAU).sin_cos();
            (v(0.0, 0.19 + c * 0.155, -0.64 + s * 0.155), 0.036)
        })
        .collect();
    m.tube(&wheel, 8, |_, _| rgb(44, 42, 42));
    m.cylinder(
        v(-0.03, 0.19, -0.64),
        v(0.03, 0.19, -0.64),
        0.12,
        0.12,
        14,
        rgb(196, 60, 46),
    );
    p.round_collider((0.0, -0.1), 0.42, (0.0, 0.66));
}

fn lamp(p: &mut Prop) {
    let black = rgb(44, 46, 48);
    p.solid.cylinder(
        v(0.0, -0.1, 0.0),
        v(0.0, 0.62, 0.0),
        0.026,
        0.022,
        10,
        black,
    );
    p.solid.lathe(
        v(0.0, 0.62, 0.0),
        &[(0.07, 0.0), (0.075, 0.02), (0.0, 0.02)],
        14,
        black,
    );
    p.solid.lathe(
        v(0.0, 0.64, 0.0),
        &[(0.055, 0.0), (0.065, 0.13)],
        14,
        rgb(250, 236, 196),
    );
    p.solid.lathe(
        v(0.0, 0.77, 0.0),
        &[(0.11, 0.0), (0.02, 0.07), (0.0, 0.09)],
        14,
        black,
    );
    p.round_collider((0.0, 0.0), 0.07, (-0.2, 0.9));
}

/// One straight run of white picket fence following the ground.
pub fn fence(m: &mut MeshBuilder, a: Vec2, b: Vec2, height: impl Fn(Vec2) -> f32, rng: &mut Rng) {
    let k = paint();
    let len = a.distance(b);
    let dir = (b - a) / len;
    let n = (len / 0.135).round() as i32;
    let yaw = (-dir.y).atan2(dir.x);
    let rot = Quat::from_rotation_y(yaw);
    let out = Vec3::new(-dir.y, 0.0, dir.x) * 0.028;
    for i in 0..n {
        let q = a + dir * ((i as f32 + 0.5) * len / n as f32);
        let y = height(q);
        let h = rng.range(0.86, 0.885);
        let c = k.white * rng.range(0.90, 1.03);
        let t = Transform::from_xyz(q.x, y + 0.06 + h * 0.5, q.y).with_rotation(rot);
        m.boxed(t, Vec3::new(0.041, h * 0.5, 0.011), c);
        // Pointed top.
        let p = |x: f32, y: f32, z: f32| t.transform_point(Vec3::new(x, h * 0.5 + y, z));
        for s in [-1.0f32, 1.0] {
            let (l, r) = (p(-0.041 * s, 0.0, 0.011 * s), p(0.041 * s, 0.0, 0.011 * s));
            let tip = p(0.0, 0.055, 0.011 * s);
            m.quad([l, r, tip, tip.lerp(l, 0.01)], c);
        }
    }
    let posts = (len / 2.0).round() as i32;
    for i in 0..posts {
        let (q0, q1) = (
            a + dir * (i as f32 * len / posts as f32),
            a + dir * ((i + 1) as f32 * len / posts as f32),
        );
        let (g0, g1) = (
            Vec3::new(q0.x, height(q0), q0.y) - out,
            Vec3::new(q1.x, height(q1), q1.y) - out,
        );
        for y in [0.28, 0.72] {
            m.beam(
                g0 + Vec3::Y * y,
                g1 + Vec3::Y * y,
                0.03,
                0.08,
                k.white * 0.94,
            );
        }
        let t = Transform::from_translation(g0 + Vec3::Y * 0.45 - out).with_rotation(rot);
        m.boxed(t, Vec3::new(0.05, 0.55, 0.05), k.white * 0.96);
        m.boxed(
            Transform::from_translation(g0 + Vec3::Y * 1.01 - out).with_rotation(rot),
            Vec3::new(0.068, 0.018, 0.068),
            k.white,
        );
    }
}

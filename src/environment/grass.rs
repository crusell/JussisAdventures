//! Real blades of grass, grouped in square chunks so that everything behind
//! the camera is skipped.

use super::{
    plants::{Flower, flower},
    terrain::Terrain,
};
use crate::{
    core::{
        config::WorldDef,
        math::{Rng, fbm2, smoothstep},
    },
    physics::CollisionWorld,
    rendering::mesh_builder::MeshBuilder,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const CHUNK: f32 = 6.0;
/// How far the meadow with real blades reaches beyond the fence.
const MEADOW: f32 = 15.0;

/// How far away the extra blades are still drawn.
pub const NEAR: f32 = 15.0;

pub struct Chunk {
    pub mesh: Mesh,
    /// Extra blades that are only worth drawing close to the camera.
    pub near_only: bool,
}

pub fn chunks(def: &WorldDef, world: &CollisionWorld, density: f32) -> Vec<Chunk> {
    let t = &world.terrain;
    let reach = Vec2::from(def.half_size) + Vec2::splat(MEADOW);
    let n = (reach * 2.0 / CHUNK).ceil().as_ivec2();
    let mut out = Vec::new();
    for cz in 0..n.y {
        for cx in 0..n.x {
            let corner = Vec2::new(cx as f32, cz as f32) * CHUNK - reach;
            let seed = def.seed ^ ((cx as u64) << 32 | cz as u64).wrapping_mul(0x9E37_79B9);
            let mut layers = [MeshBuilder::default(), MeshBuilder::default()];
            chunk(&mut layers, t, world, corner, density, &mut Rng::new(seed));
            for (m, near_only) in layers.into_iter().zip([false, true]) {
                if !m.indices.is_empty() {
                    out.push(Chunk {
                        mesh: m.build(),
                        near_only,
                    });
                }
            }
        }
    }
    out
}

fn chunk(
    [far, near]: &mut [MeshBuilder; 2],
    t: &Terrain,
    world: &CollisionWorld,
    corner: Vec2,
    density: f32,
    rng: &mut Rng,
) {
    let middle = t.outside(corner + Vec2::splat(CHUNK * 0.5));
    let per_m2 = if middle < 3.0 { 620.0 } else { 170.0 } * density;
    // Fewer blades are made a little wider so the lawn stays closed.
    let widen = density.clamp(0.25, 1.0).powf(-0.5);
    for i in 0..(per_m2 * CHUNK * CHUNK) as u32 {
        let m = if i % 5 < 2 { &mut *far } else { &mut *near };
        let p = corner + Vec2::new(rng.unit(), rng.unit()) * CHUNK;
        let s = t.surface(p);
        if rng.unit() > s.grass() * 1.25 - 0.25 {
            continue;
        }
        let out = t.outside(p);
        let h = t.height(p);
        // Grass grows taller around things the lawn mower cannot reach.
        let mut near = 1.0f32;
        let mut inside = false;
        for c in &world.colliders {
            if c.bottom < h + 0.3 {
                let d = c.distance(p).0;
                inside |= d < -0.02;
                near = near.min(d);
            }
        }
        if inside {
            continue;
        }
        let tuft = 1.0 - smoothstep(0.02, 0.38, near);
        let patch = fbm2(p * 0.5, 2);
        let lawn = 0.058 + 0.050 * patch + 0.13 * tuft * rng.range(0.4, 1.0);
        let meadow = 0.20 + 0.30 * patch;
        let height = (lawn + (meadow - lawn) * s.wild) * rng.range(0.65, 1.25);
        let width = (0.0145 + 0.006 * s.wild) * rng.range(0.8, 1.3) * widen;
        blade(
            m,
            rng,
            Vec3::new(p.x, h - 0.01, p.y),
            height,
            width,
            t.grass_color(p),
            out,
        );
    }

    // Wild flowers: a sprinkling in the lawn, a feast outside the fence.
    let clump = |p: Vec2| fbm2(p * 0.23 + Vec2::splat(40.0), 2);
    let tries = if middle < 0.0 { 60 } else { 150 };
    for _ in 0..tries {
        let p = corner + Vec2::new(rng.unit(), rng.unit()) * CHUNK;
        let s = t.surface(p);
        let wild = s.wild > 0.5;
        if s.grass() < 0.95
            || clump(p) < if wild { 0.44 } else { 0.55 }
            || world.colliders.iter().any(|c| c.distance(p).0 < 0.08)
        {
            continue;
        }
        let kind = match (wild, (rng.unit() * 10.0) as u32) {
            (false, 0..=6) => Flower::Daisy,
            (false, _) => Flower::Buttercup,
            (true, 0..=2) => Flower::Daisy,
            (true, 3..=4) => Flower::Buttercup,
            (true, 5..=6) => Flower::Bluebell,
            (true, 7) => Flower::Poppy,
            (true, _) => Flower::Lupin,
        };
        let scale = if wild { 1.55 } else { 0.62 };
        let scale = if kind == Flower::Lupin { 1.0 } else { scale };
        flower(far, rng, kind, Vec3::new(p.x, t.height(p), p.y), scale);
    }
}

/// One curved blade: five vertices, three triangles.
fn blade(m: &mut MeshBuilder, rng: &mut Rng, at: Vec3, h: f32, w: f32, color: Vec3, out: f32) {
    let (s, c) = rng.range(0.0, TAU).sin_cos();
    let side = Vec3::new(c, 0.0, s) * w * 0.5;
    let lean = Vec3::new(-s, 0.0, c) * h * rng.range(0.15, 0.6);
    let mid = at + Vec3::Y * h * 0.55 + lean * 0.35;
    let tip = at + Vec3::Y * h + lean;
    // Mostly upward normals light the lawn evenly, like the ground beneath it.
    let n = (Vec3::Y * 1.6 + Vec3::new(-s, 0.0, c) * 0.5).normalize();
    let dry = rng.unit();
    let tint = color * rng.range(0.8, 1.22);
    let tint = if dry > 0.95 && out > 0.0 {
        tint.lerp(Vec3::new(0.50, 0.42, 0.18), 0.6)
    } else {
        tint
    };
    let bend = h * 0.42;
    let i = m.vertex_bend(at - side, n, Vec2::ZERO, tint * 0.52, 0.0);
    m.vertex_bend(at + side, n, Vec2::ZERO, tint * 0.52, 0.0);
    m.vertex_bend(mid - side * 0.8, n, Vec2::ZERO, tint * 0.98, bend * 0.4);
    m.vertex_bend(mid + side * 0.8, n, Vec2::ZERO, tint * 0.98, bend * 0.4);
    m.vertex_bend(tip, n, Vec2::ZERO, tint * 1.32, bend);
    m.indices
        .extend([i, i + 1, i + 2, i + 1, i + 3, i + 2, i + 2, i + 3, i + 4]);
}

//! Simple, predictable collision for a dog-sized character.
//!
//! The world is a height function plus upright cylinders and boxes. That is
//! all this game needs so far, it is deterministic, and it can be tested
//! without opening a window. See docs/decisions/0002-own-character-controller.md.

use crate::environment::terrain::Terrain;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Cylinder { radius: f32 },
    Box { half: Vec2, yaw: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Collider {
    pub center: Vec2,
    pub shape: Shape,
    pub bottom: f32,
    pub top: f32,
    /// Large solid things push the camera closer; thin things do not.
    pub blocks_camera: bool,
}

impl Collider {
    /// Signed distance from the outline seen from above, and the outward direction.
    pub fn distance(&self, p: Vec2) -> (f32, Vec2) {
        let d = p - self.center;
        match self.shape {
            Shape::Cylinder { radius } => {
                let len = d.length();
                let n = if len > 1e-5 { d / len } else { Vec2::X };
                (len - radius, n)
            }
            Shape::Box { half, yaw } => {
                let (s, c) = yaw.sin_cos();
                // World to local, matching a Bevy rotation around +Y.
                let l = Vec2::new(c * d.x - s * d.y, s * d.x + c * d.y);
                let q = l.abs() - half;
                let sign = Vec2::new(l.x.signum(), l.y.signum());
                let (dist, n) = if q.x > 0.0 && q.y > 0.0 {
                    (q.length(), q.normalize() * sign)
                } else if q.x > q.y {
                    (q.x, Vec2::new(sign.x, 0.0))
                } else {
                    (q.y, Vec2::new(0.0, sign.y))
                };
                (dist, Vec2::new(c * n.x + s * n.y, -s * n.x + c * n.y))
            }
        }
    }
}

/// Everything solid in the current world.
#[derive(Resource, Clone)]
pub struct CollisionWorld {
    pub terrain: Terrain,
    pub colliders: Vec<Collider>,
}

impl CollisionWorld {
    /// Highest surface under `p` that is not above `max_y`.
    pub fn ground(&self, p: Vec2, max_y: f32) -> f32 {
        self.colliders
            .iter()
            .filter(|c| c.top <= max_y && c.distance(p).0 <= 0.0)
            .fold(self.terrain.height(p), |h, c| h.max(c.top))
    }

    /// Pushes a circle out of everything it cannot step onto.
    pub fn push_out(&self, mut p: Vec2, radius: f32, feet: f32, head: f32, step: f32) -> Vec2 {
        for _ in 0..4 {
            let mut moved = false;
            for c in &self.colliders {
                if c.top <= feet + step || c.bottom >= head {
                    continue;
                }
                let (dist, n) = c.distance(p);
                if dist < radius - 1e-4 {
                    p += n * (radius - dist);
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        p
    }

    /// How far a camera can travel from `from` along `dir` before hitting something big.
    pub fn camera_clearance(&self, from: Vec3, dir: Vec3, max: f32) -> f32 {
        const MARGIN: f32 = 0.22;
        let step = 0.08;
        let mut t = 0.0;
        while t < max {
            let p = from + dir * t;
            let flat = p.xz();
            let blocked = p.y < self.terrain.height(flat) + 0.12
                || self.colliders.iter().any(|c| {
                    c.blocks_camera
                        && p.y > c.bottom - MARGIN
                        && p.y < c.top + MARGIN
                        && c.distance(flat).0 < MARGIN
                });
            if blocked {
                return (t - step).max(0.0);
            }
            t += step;
        }
        max
    }
}

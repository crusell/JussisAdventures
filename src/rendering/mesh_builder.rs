//! A small toolbox for building shapes in code: boxes, tubes, blobs, leaves.
//! Colours are linear RGB and are stored on the vertices.

use crate::core::math::{Rng, fbm};
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

#[derive(Default, Clone)]
pub struct MeshBuilder {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl MeshBuilder {
    pub fn vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2, c: Vec3) -> u32 {
        self.vertex_bend(p, n, uv, c, 0.0)
    }

    /// `bend` (stored in alpha) tells the foliage shader how far wind may move it.
    pub fn vertex_bend(&mut self, p: Vec3, n: Vec3, uv: Vec2, c: Vec3, bend: f32) -> u32 {
        self.positions.push(p.into());
        self.normals.push(n.into());
        self.uvs.push(uv.into());
        self.colors.push([c.x, c.y, c.z, bend]);
        self.positions.len() as u32 - 1
    }

    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    /// Flat four-sided face, corners counter-clockwise seen from the front.
    pub fn quad(&mut self, corners: [Vec3; 4], c: Vec3) {
        let n = (corners[1] - corners[0])
            .cross(corners[3] - corners[0])
            .normalize_or_zero();
        let w = corners[0].distance(corners[1]);
        let h = corners[0].distance(corners[3]);
        // Wood grain runs along the longest side.
        let uv = |a: f32, b: f32| {
            let (u, v) = (a * w, b * h);
            let o = (corners[0].x + corners[0].z) * 0.37 + corners[0].y * 0.21;
            if w > h {
                Vec2::new(v * 1.3 + o, u * 0.22 + o)
            } else {
                Vec2::new(u * 1.3 + o, v * 0.22 + o)
            }
        };
        let i = self.vertex(corners[0], n, uv(0.0, 0.0), c);
        self.vertex(corners[1], n, uv(1.0, 0.0), c);
        self.vertex(corners[2], n, uv(1.0, 1.0), c);
        self.vertex(corners[3], n, uv(0.0, 1.0), c);
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    pub fn boxed(&mut self, t: Transform, half: Vec3, c: Vec3) {
        for axis in 0..3 {
            for s in [-1.0f32, 1.0] {
                let mut n = Vec3::ZERO;
                n[axis] = s;
                let mut u = Vec3::ZERO;
                u[(axis + 1) % 3] = 1.0;
                let v = n.cross(u);
                let at = |a: f32, b: f32| t.transform_point((n + u * a + v * b) * half);
                self.quad(
                    [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                    c,
                );
            }
        }
    }

    /// Axis-aligned box from its centre and full size.
    pub fn block(&mut self, center: Vec3, size: Vec3, c: Vec3) {
        self.boxed(Transform::from_translation(center), size * 0.5, c);
    }

    /// Straight beam between two points.
    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, height: f32, c: Vec3) {
        let d = b - a;
        let t = Transform::from_translation((a + b) * 0.5).looking_to(
            d.normalize(),
            if d.normalize().y.abs() > 0.99 {
                Vec3::X
            } else {
                Vec3::Y
            },
        );
        self.boxed(t, Vec3::new(width, height, d.length()) * 0.5, c);
    }

    /// Smooth tube through a list of points with a radius each, ends closed.
    pub fn tube(
        &mut self,
        pts: &[(Vec3, f32)],
        sides: u32,
        mut color: impl FnMut(f32, f32) -> Vec3,
    ) {
        let mut frame = Vec3::X;
        let mut along = 0.0;
        let base = self.positions.len() as u32;
        for (k, &(p, r)) in pts.iter().enumerate() {
            let next = pts[(k + 1).min(pts.len() - 1)].0;
            let prev = pts[k.saturating_sub(1)].0;
            let dir = (next - prev).normalize_or(Vec3::Y);
            frame = (frame - dir * frame.dot(dir)).normalize_or(dir.any_orthonormal_vector());
            let side = dir.cross(frame);
            along += p.distance(prev);
            for s in 0..=sides {
                let f = s as f32 / sides as f32;
                let (sn, cs) = (f * TAU).sin_cos();
                let n = frame * cs + side * sn;
                let c = color(k as f32 / (pts.len() - 1) as f32, f);
                self.vertex(p + n * r, n, Vec2::new(f * 1.5, along * 0.5), c);
            }
        }
        let w = sides + 1;
        for k in 0..pts.len() as u32 - 1 {
            for s in 0..sides {
                let a = base + k * w + s;
                self.indices
                    .extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]);
            }
        }
        for (end, sign) in [(0usize, -1.0f32), (pts.len() - 1, 1.0)] {
            let dir = if end == 0 {
                pts[1].0 - pts[0].0
            } else {
                pts[end].0 - pts[end - 1].0
            };
            let n = dir.normalize_or(Vec3::Y) * sign;
            let c = color(end as f32 / (pts.len() - 1) as f32, 0.0);
            let m = self.vertex(pts[end].0, n, Vec2::ZERO, c);
            for s in 0..=sides {
                let q = self.positions[(base + end as u32 * w + s) as usize];
                self.vertex(q.into(), n, Vec2::new(q[0], q[2]), c);
                if s > 0 {
                    let (a, b) = (m + s, m + s + 1);
                    self.indices
                        .extend(if sign > 0.0 { [m, a, b] } else { [m, b, a] });
                }
            }
        }
    }

    pub fn cylinder(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, sides: u32, c: Vec3) {
        self.tube(&[(a, r0), (b, r1)], sides, |_, _| c);
    }

    /// Lathe: a profile of (radius, height) spun around the up axis.
    pub fn lathe(&mut self, at: Vec3, profile: &[(f32, f32)], sides: u32, c: Vec3) {
        for w in profile.windows(2) {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            let slope = Vec2::new(y1 - y0, r0 - r1).normalize_or_zero();
            let base = self.positions.len() as u32;
            for s in 0..=sides {
                let (sn, cs) = (s as f32 / sides as f32 * TAU).sin_cos();
                let n = Vec3::new(cs * slope.x, slope.y, sn * slope.x);
                for (r, y) in [(r0, y0), (r1, y1)] {
                    self.vertex(
                        at + Vec3::new(cs * r, y, sn * r),
                        n,
                        Vec2::new(s as f32 * 0.1, y),
                        c,
                    );
                }
                if s > 0 {
                    let a = base + (s - 1) * 2;
                    self.indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
                }
            }
        }
    }

    /// Rounded lump. `shape` returns the surface point for a direction;
    /// normals are measured from the resulting surface.
    pub fn blob(
        &mut self,
        rings: u32,
        segments: u32,
        shape: impl Fn(Vec3) -> Vec3,
        color: impl Fn(Vec3, Vec3) -> Vec3,
    ) {
        let dir = |i: f32, j: f32| {
            let (sp, cp) = (i / rings as f32 * std::f32::consts::PI).sin_cos();
            let (st, ct) = (j / segments as f32 * TAU).sin_cos();
            Vec3::new(sp * ct, cp, sp * st)
        };
        let base = self.positions.len() as u32;
        for i in 0..=rings {
            for j in 0..=segments {
                let d = dir(i as f32, j as f32);
                let p = shape(d);
                let t = d.any_orthonormal_vector();
                let b = d.cross(t);
                let e = 0.02;
                let n = (shape((d + t * e).normalize()) - p)
                    .cross(shape((d + b * e).normalize()) - p)
                    .normalize_or(d);
                let n = if n.dot(d) < 0.0 { -n } else { n };
                self.vertex(
                    p,
                    n,
                    Vec2::new(p.x + p.z * 0.6, p.y + p.z * 0.4),
                    color(p, n),
                );
            }
        }
        let w = segments + 1;
        for i in 0..rings {
            for j in 0..segments {
                let a = base + i * w + j;
                self.indices
                    .extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]);
            }
        }
    }

    pub fn ellipsoid(&mut self, t: Transform, half: Vec3, c: Vec3) {
        self.blob(12, 16, |d| t.transform_point(d * half), |_, _| c);
    }

    /// A pointed leaf made of two triangles folded along the middle.
    pub fn leaf(
        &mut self,
        base: Vec3,
        along: Vec3,
        side: Vec3,
        length: f32,
        width: f32,
        shade_normal: Vec3,
        c: Vec3,
        bend: f32,
    ) {
        let mid = base + along * length * 0.45;
        let n = shade_normal;
        let i = self.vertex_bend(base, n, Vec2::ZERO, c * 0.85, bend);
        self.vertex_bend(mid + side * width * 0.5, n, Vec2::ZERO, c, bend);
        self.vertex_bend(base + along * length, n, Vec2::ZERO, c * 1.1, bend);
        self.vertex_bend(mid - side * width * 0.5, n, Vec2::ZERO, c * 0.95, bend);
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    /// Fills a rounded volume with leaves. Lower and inner leaves are darker,
    /// which gives the crown depth without any extra lighting cost.
    pub fn leaf_cloud(
        &mut self,
        rng: &mut Rng,
        center: Vec3,
        half: Vec3,
        count: u32,
        leaf: (f32, f32),
        dark: Vec3,
        light: Vec3,
        bend: f32,
    ) {
        for _ in 0..count {
            let d = rng.direction();
            let depth = 1.0 - rng.unit().powi(2) * 0.55;
            let lump = 0.78 + 0.44 * fbm(d * 2.1 + center, 2);
            let p = center + d * half * depth * lump;
            // Shade as if the crown were one soft shape.
            let n = (d + Vec3::Y * 0.35 + rng.direction() * 0.35).normalize();
            let along = (rng.direction() + d * 0.5 - Vec3::Y * 0.35).normalize();
            let side = along.cross(rng.direction()).normalize_or(Vec3::X);
            let light_amount = ((d.y * 0.5 + 0.5) * 0.65 + (depth - 0.45) * 0.65).clamp(0.0, 1.0)
                * rng.range(0.7, 1.15);
            let c = dark.lerp(light, light_amount.min(1.0));
            let s = rng.range(0.75, 1.25);
            self.leaf(p, along, side, leaf.0 * s, leaf.1 * s, n, c, bend);
        }
    }
}

/// Converts a familiar screen colour (0-255) to the linear values we store.
pub fn rgb(r: u8, g: u8, b: u8) -> Vec3 {
    Color::srgb_u8(r, g, b).to_linear().to_vec3()
}

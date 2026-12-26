//! The ground: its height, what it is made of, and its mesh.

use crate::{
    core::{
        config::{Rectangle2, WorldDef},
        math::{fbm2, smoothstep},
    },
    rendering::mesh_builder::MeshBuilder,
};
use bevy::prelude::*;

/// Distance from the middle of the garden to the edge of the visible world.
pub const WORLD_RADIUS: f32 = 1100.0;

/// Height of the lake. Just low enough to be seen over the fence.
pub const WATER_LEVEL: f32 = -0.35;

#[derive(Clone)]
pub struct Terrain {
    seed: Vec2,
    half: Vec2,
    flat: Vec<Rectangle2>,
    paths: Vec<(Vec<Vec2>, f32)>,
    beds: Vec<Rectangle2>,
    sand: Vec<Rectangle2>,
    soil: Vec<Rectangle2>,
    houses: Vec<Rectangle2>,
    lake: Rectangle2,
}

/// What covers the ground at one point. Each weight is 0..1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Surface {
    pub path: f32,
    pub bed: f32,
    pub sand: f32,
    pub soil: f32,
    pub floor: f32,
    /// 0 inside the fence, 1 in the wild meadow outside.
    pub wild: f32,
}

impl Surface {
    /// How much grass may grow here.
    pub fn grass(&self) -> f32 {
        1.0 - self
            .path
            .max(self.bed)
            .max(self.sand)
            .max(self.soil)
            .max(self.floor)
    }
}

fn rect_distance(r: &Rectangle2, p: Vec2) -> f32 {
    let q = (p - Vec2::from(r.0)).abs() - Vec2::from(r.1);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0)
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

impl Terrain {
    pub fn new(def: &WorldDef) -> Self {
        use crate::core::config::PropKind;
        let zones = |kind: PropKind, half: (f32, f32)| -> Vec<Rectangle2> {
            def.props
                .iter()
                .filter(|p| p.kind == kind)
                .map(|p| (p.at, half))
                .collect()
        };
        let mut houses = zones(PropKind::House, (5.6, 3.3));
        // The terrace in front of the house.
        houses.extend(
            def.props
                .iter()
                .filter(|p| p.kind == PropKind::House)
                .map(|p| ((p.at.0, p.at.1 + 4.75), (4.6, 1.6))),
        );
        houses.extend(zones(PropKind::Shed, (2.0, 1.5)));
        houses.extend(zones(PropKind::Crates, (0.9, 0.5)));
        Self {
            seed: Vec2::new((def.seed % 977) as f32, (def.seed % 611) as f32),
            half: def.half_size.into(),
            flat: def.flat.clone(),
            paths: def
                .paths
                .iter()
                .map(|p| (p.points.iter().map(|&q| q.into()).collect(), p.width))
                .collect(),
            beds: def.beds.clone(),
            sand: zones(PropKind::Sandpit, (1.75, 1.75)),
            soil: zones(PropKind::VegBeds, (2.4, 1.95)),
            houses,
            lake: def.lake,
        }
    }

    /// How far outside the fence a point is (negative inside).
    pub fn outside(&self, p: Vec2) -> f32 {
        rect_distance(&((0.0, 0.0), self.half.into()), p)
    }

    /// Below 1 in the lake, growing with the distance from it.
    pub fn from_lake(&self, p: Vec2) -> f32 {
        let q = (p - Vec2::from(self.lake.0)) / Vec2::from(self.lake.1);
        // Bays and headlands.
        q.length() + (fbm2(p * 0.022 + self.seed, 3) - 0.5) * 0.5
    }

    /// Distance from the line of sight between the garden and the lake.
    pub fn from_glade(&self, p: Vec2) -> f32 {
        let start = Vec2::new(5.0, -self.half.y);
        segment_distance(p, start, Vec2::from(self.lake.0))
    }

    pub fn height(&self, p: Vec2) -> f32 {
        let out = self.outside(p);
        let gentle = (fbm2((p + self.seed) * 0.11, 3) - 0.5) * 0.9;
        let hills = (fbm2((p - self.seed) * 0.018, 4) - 0.32) * 26.0;
        let mut h = gentle + hills * smoothstep(6.0, 110.0, out);
        let open = smoothstep(4.0, 16.0, out);
        // Low, even ground towards the lake, and a basin for the water.
        let glade = 1.0 - smoothstep(10.0, 42.0, self.from_glade(p));
        h = h.lerp(WATER_LEVEL + 0.12, glade * open);
        let basin = 1.0 - smoothstep(0.92, 1.12, self.from_lake(p));
        let shore = 1.0 - smoothstep(1.0, 1.5, self.from_lake(p));
        h = h.lerp(WATER_LEVEL + 0.3, shore * open * 0.9);
        h = h.lerp(WATER_LEVEL - 2.0, basin * open);
        for f in &self.flat {
            h *= smoothstep(0.0, 3.0, rect_distance(f, p));
        }
        h
    }

    pub fn normal(&self, p: Vec2) -> Vec3 {
        let e = 0.25;
        let dx = self.height(p + Vec2::X * e) - self.height(p - Vec2::X * e);
        let dz = self.height(p + Vec2::Y * e) - self.height(p - Vec2::Y * e);
        Vec3::new(-dx, 2.0 * e, -dz).normalize()
    }

    pub fn surface(&self, p: Vec2) -> Surface {
        let wobble = (fbm2(p * 2.3 + self.seed, 2) - 0.5) * 0.45;
        let soft = |d: f32| 1.0 - smoothstep(-0.12, 0.14, d + wobble);
        let best = |rects: &[Rectangle2]| {
            rects
                .iter()
                .map(|r| soft(rect_distance(r, p)))
                .fold(0.0, f32::max)
        };
        let path = self
            .paths
            .iter()
            .flat_map(|(pts, w)| {
                pts.windows(2)
                    .map(move |s| segment_distance(p, s[0], s[1]) - w * 0.5)
            })
            .fold(f32::MAX, f32::min);
        Surface {
            path: soft(path),
            bed: best(&self.beds),
            sand: best(&self.sand),
            soil: best(&self.soil),
            floor: self
                .houses
                .iter()
                .map(|r| 1.0 - smoothstep(-0.05, 0.05, rect_distance(r, p)))
                .fold(0.0, f32::max),
            wild: smoothstep(-0.2, 0.8, self.outside(p)),
        }
    }

    /// Base colour of grass here. Shared by the ground and the blades so that
    /// they melt together in the distance.
    pub fn grass_color(&self, p: Vec2) -> Vec3 {
        let big = fbm2(p * 0.16 + self.seed, 3);
        let small = fbm2(p * 1.1 - self.seed, 2);
        let lawn = Vec3::new(0.150, 0.285, 0.050).lerp(Vec3::new(0.225, 0.345, 0.075), big);
        let meadow = Vec3::new(0.200, 0.290, 0.070).lerp(Vec3::new(0.360, 0.365, 0.125), big);
        let wild = smoothstep(-0.2, 1.5, self.outside(p));
        lawn.lerp(meadow, wild) * (0.86 + 0.28 * small)
    }

    fn color(&self, p: Vec2) -> Vec3 {
        let s = self.surface(p);
        let n = fbm2(p * 3.1, 3);
        // Between the blades the ground lies in shade.
        let covered = 1.0 - smoothstep(4.0, 15.0, self.outside(p));
        let mut c = self.grass_color(p) * (0.80 - 0.34 * covered);
        // Darker forest floor far away.
        c = c.lerp(
            Vec3::new(0.10, 0.155, 0.045),
            smoothstep(22.0, 45.0, self.outside(p)) * 0.75,
        );
        let gravel = Vec3::new(0.50, 0.43, 0.335) * (0.80 + 0.4 * n);
        let earth = Vec3::new(0.135, 0.085, 0.052) * (0.75 + 0.5 * n);
        let sand = Vec3::new(0.72, 0.58, 0.385) * (0.88 + 0.24 * n);
        c = c.lerp(gravel, s.path);
        c = c.lerp(earth, s.bed.max(s.soil).max(s.floor));
        c.lerp(sand, s.sand)
    }

    /// Fine mesh in the garden, coarser towards the horizon.
    pub fn mesh(&self) -> Mesh {
        // Grid lines get further apart with the distance from the centre.
        let mut line = vec![0.0f32];
        while *line.last().unwrap() < WORLD_RADIUS {
            let x = *line.last().unwrap();
            line.push(
                x + if x < 24.0 {
                    0.22
                } else {
                    0.22 + (x - 24.0) * 0.055
                },
            );
        }
        let axis: Vec<f32> = line
            .iter()
            .skip(1)
            .rev()
            .map(|x| -x)
            .chain(line.iter().copied())
            .collect();
        let n = axis.len();
        let mut b = MeshBuilder::default();
        for &z in &axis {
            for &x in &axis {
                let p = Vec2::new(x, z);
                b.vertex(
                    Vec3::new(x, self.height(p), z),
                    self.normal(p),
                    p * 0.45,
                    self.color(p),
                );
            }
        }
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = (j * n + i) as u32;
                let d = a + n as u32;
                b.indices.extend([a, d, a + 1, a + 1, d, d + 1]);
            }
        }
        b.build()
    }
}

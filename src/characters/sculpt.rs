//! Sculpting in code: soft shapes are melted together, painted, given fur and
//! tied to bones. Shared by every animal stand-in.

use crate::rendering::sdf::{SurfaceMesh, round_cone, smooth_union, surface_nets};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

/// One soft shape, tied to a bone.
pub struct Part {
    pub a: Vec3,
    pub b: Vec3,
    pub ra: f32,
    pub rb: f32,
    pub bone: usize,
    pub blend: f32,
}

/// What grows on the skin at one point.
#[derive(Clone, Copy)]
pub struct Coat {
    pub color: Vec3,
    /// Length of the hair in metres.
    pub hair: f32,
}

#[derive(Default)]
pub struct Sculpture {
    pub parts: Vec<Part>,
}

impl Sculpture {
    pub fn add(&mut self, bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, blend: f32) {
        self.parts.push(Part {
            a,
            b,
            ra,
            rb,
            bone,
            blend,
        });
    }

    pub fn distance(&self, p: Vec3) -> f32 {
        let mut d = f32::MAX;
        for q in &self.parts {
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
    pub fn skin_point(&self, from: Vec3, dir: Vec3) -> Vec3 {
        let mut p = from;
        for _ in 0..80 {
            p += dir * self.distance(p) * 0.8;
        }
        p
    }

    /// The four bones that matter most here, and how much.
    pub fn weights(&self, p: Vec3, bones: usize) -> ([u16; 4], [f32; 4]) {
        let mut by_bone = vec![0.0f32; bones];
        for q in &self.parts {
            let d = round_cone(p, q.a, q.b, q.ra, q.rb).max(0.0);
            by_bone[q.bone] = by_bone[q.bone].max((-d * 55.0).exp());
        }
        let mut order: Vec<usize> = (0..bones).collect();
        order.sort_by(|a, b| by_bone[*b].total_cmp(&by_bone[*a]));
        let top = [order[0], order[1], order[2], order[3]];
        // Left and right legs must never pull on each other.
        let w = top.map(|i| by_bone[i].powi(3));
        let total: f32 = w.iter().sum();
        (top.map(|i| i as u16), w.map(|x| x / total))
    }

    pub fn surface(&self, min: Vec3, max: Vec3, cell: f32) -> SurfaceMesh {
        surface_nets(min, max, cell, |p| self.distance(p))
    }
}

/// Skin and fur of one animal, ready to be drawn.
pub struct Body {
    pub skin: Mesh,
    /// Transparent layers that together look like hair. None without layers.
    pub fur: Option<Mesh>,
}

/// Paints a surface and grows `layers` shells of fur on it. With `bones` the
/// meshes can be animated.
pub fn body(
    sculpture: &Sculpture,
    surface: SurfaceMesh,
    coat: impl Fn(Vec3, Vec3) -> Coat,
    layers: u32,
    bones: Option<usize>,
) -> Body {
    let coats: Vec<Coat> = surface
        .positions
        .iter()
        .zip(&surface.normals)
        .map(|(p, n)| coat(*p, *n))
        .collect();
    let weights: Option<(Vec<_>, Vec<_>)> = bones.map(|n| {
        surface
            .positions
            .iter()
            .map(|p| sculpture.weights(*p, n))
            .unzip()
    });
    let skin = {
        let colors: Vec<[f32; 4]> = coats
            .iter()
            .map(|c| {
                (c.color * if layers > 0 { 0.72 } else { 1.0 })
                    .extend(1.0)
                    .into()
            })
            .collect();
        mesh(
            surface.positions.clone(),
            surface.normals.clone(),
            colors,
            weights.clone(),
            surface.indices.clone(),
        )
    };
    if layers == 0 {
        return Body { skin, fur: None };
    }

    let n = surface.positions.len();
    let total = n * layers as usize;
    let mut positions = Vec::with_capacity(total);
    let mut normals = Vec::with_capacity(total);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(total);
    // The fur shader needs to know where a hair is rooted and how high up it is.
    let mut root_xy = Vec::with_capacity(total);
    let mut root_z_height = Vec::with_capacity(total);
    let mut indices = Vec::new();
    let hairy: Vec<[u32; 3]> = surface
        .indices
        .chunks(3)
        .filter(|t| t.iter().any(|i| coats[*i as usize].hair > 0.0006))
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    for layer in 1..=layers {
        let h = layer as f32 / layers as f32;
        let base = positions.len() as u32;
        for ((p, nrm), c) in surface.positions.iter().zip(&surface.normals).zip(&coats) {
            // Hair lies down towards the tail and the ground.
            let lie = Vec3::new(nrm.x * 0.2, -0.75, 1.0);
            let lie = (lie - *nrm * lie.dot(*nrm)).normalize_or_zero();
            let grow = (*nrm + lie * (0.35 + 0.9 * h)).normalize();
            positions.push(*p + grow * c.hair * h);
            normals.push(*nrm);
            // Roots lie in the shade of the hair above them.
            colors.push((c.color * (0.62 + 0.52 * h)).extend(1.0).into());
            root_xy.push([p.x, p.y]);
            root_z_height.push([p.z, h]);
        }
        indices.extend(hairy.iter().flatten().map(|i| i + base));
    }
    let weights = weights
        .map(|(j, w): (Vec<_>, Vec<_>)| (j.repeat(layers as usize), w.repeat(layers as usize)));
    let fur = mesh(positions, normals, colors, weights, indices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, root_xy)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, root_z_height);
    Body {
        skin,
        fur: Some(fur),
    }
}

fn mesh(
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    weights: Option<(Vec<[u16; 4]>, Vec<[f32; 4]>)>,
    indices: Vec<u32>,
) -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    if let Some((joints, w)) = weights {
        m.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        );
        m.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, w);
    }
    m
}

//! Turns soft mathematical shapes into smooth meshes ("naive surface nets").
//! Used for organic things that must not look assembled from parts.

use bevy::prelude::*;

pub struct SurfaceMesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// Distance to a segment with a different radius at each end.
pub fn round_cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + ab * t) - (ra + (rb - ra) * t)
}

/// Union that blends shapes into each other over the distance `k`.
pub fn smooth_union(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

pub fn surface_nets(min: Vec3, max: Vec3, cell: f32, sdf: impl Fn(Vec3) -> f32) -> SurfaceMesh {
    let n = ((max - min) / cell).ceil().as_uvec3() + UVec3::ONE;
    let index = |x: u32, y: u32, z: u32| (x + n.x * (y + n.y * z)) as usize;
    let at = |x: u32, y: u32, z: u32| min + Vec3::new(x as f32, y as f32, z as f32) * cell;
    let mut field = vec![0.0f32; (n.x * n.y * n.z) as usize];
    // Work in blocks: where the middle of a block is far from the surface, the
    // whole block is, and one sample is enough.
    const BLOCK: u32 = 4;
    let reach = cell * BLOCK as f32 * 0.87 * 1.25 + 0.004;
    for bz in (0..n.z).step_by(BLOCK as usize) {
        for by in (0..n.y).step_by(BLOCK as usize) {
            for bx in (0..n.x).step_by(BLOCK as usize) {
                let middle = at(bx, by, bz) + Vec3::splat(cell * (BLOCK - 1) as f32 * 0.5);
                let d = sdf(middle);
                for z in bz..(bz + BLOCK).min(n.z) {
                    for y in by..(by + BLOCK).min(n.y) {
                        for x in bx..(bx + BLOCK).min(n.x) {
                            field[index(x, y, z)] =
                                if d.abs() > reach { d } else { sdf(at(x, y, z)) };
                        }
                    }
                }
            }
        }
    }

    const CORNERS: [(u32, u32, u32); 8] = [
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 0),
        (1, 1, 0),
        (0, 0, 1),
        (1, 0, 1),
        (0, 1, 1),
        (1, 1, 1),
    ];
    let mut out = SurfaceMesh {
        positions: vec![],
        normals: vec![],
        indices: vec![],
    };
    let mut cell_vertex = vec![u32::MAX; field.len()];
    for z in 0..n.z - 1 {
        for y in 0..n.y - 1 {
            for x in 0..n.x - 1 {
                let v = CORNERS.map(|(i, j, k)| field[index(x + i, y + j, z + k)]);
                let inside = v.iter().filter(|d| **d < 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut sum, mut count) = (Vec3::ZERO, 0.0);
                for a in 0..8usize {
                    for bit in [1usize, 2, 4] {
                        let b = a | bit;
                        if b == a || (v[a] < 0.0) == (v[b] < 0.0) {
                            continue;
                        }
                        let p = |c: usize| {
                            let (i, j, k) = CORNERS[c];
                            Vec3::new(i as f32, j as f32, k as f32)
                        };
                        sum += p(a).lerp(p(b), v[a] / (v[a] - v[b]));
                        count += 1.0;
                    }
                }
                let p = at(x, y, z) + sum / count * cell;
                let e = cell * 0.5;
                let grad = Vec3::new(
                    sdf(p + Vec3::X * e) - sdf(p - Vec3::X * e),
                    sdf(p + Vec3::Y * e) - sdf(p - Vec3::Y * e),
                    sdf(p + Vec3::Z * e) - sdf(p - Vec3::Z * e),
                );
                cell_vertex[index(x, y, z)] = out.positions.len() as u32;
                out.positions.push(p);
                out.normals.push(grad.normalize_or(Vec3::Y));
            }
        }
    }

    // One quad for every grid edge that crosses the surface.
    for z in 1..n.z - 1 {
        for y in 1..n.y - 1 {
            for x in 1..n.x - 1 {
                let here = field[index(x, y, z)] < 0.0;
                let mut quad = |other: bool, c: [usize; 4]| {
                    if here == other {
                        return;
                    }
                    let [a, b, c, d] = c.map(|i| cell_vertex[i]);
                    if here {
                        out.indices.extend([a, b, c, a, c, d]);
                    } else {
                        out.indices.extend([a, c, b, a, d, c]);
                    }
                };
                quad(
                    field[index(x + 1, y, z)] < 0.0,
                    [
                        index(x, y - 1, z - 1),
                        index(x, y, z - 1),
                        index(x, y, z),
                        index(x, y - 1, z),
                    ],
                );
                quad(
                    field[index(x, y + 1, z)] < 0.0,
                    [
                        index(x - 1, y, z - 1),
                        index(x - 1, y, z),
                        index(x, y, z),
                        index(x, y, z - 1),
                    ],
                );
                quad(
                    field[index(x, y, z + 1)] < 0.0,
                    [
                        index(x - 1, y - 1, z),
                        index(x, y - 1, z),
                        index(x, y, z),
                        index(x - 1, y, z),
                    ],
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_is_closed_and_faces_outwards() {
        let m = surface_nets(Vec3::splat(-1.5), Vec3::splat(1.5), 0.15, |p| {
            p.length() - 1.0
        });
        assert!(m.positions.len() > 200);
        let mut volume = 0.0;
        for t in m.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.positions[i as usize]);
            volume += a.dot(b.cross(c)) / 6.0;
        }
        // Positive means outward-facing triangles; 4.19 is the exact sphere.
        assert!((volume - 4.19).abs() < 0.25, "volume {volume}");
    }
}

//! Shared rendering tools: mesh building, generated textures, foliage material
//! and graphics presets.

pub mod foliage;
pub mod mesh_builder;
pub mod particles;
pub mod sdf;
pub mod textures;

use bevy::prelude::*;

/// Graphics presets. Every number here is a cost we can turn down.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct GraphicsSettings {
    pub grass_density: f32,
    pub shadow_map_size: usize,
    pub shadow_distance: f32,
    pub cascades: usize,
    pub msaa: Msaa,
}

impl GraphicsSettings {
    pub fn preset(name: &str) -> Option<Self> {
        let s = |grass_density, shadow_map_size, shadow_distance, cascades, msaa| Self {
            grass_density,
            shadow_map_size,
            shadow_distance,
            cascades,
            msaa,
        };
        Some(match name {
            "low" => s(0.3, 1024, 35.0, 2, Msaa::Off),
            "medium" => s(0.6, 2048, 50.0, 3, Msaa::Sample4),
            "high" => s(1.0, 2048, 70.0, 4, Msaa::Sample4),
            "ultra" => s(1.5, 4096, 90.0, 4, Msaa::Sample4),
            _ => return None,
        })
    }
}

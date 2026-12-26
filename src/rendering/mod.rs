//! Shared rendering tools: mesh building, generated textures, foliage material
//! and graphics presets.

pub mod foliage;
pub mod fur;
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
    /// Layers of hair on the animals; 0 means a smooth coat.
    pub fur_layers: u32,
}

impl GraphicsSettings {
    pub fn preset(name: &str) -> Option<Self> {
        let s =
            |grass_density, shadow_map_size, shadow_distance, cascades, msaa, fur_layers| Self {
                grass_density,
                shadow_map_size,
                shadow_distance,
                cascades,
                msaa,
                fur_layers,
            };
        Some(match name {
            "low" => s(0.3, 1024, 35.0, 2, Msaa::Off, 0),
            "medium" => s(0.6, 2048, 50.0, 3, Msaa::Sample4, 5),
            "high" => s(1.0, 2048, 70.0, 4, Msaa::Sample4, 8),
            "ultra" => s(1.5, 4096, 90.0, 4, Msaa::Sample4, 16),
            _ => return None,
        })
    }
}

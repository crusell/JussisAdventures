//! Fur drawn as thin shells around the body. Each shell shows only the hairs
//! that are long enough to reach it.

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type FurMaterial = ExtendedMaterial<StandardMaterial, Fur>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Fur {
    /// x: hairs per metre. y, z and w are unused.
    #[uniform(100)]
    pub hairs: Vec4,
}

impl MaterialExtension for Fur {
    fn fragment_shader() -> ShaderRef {
        "shaders/fur.wesl".into()
    }
}

pub fn fur_material(hairs_per_metre: f32) -> FurMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            perceptual_roughness: 0.62,
            reflectance: 0.22,
            // Low sun shines through the outermost hairs.
            diffuse_transmission: 0.22,
            alpha_mode: AlphaMode::AlphaToCoverage,
            ..default()
        },
        extension: Fur {
            hairs: Vec4::new(hairs_per_metre, 0.0, 0.0, 0.0),
        },
    }
}

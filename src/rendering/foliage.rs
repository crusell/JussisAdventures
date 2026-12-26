//! Material for everything that moves in the wind: grass, leaves, flowers.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

const SHADER: &str = "shaders/foliage.wesl";
const SURFACE: &str = "shaders/leaves.wesl";

pub type FoliageMaterial = ExtendedMaterial<StandardMaterial, Wind>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[bind_group_data(SeeThrough)]
pub struct Wind {
    /// xyz: where Jussi stands. w: how far around him grass is pressed down.
    #[uniform(100)]
    pub visitor: Vec4,
    /// Leaves between the camera and Jussi dissolve.
    pub see_through: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeeThrough(bool);

impl From<&Wind> for SeeThrough {
    fn from(wind: &Wind) -> Self {
        Self(wind.see_through)
    }
}

impl MaterialExtension for Wind {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SURFACE.into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.0
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("SEE_THROUGH".into());
        }
        Ok(())
    }

    // The same movement in the shadow pass keeps shadows attached to leaves.
    fn prepass_vertex_shader() -> ShaderRef {
        SHADER.into()
    }
}

pub fn foliage_material(visitor_radius: f32, see_through: bool) -> FoliageMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.85,
            reflectance: 0.18,
            // Sunlight glows through thin leaves.
            diffuse_transmission: 0.35,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: Wind {
            visitor: Vec4::new(0.0, -100.0, 0.0, visitor_radius),
            see_through,
        },
    }
}

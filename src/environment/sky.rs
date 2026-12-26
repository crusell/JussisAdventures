//! Sun, blue sky, drifting clouds and haze.

use crate::rendering::GraphicsSettings;
use bevy::{
    camera::Exposure,
    core_pipeline::tonemapping::Tonemapping,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
        DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver, SunDisk,
        atmosphere::ScatteringMedium, light_consts::lux,
    },
    pbr::{AtmosphereSettings, DistanceFog, FogFalloff},
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

/// Direction towards the sun at a given hour, for a Swedish midsummer day.
pub fn sun_direction(hour: f32) -> Vec3 {
    // Solar noon is around 13:00 in summer time; the sun is up roughly 04-22.
    let a = (hour - 13.0) / 24.0 * std::f32::consts::TAU;
    let (lat, decl) = (59.0f32.to_radians(), 23.0f32.to_radians());
    let up = lat.sin() * decl.sin() + lat.cos() * decl.cos() * a.cos();
    let south = -(lat.cos() * decl.sin() - lat.sin() * decl.cos() * a.cos());
    let west = decl.cos() * a.sin();
    Vec3::new(-west, up, south).normalize()
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct CloudMaterial {
    /// xyz: direction to the sun. w: how cloudy, 0..1.
    #[uniform(0)]
    pub sun: Vec4,
}

impl Material for CloudMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/clouds.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

pub fn spawn_sky(
    commands: &mut Commands,
    mediums: &mut Assets<ScatteringMedium>,
    meshes: &mut Assets<Mesh>,
    clouds: &mut Assets<CloudMaterial>,
    graphics: &GraphicsSettings,
    hour: f32,
) {
    let sun = sun_direction(hour);
    commands.insert_resource(DirectionalLightShadowMap {
        size: graphics.shadow_map_size,
    });
    commands.insert_resource(GlobalAmbientLight::NONE);
    commands.spawn(Atmosphere::earth(
        mediums.add(ScatteringMedium::earth(256, 256)),
    ));
    commands.spawn((
        Name::new("Sun"),
        DirectionalLight {
            illuminance: lux::RAW_SUNLIGHT,
            color: Color::srgb(1.0, 0.87, 0.67),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::default().looking_to(-sun, Vec3::Y),
        SunDisk::EARTH,
        CascadeShadowConfigBuilder {
            num_cascades: graphics.cascades,
            first_cascade_far_bound: 6.5,
            maximum_distance: graphics.shadow_distance,
            ..default()
        }
        .build(),
    ));
    // Clouds live on the inside of a huge, flattened dome.
    commands.spawn((
        Name::new("Clouds"),
        Mesh3d(meshes.add(Sphere::new(1.0).mesh().uv(48, 24))),
        MeshMaterial3d(clouds.add(CloudMaterial {
            sun: sun.extend(0.46),
        })),
        Transform::from_scale(Vec3::new(-900.0, 900.0, 900.0)),
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// Everything the camera needs to show this sky.
pub fn camera_look(graphics: &GraphicsSettings) -> impl Bundle {
    (
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight {
            // Brighter than nature: friendly shadows, no black holes.
            intensity: 1.45,
            ..default()
        },
        Exposure { ev100: 12.75 },
        Tonemapping::AcesFitted,
        Bloom {
            intensity: 0.06,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgba(0.74, 0.78, 0.84, 0.80),
            // The haze glows around the low sun.
            directional_light_color: Color::srgba(1.0, 0.80, 0.52, 0.55),
            directional_light_exponent: 9.0,
            falloff: FogFalloff::ExponentialSquared { density: 0.0052 },
        },
        graphics.msaa,
    )
}

//! Jussi's Adventures: The Quest for the Golden Tennis Ball.

pub mod camera;
pub mod characters;
pub mod collectibles;
pub mod core;
pub mod debug;
pub mod environment;
pub mod physics;
pub mod player;
pub mod rendering;
pub mod ui;

use crate::core::config::{self, Tuning, WorldDef};
use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
    winit::WinitSettings,
};
use debug::Options;
use rendering::GraphicsSettings;

/// Puts the whole game together.
pub fn game(options: Options) -> Result<App, String> {
    let tuning: Tuning = config::load("config/tuning.ron")?;
    let mut world: WorldDef = config::load(&format!("worlds/{}.ron", options.world))?;
    if let Some(seed) = options.seed {
        world.seed = seed;
    }
    let graphics = GraphicsSettings::preset(&options.graphics).ok_or("Unknown graphics preset")?;
    if let Some(model) = options.prototype.map(|i| &characters::prototype::MODELS[i])
        && !model.installed()
    {
        return Err(format!(
            "The model {} is not on this computer: assets/{} is missing",
            model.name, model.file
        ));
    }
    // Screenshots and measurements always use the same number of pixels.
    let resolution = if options.screenshot.is_some() {
        WindowResolution::new(1600, 900).with_scale_factor_override(1.0)
    } else if options.automated() {
        WindowResolution::new(1920, 1080).with_scale_factor_override(1.0)
    } else {
        WindowResolution::new(1440, 860)
    };

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: ui::text::TITLE.into(),
                    resolution,
                    present_mode: if options.automated() {
                        PresentMode::AutoNoVsync
                    } else {
                        PresentMode::AutoVsync
                    },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: config::asset_root().to_string_lossy().into_owned(),
                ..default()
            }),
    )
    // Bevy slows down windows in the background; that would spoil measurements.
    .insert_resource(if options.automated() {
        WinitSettings::continuous()
    } else {
        WinitSettings::game()
    })
    .insert_resource(tuning)
    .insert_resource(world)
    .insert_resource(graphics)
    .insert_resource(options)
    .add_plugins((
        core::CorePlugin,
        environment::EnvironmentPlugin,
        player::PlayerPlugin,
        characters::CharacterPlugin,
        camera::CameraPlugin,
        collectibles::CollectiblePlugin,
        rendering::particles::ParticlePlugin,
        ui::UiPlugin,
        debug::DebugPlugin,
    ));
    Ok(app)
}

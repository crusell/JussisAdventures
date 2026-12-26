//! 3D models of Jussi made in Blender, shown instead of the animated stand-in
//! with `--jussi-model`. They have no skeleton yet, so they glide.

use crate::{debug::Options, player::Jussi};
use bevy::{gltf::GltfAssetLabel, prelude::*};
use std::f32::consts::PI;

/// The family's first model, and the version developed from it.
pub const MODELS: [&str; 2] = [
    "models/jussi_prototype_v1.glb",
    "models/jussi_prototype_v2.glb",
];

pub fn spawn(
    mut commands: Commands,
    jussi: Single<Entity, With<Jussi>>,
    assets: Res<AssetServer>,
    options: Res<Options>,
) {
    let Some(model) = options.prototype else {
        return;
    };
    commands.spawn((
        ChildOf(*jussi),
        Name::new("Jussi prototype"),
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODELS[model]))),
        // The model looks along +z; in the game, forward is -z.
        Transform::from_rotation(Quat::from_rotation_y(PI)),
    ));
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_models_are_in_the_game() {
        for model in super::MODELS {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(model);
            assert!(path.exists(), "{model} is missing");
        }
    }
}

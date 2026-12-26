//! The family's own 3D model of Jussi, shown instead of the animated stand-in
//! with `--jussi-model prototype`. It has no skeleton yet, so it glides.

use crate::player::Jussi;
use bevy::{gltf::GltfAssetLabel, prelude::*};
use std::f32::consts::PI;

pub const MODEL: &str = "models/jussi_prototype_v1.glb";

pub fn spawn(mut commands: Commands, jussi: Single<Entity, With<Jussi>>, assets: Res<AssetServer>) {
    commands.spawn((
        ChildOf(*jussi),
        Name::new("Jussi prototype"),
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
        // The model looks along +z; in the game, forward is -z.
        Transform::from_rotation(Quat::from_rotation_y(PI)),
    ));
}

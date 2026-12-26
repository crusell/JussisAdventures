//! Characters: their bodies and how they move.

pub mod animation;
pub mod boxer;
pub mod cat;
pub mod lineup;
pub mod prototype;
pub mod sculpt;

use crate::rendering::fur::FurMaterial;
use bevy::prelude::*;

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<FurMaterial>::default())
            .add_plugins(prototype::PrototypePlugin)
            .add_systems(
                Update,
                animation::animate.after(crate::player::PlayerSystems::Present),
            );
    }
}

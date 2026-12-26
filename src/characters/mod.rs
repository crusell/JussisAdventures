//! Characters: their bodies and how they move.

pub mod animation;
pub mod boxer;

use bevy::prelude::*;

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostStartup,
            boxer::spawn_jussi.after(crate::player::PlayerSystems::Spawn),
        )
        .add_systems(
            Update,
            animation::animate.after(crate::player::PlayerSystems::Present),
        );
    }
}

//! Characters: their bodies and how they move.

pub mod animation;
pub mod boxer;
pub mod cat;
pub mod lineup;
pub mod prototype;
pub mod sculpt;

use crate::{debug::Options, rendering::fur::FurMaterial};
use bevy::prelude::*;

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<FurMaterial>::default())
            .add_systems(
                PostStartup,
                (
                    boxer::spawn_jussi.run_if(|o: Res<Options>| !o.prototype),
                    prototype::spawn.run_if(|o: Res<Options>| o.prototype),
                )
                    .after(crate::player::PlayerSystems::Spawn),
            )
            .add_systems(
                Update,
                animation::animate.after(crate::player::PlayerSystems::Present),
            );
    }
}

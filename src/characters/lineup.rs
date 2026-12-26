//! Developer preview: the three animals side by side in their right sizes.
//! Only built for the `lineup` screenshots, never in the game.

use super::{
    boxer::{self, Dog, Studio},
    cat,
};
use crate::{
    core::config::Tuning,
    physics::CollisionWorld,
    rendering::mesh_builder::{MeshBuilder, rgb},
};
use bevy::prelude::*;

/// Where the stage stands in the garden.
pub const PLACE: Vec2 = Vec2::new(1.2, 2.4);
/// The top of the stage above the ground in its middle.
pub const STAGE: f32 = 0.16;

/// Scale of each animal, so that their shoulders get the agreed heights.
pub fn scales(tuning: &Tuning) -> [f32; 3] {
    let jussi = boxer::shoulder_height(Dog::Jussi);
    let c = &tuning.characters;
    [
        1.0,
        jussi * c.selma_shoulder / boxer::shoulder_height(Dog::Selma),
        jussi * c.mjauritz_shoulder / cat::shoulder_height(),
    ]
}

/// `side`: turn the animals so that they are seen from the side.
pub fn spawn(mut studio: Studio, world: Res<CollisionWorld>, side: bool) {
    let y = world.terrain.height(PLACE) + STAGE;
    let mut stage = MeshBuilder::default();
    for i in 0..14 {
        let x = (i as f32 - 6.5) * 0.24;
        stage.block(
            Vec3::new(x, -0.10, 0.0),
            Vec3::new(0.234, 0.20, 1.7),
            rgb(150, 122, 92) * (0.85 + 0.3 * (i as f32 * 0.618).fract()),
        );
    }
    let mesh = studio.meshes.add(stage.build());
    let wood = studio.gloss(Vec3::ONE, 0.85);
    let at = |x: f32, z: f32| Transform::from_xyz(PLACE.x + x, y, PLACE.y + z);
    studio
        .commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(wood), at(0.0, 0.0)));

    let [jussi, selma, mjauritz] = scales(&studio.tuning);
    let gap = if side { 1.05 } else { 0.62 };
    // The front paws of all three stand on the same line.
    for (x, scale, paw, who) in [
        (gap, jussi, -0.215, Some(Dog::Jussi)),
        (0.0, selma, -0.215, Some(Dog::Selma)),
        (-gap * 0.9, mjauritz, -0.130, None),
    ] {
        let place = if side {
            at(-x, 0.0).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
        } else {
            at(x, -0.45 - paw * scale)
        };
        let root = studio
            .commands
            .spawn((place.with_scale(Vec3::splat(scale)), Visibility::default()))
            .id();
        match who {
            Some(dog) => {
                boxer::spawn_dog(&mut studio, root, dog);
            }
            None => cat::spawn_cat(&mut studio, root),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoulders_have_the_agreed_proportions() {
        let tuning: Tuning = crate::core::config::load("config/tuning.ron").unwrap();
        let [j, s, m] = scales(&tuning);
        let jussi = j * boxer::shoulder_height(Dog::Jussi);
        assert!((0.57..0.65).contains(&jussi), "Jussi is {jussi} m tall");
        let selma = s * boxer::shoulder_height(Dog::Selma) / jussi;
        let mjauritz = m * cat::shoulder_height() / jussi;
        assert!((selma - 0.93).abs() < 0.01, "Selma {selma}");
        assert!((mjauritz - 0.43).abs() < 0.01, "Mjauritz {mjauritz}");
    }
}

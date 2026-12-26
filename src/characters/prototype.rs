//! 3D models of Jussi, shown instead of the animated stand-in with
//! `--jussi-model`. They have no skeleton yet, so they glide.
//!
//! `--compare` is the comparison mode: the normal game, where keys change the
//! model while playing. Only one model is in memory at a time.

use super::{animation::Motion, boxer};
use crate::{core::config::asset_root, debug::Options, player::Jussi, rendering::textures};
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    gltf::GltfAssetLabel,
    platform::collections::HashMap,
    prelude::*,
};
use std::f32::consts::PI;

pub struct Model {
    /// Name on the command line.
    pub name: &'static str,
    pub file: &'static str,
    /// How far the front paws float, and how far in front of and behind the
    /// middle the front and hind paws stand. Metres.
    paws: Option<(f32, f32, f32)>,
}

const TRIPO_PAWS: Option<(f32, f32, f32)> = Some((0.0187, 0.247, 0.405));

pub const MODELS: [Model; 4] = [
    Model {
        name: "prototype1",
        file: "models/jussi_prototype_v1.glb",
        paws: None,
    },
    Model {
        name: "prototype2",
        file: "models/jussi_prototype_v2.glb",
        paws: None,
    },
    Model {
        name: "tripo50k",
        file: "models/tripo/jussi_tripo_50k.glb",
        paws: TRIPO_PAWS,
    },
    Model {
        name: "tripo25k",
        file: "models/tripo/jussi_tripo_25k.glb",
        paws: TRIPO_PAWS,
    },
];

/// The model that `--compare` starts with.
pub const PRIMARY: usize = 2;

pub fn find(name: &str) -> Option<usize> {
    MODELS.iter().position(|m| m.name == name)
}

impl Model {
    pub fn installed(&self) -> bool {
        asset_root().join(self.file).exists()
    }

    /// The models look along +z; in the game, forward is -z. `level` leans the
    /// model forward until all four paws touch the ground.
    fn placement(&self, level: bool) -> Transform {
        let mut place = Transform::from_rotation(Quat::from_rotation_y(PI));
        if let (true, Some((gap, front, hind))) = (level, self.paws) {
            let angle = (gap / (front + hind)).asin();
            place.rotation *= Quat::from_rotation_x(angle);
            place.translation.y = -hind * angle.sin();
        }
        place
    }
}

/// What is shown at the moment.
#[derive(Resource, Clone, PartialEq)]
pub struct Shown {
    /// `None` is the animated Jussi.
    pub model: Option<usize>,
    pub normal_map: bool,
    pub level: bool,
}

/// The root of a loaded model.
#[derive(Component)]
struct Loaded;

#[derive(Component)]
struct Help;

pub struct PrototypePlugin;

impl Plugin for PrototypePlugin {
    fn build(&self, app: &mut App) {
        let options = app.world().resource::<Options>();
        let (compare, automated) = (options.compare, options.automated());
        app.insert_resource(Shown {
            model: options.prototype,
            normal_map: options.normal_map,
            level: options.level_paws,
        })
        .add_systems(PostStartup, show.after(crate::player::PlayerSystems::Spawn))
        .add_systems(Update, prepare_materials);
        if compare && !automated {
            app.add_systems(Startup, spawn_help)
                .add_systems(Update, (keys, refresh_help));
        }
    }
}

/// Builds the wanted Jussi under the player. The player itself, its movement,
/// camera and collisions do not know the difference.
fn show(
    mut commands: Commands,
    jussi: Single<Entity, With<Jussi>>,
    assets: Res<AssetServer>,
    shown: Res<Shown>,
) {
    commands
        .entity(*jussi)
        .despawn_related::<Children>()
        .remove::<(boxer::Skeleton, Motion)>();
    let Some(model) = shown.model.map(|i| &MODELS[i]) else {
        commands.run_system_cached(boxer::spawn_jussi);
        return;
    };
    commands.spawn((
        ChildOf(*jussi),
        Loaded,
        Name::new(model.name),
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(model.file))),
        model.placement(shown.level),
    ));
}

/// Gives the textures smaller copies for the distance, and switches the relief
/// (normal map) on and off.
fn prepare_materials(
    shown: Res<Shown>,
    parts: Query<(Entity, Ref<MeshMaterial3d<StandardMaterial>>)>,
    parents: Query<&ChildOf>,
    loaded: Query<(), With<Loaded>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut relief: Local<HashMap<AssetId<StandardMaterial>, Handle<Image>>>,
) {
    for (part, handle) in &parts {
        if !(handle.is_added() || shown.is_changed())
            || !parents.iter_ancestors(part).any(|p| loaded.contains(p))
        {
            continue;
        }
        let Some(mut material) = materials.get_mut(&handle.0) else {
            continue;
        };
        if let Some(texture) = material.normal_map_texture.clone() {
            relief.insert(handle.id(), texture);
        }
        for texture in [
            &material.base_color_texture,
            &material.metallic_roughness_texture,
            &material.normal_map_texture,
        ]
        .into_iter()
        .flatten()
        {
            if let Some(mut image) = images.get_mut(texture) {
                textures::add_mips(&mut image);
            }
        }
        material.normal_map_texture = relief
            .get(&handle.id())
            .filter(|_| shown.normal_map)
            .cloned();
    }
    if shown.is_changed() {
        // Let go of the relief of models that are no longer shown.
        relief.retain(|id, _| parts.iter().any(|(_, h)| h.id() == *id));
    }
}

fn keys(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, mut shown: ResMut<Shown>) {
    let mut next = shown.clone();
    for (key, model) in [
        (KeyCode::Digit1, None),
        (KeyCode::Digit2, Some(PRIMARY)),
        (KeyCode::Digit3, Some(PRIMARY + 1)),
    ] {
        if keys.just_pressed(key) && model.is_none_or(|i: usize| MODELS[i].installed()) {
            next.model = model;
        }
    }
    if keys.just_pressed(KeyCode::KeyN) {
        next.normal_map = !next.normal_map;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        next.level = !next.level;
    }
    if next != *shown {
        let rebuild = next.model != shown.model || next.level != shown.level;
        *shown = next;
        if rebuild {
            commands.run_system_cached(show);
        }
    }
}

fn spawn_help(mut commands: Commands) {
    commands.spawn((
        Help,
        Text::new(""),
        TextFont::from_font_size(FontSize::Px(15.0)),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(14),
            left: px(16),
            ..default()
        },
    ));
}

fn refresh_help(
    shown: Res<Shown>,
    diagnostics: Res<DiagnosticsStore>,
    mut text: Single<&mut Text, With<Help>>,
) {
    let get = |path| diagnostics.get(path).and_then(|d| d.smoothed());
    text.0 = format!(
        "COMPARISON  {}   {:.0} fps  {:.1} ms\n1 animated   2 Tripo 50k   3 Tripo 25k\nN relief: {}   G paws levelled: {}",
        shown.model.map_or("animated", |i| MODELS[i].name),
        get(&FrameTimeDiagnosticsPlugin::FPS).unwrap_or_default(),
        get(&FrameTimeDiagnosticsPlugin::FRAME_TIME).unwrap_or_default(),
        if shown.normal_map { "on" } else { "off" },
        if shown.level { "on" } else { "off" },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_models_are_in_the_game() {
        for model in &MODELS[..=PRIMARY] {
            assert!(model.installed(), "{} is missing", model.file);
        }
    }

    #[test]
    fn levelled_paws_touch_the_ground() {
        let model = &MODELS[PRIMARY];
        let (gap, front, hind) = model.paws.unwrap();
        for paw in [Vec3::new(0.09, gap, front), Vec3::new(0.14, 0.0, -hind)] {
            let y = model.placement(true).transform_point(paw).y;
            assert!(y.abs() < 0.0005, "a paw is {y} m from the ground");
        }
        let nose = model.placement(true).transform_point(Vec3::Z * 0.5);
        assert!(nose.z < -0.4, "he looks forward");
    }
}

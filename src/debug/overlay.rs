//! F3: frame rate, frame time and position. F4: free camera. F12: screenshot.

use super::Options;
use crate::{camera::FreeCamera, player::movement::Body};
use bevy::{
    diagnostic::{DiagnosticsStore, EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

#[derive(Component)]
struct Overlay;

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            FrameTimeDiagnosticsPlugin::default(),
            EntityCountDiagnosticsPlugin::default(),
        ))
        .add_systems(Startup, spawn)
        .add_systems(Update, (keys, refresh));
    }
}

fn spawn(mut commands: Commands, options: Res<Options>) {
    commands.spawn((
        Overlay,
        Text::new(""),
        TextFont::from_font_size(FontSize::Px(14.0)),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            right: px(16),
            ..default()
        },
        if options.debug {
            Visibility::Visible
        } else {
            Visibility::Hidden
        },
    ));
}

fn keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    options: Res<Options>,
    mut free: ResMut<FreeCamera>,
    mut overlay: Single<&mut Visibility, With<Overlay>>,
) {
    if keys.just_pressed(KeyCode::F3) {
        **overlay = match **overlay {
            Visibility::Hidden => Visibility::Visible,
            _ => Visibility::Hidden,
        };
    }
    if keys.just_pressed(KeyCode::F4) {
        free.0 = !free.0;
    }
    if keys.just_pressed(KeyCode::F12) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if std::fs::create_dir_all(&options.out).is_ok() {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(options.out.join(format!("photo-{stamp}.png"))));
        }
    }
}

fn refresh(
    diagnostics: Res<DiagnosticsStore>,
    bodies: Query<&Body>,
    overlay: Single<(&mut Text, &Visibility), With<Overlay>>,
) {
    let (mut text, visibility) = overlay.into_inner();
    if *visibility == Visibility::Hidden {
        return;
    }
    let get = |path| {
        diagnostics
            .get(path)
            .and_then(|d| d.smoothed())
            .unwrap_or_default()
    };
    let at = bodies.iter().next().map_or(Vec3::ZERO, |b| b.position);
    let speed = bodies.iter().next().map_or(0.0, |b| b.ground_speed());
    text.0 = format!(
        "{:.0} fps   {:.1} ms\n{:.0} entities\nx {:.1}  y {:.2}  z {:.1}\n{speed:.1} m/s",
        get(&FrameTimeDiagnosticsPlugin::FPS),
        get(&FrameTimeDiagnosticsPlugin::FRAME_TIME),
        get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT),
        at.x,
        at.y,
        at.z,
    );
}

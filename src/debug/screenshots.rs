//! Reproducible screenshots: fixed views, taken once everything has loaded.

use super::{Offscreen, Options};
use crate::{
    camera::OrbitCamera,
    characters::{animation::Motion, boxer::Studio, lineup},
    collectibles::ball_position,
    core::config::{Tuning, WorldDef},
    physics::CollisionWorld,
    player::{
        Control, Jussi, PlayerSystems, Sitting,
        movement::{Body, Intent, facing},
    },
};
use bevy::{
    prelude::*,
    render::{Render, RenderApp, render_resource::PipelineCache, view::screenshot::Screenshot},
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

enum Shot {
    /// Camera position and target in the world; heights are above the ground.
    World(Vec3, Vec3),
    /// Relative to Jussi: x right, y up, z behind.
    Jussi(Vec3, Vec3),
    /// The normal game camera, with this pitch.
    Game(f32),
    /// Close to ball number n.
    Ball(usize),
    /// The three animals on a stage, from this height and distance.
    Lineup(f32, f32),
}

struct View {
    name: &'static str,
    shot: Shot,
    /// Where Jussi stands and looks (degrees), if not at the start.
    jussi: Option<(f32, f32, f32)>,
    /// Running speed: 0 stand, 1 run, 2 sprint.
    pace: u8,
    sit: bool,
    jump: bool,
}

const fn view(name: &'static str, shot: Shot) -> View {
    View {
        name,
        shot,
        jussi: None,
        pace: 0,
        sit: false,
        jump: false,
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const VIEWS: &[View] = &[
    view("gameplay", Shot::Game(-0.20)),
    view(
        "garden_overview",
        Shot::World(v(15.0, 9.5, 21.0), v(-2.5, 0.0, -4.0)),
    ),
    view("house", Shot::World(v(2.6, 1.7, 0.6), v(-5.4, 2.1, -9.0))),
    view(
        "jussi_closeup",
        Shot::Jussi(v(0.62, 0.80, -1.12), v(0.0, 0.62, -0.28)),
    ),
    view(
        "jussi_front",
        Shot::Jussi(v(0.0, 0.62, -2.0), v(0.0, 0.42, 0.0)),
    ),
    view(
        "jussi_side",
        Shot::Jussi(v(1.75, 0.55, -0.05), v(0.0, 0.42, -0.05)),
    ),
    View {
        pace: 1,
        jussi: Some((2.0, 9.0, 60.0)),
        ..view(
            "jussi_trot",
            Shot::Jussi(v(1.8, 0.5, -0.3), v(0.0, 0.40, -0.05)),
        )
    },
    View {
        pace: 2,
        jussi: Some((2.0, 9.0, 60.0)),
        ..view(
            "jussi_sprint",
            Shot::Jussi(v(1.9, 0.55, -0.7), v(0.0, 0.40, -0.05)),
        )
    },
    View {
        jump: true,
        pace: 1,
        jussi: Some((2.0, 9.0, 60.0)),
        ..view(
            "jussi_jump",
            Shot::Jussi(v(1.9, 0.6, -0.6), v(0.0, 0.40, -0.05)),
        )
    },
    View {
        sit: true,
        ..view(
            "jussi_sit",
            Shot::Jussi(v(1.25, 0.6, -1.0), v(0.0, 0.40, 0.0)),
        )
    },
    view("lake", Shot::World(v(7.0, 1.5, -5.0), v(22.0, 1.0, -60.0))),
    view("grass", Shot::World(v(-0.2, 0.22, 3.4), v(-1.4, 0.16, 0.0))),
    view("ball", Shot::Ball(0)),
    view("shed", Shot::World(v(8.2, 1.5, -5.6), v(13.4, 0.9, -12.0))),
    view("sandpit", Shot::World(v(7.4, 1.5, 6.0), v(11.2, 0.2, 2.6))),
    view(
        "vegetables",
        Shot::World(v(-10.6, 1.4, 7.4), v(-14.8, 0.2, 3.2)),
    ),
    view("birches", Shot::World(v(9.4, 1.3, 7.6), v(16.0, 2.0, 12.0))),
    view(
        "lilacs",
        Shot::World(v(-10.8, 1.2, 9.4), v(-16.4, 0.8, 13.2)),
    ),
    view(
        "meadow",
        Shot::World(v(-1.0, 1.9, 12.4), v(-5.0, 1.4, 30.0)),
    ),
];

/// The three animals together. Not part of `all`, because the stage and the
/// extra animals must not appear in pictures of the game.
const LINEUP: &[View] = &[
    View {
        // The player waits out of sight.
        jussi: Some((14.0, 6.0, 0.0)),
        ..view("lineup", Shot::Lineup(0.42, 5.2))
    },
    View {
        // The player waits out of sight.
        jussi: Some((14.0, 6.0, 0.0)),
        ..view("lineup_side", Shot::Lineup(0.42, 7.6))
    },
];

/// Close looks at a 3D model of Jussi: `--screenshot compare`.
const COMPARE: &[View] = &[
    view("compare_chase", Shot::Game(-0.20)),
    view(
        "compare_front",
        Shot::Jussi(v(0.0, 0.62, -2.1), v(0.0, 0.42, 0.0)),
    ),
    view(
        "compare_three_quarter",
        Shot::Jussi(v(1.05, 0.72, -1.45), v(0.0, 0.42, -0.04)),
    ),
    view(
        "compare_side_sun",
        Shot::Jussi(v(-1.75, 0.55, 0.0), v(0.0, 0.40, 0.0)),
    ),
    view(
        "compare_side_shade",
        Shot::Jussi(v(1.75, 0.55, 0.0), v(0.0, 0.40, 0.0)),
    ),
    view(
        "compare_back",
        Shot::Jussi(v(-0.95, 0.80, 1.45), v(0.0, 0.42, 0.0)),
    ),
    view(
        "compare_face",
        Shot::Jussi(v(-0.32, 0.72, -1.12), v(0.0, 0.67, -0.36)),
    ),
    View {
        // Hard, flat boards show whether the paws touch.
        jussi: Some((-6.2, -4.9, 90.0)),
        ..view(
            "compare_paws",
            Shot::Jussi(v(1.25, 0.16, -0.05), v(0.0, 0.14, 0.05)),
        )
    },
];

pub fn exists(name: &str) -> bool {
    ["all", "compare"].contains(&name)
        || VIEWS
            .iter()
            .chain(LINEUP)
            .chain(COMPARE)
            .any(|v| v.name == name)
}

pub fn names() -> String {
    VIEWS
        .iter()
        .chain(LINEUP)
        .chain(COMPARE)
        .map(|v| v.name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Set by the renderer while shaders are still being compiled.
#[derive(Resource, Clone, Default)]
struct Compiling(Arc<AtomicBool>);

#[derive(Resource, Default)]
struct Progress {
    index: usize,
    /// Seconds in this view, counted only when nothing is loading.
    ready: f32,
    set_up: bool,
    captured: bool,
}

pub struct ScreenshotPlugin;

impl Plugin for ScreenshotPlugin {
    fn build(&self, app: &mut App) {
        let compiling = Compiling::default();
        let wanted = app.world().resource::<Options>().screenshot.clone();
        if let Some(side) = wanted.and_then(|w| LINEUP.iter().position(|v| v.name == w)) {
            app.add_systems(
                PostStartup,
                (move || side == 1).pipe(
                    |In(side): In<bool>, studio: Studio, world: Res<CollisionWorld>| {
                        lineup::spawn(studio, world, side)
                    },
                ),
            );
        }
        app.insert_resource(compiling.clone())
            .init_resource::<Progress>()
            .add_systems(Update, (direct, aim).chain().after(PlayerSystems::Present));
        app.sub_app_mut(RenderApp)
            .insert_resource(compiling)
            .add_systems(Render, |cache: Res<PipelineCache>, flag: Res<Compiling>| {
                flag.0.store(
                    cache.waiting_pipelines().next().is_some(),
                    Ordering::Relaxed,
                );
            });
    }
}

fn selected(options: &Options) -> Vec<&'static View> {
    let name = options.screenshot.as_deref().unwrap_or("all");
    VIEWS
        .iter()
        .filter(|v| name == "all" || v.name == name)
        .chain(LINEUP.iter().filter(|v| v.name == name))
        .chain(
            COMPARE
                .iter()
                .filter(|v| name == "compare" || v.name == name),
        )
        .collect()
}

fn direct(
    mut commands: Commands,
    time: Res<Time<Real>>,
    options: Res<Options>,
    screen: Res<Offscreen>,
    compiling: Res<Compiling>,
    world: Res<CollisionWorld>,
    def: Res<WorldDef>,
    mut progress: ResMut<Progress>,
    mut control: ResMut<Control>,
    jussi: Single<(&mut Body, &mut Sitting, Option<&mut Motion>), With<Jussi>>,
    capturing: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let views = selected(&options);
    let Some(view) = views.get(progress.index) else {
        if capturing.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    let (mut body, mut sitting, motion) = jussi.into_inner();
    if !progress.set_up {
        progress.set_up = true;
        progress.ready = 0.0;
        let (x, z, yaw) = view
            .jussi
            .unwrap_or((def.spawn.0, def.spawn.1, def.spawn_yaw));
        let y = world.terrain.height(Vec2::new(x, z));
        *body = Body::new(v(x, y, z), yaw.to_radians());
        sitting.0 = view.sit;
        if let Some(mut motion) = motion {
            *motion = Motion::default();
        }
    }
    // The first view waits longer: shaders, light and reflections settle.
    let settle = if progress.index == 0 { 3.0 } else { 0.9 };
    if compiling.0.load(Ordering::Relaxed) || time.delta_secs() > 0.3 {
        // Start this view over, so he does not run on while loading.
        progress.set_up = false;
        control.0 = Intent::default();
        return;
    }
    progress.ready += time.delta_secs().min(0.05);
    let left = settle - progress.ready;
    control.0 = Intent {
        direction: if view.pace > 0 && left < 0.8 {
            facing(body.yaw)
        } else {
            Vec2::ZERO
        },
        sprint: view.pace > 1,
        jump: view.jump && left < 0.2 && left > 0.1,
    };
    if left <= 0.0 && !progress.captured {
        progress.captured = true;
        screen.photograph(&mut commands, &options.out, view.name);
    } else if progress.captured && capturing.is_empty() {
        progress.index += 1;
        progress.set_up = false;
        progress.captured = false;
    }
}

fn aim(
    options: Res<Options>,
    progress: Res<Progress>,
    tuning: Res<Tuning>,
    world: Res<CollisionWorld>,
    def: Res<WorldDef>,
    jussi: Single<&Transform, (With<Jussi>, Without<OrbitCamera>)>,
    camera: Single<(&mut Transform, &mut Projection), With<OrbitCamera>>,
) {
    let views = selected(&options);
    let Some(view) = views.get(progress.index) else {
        return;
    };
    let (mut camera, mut projection) = camera.into_inner();
    let lift = |p: Vec3| p + Vec3::Y * world.terrain.height(p.xz());
    *camera = match view.shot {
        Shot::World(from, to) => {
            Transform::from_translation(lift(from)).looking_at(lift(to), Vec3::Y)
        }
        Shot::Jussi(from, to) => Transform::from_translation(jussi.transform_point(from))
            .looking_at(jussi.transform_point(to), Vec3::Y),
        Shot::Game(pitch) => {
            let yaw = jussi.rotation.to_euler(EulerRot::YXZ).0;
            let rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
            let focus = jussi.translation + Vec3::Y * tuning.camera.target_height;
            Transform::from_translation(
                focus + rotation * Vec3::Z * tuning.camera.distance + Vec3::Y * 0.12,
            )
            .with_rotation(rotation)
        }
        Shot::Ball(n) => {
            let b = ball_position(&def, &world, n);
            Transform::from_translation(b + v(0.32, 0.22, 0.48))
                .looking_at(b + Vec3::Y * 0.03, Vec3::Y)
        }
        Shot::Lineup(height, distance) => {
            // Far away with a long lens: level, and hardly any perspective.
            if let Projection::Perspective(p) = &mut *projection {
                p.fov = 14f32.to_radians();
            }
            let at = v(lineup::PLACE.x, 0.0, lineup::PLACE.y);
            let at = lift(at) + Vec3::Y * (lineup::STAGE + height);
            Transform::from_translation(at - Vec3::Z * distance).looking_at(at, Vec3::Y)
        }
    };
}

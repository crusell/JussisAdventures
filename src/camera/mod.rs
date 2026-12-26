//! Third-person camera that follows close behind Jussi, plus a free camera.

use crate::{
    core::{
        GameState, RestartWorld,
        config::Tuning,
        math::{angle_delta, damp, smoothstep},
    },
    debug::{Offscreen, Options},
    environment::sky,
    physics::CollisionWorld,
    player::{Jussi, PlayerSystems, movement::Body},
    rendering::GraphicsSettings,
};
use bevy::{
    camera::RenderTarget,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

#[derive(Component)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    /// Distance after making room for walls.
    actual: f32,
    focus: Vec3,
    since_manual: f32,
    /// Forget the smoothing and jump to the right place.
    pub snap: bool,
}

impl OrbitCamera {
    fn new(yaw: f32, distance: f32, focus: Vec3) -> Self {
        Self {
            yaw,
            pitch: -0.20,
            distance,
            actual: distance,
            focus,
            since_manual: 0.0,
            snap: true,
        }
    }

    #[cfg(test)]
    pub fn facing(yaw: f32) -> Self {
        Self::new(yaw, 3.0, Vec3::ZERO)
    }
}

/// Developer camera that flies freely.
#[derive(Resource, Default)]
pub struct FreeCamera(pub bool);

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FreeCamera>()
            .add_systems(PostStartup, spawn.after(PlayerSystems::Spawn))
            .add_systems(
                Update,
                (
                    manage_cursor,
                    (look, follow.run_if(not_free), fly.run_if(is_free))
                        .chain()
                        .after(PlayerSystems::Present)
                        .run_if(|o: Res<Options>| o.screenshot.is_none()),
                ),
            );
    }
}

fn is_free(free: Res<FreeCamera>) -> bool {
    free.0
}

fn not_free(free: Res<FreeCamera>) -> bool {
    !free.0
}

fn spawn(
    mut commands: Commands,
    tuning: Res<Tuning>,
    graphics: Res<GraphicsSettings>,
    options: Res<Options>,
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window, With<PrimaryWindow>>,
    jussi: Single<&Body, With<Jussi>>,
) {
    commands.insert_resource(FreeCamera(options.free_camera));
    let mut camera = commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: tuning.camera.fov_degrees.to_radians(),
            near: 0.05,
            far: 2000.0,
            ..default()
        }),
        Transform::from_translation(jussi.position + Vec3::new(0.0, 1.5, 4.0)),
        OrbitCamera::new(jussi.yaw, tuning.camera.distance, jussi.position),
        sky::camera_look(&graphics),
        IsDefaultUiCamera,
    ));
    if options.automated() {
        let screen = Offscreen::new(&mut images, window.physical_size());
        camera.insert(RenderTarget::Image(screen.0.clone().into()));
        commands.insert_resource(screen);
    }
}

/// The mouse belongs to the game while playing and to the player in menus.
fn manage_cursor(
    state: Res<State<GameState>>,
    options: Res<Options>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    mut started: Local<bool>,
) {
    if options.automated() {
        return;
    }
    let (window, mut cursor) = window.into_inner();
    let wanted = *state.get() == GameState::Playing && window.focused;
    let held = cursor.grab_mode != CursorGrabMode::None;
    if !wanted && held {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
    if wanted
        && !held
        && (state.is_changed() || !*started || buttons.just_pressed(MouseButton::Left))
    {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
        *started = true;
    }
}

fn look(
    time: Res<Time>,
    state: Res<State<GameState>>,
    tuning: Res<Tuning>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    gamepads: Query<&Gamepad>,
    jussi: Query<&Body, With<Jussi>>,
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    mut cameras: Query<&mut OrbitCamera>,
) {
    let t = &tuning.camera;
    let dt = time.delta_secs();
    for mut cam in &mut cameras {
        if *state.get() == GameState::Victory {
            // A slow, proud circle around the champion.
            cam.yaw += dt * 0.35;
            cam.pitch += (-0.16 - cam.pitch) * damp(1.5, dt);
            continue;
        }
        if *state.get() != GameState::Playing {
            continue;
        }
        let mut turn = Vec2::ZERO;
        if cursor.grab_mode != CursorGrabMode::None {
            turn += motion.delta * t.mouse_sensitivity;
            cam.distance =
                (cam.distance - scroll.delta.y * 0.12).clamp(t.min_distance, t.max_distance);
        }
        for pad in &gamepads {
            let s = pad.right_stick();
            if s.length() > 0.12 {
                turn += Vec2::new(s.x, -s.y) * t.stick_sensitivity * dt;
            }
        }
        cam.yaw -= turn.x;
        cam.pitch = (cam.pitch - turn.y).clamp(-1.25, 0.45);
        cam.since_manual = if turn.length() > 1e-4 {
            0.0
        } else {
            cam.since_manual + dt
        };

        // Drift gently behind him when the player leaves the camera alone.
        if t.auto_center
            && cam.since_manual > 1.2
            && let Ok(body) = jussi.single()
        {
            let d = angle_delta(cam.yaw, body.yaw);
            // Not when he runs towards the camera; that would spin the world.
            let calm = 1.0 - smoothstep(1.7, 2.5, d.abs());
            let speed = smoothstep(1.0, 5.0, body.ground_speed());
            cam.yaw += d * damp(1.3 * calm * speed, dt);
        }
    }
}

fn follow(
    time: Res<Time<Real>>,
    tuning: Res<Tuning>,
    world: Res<CollisionWorld>,
    mut restarts: MessageReader<RestartWorld>,
    jussi: Query<(&Body, &Transform), (With<Jussi>, Without<OrbitCamera>)>,
    mut cameras: Query<(&mut OrbitCamera, &mut Transform, &mut Projection)>,
) {
    let t = &tuning.camera;
    let dt = time.delta_secs().min(0.05);
    let Ok((body, at)) = jussi.single() else {
        return;
    };
    let restarted = restarts.read().count() > 0;
    for (mut cam, mut transform, mut projection) in &mut cameras {
        if restarted {
            cam.yaw = body.yaw;
            cam.pitch = -0.20;
            cam.snap = true;
        }
        let target = at.translation + Vec3::Y * t.target_height;
        if cam.snap {
            cam.focus = target;
            cam.actual = cam.distance;
            cam.snap = false;
        }
        // Sideways he stays put on screen; jumps and bumps are softened.
        let xz = cam.focus.xz().lerp(target.xz(), damp(20.0, dt));
        cam.focus = Vec3::new(
            xz.x,
            cam.focus.y + (target.y - cam.focus.y) * damp(8.0, dt),
            xz.y,
        );

        let rotation = Quat::from_euler(EulerRot::YXZ, cam.yaw, cam.pitch, 0.0);
        let back = rotation * Vec3::Z;
        let clear = world.camera_clearance(cam.focus, back, cam.distance);
        let rate = if clear < cam.actual { 24.0 } else { 3.5 };
        cam.actual += (clear - cam.actual) * damp(rate, dt);
        transform.translation = cam.focus + back * cam.actual + Vec3::Y * 0.12;
        transform.rotation = rotation;

        if let Projection::Perspective(p) = &mut *projection {
            let boost = smoothstep(4.5, 7.5, body.ground_speed()) * t.sprint_fov_boost;
            let goal = (t.fov_degrees + boost).to_radians();
            p.fov += (goal - p.fov) * damp(4.0, dt);
        }
    }
}

fn fly(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<(&OrbitCamera, &mut Transform)>,
) {
    for (cam, mut t) in &mut cameras {
        t.rotation = Quat::from_euler(EulerRot::YXZ, cam.yaw, cam.pitch, 0.0);
        let key =
            |plus, minus| keys.pressed(plus) as i32 as f32 - keys.pressed(minus) as i32 as f32;
        let wish = t.rotation
            * Vec3::new(
                key(KeyCode::KeyL, KeyCode::KeyJ),
                key(KeyCode::KeyO, KeyCode::KeyU),
                key(KeyCode::KeyK, KeyCode::KeyI),
            );
        let fast = if keys.pressed(KeyCode::ShiftLeft) {
            14.0
        } else {
            4.0
        };
        t.translation += wish * fast * time.delta_secs();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// Yaw and pitch after moving the mouse this far.
    fn drag(delta: Vec2, grabbed: bool) -> (f32, f32) {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.insert_resource(State::new(GameState::Playing));
        world.insert_resource(crate::core::config::load::<Tuning>("config/tuning.ron").unwrap());
        world.insert_resource(AccumulatedMouseMotion { delta });
        world.init_resource::<AccumulatedMouseScroll>();
        world.spawn((
            PrimaryWindow,
            CursorOptions {
                grab_mode: if grabbed {
                    CursorGrabMode::Locked
                } else {
                    CursorGrabMode::None
                },
                ..default()
            },
        ));
        let id = world.spawn(OrbitCamera::facing(0.0)).id();
        world.run_system_once(look).unwrap();
        let c = world.get::<OrbitCamera>(id).unwrap();
        (c.yaw, c.pitch)
    }

    #[test]
    fn the_mouse_turns_the_camera() {
        let still = drag(Vec2::ZERO, true);
        assert!(
            drag(Vec2::new(50.0, 0.0), true).0 < still.0,
            "right turns right"
        );
        assert!(drag(Vec2::new(0.0, -50.0), true).1 > still.1, "up looks up");
        assert!(
            drag(Vec2::new(0.0, 1e6), true).1 >= -1.25,
            "never upside down"
        );
        assert_eq!(drag(Vec2::new(50.0, 50.0), false), still, "free mouse");
    }
}

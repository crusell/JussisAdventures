//! The player: reading controls and moving Jussi.

pub mod movement;

use crate::{
    camera::OrbitCamera,
    core::{
        GameState, RestartWorld,
        config::{Tuning, WorldDef},
    },
    debug::Options,
    environment::FoliageMaterials,
    physics::CollisionWorld,
    rendering::{
        foliage::FoliageMaterial,
        particles::{Burst, BurstKind},
    },
};
use bevy::{app::RunFixedMainLoop, prelude::*};
use movement::{Body, Intent, step};

#[derive(Component)]
pub struct Jussi;

/// Whether the player asked him to sit.
#[derive(Component, Default)]
pub struct Sitting(pub bool);

/// What the player (or the autopilot) wants right now.
#[derive(Resource, Default)]
pub struct Control(pub Intent);

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlayerSystems {
    /// Jussi is created (in PostStartup). Whoever needs him runs after this.
    Spawn,
    /// The drawn position has been updated for this frame.
    Present,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Control>()
            .insert_resource(Time::<Fixed>::from_hz(120.0))
            // After Startup, because the ground must exist first.
            .add_systems(PostStartup, spawn.in_set(PlayerSystems::Spawn))
            .add_systems(
                RunFixedMainLoop,
                read_controls
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(|o: Res<Options>| !o.automated()),
            )
            .add_systems(FixedUpdate, simulate)
            .add_systems(
                Update,
                (restart, present, tell_foliage, kick_up_turf)
                    .chain()
                    .in_set(PlayerSystems::Present),
            );
    }
}

fn start_body(def: &WorldDef, world: &CollisionWorld) -> Body {
    let at = Vec2::from(def.spawn);
    let y = world.terrain.height(at);
    Body::new(Vec3::new(at.x, y, at.y), def.spawn_yaw.to_radians())
}

fn spawn(mut commands: Commands, def: Res<WorldDef>, world: Res<CollisionWorld>) {
    commands.spawn((
        Name::new("Jussi"),
        Jussi,
        Sitting::default(),
        start_body(&def, &world),
        Transform::default(),
        Visibility::default(),
    ));
}

fn read_controls(
    state: Res<State<GameState>>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    camera: Query<&OrbitCamera>,
    mut control: ResMut<Control>,
    mut sitting: Query<&mut Sitting>,
) {
    if *state.get() != GameState::Playing {
        control.0 = Intent::default();
        return;
    }
    let axis = |plus: [KeyCode; 2], minus: [KeyCode; 2]| {
        keys.any_pressed(plus) as i32 as f32 - keys.any_pressed(minus) as i32 as f32
    };
    let mut stick = Vec2::new(
        axis(
            [KeyCode::KeyD, KeyCode::ArrowRight],
            [KeyCode::KeyA, KeyCode::ArrowLeft],
        ),
        axis(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
    );
    let mut sprint = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let mut jump = keys.just_pressed(KeyCode::Space);
    let mut sit = keys.just_pressed(KeyCode::KeyC);
    for pad in &gamepads {
        let left = pad.left_stick();
        if left.length() > 0.15 {
            stick += left;
        }
        sprint |=
            pad.pressed(GamepadButton::RightTrigger2) || pad.pressed(GamepadButton::LeftThumb);
        jump |= pad.just_pressed(GamepadButton::South);
        sit |= pad.just_pressed(GamepadButton::East);
    }
    let yaw = camera.iter().next().map_or(0.0, |c| c.yaw);
    let forward = movement::facing(yaw);
    let right = Vec2::new(-forward.y, forward.x);
    let direction = (forward * stick.y + right * stick.x).clamp_length_max(1.0);

    control.0.direction = direction;
    control.0.sprint = sprint;
    // Remember a jump until the next physics step has seen it.
    control.0.jump |= jump;
    for mut s in &mut sitting {
        if direction.length() > 0.05 || jump {
            s.0 = false;
        } else if sit {
            s.0 = !s.0;
        }
    }
}

fn simulate(
    time: Res<Time>,
    tuning: Res<Tuning>,
    world: Res<CollisionWorld>,
    mut control: ResMut<Control>,
    mut bodies: Query<&mut Body, With<Jussi>>,
    mut landings: MessageWriter<Burst>,
) {
    for mut body in &mut bodies {
        step(
            &mut body,
            control.0,
            &world,
            &tuning.movement,
            time.delta_secs(),
        );
        if body.landed_with > 3.0 {
            landings.write(Burst {
                at: body.position,
                kind: BurstKind::Turf(16),
            });
        }
    }
    control.0.jump = false;
}

fn restart(
    mut restarts: MessageReader<RestartWorld>,
    def: Res<WorldDef>,
    world: Res<CollisionWorld>,
    mut bodies: Query<(&mut Body, &mut Sitting), With<Jussi>>,
) {
    if restarts.read().count() == 0 {
        return;
    }
    for (mut body, mut sitting) in &mut bodies {
        *body = start_body(&def, &world);
        sitting.0 = false;
    }
}

/// Draws him between the last two physics steps, so motion is smooth at any
/// frame rate.
fn present(fixed: Res<Time<Fixed>>, mut bodies: Query<(&Body, &mut Transform), With<Jussi>>) {
    let t = fixed.overstep_fraction();
    for (body, mut transform) in &mut bodies {
        transform.translation = body.previous.lerp(body.position, t);
        let turn = crate::core::math::angle_delta(body.previous_yaw, body.yaw);
        transform.rotation = Quat::from_rotation_y(body.previous_yaw + turn * t);
    }
}

fn tell_foliage(
    jussi: Query<&Transform, With<Jussi>>,
    handles: Res<FoliageMaterials>,
    mut materials: ResMut<Assets<FoliageMaterial>>,
) {
    let Ok(at) = jussi.single() else { return };
    for handle in &handles.0 {
        // Only touch a material when he moved; it is uploaded again each time.
        if materials
            .get(handle)
            .is_some_and(|m| m.extension.visitor.xyz().distance(at.translation) > 0.004)
            && let Some(mut m) = materials.get_mut(handle)
        {
            m.extension.visitor = at.translation.extend(m.extension.visitor.w);
        }
    }
}

fn kick_up_turf(
    time: Res<Time>,
    bodies: Query<&Body, With<Jussi>>,
    mut clock: Local<f32>,
    mut bursts: MessageWriter<Burst>,
) {
    *clock += time.delta_secs();
    for body in &bodies {
        if body.grounded && body.ground_speed() > 6.0 && *clock > 0.09 {
            *clock = 0.0;
            let back = movement::facing(body.yaw) * -0.25;
            bursts.write(Burst {
                at: body.position + Vec3::new(back.x, 0.0, back.y),
                kind: BurstKind::Turf(4),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// What the game understands when these keys go down, camera facing `yaw`.
    fn press(keys: &[KeyCode], yaw: f32, state: GameState) -> Intent {
        let mut world = World::new();
        let mut input = ButtonInput::<KeyCode>::default();
        keys.iter().for_each(|k| input.press(*k));
        world.insert_resource(input);
        world.insert_resource(State::new(state));
        world.init_resource::<Control>();
        world.spawn(OrbitCamera::facing(yaw));
        world.run_system_once(read_controls).unwrap();
        world.resource::<Control>().0
    }

    #[test]
    fn keys_move_him_relative_to_the_camera() {
        for yaw in [0.0, 1.0, -2.5] {
            let ahead = movement::facing(yaw);
            let go = |k| press(&[k], yaw, GameState::Playing).direction;
            assert!(go(KeyCode::KeyW).distance(ahead) < 1e-4);
            assert!(go(KeyCode::KeyS).distance(-ahead) < 1e-4);
            assert!(go(KeyCode::KeyD).distance(-go(KeyCode::KeyA)) < 1e-4);
        }
        // Camera looking north (-z): D is east (+x).
        let d = press(&[KeyCode::KeyD], 0.0, GameState::Playing).direction;
        assert!(d.distance(Vec2::X) < 1e-4, "{d}");
        let both = press(&[KeyCode::KeyW, KeyCode::KeyD], 0.0, GameState::Playing);
        assert!(
            both.direction.length() < 1.001,
            "diagonals must not be faster"
        );
    }

    #[test]
    fn sprint_and_jump_work_but_not_in_a_menu() {
        let keys = [KeyCode::KeyW, KeyCode::ShiftLeft, KeyCode::Space];
        let play = press(&keys, 0.0, GameState::Playing);
        assert!(play.sprint && play.jump);
        let menu = press(&keys, 0.0, GameState::Paused);
        assert!(!menu.sprint && !menu.jump && menu.direction == Vec2::ZERO);
    }
}

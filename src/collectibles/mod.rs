//! Tennis balls: placing, finding and counting them, and winning.

use crate::{
    core::{GameState, RestartWorld, config::WorldDef},
    physics::CollisionWorld,
    player::{Jussi, movement::Body},
    rendering::{
        particles::{Burst, BurstKind},
        textures,
    },
};
use bevy::prelude::*;

pub const BALL_RADIUS: f32 = 0.105;
/// How close Jussi's body must come. Generous, because catching is fun.
const REACH: f32 = 0.58;

#[derive(Component)]
pub struct TennisBall {
    pub index: usize,
    rest: Vec3,
}

/// Which balls have been found in this world.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Progress {
    found: Vec<bool>,
    pub seconds: f32,
}

impl Progress {
    pub fn new(total: usize) -> Self {
        Self {
            found: vec![false; total],
            seconds: 0.0,
        }
    }

    /// Returns true only the first time a ball is found.
    pub fn collect(&mut self, index: usize) -> bool {
        match self.found.get_mut(index) {
            Some(f) if !*f => {
                *f = true;
                true
            }
            _ => false,
        }
    }

    pub fn count(&self) -> usize {
        self.found.iter().filter(|f| **f).count()
    }

    pub fn total(&self) -> usize {
        self.found.len()
    }

    pub fn complete(&self) -> bool {
        self.count() == self.total()
    }

    pub fn is_found(&self, index: usize) -> bool {
        self.found[index]
    }
}

/// True during the victory party.
#[derive(Resource, Default)]
pub struct Celebrating(pub bool);

#[derive(Message)]
pub struct BallFound;

pub struct CollectiblePlugin;

impl Plugin for CollectiblePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Celebrating>()
            .add_message::<BallFound>()
            .add_systems(PostStartup, place)
            .add_systems(
                Update,
                (reset, collect.run_if(in_state(GameState::Playing)), shine).chain(),
            )
            .add_systems(OnEnter(GameState::Victory), |mut c: ResMut<Celebrating>| {
                c.0 = true
            })
            .add_systems(OnExit(GameState::Victory), |mut c: ResMut<Celebrating>| {
                c.0 = false
            });
    }
}

/// Where ball `index` lies: on top of whatever is at that spot.
pub fn ball_position(def: &WorldDef, world: &CollisionWorld, index: usize) -> Vec3 {
    let at = Vec2::from(def.balls[index].at);
    let y = world.ground(at, world.terrain.height(at) + 1.2);
    Vec3::new(at.x, y + BALL_RADIUS, at.y)
}

pub fn touches(body: Vec3, ball: Vec3) -> bool {
    let d = ball - body;
    d.xz().length() < REACH && d.y > -0.35 && d.y < 0.85
}

fn place(
    mut commands: Commands,
    def: Res<WorldDef>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<CollisionWorld>,
) {
    let felt = images.add(textures::tennis_ball());
    let mesh = meshes.add(Sphere::new(BALL_RADIUS).mesh().uv(48, 28));
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(felt.clone()),
        // A trace of its own light keeps it readable in deep shade.
        emissive: LinearRgba::WHITE * 1500.0,
        emissive_exposure_weight: 1.0,
        emissive_texture: Some(felt),
        perceptual_roughness: 0.95,
        reflectance: 0.15,
        ..default()
    });
    for index in 0..def.balls.len() {
        let rest = ball_position(&def, &world, index);
        commands.spawn((
            Name::new(format!("Tennis ball {}", index + 1)),
            TennisBall { index, rest },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(rest),
        ));
    }
    commands.insert_resource(Progress::new(def.balls.len()));
}

fn reset(
    mut restarts: MessageReader<RestartWorld>,
    mut progress: ResMut<Progress>,
    mut balls: Query<&mut Visibility, With<TennisBall>>,
) {
    if restarts.read().count() > 0 {
        *progress = Progress::new(progress.total());
        for mut v in &mut balls {
            *v = Visibility::Inherited;
        }
    }
}

fn collect(
    time: Res<Time>,
    mut progress: ResMut<Progress>,
    jussi: Query<&Body, With<Jussi>>,
    mut balls: Query<(&TennisBall, &Transform, &mut Visibility)>,
    mut bursts: MessageWriter<Burst>,
    mut found: MessageWriter<BallFound>,
    mut next: ResMut<NextState<GameState>>,
) {
    if !progress.complete() {
        progress.seconds += time.delta_secs();
    }
    let Ok(body) = jussi.single() else { return };
    for (ball, at, mut visibility) in &mut balls {
        if touches(body.position, ball.rest) && progress.collect(ball.index) {
            *visibility = Visibility::Hidden;
            bursts.write(Burst {
                at: at.translation,
                kind: BurstKind::Sparkle,
            });
            found.write(BallFound);
            if progress.complete() {
                next.set(GameState::Victory);
            }
        }
    }
}

/// Little hops and a lazy spin: "look at me, I am a ball!"
fn shine(time: Res<Time>, mut balls: Query<(&TennisBall, &mut Transform)>) {
    for (ball, mut t) in &mut balls {
        let s = time.elapsed_secs() * 0.55 + ball.index as f32 * 0.37;
        let beat = s.fract();
        // Two shrinking bounces, then a rest.
        let hop = |start: f32, len: f32, h: f32| {
            let u = (beat - start) / len;
            if (0.0..1.0).contains(&u) {
                4.0 * h * u * (1.0 - u)
            } else {
                0.0
            }
        };
        t.translation = ball.rest + Vec3::Y * (hop(0.0, 0.34, 0.22) + hop(0.34, 0.2, 0.07));
        t.rotation = Quat::from_euler(EulerRot::YXZ, s * 2.2, 0.5, 0.35);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_counts_only_once() {
        let mut p = Progress::new(3);
        assert!(p.collect(1));
        assert!(!p.collect(1));
        assert!(!p.collect(99));
        assert_eq!(p.count(), 1);
        assert!(!p.complete());
        assert!(p.collect(0) && p.collect(2));
        assert!(p.complete());
    }
}

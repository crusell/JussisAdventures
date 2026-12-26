//! Small, cheap particles: sparkles, flying turf and confetti.

use crate::{
    core::{GameState, RestartWorld, math::Rng},
    rendering::mesh_builder::rgb,
};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Clone, Copy)]
pub enum BurstKind {
    Sparkle,
    Turf(u32),
    Confetti,
}

/// Ask for particles at a place in the world.
#[derive(Message)]
pub struct Burst {
    pub at: Vec3,
    pub kind: BurstKind,
}

#[derive(Component)]
struct Particle {
    velocity: Vec3,
    spin: Vec3,
    age: f32,
    life: f32,
    size: f32,
    gravity: f32,
    drag: f32,
}

#[derive(Resource)]
struct ParticleAssets {
    speck: Handle<Mesh>,

    paper: Handle<Mesh>,
    gold: Handle<StandardMaterial>,
    turf: [Handle<StandardMaterial>; 2],
    colors: Vec<Handle<StandardMaterial>>,
}

pub struct ParticlePlugin;

impl Plugin for ParticlePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Burst>()
            .add_systems(Startup, prepare)
            .add_systems(Update, (emit, fly, clear))
            .add_systems(Update, party.run_if(in_state(GameState::Victory)));
    }
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let flat = |c: Vec3, alpha: f32| StandardMaterial {
        base_color: Color::linear_rgba(c.x, c.y, c.z, alpha),
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        double_sided: true,
        cull_mode: None,
        alpha_mode: if alpha < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        ..default()
    };
    let gold = rgb(255, 226, 90);
    commands.insert_resource(ParticleAssets {
        speck: meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap()),
        paper: meshes.add(Rectangle::new(1.0, 1.7)),
        gold: materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(gold.x, gold.y, gold.z) * 9000.0,
            emissive_exposure_weight: 1.0,
            ..flat(gold, 1.0)
        }),
        turf: [rgb(104, 142, 44), rgb(112, 84, 56)].map(|c| materials.add(flat(c, 1.0))),
        colors: [
            rgb(250, 206, 36),
            rgb(24, 106, 178),
            rgb(222, 62, 52),
            rgb(250, 246, 238),
            rgb(170, 214, 48),
        ]
        .map(|c| materials.add(flat(c, 1.0)))
        .to_vec(),
    });
}

fn emit(
    mut commands: Commands,
    mut bursts: MessageReader<Burst>,
    assets: Res<ParticleAssets>,
    mut seed: Local<u64>,
) {
    for burst in bursts.read() {
        *seed += 1;
        let mut rng = Rng::new(*seed);
        let count = match burst.kind {
            BurstKind::Sparkle => 26,
            BurstKind::Turf(n) => n,
            BurstKind::Confetti => 26,
        };
        for _ in 0..count {
            let d = rng.direction();
            let (mesh, material, p) = match burst.kind {
                BurstKind::Sparkle => (
                    &assets.speck,
                    &assets.gold,
                    Particle {
                        velocity: d * rng.range(0.8, 2.6) + Vec3::Y * 1.6,
                        spin: Vec3::ZERO,
                        age: 0.0,
                        life: rng.range(0.45, 0.95),
                        size: rng.range(0.008, 0.019),
                        gravity: 3.0,
                        drag: 1.8,
                    },
                ),
                BurstKind::Turf(_) => (
                    &assets.speck,
                    &assets.turf[(rng.unit() * 2.0) as usize],
                    Particle {
                        velocity: Vec3::new(d.x * 0.9, 1.1 + d.y * 0.6, d.z * 0.9),
                        spin: Vec3::ZERO,
                        age: 0.0,
                        life: rng.range(0.35, 0.65),
                        size: rng.range(0.005, 0.012),
                        gravity: 7.0,
                        drag: 0.8,
                    },
                ),
                BurstKind::Confetti => (
                    &assets.paper,
                    &assets.colors[(rng.unit() * assets.colors.len() as f32) as usize],
                    Particle {
                        velocity: Vec3::new(d.x * 1.8, 4.2 + d.y * 1.2, d.z * 1.8),
                        spin: rng.direction() * rng.range(4.0, 11.0),
                        age: 0.0,
                        life: rng.range(2.4, 3.8),
                        size: rng.range(0.022, 0.036),
                        gravity: 4.6,
                        drag: 1.5,
                    },
                ),
            };
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(burst.at + d * 0.05).with_scale(Vec3::splat(p.size)),
                NotShadowCaster,
                p,
            ));
        }
    }
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut p, mut t) in &mut particles {
        p.age += dt;
        if p.age >= p.life {
            commands.entity(entity).try_despawn();
            continue;
        }
        let drag = (-p.drag * dt).exp();
        let gravity = p.gravity;
        p.velocity = p.velocity * drag - Vec3::Y * gravity * dt;
        t.translation += p.velocity * dt;
        t.rotate(Quat::from_scaled_axis(p.spin * dt));
        let f = p.age / p.life;
        let fade = (1.0 - f).min(0.25) * 4.0;
        t.scale = Vec3::splat(p.size * fade);
    }
}

fn clear(
    mut commands: Commands,
    mut restarts: MessageReader<RestartWorld>,
    particles: Query<Entity, With<Particle>>,
) {
    if restarts.read().count() > 0 {
        for e in &particles {
            commands.entity(e).try_despawn();
        }
    }
}

/// Confetti fountains around Jussi for as long as he celebrates.
fn party(
    time: Res<Time>,
    mut clock: Local<f32>,
    jussi: Query<&Transform, With<crate::player::Jussi>>,
    mut bursts: MessageWriter<Burst>,
) {
    *clock += time.delta_secs();
    if *clock < 0.32 {
        return;
    }
    *clock = 0.0;
    for t in &jussi {
        let a = time.elapsed_secs() * 2.3;
        bursts.write(Burst {
            at: t.translation + Vec3::new(a.cos() * 1.1, 0.2, a.sin() * 1.1),
            kind: BurstKind::Confetti,
        });
    }
}

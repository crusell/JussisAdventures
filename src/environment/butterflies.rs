//! Butterflies that wander over the flower beds and flutter away from Jussi.

use crate::{
    core::{config::WorldDef, math::Rng},
    environment::layout,
    player::movement::Body,
    rendering::mesh_builder::{MeshBuilder, rgb},
};
use bevy::{light::NotShadowCaster, prelude::*};

pub struct ButterflyPlugin;

impl Plugin for ButterflyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, (wander, flap));
    }
}

#[derive(Component)]
struct Butterfly {
    home: Vec3,
    phase: f32,
    fright: f32,
}

#[derive(Component)]
struct Wing {
    side: f32,
    phase: f32,
}

fn spawn(
    mut commands: Commands,
    def: Res<WorldDef>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = Rng::new(def.seed + 77);
    let terrain = layout(&def).0.terrain;
    let material = materials.add(StandardMaterial {
        double_sided: true,
        cull_mode: None,
        perceptual_roughness: 0.8,
        diffuse_transmission: 0.4,
        ..default()
    });
    let colors = [
        rgb(250, 214, 60),
        rgb(240, 240, 232),
        rgb(238, 128, 40),
        rgb(110, 146, 226),
    ];
    let homes: Vec<Vec2> = def
        .beds
        .iter()
        .map(|b| b.0.into())
        .chain(def.bushes.iter().map(|b| Vec2::from(b.at)))
        .collect();
    for (i, home) in homes.iter().enumerate() {
        let c = colors[i % colors.len()];
        let phase = rng.range(0.0, 100.0);
        let mut wing = MeshBuilder::default();
        let n = Vec3::Y;
        wing.leaf(
            Vec3::ZERO,
            Vec3::new(0.85, 0.0, -0.5).normalize(),
            Vec3::new(0.5, 0.0, 0.85),
            0.058,
            0.046,
            n,
            c,
            1.0,
        );
        wing.leaf(
            Vec3::ZERO,
            Vec3::new(0.75, 0.0, 0.65).normalize(),
            Vec3::new(-0.6, 0.0, 0.75),
            0.044,
            0.04,
            n,
            c * 0.8,
            1.0,
        );
        let wing = meshes.add(wing.build());
        let mut body = MeshBuilder::default();
        body.cylinder(
            Vec3::Z * -0.02,
            Vec3::Z * 0.022,
            0.0035,
            0.002,
            6,
            rgb(40, 32, 30),
        );
        let y = terrain.height(*home) + 0.8;
        commands
            .spawn((
                Name::new("Butterfly"),
                Butterfly {
                    home: Vec3::new(home.x, y, home.y),
                    phase,
                    fright: 0.0,
                },
                Transform::from_xyz(home.x, y, home.y).with_scale(Vec3::splat(1.5)),
                Mesh3d(meshes.add(body.build())),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ))
            .with_children(|p| {
                for side in [1.0, -1.0] {
                    p.spawn((
                        Wing { side, phase },
                        Mesh3d(wing.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::default(),
                    ));
                }
            });
    }
}

fn wander(
    time: Res<Time>,
    jussi: Query<&Body>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    mut butterflies: Query<(&mut Butterfly, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (mut b, mut t, mut visibility) in &mut butterflies {
        let close = jussi.iter().any(|j| j.position.distance(b.home) < 2.2);
        let goal = if close { 1.0 } else { 0.0 };
        b.fright += (goal - b.fright) * (dt * if close { 3.0 } else { 0.4 }).min(1.0);
        let s = time.elapsed_secs() * 0.55 + b.phase;
        let target = b.home
            + Vec3::new(
                (s * 1.3).sin() * 1.3 + (s * 3.1).sin() * 0.35,
                (s * 2.3).sin() * 0.28 + (s * 7.0).sin() * 0.07 + b.fright * 1.4,
                (s * 0.9).cos() * 1.1 + (s * 2.7).cos() * 0.35,
            );
        let step = target - t.translation;
        if step.xz().length() > 1e-4 {
            let look = Vec3::new(step.x, 0.0, step.z).normalize();
            t.rotation = t.rotation.slerp(
                Transform::default().looking_to(look, Vec3::Y).rotation,
                (dt * 6.0).min(1.0),
            );
        }
        t.translation = target;
        // One in front of the lens would cover half the screen.
        let in_lens = camera
            .iter()
            .any(|c| c.translation().distance(target) < 0.7);
        visibility.set_if_neq(if in_lens {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

fn flap(time: Res<Time>, mut wings: Query<(&Wing, &mut Transform)>) {
    for (w, mut t) in &mut wings {
        let beat = (time.elapsed_secs() * 21.0 + w.phase).sin();
        let turn = if w.side > 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        // Mirroring with a half turn around the body keeps both wings lit.
        t.rotation =
            Quat::from_rotation_z(w.side * (0.35 + beat * 0.85)) * Quat::from_rotation_z(turn);
    }
}

//! Builds a world from its definition: ground, scenery, colliders and sky.

pub mod butterflies;
pub mod grass;
pub mod plants;
pub mod props;
pub mod sky;
pub mod terrain;

use crate::{
    core::{
        config::{Rectangle2, TreeKind, WorldDef},
        math::{Rng, fbm2},
    },
    debug::Options,
    physics::{Collider, CollisionWorld, Shape},
    rendering::{
        GraphicsSettings,
        foliage::{FoliageMaterial, foliage_material},
        mesh_builder::MeshBuilder,
        textures,
    },
};
use bevy::{
    camera::visibility::VisibilityRange,
    light::{NotShadowCaster, atmosphere::ScatteringMedium},
    prelude::*,
};
use plants::Detail;
use props::Prop;
use std::{collections::HashMap, f32::consts::TAU};
use terrain::Terrain;

/// The foliage material that reacts to Jussi.
#[derive(Resource)]
pub struct FoliageMaterials(pub [Handle<FoliageMaterial>; 2]);

pub struct EnvironmentPlugin;

impl Plugin for EnvironmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<FoliageMaterial>::default(),
            MaterialPlugin::<sky::CloudMaterial>::default(),
            butterflies::ButterflyPlugin,
        ))
        .add_systems(Startup, spawn_world);
    }
}

pub struct PlacedProp {
    pub prop: Prop,
    pub transform: Transform,
}

/// Everything solid, plus the props that produced it. Needs no window, so the
/// tests use exactly the same world as the game.
pub fn layout(def: &WorldDef) -> (CollisionWorld, Vec<PlacedProp>) {
    let mut world = CollisionWorld {
        terrain: Terrain::new(def),
        colliders: Vec::new(),
    };
    let mut placed = Vec::new();
    for (i, p) in def.props.iter().enumerate() {
        let at = Vec2::from(p.at);
        // Later props may stand on earlier ones: the table is on the terrace.
        let y = world.ground(at, world.terrain.height(at) + 0.5);
        let yaw = p.yaw.to_radians();
        let mut prop = props::build(p.kind, def.seed + i as u64);
        let (s, c) = yaw.sin_cos();
        for col in std::mem::take(&mut prop.colliders) {
            let l = col.center;
            world.colliders.push(Collider {
                center: at + Vec2::new(c * l.x + s * l.y, -s * l.x + c * l.y),
                shape: match col.shape {
                    Shape::Box { half, yaw: own } => Shape::Box {
                        half,
                        yaw: own + yaw,
                    },
                    round => round,
                },
                bottom: col.bottom + y,
                top: col.top + y,
                ..col
            });
        }
        placed.push(PlacedProp {
            prop,
            transform: Transform::from_xyz(at.x, y, at.y).with_rotation(Quat::from_rotation_y(yaw)),
        });
    }
    let mut round = |at: (f32, f32), radius: f32, bottom: f32, top: f32| {
        let at = Vec2::from(at);
        let h = world.terrain.height(at);
        world.colliders.push(Collider {
            center: at,
            shape: Shape::Cylinder { radius },
            bottom: h + bottom,
            top: h + top,
            blocks_camera: false,
        });
    };
    for t in &def.trees {
        round(
            t.at,
            plants::trunk_radius(t.kind) * t.size + 0.03,
            -0.5,
            6.0,
        );
    }
    for b in &def.bushes {
        round(b.at, 0.62 * b.size, -0.5, 1.6 * b.size);
    }
    for r in &def.rocks {
        round(r.at, r.size * 0.93, -0.5, r.height);
    }
    // The fence: low to look at, but not possible to jump over.
    let half = Vec2::from(def.half_size);
    for (center, along) in [
        (Vec2::new(0.0, half.y), Vec2::new(half.x + 1.0, 0.5)),
        (Vec2::new(0.0, -half.y), Vec2::new(half.x + 1.0, 0.5)),
        (Vec2::new(half.x, 0.0), Vec2::new(0.5, half.y + 1.0)),
        (Vec2::new(-half.x, 0.0), Vec2::new(0.5, half.y + 1.0)),
    ] {
        world.colliders.push(Collider {
            center: center + center.normalize() * 0.45,
            shape: Shape::Box {
                half: along,
                yaw: 0.0,
            },
            bottom: -5.0,
            top: 8.0,
            blocks_camera: false,
        });
    }
    (world, placed)
}

fn spawn_world(
    mut commands: Commands,
    def: Res<WorldDef>,
    graphics: Res<GraphicsSettings>,
    options: Res<Options>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut foliage: ResMut<Assets<FoliageMaterial>>,
    mut clouds: ResMut<Assets<sky::CloudMaterial>>,
    mut mediums: ResMut<Assets<ScatteringMedium>>,
) {
    let started = std::time::Instant::now();
    let (world, placed) = layout(&def);
    let terrain = world.terrain.clone();
    let mut rng = Rng::new(def.seed);

    let grain = images.add(textures::grain());
    let matte = standard.add(StandardMaterial {
        base_color_texture: Some(grain.clone()),
        perceptual_roughness: 0.82,
        reflectance: 0.28,
        ..default()
    });
    let ground = standard.add(StandardMaterial {
        base_color_texture: Some(grain),
        perceptual_roughness: 0.97,
        reflectance: 0.12,
        ..default()
    });
    let glass = standard.add(StandardMaterial {
        perceptual_roughness: 0.06,
        reflectance: 0.75,
        ..default()
    });
    let leaves = foliage.add(foliage_material(0.0, true));
    let grass = foliage.add(foliage_material(0.55, false));
    commands.insert_resource(FoliageMaterials([grass.clone(), leaves.clone()]));

    sky::spawn_sky(
        &mut commands,
        &mut mediums,
        &mut meshes,
        &mut clouds,
        &graphics,
        options.hour,
    );
    commands.spawn((
        Name::new("Ground"),
        Mesh3d(meshes.add(terrain.mesh())),
        MeshMaterial3d(ground),
    ));
    for chunk in grass::chunks(&def, &world, graphics.grass_density) {
        let mut e = commands.spawn((
            Mesh3d(meshes.add(chunk.mesh)),
            MeshMaterial3d(grass.clone()),
            NotShadowCaster,
        ));
        if chunk.near_only {
            e.insert(VisibilityRange {
                use_aabb: true,
                ..VisibilityRange::abrupt(0.0, grass::NEAR)
            });
        }
    }

    // The lake mirrors the sky.
    let (center, half) = def.lake;
    commands.spawn((
        Name::new("Lake"),
        Mesh3d(meshes.add(Circle::new(1.0).mesh().resolution(64))),
        MeshMaterial3d(standard.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.19, 0.24),
            perceptual_roughness: 0.12,
            reflectance: 0.6,
            ..default()
        })),
        Transform::from_xyz(center.0, terrain::WATER_LEVEL, center.1)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(half.0 * 1.45, half.1 * 1.45, 1.0)),
        NotShadowCaster,
    ));

    let mut spawn = |mesh: MeshBuilder, material: AnyMaterial, t: Transform, name: &str| {
        if mesh.indices.is_empty() {
            return;
        }
        let mut e = commands.spawn((
            Name::new(name.to_owned()),
            Mesh3d(meshes.add(mesh.build())),
            t,
        ));
        match material {
            AnyMaterial::Standard(m) => e.insert(MeshMaterial3d(m)),
            AnyMaterial::Foliage(m) => e.insert(MeshMaterial3d(m)),
        };
    };
    for (p, d) in placed.into_iter().zip(&def.props) {
        let name = format!("{:?}", d.kind);
        spawn(
            p.prop.solid,
            AnyMaterial::Standard(matte.clone()),
            p.transform,
            &name,
        );
        spawn(
            p.prop.glass,
            AnyMaterial::Standard(glass.clone()),
            p.transform,
            &name,
        );
        spawn(
            p.prop.leaves,
            AnyMaterial::Foliage(leaves.clone()),
            p.transform,
            &name,
        );
    }
    for (i, r) in def.rocks.iter().enumerate() {
        let at = Vec2::from(r.at);
        let t = Transform::from_xyz(at.x, terrain.height(at), at.y);
        let m = plants::rock(def.seed + i as u64 * 7, r.size, r.height);
        spawn(m, AnyMaterial::Standard(matte.clone()), t, "Rock");
    }
    for (i, b) in def.bushes.iter().enumerate() {
        let at = Vec2::from(b.at);
        let t = Transform::from_xyz(at.x, terrain.height(at) - 0.04, at.y)
            .with_scale(Vec3::splat(b.size));
        let m = plants::bush(b.kind, def.seed + 100 + i as u64);
        spawn(m, AnyMaterial::Foliage(leaves.clone()), t, "Bush");
    }

    let half = Vec2::from(def.half_size);
    let corners = [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        Vec2::new(half.x, half.y),
        Vec2::new(-half.x, half.y),
    ];
    for i in 0..4 {
        let mut m = MeshBuilder::default();
        props::fence(
            &mut m,
            corners[i],
            corners[(i + 1) % 4],
            |p| terrain.height(p),
            &mut rng,
        );
        spawn(
            m,
            AnyMaterial::Standard(matte.clone()),
            Transform::IDENTITY,
            "Fence",
        );
    }
    let mut beds = MeshBuilder::default();
    plant_beds(&mut beds, &def, &terrain, &mut rng);
    plant_drifts(&mut beds, &def, &terrain, &mut rng);
    spawn(
        beds,
        AnyMaterial::Foliage(leaves.clone()),
        Transform::IDENTITY,
        "Flower beds",
    );

    // Garden trees are unique; the surrounding forest shares a few shapes.
    for (i, t) in def.trees.iter().enumerate() {
        let at = Vec2::from(t.at);
        let tf = Transform::from_xyz(at.x, terrain.height(at), at.y)
            .with_rotation(Quat::from_rotation_y(t.yaw.to_radians()))
            .with_scale(Vec3::splat(t.size));
        let tree = plants::tree(t.kind, Detail::Near, def.seed + 500 + i as u64);
        spawn(tree.wood, AnyMaterial::Standard(matte.clone()), tf, "Trunk");
        spawn(
            tree.leaves,
            AnyMaterial::Foliage(leaves.clone()),
            tf,
            "Crown",
        );
    }
    let mut shapes: HashMap<(TreeKind, u64), (Handle<Mesh>, Handle<Mesh>)> = HashMap::new();
    for kind in [TreeKind::Birch, TreeKind::Pine, TreeKind::Oak] {
        for v in 0..3 {
            let t = plants::tree(kind, Detail::Far, 900 + v);
            shapes.insert(
                (kind, v),
                (meshes.add(t.wood.build()), meshes.add(t.leaves.build())),
            );
        }
    }
    for (at, kind, size) in forest(&terrain, def.lake, &mut rng) {
        let (wood, crown) = &shapes[&(kind, rng.next_u64() % 3)];
        let tf = Transform::from_xyz(at.x, terrain.height(at) - 0.1, at.y)
            .with_rotation(Quat::from_rotation_y(rng.range(0.0, TAU)))
            .with_scale(Vec3::new(size, size * rng.range(0.9, 1.2), size));
        commands.spawn((Mesh3d(wood.clone()), MeshMaterial3d(matte.clone()), tf));
        commands.spawn((Mesh3d(crown.clone()), MeshMaterial3d(leaves.clone()), tf));
    }
    commands.insert_resource(world);
    info!("Garden built in {:.2} s", started.elapsed().as_secs_f32());
}

enum AnyMaterial {
    Standard(Handle<StandardMaterial>),
    Foliage(Handle<FoliageMaterial>),
}

/// Scandinavian forest: birches along the sunny edge, darker conifers behind.
fn forest(terrain: &Terrain, lake: Rectangle2, rng: &mut Rng) -> Vec<(Vec2, TreeKind, f32)> {
    let mut out: Vec<(Vec2, TreeKind, f32)> = Vec::new();
    for _ in 0..5200 {
        let a = rng.range(0.0, TAU);
        let p = Vec2::from_angle(a) * rng.range(24.0, 125.0);
        let far = terrain.outside(p);
        // Open glades let the view and the evening light through.
        let glade = fbm2(p * 0.028 + Vec2::splat(3.0), 2);
        // Keep the view of the lake open.
        if terrain.from_glade(p) < 9.0 + far * 0.10 || terrain.from_lake(p) < 1.12 {
            continue;
        }
        if far < 9.0 || glade > 0.60 || (far < 20.0 && glade > 0.47) {
            continue;
        }
        let gap = 1.7 + far * 0.028;
        if out.iter().any(|(q, ..)| q.distance_squared(p) < gap * gap) {
            continue;
        }
        // Leafy and sunlit near the garden, more conifers deeper in.
        let kind = match rng.unit() {
            u if u < 0.30 => TreeKind::Birch,
            u if u < if far < 30.0 { 0.92 } else { 0.62 } => TreeKind::Oak,
            _ => TreeKind::Pine,
        };
        out.push((p, kind, rng.range(0.8, 1.45)));
        if out.len() >= 620 {
            break;
        }
    }
    // The far shore.
    let (center, half) = (Vec2::from(lake.0), Vec2::from(lake.1));
    for _ in 0..900 {
        let p = center + Vec2::from_angle(rng.range(0.0, TAU)) * half * rng.range(1.0, 1.7);
        let shore = terrain.from_lake(p);
        if !(1.14..1.55).contains(&shore) || p.length() < 125.0 || terrain.from_glade(p) < 20.0 {
            continue;
        }
        let kind = if rng.unit() < 0.6 {
            TreeKind::Oak
        } else {
            TreeKind::Pine
        };
        out.push((p, kind, rng.range(1.5, 2.6)));
    }
    out
}

/// Wild flowers in the lawn: lupins in the middle, daisies and clover around.
fn plant_drifts(m: &mut MeshBuilder, def: &WorldDef, terrain: &Terrain, rng: &mut Rng) {
    use plants::Flower::*;
    for d in &def.drifts {
        for _ in 0..(d.radius * d.radius * 72.0) as u32 {
            let r = rng.unit().sqrt();
            let p = Vec2::from(d.at) + Vec2::from_angle(rng.range(0.0, TAU)) * r * d.radius;
            if terrain.surface(p).grass() < 0.7 {
                continue;
            }
            let kind = match rng.unit() {
                u if u < 0.55 - r * 0.7 => Lupin,
                u if u < 0.62 => Daisy,
                u if u < 0.92 => Clover,
                _ => Buttercup,
            };
            let scale = if kind == Lupin { 0.85 } else { 1.25 };
            let at = Vec3::new(p.x, terrain.height(p), p.y);
            plants::flower(m, rng, kind, at, scale);
        }
    }
}

fn plant_beds(m: &mut MeshBuilder, def: &WorldDef, terrain: &Terrain, rng: &mut Rng) {
    use plants::Flower::*;
    for (i, (center, half)) in def.beds.iter().enumerate() {
        let (center, half) = (Vec2::from(*center), Vec2::from(*half));
        let mix = match i % 3 {
            0 => [Lupin, Daisy, Poppy, Lupin],
            1 => [Tulip, Bluebell, Tulip, Daisy],
            _ => [Lupin, Tulip, Daisy, Bluebell],
        };
        let count = (half.x * half.y * 4.0 * 26.0) as u32;
        for _ in 0..count {
            let p = center + Vec2::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * half * 0.96;
            // Same flowers grow together in drifts.
            let drift = (fbm2(p * 0.9 + Vec2::splat(i as f32 * 5.0), 2) * 7.0) as usize % 4;
            let scale = if mix[drift] == Lupin { 1.1 } else { 1.5 };
            plants::flower(
                m,
                rng,
                mix[drift],
                Vec3::new(p.x, terrain.height(p), p.y),
                scale,
            );
        }
    }
}

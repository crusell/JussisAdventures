//! Plays the real garden without a window.

use bevy::math::{Vec2, Vec3Swizzles};
use jussis_adventures::{
    collectibles::{Progress, ball_position, touches},
    core::config::{self, Tuning, WorldDef},
    debug::autopilot::{Pilot, route},
    environment::layout,
    physics::CollisionWorld,
    player::movement::{Body, Intent, facing, step},
};

const DT: f32 = 1.0 / 120.0;

fn garden() -> (WorldDef, Tuning, CollisionWorld) {
    let def: WorldDef = config::load("worlds/garden.ron").unwrap();
    let tuning = config::load("config/tuning.ron").unwrap();
    let world = layout(&def).0;
    (def, tuning, world)
}

fn start(def: &WorldDef, world: &CollisionWorld) -> Body {
    let at = Vec2::from(def.spawn);
    Body::new(
        bevy::math::Vec3::new(at.x, world.terrain.height(at), at.y),
        def.spawn_yaw.to_radians(),
    )
}

#[test]
fn the_garden_has_ten_balls_and_each_can_be_reached() {
    let (def, tuning, world) = garden();
    assert_eq!(def.balls.len(), 10);
    for (i, ball) in def.balls.iter().enumerate() {
        let to = ball_position(&def, &world, i).xz();
        let path = route(&world, &tuning.movement, def.spawn.into(), to);
        assert!(path.is_some(), "No way to ball {}: {}", i + 1, ball.hint);
    }
}

#[test]
fn the_computer_can_win_the_garden() {
    let (def, tuning, world) = garden();
    let mut body = start(&def, &world);
    let mut progress = Progress::new(def.balls.len());
    let mut pilot = Pilot::default();
    let mut seconds = 0.0;
    while !progress.complete() {
        let intent = pilot.drive(&body, &world, &def, &tuning.movement, &progress, DT);
        step(&mut body, intent, &world, &tuning.movement, DT);
        for i in 0..def.balls.len() {
            if touches(body.position, ball_position(&def, &world, i)) {
                progress.collect(i);
            }
        }
        seconds += DT;
        assert!(
            seconds < 150.0,
            "Stuck at {:?} with {} balls",
            body.position,
            progress.count()
        );
    }
    println!("Won in {seconds:.1} s");
}

#[test]
fn he_runs_sprints_and_stops() {
    let (def, tuning, world) = garden();
    let m = &tuning.movement;
    let run = |sprint| {
        let mut b = start(&def, &world);
        b.position.x = 3.5;
        b.position.z = 12.0;
        let go = Intent {
            direction: Vec2::new(0.0, -1.0),
            sprint,
            jump: false,
        };
        for _ in 0..100 {
            step(&mut b, go, &world, m, DT);
        }
        b
    };
    assert!((run(false).ground_speed() - m.run_speed).abs() < 0.1);
    let mut b = run(true);
    assert!((b.ground_speed() - m.sprint_speed).abs() < 0.1);
    assert!(facing(b.yaw).y < -0.99, "He should look where he runs");
    for _ in 0..60 {
        step(&mut b, Intent::default(), &world, m, DT);
    }
    assert!(b.ground_speed() < 0.01);
}

#[test]
fn he_jumps_once_and_lands_again() {
    let (def, tuning, world) = garden();
    let mut b = start(&def, &world);
    let ground = b.position.y;
    let mut top = ground;
    let mut landings = 0;
    for i in 0..240 {
        // Holding or mashing the key must not give a second jump in the air.
        let jump = i < 30;
        step(
            &mut b,
            Intent {
                jump,
                ..Default::default()
            },
            &world,
            &tuning.movement,
            DT,
        );
        top = top.max(b.position.y);
        landings += (b.landed_with > 0.0) as i32;
    }
    assert!(
        (0.9..1.2).contains(&(top - ground)),
        "Jumped {} m",
        top - ground
    );
    assert_eq!(landings, 1);
    assert!(b.grounded);
}

#[test]
fn nobody_leaves_the_garden_or_walks_through_the_house() {
    let (def, tuning, world) = garden();
    let half = Vec2::from(def.half_size);
    for k in 0..48 {
        let dir = Vec2::from_angle(k as f32 / 48.0 * std::f32::consts::TAU);
        let mut b = start(&def, &world);
        for i in 0..900 {
            let go = Intent {
                direction: dir,
                sprint: true,
                jump: i % 50 == 0,
            };
            step(&mut b, go, &world, &tuning.movement, DT);
            let p = b.position.xz();
            assert!(p.x.abs() < half.x && p.y.abs() < half.y, "Escaped at {p}");
            let house = (p - Vec2::new(-5.0, -10.5)).abs();
            assert!(house.x > 5.4 || house.y > 3.2, "Inside the house at {p}");
            assert!(
                b.position.y > world.terrain.height(p) - 0.01,
                "Fell through the ground"
            );
        }
    }
}

#[test]
fn the_result_does_not_depend_on_the_frame_rate() {
    let (def, tuning, world) = garden();
    let distance = |hz: f32| {
        let mut b = start(&def, &world);
        b.position.x = 3.5;
        b.position.z = 12.0;
        let from = b.position;
        for _ in 0..(hz * 1.5) as i32 {
            let go = Intent {
                direction: Vec2::new(0.0, -1.0),
                ..Default::default()
            };
            step(&mut b, go, &world, &tuning.movement, 1.0 / hz);
        }
        b.position.distance(from)
    };
    assert!((distance(60.0) - distance(240.0)).abs() < 0.08);
}

#[test]
fn the_same_seed_gives_the_same_garden() {
    let (_, _, a) = garden();
    let (_, _, b) = garden();
    for i in 0..200 {
        let p = Vec2::new((i * 37 % 80) as f32 - 40.0, (i * 53 % 80) as f32 - 40.0);
        assert_eq!(a.terrain.height(p), b.terrain.height(p));
    }
    assert_eq!(a.colliders.len(), b.colliders.len());
}

#[test]
fn the_camera_never_ends_up_inside_something_big() {
    let (def, t, world) = garden();
    let half = Vec2::from(def.half_size);
    let mut checked = 0;
    for i in 0..60 * 50 {
        let grid = Vec2::new((i % 60) as f32 / 59.0, (i / 60) as f32 / 49.0);
        let at = (grid * 2.0 - 1.0) * (half - 0.5);
        let y = world.terrain.height(at);
        // Only places where Jussi can actually stand.
        let m = &t.movement;
        if world
            .push_out(at, m.radius, y, y + m.height, m.step_height)
            .distance(at)
            > 0.001
        {
            continue;
        }
        let focus = bevy::math::Vec3::new(at.x, y + t.camera.target_height, at.y);
        for k in 0..12 {
            let rotation = bevy::math::Quat::from_euler(
                bevy::math::EulerRot::YXZ,
                k as f32 * std::f32::consts::FRAC_PI_6,
                -0.2,
                0.0,
            );
            let back = rotation * bevy::math::Vec3::Z;
            let eye = focus + back * world.camera_clearance(focus, back, t.camera.distance);
            let inside = world.colliders.iter().any(|c| {
                c.blocks_camera && eye.y > c.bottom && eye.y < c.top && c.distance(eye.xz()).0 < 0.0
            });
            assert!(
                !inside,
                "camera inside something at {eye}, Jussi at {focus}"
            );
            assert!(
                eye.y > world.terrain.height(eye.xz()),
                "camera underground at {eye}"
            );
            checked += 1;
        }
    }
    assert!(checked > 10_000, "only {checked} views checked");
}

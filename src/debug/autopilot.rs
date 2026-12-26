//! A computer player. It finds a route with the same collision rules as the
//! real player and uses the same controls, so when it can win, people can too.

use super::{Offscreen, Options};
use crate::{
    camera::OrbitCamera,
    collectibles::{Progress, ball_position},
    core::{
        GameState, RestartWorld,
        config::{MovementTuning, Tuning, WorldDef},
    },
    physics::CollisionWorld,
    player::{
        Control, Jussi,
        movement::{Body, Intent},
    },
};
use bevy::prelude::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

const CELL: f32 = 0.25;

type Cell = (i32, i32);

fn center(c: Cell) -> Vec2 {
    Vec2::new(c.0 as f32, c.1 as f32) * CELL
}

fn cell(p: Vec2) -> Cell {
    ((p.x / CELL).round() as i32, (p.y / CELL).round() as i32)
}

/// Height of the floor if Jussi fits here when his feet are on it.
fn floor(world: &CollisionWorld, m: &MovementTuning, p: Vec2) -> Option<f32> {
    let y = world.ground(p, world.terrain.height(p) + 1.1);
    let free = world.push_out(p, m.radius, y, y + m.height, m.step_height);
    (free.distance(p) < 0.02).then_some(y)
}

/// Shortest route over the ground, jumping up where needed.
pub fn route(
    world: &CollisionWorld,
    m: &MovementTuning,
    from: Vec2,
    to: Vec2,
) -> Option<Vec<Vec3>> {
    let jump = m.jump_speed * m.jump_speed / (2.0 * m.gravity) - 0.08;
    let start = cell(from);
    let mut floors: HashMap<Cell, Option<f32>> = HashMap::new();
    let mut best: HashMap<Cell, (u32, Cell)> = HashMap::new();
    let mut open = BinaryHeap::new();
    floors.insert(
        start,
        Some(world.ground(from, world.terrain.height(from) + 1.1)),
    );
    best.insert(start, (0, start));
    open.push(Reverse((0u32, 0u32, start)));
    while let Some(Reverse((_, cost, c))) = open.pop() {
        if cost > best[&c].0 {
            continue;
        }
        // Close enough to touch; the last step is taken towards the ball.
        if center(c).distance(to) < 0.3 {
            let mut path = vec![c];
            let mut at = c;
            while at != start {
                at = best[&at].1;
                path.push(at);
            }
            path.reverse();
            return Some(
                path.iter()
                    .map(|c| {
                        let p = center(*c);
                        Vec3::new(p.x, floors[c].unwrap(), p.y)
                    })
                    .collect(),
            );
        }
        let h = floors[&c].unwrap();
        // Jumping on or off something crosses the strip beside it where he
        // cannot stand, so changes of level may span a few cells.
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                let n = (c.0 + dx, c.1 + dz);
                if (dx, dz) == (0, 0) {
                    continue;
                }
                let f = *floors
                    .entry(n)
                    .or_insert_with(|| floor(world, m, center(n)));
                let Some(f) = f else { continue };
                let near = dx.abs() <= 1 && dz.abs() <= 1;
                if f - h > jump || (!near && (f - h).abs() <= m.step_height) {
                    continue;
                }
                let climb = if f - h > m.step_height { 60 } else { 0 };
                let next = cost + (Vec2::new(dx as f32, dz as f32).length() * 10.0) as u32 + climb;
                if best.get(&n).is_none_or(|b| next < b.0) {
                    best.insert(n, (next, c));
                    let guess = (center(n).distance(to) / CELL * 9.0) as u32;
                    open.push(Reverse((next + guess, next, n)));
                }
            }
        }
    }
    None
}

/// Follows routes from ball to ball.
#[derive(Resource, Default)]
pub struct Pilot {
    path: Vec<Vec3>,
    goal: Option<usize>,
    stuck: f32,
}

impl Pilot {
    /// Decides what to press right now.
    pub fn drive(
        &mut self,
        body: &Body,
        world: &CollisionWorld,
        def: &WorldDef,
        m: &MovementTuning,
        progress: &Progress,
        dt: f32,
    ) -> Intent {
        let here = body.position.xz();
        if self.goal.is_none_or(|g| progress.is_found(g)) || self.stuck > 2.5 {
            self.stuck = 0.0;
            let mut options: Vec<usize> = (0..progress.total())
                .filter(|i| !progress.is_found(*i))
                .collect();
            options.sort_by(|a, b| {
                let d = |i: usize| here.distance(def.balls[i].at.into());
                d(*a).total_cmp(&d(*b))
            });
            self.goal = options.first().copied();
            self.path = self
                .goal
                .and_then(|g| route(world, m, here, ball_position(def, world, g).xz()))
                .unwrap_or_default();
        }
        let Some(goal) = self.goal else {
            return Intent::default();
        };
        self.stuck = if body.ground_speed() < 0.4 {
            self.stuck + dt
        } else {
            0.0
        };
        while self.path.len() > 1 && here.distance(self.path[0].xz()) < 0.3 {
            self.path.remove(0);
        }
        let ball = ball_position(def, world, goal).xz();
        let target = self.path.first().map_or(ball, |p| p.xz());
        // Jump when the route goes up more than he can simply step.
        let up = self
            .path
            .iter()
            .take(3)
            .any(|p| p.y > body.position.y + m.step_height * 0.95);
        Intent {
            direction: (target - here).normalize_or_zero(),
            sprint: self.path.len() > 14,
            jump: up && body.grounded,
        }
    }
}

pub struct AutopilotPlugin;

impl Plugin for AutopilotPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pilot>()
            .init_resource::<Report>()
            .add_systems(FixedPreUpdate, press)
            .add_systems(Update, (chase_view, supervise));
    }
}

fn press(
    time: Res<Time>,
    state: Res<State<GameState>>,
    world: Res<CollisionWorld>,
    def: Res<WorldDef>,
    tuning: Res<Tuning>,
    progress: Res<Progress>,
    jussi: Single<&Body, With<Jussi>>,
    mut pilot: ResMut<Pilot>,
    mut control: ResMut<Control>,
) {
    control.0 = if *state.get() == GameState::Playing {
        pilot.drive(
            &jussi,
            &world,
            &def,
            &tuning.movement,
            &progress,
            time.delta_secs(),
        )
    } else {
        Intent::default()
    };
}

/// The camera looks where the pilot runs.
fn chase_view(
    time: Res<Time>,
    jussi: Single<&Body, With<Jussi>>,
    mut camera: Single<&mut OrbitCamera>,
) {
    let d = crate::core::math::angle_delta(camera.yaw, jussi.yaw);
    camera.yaw += d * crate::core::math::damp(2.2, time.delta_secs());
}

#[derive(Resource, Default)]
struct Report {
    frames: Vec<f32>,
    warm: f32,
    stage: u8,
    clock: f32,
}

/// Plays, checks the victory party, pause and restart, then quits.
fn supervise(
    mut commands: Commands,
    time: Res<Time<Real>>,
    options: Res<Options>,
    screen: Res<Offscreen>,
    state: Res<State<GameState>>,
    progress: Res<Progress>,
    def: Res<WorldDef>,
    jussi: Single<&Body, With<Jussi>>,
    window: Single<&Window>,
    mut report: ResMut<Report>,
    mut next: ResMut<NextState<GameState>>,
    mut restarts: MessageWriter<RestartWorld>,
    mut exit: MessageWriter<AppExit>,
) {
    let dt = time.delta_secs();
    report.warm += dt;
    report.clock += dt;
    if report.stage == 0 && report.warm > 4.0 {
        report.frames.push(dt * 1000.0);
    }
    let mut photo = |name: &str| screen.photograph(&mut commands, &options.out, name);
    let mut fail = |why: &str| {
        error!("AUTOPLAY FAILED: {why}");
        exit.write(AppExit::error());
    };
    match report.stage {
        0 if *state.get() == GameState::Victory => {
            let mut f = std::mem::take(&mut report.frames);
            f.sort_by(f32::total_cmp);
            let mean = f.iter().sum::<f32>() / f.len().max(1) as f32;
            let at = |q: f32| f.get((f.len() as f32 * q) as usize).copied().unwrap_or(0.0);
            info!(
                "PERFORMANCE {}x{} graphics={} frames={} mean={:.2} ms ({:.0} fps) median={:.2} p99={:.2} worst={:.2}",
                window.physical_width(),
                window.physical_height(),
                options.graphics,
                f.len(),
                mean,
                1000.0 / mean,
                at(0.5),
                at(0.99),
                f.last().copied().unwrap_or(0.0),
            );
            info!(
                "AUTOPLAY victory after {:.1} s with {} balls",
                progress.seconds,
                progress.count()
            );
            (report.stage, report.clock) = (1, 0.0);
        }
        0 if report.clock > 150.0 => fail(&format!("only {} balls after 150 s", progress.count())),
        1 if report.clock > 2.5 => {
            if options.autoplay {
                photo("victory");
            }
            (report.stage, report.clock) = (2, 0.0);
        }
        2 if report.clock > 0.7 => {
            restarts.write(RestartWorld);
            (report.stage, report.clock) = (3, 0.0);
        }
        3 if report.clock > 0.2 => {
            let home = jussi.position.xz().distance(def.spawn.into());
            if progress.count() != 0 || home > 2.0 || *state.get() != GameState::Playing {
                fail("restart did not reset the world");
            }
            info!("AUTOPLAY restart works");
            next.set(GameState::Paused);
            (report.stage, report.clock) = (4, jussi.position.x);
            report.warm = 0.0;
        }
        // `clock` holds the position at the moment of pausing, give or take a frame.
        4 if report.warm > 0.8 => {
            if options.autoplay {
                photo("pause");
            }
            info!("AUTOPLAY pause menu shown, state {:?}", state.get());
            (report.stage, report.clock) = (5, 0.0);
        }
        5 if report.clock > 0.7 => {
            info!("AUTOPLAY finished successfully");
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

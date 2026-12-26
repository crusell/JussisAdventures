//! Jussi's movement rules. Pure functions: the same input always gives the
//! same result, which lets the tests play the whole garden.

use crate::{
    core::{
        config::MovementTuning,
        math::{angle_delta, damp},
    },
    physics::CollisionWorld,
};
use bevy::prelude::*;

/// What the player wants, already turned into world directions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    /// Desired direction on the ground, length 0..1.
    pub direction: Vec2,
    pub sprint: bool,
    pub jump: bool,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Body {
    pub position: Vec3,
    pub previous: Vec3,
    pub velocity: Vec3,
    /// 0 looks north (-Z); grows counter-clockwise, like Bevy rotations.
    pub yaw: f32,
    pub previous_yaw: f32,
    pub grounded: bool,
    pub since_grounded: f32,
    pub since_jump_pressed: f32,
    /// Speed of the last landing, for animation and dust. Zero otherwise.
    pub landed_with: f32,
}

impl Body {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        Self {
            position,
            previous: position,
            velocity: Vec3::ZERO,
            yaw,
            previous_yaw: yaw,
            grounded: true,
            since_grounded: 0.0,
            since_jump_pressed: 10.0,
            landed_with: 0.0,
        }
    }

    pub fn ground_speed(&self) -> f32 {
        self.velocity.xz().length()
    }
}

pub fn facing(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

pub fn yaw_towards(d: Vec2) -> f32 {
    (-d.x).atan2(-d.y)
}

/// Advances the body by one fixed time step.
pub fn step(body: &mut Body, intent: Intent, world: &CollisionWorld, m: &MovementTuning, dt: f32) {
    body.previous = body.position;
    body.previous_yaw = body.yaw;
    body.landed_with = 0.0;
    body.since_jump_pressed = if intent.jump {
        0.0
    } else {
        body.since_jump_pressed + dt
    };

    // Turning: quick, but never instant.
    let wish = intent.direction.clamp_length_max(1.0);
    if wish.length() > 0.05 {
        let rate = if body.grounded {
            m.turn_rate
        } else {
            m.turn_rate * 0.5
        };
        body.yaw += angle_delta(body.yaw, yaw_towards(wish)) * damp(rate, dt);
    }

    // Horizontal speed.
    let top = if intent.sprint {
        m.sprint_speed
    } else {
        m.run_speed
    };
    let target = wish * top;
    let current = body.velocity.xz();
    let mut rate = if target.length() < current.length() {
        m.deceleration
    } else {
        m.acceleration
    };
    if !body.grounded {
        rate *= m.air_control;
    }
    let change = (target - current).clamp_length_max(rate * dt);
    let horizontal = current + change;

    // Jumping, forgiving about timing at both ends.
    if body.since_jump_pressed <= m.jump_buffer && body.since_grounded <= m.coyote_time {
        body.velocity.y = m.jump_speed;
        body.grounded = false;
        body.since_grounded = 10.0;
        body.since_jump_pressed = 10.0;
    }
    body.velocity.y -= m.gravity * dt;

    // Move, then slide along whatever is in the way.
    let feet = body.position.y;
    let step_up = if body.grounded { m.step_height } else { 0.08 };
    let from = body.position.xz();
    let wanted = from + horizontal * dt;
    let to = world.push_out(wanted, m.radius, feet, feet + m.height, step_up);
    let moved = (to - from) / dt;
    // Keep only the part of the speed that was really used, so walls stop him.
    let horizontal = if (to - wanted).length() > 1e-4 {
        moved.clamp_length_max(horizontal.length())
    } else {
        horizontal
    };
    body.velocity.x = horizontal.x;
    body.velocity.z = horizontal.y;

    let mut y = feet + body.velocity.y * dt;
    if body.velocity.y > 0.0 {
        let bumped = world.colliders.iter().any(|c| {
            c.bottom > feet + m.height * 0.9 && c.bottom < y + m.height && c.distance(to).0 < 0.0
        });
        if bumped {
            y = feet;
            body.velocity.y = 0.0;
        }
    }

    let ground = world.ground(to, feet + step_up);
    let was_grounded = body.grounded;
    // Staying glued to the ground when running down a slope or a low step.
    let snap = if was_grounded { m.step_height } else { 0.0 };
    if body.velocity.y <= 0.0 && y <= ground + snap {
        if !was_grounded {
            body.landed_with = -body.velocity.y;
        }
        y = ground;
        body.velocity.y = 0.0;
        body.grounded = true;
        body.since_grounded = 0.0;
    } else {
        body.grounded = false;
        body.since_grounded += dt;
    }
    body.position = Vec3::new(to.x, y, to.y);
}

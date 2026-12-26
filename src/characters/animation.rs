//! Procedural animation. Feet follow a walking cycle that is driven by the
//! distance travelled, and the legs are solved backwards from the paws, so a
//! paw on the ground stays where it was put.

use super::boxer::{BONES, Bone, Eyelid, LEGS, Skeleton, Tongue, bind_pose, leg_bone};
use crate::{
    collectibles::{Celebrating, TennisBall},
    core::math::{angle_delta, damp, smoothstep},
    physics::CollisionWorld,
    player::{Jussi, Sitting, movement::Body},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// Remembered values that make movement soft and overlapping.
#[derive(Component)]
pub struct Motion {
    phase: f32,
    speed: f32,
    gallop: f32,
    air: f32,
    sit: f32,
    idle: f32,
    crouch: f32,
    lean: f32,
    look: Vec2,
    pitch: f32,
    roll: f32,
    ear: f32,
    ear_speed: f32,
    tail: f32,
    wag: f32,
    wag_phase: f32,
    blink: f32,
    pant: f32,
    last_vertical: f32,
    last_yaw: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            phase: 0.0,
            speed: 0.0,
            gallop: 0.0,
            air: 0.0,
            sit: 0.0,
            idle: 0.0,
            crouch: 0.0,
            lean: 0.0,
            look: Vec2::ZERO,
            pitch: 0.0,
            roll: 0.0,
            ear: 0.0,
            ear_speed: 0.0,
            tail: 0.0,
            wag: 0.4,
            wag_phase: 0.0,
            blink: 2.0,
            pant: 0.0,
            last_vertical: 0.0,
            last_yaw: 0.0,
        }
    }
}

/// Two-bone solver: where must the knee be so that the ankle reaches `target`?
fn knee_position(top: Vec3, target: Vec3, upper: f32, lower: f32, bend: Vec3) -> (Vec3, Vec3) {
    let d = target - top;
    let len = d
        .length()
        .clamp((upper - lower).abs() + 1e-3, (upper + lower) * 0.998);
    let dir = d.normalize_or(Vec3::NEG_Y);
    let a = (upper * upper - lower * lower + len * len) / (2.0 * len);
    let h = (upper * upper - a * a).max(0.0).sqrt();
    let side = (bend - dir * bend.dot(dir)).normalize_or(Vec3::Z);
    (top + dir * a + side * h, top + dir * len)
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn animate(
    time: Res<Time>,
    world: Res<CollisionWorld>,
    celebrating: Res<Celebrating>,
    mut jussi: Query<(&Body, &Transform, &Sitting, &Skeleton, &mut Motion), With<Jussi>>,
    balls: Query<&GlobalTransform, With<TennisBall>>,
    mut parts: Query<&mut Transform, Without<Jussi>>,
    lids: Query<(Entity, &Eyelid)>,
    tongues: Query<Entity, With<Tongue>>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    let now = time.elapsed_secs();
    for (body, root, sitting, skeleton, mut m) in &mut jussi {
        let speed = body.ground_speed();
        m.speed += (speed - m.speed) * damp(14.0, dt);
        let move_amount = smoothstep(0.15, 1.6, m.speed);
        m.gallop += (smoothstep(4.4, 6.4, m.speed) - m.gallop) * damp(7.0, dt);
        m.air += (if body.grounded { 0.0 } else { 1.0 } - m.air)
            * damp(if body.grounded { 22.0 } else { 13.0 }, dt);

        if speed > 0.2 || !body.grounded {
            m.idle = 0.0;
        } else {
            m.idle += dt;
        }
        // After a while he gets comfortable, unless there is a party going on.
        let sit = (sitting.0 || m.idle > 9.0) && speed < 0.2 && !celebrating.0;
        m.sit += (if sit { 1.0 } else { 0.0 } - m.sit) * damp(if sit { 5.0 } else { 12.0 }, dt);

        m.crouch = m.crouch.max((body.landed_with * 0.012).min(0.09));
        m.crouch -= m.crouch * damp(9.0, dt);

        // Stride length grows with speed; the cycle follows the distance.
        let g = m.gallop;
        let duty = 0.52 - 0.20 * g;
        let stance = (0.17 + 0.052 * m.speed).min(0.40 + 0.06 * g);
        m.phase = (m.phase + speed * dt * duty / stance.max(0.05)).fract();
        let offsets = [0.0, 0.5 - 0.36 * g, 0.5 + 0.06 * g, 0.70 * g];
        // Offsets above: diagonal pairs in trot, front and hind pairs in gallop.

        let turn = angle_delta(m.last_yaw, body.yaw) / dt;
        m.last_yaw = body.yaw;
        let lean = (-turn * m.speed * 0.012).clamp(-0.22, 0.22);
        m.lean += (lean - m.lean) * damp(8.0, dt);

        // Follow the slope of the ground.
        let (sy, cy) = body.yaw.sin_cos();
        let ahead = Vec2::new(-sy, -cy);
        let right = Vec2::new(cy, -sy);
        let feet = root.translation;
        let ground = |o: Vec2| world.ground(feet.xz() + ahead * o.x + right * o.y, feet.y + 0.32);
        let (mut pitch, mut roll) = (0.0, 0.0);
        if body.grounded {
            pitch = ((ground(Vec2::new(0.22, 0.0)) - ground(Vec2::new(-0.24, 0.0))) / 0.46)
                .clamp(-0.5, 0.5)
                .atan();
            roll = ((ground(Vec2::new(0.0, 0.11)) - ground(Vec2::new(0.0, -0.11))) / 0.22)
                .clamp(-0.3, 0.3)
                .atan()
                * 0.4;
        }
        m.pitch += (pitch - m.pitch) * damp(10.0, dt);
        m.roll += (roll - m.roll) * damp(10.0, dt);

        let cycle = m.phase * TAU;
        let breath = (now * if m.pant > 0.5 { 11.0 } else { 1.9 }).sin();
        let bounce_trot = (cycle * 2.0).cos().abs() * 0.016 * move_amount * (1.0 - g);
        let bounce_run = (cycle + 0.6).sin() * 0.030 * g;
        let party = if celebrating.0 && body.grounded {
            1.0
        } else {
            0.0
        };

        // Body pose in model space, before the legs.
        let bind = bind_pose();
        let mut local = [Quat::IDENTITY; BONES];
        let mut shift = [Vec3::ZERO; BONES];
        let s = m.sit;
        let ease = s * s * (3.0 - 2.0 * s);
        let p = Bone::Pelvis as usize;
        shift[p] = Vec3::new(
            0.0,
            bounce_trot + bounce_run - m.crouch - 0.300 * ease,
            -0.09 * ease,
        );
        let air_pitch = (body.velocity.y * 0.055).clamp(-0.32, 0.32) * m.air;
        let gallop_pitch = (cycle + 2.2).sin() * 0.085 * g;
        local[p] = Quat::from_rotation_z(-m.lean + m.roll)
            * Quat::from_rotation_x(m.pitch + air_pitch + gallop_pitch + 0.80 * ease);
        let flex = (cycle + 0.4).sin() * 0.17 * g;
        let sway = cycle.sin() * 0.035 * move_amount * (1.0 - g);
        local[Bone::Spine as usize] =
            Quat::from_rotation_x(flex - 0.12 * ease) * Quat::from_rotation_y(sway);
        local[Bone::Chest as usize] =
            Quat::from_rotation_x(-flex * 0.8 - 0.16 * ease) * Quat::from_rotation_y(-sway);

        // Head: look at a nearby tennis ball, into a turn, or around when idle.
        let head_at = root.translation + Vec3::Y * 0.72;
        let mut look = Vec2::new((turn * 0.09).clamp(-0.5, 0.5), 0.0);
        let mut excited = 0.0f32;
        let nearest = balls
            .iter()
            .map(|b| b.translation() - head_at)
            .filter(|d| d.length() < 5.0)
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        if let Some(d) = nearest {
            let yaw = angle_delta(body.yaw, crate::player::movement::yaw_towards(d.xz()));
            if yaw.abs() < 1.9 {
                look = Vec2::new(
                    yaw.clamp(-1.0, 1.0),
                    (d.y / d.xz().length().max(0.3)).atan().clamp(-0.7, 0.5),
                );
                excited = 1.0 - d.length() / 5.0;
            }
        } else if m.idle > 1.5 {
            // Unhurried curiosity: glance, hold, glance somewhere else.
            let beat = (now * 0.42).floor();
            let pick = |k: f32| ((beat * k).sin() * 43758.547).fract();
            look = Vec2::new(pick(12.9) * 0.9, pick(78.2) * 0.22);
        }
        m.look = m.look.lerp(look, damp(5.5, dt));
        let level = -(m.pitch + air_pitch + gallop_pitch) * 0.7 - 0.52 * ease;
        // Running stretches the neck forward and low.
        let reach = -0.32 * g - 0.10 * move_amount;
        let nod = (cycle * 2.0).sin() * 0.03 * move_amount;
        local[Bone::Neck as usize] = Quat::from_rotation_y(m.look.x * 0.45)
            * Quat::from_rotation_x(level * 0.6 + reach + nod + m.look.y * 0.3);
        // A little head tilt when he is curious about something.
        let tilt = if move_amount < 0.2 {
            m.look.x * -0.16
        } else {
            0.0
        };
        local[Bone::Head as usize] = Quat::from_rotation_y(m.look.x * 0.55)
            * Quat::from_rotation_x(level * 0.4 - reach * 0.85 - nod + m.look.y * 0.7)
            * Quat::from_rotation_z(tilt);

        // Panting after a run.
        let tired = (m.speed / 7.0).min(1.0).max(party);
        m.pant += (tired - m.pant) * damp(if tired > m.pant { 1.6 } else { 0.35 }, dt);
        let open = m.pant * (0.20 + 0.07 * (now * 13.0).sin());
        local[Bone::Jaw as usize] = Quat::from_rotation_x(-open);

        // Ears are little springs that react to every bounce.
        let vertical = body.velocity.y + (bounce_trot + bounce_run) * 26.0;
        let kick = (vertical - m.last_vertical) / dt;
        m.last_vertical = vertical;
        let pull = -m.ear * 190.0 - m.ear_speed * 13.0 - kick * 0.22 + m.speed * 7.0;
        m.ear_speed += pull * dt;
        m.ear = (m.ear + m.ear_speed * dt).clamp(-0.5, 1.15);
        for (b, side) in [(Bone::EarL, -1.0f32), (Bone::EarR, 1.0)] {
            local[b as usize] =
                Quat::from_rotation_z(side * m.ear * 0.75) * Quat::from_rotation_x(m.ear * 0.55);
        }

        // Tail: the honest part of a dog.
        let joy = (0.35 + excited * 0.9 + party).min(1.3) * (1.0 - 0.55 * g);
        m.wag += (joy - m.wag) * damp(4.0, dt);
        m.wag_phase += dt * (8.0 + 14.0 * m.wag);
        let wag = m.wag_phase.sin() * 0.52 * m.wag;
        m.tail += ((0.30 * g - 0.12 * excited + 0.25 * m.air) - m.tail) * damp(6.0, dt);
        for (k, b) in [Bone::Tail1, Bone::Tail2, Bone::Tail3]
            .into_iter()
            .enumerate()
        {
            let late = (m.wag_phase - 0.7 * k as f32).sin() * 0.3 * m.wag;
            let side = if k == 0 { wag } else { late };
            // The curl straightens at speed, and lies on the ground when he sits.
            let along_ground = [0.55, 0.62, 0.75][k] * ease;
            let stream = [0.35, 0.40, 0.45][k] * g;
            local[b as usize] = Quat::from_rotation_z(side * 0.75 * (1.0 - ease))
                * Quat::from_rotation_y(side * 0.55)
                * Quat::from_rotation_x(m.tail * 0.6 + along_ground + stream);
        }
        // Happy dogs wag from the hips.
        local[p] *=
            Quat::from_rotation_y(-wag * 0.13 * (m.wag - 0.3).max(0.0) * (1.0 - move_amount));

        // Model-space pose of everything except the legs.
        let mut rot = [Quat::IDENTITY; BONES];
        let mut pos = [Vec3::ZERO; BONES];
        for i in 0..Bone::LegStart as usize {
            let (at, parent) = bind[i];
            match parent {
                Some(q) => {
                    rot[i] = rot[q] * local[i];
                    pos[i] = pos[q] + rot[q] * (at - bind[q].0 + shift[i]);
                }
                None => {
                    rot[i] = local[i];
                    pos[i] = at + shift[i];
                }
            }
        }

        // Legs, solved from the paw up.
        for (i, l) in LEGS.iter().enumerate() {
            let parent = if l.front { Bone::Chest } else { Bone::Pelvis } as usize;
            let top = pos[parent] + rot[parent] * (l.top - bind[parent].0);
            let t = (m.phase + offsets[i]).fract();
            let (mut z, mut lift, mut roll_paw) = if t < duty {
                // On the ground: moves back exactly as fast as he runs.
                ((t / duty - 0.5) * stance, 0.0, 0.0)
            } else {
                let u = (t - duty) / (1.0 - duty);
                let e = u * u * (3.0 - 2.0 * u);
                (
                    (0.5 - e) * stance,
                    (u * PI).sin() * (0.075 + 0.07 * g),
                    (u * PI).sin() * 0.95 * (1.0 - u * 0.6),
                )
            };
            z *= move_amount;
            lift *= move_amount;
            roll_paw *= move_amount;
            if party > 0.0 && l.front && move_amount < 0.3 {
                lift += (now * 9.0 + i as f32 * PI).sin().max(0.0) * 0.07;
            }

            let mut paw = l.paw + Vec3::new(0.0, lift, z);
            // Running dogs place their paws closer to the middle.
            paw.x *= 1.0 - 0.32 * g;
            // Sitting: hind paws slide forward beside the belly.
            if !l.front {
                paw += Vec3::new(l.top.x.signum() * 0.045, 0.0, -0.29) * ease;
            }
            // Meet the real ground under this paw.
            let g_here = ground(Vec2::new(-paw.z, paw.x)) - feet.y;
            paw.y += g_here.clamp(-0.28, 0.32) * (1.0 - m.air);
            if m.air > 0.01 {
                // Airborne: front legs reach, hind legs trail, then the reverse.
                let up = (body.velocity.y / 6.0).clamp(-1.0, 1.0);
                let tuck = if l.front {
                    Vec3::new(
                        l.paw.x,
                        l.paw.y + 0.15 + 0.03 * up,
                        l.paw.z - 0.10 + 0.10 * up,
                    )
                } else {
                    Vec3::new(
                        l.paw.x,
                        l.paw.y + 0.10 - 0.05 * up,
                        l.paw.z + 0.06 + 0.15 * up,
                    )
                };
                paw = paw.lerp(tuck, m.air);
                roll_paw += 0.5 * m.air;
            }

            let foot =
                Quat::from_rotation_x(-roll_paw) * Quat::from_rotation_x(m.pitch * (1.0 - m.air));
            let hock = if l.front { 0.0 } else { 0.95 * ease };
            let foot = foot * Quat::from_rotation_x(-hock * 0.9);
            let ankle = paw + foot * (l.ankle - l.paw);
            let (upper, lower) = (l.top.distance(l.knee), l.knee.distance(l.ankle));
            // Elbows point back, knees point forward.
            let bend = if l.front { Vec3::Z } else { Vec3::NEG_Z };
            let (knee, ankle) = knee_position(top, ankle, upper, lower, bend);
            let r0 =
                Quat::from_rotation_arc((l.knee - l.top).normalize(), (knee - top).normalize());
            let r1 =
                Quat::from_rotation_arc((l.ankle - l.knee).normalize(), (ankle - knee).normalize());
            let (a, b, c) = (leg_bone(i, 0), leg_bone(i, 1), leg_bone(i, 2));
            local[a] = rot[parent].inverse() * r0;
            local[b] = r0.inverse() * r1;
            local[c] = r1.inverse() * foot;
        }

        let chest = 1.0 + breath * 0.012;
        for i in 0..BONES {
            let (at, parent) = bind[i];
            let base = at - parent.map_or(Vec3::ZERO, |q| bind[q].0);
            if let Ok(mut t) = parts.get_mut(skeleton.0[i]) {
                t.translation = base + shift[i];
                t.rotation = local[i];
                if i == Bone::Spine as usize {
                    t.scale = Vec3::new(chest, chest, 1.0);
                }
            }
        }

        // Blinking: the lid is a cap that rolls down over the eye.
        m.blink -= dt;
        if m.blink < -0.13 {
            m.blink = 1.6 + 3.2 * ((now * 7.7).sin() * 0.5 + 0.5);
        }
        // The upper lid always rests a little on the eye.
        let sleepy = 0.30 + 0.12 * ease;
        let closed = if m.blink < 0.0 { 1.0 } else { sleepy };
        for (entity, lid) in &lids {
            if let Ok(mut t) = parts.get_mut(entity) {
                // Open: tucked up behind the brow. Closed: covers the eye.
                let r = lid.radius;
                let open = 1.0 - closed;
                t.scale = Vec3::splat(r * (1.24 - 0.18 * open));
                t.translation = lid.eye + Vec3::new(0.0, 0.42, 0.34) * r * open;
            }
        }
        for tongue in &tongues {
            if let Ok(mut t) = parts.get_mut(tongue) {
                let out = smoothstep(0.15, 0.7, m.pant);
                t.scale = Vec3::new(1.0, 1.0, 0.35 + 0.75 * out);
                t.translation.z = -0.079 + 0.035 * (1.0 - out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leg_solver_keeps_bone_lengths_and_reaches_the_paw() {
        let top = Vec3::new(0.1, 0.46, 0.0);
        for z in [-0.2, -0.1, 0.0, 0.1, 0.2] {
            let target = Vec3::new(0.1, 0.12, z);
            let (knee, ankle) = knee_position(top, target, 0.2, 0.22, Vec3::Z);
            assert!((knee.distance(top) - 0.2).abs() < 1e-3);
            assert!((knee.distance(ankle) - 0.22).abs() < 1e-3);
            assert!(ankle.distance(target) < 1e-3 || target.distance(top) > 0.419);
        }
    }
}

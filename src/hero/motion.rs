//! Runtime animation. Each participant carries its own secondary motion state.
//! Only the compact spring state survives between frames, regardless of LOD.
use super::{
    Pose,
    rig::{BONES, LINKS, LOCKS, PARENT, Point, Rig, TAILS},
};
use glam::{Affine3A, Quat, Vec2, Vec3, vec3};
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

#[derive(Default, Copy, Clone)]
struct Spring {
    offset: Vec3,
    velocity: Vec3,
}
impl Spring {
    fn integrate(&mut self, goal: Vec3, frequency: f32, damping: f32, dt: f32) {
        let acceleration = (goal - self.offset) * frequency * frequency
            - self.velocity * (2. * damping * frequency);
        self.velocity += dt * acceleration;
        self.offset += dt * self.velocity;
    }
}

// A collision proxy follows each animated bone. Project only penetrating
// samples. The preferred direction keeps thin cloth on the outside.
#[derive(Clone, Copy)]
struct Capsule {
    a: Vec3,
    axis: Vec3,
    inv: f32,
    radius: f32,
}
impl Capsule {
    fn new(a: Vec3, b: Vec3, radius: f32) -> Self {
        let axis = b - a;
        Self {
            a,
            axis,
            inv: 1. / axis.length_squared().max(1e-7),
            radius,
        }
    }
    fn push(self, p: Vec3, away: Vec3) -> Vec3 {
        let center = self.a + self.axis * ((p - self.a).dot(self.axis) * self.inv).clamp(0., 1.);
        let delta = p - center;
        if delta.length_squared() >= self.radius * self.radius {
            return p;
        }
        let dir = if delta.dot(away) < 0. {
            away
        } else {
            delta.normalize_or(away)
        };
        center + dir * self.radius
    }
}
#[derive(Default, Copy, Clone)]
struct Chain([Spring; LINKS]);

impl Chain {
    /// A change in momentum acts on every free span. The rooted links have
    /// less leverage and recover faster. The bend propagates toward the tip.
    fn drive(&mut self, goal: Vec3, impulse: Vec3, rate: f32, dt: f32) {
        let mut parent = goal;
        for (i, link) in self.0.iter_mut().enumerate() {
            let depth = (i + 1) as f32 / LINKS as f32;
            let stiffness = rate * (1.35 - 0.55 * depth);
            link.velocity += impulse * (0.42 + 0.58 * depth);
            link.integrate(parent.lerp(goal, 0.29), stiffness, 0.57 + 0.09 * depth, dt);
            parent = link.offset;
        }
    }

    fn sample(&self, depth: f32) -> Vec3 {
        let at = depth.clamp(0., 1.) * (LINKS - 1) as f32;
        let i = (at as usize).min(LINKS - 2);
        self.0[i].offset.lerp(self.0[i + 1].offset, at - i as f32)
    }

    /// Integrate angular deflections along the authored centerline. Each
    /// segment keeps its original length even when the character turns hard.
    fn frames(
        &self,
        rest: &[Vec3; LINKS + 1],
        colliders: &[Capsule],
        away: Vec3,
    ) -> [Affine3A; LINKS + 1] {
        let mut frames = [Affine3A::IDENTITY; LINKS + 1];
        let mut pos = rest[0];
        for i in 1..=LINKS {
            let t = i as f32 / LINKS as f32;
            let a = self.0[i - 1].offset * (0.30 + t * 0.92);
            let q = Quat::from_rotation_y(a.y.clamp(-0.42, 0.42))
                * Quat::from_rotation_z(a.x.clamp(-0.53, 0.53))
                * Quat::from_rotation_x(a.z.clamp(-0.17, 0.93));
            let step = q * (rest[i] - rest[i - 1]);
            let mut end = pos + step;
            for _ in 0..3 {
                let before = end;
                for c in colliders {
                    end = c.push(end, away);
                }
                if before == end {
                    break;
                }
                end = pos + (end - pos).normalize_or(away) * step.length();
            }
            let q = if step.length_squared() > 1e-9 {
                Quat::from_rotation_arc(step.normalize(), (end - pos).normalize_or(away)) * q
            } else {
                q
            };
            pos = end;
            frames[i] = Affine3A::from_rotation_translation(q, pos - q * rest[i]);
        }
        frames
    }
}

#[derive(Copy, Clone)]
struct Stance {
    joints: [Quat; BONES],
    offset: Vec3,
    weapon: Vec3,
}

#[derive(Default, Copy, Clone)]
struct Dynamics {
    ready: bool,
    last: f32,
    last_yaw: f32,
    facing: f32,
    last_position: Vec3,
    last_velocity: Vec2,
    last_jump: f32,
    last_cast: f32,
    last_hit: f32,
    vertical: f32,
    hair: [Chain; LOCKS],
    cape: [Chain; 3],
    torso: Spring,
    turn: Spring,
    gait: Spring,
    release: Spring,
    recovery: Option<Stance>,
    blend_start: Option<f32>,
}
thread_local! {
    static SECONDARY:RefCell<[Dynamics;31]>=RefCell::new([Dynamics::default();31]);
}

fn ramp(x: f32) -> f32 {
    let a = x.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

fn winding(p: &Pose) -> f32 {
    let t = p.charge.unwrap_or(0.);
    let slow = matches!((p.class, p.ability), (1, 0) | (2, 0..=1));
    if slow {
        0.71 * ramp(t / 0.42) + 0.29 * ramp((t - 0.42) / 0.58)
    } else {
        ramp(t / 0.92)
    }
}

fn gesture(p: &Pose) -> Vec3 {
    let draw = winding(p);
    let t = p.charge.unwrap_or(0.) * PI;
    let orbit = if p.class == 0 { 0. } else { t.sin() * draw };
    vec3(draw, orbit * (2. * t).sin(), orbit * (2. * t).cos())
}

fn whirl(p: &Pose) -> f32 {
    if p.class == 0 && p.ability == 2 && p.charge.is_none() {
        ramp(1. - p.cast) * TAU
    } else {
        0.
    }
}

fn dynamics(p: &Pose, rig: &Rig) -> Dynamics {
    SECONDARY.with(|state| {
        let mut slots = state.borrow_mut();
        let sim = &mut slots[p.slot.min(30)];
        let elapsed = p.time - sim.last;
        // Steering changes on a bot's decision clock. Turn along the short
        // arc on the presentation clock, keeping authored spins independent.
        let reset = !sim.ready
            || !(0.0..=0.25).contains(&elapsed)
            || sim.last_position.distance_squared(p.position) > 36.;
        let delta = (p.yaw - sim.facing + PI).rem_euclid(TAU) - PI;
        let rate = if p.charge.is_some() || p.rush_pose > 0. {
            32.
        } else {
            19.
        };
        let facing = if reset {
            p.yaw
        } else {
            sim.facing
                + (delta * (1. - (-rate * elapsed).exp())).clamp(-17. * elapsed, 17. * elapsed)
        };
        let yaw = facing + whirl(p);
        let inverse = Quat::from_rotation_y(-yaw);
        let air = inverse * vec3(-p.velocity.x, 0., -p.velocity.y).clamp_length_max(8.);
        let gait = vec3(p.speed, -air.x / 6., -air.z / 6.);
        if reset {
            *sim = Dynamics {
                ready: true,
                last: p.time,
                last_yaw: yaw,
                facing,
                last_position: p.position,
                last_velocity: p.velocity,
                last_jump: p.jump,
                last_hit: p.hit,
                last_cast: p.cast,
                ..Default::default()
            };
            sim.gait.offset = gait;
            sim.release.offset = gesture(p);
            return *sim;
        }
        if elapsed == 0. {
            return *sim;
        }
        let turn = (yaw - sim.last_yaw + PI).rem_euclid(TAU) - PI;
        let angular_speed = (turn / elapsed).clamp(-12., 12.);
        let velocity = (p.velocity - sim.last_velocity).clamp_length_max(10.);
        let vertical = ((p.jump - sim.last_jump) / elapsed).clamp(-7., 7.);
        let vertical_change = (vertical - sim.vertical).clamp(-6., 6.);
        let release = if p.cast > sim.last_cast { 1. } else { 0. };
        // A second spell can start before the previous follow-through has
        // ended. Keep the outgoing pose only for the short overlap.
        if let Some(start) = sim.blend_start {
            if p.time - start >= 0.115 {
                sim.blend_start = None;
                sim.recovery = None;
            }
        } else if sim.recovery.is_some() && (p.charge.is_some() || release > 0.) {
            sim.blend_start = Some(sim.last);
        } else if p.cast == 0. {
            sim.recovery = None;
        }
        let hit = if p.hit > sim.last_hit { 1. } else { 0. };
        let inertia = inverse * vec3(-velocity.x, -vertical_change, -velocity.y);
        let impulse = vec3(
            inertia.x * 0.66,
            -1.2 * turn,
            -inertia.z * 0.64 + inertia.y * 0.6 + 1.9 * release - 1.4 * hit,
        );
        sim.torso.velocity += inertia * 0.054 + vec3(0., 0., 0.23 * release - 0.45 * hit);
        let stagger = (p.stride - 0.56).sin() * p.speed;
        let lift = (p.stride * 2. - 0.7).cos() * p.speed;
        let n = (elapsed * 120.).ceil() as u32;
        let dt = elapsed / n as f32;
        for step in 0..n {
            let time = sim.last + dt * (step + 1) as f32;
            let gust = (time * 1.87).sin() * 0.075 + (time * 3.42).cos() * 0.041;
            let breeze = 0.044 * (time * 2.35).sin() + 0.02 * (time * 4.16).sin();
            let side = air.x * 0.063 + angular_speed * 0.026 + stagger * 0.19 + gust;
            let lift_back = (-air.z * 0.094).max(-0.08)
                + 0.10 * lift
                + 0.05 * vertical.abs()
                + 0.22 * winding(p)
                + breeze;
            let kick = if step == 0 { impulse } else { Vec3::ZERO };
            for (i, chain) in sim.hair.iter_mut().enumerate() {
                let curve = &rig.guides[i];
                if curve[0] == curve[LINKS] {
                    continue;
                }
                let sign = curve[LINKS].x.signum();
                let phase = i as f32 * 2.39996;
                let long = i < TAILS;
                let wave = (time * (4.6 + 0.12 * i as f32) + phase).sin();
                let gain = if long { 1. } else { 0.24 };
                let rate = if long {
                    18. + (i % 4) as f32 * 1.75
                } else {
                    35.
                };
                let fan = sign * (0.058 + 0.083 * (time * 2.8).sin() + 0.14 * p.speed);
                let mut goal = vec3(
                    side + fan + wave * 0.060,
                    -0.021 * angular_speed + 0.062 * wave,
                    lift_back + 0.059 * wave + sign * (angular_speed * 0.018 + stagger * 0.145),
                );
                if !long && curve[LINKS].z > 0. {
                    // The fringe lifts away from the face instead of crossing the eyes.
                    goal.z = -0.04 - goal.z.abs() * 0.54;
                }
                chain.drive(goal * gain, kick * gain, rate, dt);
            }
            for (i, chain) in sim.cape.iter_mut().enumerate() {
                let span = i as f32 - 1.;
                let flutter = 0.072 * (time * 4.2 + span * 2.4).sin();
                let billow = vec3(
                    side * 0.49 + span * 0.045,
                    flutter + lift * 0.044,
                    lift_back * 0.67 + flutter + span * angular_speed * 0.012,
                );
                chain.drive(billow, kick * 0.61, 16. + i as f32, dt);
            }
            sim.torso
                .integrate(vec3(0.005 * stagger, 0., 0.003 * lift), 25., 0.68, dt);
            sim.turn.integrate(Vec3::X * angular_speed, 20., 0.70, dt);
            sim.gait.integrate(gait, 34., 0.90, dt);
            if p.charge.is_some() {
                sim.release.offset = gesture(p);
                sim.release.velocity = Vec3::ZERO;
            } else {
                sim.release.integrate(Vec3::ZERO, 24., 0.88, dt);
            }
        }
        sim.last = p.time;
        sim.last_yaw = yaw;
        sim.facing = facing;
        sim.last_position = p.position;
        sim.last_velocity = p.velocity;
        sim.last_jump = p.jump;
        sim.last_hit = p.hit;
        sim.last_cast = p.cast;
        sim.vertical = vertical;
        *sim
    })
}

// Retarget sampled CC0 model-space motion instead of copying bind rotations.
// The source hip height and shoulder widths differ from both runtime rigs.
fn gait(phase: f32, forward: f32, lateral: f32) -> [f32; 13] {
    const CLIPS: &[u8; 4 * 32 * 13 * 4] = include_bytes!("../../assets/heroes/locomotion.bin");
    let frame = phase.rem_euclid(TAU) * 32. / TAU;
    let fetch = |clip: usize, channel: usize| {
        let read = |index: usize| {
            let k = ((clip * 32 + index % 32) * 13 + channel) * 4;
            f32::from_le_bytes(CLIPS[k..k + 4].try_into().unwrap())
        };
        let i = frame as usize;
        read(i) + (read(i + 1) - read(i)) * frame.fract()
    };
    let w = lateral * lateral / (forward * forward + lateral * lateral).max(0.0001);
    std::array::from_fn(|j| {
        fetch(usize::from(forward < 0.), j) * (1. - w)
            + fetch(if lateral > 0. { 2 } else { 3 }, j) * w
    })
}

fn sole(p: &Pose, yaw: Quat, ankle: Vec3, stance: f32) -> (f32, Quat) {
    let Some(mode) = p.terrain else {
        return (0., Quat::IDENTITY);
    };
    let world = p.position + yaw * ankle;
    let center = Vec2::new(world.x, world.z);
    let height = |d| crate::world::ground(mode, center + d);
    let slope = |v: Vec2| (height(v) - height(-v)) / 0.24;
    let up = yaw.inverse() * vec3(-slope(Vec2::X * 0.12), 1., -slope(Vec2::Y * 0.12)).normalize();
    let h = height(Vec2::ZERO) - crate::world::ground(mode, Vec2::new(p.position.x, p.position.z));
    (
        h,
        Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Y, up), stance),
    )
}

/// Solve in character space, leaving the hip free to turn over a planted
/// ankle. A forward pole keeps the knees bending anatomically when strafing.
fn plant_foot(rig: &Rig, q: &mut [Quat; BONES], k: usize, side: f32, target: Vec3, foot: Quat) {
    let upper = rig.pivot[k + 1] - rig.pivot[k];
    let lower = rig.pivot[k + 2] - rig.pivot[k + 1];
    let (a, b) = (upper.length(), lower.length());
    let hip = rig.pivot[0] + q[0] * (rig.pivot[k] - rig.pivot[0]);
    let delta = target - hip;
    let dir = delta.normalize_or(-Vec3::Y);
    let length = delta.length().clamp((a - b).abs() + 0.001, a + b - 0.001);
    let along = (a * a - b * b + length * length) / (2. * length);
    let pole = vec3(0.055 * side, 0., 1.);
    let perp = (pole - dir * dir.dot(pole)).normalize_or(Vec3::Z);
    let knee = dir * along + perp * (a * a - along * along).max(0.).sqrt();
    let thigh = Quat::from_rotation_arc(upper / a, knee.normalize_or(-Vec3::Y));
    let shin = Quat::from_rotation_arc(lower / b, (dir * length - knee).normalize_or(-Vec3::Y));
    q[k] = q[0].inverse() * thigh;
    q[k + 1] = thigh.inverse() * shin;
    q[k + 2] = shin.inverse() * foot;
}

#[derive(Clone, Copy)]
pub(super) struct Motion {
    pub bone: [Affine3A; BONES],
    pub hand: Vec3,
    pub blade: Vec3,
    pub blink: f32,
    pub cloth: Vec3,
    pub yaw: Quat,
    hair: [[Affine3A; LINKS + 1]; LOCKS],
    panels: [Chain; 3],
    body: [Capsule; 7],
    thighs: [(Vec3, Vec3); 2],
    head: f32,
    hem: Vec3,
    breath: f32,
}
impl Motion {
    pub fn new(p: &Pose, rig: &Rig) -> Self {
        let dynamics = dynamics(p, rig);
        // Transfer weight from the last stride into a planted stance over
        // the first 85 ms. The upper-body springs continue through the stop.
        let settle = p.charge.map_or(1., |t| {
            1. - ramp(
                t * if p.ability == 0 && p.class == 1 {
                    16.
                } else {
                    5.
                },
            )
        });
        let speed = dynamics.gait.offset.x.clamp(0., 1.) * settle;
        let air = ramp(p.jump / 0.42);
        let x = Quat::from_rotation_x;
        let y = Quat::from_rotation_y;
        let z = Quat::from_rotation_z;
        let mut q = [Quat::IDENTITY; BONES];
        let warrior = p.class == 0;
        let releasing = p.cast > 0. && p.charge.is_none();
        let attack = if releasing { 1. - p.cast } else { 1. };
        let recoil = (p.hit * PI).sin() * 0.18;
        let rush = (p.rush_pose * PI).sin();
        let leap = if p.class == 2 { rush } else { 0. };
        let rush_pose = rush - leap;
        let air = air.max(leap);
        let surge = if warrior { rush } else { 0. };
        let run = speed * (1. - air) * (1. - 0.8 * rush_pose);
        let stride = p.stride;
        let bob = (p.time * 2.4).sin();
        let sway = (p.time * 1.6).sin();
        let flourish = if p.slot == 30 {
            0.5 - 0.5 * (p.time * 1.4).cos()
        } else {
            0.
        };
        let breath = bob * (1. - speed);
        let action = (p.class, p.ability);
        // The weapon gathers over the rear shoulder, sweeps through the
        // target at 45% and eases back to the moving guard.
        let basic = p.ability == 5;
        let thrust = if basic {
            ramp((attack - 0.22) / 0.26)
        } else {
            ramp(attack / 0.30)
        };
        let follow = if basic {
            1. - ramp((attack - 0.49) / 0.51)
        } else {
            1. - ramp((attack - 0.29) / 0.71)
        };
        let draw = if basic {
            ramp(attack / 0.23) * (1. - thrust)
        } else if releasing
            && (warrior && p.ability < 3
                || matches!(action, (1, 0) | (2, 0..=1))
                || (action == (1, 1) && p.fire))
        {
            1. - thrust
        } else {
            dynamics.release.offset.x.clamp(0., 1.)
        };
        let strike = thrust * follow;
        let swing = (draw + strike).min(1.);
        let yaw = y(dynamics.facing + whirl(p));
        // Lead a change of direction with the eyes and shoulders, then
        // let the hips and planted foot catch up.
        let lead = ((p.yaw - dynamics.facing + PI).rem_euclid(TAU) - PI).clamp(-0.88, 0.88);
        let gather_heal = if action == (2, 1) { draw } else { 0. };
        let send_heal = if action == (2, 1) { strike } else { 0. };
        let ward = if action == (2, 3) { strike } else { 0. };
        // Compress after a wing-assisted landing and recover on the staff.
        let land = if action == (2, 4) {
            ramp((attack - 0.57) / 0.16) * (1. - ramp((attack - 0.73) / 0.27))
        } else {
            0.
        };
        let lag = dynamics.turn.offset.x.clamp(-10., 10.) * 0.022;
        let turn = match action {
            (_, 5) => -0.68 * draw + 0.81 * strike,
            (0, 0) => -0.89 * draw + 0.92 * strike,
            (0, 2) => -0.66 * draw + 0.21 * strike,
            (0, 3) => -0.69 * strike,
            (0, 4) => -0.62 * strike,
            (1, 4) if p.fire => -0.47 * strike,
            (1, 4) => 0.35 * strike,
            (2, 4) => 0.11 * strike,
            (2, 1) => 0.28 * gather_heal - 0.33 * send_heal,
            (2, 3) => -0.48 * ward,
            (_, 2) => -0.18 * strike,
            _ => 0.46 * draw - 0.56 * strike,
        };
        let lean = dynamics.torso.offset.clamp_length_max(0.03);
        let forward = dynamics.gait.offset.z.clamp(-1., 1.) * settle;
        let lateral = dynamics.gait.offset.y.clamp(-1., 1.) * settle;
        // Read the grade across the stride, independent of which ankle
        // is in swing. Lean uphill and give the recovery foot extra clearance.
        let grade = if let Some(mode) = p.terrain {
            let center = Vec2::new(p.position.x, p.position.z);
            let slope = |axis: Vec3| {
                let d = yaw * axis * 0.6;
                let delta = Vec2::new(d.x, d.z);
                (crate::world::ground(mode, center + delta)
                    - crate::world::ground(mode, center - delta))
                    / 1.2
            };
            Vec2::new(slope(Vec3::X), slope(Vec3::Z)) * run
        } else {
            Vec2::ZERO
        };
        let uphill = (grade.x * lateral + grade.y * forward).max(0.);
        let hip_turn =
            -lag - 0.17 * (stride + 0.22).cos() * run - if p.slot == 30 { 0.16 } else { 0. };
        let rock = if p.slot == 30 { 0.063 } else { 0. } + 0.026 * sway * (1. - speed)
            - 0.05 * stride.sin() * run;
        let dip = 0.092 * land
            + 0.066 * grade.length()
            + 0.136 * rush_pose
            + 0.044 * draw
            + 0.058 * strike
            + (-lean.y * 2.4).max(0.);
        let clip = gait(stride, forward, lateral);
        let foot_lift = 0.017 - clip[0] * 0.54;
        let mut offset = vec3(
            0.012 * sway * (1. - speed)
                + if p.slot == 30 { 0.018 } else { 0. }
                + 0.014 * stride.sin() * run,
            -0.009 + 0.004 * breath - foot_lift * run - dip,
            -0.07 * rush_pose - 0.038 * draw + 0.045 * strike + 0.048 * send_heal,
        );
        let lean_in = 0.13 * land - 0.10 * gather_heal + 0.38 * rush_pose + 0.18 * surge
            - 0.23 * leap
            + 0.18 * forward
            + 0.29 * grade.y
            + 0.16 * air
            - 0.13 * draw
            + 0.20 * strike;
        q[0] = y(hip_turn) * z(rock);
        q[1] = y(0.34 * lead + turn - 1.8 * hip_turn - 0.98 * lag + 0.105 * flourish)
            * x(lean_in - recoil + lean.z * 4. + breath * 0.016)
            * z(-lean.x * 3. - rock * 1.23 - lateral * 0.11 + grade.x * 0.21);
        q[2] = y(0.41 * lead - turn * 0.83
            + 0.72 * hip_turn
            + lag
            + 0.061 * sway
            + 0.08 * flourish
            + if p.slot == 30 { 0.19 } else { 0. })
            * x(-0.74 * lean_in + 0.027 * bob - 0.07 * flourish - recoil * 0.43)
            * z(0.038 * (p.time * 1.17).sin() + 0.04 * draw);
        let mut legs = [(Vec3::ZERO, Quat::IDENTITY); 2];
        let mut lower = 0f32;
        for (leg, (k, side)) in [(5, 1.), (10, -1.)].into_iter().enumerate() {
            let start = 1 + leg * 6;
            let phase = (stride + leg as f32 * PI).rem_euclid(TAU);
            let strafe = lateral.abs();
            let width = 0.123 - 0.043 * run + 0.085 * strafe + 0.045 * draw + 0.034 * flourish;
            // During contact the sole travels backwards at exactly the
            // ground speed. Blend into authored toe-off and recovery.
            let contact = ramp((1.57 - phase) / 0.35) + ramp((phase - 5.75) / 0.53);
            let plant = 0.355 - if phase > PI { phase - TAU } else { phase } / 1.92;
            let longitudinal = if forward >= 0. {
                clip[start + 2]
            } else {
                -clip[start + 2]
            };
            let step =
                (longitudinal + (plant - longitudinal) * contact) * forward * (1. - rush_pose);
            let stagger = if lateral.abs() > 0.01 {
                clip[start + 2] * strafe * strafe
            } else {
                0.
            };
            let ankle_x = side * (width + side * clip[start] * strafe * 0.65).max(0.043);
            let ankle_z = step + stagger + 0.24 * side * surge
                - 0.16 * rush_pose
                - side * (0.035 * (1. - speed) + 0.112 * draw + 0.052 * flourish);
            let lift = clip[start + 1] * (run + uphill * 0.58) * (1. - contact)
                + rush_pose * (0.085 - side * 0.064);
            let angle = (clip[start + 3] - 0.69).clamp(-0.28, 1.1) * run * (1. - contact);
            let mut ankle = vec3(
                ankle_x,
                rig.pivot[k + 2].y + lift.max(angle.sin().max(0.) * 0.146),
                ankle_z,
            );
            let (height, align) = sole(p, yaw, ankle, (1. - air) * (1. - ramp(lift / 0.13)));
            ankle.y += height;
            let tucked = vec3(
                side * 0.16,
                rig.pivot[k + 2].y + 0.224 + side * 0.058,
                side * 0.295,
            );
            let foot = align * y(side * 0.08 + 0.25 * lateral) * x(angle + 0.46 * air);
            legs[leg] = (ankle.lerp(tucked, air), foot);
            let hip = rig.pivot[0] + q[0] * (rig.pivot[k] - rig.pivot[0]) + offset;
            let reach = rig.pivot[k].distance(rig.pivot[k + 1])
                + rig.pivot[k + 1].distance(rig.pivot[k + 2])
                - 0.002;
            let delta = hip - ankle;
            let drop = delta.y
                - (reach * reach - delta.x * delta.x - delta.z * delta.z)
                    .max(0.)
                    .sqrt();
            lower = lower.max(drop * (1. - air) * (1. - ramp(lift / 0.19)));
        }
        offset.y -= lower.min(0.21);
        for (i, (target, foot)) in legs.into_iter().enumerate() {
            plant_foot(
                rig,
                &mut q,
                5 + i * 5,
                if i == 0 { 1. } else { -1. },
                target - offset,
                foot,
            );
        }
        // Upper arms originate in the VRM T pose. Keep the staff arm clear of
        // the rib cage while the free hand scoops and projects a moving orb.
        let arm_swing =
            (stride + 0.44).cos() * forward * (1. - air) * (1. - swing * 0.88) * (1. - rush_pose);
        let elbow = (stride + 0.1).sin() * run * (1. - swing);
        // Keep the wrist's full circular path in the recovery spring so that
        // an interruption partway through the gesture also blends smoothly.
        let arc = dynamics.release.offset.y;
        let gather = dynamics.release.offset.z;
        let orbit = arc.hypot(gather);
        let spread = match action {
            (2, 4) => 1.01 * leap + 0.19 * strike,
            (2, 1) => 0.27 * gather_heal + 0.17 * send_heal,
            (2, 3) => 0.61 * ward,
            (1, 4) if !p.fire => 0.53 * strike,
            (1, 3) => {
                if p.fire {
                    0.32 * rush
                } else {
                    0.60 * rush
                }
            }
            (1, 2) | (2, 2) => 1.02 * strike,
            (0, 2) => 0.87 * swing,
            _ => 0.,
        };
        let lift = match action {
            (_, 5) => 0.28 * draw + 0.37 * strike,
            (2, 4) => 0.12 * strike,
            (2, 1) => 0.28 * gather_heal + 1.51 * send_heal,
            (2, 3) => 1.84 * ward,
            (1, 4) if !p.fire => 2.12 * strike,
            (1, 4) => 1.24 * strike,
            (0, 4) => 0.91 * strike,
            (1, 2) | (2, 2) => 1.75 * strike,
            (1, 3) => -0.65 * strike,
            (0, 3) => 0.87 * strike,
            _ => 1.48 * strike,
        };
        let clearance = if p.female && !warrior {
            0.18 * (1. - flourish) * (1. - swing) * (1. - run)
        } else {
            0.
        };
        q[3] = y(-0.13 + 0.27 * draw - 0.22 * arc + 0.24 * rush_pose)
            * x(0.05 + arm_swing * 0.78 - 0.53 * draw + 0.22 * gather
                - lift
                - 0.48 * air
                - 0.22 * flourish)
            * z(-1.40
                + clearance
                + 0.04 * breath
                + 0.13 * run
                + 0.19 * draw
                + 0.23 * arc
                + 0.17 * orbit
                + 0.2 * rush_pose
                + 0.28 * flourish
                + spread
                + 0.25 * air);
        q[4] = y(
            -0.24 - 0.76 * run * (1. - swing) - 1.18 * draw + 0.19 * strike - 0.68 * flourish
                + 0.13 * elbow
                - 0.18 * orbit,
        );
        q[13] = if warrior {
            z(-0.27)
        } else {
            x(0.65 * draw + 0.45 * flourish + 0.52 * arc - 0.36 * strike)
                * z(0.15 * draw - 0.12 * strike + 0.33 * gather)
        };
        let raised = match action {
            (_, 5) => 1.16 * draw + 1.28 * strike,
            (0, 0) => 1.63 * draw + 0.89 * strike,
            (0, 1) => 1.20 * strike,
            (0, 4) => 1.45 * strike,
            (2, 4) => 0.33 * strike,
            (2, 1) => 1.24 * gather_heal + 0.49 * send_heal,
            (2, 3) => 0.87 * ward,
            (1, 4) if p.fire => -0.16 * strike,
            (1, 4) => 1.43 * strike,
            (0, 2) => 0.30 * swing,
            (_, 2) => 1.08 * strike,
            (_, 3) => -0.56 * strike,
            _ => 0.44 * draw + 0.98 * strike,
        };
        q[8] = y(0.17 - 0.38 * draw)
            * x(0.04 - arm_swing * 0.46 - raised + 0.23 * air + 0.12 * arc + 0.24 * rush_pose)
            * z(1.22 - 0.036 * bob - 0.09 * run - 0.16 * draw - spread);
        q[9] = y((0.57 + 0.16 * run - 0.11 * elbow + 0.52 * draw - 0.31 * strike).max(0.12));
        // The weapon hand carries weight and swings less than the free arm.
        let blend = run * (1. - swing) * (1. - rush_pose);
        let left = x(clip[5] * 0.84 - 0.35) * z(-1.35);
        let right = x(clip[11] * 0.54 - 0.25) * z(1.28);
        q[3] = q[3].slerp(left, blend);
        q[4] = q[4].slerp(y(-clip[6] * 0.83), blend);
        q[8] = q[8].slerp(right, blend);
        q[9] = q[9].slerp(y(clip[12] * 0.52), blend);
        // Windup, release and recovery use the same direction at their
        // shared boundary, including a cast interrupted before release.
        let slash = if basic {
            ramp((attack - 0.25) / 0.39)
        } else if releasing {
            ramp((attack - 0.03) / 0.29)
        } else {
            0.
        };
        let rest = if warrior {
            vec3(-0.56, 0.64, 0.50)
        } else {
            vec3(-0.115, 0.99, 0.025)
        };
        let target = match (p.class, p.ability) {
            (1 | 2, 5) => vec3(
                -0.76 + 1.51 * slash,
                0.87 - 1.04 * slash,
                0.12 + 0.99 * (slash * PI).sin(),
            ),
            (0, 0 | 5) => vec3(
                -0.94 + 1.80 * slash,
                0.68 - slash * 1.09,
                0.64 + (slash * PI).sin() * 0.32,
            ),
            (0, 1) => vec3(-0.04, 0.10, 1.),
            (0, 2) => vec3(-0.96, 0.03, 0.20),
            (0, 3) => vec3(-0.08, 0.93, 0.15),
            (0, 4) => vec3(-0.47, 0.88, -0.32),
            (1, 4) if p.fire => vec3(-0.39, 0.72, -0.62),
            (1, 4) => vec3(-0.22, 0.31, 0.93),
            (2, 4) => vec3(-0.52, 0.80, -0.19),
            (1, 2) => vec3(-0.46, -0.53, 0.73),
            (1, 3) => vec3(-0.68, 0.44, -0.38),
            (2, 1) => vec3(-0.28, 1. - 0.38 * slash, 0.08 + 0.63 * slash),
            (2, 2) => vec3(-0.35, 0.97, 0.16),
            (2, 3) => vec3(-0.97, 0.15, 0.35),
            _ => vec3(-0.30, 0.94 - 0.72 * slash, 0.16 + 0.80 * slash),
        };
        let carry = vec3(
            -lag * 0.45 + 0.08 * arc,
            0.042 * bob + 0.056 * elbow,
            0.18 * speed + 0.06 * gather - 0.08 * elbow,
        ) * (1. - strike);
        let mut weapon = (rest.lerp(target, swing) + carry).normalize_or(Vec3::Y);
        if let (Some(start), Some(from)) = (dynamics.blend_start, dynamics.recovery) {
            let t = ramp((p.time - start) / 0.115);
            for (joint, old) in q.iter_mut().zip(from.joints) {
                *joint = old.slerp(*joint, t);
            }
            offset = from.offset.lerp(offset, t);
            weapon = from.weapon.lerp(weapon, t).normalize_or(weapon);
        } else if releasing {
            SECONDARY.with(|s| {
                s.borrow_mut()[p.slot.min(30)].recovery = Some(Stance {
                    joints: q,
                    offset,
                    weapon,
                })
            });
        }
        let blade = yaw * weapon;
        let mut bone = [Affine3A::IDENTITY; BONES];
        for i in 0..BONES {
            let pivot = rig.pivot[i];
            let relative = Affine3A::from_rotation_translation(q[i], pivot - q[i] * pivot);
            let base = if i == 0 {
                Affine3A::from_rotation_translation(yaw, p.position + yaw * offset)
            } else {
                bone[PARENT[i]]
            };
            bone[i] = base * relative;
        }
        // Rotate around the wrist until the handle lies through the curled
        // fingers. The blade can swing independently of the forearm twist.
        let local_axis = bone[9].inverse().transform_vector3(blade).normalize();
        let wrist = rig.pivot[14];
        let aim = Quat::from_rotation_arc(Vec3::Z, local_axis);
        bone[14] = bone[9] * Affine3A::from_rotation_translation(aim, wrist - aim * wrist);
        let hand = bone[14]
            .transform_point3(wrist + vec3(if p.female { -0.061 } else { -0.068 }, -0.024, 0.008));
        let phase = (p.time + 0.74 * p.slot as f32).rem_euclid(3.69);
        let blink = ramp((phase - 3.43) / 0.08) * (1. - ramp((phase - 3.53) / 0.145));
        let joint = |i: usize| bone[i].transform_point3(rig.pivot[i]);
        let body = [
            Capsule::new(joint(0), joint(2) - Vec3::Y * 0.12, 0.158),
            Capsule::new(joint(5), joint(6), 0.127),
            Capsule::new(joint(10), joint(11), 0.127),
            Capsule::new(joint(6), joint(7), 0.088),
            Capsule::new(joint(11), joint(12), 0.088),
            Capsule::new(joint(3), joint(4), 0.096),
            Capsule::new(joint(8), joint(9), 0.096),
        ];
        let local = bone[2].inverse();
        let head_capsules = body.map(|c| {
            Capsule::new(
                local.transform_point3(c.a),
                local.transform_point3(c.a + c.axis),
                c.radius + 0.028,
            )
        });
        // Long locks collide with the moving mantle as well as the
        // shoulders. Approximate each cape seam by a swept capsule.
        let mut head_space = [head_capsules[0]; 11];
        head_space[..7].copy_from_slice(&head_capsules);
        for (i, panel) in dynamics.cape.iter().enumerate() {
            let at = |q| local.transform_point3(bone[1].transform_point3(rig.pivot[2] + q));
            let span = i as f32 - 1.;
            let anchor = vec3(0.14 * span, -0.114, -0.105);
            let bend = (0.48 + panel.sample(0.48).z * 0.62).clamp(0.21, 1.1);
            let tip = anchor
                + vec3(
                    span * 0.112 + panel.sample(0.64).x * 0.22,
                    -bend.cos(),
                    -bend.sin(),
                ) * 0.52;
            head_space[7 + i] = Capsule::new(at(anchor), at(tip), 0.082);
        }
        head_space[10] = Capsule::new(
            rig.pivot[2] + Vec3::Y * 0.035,
            rig.pivot[2] + Vec3::Y * 0.145,
            0.116,
        );
        Self {
            body,
            bone,
            hand,
            blade,
            blink,
            // Ragdolls damp the live flutter as the fabric settles.
            cloth: Vec3::ONE,
            panels: dynamics.cape,
            thighs: [5, 10].map(|i| {
                (
                    rig.pivot[i],
                    q[i] * (rig.pivot[i + 1] - rig.pivot[i]).normalize(),
                )
            }),
            yaw,
            head: rig.pivot[2].y,
            hem: vec3(
                rig.pivot[0].y,
                (0.079 + 0.024 * (2. * stride + 1.0).cos()) * run
                    + 0.089 * rush_pose
                    + 0.065 * air
                    + 0.052 * draw,
                0.032 * run,
            ),
            hair: std::array::from_fn(|i| {
                let curve = &rig.guides[i];
                if curve[0] == curve[LINKS] {
                    return [Affine3A::IDENTITY; LINKS + 1];
                }
                let outward = vec3(curve[LINKS].x, 0., curve[LINKS].z).normalize_or(-Vec3::Z);
                dynamics.hair[i].frames(
                    curve,
                    &head_space,
                    if i < TAILS { -Vec3::Z } else { outward },
                )
            }),
            breath: (0.0045 * bob + 0.003 * speed * (2. * p.stride - 0.53).cos()) * (1. - swing),
        }
    }

    pub fn cloth_contact(&self, p: Vec3, out: Vec3, weight: f32) -> Vec3 {
        let mut safe = p;
        let outward = self.yaw * out;
        for c in self.body {
            safe = c.push(safe, outward);
        }
        p.lerp(safe, ramp(weight) * self.cloth.x)
    }
    pub fn drape(&self, side: f32, depth: f32) -> Vec3 {
        let edge = if side < 0. { 0 } else { 2 };
        self.panels[1]
            .sample(depth)
            .lerp(self.panels[edge].sample(depth), side.abs().min(1.))
            * self.cloth
    }

    pub fn deform(&self, v: &Point) -> (Vec3, Vec3) {
        if v.lock != 0 && v.along > 0. {
            let guide = &self.hair[v.lock as usize - 1];
            let j = (v.along as usize).min(LINKS - 1);
            let t = v.along - j as f32;
            let p = guide[j]
                .transform_point3(v.position)
                .lerp(guide[j + 1].transform_point3(v.position), t);
            let n = guide[j]
                .transform_vector3(v.normal)
                .lerp(guide[j + 1].transform_vector3(v.normal), t);
            return (p, n.normalize_or(v.normal));
        }
        if v.kind == 8 {
            let mut p = v.position;
            let depth = (self.hem.x - p.y) / 0.31;
            let hem = ramp(depth);
            let side = (p.z * 5.).clamp(-1., 1.);
            let swing = self.drape(p.x * 3.5, depth);
            let delta = vec3(
                swing.x * 0.15,
                self.hem.y * 0.38 + swing.y * 0.07,
                side * self.hem.y - self.hem.z - swing.z * 0.08,
            );
            p += delta * hem;
            let slope = 6. * depth.max(0.) * (1. - depth).max(0.) / 0.31;
            let mut n = v.normal + Vec3::Y * (slope * v.normal.dot(delta));
            // The skirt spans both thighs. Move each panel outside the
            // nearer moving leg and let its normal follow the contact.
            let radial = vec3(v.position.x * 0.83, 0., v.position.z).normalize_or(Vec3::Z);
            let mut correction = Vec3::ZERO;
            let mut pressure = 0.;
            for (hip, axis) in self.thighs {
                let out = (radial - axis * axis.dot(radial)).normalize_or(radial);
                let gap = (p - hip).dot(out);
                let penetration =
                    (0.121 - gap).max(0.) * ramp((self.hem.x + 0.035 - v.position.y) / 0.082);
                if penetration > pressure {
                    correction = out;
                    pressure = penetration;
                }
            }
            if pressure > 0. {
                p += correction * pressure;
                n = n.lerp(correction, 0.69 * ramp(pressure / 0.078));
            }
            return (p, n.normalize_or(v.normal));
        }
        (self.surface(v.position + v.blink * self.blink), v.normal)
    }
    pub fn surface(&self, mut p: Vec3) -> Vec3 {
        if (p.y - (self.head - 0.21)).abs() < 0.17 && p.x.abs() < 0.15 && p.z > 0.03 {
            let w = ramp(1. - ((p.y - self.head + 0.21) / 0.17).abs()) * ramp((p.z - 0.03) / 0.10);
            p.y += self.breath * w;
            p.z += self.breath * w;
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::rig::RIGS;

    #[test]
    fn pinned_guides_keep_their_lengths_and_follow_both_lods() {
        for (index, rig) in RIGS.iter().enumerate() {
            let mut p = Pose {
                female: index == 0,
                slot: index,
                speed: 1.,
                velocity: Vec2::Y * 6.,
                ..Default::default()
            };
            for frame in 0..60 {
                p.time = frame as f32 / 60.;
                p.stride = 15.9 * p.time;
                p.yaw = 1.84 * p.time;
                let _ = Motion::new(&p, rig);
            }
            let m = Motion::new(&p, rig);
            let mut active = 0;
            for (i, guide) in rig.guides.iter().enumerate() {
                if guide[0] == guide[LINKS] {
                    continue;
                }
                active += 1;
                let frames = &m.hair[i];
                assert_eq!(frames[0], Affine3A::IDENTITY);
                for j in 0..LINKS {
                    let a = frames[j].transform_point3(guide[j]);
                    let b = frames[j + 1].transform_point3(guide[j + 1]);
                    assert!((a.distance(b) - guide[j].distance(guide[j + 1])).abs() < 0.00001);
                }
                for lod in &rig.body {
                    assert!(
                        lod.points
                            .iter()
                            .any(|v| v.lock as usize == i + 1 && v.along > 2.)
                    );
                }
            }
            assert_eq!(active, if p.female { 19 } else { 8 });
            for v in rig.body[0].points.iter().filter(|v| v.kind == 1) {
                let (point, normal) = m.deform(v);
                assert!(point.is_finite() && normal.is_normalized());
                if v.along == 0. {
                    assert_eq!(point, v.position);
                }
            }
        }
    }

    #[test]
    fn locks_lag_a_stop_then_settle_at_different_render_rates() {
        let rig = &RIGS[0];
        let mut results = Vec::new();
        for (slot, hz) in [30, 60, 120].into_iter().enumerate() {
            let mut p = Pose {
                female: true,
                slot,
                ..Default::default()
            };
            let tip = |m: &Motion, i: usize| {
                let rest = rig.guides[i][LINKS];
                m.hair[i][LINKS].transform_point3(rest) - rest
            };
            let mut trace = Vec::new();
            for frame in 0..=hz * 2 {
                p.time = frame as f32 / hz as f32;
                p.speed = if frame <= hz { 1. } else { 0. };
                p.velocity = Vec2::Y * (6. * p.speed);
                p.stride = p.time.min(1.) * 15.9;
                let m = Motion::new(&p, rig);
                if frame == hz {
                    assert!(tip(&m, 1).distance(tip(&m, 5)) > 0.032);
                    assert!(m.drape(-1., 1.).distance(m.drape(1., 1.)) > 0.02);
                }
                trace.push(tip(&m, 1).y);
            }
            assert!(trace[hz] > 0.1 && trace[hz + 1] > 0.09);
            assert!(trace[hz * 2].abs() < 0.05);
            results.push(trace[hz]);
        }
        assert!(results.windows(2).all(|w| (w[1] - w[0]).abs() < 0.04));
    }

    #[test]
    fn planted_feet_follow_the_local_riverbank() {
        for (i, rig) in RIGS.iter().enumerate() {
            let mode = crate::sim::Mode::Flags;
            for j in 0..8 {
                let p = Pose {
                    terrain: Some(mode),
                    position: vec3(6., crate::world::ground(mode, Vec2::X * 6.), 0.),
                    slot: i,
                    time: 100. + j as f32,
                    yaw: j as f32 * 0.78,
                    ..Default::default()
                };
                let m = Motion::new(&p, rig);
                for foot in [7, 12] {
                    let a = m.bone[foot].transform_point3(rig.pivot[foot]);
                    let floor = crate::world::ground(mode, Vec2::new(a.x, a.z));
                    assert!((a.y - rig.pivot[foot].y - floor).abs() < 0.016);
                    let up = m.bone[foot].transform_vector3(Vec3::Y);
                    assert!(up.x < -0.09 && up.y > 0.8, "{up:?}");
                }
            }
        }
    }
    #[test]
    fn ground_contact_cancels_forward_travel() {
        for (i, rig) in RIGS.iter().enumerate() {
            for step in 0..=8 {
                let stride = 0.42 + 0.1 * step as f32;
                let pose = Pose {
                    female: i == 0,
                    slot: i,
                    speed: 1.,
                    velocity: Vec2::Y * 6.,
                    stride,
                    position: Vec3::Z * (stride / 1.92),
                    time: stride / 11.52,
                    ..Default::default()
                };
                let m = Motion::new(&pose, rig);
                let ankle = m.bone[7].transform_point3(rig.pivot[7]);
                assert!((ankle.z - 0.355).abs() < 0.012);
                assert!((ankle.y - rig.pivot[7].y).abs() < 0.015);
            }
        }
    }

    #[test]
    fn interrupted_and_completed_spells_keep_continuous_hand_positions() {
        let rig = &RIGS[0];
        for (slot, progress) in [0.32, 0.62, 1.].into_iter().enumerate() {
            let mut pose = Pose {
                female: true,
                slot,
                class: 1,
                charge: Some(progress),
                ..Default::default()
            };
            let before = Motion::new(&pose, rig);
            pose.time = 1. / 120.;
            pose.charge = None;
            pose.cast = if progress == 1. { 1. } else { 0. };
            let after = Motion::new(&pose, rig);
            let palm = |m: &Motion| m.bone[13].transform_point3(rig.pivot[13]);
            assert!(palm(&before).distance(palm(&after)) < 0.02);
            assert!(before.hand.distance(after.hand) < 0.02);
        }
    }

    #[test]
    fn basic_sweeps_clear_the_shoulder_and_recover_for_each_rig() {
        for (index, rig) in RIGS.iter().enumerate() {
            for class in 0..=2 {
                let mut pose = Pose {
                    female: index == 0,
                    slot: 14 + index * 3 + class as usize,
                    class,
                    ability: 5,
                    ..Default::default()
                };
                let mut last = Motion::new(&pose, rig);
                let rest = last.blade;
                let mut travel = 0f32;
                for frame in 1..=80 {
                    pose.time = frame as f32 / 120.;
                    pose.cast = (1. - pose.time / 0.62).max(0.);
                    let m = Motion::new(&pose, rig);
                    assert!(
                        m.hand.distance(last.hand) < 0.15 && m.blade.distance(last.blade) < 0.40,
                        "rig {index} class {class} frame {frame}"
                    );
                    travel = travel.max(m.blade.distance(rest));
                    last = m;
                }
                assert!(travel > 0.5 && last.blade.distance(rest) < 0.15);
            }
        }
    }

    #[test]
    fn chaining_a_lance_blends_out_of_the_bolt_release() {
        let rig = &RIGS[0];
        let mut pose = Pose {
            female: true,
            slot: 5,
            class: 1,
            cast: 0.68,
            ..Default::default()
        };
        let before = Motion::new(&pose, rig);
        pose.time = 1. / 120.;
        pose.ability = 1;
        pose.charge = Some(0.);
        pose.cast -= pose.time / 0.48;
        let after = Motion::new(&pose, rig);
        assert!(before.hand.distance(after.hand) < 0.02);
        assert!(before.blade.distance(after.blade) < 0.03);
        pose.time = 0.2;
        pose.charge = Some(1.);
        let drawn = Motion::new(&pose, rig);
        assert!(before.blade.distance(drawn.blade) > 0.5);
    }

    #[test]
    fn half_turns_are_bounded_and_wrap_across_pi() {
        for (slot, hz) in [30, 60, 120].into_iter().enumerate() {
            let mut p = Pose {
                slot: 21 + slot,
                time: 20.,
                ..Default::default()
            };
            let mut last = Motion::new(&p, &RIGS[0]).yaw;
            p.yaw = PI - 0.02;
            for frame in 1..=hz / 2 {
                p.time = 20. + frame as f32 / hz as f32;
                let next = Motion::new(&p, &RIGS[0]).yaw;
                assert!(next.angle_between(last) < 17.1 / hz as f32);
                last = next;
            }
            assert!(last.angle_between(Quat::from_rotation_y(p.yaw)) < 0.01);
            p.yaw = -PI + 0.02;
            p.time += 1. / hz as f32;
            assert!(Motion::new(&p, &RIGS[0]).yaw.angle_between(last) < 0.04);
        }
    }
    #[test]
    fn healing_and_landing_keep_staff_and_body_continuous() {
        for (i, rig) in RIGS.iter().enumerate() {
            for ability in [1, 4] {
                let mut pose = Pose {
                    class: 2,
                    ability,
                    slot: 24 + i * 2 + usize::from(ability == 4),
                    ..Default::default()
                };
                let mut last = Motion::new(&pose, rig);
                for frame in 0..=180 {
                    let t = frame as f32 / 120.;
                    pose.time = t;
                    if ability == 1 && t < 0.90 {
                        pose.charge = Some(t / 0.90);
                    } else {
                        let elapsed = if ability == 1 { t - 0.90 } else { t };
                        pose.charge = None;
                        pose.cast = (1. - elapsed / 0.48).max(0.);
                        if ability == 4 {
                            pose.rush_pose = (1. - elapsed / 0.30).max(0.);
                            pose.jump = 1.92 * pose.rush_pose * (1. - pose.rush_pose);
                            pose.position.y = pose.jump;
                        }
                    }
                    let next = Motion::new(&pose, rig);
                    assert!(
                        next.hand.distance(last.hand) < 0.16,
                        "frame {frame}, ability {ability}"
                    );
                    assert!(next.blade.is_normalized());
                    last = next;
                }
            }
        }
    }
}

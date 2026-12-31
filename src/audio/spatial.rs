//! Stereo propagation for world sources only. World coordinates are metres.
use super::*;
use glam::{Vec2, vec2};
use medieval_heroes::world;

const SPEED: f32 = 343.0;

#[derive(Clone, Copy)]
pub(super) struct Ears<'a> {
    pub g: &'a Game,
    pub pos: Vec2,
    right: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Path {
    pub level: Vec2,
    pub delay: Vec2,
    pub cutoff: Vec2,
    pub pitch: f32,
}
impl Path {
    pub const CENTER: Self = Self {
        level: Vec2::ONE,
        delay: Vec2::ZERO,
        cutoff: Vec2::ONE,
        pitch: 1.,
    };
    pub fn strength(self) -> f32 {
        self.level.max_element()
    }
}

impl<'a> Ears<'a> {
    pub fn new(g: &'a Game, yaw: f32) -> Self {
        Self {
            g,
            pos: g.heroes[0].pos,
            right: vec2(-yaw.cos(), yaw.sin()),
        }
    }

    pub fn direct(self, at: Vec2, velocity: Vec2) -> Path {
        let delta = at - self.pos;
        let range = delta.length();
        let dir = delta.normalize_or_zero();
        let blocked = !self.g.line_of_sight(self.pos, at)
            || (range > 8. && {
                let a = world::ground(self.g.mode, self.pos) + 1.55;
                let b = world::ground(self.g.mode, at) + 1.;
                (1..8).any(|i| {
                    let t = i as f32 / 8.;
                    world::ground(self.g.mode, self.pos + delta * t) > a + (b - a) * t
                })
            });
        let mut p = self.path(dir, range, blocked);
        // Positive source velocity points away from the listener.
        p.pitch = ((SPEED + self.g.heroes[0].vel.dot(dir)) / (SPEED + velocity.dot(dir)))
            .clamp(0.78, 1.28);
        p
    }
    fn path(self, dir: Vec2, distance: f32, blocked: bool) -> Path {
        let side = dir.dot(self.right).clamp(-1., 1.);
        let far_ear = vec2(side.max(0.), (-side).max(0.));
        let pan = vec2(1. - side * 0.85, 1. + side * 0.85);
        let gain = (5.5 / distance.max(5.5)) * ((60. - distance) / 12.).clamp(0., 1.);
        let rolloff = if blocked {
            0.18
        } else {
            0.995 / (1. + distance * 0.023)
        };
        Path {
            level: vec2(pan.x.sqrt(), pan.y.sqrt()) * gain * if blocked { 0.43 } else { 1. },
            delay: (Vec2::splat(distance) + far_ear * 0.19) * (RATE / SPEED),
            cutoff: Vec2::splat(rolloff) / (Vec2::ONE + far_ear * 1.35),
            pitch: 1.,
        }
    }
    /// One quiet early reflection off a nearby large stone surface. Use the
    /// excess path length for timing and the last leg for arrival direction.
    pub fn echo(self, at: Vec2) -> Option<Path> {
        let direct = at.distance(self.pos);
        let mut nearest = 39.;
        let mut bounce = None;
        for &(x, z, r) in world::obstacles(self.g.mode).iter().skip(12) {
            if r < 0.7 {
                continue;
            }
            let p = vec2(x, z);
            let length = at.distance(p) + p.distance(self.pos);
            if length > direct + 2. && length < nearest {
                nearest = length;
                bounce = Some(p);
            }
        }
        bounce.map(|p| {
            let mut echo = self.path((p - self.pos).normalize_or_zero(), nearest, false);
            echo.level *= 0.21;
            echo.cutoff *= 0.45;
            echo
        })
    }
    pub fn bank(self) -> Vec2 {
        let p = self.pos;
        let point = match self.g.mode {
            Mode::Flags => vec2(4.4 * (p.y * 0.137).sin(), p.y),
            Mode::Bases => p.signum() * vec2(21., 13.),
        };
        let delta = point - p;
        let pan = (delta.dot(self.right) * 0.2).clamp(-0.7, 0.7);
        vec2(1. - pan, 1. + pan) * ((17. - delta.length()) / 12.).clamp(0., 1.)
    }
}

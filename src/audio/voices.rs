use super::*;
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

/// A short transient. Travel time is fixed at emission, while level and
/// direction can follow the listener during long tails.
pub(super) struct Voice {
    clip: Clip,
    pub position: Option<Vec2>,
    rate: f32,
    time: f32,
    offset: Vec2,
    pub target: Path,
    volume: f32,
    level: Vec2,
    filter: Vec2,
    pub objective: bool,
    pub local_flag: Option<bool>,
    pub fade: bool,
}
impl Voice {
    pub fn new(clip: Clip, volume: f32, rate: f32, delay: f32, path: Path) -> Self {
        Self {
            clip,
            position: None,
            rate: rate * path.pitch,
            time: -delay * RATE,
            offset: path.delay,
            target: path,
            volume,
            level: path.level,
            filter: Vec2::ZERO,
            objective: false,
            local_flag: None,
            fade: false,
        }
    }
    pub fn importance(&self) -> f32 {
        self.volume * self.target.strength() / (1. + self.time.max(0.) / 6000.)
    }
    pub fn render(&mut self, out: &mut [Vec2]) -> bool {
        let inc = (self.target.level - self.level) / out.len() as f32;
        for frame in out {
            self.level += inc;
            let t = (Vec2::splat(self.time) - self.offset) * self.rate;
            let l = sample(self.clip, t.x);
            let r = if t.x == t.y {
                l
            } else {
                sample(self.clip, t.y)
            };
            self.filter += self.target.cutoff * (vec2(l, r) - self.filter);
            *frame += self.filter * self.level * self.volume;
            self.time += 1.;
            if self.fade {
                self.volume *= 0.995;
            }
        }
        self.volume > 0.001
            && (self.time - self.offset.max_element()) * self.rate < (self.clip.len() / 2) as f32
    }
}

/// Each sustained source has a stable key across render and simulation ticks.
#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Source {
    Cast(usize),
    Flight(usize, Fx),
    Fire(usize),
}

pub(super) struct Sustain {
    pub source: Source,
    pub active: bool,
    path: Path,
    energy: Vec2,
    filter: Vec2,
    phase: f32,
    hz: f32,
    volume: f32,
    rough: bool,
    noise: f32,
    random: u32,
    delay: f32,
}
impl Sustain {
    pub fn new(source: Source, path: Path, seed: u32) -> Self {
        Self {
            source,
            active: true,
            path,
            energy: Vec2::ZERO,
            filter: Vec2::ZERO,
            phase: 0.,
            hz: 0.,
            volume: 0.,
            rough: false,
            noise: 0.,
            random: seed,
            delay: path.delay.min_element(),
        }
    }
    pub fn set(&mut self, path: Path, hz: f32, volume: f32, rough: bool) {
        self.active = true;
        self.path = path;
        self.hz = hz * path.pitch;
        self.volume = volume;
        self.rough = rough;
    }
    pub fn render(&mut self, out: &mut [Vec2]) -> bool {
        let target = if self.active {
            self.volume * self.path.level
        } else {
            Vec2::ZERO
        };
        let rate = TAU * self.hz / RATE;
        for frame in out {
            if self.delay > 0. {
                self.delay -= 1.;
                continue;
            }
            self.energy += (target - self.energy) * 0.004;
            self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
            let white = self.random as i32 as f32 / i32::MAX as f32;
            self.noise += 0.064 * (white - self.noise);
            self.phase = (self.phase + rate) % TAU;
            let x = if self.rough {
                3.8 * self.noise + white * 0.24 + self.phase.sin() * 0.19
            } else {
                self.phase.sin() * 0.39 + (self.phase * 3.).sin() * 0.095 + 2.2 * self.noise
            };
            self.filter += self.path.cutoff * (Vec2::splat(x) - self.filter);
            *frame += self.energy * self.filter;
        }
        self.active || self.energy.max_element() > 0.0001
    }
}

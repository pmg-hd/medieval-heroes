//! Terrain and scenery shared by the simulation, camera and arena renderer.
//!
//! Both maps are invariant under a half turn in the XZ plane. Small decorative
//! details use their own seeded random streams so quality never affects routes.

use crate::mesh::{Mesh, rgb};
use crate::sim::{Game, Mode};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

mod architecture;
mod atmosphere;
mod flora;
pub mod keep;
mod memorial;
mod terrain;
#[cfg(test)]
mod tests;

pub const WATER: f32 = 0.0;

/// Collision trunks, outcrops, columns and memorials. Each tuple is (x, z, radius).
pub fn obstacles(mode: Mode) -> &'static [(f32, f32, f32)] {
    use std::sync::LazyLock;
    type Geometry = LazyLock<Vec<(f32, f32, f32)>>;
    static VALE: Geometry = LazyLock::new(|| memorial::boundaries(Mode::Flags));
    static GARDENS: Geometry = LazyLock::new(|| memorial::boundaries(Mode::Bases));
    match mode {
        Mode::Flags => &VALE,
        Mode::Bases => &GARDENS,
    }
}

fn field(mode: Mode) -> &'static [(f32, f32, f32)] {
    match mode {
        Mode::Flags => &[
            (-44., -21., 0.67),
            (44., 21., 0.67),
            (-39., 23., 0.60),
            (39., -23., 0.60),
            (-29., -7., 0.62),
            (29., 7., 0.62),
            (-19., 32., 0.70),
            (19., -32., 0.70),
            (-14., -12., 0.50),
            (14., 12., 0.50),
            (-17., -32., 0.65),
            (17., 32., 0.65),
            (-32., 9., 1.28),
            (32., -9., 1.28),
            (-13., 8., 0.94),
            (13., -8., 0.94),
            (-49., 23.5, 0.88),
            (49., -23.5, 0.88),
            (-51., 10., 0.88),
            (51., -10., 0.88),
        ],
        Mode::Bases => &[
            (-48., -22., 0.75),
            (48., 22., 0.75),
            (-42., 18., 0.67),
            (42., -18., 0.67),
            (-29., -29., 0.62),
            (29., 29., 0.62),
            (-12., -12., 0.59),
            (12., 12., 0.59),
            (-31., 8., 0.61),
            (31., -8., 0.61),
            (-17., 32., 0.66),
            (17., -32., 0.66),
            (-34., -16., 1.33),
            (34., 16., 1.33),
            (-9., 9., 1.05),
            (9., -9., 1.05),
            (-12., 24., 0.83),
            (12., -24., 0.83),
            (-43., -8., 0.83),
            (43., 8., 0.83),
        ],
    }
}

fn fade(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Ground level, including the bed of any ford. Maximum playable depth is 25 cm.
pub fn ground(mode: Mode, pos: Vec2) -> f32 {
    let h = terrain_height(mode, pos);
    if pos.x.abs() > 43. && (pos.y.abs() - 13.).abs() < 9. {
        let center = memorial::center(pos);
        let d = pos.distance(center);
        if d < 8.8 {
            let level = terrain_height(mode, center);
            return level + (h - level) * fade(3.8, 8.8, d);
        }
    }
    h
}

fn terrain_height(mode: Mode, pos: Vec2) -> f32 {
    let (x, z) = (pos.x, pos.y);
    let ripple = 0.21 * (x * 0.27).sin() * (z * 0.26).sin() + 0.09 * (x * 0.47 + z * 0.21).cos();
    match mode {
        Mode::Flags => {
            let river = (x - 4.4 * (z * 0.137).sin()).abs();
            let bank = fade(1.5, 10.5, river);
            let upland = fade(10., 47., x.abs());
            let meadows = fade(2., 15., z.abs());
            let ridges = (x * 0.16 + z * 0.12).cos() * 0.65 + (z * 0.27).cos() * 0.33;
            let h = -0.23
                + 0.13 * (z * 0.18).cos().powi(8)
                + bank * (1.13 + upland * 1.45 + meadows * (1.0 + ridges) + ripple);
            h + (2.7 - h) * fade(40., 55., x.abs())
        }
        Mode::Bases => {
            let lakes = (vec2(x.abs(), z.abs()) - vec2(21., 13.)) * vec2(1.12, 0.84);
            let bank = fade(2.4, 12.5, lakes.length() + ripple * 2.);
            let hill = 1.5 * (1. - fade(3., 17., pos.length()));
            let heights = 0.97 * fade(15., 28., z.abs()) + 1.1 * fade(28., 50., x.abs());
            -0.25 + bank * (1.23 + hill + heights + ripple + 0.37 * (x * 0.14 - z * 0.18).cos())
        }
    }
}

struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    fn disk(&mut self, radius: f32) -> Vec2 {
        Vec2::from_angle(TAU * self.unit()) * (radius * self.unit().sqrt())
    }
}

fn horizontal(p: Vec2) -> Vec3 {
    vec3(p.x, 0., p.y)
}

fn radial(theta: f32) -> Vec3 {
    horizontal(Vec2::from_angle(theta))
}

struct Arena {
    mode: Mode,
    level: u8,
    mesh: Mesh,
}

impl Arena {
    fn at(&self, p: Vec2) -> Vec3 {
        horizontal(p) + Vec3::Y * ground(self.mode, p)
    }

    fn autumn(&self) -> bool {
        self.mode == Mode::Bases
    }
}

/// Construct immutable geometry once per map and quality change.
pub fn build(mode: Mode, quality: u8) -> Mesh {
    // Reserve the working set up front. Geometric growth otherwise copies the
    // whole arena when the last patch of grass crosses a capacity threshold.
    let level = quality.min(2);
    let (vertices, indices) = [
        (580_000, 1_180_000),
        (1_310_000, 2_440_000),
        (2_280_000, 4_100_000),
    ][level as usize];
    let mut arena = Arena {
        mode,
        level,
        mesh: Mesh {
            vertices: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(indices),
        },
    };
    arena.land();
    arena.mountains();
    arena.skyline();
    arena.exterior();
    arena.groves();
    arena.meadow();
    arena.memorials();
    arena.landmarks();
    arena.mesh
}

/// Append the moving parts of both arenas to the renderer's transient batch.
pub fn animate(mesh: &mut Mesh, game: &Game, eye: Vec3, time: f32) {
    memorial::ceremony(mesh, game, eye, time);
    atmosphere::animate(mesh, game, eye, time);
}

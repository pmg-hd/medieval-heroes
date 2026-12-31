//! Shared runtime skinning for the battlefield and the hero preview.
mod equipment;
mod motion;
mod ragdoll;
mod rig;

use crate::mesh::{Mesh, rgb};
use glam::{Vec2, Vec3};
use motion::Motion;
pub use ragdoll::draw_fallen;
use rig::{Part, RIGS};

pub const SKIN: [u32; 5] = [0xffe7d6, 0xf1be95, 0xd69168, 0xa96447, 0x703e37];
pub const EYES: [u32; 5] = [0x28cbb6, 0x418bea, 0xe8a139, 0xad6fdb, 0x9d4939];

#[derive(Default, Copy, Clone)]
pub struct Pose {
    pub position: Vec3,
    pub terrain: Option<crate::sim::Mode>,
    pub yaw: f32,
    pub time: f32,
    pub stride: f32,
    pub speed: f32,
    pub cast: f32,
    /// Windup normalized to 0..1. Release follows on the separate cast clock.
    pub charge: Option<f32>,
    pub fire: bool,
    pub hit: f32,
    pub rush_pose: f32,
    /// Ground clearance of the jumping character, already included in position.
    pub jump: f32,
    /// Most recently triggered ability, including class movement.
    pub ability: usize,
    pub class: u8,
    pub female: bool,
    pub skin: u8,
    pub eyes: u8,
    pub team: u8,
    pub detail: bool,
    /// Participant index 0 through 29, or 30 for the dressing room.
    pub slot: usize,
    /// World-space horizontal velocity in metres per second.
    pub velocity: Vec2,
}

struct Palette {
    tints: [f32; 9],
    team: Vec3,
    cloth: Vec3,
    glow: Vec3,
    plate: Vec3,
}
impl Palette {
    fn new(p: &Pose) -> Self {
        let school = match p.class {
            0 => 0,
            1 if p.fire => 3,
            1 => 1,
            _ => 2,
        };
        let mut tints = [0.; 9];
        tints[4] = p.skin.min(4) as f32;
        tints[5] = p.eyes.min(4) as f32;
        tints[1] = (school + if p.female { 0 } else { 4 }) as f32;
        tints[7] = school as f32;
        tints[8] = school as f32;
        Self {
            tints,
            team: rgb(if p.team == 0 { 0x129dc9 } else { 0xdd4142 }),
            cloth: rgb(match p.class {
                0 => 0x233969,
                1 if p.fire => 0x932437,
                1 => 0x233a86,
                _ => 0xeef2ff,
            }),
            glow: rgb(match p.class {
                0 => 0x64edff,
                1 if p.fire => 0xff9c24,
                1 => 0x63edff,
                _ => 0xffef8e,
            }),
            plate: rgb(match p.class {
                0 => 0xa8c7ed,
                1 if p.fire => 0xe76b4d,
                1 => 0xb9ddfd,
                _ => 0xfff2ce,
            }),
        }
    }
    fn shade(&self, kind: u8, base: Vec3) -> (Vec3, f32) {
        let material = match kind {
            1 => 14.,
            5 => 13.,
            7 | 8 => 15.,
            _ => 12.,
        };
        let tone = match kind {
            0 => 5.,
            2 => 7.,
            6 => 6.,
            _ => self.tints[kind as usize],
        };
        (base.with_z(tone / 8.), material)
    }
}

fn skin(mesh: &mut Mesh, part: &Part, m: &Motion, palette: &Palette) {
    let start = mesh.vertices.len() as u32;
    mesh.vertices.reserve(part.points.len());
    for v in &part.points {
        let (local, n) = m.deform(v);
        let first = m.bone[v.joint[0] as usize];
        let mut xyz = first.transform_point3(local);
        let mut normal = first.transform_vector3(n);
        if v.weight[0] < 1. {
            xyz *= v.weight[0];
            normal *= v.weight[0];
            for j in 1..4 {
                let weight = v.weight[j];
                if weight > 0. {
                    let bone = m.bone[v.joint[j] as usize];
                    xyz += bone.transform_point3(local) * weight;
                    normal += bone.transform_vector3(n) * weight;
                }
            }
            normal = normal.normalize_or(Vec3::Y);
        }
        let (color, material) = palette.shade(v.kind, v.color);
        mesh.vertex(xyz, normal, color, material);
    }
    mesh.indices
        .extend(part.indices.iter().map(|i| start + u32::from(*i)));
}

/// World-space anchors from this exact skinning pass, including turn blending.
#[derive(Clone, Copy)]
pub struct CastAnchors {
    pub palm: Vec3,
    pub tip: Vec3,
}

/// Append the current animated pose, with separate geometry budgets for the
/// local player and distant allies and enemies.
pub fn draw(mesh: &mut Mesh, p: &Pose) -> CastAnchors {
    let rig = &RIGS[usize::from(!p.female)];
    let motion = Motion::new(p, rig);
    let palette = Palette::new(p);
    let lod = usize::from(!p.detail);
    skin(mesh, &rig.body[lod], &motion, &palette);
    equipment::draw(mesh, p, rig, &motion, &palette);
    CastAnchors {
        palm: motion.bone[13].transform_point3(rig.pivot[13])
            + motion.yaw * Vec3::new(0.04, 0.085, 0.145),
        tip: motion.hand + motion.blade * 0.884,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_loadouts_have_valid_lods_and_materials() {
        let mut mesh = Mesh::default();
        for female in [true, false] {
            for class in 0..=2 {
                for detail in [true, false] {
                    mesh.clear();
                    let pose = Pose {
                        female,
                        class,
                        detail,
                        cast: 0.55,
                        speed: 0.8,
                        hit: 0.24,
                        rush_pose: 0.26,
                        time: 3.52,
                        stride: 0.85,
                        eyes: 4,
                        skin: 4,
                        ..Default::default()
                    };
                    draw(&mut mesh, &pose);
                    let count = mesh.vertices.len();
                    assert!((3000..if detail { 50000 } else { 9500 }).contains(&count));
                    assert!(mesh.indices.len().is_multiple_of(3));
                    assert!(mesh.indices.iter().all(|&i| (i as usize) < count));
                    assert!(mesh.vertices.iter().all(|v| {
                        let p = Vec3::from_array(v.position);
                        let n = Vec3::from_array(v.normal);
                        let c = Vec3::from_array(v.color);
                        p.is_finite()
                            && p.length() < 3.
                            && n.is_normalized()
                            && c.is_finite()
                            && c.min_element() >= 0.
                            && c.max_element() <= 1.001
                    }));
                }
            }
        }
    }

    #[test]
    fn combat_and_landing_do_not_destabilize_hair_or_joints() {
        let mut mesh = Mesh::default();
        for class in 0..=2 {
            for ability in 0..=3 {
                for i in 0..=16 {
                    let phase = i as f32 / 16.;
                    let jump = (phase * std::f32::consts::PI).sin();
                    let pose = Pose {
                        female: true,
                        class,
                        ability,
                        cast: 1. - phase,
                        jump,
                        speed: 1.,
                        stride: phase * 7.,
                        velocity: Vec2::new(4., -4.),
                        time: phase * 0.48,
                        yaw: phase * 7.,
                        slot: 1,
                        ..Default::default()
                    };
                    mesh.clear();
                    draw(&mut mesh, &pose);
                    assert!(
                        mesh.vertices
                            .iter()
                            .all(|v| Vec3::from_array(v.position).length() < 3.)
                    );
                }
            }
        }
    }
}

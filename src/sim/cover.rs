//! Horizontal combat traces use the visible solid core at chest height.
//! Walking colliders include broad bases and root flares that would block
//! clear shots around the edges. Grass and foliage never block casts.
use super::*;
use std::sync::LazyLock;

struct Cover {
    center: Vec2,
    radius: f32,
}

fn solids(mode: Mode) -> Vec<Cover> {
    obstacles(mode)
        .iter()
        .enumerate()
        .filter_map(|(i, &(x, z, radius))| {
            // The field order mirrors world::flora::groves. The memorial entries
            // follow world::memorial::boundaries, with twelve colliders per team.
            let fraction = match i {
                0..12 if radius >= 0.64 => 0.46,  // substantial trunks
                12..16 if radius >= 1.28 => 0.46, // tall crags
                16..20 => 0.48,                   // stone lantern columns
                20.. if i < crate::world::field(mode).len() => 0.46,
                20.. => match (i - crate::world::field(mode).len()) % 12 {
                    0 | 2 => 0.64,    // gate posts
                    1 | 3 => 0.57,    // memorial arch supports
                    _ => return None, // low stones, altar and cypresses
                },
                _ => return None,
            };
            Some(Cover {
                center: Vec2::new(x, z),
                radius: radius * fraction,
            })
        })
        .collect()
}

/// Return the first contact on the finite segment. Using the swept segment
/// also catches a fast projectile grazing a column between simulation ticks.
pub(super) fn obstruction(mode: Mode, from: Vec2, to: Vec2) -> Option<Vec2> {
    static VALE: LazyLock<Vec<Cover>> = LazyLock::new(|| solids(Mode::Flags));
    static GARDENS: LazyLock<Vec<Cover>> = LazyLock::new(|| solids(Mode::Bases));
    let cover = match mode {
        Mode::Flags => &VALE,
        Mode::Bases => &GARDENS,
    };
    let segment = to - from;
    let length = segment.length();
    if length <= f32::EPSILON {
        return None;
    }
    let direction = segment / length;
    let mut nearest = if mode == Mode::Flags {
        crate::world::keep::trace(from, to).map(|p| from.distance(p))
    } else {
        None
    };
    for solid in cover.iter() {
        let relative = solid.center - from;
        let along = relative.dot(direction);
        if along < -solid.radius || along > nearest.unwrap_or(length) + solid.radius {
            continue;
        }
        let across = relative.perp_dot(direction);
        let chord_squared = solid.radius * solid.radius - across * across;
        if chord_squared <= 0.0 {
            continue;
        }
        let half = chord_squared.sqrt();
        let entry = (along - half).max(0.0);
        if along + half >= 0.0 && entry <= nearest.unwrap_or(length) {
            nearest = Some(entry);
        }
    }
    nearest.map(|distance| from + direction * distance)
}

impl Game {
    /// The same test drives targeting, windups, AI choices and projectile flight.
    pub fn line_of_sight(&self, from: Vec2, to: Vec2) -> bool {
        self.visible_from(from, crate::world::ground(self.mode, from) + 1.16, to)
    }
    pub fn visible_from(&self, from: Vec2, a: f32, to: Vec2) -> bool {
        if obstruction(self.mode, from, to).is_some() {
            return false;
        }
        let steps = (from.distance(to) / 2.5) as usize;
        if steps < 2 {
            return true;
        }
        let ground = |p| crate::world::ground(self.mode, p);
        let b = ground(to) + 1.16;
        (1..steps).all(|i| {
            let t = i as f32 / steps as f32;
            ground(from.lerp(to, t)) < a + (b - a) * t
        })
    }
}

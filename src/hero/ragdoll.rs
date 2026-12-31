//! Fixed-step, position-based physics for the existing skinned characters.
//! The scatter of a weapon or the fall of a sleeve must not depend on how
//! often a particular player is in the camera frustum.

use super::{
    Motion, Palette, Pose, RIGS, equipment,
    rig::{BONES, PARENT, Rig},
    skin,
};
use crate::{mesh::Mesh, sim::Mode, world};
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3, Vec3Swizzles, vec3};
use std::cell::RefCell;

// Slots 0..15 correspond to the rig pivots, with the extra particles at the
// center of the skull, knuckles and toes supplying terminal bone directions.
const HEAD: usize = 15;
const END: [usize; BONES] = [1, 2, HEAD, 4, 13, 6, 7, 18, 9, 14, 11, 12, 19, 16, 17];
const WEAPON: usize = 20;
const SHIELD: usize = 23;
const COUNT: usize = 26;
type Points = [Vec3; COUNT];
const PELVIS: [usize; 4] = [5, 10, 1, 0];
const CHEST: [usize; 4] = [3, 8, 2, 1];
const DT: f32 = 1. / 90.;
const SLEEP: f32 = 3.;
const RADIUS: [f32; COUNT] = [
    0.123, 0.132, 0.108, 0.105, 0.063, 0.103, 0.085, 0.075, 0.105, 0.063, 0.103, 0.085, 0.075,
    0.049, 0.049, 0.151, 0.038, 0.038, 0.055, 0.055, 0.038, 0.050, 0.05, 0.058, 0.058, 0.058,
];

fn floor(mode: Mode, at: Vec3) -> f32 {
    // A little buoyancy keeps the face above the bed of a flooded ford.
    world::ground(mode, at.xz()).max(world::WATER - 0.068) + 0.012
}

fn basis(across: Vec3, up: Vec3) -> Quat {
    let x = across.normalize_or(Vec3::X);
    let z = x
        .cross(up)
        .try_normalize()
        .unwrap_or_else(|| x.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).normalize()
}

fn axes(points: &Points, [l, r, hi, lo]: [usize; 4]) -> Quat {
    basis(points[l] - points[r], points[hi] - points[lo])
}

fn barycenter(points: &Points, group: [usize; 4]) -> Vec3 {
    group.into_iter().map(|i| points[i]).sum::<Vec3>() * 0.25
}

// Match a rigid cluster to its inertial prediction. The two clusters share
// the waist, leaving the lumbar joint free to flex without crushing the chest.
fn align(points: &mut Points, rest: &Points, group: [usize; 4]) -> Quat {
    let from = barycenter(rest, group);
    let to = barycenter(points, group);
    let mut q = axes(points, group) * axes(rest, group).inverse();
    // Minimize residual torque instead of letting one contact (for instance
    // the uphill shoulder) determine the entire cluster's orientation.
    for _ in 0..2 {
        let mut torque = Vec3::ZERO;
        let mut moment = 0.;
        for i in group {
            let radius = q * (rest[i] - from);
            torque += radius.cross(points[i] - to);
            moment += radius.length_squared();
        }
        q = (Quat::from_scaled_axis(torque / moment) * q).normalize();
    }
    for i in group {
        points[i] = points[i].lerp(to + q * (rest[i] - from), 0.78);
    }
    q
}

fn distance(points: &mut Points, a: usize, b: usize, length: f32) {
    let delta = points[b] - points[a];
    let d = delta.length();
    if d > 1e-6 {
        let fix = delta * (0.5 - 0.5 * length / d);
        points[b] -= fix;
        points[a] += fix;
    }
}

fn apart(points: &mut Points, a: usize, b: usize, limit: f32) {
    if points[a].distance_squared(points[b]) < limit * limit {
        distance(points, a, b, limit);
    }
}

/// Project a joint into a cone around its parent segment without requiring
/// Euler angles or computing derivatives near a fully extended knee.
fn limit(points: &mut Points, a: usize, b: usize, axis: Vec3, cosine: f32) {
    let edge = points[b] - points[a];
    let unit = edge.normalize_or(axis);
    let dot = unit.dot(axis);
    if dot < cosine {
        let lateral = (unit - dot * axis).normalize_or(axis.any_orthonormal_vector());
        let constrained = axis * cosine + lateral * (1. - cosine * cosine).sqrt();
        let fix = (constrained - unit) * edge.length();
        points[b] += fix * 0.14;
        points[a] -= fix * 0.14;
    }
}

fn bind(p: &Pose, rig: &Rig, m: &Motion) -> Points {
    let mut x = [Vec3::ZERO; COUNT];
    for (i, pivot) in rig.pivot.iter().enumerate() {
        x[i] = m.bone[i].transform_point3(*pivot);
    }
    let tip = |i: usize, offset| m.bone[i].transform_point3(rig.pivot[i] + offset);
    x[HEAD] = tip(2, vec3(0., 0.125, 0.014));
    x[16] = tip(13, Vec3::X * 0.108);
    x[17] = tip(14, -Vec3::X * 0.108);
    x[18] = tip(7, vec3(0., -0.078, 0.172));
    x[19] = tip(12, vec3(0., -0.078, 0.172));

    // The endpoints and an off-axis third particle let the shaft roll and
    // bounce as one object, independent of the forearm after release.
    let sword = p.class == 0;
    let cross = m.blade.cross(m.yaw * Vec3::Z).normalize_or(Vec3::X);
    x[20] = m.hand - m.blade * if sword { 0.17 } else { 0.88 };
    x[21] = m.hand + m.blade * if sword { 1.12 } else { 1.04 };
    x[22] = m.hand + m.blade * if sword { 0.13 } else { 0.88 } + cross * 0.16;
    let center = equipment::shield_center(rig, m);
    let side = m.yaw * vec3(0.77, 0., -0.64);
    x[23] = center - side * 0.22 + Vec3::Y * 0.21;
    x[24] = center + side * 0.22 + Vec3::Y * 0.21;
    x[25] = center - Vec3::Y * 0.34;
    x
}

struct Fall {
    mode: Mode,
    obstacles: Vec<(Vec2, f32)>,
    pose: Pose,
    motion: Motion,
    rest: Points,
    current: Points,
    previous: Points,
    velocity: Points,
    tick: u32,
    age: f32,
}

impl Fall {
    fn new(p: &Pose, rig: &Rig, mode: Mode, impulse: Vec3) -> Self {
        let motion = Motion::new(p, rig);
        let rest = bind(p, rig, &motion);
        let side = motion.yaw * Vec3::X;
        let run = vec3(p.velocity.x, 0., p.velocity.y).clamp_length_max(7.);
        let impact = impulse.clamp_length_max(5.5);
        let across = run * 0.37 + impact.with_y(0.) * 0.68;
        let stagger = if p.slot.is_multiple_of(2) {
            0.24
        } else {
            -0.24
        };
        let direction = across.normalize_or(motion.yaw * vec3(stagger, 0., -1.).normalize());
        let velocity = std::array::from_fn(|i| {
            // Low boots catch the turf. The change of momentum above the
            // center of mass then produces rotation instead of a rigid slide.
            let high = ((rest[i].y - p.position.y - 0.16) / 1.47).clamp(0., 1.);
            let scatter = match i {
                4 | 13 | 16 => 0.8,
                9 | 14 | 17 => -0.95,
                6 => 0.24,
                11 => -0.28,
                20..=22 => -1.95,
                23.. => 1.76,
                _ => 0.,
            };
            let arc = (high - 0.36) * 2.32;
            across.clamp_length_max(2.55) * (0.28 + 0.72 * high)
                + direction * arc
                + side * (scatter + stagger * high)
                + Vec3::Y * (0.32 + impact.y.clamp(-1., 2.6) * (0.2 + 0.62 * high))
        });
        Self {
            mode,
            // A fallen character only travels a few metres. Discard distant
            // trees, outcrops and columns once, before the first substep.
            obstacles: world::obstacles(mode)
                .iter()
                .map(|&(x, z, r)| (Vec2::new(x, z), r * 0.81))
                .filter(|(center, r)| center.distance_squared(p.position.xz()) < (r + 5.).powi(2))
                .collect(),
            pose: *p,
            motion,
            rest,
            current: rest,
            previous: rest,
            velocity,
            tick: 0,
            age: 0.,
        }
    }

    fn advance(&mut self) {
        let n = if self.pose.class == 0 { COUNT } else { SHIELD };
        let x = &mut self.current;
        self.previous = *x;
        let mut surface = [0.; COUNT];
        for (i, point) in x.iter_mut().take(n).enumerate() {
            self.velocity[i].y -= 12.8 * DT;
            *point += self.velocity[i] * DT;
            surface[i] = floor(self.mode, *point) + RADIUS[i];
        }
        let r = &self.rest;
        let relax = (self.tick as f32 * DT - 0.9).clamp(0., 1.);
        let energy = |v: &Points| v[..WEAPON].iter().map(|v| v.length_squared()).sum::<f32>();
        let kinetic = energy(&self.velocity);
        for _ in 0..6 {
            let hips = align(x, r, PELVIS);
            let chest = align(x, r, CHEST);
            let up = hips * (r[1] - r[0]).normalize();
            let torso = chest * (r[2] - r[1]).normalize();
            let forward = hips * self.motion.bone[0].transform_vector3(Vec3::Z);
            let shoulders = (x[3] - x[8]).normalize_or(Vec3::X);
            limit(x, 10, 5, shoulders, 0.36);
            limit(x, 1, 2, up, 0.66);
            limit(x, 2, HEAD, torso, 0.70);
            // Tie the two sides of the trunk against excessive axial twist.
            for (hip, shoulder, wrist, toe) in [(5, 3, 13, 18), (10, 8, 14, 19)] {
                let knee = hip + 1;
                let ankle = knee + 1;
                let elbow = shoulder + 1;
                let upper = (x[elbow] - x[shoulder]).normalize_or(-torso);
                let thigh = (x[knee] - x[hip]).normalize_or(-up);
                let shin = (x[ankle] - x[knee]).normalize_or(-up);
                limit(x, elbow, wrist, upper, -0.79);
                limit(x, hip, knee, -up, -0.26);
                limit(x, knee, ankle, thigh, -0.81);
                limit(x, ankle, toe, shin, -0.28);
                // The knee can fold towards the thigh but not through it.
                let heel = x[hip].lerp(x[ankle], 0.46);
                let extension = (x[knee] - heel).dot(forward);
                if extension < -0.018 {
                    let adjust = forward * (extension + 0.018);
                    x[knee] -= adjust * 0.14;
                    x[ankle] += adjust * 0.14;
                }
                apart(x, hip, elbow, 0.18);
                apart(x, 1, wrist, 0.17);
                apart(x, HEAD, wrist, 0.18);
                if x[hip].distance_squared(x[shoulder]) > 0.51 * 0.51 {
                    distance(x, hip, shoulder, 0.51);
                }
            }
            apart(x, 6, 11, 0.16);
            apart(x, 7, 12, 0.14);
            for (i, &end) in END.iter().enumerate().skip(2) {
                distance(x, i, end, r[i].distance(r[end]));
            }
            for a in (WEAPON..n).step_by(3) {
                for (i, j) in [(a, a + 1), (a + 1, a + 2), (a + 2, a)] {
                    distance(x, i, j, r[i].distance(r[j]));
                }
            }
            for i in 0..n {
                // Soft tissue loses its resistance as the limbs settle.
                if i < WEAPON {
                    x[i].y -= (x[i].y - surface[i]).max(0.) * (0.005 * relax);
                }
                x[i].y = x[i].y.max(surface[i]);
            }
            for &(center, radius) in &self.obstacles {
                for (i, point) in x.iter_mut().take(n).enumerate() {
                    let delta = point.xz() - center;
                    let separation = radius + RADIUS[i];
                    if delta.length_squared() < separation * separation {
                        let out = center + delta.normalize_or(Vec2::X) * separation;
                        point.x = out.x;
                        point.z = out.y;
                    }
                }
            }
        }
        // Update velocities after constraint projection, including a separate
        // tangential friction impulse so downhill contacts come to rest.
        for i in 0..n {
            let mut v = (x[i] - self.previous[i]) / DT;
            if x[i].y <= surface[i] + 0.001 {
                v *= vec3(0.68, 0.04, 0.68);
            }
            self.velocity[i] = v.clamp_length_max(9.) * 0.994;
        }
        // Projection under simultaneous contacts must not add kinetic energy.
        // Reduce angular bounce when the trunk is supported by the ground.
        let supported = [0, 1, 2, HEAD].iter().any(|&i| x[i].y < surface[i] + 0.008);
        // Increase friction once the body has landed on a sloping bank.
        let rest = ((self.tick as f32 * DT - 1.25) / 1.25).clamp(0., 1.);
        let damping = if supported { 0.90 - rest * 0.62 } else { 0.997 };
        let correction = (kinetic / energy(&self.velocity).max(1e-6)).sqrt().min(1.);
        for v in &mut self.velocity[..WEAPON] {
            *v *= damping * correction;
        }
        self.tick += 1;
    }

    fn sample(&mut self, elapsed: f32) -> Points {
        self.age = elapsed;
        let tick = elapsed.clamp(0., SLEEP) / DT;
        while self.tick < tick.ceil() as u32 {
            self.advance();
        }
        let t = 1. - (self.tick as f32 - tick);
        std::array::from_fn(|i| self.previous[i].lerp(self.current[i], t))
    }

    fn skin_pose(&self, rig: &Rig, x: &Points) -> Motion {
        let mut m = self.motion;
        let mut delta = [Quat::IDENTITY; BONES];
        // The simulated joints can drift by fractions of a millimeter during
        // a hard impact. Rebuild rotations along the hierarchy so the actual
        // surface always has its original bone lengths and shared pivots.
        for i in 0..BONES {
            let pivot = rig.pivot[i];
            let parent = PARENT[i];
            let at = if i == 0 {
                x[0]
            } else {
                m.bone[parent].transform_point3(pivot)
            };
            delta[i] = if i < 2 {
                let group = if i == 0 { PELVIS } else { CHEST };
                axes(x, group) * axes(&self.rest, group).inverse()
            } else {
                let end = END[i];
                let q = delta[parent];
                let before = q * (self.rest[end] - self.rest[i]).normalize();
                let after = (x[end] - at).normalize_or(before);
                Quat::from_rotation_arc(before, after) * q
            }
            .normalize();
            let offset = at - delta[i] * self.rest[i];
            m.bone[i] = Affine3A::from_rotation_translation(delta[i], offset) * self.motion.bone[i];
        }
        let relax = (self.age * 2.).min(1.);
        m.blink += (1. - m.blink) * (self.age * 7.).min(1.);
        m.cloth *= 1. - relax;
        m.yaw = delta[0] * m.yaw;
        m
    }

    fn gear(&self, mesh: &mut Mesh, first: usize, x: &Points, a: usize) {
        let frame = |p: &Points| basis(p[a + 1] - p[a], p[a + 2] - p[a]);
        let rotation = frame(x) * frame(&self.rest).inverse();
        for v in &mut mesh.vertices[first..] {
            let point = Vec3::from_array(v.position) - self.rest[a];
            v.position = (x[a] + rotation * point).into();
            v.normal = (rotation * Vec3::from_array(v.normal)).into();
        }
    }

    fn render(&mut self, mesh: &mut Mesh, rig: &Rig, detail: bool, elapsed: f32) {
        let x = self.sample(elapsed);
        let m = self.skin_pose(rig, &x);
        let relax = (elapsed * 1.7).min(1.);
        let mut p = self.pose;
        p.detail = detail;
        p.speed *= 1. - relax;
        let paint = Palette::new(&p);
        let start = mesh.vertices.len();
        skin(mesh, &rig.body[usize::from(!detail)], &m, &paint);
        let armor = mesh.vertices.len();
        equipment::armor(mesh, &p, rig, &m, &paint);
        let gear = mesh.vertices.len();
        if p.class == 0 {
            equipment::sword(mesh, &p, &self.motion, &paint);
            self.gear(mesh, gear, &x, WEAPON);
            let shield = mesh.vertices.len();
            equipment::shield(mesh, &p, rig, &self.motion, &paint);
            self.gear(mesh, shield, &x, SHIELD);
        } else {
            equipment::staff(mesh, &p, &self.motion, &paint);
            self.gear(mesh, gear, &x, WEAPON);
        }

        // Loose ends have more freedom than roots. Bend long locks and cape
        // edges downwards once they leave the profile of the head or chest.
        // Contact is shared by body, textiles and dropped equipment.
        let scalp = m.bone[2].inverse();
        let back = m.bone[1].inverse();
        let neck = rig.pivot[2].y;
        let contact = (elapsed * 9.).min(1.);
        let ground = Ground::new(self.mode, x[0]);
        for (i, v) in mesh.vertices.iter_mut().enumerate().skip(start) {
            let mut point = Vec3::from_array(v.position);
            if i < armor && v.material == 14. {
                let local = scalp.transform_point3(point);
                let loose = ((neck + 0.07 - local.y) / 0.61).clamp(0., 1.);
                let spread = m.bone[2].transform_vector3(Vec3::X) * local.x;
                point += (spread * 0.38 - Vec3::Y * 0.18) * (relax * loose * loose);
            } else if (armor..gear).contains(&i) && v.material == 15. {
                let drop = ((neck - 0.114 - back.transform_point3(point).y) / 0.66).clamp(0., 1.);
                point.y -= 0.23 * drop * drop * relax;
            }
            let penetration = (ground.height(point) - point.y).max(0.);
            point.y += penetration * contact;
            v.position = point.into();
        }
    }
}

// Ground queries involve several octaves of terrain. A small local height
// grid keeps the cost independent of the number of hair and clothing vertices.
const SIDE: usize = 21;
struct Ground {
    mode: Mode,
    center: Vec3,
    samples: [[f32; SIDE]; SIDE],
}
impl Ground {
    fn new(mode: Mode, center: Vec3) -> Self {
        let samples = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                floor(
                    mode,
                    center + vec3(i as f32 - 10., 0., j as f32 - 10.) * 0.2,
                )
            })
        });
        Self {
            mode,
            center,
            samples,
        }
    }

    fn height(&self, p: Vec3) -> f32 {
        let q = (p - self.center).xz() * 5. + 10.;
        if q.min_element() < 0. || q.max_element() >= (SIDE - 1) as f32 {
            return floor(self.mode, p);
        }
        let [i, j] = q.as_uvec2().to_array().map(|x| x as usize);
        let row = |u: usize| {
            let [a, b] = [self.samples[u][j], self.samples[u][j + 1]];
            a + q.y.fract() * (b - a)
        };
        let a = row(i);
        a + q.x.fract() * (row(i + 1) - a)
    }
}

thread_local! {
    static FALLS: RefCell<[Option<Fall>; 30]> = const { RefCell::new([const { None }; 30]) };
}

/// Draw a fallen participant using the last live pose at impact. `elapsed` is
/// time in seconds since defeat and `impulse` is a world-space velocity change.
/// Calling this again at the same time or another LOD does not advance physics.
pub fn draw_fallen(mesh: &mut Mesh, p: &Pose, mode: Mode, elapsed: f32, impulse: Vec3) {
    let rig = &RIGS[usize::from(!p.female)];
    FALLS.with(|state| {
        let mut slots = state.borrow_mut();
        let slot = &mut slots[p.slot.min(29)];
        if slot.as_ref().is_none_or(|fall| {
            fall.mode != mode
                || fall.pose.time != p.time
                || fall.pose.position != p.position
                || fall.pose.female != p.female
                || fall.pose.class != p.class
                || elapsed < fall.age
        }) {
            *slot = Some(Fall::new(p, rig, mode, impulse));
        }
        slot.as_mut()
            .unwrap()
            .render(mesh, rig, p.detail, elapsed.max(0.));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    fn pose(i: usize, mode: Mode) -> Pose {
        let at = [
            vec2(-31., 0.),
            vec2(-6., 13.),
            vec2(-1., 0.),
            vec2(19., -11.),
        ][i % 4];
        let jump = if i % 7 == 1 { 0.85 } else { 0. };
        let speed = (i % 4) as f32 / 3.;
        Pose {
            position: vec3(at.x, world::ground(mode, at) + jump, at.y),
            jump,
            speed,
            velocity: vec2(5.2, -2.96) * speed,
            female: (i / 4).is_multiple_of(2),
            class: (i / 8 % 3) as u8,
            ability: i % 4,
            stride: i as f32 * 1.453,
            yaw: i as f32 * 2.05,
            time: i as f32 * 0.671 + 1.,
            cast: if i % 3 == 1 { 0.8 } else { 0. },
            charge: (i % 3 == 2).then_some(0.7),
            slot: i % 30,
            ..Pose::default()
        }
    }

    #[test]
    fn limbs_stay_attached_and_rest_on_both_arenas() {
        for mode in [Mode::Flags, Mode::Bases] {
            for i in 0..256 {
                let p = pose(i, mode);
                let rig = &RIGS[usize::from(!p.female)];
                let impulse = [Vec3::ZERO, vec3(2., 0.4, -2.), vec3(-3., 1.7, 1.)][i % 3];
                let mut fall = Fall::new(&p, rig, mode, impulse);
                let before = fall.sample(2.8);
                let x = fall.sample(12.);
                let m = fall.skin_pose(rig, &x);
                for (j, &parent_joint) in PARENT.iter().enumerate() {
                    let at = m.bone[j].transform_point3(rig.pivot[j]);
                    let parent = m.bone[parent_joint].transform_point3(rig.pivot[j]);
                    assert!(at.distance(parent) < 0.0001);
                    assert!(
                        at.distance(p.position) < 6.,
                        "case {i} joint {j}: {at:?} from {:?}",
                        p.position
                    );
                }
                for j in [0, 1, HEAD] {
                    let clearance = x[j].y - floor(mode, x[j]);
                    let drift = x[j].distance(before[j]);
                    assert!(
                        clearance < 0.40 && drift < 0.035,
                        "{mode:?} case {i} joint {j}: clearance {clearance}, drift {drift}"
                    );
                }
                assert_eq!(x, fall.sample(900.));
            }
        }
    }

    #[test]
    fn starts_in_the_live_pose_and_keeps_time_when_off_camera() {
        let mode = Mode::Flags;
        for i in [4, 8, 19] {
            let p = pose(i, mode);
            let rig = &RIGS[usize::from(!p.female)];
            let impulse = vec3(-2.5, 1.1, 0.);
            let mut fall = Fall::new(&p, rig, mode, impulse);
            let initial = fall.skin_pose(rig, &fall.rest);
            for j in 0..BONES {
                assert!(initial.bone[j].abs_diff_eq(fall.motion.bone[j], 0.0001));
            }
            let mut hidden = Fall::new(&p, rig, mode, impulse);
            for frame in 0..60 {
                fall.sample(frame as f32 / 60.);
            }
            assert_eq!(fall.sample(1.), hidden.sample(1.));
        }
    }

    #[test]
    fn rendered_bodies_and_equipment_clear_the_hillside() {
        let mut mesh = Mesh::default();
        for i in [1, 5, 9, 13, 17, 21] {
            let mut p = pose(i, Mode::Flags);
            for (k, t) in [0., 0.4, 1.2, 3.].into_iter().enumerate() {
                mesh.clear();
                p.detail = k.is_multiple_of(2);
                draw_fallen(&mut mesh, &p, Mode::Flags, t, vec3(1.6, 0.5, 0.7));
                assert!(
                    mesh.indices
                        .iter()
                        .all(|&i| (i as usize) < mesh.vertices.len())
                );
                for v in &mesh.vertices {
                    let point = Vec3::from_array(v.position);
                    assert!(
                        point.is_finite() && point.distance(p.position) < 6.,
                        "case {i} time {t} point {point:?} from {:?}",
                        p.position
                    );
                    assert!(Vec3::from_array(v.normal).is_normalized());
                    if t > 0. {
                        assert!(point.y > world::ground(Mode::Flags, point.xz()) - 0.003);
                    }
                }
            }
        }
    }
}

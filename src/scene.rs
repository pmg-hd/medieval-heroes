use crate::Settings;
mod magic;
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
use medieval_heroes::{
    hero::{self, Pose},
    mesh::{Mesh, rgb},
    sim::*,
    world,
};
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub turn: f32,
    pub zoom: bool,
    pub inspect: f32,
    pub jump: f32,
    pub fall_height: f32,
    pub vertical: f32,
    pub previous_view: Option<(f32, f32)>,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: FRAC_PI_2,
            pitch: 0.27,
            distance: 5.3,
            turn: -0.39,
            zoom: false,
            inspect: 0.,
            jump: 0.,
            fall_height: 0.,
            vertical: 0.,
            previous_view: None,
        }
    }
}
pub fn ground(mode: Mode, p: Vec2) -> Vec3 {
    vec3(p.x, world::ground(mode, p), p.y)
}
pub struct View {
    pub clip: Mat4,
    pub eye: Vec3,
    pub focus: Vec3,
    pub time: f32,
    pub preview: bool,
    pub autumn: bool,
    pub centers: [Vec3; 32],
    pub lights: [[f32; 4]; 16],
}
impl View {
    /// Check an upright capsule between the camera and its focus. A party
    /// member in this space would otherwise cover the player at spawn.
    pub fn obstructs(&self, feet: Vec3) -> bool {
        let line = self.focus - self.eye;
        let len = line.length();
        let axis = line / len;
        [0.35, 1.0, 1.69].into_iter().any(|y| {
            let d = feet + Vec3::Y * y - self.eye;
            (0.0..len - 0.3).contains(&d.dot(axis)) && d.cross(axis).length() < 0.74
        })
    }
    pub fn project(&self, p: Vec3) -> Option<Vec2> {
        let v = self.clip * p.extend(1.);
        let q = v.truncate() / v.w;
        (v.w > 0. && q.x.abs() < 1. && q.y.abs() < 1.).then_some(vec2(q.x, -q.y) * 0.5 + 0.5)
    }
    pub fn new(
        camera: &Camera,
        g: &Game,
        s: &Settings,
        aspect: f32,
        preview: bool,
        time: f32,
    ) -> Self {
        let origin = g.heroes[0].pos;
        let (focus, eye, clip) = if preview {
            let base = preview_spot(g.mode);
            let height = 1.0 + 0.56 * camera.inspect;
            let t = base + Vec3::Y * height;
            let eye = t + vec3(0., 0.08, 3.48 - 2.03 * camera.inspect);
            let vp =
                Mat4::perspective_rh(0.73, aspect, 0.045, 350.) * Mat4::look_at_rh(eye, t, Vec3::Y);
            (
                t,
                eye,
                Mat4::from_translation(vec3(0.435 * (16. / 9. / aspect).min(1.), 0.0, 0.0)) * vp,
            )
        } else {
            // Stay at the impact site until the spirit is released. Tilt up
            // around the fallen body without rotating away from the attacker.
            let player = &g.heroes[0];
            let k = if player.awaiting_release {
                (player.death_age / 0.92).min(1.)
            } else {
                0.
            };
            let ease = k * k * (3. - 2. * k);
            let drift = player.fall.map_or(Vec2::ZERO, |f| {
                (f.impulse * 0.19 + f.velocity * 0.085).clamp_length_max(1.1) * ease
            });
            let t = ground(g.mode, origin + drift)
                + Vec3::Y * (1.29 + camera.jump * 0.56 - 1.06 * ease);
            let pitch = camera.pitch + (0.83 - camera.pitch) * ease;
            let distance = camera.distance + (4.1 - camera.distance) * ease;
            let ideal = Quat::from_rotation_y(camera.yaw) * vec3(0., pitch.sin(), -pitch.cos());
            let mut eye = t + ideal * distance;
            for i in 1..=28 {
                let point = t + ideal * (distance * i as f32 / 28.);
                let p = vec2(point.x, point.z);
                let blocked = (g.mode == Mode::Bases
                    && p.x.abs() > crate::world::GARDEN_LIMIT.x + 1.6)
                    || world::keep::blocked(g.mode, p)
                    || p.y.abs() > crate::world::bounds(g.mode).y + 1.6
                    || world::obstacles(g.mode)
                        .iter()
                        .any(|&(x, z, r)| p.distance_squared(vec2(x, z)) < (r + 0.22).powi(2));
                if point.y < world::ground(g.mode, p) + 0.32 || blocked {
                    eye = t + ideal * (distance * (i - 1) as f32 / 28.).max(0.09);
                    break;
                }
            }
            (
                t,
                eye,
                Mat4::perspective_rh(s.fov.to_radians(), aspect, 0.065, 350.)
                    * Mat4::look_at_rh(eye, t, Vec3::Y),
            )
        };
        let mut centers = [Vec3::ZERO; 32];
        for (i, h) in g.heroes.iter().enumerate() {
            centers[i + 1] = ground(g.mode, h.pos)
                + if i == 0 {
                    Vec3::Y * camera.jump
                } else {
                    Vec3::ZERO
                };
        }
        Self {
            lights: if preview {
                [[0.; 4]; 16]
            } else {
                magic::lights(g, eye, &centers)
            },
            centers,
            clip,
            eye,
            focus,
            time,
            preview,
            autumn: g.mode == Mode::Bases,
        }
    }
}

// A persistent 2 texel/metre field. The four channels store bent blades,
// scorched roots, embers and the pressure of a fallen body.
pub struct Tracks {
    pub data: Vec<u8>,
    clock: f32,
}
impl Default for Tracks {
    fn default() -> Self {
        Self {
            data: vec![0; 704 * 480 * 4],
            clock: 0.,
        }
    }
}
impl Tracks {
    fn stamp(&mut self, p: Vec2, radius: f32, burn: bool) {
        self.imprint(p, radius, burn, 0.);
    }
    fn imprint(&mut self, p: Vec2, radius: f32, burn: bool, pressure: f32) {
        let center = (p + vec2(176., 120.)) * 2.;
        let r = (radius * 2.).ceil() as i32;
        for y in (center.y as i32 - r).max(0)..=(center.y as i32 + r).min(479) {
            for x in (center.x as i32 - r).max(0)..=(center.x as i32 + r).min(703) {
                let fall = (1. - (vec2(x as f32, y as f32) + 0.5).distance(center) / (radius * 2.))
                    .clamp(0., 1.);
                let k = (fall * 580.).min(255.) as u8;
                let o = ((y * 704 + x) * 4) as usize;
                if burn {
                    self.data[o + 1] = self.data[o + 1].max(k);
                    self.data[o + 2] = self.data[o + 2].max(k);
                } else {
                    self.data[o] = self.data[o].max(k);
                    self.data[o + 3] = self.data[o + 3].max((pressure * k as f32) as u8);
                }
            }
        }
    }
    pub fn update(&mut self, dt: f32, g: &Game, airborne: bool) {
        self.clock += dt;
        let steps = (self.clock * 30.) as u8;
        if steps == 0 {
            return;
        }
        self.clock -= steps as f32 / 30.;
        for p in self.data.chunks_exact_mut(4) {
            p[0] = p[0].saturating_sub(steps.saturating_mul(6));
            p[1] = p[1].saturating_sub(steps);
            p[2] = p[2].saturating_sub(steps.saturating_mul(9));
            p[3] = p[3].saturating_sub(steps.saturating_mul(5));
        }
        for (i, h) in g.heroes.iter().enumerate() {
            if h.alive() && !(i == 0 && airborne) {
                self.stamp(h.pos, 0.68, false);
            } else if let Some(f) = h.fall {
                let pressure = ((h.death_age - 0.17) / 0.24).clamp(0., 1.);
                let landing =
                    f.origin + (f.velocity * 0.12 + f.impulse * 0.26).clamp_length_max(1.45);
                self.imprint(f.origin, 2.0, false, pressure);
                self.imprint(landing, 2.3, false, pressure);
            }
        }
        for e in &g.effects {
            if e.kind == Fx::Fire {
                self.stamp(e.to, 4.55, true);
            } else if e.kind == Fx::FlameDash {
                let n = ((e.to - e.from).length() * 2.).ceil().max(1.) as u32;
                for i in 0..=n {
                    self.stamp(e.from.lerp(e.to, i as f32 / n as f32), 1.55, true);
                }
            }
        }
    }
}
fn preview_spot(mode: Mode) -> Vec3 {
    ground(mode, vec2(-25., 0.)) + Vec3::Y * 0.34
}
fn team(t: usize) -> Vec3 {
    rgb(match t {
        0 => 0x26c9ff,
        1 => 0xff534c,
        _ => 0xf2d89a,
    })
}
// Cull poles crossing the camera boom. Keep the objective ring and HUD
// visible even when a home flag would completely cover the player.
fn blocks_view(eye: Vec3, focus: Vec3, at: Vec2) -> bool {
    let origin = vec2(eye.x, eye.z);
    let boom = vec2(focus.x, focus.z) - origin;
    let t = (at - origin).dot(boom) / boom.length_squared().max(0.001);
    (-0.02..1.0).contains(&t) && (origin + boom * t).distance_squared(at) < 0.49
}
fn banner(m: &mut Mesh, o: Vec3, id: usize, size: f32) {
    let gold = rgb(0xe8b658);
    let top = o + Vec3::Y * (size * 3.2);
    m.tube(o, top, 0.042, 0.032, gold, 2., 10);
    m.sphere(top, vec3(0.095, 0.17, 0.095), Quat::IDENTITY, gold, 2., 8);
    let start = m.vertices.len() as u32;
    for i in 0..=16 {
        let k = i as f32 / 16.;
        let a = top + vec3(1.22 * k, -0.1 - 0.14 * k, 0.35 * k) * size;
        for (j, y) in [0., 0.046, 0.68 - 0.27 * k.powi(4), 0.726 - 0.27 * k.powi(4)]
            .iter()
            .enumerate()
        {
            let b = m.vertex(
                a - Vec3::Y * y * size,
                Vec3::Z,
                if j == 0 || j == 3 { gold } else { team(id) },
                8. + k * 0.99,
            );
            if b >= start + 4 && j > 0 {
                m.indices.extend([b - 5, b - 1, b, b - 5, b, b - 4]);
            }
        }
    }
}
fn contour(m: &mut Mesh, mode: Mode, origin: Vec2, r: f32, width: f32, c: Vec3) {
    let mut last = None;
    for i in 0..=56 {
        let off = Vec2::from_angle(TAU * i as f32 / 56.);
        let [a, b] = [r - width, r].map(|d| {
            let mut p = ground(mode, origin + off * d);
            p.y = p.y.max(world::WATER) + 0.067;
            p
        });
        if let Some((l, k)) = last {
            m.quad(l, k, b, a, c, 3.);
        }
        last = Some((a, b));
    }
}
// Flames face the camera. Their normal coordinates carry the local UV
// and a stable seed for the scrolling noise in the material shader.
fn flame(m: &mut Mesh, v: &View, base: Vec3, height: f32, seed: f32) {
    let right = Vec3::Y.cross(v.eye - base).normalize_or(Vec3::X);
    let first = m.vertices.len() as u32;
    for (u, y) in [(-1., 0.), (1., 0.), (1., 1.), (-1., 1.)] {
        m.vertex(
            base + height * (right * 0.54 * u + Vec3::Y * y),
            vec3(u, y, seed),
            Vec3::ONE,
            11.,
        );
    }
    m.indices
        .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}
/// Inlaid star and two counter-rotating rings around the dressing dais.
fn dais(m: &mut Mesh, o: Vec3, t: f32, s: &Settings) {
    let gold = rgb(0xffd189);
    let tint = rgb(match (s.class, s.spec) {
        (Class::Mage, Spec::Frost) => 0x65dcff,
        (Class::Mage, Spec::Fire) => 0xff7347,
        (Class::Warrior, _) => 0xf4b663,
        _ => 0x7dffc2,
    });
    m.tube(o - Vec3::Y * 0.55, o, 1.62, 1.55, rgb(0x39355c), 0., 96);
    let floor = o + Vec3::Y * 0.009;
    for (r, w) in [
        (0.39, 0.006),
        (0.47, 0.012),
        (0.82, 0.012),
        (0.90, 0.007),
        (1.09, 0.014),
        (1.39, 0.021),
        (1.46, 0.028),
    ] {
        m.ring(floor, r, w, gold, 2., 112);
    }
    let axis = |a: f32| vec3(a.cos(), 0., a.sin());
    for i in 0..36 {
        let a = TAU * i as f32 / 36. - 0.07 * t;
        let tip = axis(a);
        let side = tip.cross(Vec3::Y);
        let center = floor + tip * 1.235;
        let major = i % 3 == 0;
        let (len, width) = if major {
            (0.124, 0.047)
        } else {
            (0.059, 0.014)
        };
        m.quad(
            center - tip * len,
            center - side * width,
            center + tip * len,
            center + side * width,
            if major { gold } else { tint },
            3.,
        );
        if major {
            let point = axis(a + 0.22 * t);
            let edge = point.cross(Vec3::Y);
            let c = floor + point * 0.53;
            m.tri(c - edge * 0.070, c + point * 0.265, c, gold, 2.);
            m.tri(c, c + point * 0.265, c + edge * 0.070, tint, 3.);
            let h = (t * 0.29 + i as f32 * 0.292).fract();
            let q =
                o + axis(a + 0.42 * t) * (0.76 + 0.09 * (3. * t + a).sin()) + Vec3::Y * (h * 2.02);
            let size = 0.013 * (h * std::f32::consts::PI).sin();
            m.sphere(q, vec3(size, 2.2 * size, size), Quat::IDENTITY, tint, 3., 5);
        }
    }
}
pub fn actors(m: &mut Mesh, v: &View, cam: &Camera, g: &Game, s: &Settings) {
    m.clear();
    world::animate(m, g, v.eye, v.time);
    let avatar = Pose {
        class: s.class as u8,
        female: s.female,
        skin: s.skin,
        eyes: s.eyes,
        fire: s.spec == Spec::Fire,
        detail: true,
        time: v.time,
        ..Default::default()
    };
    if v.preview {
        let o = preview_spot(g.mode);
        dais(m, o, v.time, s);
        let first = m.vertices.len();
        hero::draw(
            m,
            &Pose {
                position: o,
                slot: 30,
                yaw: cam.turn + 0.09 * (v.time * 0.6).sin(),
                ..avatar
            },
        );
        for vertex in &mut m.vertices[first..] {
            vertex.material += 16.;
        }
        return;
    }
    let mut anchors = [None; 30];
    for (i, h) in g.heroes.iter().enumerate() {
        let site = h.fall.map_or(h.pos, |f| f.origin);
        if !h.alive() && h.fall.is_none() {
            continue;
        }
        if i == 0 && v.eye.distance(v.focus) < 0.8 {
            continue;
        }
        let p = ground(g.mode, site);
        let dist = (v.eye - p).length();
        if i != 0 && v.obstructs(p) {
            continue;
        }
        if i != 0 && v.project(p + Vec3::Y).is_none() && dist > 14. {
            continue;
        }
        let look = if i == 0 {
            avatar
        } else {
            Pose {
                class: h.class as u8,
                female: (i * 7 / 3) % 2 == 0,
                skin: ((i * 7) % 5) as u8,
                eyes: (i % 5) as u8,
                detail: dist < [3., 5.5, 9.][s.quality.min(2) as usize],
                ..Default::default()
            }
        };
        let first = m.vertices.len();
        if let Some(f) = h.fall {
            let jump = if i == 0 { cam.fall_height } else { 0. };
            hero::draw_fallen(
                m,
                &Pose {
                    position: p + Vec3::Y * jump,
                    yaw: h.yaw,
                    slot: i,
                    velocity: f.velocity,
                    jump,
                    ability: h.last_slot,
                    charge: f.charge,
                    fire: h.spec == Spec::Fire,
                    time: f.at + i as f32 * 0.87,
                    stride: h.stride,
                    speed: (f.velocity.length() / 6.).min(1.),
                    cast: f.cast,
                    hit: 0.,
                    rush_pose: f.rush_pose,
                    team: h.team as u8,
                    ..look
                },
                g.mode,
                h.death_age,
                vec3(f.impulse.x, 1.2, f.impulse.y),
            );
            for vertex in &mut m.vertices[first..] {
                vertex.material += (i + 1) as f32 * 16.;
            }
            continue;
        }
        let jump = if i == 0 { cam.jump } else { 0. };
        let jump = jump.max(h.leap_height());
        anchors[i] = Some(hero::draw(
            m,
            &Pose {
                terrain: Some(g.mode),
                position: p + Vec3::Y * jump,
                yaw: h.yaw,
                slot: i,
                velocity: h.vel,
                jump,
                ability: if h.swing > 0. {
                    5
                } else {
                    h.cast_bar.map_or(h.last_slot, |c| c.slot)
                },
                charge: h.cast_bar.map(|c| 1. - c.remaining / c.duration),
                fire: h.spec == Spec::Fire,
                time: v.time + i as f32 * 0.87,
                stride: h.stride,
                speed: (h.vel.length() / 6.).min(1.),
                cast: h.cast.max(h.swing),
                hit: h.hit,
                rush_pose: h.rush_pose,
                team: h.team as u8,
                ..look
            },
        ));
        // Encode the actor index above the material bits. This avoids a
        // second geometry pass when calculating per-pixel motion.
        for vertex in &mut m.vertices[first..] {
            vertex.material += (i + 1) as f32 * 16.;
        }
        if g.target == Some(i) {
            contour(m, g.mode, h.pos, 0.78, 0.07, team(h.team));
        }
        if h.shield > 0. && h.class == Class::Mage {
            let frost = h.spec == Spec::Frost;
            let col = rgb(if frost { 0x7beaff } else { 0xff943c });
            let center = p + Vec3::Y * (0.98 + if i == 0 { cam.jump } else { 0. });
            let radius = 1.11 + (v.time * 5.).sin() * 0.025 + 0.072 * h.hit;
            m.sphere(
                center,
                vec3(radius, radius * 1.09, radius),
                Quat::IDENTITY,
                col,
                3.91,
                24,
            );
            for j in 0..14 {
                let phase = j as f32 * 2.4 + v.time * 1.4;
                let a =
                    vec3(phase.cos(), (v.time * 1.42 + j as f32).sin(), phase.sin()).normalize();
                let at = center + a * radius;
                m.sphere(
                    at,
                    vec3(0.023, 0.061, 0.023),
                    Quat::from_rotation_y(phase),
                    col,
                    3.,
                    4,
                );
            }
        } else if h.shield > 0. {
            m.ring(
                p + Vec3::Y * (0.47 + (g.time * 4.).sin() * 0.14),
                0.53,
                0.028,
                rgb(0xffdc79),
                3.,
                24,
            );
        }
        if p.y < world::WATER && h.vel.length() > 0.5 {
            m.ring(
                vec3(p.x, 0.035, p.z),
                0.22 + (g.time * 1.8).fract() * 0.51,
                0.026,
                rgb(0x9fefff),
                3.,
                20,
            );
        }
    }
    if g.mode == Mode::Flags {
        for (i, f) in g.flags.iter().enumerate() {
            contour(m, g.mode, f.home, 2.15, 0.09, team(i));
            if f.carrier.is_none() && blocks_view(v.eye, v.focus, f.pos) {
                continue;
            }
            let lifted = if f.carrier.is_some() { 0.99 } else { 0. };
            banner(
                m,
                ground(g.mode, f.pos) + vec3(0., lifted, 0.),
                i,
                1. - lifted * 0.31,
            );
        }
    } else {
        for b in &g.bases {
            let c = b.owner.unwrap_or(2);
            contour(m, g.mode, b.pos, BASE_RADIUS, 0.08, team(c));
            if !blocks_view(v.eye, v.focus, b.pos) {
                banner(m, ground(g.mode, b.pos), c, 1.2);
            }
        }
    }
    magic::draw(m, v, g, &anchors);
    for fx in &g.effects {
        use Fx::*;
        let a = ground(g.mode, fx.from) + Vec3::Y;
        let b = ground(g.mode, fx.to);
        let k = (fx.age / fx.duration).clamp(0., 1.);
        if magic::impact(m, v, g, fx, k) {
            continue;
        }
        let color = rgb(match fx.kind {
            Heal | Ward | Nova => 0x68ffb4,
            Frost | Blink | Bolt => 0x74cfff,
            Fire => 0xff731e,
            Death => 0xf98ea6,
            _ => 0xffe195,
        });
        match fx.kind {
            Death => {}
            Fire => {
                contour(m, g.mode, fx.to, 4.5, 0.114, team(fx.team));
                for j in 0..28 {
                    let seed = j as f32 * 1.71 + fx.source as f32;
                    let p = fx.to
                        + Vec2::from_angle(j as f32 * 2.4 + fx.source as f32)
                            * ((j + 1) as f32).sqrt()
                            * 0.79;
                    let mut o = ground(g.mode, p);
                    o.y = o.y.max(world::WATER) - 0.025;
                    let t = (g.time * 1.15 + seed).fract();
                    let h = (0.60 + 0.14 * (seed + g.time * 5.8).sin() + 0.13 * seed.cos())
                        * ((1. - k) * 5.).min(1.);
                    flame(m, v, o, h, seed);
                    m.sphere(
                        o + vec3(
                            0.12 * (seed + t * 4.).sin(),
                            0.37 + t * 0.88,
                            0.12 * seed.cos(),
                        ),
                        vec3(0.014, 0.043, 0.014) * (1. - t),
                        Quat::IDENTITY,
                        rgb(0xffdc66),
                        3.,
                        5,
                    );
                }
            }
            Whirl | Frost | Nova | Guard | Respawn => {
                let r = match fx.kind {
                    Whirl => 5.,
                    Frost => 8.,
                    Nova => 10.,
                    _ => 1.3,
                };
                contour(m, g.mode, fx.to, r * k, 0.12 * (1. - k), color);
            }
            _ => {
                let end = b + Vec3::Y;
                let p = a.lerp(end, (k * 1.8).min(1.));
                m.tube(a.lerp(end, k), p, 0.024, 0.064 * (1. - k), color, 3., 6);
                for i in 0..8 {
                    let offset = Vec3::new(
                        (i as f32 * 2.4).cos(),
                        (i as f32 * 1.4).sin(),
                        (i as f32 * 2.4).sin(),
                    );
                    let o = p + offset * (0.49 * k);
                    m.tube(o, o + offset * 0.18, 0.06 * (1. - k), 0., color, 3., 4);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pole_behind_the_hero_is_culled_only_when_it_obstructs_the_camera() {
        let eye = vec3(-54., 2., 0.);
        let focus = vec3(-47., 1., 0.);
        assert!(blocks_view(eye, focus, vec2(-48., 0.)));
        assert!(!blocks_view(eye, focus, vec2(-48., 1.)));
        assert!(!blocks_view(eye, focus, vec2(-46., 0.)));
    }
    #[test]
    fn grass_recovers_and_fire_persists() {
        let mut field = Tracks::default();
        let g = Game::new(Mode::Flags, Class::Mage, Difficulty::Normal, 1);
        field.imprint(Vec2::ZERO, 0.6, false, 1.);
        field.stamp(Vec2::ZERO, 4.5, true);
        let i = (240 * 704 + 352) * 4;
        assert!(field.data[i] > 0 && field.data[i + 3] > 0);
        field.update(2., &g, false);
        assert_eq!(field.data[i], 0);
        assert_eq!(field.data[i + 3], 0);
        assert!(field.data[i + 1] > 0);
        assert_eq!(field.data[i + 2], 0);
        field.update(8., &g, false);
        assert_eq!(field.data[i + 1], 0);
    }
}

//! Moving landmarks, streams and wildlife. Fixed seeds and analytic paths
//! keep motion continuous across camera turns, pauses and changes in detail.
use super::architecture::{GOLD, MARBLE, SLATE, STONE, team};
use super::memorial::sparkle;
use super::*;

fn y(h: f32) -> Vec3 {
    Vec3::Y * h
}

pub(super) fn mill_site(mode: Mode, side: f32) -> Vec2 {
    vec2(
        if mode == Mode::Bases { 39. } else { 19.5 },
        bounds(mode).y + 10.,
    ) * side
}

fn mill(mode: Mode, side: f32) -> (Vec3, Vec3) {
    let p = mill_site(mode, side);
    let foot = horizontal(p) + y(ground(mode, p));
    let front = vec3(-0.6 * side, 0., -0.8 * side);
    (foot, front)
}

impl Arena {
    pub(super) fn landmarks(&mut self) {
        for side in [-1., 1.] {
            let (foot, front) = mill(self.mode, side);
            let team = team(side);
            self.courses(
                foot,
                1.,
                16,
                &[
                    (-1.2, 1.12, 2.84, 2.77, STONE),
                    (1.12, 1.36, 2.87, 2.76, SLATE),
                    (1.36, 6.41, 2.71, 2.25, MARBLE),
                    (6.41, 6.7, 2.41, 2.41, GOLD),
                    (6.7, 9.52, 2.25, 2.1, MARBLE),
                    (9.52, 9.91, 2.13, 2.62, SLATE),
                    (9.91, 10.06, 2.62, 2.62, GOLD),
                    (10.06, 11.12, 2.62, 1.36, team.roof),
                    (11.12, 11.36, 1.38, 1.26, team.trim),
                    (11.36, 13.32, 1.26, 0.059, team.roof),
                ],
            );
            self.pennant(foot + y(13.12), 1.21, team.cloth);
            self.mesh.tube(
                foot + y(8.7),
                foot + y(8.7) + front * 3.29,
                0.49,
                0.41,
                rgb(SLATE),
                2.,
                12,
            );
            for i in 0..12 {
                let angle = i as f32 * TAU / 12.;
                let dir = radial(angle);
                let q = Quat::from_rotation_y(-angle);
                let r = foot + y(4.96) + dir * 2.41;
                self.mesh
                    .box3(r, vec3(0.082, 0.61, 0.316), q, rgb(SLATE), 0.);
                self.mesh.box3(
                    r + dir * 0.097,
                    vec3(0.022, 0.51, 0.225),
                    q,
                    rgb(0xffba67),
                    3.,
                );
                self.mesh.box3(
                    r + dir * 0.124,
                    vec3(0.035, 0.061, 0.24),
                    q,
                    rgb(0x674735),
                    0.,
                );
                let post = radial(angle + 0.2618);
                self.mesh.tube(
                    foot + post * 2.71 + y(1.27),
                    foot + post * 2.18 + y(9.62),
                    0.118,
                    0.106,
                    rgb(0x654535),
                    0.,
                    6,
                );
                self.mesh.tube(
                    foot + post * 2.66 + y(10.11),
                    foot + post * 1.38 + y(11.21),
                    0.066,
                    0.051,
                    rgb(GOLD),
                    2.,
                    5,
                );
                if i % 2 == 0 {
                    self.mesh.tube(
                        foot + dir * 2.77 + y(1.3),
                        foot + dir * 2.56 + y(3.74),
                        0.46,
                        0.42,
                        rgb(0x655547),
                        0.,
                        8,
                    );
                }
            }
        }
        self.ponds();
    }

    fn ponds(&mut self) {
        let mut rng = Rng(0x317abf92);
        for i in 0..52 {
            let p = water_point(self.mode, i);
            let site = horizontal(p);
            let pond = self.autumn();
            // Leave the main ford clear. Each lily pad has a notch and a
            // central vein, and the flowers have two overlapping petal whorls.
            if p.y.abs() < 5. || (!pond && i % 3 != 0) {
                continue;
            }
            for j in 0..3 {
                let o = site + horizontal(rng.disk(0.64)) + y(0.026 + j as f32 * 0.006);
                let w = rng.range(0.16, 0.32);
                let start = rng.unit() * TAU;
                let a = rgb(0x4cb17c);
                let b = rgb(0xa4d453);
                for k in 0..11 {
                    let delta = radial(start + k as f32 * TAU / 12.) * w;
                    let next = radial(start + (k + 1) as f32 * TAU / 12.) * w;
                    self.mesh
                        .tri(o, o + next, o + delta, a.lerp(b, k as f32 / 15.), 0.);
                }
                let rib = radial(start + PI) * w;
                self.mesh.tri(
                    o - rib * 0.06,
                    o + rib + y(0.004),
                    o + rib.cross(Vec3::Y) * 0.099 + y(0.004),
                    b,
                    0.,
                );
                if j == 0 {
                    for k in 0..12 {
                        let delta = radial(k as f32 * TAU / 12.);
                        let r = delta.cross(Vec3::Y) * 0.052;
                        let middle = o + delta * 0.069 + y(0.043);
                        let end = o + delta * 0.128 + y(if k % 2 == 0 { 0.091 } else { 0.159 });
                        self.mesh.quad(
                            o,
                            middle + r,
                            end,
                            middle - r,
                            rgb(if k % 2 == 0 { 0xf592b0 } else { 0xffe9ec }),
                            0.,
                        );
                    }
                    self.mesh.sphere(
                        o + y(0.094),
                        Vec3::splat(0.046),
                        Quat::IDENTITY,
                        rgb(0xffc444),
                        3.,
                        6,
                    );
                }
            }
        }
        for i in 0..110 {
            let spot = water_point(self.mode, i);
            let dir = if self.autumn() {
                Vec2::from_angle(i as f32 * 2.39)
            } else {
                Vec2::X * if i % 2 == 0 { 1. } else { -1. }
            };
            let mut p = spot;
            for _ in 0..32 {
                if ground(self.mode, p) > -0.04 {
                    break;
                }
                p += dir * 0.21;
            }
            if terrain::road(self.mode, p) < 0.7 {
                continue;
            }
            for _ in 0..4 {
                let start = self.at(p + rng.disk(0.44)) - y(0.06);
                let tip = start + y(rng.range(0.65, 1.12)) + horizontal(rng.disk(0.19));
                let reed = rgb(0x99b533);
                self.mesh.tube(start, tip, 0.016, 0.012, reed, 7., 4);
                self.mesh
                    .tube(tip, tip + y(0.216), 0.048, 0.038, rgb(0x925129), 7., 5);
            }
        }
    }
}

fn water_point(mode: Mode, index: usize) -> Vec2 {
    let i = index as f32;
    if mode == Mode::Flags {
        let z = (i * 5.639).rem_euclid(154.) - 77.;
        vec2(4.4 * (z * 0.137).sin() + 1.12 * (i * 9.113).cos(), z)
    } else {
        let x = if index.is_multiple_of(2) { 49. } else { -49. };
        let z = if index % 4 < 2 { 25. } else { -25. };
        vec2(x, z) + Vec2::from_angle(i * 7.783) * (2. + 0.72 * (i * 3.1).sin())
    }
}

fn turn_sails(mesh: &mut Mesh, mode: Mode, side: f32, time: f32) {
    let (foot, front) = mill(mode, side);
    let hub = foot + y(8.7) + front * 3.07;
    let lateral = front.cross(Vec3::Y);
    let crest = team(side);
    for i in 0..4 {
        let phase = time * (0.57 + 0.063 * side) + 0.073 * (time * 1.6).sin() + PI * 0.5 * i as f32;
        let d = y(phase.cos()) + lateral * phase.sin();
        let v = front.cross(d);
        mesh.tube(hub, hub + d * 6.43, 0.168, 0.086, rgb(0x754839), 0., 6);
        mesh.tube(
            hub + v * 0.48 + d * 1.43,
            hub + v * 1.35 + d * 6.02,
            0.057,
            0.041,
            rgb(0x754839),
            0.,
            5,
        );
        // A shallow curved camber gives the sail volume when seen edge-on.
        let at = |j: i32, f: f32| {
            let t = j as f32 / 8.;
            hub + d * (1.43 + 4.59 * t)
                + v * ((0.48 + 0.87 * t) * f)
                + front * (0.22 * (f * PI).sin() - 0.24 * t * f)
        };
        for k in 0..8 {
            let c = rgb(if k == 7 || k == 1 {
                crest.cloth
            } else {
                0xffefcd
            });
            for (a, b) in [(0., 0.45), (0.45, 1.)] {
                mesh.quad(at(k, a), at(k, b), at(k + 1, b), at(k + 1, a), c, 0.);
            }
            mesh.tube(
                at(k, 0.) - v * 0.15,
                at(k, 1.) + v * 0.09,
                0.034,
                0.034,
                rgb(0x986343),
                0.,
                4,
            );
        }
    }
    mesh.tube(hub, hub + front * 0.51, 0.57, 0.35, rgb(GOLD), 2., 10);
    mesh.sphere(
        hub + front * 0.49,
        Vec3::splat(0.31),
        Quat::IDENTITY,
        rgb(crest.glow),
        3.,
        8,
    );
}

fn bell(mesh: &mut Mesh, hook: Vec3, phase: f32) {
    let angle = 0.22 * phase.sin() + 0.073 * (phase * 2.6).sin();
    let q = Quat::from_rotation_x(angle);
    let p = hook - q * y(0.61);
    let gold = rgb(GOLD);
    mesh.tube(hook, p, 0.024, 0.021, rgb(0x805430), 0., 5);
    for (start, end, r1, r2) in [
        (0., 0.09, 0.066, 0.14),
        (0.09, 0.26, 0.14, 0.18),
        (0.26, 0.34, 0.18, 0.26),
    ] {
        mesh.tube(p - q * y(start), p - q * y(end), r1, r2, gold, 2., 8);
    }
    let clapper = p - Quat::from_rotation_x(0.32 * (phase - 0.66).sin()) * y(0.39);
    mesh.sphere(
        clapper,
        Vec3::splat(0.072),
        Quat::IDENTITY,
        rgb(0xa76422),
        2.,
        6,
    );
}

fn birds(mesh: &mut Mesh, time: f32) {
    for group in 0..3 {
        let seed = group as f32 * 2.094;
        let t = (time * 0.142 + seed).rem_euclid(TAU);
        let leader = vec3(
            36. * t.sin(),
            13.2 + 1.75 * (t * 3.).sin() + seed,
            24. * t.cos(),
        );
        let forward = vec3(36. * t.cos(), 5.25 * (t * 3.).cos(), -24. * t.sin()).normalize();
        let u = forward.cross(Vec3::Y).normalize();
        for j in 0..7 {
            let k = j as f32;
            let column = ((j + 1) / 2) as f32 * if j % 2 == 0 { 1. } else { -1. };
            let p = leader + u * (column * 1.84) - forward * (column.abs() * 1.63)
                + y(0.65 * (k * 1.7 + t * 3.).sin());
            let color = rgb(if j % 3 == 0 { 0xfbeacc } else { 0x4c5676 });
            let beat = time * 8.52 + 0.66 * seed + k * 1.57;
            let flap = 0.69 * beat.sin() * fade(-0.7, 0.3, (time * 1.93 + k * 0.29).cos()) + 0.118;
            mesh.tri(p - u * 0.091, p + forward * 0.41, p + u * 0.091, color, 0.);
            mesh.tri(p - u * 0.12, p + u * 0.12, p - forward * 0.29, color, 0.);
            for side in [-1., 1.] {
                let elbow = p + u * side * 0.36 + y(flap * 0.34);
                let tip = elbow + u * side * 0.41 + y(flap * 0.42 - 0.106) - forward * 0.16;
                mesh.quad(
                    p - forward * 0.17,
                    p + forward * 0.184,
                    elbow + forward * 0.13,
                    elbow - forward * 0.15,
                    color,
                    0.,
                );
                mesh.tri(
                    elbow + forward * 0.13,
                    tip,
                    elbow - forward * 0.15,
                    color * 0.77,
                    0.,
                );
            }
        }
    }
}

fn butterfly(mesh: &mut Mesh, p: Vec3, seed: f32, time: f32) {
    let tilt = Quat::from_rotation_y(time * 1.64 + seed)
        * Quat::from_rotation_z(0.3 * (time * 3.6 + seed).sin());
    let body = tilt * Vec3::Z * 0.073;
    let beat = time * (21. + 2. * seed.sin()) + seed;
    let stroke = 0.46 + 0.76 * beat.sin();
    let tint = rgb([0xffab39, 0x74e5ff, 0xffedd3, 0xeaa7ff][(seed as usize) % 4]);
    for side in [-1., 1.] {
        let d = tilt * vec3(side * stroke.cos(), stroke.sin(), 0.) * 0.134;
        mesh.quad(
            p - body * 0.16,
            p + d * 0.75 - body * 1.32,
            p + d,
            p + body * 0.46,
            rgb(0x303a5b),
            0.,
        );
        mesh.tri(p + body * 0.31, p + d * 0.75 - body, p + d * 0.89, tint, 3.);
        mesh.tri(
            p,
            p + d * 0.62 + body * 0.42,
            p + body * 1.2,
            tint * 0.83,
            3.,
        );
    }
}

fn meadow_life(mesh: &mut Mesh, game: &Game, eye: Vec3, time: f32) {
    let mut rng = Rng(0xac1982de);
    for i in 0..1250 {
        let k = i as f32;
        let p = bounds(game.mode) * vec2(rng.range(-1., 1.), rng.range(-1., 1.));
        let root = horizontal(p);
        let dist = (root - eye).length_squared();
        if dist > 25. * 25. {
            continue;
        }
        let origin = root + y(ground(game.mode, p));
        if i % 2 == 0 && dist < 22. * 22. {
            let place = origin
                + vec3(
                    (time * 1.41 + k).sin(),
                    1.05 + 0.29 * (time * 2.56 + k).sin(),
                    1.47 * (time * 1.13 + k).cos(),
                );
            if place.distance_squared(eye) > 2.4 * 2.4 {
                butterfly(mesh, place, k, time);
            }
        }
        // Slow golden pollen drifts on the wind above flowers and stream banks.
        for strand in 0..3 {
            let phase = (time * 0.21 + k * 0.691 + strand as f32 * 0.33).rem_euclid(1.);
            let q = origin
                + vec3(
                    4.7 * phase,
                    0.43 + 2.53 * phase + (k + time * 1.63).sin() * 0.31,
                    (k + phase * 6.).cos(),
                );
            let size = 0.057 * (phase * PI).sin().powi(2) * fade(625., 150., dist);
            sparkle(mesh, eye, q, size, rgb(0xffdb80));
        }
    }
}

fn leaves(mesh: &mut Mesh, game: &Game, eye: Vec3, time: f32) {
    for (i, &(x, z, r)) in field(game.mode)[..12].iter().enumerate() {
        let origin = vec3(x, ground(game.mode, vec2(x, z)), z);
        if origin.distance_squared(eye) > 38. * 38. {
            continue;
        }
        let tint = if game.mode == Mode::Bases {
            [0xffba3c, 0xf2832e, 0xde4b24]
        } else if matches!(i / 2, 1 | 5) {
            [0xffd3e8, 0xfa8fa5, 0xffedfb]
        } else {
            [0xcedf43, 0xb4de57, 0x8ad672]
        };
        for j in 0..55 {
            let k = j as f32 * 7.83 + i as f32;
            let phase = (time * (0.131 + 0.031 * k.sin()) + 0.543 * k).rem_euclid(1.);
            let swirl = phase * 8.34 + k;
            let p = origin
                + radial(k * 9.23) * 2.91
                + radial(swirl) * (0.35 + 1.38 * phase)
                + y((1. - phase) * r * 10.61 + 0.15 * (swirl * 2.).cos())
                + Vec3::X * phase * 7.3;
            if p.distance_squared(eye) < 1.72 * 1.72 {
                continue;
            }
            let length = 0.128 * (phase * PI).sin() * (0.74 + 0.26 * k.cos());
            let u = radial(swirl * 2.31) * length;
            let v = (u.cross(Vec3::Y) * swirl.cos() + y(length * swirl.sin())) * 0.63;
            let c = rgb(tint[j % 3]);
            mesh.tri(p + u, p + v, p - u, c, 0.);
            mesh.tri(p + u, p - u, p - v + y(length * 0.27), c * 0.83, 0.);
        }
    }
}

fn water(mesh: &mut Mesh, mode: Mode, eye: Vec3, time: f32) {
    for i in 0..95 {
        let p = water_point(mode, i);
        let origin = horizontal(p) + y(0.034);
        if eye.distance_squared(origin) > 34. * 34. {
            continue;
        }
        let k = i as f32;
        let t = (time * (0.33 + 0.136 * k.sin()) + k * 0.347).rem_euclid(1.);
        let fade = (PI * t).sin();
        let drift = if mode == Mode::Flags {
            Vec3::Z * (1.7 * t)
        } else {
            Vec3::ZERO
        };
        let q = origin + drift;
        let tint = rgb(0x92fcff);
        if i % 3 == 0 {
            for j in 0..7 {
                let a = radial(k + t + j as f32 * 0.47);
                let b = radial(k + t + (j + 1) as f32 * 0.47);
                let r = 0.16 + 0.69 * t;
                let w = 0.026 * fade;
                mesh.quad(
                    q + a * r,
                    q + b * r,
                    q + b * (r + w),
                    q + a * (r + w),
                    tint,
                    3.,
                );
            }
        } else {
            let span = Vec3::X * (0.34 * fade);
            mesh.quad(
                q - span,
                q - Vec3::Z * 0.043,
                q + span,
                q + Vec3::Z * 0.043,
                tint,
                3.,
            );
        }
        sparkle(mesh, eye, q, 0.069 * fade.powi(8), Vec3::ONE);
    }
}

pub(super) fn animate(mesh: &mut Mesh, game: &Game, eye: Vec3, time: f32) {
    for side in [-1., 1.] {
        turn_sails(mesh, game.mode, side, time);
        for d in [-1., 1.] {
            let p = vec2(memorial::GATE * side, memorial::OPENING * d);
            let anchor = horizontal(p) + y(ground(game.mode, p) + 3.87);
            if eye.distance_squared(anchor) < 29. * 29. {
                let hook = anchor + Vec3::Z * (d * 1.19);
                mesh.tube(anchor, hook, 0.061, 0.052, rgb(GOLD), 2., 5);
                bell(mesh, hook, 3.16 * time + d * 1.63);
            }
        }
    }
    birds(mesh, time);
    if game.mode == Mode::Flags {
        river_life(mesh, eye, time);
    }
    leaves(mesh, game, eye, time);
    meadow_life(mesh, game, eye, time);
    water(mesh, game.mode, eye, time);
}

/// Shoals follow the meanders rather than swimming through the banks. Only
/// their backs break the water until a fish jumps. The tail lags the spine.
fn river_life(mesh: &mut Mesh, eye: Vec3, time: f32) {
    if eye.x.abs() > 25. {
        return;
    }
    let river = |z: f32| vec3(4.4 * (0.137 * z).sin(), 0., z);
    for i in 0..32 {
        let a = i as f32 * 2.39996;
        let z = (i / 4) as f32 * 9. - 31. + (time * 0.52 + a * 0.22).sin() * 3.7 + (a * 5.).sin();
        let base = river(z) + Vec3::X * (a + time * 0.91).sin() * 1.32;
        if base.distance_squared(eye) > 18. * 18. {
            continue;
        }
        let phase = (time * 0.52 + a * 0.22).cos();
        let angle =
            ((a + time * 0.91).cos() * 1.2 + 1.15 * phase * (z * 0.137).cos()).atan2(1.92 * phase);
        let t = (time + 1.39 * a).rem_euclid(9.5);
        let flight = t.min(0.65);
        let leap = 4.9 * flight * (0.65 - flight);
        let rot = Quat::from_rotation_y(angle)
            * Quat::from_rotation_x(if t < 0.65 { (t - 0.325) * 3.4 } else { 0. });
        let p = base + y(leap - 0.039 + 0.019 * (time * 5. + a).sin());
        let gold = rgb([0xff7131, 0xf8cf63, 0xd8eaca, 0x276885][i % 4]);
        mesh.sphere(p, vec3(0.078, 0.085, 0.235), rot, gold, 0., 8);
        let tail = rot * Quat::from_rotation_y(0.63 * (time * 13. + a).sin());
        let waist = p - rot * Vec3::Z * 0.16;
        for side in [-1., 1.] {
            mesh.tri(
                waist,
                waist - tail * Vec3::Z * 0.18 + Vec3::X * 0.014,
                waist + tail * vec3(0., side * 0.108, -0.22),
                gold,
                0.,
            );
            mesh.tri(
                p,
                p + rot * vec3(side * 0.147, 0.01, -0.095),
                p - rot * Vec3::Z * 0.135,
                gold,
                0.,
            );
        }
        if (0.65..1.45).contains(&t) {
            let r = t - 0.65;
            mesh.ring(
                base + y(0.022),
                0.11 + r * 0.62,
                0.015 * (1. - r),
                rgb(0xb8ffff),
                3.,
                18,
            );
        }
    }
    for i in 0..14 {
        let k = i as f32 * 3.8;
        let t = time * 1.65 + k;
        let p = river(i as f32 * 5. - 33.)
            + vec3(t.sin() * 2.5, 0.69 + 0.29 * (3. * t).cos(), (1.3 * t).sin());
        if p.distance_squared(eye) > 14. * 14. {
            continue;
        }
        let rot = Quat::from_rotation_y(t.cos().atan2((1.3 * t).cos()));
        mesh.sphere(p, vec3(0.023, 0.026, 0.157), rot, rgb(0x13c8f4), 2., 6);
        for side in [-1., 1.] {
            for z in [-0.044, 0.04] {
                let tip = p + rot * vec3(0.19 * side, (32. * time + k).sin() * 0.071, z * 1.55);
                mesh.tri(
                    p + rot * Vec3::Z * z,
                    tip,
                    tip + rot * Vec3::Z * 0.054,
                    rgb(0xd2fafa),
                    3.,
                );
            }
        }
    }
}

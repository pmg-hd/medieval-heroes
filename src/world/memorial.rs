//! Team memorial courts and the retracting field barriers.
use super::architecture::{GOLD, Heraldry, MARBLE, SLATE, STONE, team};
use super::*;
use crate::sim::GRAVEYARDS;
pub(super) const GATE: f32 = 123.6;
pub(super) const OPENING: f32 = 7.25;
const SHRINE: Vec2 = vec2(-3.8, 5.2);
const STONES: [Vec2; 5] = [
    vec2(-0.25, 6.60),
    vec2(1.7, 6.6),
    vec2(3.65, 6.6),
    vec2(5.6, 6.6),
    vec2(6.32, 2.45),
];
const CYPRESS: [Vec2; 2] = [vec2(5.95, -4.25), vec2(6.15, 4.5)];

pub(super) fn center(p: Vec2) -> Vec2 {
    GRAVEYARDS[usize::from(p.x >= 0.)]
}

pub(super) fn boundaries(mode: Mode) -> Vec<(f32, f32, f32)> {
    let mut out = field(mode).to_vec();
    let tangent = -SHRINE.normalize().perp();
    for c in GRAVEYARDS {
        let s = c.x.signum();
        for d in [-1., 1.] {
            out.push((GATE * s, OPENING * d, 0.7));
            let p = c + (SHRINE + tangent * (1.67 * d)) * s;
            out.push((p.x, p.y, 0.48));
        }
        let p = c + SHRINE * s;
        out.push((p.x, p.y, 0.91));
        for o in STONES.into_iter().chain(CYPRESS) {
            let p = c + o * s;
            out.push((p.x, p.y, 0.57));
        }
    }
    out
}

fn y(h: f32) -> Vec3 {
    Vec3::Y * h
}

impl Arena {
    pub(super) fn memorials(&mut self) {
        let mut rng = Rng(0xe138_051c);
        for c in GRAVEYARDS {
            let s = c.x.signum();
            let heraldry = team(s);
            let center = self.at(c);
            let base = self.at(c + SHRINE * s);
            let axis = horizontal(-SHRINE.normalize().perp()) * s;
            let outward = horizontal(SHRINE.normalize()) * s;
            self.compass(center, heraldry);
            self.courses(
                base,
                1.,
                12,
                &[
                    (-0.94, 0.17, 0.91, 0.91, STONE),
                    (0.17, 0.32, 0.83, 0.77, MARBLE),
                    (0.32, 0.43, 0.73, 0.72, GOLD),
                    (0.43, 0.87, 0.72, 0.41, heraldry.roof),
                    (0.87, 1.04, 0.44, 0.79, MARBLE),
                    (1.04, 1.16, 0.79, 0.81, GOLD),
                    (1.16, 1.3, 0.77, 0.91, heraldry.trim),
                ],
            );
            self.mesh
                .ring(base + y(1.313), 0.52, 0.56, rgb(heraldry.glow), 3., 36);
            for i in 0..9 {
                let n = radial(i as f32 * TAU / 9.);
                let a = base + n * 0.62 + y(0.87);
                let b = base + n * 0.92 + y(1.61);
                self.mesh.tube(a, b, 0.13, 0.014, rgb(GOLD), 2., 6);
                self.jewel(b, 0.081, heraldry.glow);
            }
            self.arch(base + y(2.76), axis, 1.43, 0.24, 0.48);
            for side in [-1., 1.] {
                let p = base + axis * (1.67 * side);
                self.courses(
                    p,
                    1.,
                    8,
                    &[
                        (-0.87, 0.32, 0.51, 0.51, STONE),
                        (0.32, 0.61, 0.51, 0.29, MARBLE),
                        (0.61, 0.75, 0.33, 0.33, GOLD),
                        (0.75, 2.51, 0.29, 0.27, heraldry.roof),
                        (2.51, 2.65, 0.32, 0.34, GOLD),
                        (2.65, 2.84, 0.34, 0.46, MARBLE),
                    ],
                );
                for i in 0..6 {
                    let a = p + radial(i as f32 * TAU / 6.) * 0.28;
                    self.mesh
                        .tube(a + y(0.65), a + y(2.56), 0.025, 0.018, rgb(GOLD), 2., 5);
                }
                // Twin wings step up behind the arch in opposing directions.
                for i in 0..6 {
                    let t = i as f32 * 0.2;
                    let dir = axis * side;
                    let root = p + outward * 0.24 + y(1.63 + t * 0.33);
                    let mid = root + dir * (1.04 + 0.17 * t) + y(0.25 + t * 1.21);
                    let tip = root + dir * (1.5 + t * 0.58) + y(0.42 + t * 2.29);
                    let ridge = mid - outward * 0.19;
                    let shade = rgb(MARBLE).lerp(Vec3::ONE, t);
                    let top = mid + y(0.22);
                    let lower = mid - y(0.19);
                    self.mesh.quad(root, top, tip, ridge, shade, 0.);
                    self.mesh
                        .quad(root, ridge, tip, lower, rgb(heraldry.trim), 0.);
                    self.mesh.tube(ridge, tip, 0.045, 0.007, rgb(GOLD), 2., 4);
                }
                self.gatepost(self.at(vec2(GATE * s, OPENING * side)), heraldry);
            }
            self.jewel(base + y(4.95), 0.47, heraldry.glow);
            self.pennant(base + y(4.89), 0.97, heraldry.cloth);
            for (id, offset) in STONES.into_iter().enumerate() {
                let foot = self.at(c + offset * s);
                let normal = -horizontal(offset.normalize()) * s;
                self.headstone(foot, normal, heraldry, id);
            }
            for offset in CYPRESS {
                let foot = self.at(c + offset * s);
                self.mesh.tube(
                    foot - y(0.35),
                    foot + y(4.),
                    0.29,
                    0.12,
                    rgb(0x654431),
                    0.,
                    8,
                );
                for i in 0..8 {
                    let t = i as f32 / 7.;
                    let pos = foot + y(1.2 + t * 4.97);
                    let size = 0.94 - t * t * 0.54;
                    let tint = rgb(0x104f53).lerp(rgb(0x68a95b), t);
                    self.mesh
                        .sphere(pos, vec3(size, 1.07, size), Quat::IDENTITY, tint, 7., 8);
                    for _ in 0..17 {
                        let n = radial(rng.unit() * TAU);
                        let p = pos + n * size;
                        let u = n.cross(Vec3::Y) * size * 0.42;
                        self.mesh.tri(
                            p - u,
                            p + y(rng.range(0.45, 1.18)) - n * (0.36 * size),
                            p + u,
                            tint * rng.range(0.8, 1.28),
                            7.,
                        );
                    }
                }
            }
        }
    }

    fn compass(&mut self, center: Vec3, h: Heraldry) {
        let floor = center + y(0.018);
        self.mesh
            .tube(center - y(0.13), floor, 3.84, 3.79, rgb(0x697286), 10., 64);
        for (r, w, tint) in [
            (0.55, 0.09, GOLD),
            (0.98, 0.035, h.glow),
            (2.17, 0.035, h.trim),
            (2.96, 0.105, GOLD),
            (3.34, 0.53, h.roof),
            (3.67, 0.05, GOLD),
        ] {
            self.mesh.ring(
                floor + y(0.008),
                r,
                w,
                rgb(tint),
                if tint == h.glow { 3. } else { 2. },
                64,
            );
        }
        for k in 0..24 {
            let d = radial(k as f32 * TAU / 24.);
            let cross = Vec3::Y.cross(d);
            let tip = floor + y(0.016) + d * 3.34;
            self.mesh.quad(
                tip - cross * 0.11,
                tip + d * 0.21,
                tip + cross * 0.11,
                tip - d * 0.21,
                rgb(GOLD),
                2.,
            );
            if k % 2 == 0 {
                let origin = floor + y(0.019);
                let p = origin + d;
                let end = origin + d * if k % 6 == 0 { 2.75 } else { 1.8 };
                self.mesh
                    .tri(origin, p - cross * 0.23, end, rgb(MARBLE), 0.);
                self.mesh
                    .tri(origin, end, p + cross * 0.23, rgb(h.trim), 2.);
            }
        }
    }

    fn headstone(&mut self, p: Vec3, n: Vec3, h: Heraldry, index: usize) {
        let rot = Quat::from_rotation_arc(Vec3::Z, n);
        let mut slab = |center, ext, color| self.mesh.box3(center, ext, rot, rgb(color), 10.);
        slab(p - y(0.14), vec3(0.55, 0.27, 0.33), STONE);
        slab(p + y(0.18), vec3(0.48, 0.078, 0.271), MARBLE);
        slab(p + y(0.6), vec3(0.375, 0.4, 0.139), MARBLE);
        slab(p + y(0.6) + n * 0.147, vec3(0.265, 0.299, 0.018), SLATE);
        self.mesh.tube(
            p + y(1.) - n * 0.138,
            p + y(1.) + n * 0.138,
            0.374,
            0.374,
            rgb(MARBLE),
            10.,
            16,
        );
        let emblem = p + y(0.98) + n * 0.163;
        self.mesh.box3(
            emblem,
            vec3(0.149, 0.149, 0.021),
            rot * Quat::from_rotation_z(PI * 0.25),
            rgb(GOLD),
            2.,
        );
        self.mesh.box3(
            emblem + n * 0.026,
            vec3(0.096, 0.096, 0.013),
            rot * Quat::from_rotation_z(PI * 0.25),
            rgb(h.glow),
            3.,
        );
        for k in 0..3 {
            let w = if k == 1 { 0.114 } else { 0.18 };
            self.mesh.box3(
                p + y(0.43 + k as f32 * 0.12) + n * 0.178,
                vec3(w, 0.013, 0.01),
                rot,
                rgb(GOLD),
                2.,
            );
        }
        let u = rot * Vec3::X;
        for i in 0..5 {
            let loc = p + n * 0.35 + u * (-0.36 + 0.18 * i as f32);
            self.mesh
                .sphere(loc + y(0.17), Vec3::splat(0.133), rot, rgb(0x458355), 7., 6);
            self.mesh.sphere(
                loc + y(0.273),
                Vec3::splat(0.083),
                rot,
                rgb([0xffdbc4, 0xff8498, 0xffca4f][(index + i) % 3]),
                0.,
                6,
            );
        }
    }

    fn gatepost(&mut self, p: Vec3, h: Heraldry) {
        self.courses(
            p,
            1.,
            8,
            &[
                (-0.65, 0.36, 0.71, 0.71, STONE),
                (0.36, 0.65, 0.71, 0.52, MARBLE),
                (0.65, 0.82, 0.57, 0.57, GOLD),
                (0.82, 3.71, 0.53, 0.43, h.roof),
                (3.71, 3.92, 0.53, 0.63, MARBLE),
                (3.92, 4.07, 0.69, 0.69, GOLD),
                (4.07, 4.62, 0.69, 0.13, h.roof),
            ],
        );
        self.jewel(p + y(4.82), 0.38, h.glow);
        for i in 0..8 {
            let d = radial(i as f32 * TAU / 8.);
            self.mesh.tube(
                p + d * 0.52 + y(0.75),
                p + d * 0.43 + y(3.81),
                0.048,
                0.032,
                rgb(GOLD),
                2.,
                5,
            );
        }
    }
}

/// Camera-facing four-point glints fade by contracting into a point.
pub(super) fn sparkle(mesh: &mut Mesh, eye: Vec3, p: Vec3, size: f32, tint: Vec3) {
    if size < 0.002 || p.distance_squared(eye) < 1.5 {
        return;
    }
    let n = (eye - p).normalize_or(Vec3::Z);
    let u = n.cross(Vec3::Y).normalize_or(Vec3::X) * size;
    let v = u.cross(n);
    mesh.quad(p - v, p - u * 0.24, p + v, p + u * 0.24, tint, 3.);
    mesh.quad(
        p - u * 0.78,
        p - v * 0.12,
        p + u * 0.78,
        p + v * 0.12,
        tint.lerp(Vec3::ONE, 0.6),
        3.,
    );
}

pub(super) fn ceremony(mesh: &mut Mesh, game: &Game, eye: Vec3, time: f32) {
    for c in GRAVEYARDS {
        let s = c.x.signum();
        let h = team(s);
        let gate = vec2(GATE * s, 0.);
        let sill = horizontal(gate) + y(ground(game.mode, gate));
        if game.countdown > 0. && sill.distance_squared(eye) < 32. * 32. {
            portcullis(mesh, sill, h, game.countdown, eye);
        }

        let site = c + SHRINE * s;
        let base = horizontal(site) + y(ground(game.mode, site));
        let gem = base + y(2.47 + 0.16 * (time * 1.77).sin());
        let hue = rgb(h.glow);
        for i in 0..8 {
            let a = gem + radial(time * 0.86 + TAU * i as f32 / 8.) * 0.46;
            let b = gem + radial(time * 0.86 + TAU * (i + 1) as f32 / 8.) * 0.46;
            let tint = hue.lerp(Vec3::ONE, (i % 3) as f32 * 0.21);
            mesh.tri(a, b, gem + y(0.89), tint, 3.);
            mesh.tri(b, a, gem - y(0.89), tint * 0.73, 3.);
        }
        if base.distance_squared(eye) > 45. * 45. {
            continue;
        }

        // Counter-rotating orbital rings keep the hovering crystal centred.
        for side in [-1., 1.] {
            let q = Quat::from_rotation_y(time * side * 0.57) * Quat::from_rotation_z(0.68 * side);
            let point = |i: i32| gem + q * radial(TAU * i as f32 / 26.) * 0.87;
            for i in 0..26 {
                mesh.tube(point(i), point(i + 1), 0.016, 0.016, rgb(GOLD), 2., 4);
            }
            sparkle(mesh, eye, point(0), 0.18, hue);
        }
        let center = horizontal(c) + y(ground(game.mode, c));
        for i in 0..62 {
            let k = i as f32;
            let t = (time * (0.16 + 0.05 * (k * 11.).cos()) + k * 0.618).rem_euclid(1.);
            let path = radial(k * 8.317 + time * 0.76 + 1.4 * t);
            let p = if i % 3 == 0 {
                base + y(1.2 + t * 3.61) + path * (0.87 - t * 0.45)
            } else {
                center + y(0.094 + t * 2.64) + path * (3.01 + 0.33 * (k * 11.4).cos() - 0.41 * t)
            };
            let pulse = 0.7 + 0.3 * (time * 4.6 + k * 8.3).cos();
            sparkle(
                mesh,
                eye,
                p,
                pulse * 0.098 * (t * PI).sin(),
                hue.lerp(Vec3::ONE, t * 0.72),
            );
        }
        for (i, offset) in STONES.into_iter().enumerate() {
            let p = c + offset * s;
            let start = horizontal(p) + y(ground(game.mode, p) + 1.36);
            let t = (time * 0.36 + i as f32 * 0.69).rem_euclid(1.);
            sparkle(
                mesh,
                eye,
                start + y(t * 1.18) + radial(time * 2.5 + t) * 0.11,
                0.121 * (t * PI).sin(),
                hue,
            );
        }
    }
}

fn portcullis(mesh: &mut Mesh, sill: Vec3, h: Heraldry, countdown: f32, eye: Vec3) {
    // A short catch, then a weighty descent into the threshold before release.
    let t = fade(1.06, 0.03, countdown);
    let origin = sill + y(0.134 * (t * PI * 2.).sin() - 4.92 * t * t);
    let axis = Vec3::X * origin.x.signum();
    let iron = rgb(0x26334a);
    let gold = rgb(GOLD);
    for k in -10..=10 {
        let z = k as f32 * 0.65;
        let p = origin + Vec3::Z * z;
        let top = 3.43 + 0.54 * (z * 0.47).cos().abs();
        mesh.box3(
            p + y(top * 0.5 - 0.25),
            vec3(0.067, top * 0.5 + 0.25, 0.042),
            Quat::IDENTITY,
            iron,
            0.,
        );
        mesh.tube(p + y(top), p + y(top + 0.46), 0.14, 0.002, gold, 2., 4);
        for h in [1.03, 2.8] {
            let mark = p + y(h) + axis * 0.122;
            mesh.box3(
                mark,
                vec3(0.028, 0.095, 0.095),
                Quat::from_rotation_x(PI * 0.25),
                gold,
                2.,
            );
        }
        if k < 10 {
            let high = p + y(3.47);
            let next = p + Vec3::Z * 0.65;
            mesh.tube(high, next + y(2.83), 0.029, 0.029, gold, 2., 4);
            mesh.tube(p + y(2.83), next + y(3.47), 0.029, 0.029, gold, 2., 4);
        }
        if t > 0.31 && t < 0.99 {
            let effect = sill + Vec3::Z * z + y(0.08 + t * (0.9 + 0.4 * (z * 3.).sin()));
            sparkle(mesh, eye, effect, 0.159 * (t * PI).sin(), rgb(h.glow));
        }
    }
    for k in [1.03, 2.8] {
        mesh.box3(
            origin + y(k),
            vec3(0.103, 0.08, 6.94),
            Quat::IDENTITY,
            rgb(h.roof),
            0.,
        );
        mesh.box3(
            origin + y(k + 0.08),
            vec3(0.117, 0.019, 6.94),
            Quat::IDENTITY,
            gold,
            2.,
        );
    }
    // The crest is a pair of gilded, kite-shaped shields facing the formation.
    for side in [-1., 1.] {
        let p = origin + Vec3::Z * (side * 3.91) + y(2.25) + axis * 0.18;
        for (r, offset, col, mat) in [
            (1., 0., gold, 2.),
            (0.89, 0.024, rgb(h.cloth), 0.),
            (0.42, 0.052, rgb(h.glow), 3.),
        ] {
            let c = p + axis * offset;
            let left = c - Vec3::Z * (r * 0.54) + y(0.32 * r);
            let right = c + Vec3::Z * (r * 0.54) + y(0.32 * r);
            mesh.quad(c + y(0.72 * r), left, c - y(r), right, col, mat);
        }
    }
}

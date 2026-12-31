//! Original arena landmarks. Royal fortresses flank the green valley.
//! In the autumn garden, ruined observatories overlook the five shrines.

use super::*;

pub(super) const GOLD: u32 = 0xe9ae52;
pub(super) const MARBLE: u32 = 0xece3c9;
pub(super) const STONE: u32 = 0xb1a696;
pub(super) const SLATE: u32 = 0x5a6579;

#[derive(Clone, Copy)]
pub(super) struct Heraldry {
    pub roof: u32,
    pub trim: u32,
    pub cloth: u32,
    pub glow: u32,
}

const WEST: Heraldry = Heraldry {
    roof: 0x235887,
    trim: 0x63bfc8,
    cloth: 0x1484cb,
    glow: 0x63faff,
};
const EAST: Heraldry = Heraldry {
    roof: 0x93394c,
    trim: 0xed845e,
    cloth: 0xc83744,
    glow: 0xff9470,
};

pub(super) fn team(x: f32) -> Heraldry {
    if x < 0. { WEST } else { EAST }
}

fn y(height: f32) -> Vec3 {
    Vec3::Y * height
}

impl Arena {
    pub(super) fn skyline(&mut self) {
        for side in [-1., 1.] {
            if self.autumn() {
                self.observatory(side);
            } else {
                self.stronghold(side);
            }
        }
    }

    /// Tapered courses keep the base and cornices visible in silhouette.
    pub(super) fn courses(
        &mut self,
        foot: Vec3,
        size: f32,
        sides: usize,
        profile: &[(f32, f32, f32, f32, u32)],
    ) {
        for &(lo, hi, r, top, color) in profile {
            self.mesh.tube(
                foot + y(size * lo),
                foot + y(size * hi),
                size * r,
                size * top,
                rgb(color),
                if color == GOLD { 2. } else { 10. },
                sides,
            );
        }
    }

    pub(super) fn marker(&mut self, foot: Vec3, size: f32, index: usize) {
        let heraldry = team(foot.x);
        let (inlay, lamp) = if self.autumn() && index < 18 {
            (0x555678, 0xffe591)
        } else {
            (heraldry.roof, heraldry.glow)
        };
        self.courses(
            foot,
            size,
            8,
            &[
                (-0.62, 0.38, 1.04, 1.04, STONE),
                (0.38, 0.53, 1.03, 0.85, MARBLE),
                (0.53, 0.64, 0.79, 0.77, GOLD),
                (0.64, 1.18, 0.74, 0.49, SLATE),
                (1.18, 2.64, 0.52, 0.44, inlay),
                (2.64, 2.82, 0.48, 0.6, GOLD),
                (2.82, 3.08, 0.61, 0.82, MARBLE),
                (3.08, 3.21, 0.84, 0.84, GOLD),
                (4.31, 4.61, 0.69, 0.32, inlay),
                (4.61, 5.12, 0.32, 0.015, GOLD),
            ],
        );
        for i in 0..4 {
            let dir = radial(i as f32 * PI * 0.5 + PI * 0.25);
            self.mesh.tube(
                foot + (dir * 0.69 + y(3.2)) * size,
                foot + (dir * 0.42 + y(4.4)) * size,
                size * 0.066,
                size * 0.045,
                rgb(GOLD),
                2.,
                5,
            );
            self.mesh.tube(
                foot + (dir * 0.53 + y(1.1)) * size,
                foot + (dir * 0.45 + y(2.73)) * size,
                size * 0.033,
                size * 0.028,
                rgb(GOLD),
                2.,
                5,
            );
        }
        self.jewel(foot + y(size * 3.76), 0.52 * size, lamp);
    }

    pub(super) fn jewel(&mut self, center: Vec3, radius: f32, glow: u32) {
        for i in 0..6 {
            let a = center + radial(i as f32 * TAU / 6.) * (radius * 0.66);
            let b = center + radial((i + 1) as f32 * TAU / 6.) * (radius * 0.66);
            let tint = rgb(glow).lerp(Vec3::ONE, i as f32 * 0.058);
            self.mesh.tri(center + y(radius), b, a, tint, 3.);
            self.mesh.tri(center - y(radius), a, b, tint * 0.78, 3.);
        }
    }

    pub(super) fn pennant(&mut self, pole: Vec3, size: f32, cloth: u32) {
        self.mesh.tube(
            pole,
            pole + y(size * 1.84),
            0.038 * size,
            0.023 * size,
            rgb(GOLD),
            2.,
            5,
        );
        self.jewel(pole + y(size * 1.88), size * 0.115, 0xffe585);
        let steps = 12;
        let make = |i: usize, level: f32| {
            let d = i as f32 / steps as f32;
            let notch = (1. - (2. * level - 1.).abs()) * d.powi(4);
            pole + size
                * vec3(
                    2.31 * d - notch * 0.51,
                    1.69 - level * (0.89 - 0.32 * d) - 0.23 * d,
                    0.12 * (d * 7.9).sin(),
                )
        };
        for i in 0..steps {
            for (lo, hi, tint) in [
                (0., 0.08, GOLD),
                (0.08, 0.5, cloth),
                (0.5, 0.92, cloth),
                (0.92, 1., GOLD),
            ] {
                let start = self.mesh.vertices.len() as u32;
                for (k, h) in [(i, lo), (i, hi), (i + 1, hi), (i + 1, lo)] {
                    self.mesh.vertex(
                        make(k, h),
                        Vec3::Z,
                        rgb(tint),
                        8. + k as f32 * 0.99 / steps as f32,
                    );
                }
                self.mesh.indices.extend([
                    start,
                    start + 1,
                    start + 2,
                    start,
                    start + 2,
                    start + 3,
                ]);
            }
        }
    }

    fn spire(&mut self, foot: Vec3, size: f32, crest: Heraldry) {
        self.courses(
            foot,
            size,
            12,
            &[
                (-1.4, 0.51, 1.2, 1.16, SLATE),
                (0.51, 0.91, 1.16, 1., STONE),
                (0.9, 3.25, 1., 0.97, MARBLE),
                (3.25, 3.54, 0.99, 1.13, STONE),
                (3.54, 3.64, 1.15, 1.15, GOLD),
                (3.64, 4.87, 1.1, 1.07, MARBLE),
                (4.87, 4.99, 1.17, 1.2, crest.trim),
                (4.99, 5.17, 1.21, 1.37, SLATE),
                (5.17, 5.27, 1.39, 1.37, GOLD),
                (5.27, 5.86, 1.37, 0.98, crest.roof),
                (5.86, 6.03, 1.07, 0.94, crest.trim),
                (6.03, 7.57, 0.96, 0.34, crest.roof),
                (7.57, 7.68, 0.4, 0.32, GOLD),
                (7.68, 8.52, 0.32, 0.035, crest.roof),
            ],
        );
        for i in 0..8 {
            let angle = TAU * i as f32 / 8.;
            let d = radial(angle);
            let rotation = Quat::from_rotation_y(-angle);
            let position = |x, h| foot + size * (d * x + y(h));
            self.mesh.box3(
                position(1.06, 4.1),
                vec3(0.042, 0.29, 0.145) * size,
                rotation,
                rgb(0x27374d),
                0.,
            );
            self.mesh.box3(
                position(1.064, 4.39),
                vec3(0.042, 0.104, 0.104) * size,
                rotation * Quat::from_rotation_x(PI * 0.25),
                rgb(0x27374d),
                0.,
            );
            self.mesh.box3(
                position(1.11, 4.12),
                vec3(0.015, 0.218, 0.022) * size,
                rotation,
                rgb(crest.glow),
                3.,
            );
            self.mesh.box3(
                position(1., 2.53),
                vec3(0.042, 0.38, 0.065) * size,
                rotation,
                rgb(SLATE),
                0.,
            );
            if i % 2 == 1 {
                self.mesh.box3(
                    position(1.025, 1.7),
                    vec3(0.15, 1.07, 0.2) * size,
                    rotation,
                    rgb(STONE),
                    10.,
                );
                self.mesh.tube(
                    position(1.045, 2.76),
                    position(1.045, 3.26),
                    size * 0.24,
                    0.012,
                    rgb(crest.roof),
                    0.,
                    4,
                );
            }
            self.mesh.tube(
                position(1.35, 5.23),
                position(0.96, 5.93),
                size * 0.028,
                size * 0.019,
                rgb(GOLD),
                2.,
                4,
            );
            self.mesh.tube(
                position(0.96, 5.93),
                position(0.3, 7.67),
                size * 0.025,
                size * 0.015,
                rgb(crest.trim),
                2.,
                4,
            );
        }
        self.pennant(foot + y(size * 8.39), size * 0.72, crest.cloth);
    }

    fn wall(&mut self, a: Vec3, b: Vec3, height: f32) {
        let mid = (a + b) * 0.5;
        let dir = b - a;
        let width = dir.length();
        let rotation = Quat::from_rotation_arc(Vec3::X, dir.normalize());
        self.mesh.box3(
            mid + y(height * 0.5 - 2.),
            vec3(width * 0.5, height * 0.5 + 2., 1.04),
            rotation,
            rgb(0xc8bfac),
            10.,
        );
        self.mesh.box3(
            mid + y(height - 0.65),
            vec3(width * 0.5, 0.35, 1.16),
            rotation,
            rgb(SLATE),
            10.,
        );
        self.mesh.box3(
            mid + y(height - 0.13),
            vec3(width * 0.5, 0.19, 1.18),
            rotation,
            rgb(MARBLE),
            10.,
        );
        let n = (width / 2.25).ceil() as usize;
        for k in 1..n {
            let p = a.lerp(b, k as f32 / n as f32);
            self.mesh.box3(
                p + y(height + 0.45),
                vec3(0.61, 0.45, 1.01),
                rotation,
                rgb(MARBLE),
                10.,
            );
            if k % 3 == 0 {
                self.mesh.box3(
                    p + y(height * 0.5 - 1.),
                    vec3(0.53, height * 0.5 + 0.31, 1.42),
                    rotation,
                    rgb(STONE),
                    10.,
                );
            }
        }
    }

    fn stronghold(&mut self, side: f32) {
        let crest = team(side);
        let at = |x: f32, z: f32| vec3((x + 77.) * side, 2.7, z);
        let mut block = |x, z, h, dx, dy, dz, tint| {
            self.mesh.box3(
                at(x, z) + y(h),
                vec3(dx, dy, dz),
                Quat::IDENTITY,
                rgb(tint),
                10.,
            )
        };
        // Stone floors, a woven runner in each arcade and a central lantern spine.
        block(76., 0., -0.11, 16., 0.125, 13., SLATE);
        for row in -12..=12 {
            for col in 0..31 {
                let x = 60.6 + col as f32 + 0.42 * (row & 1) as f32;
                let tile = if (row + col) % 2 == 0 {
                    0xc7bdaa
                } else {
                    0xb8b3a7
                };
                block(x, row as f32, 0.014, 0.492, 0.018, 0.492, tile);
            }
        }
        block(69.69, 0., 3.47, 9.31, 3.5, 3., STONE);
        for sign in [-1., 1.] {
            block(71., 8. * sign, 0.04, 11., 0.008, 1.67, crest.roof);
            for offset in [-1.51, 1.51] {
                block(71., 8. * sign + offset, 0.052, 11., 0.005, 0.05, GOLD);
            }
            for z in [2.95, 13.] {
                let (x, length) = if z < 5. { (69.69, 9.31) } else { (76., 16.) };
                for (height, depth, tint) in [
                    (0.23, 0.29, SLATE),
                    (0.58, 0.08, MARBLE),
                    (2.67, 0.07, GOLD),
                    (5.71, 0.17, crest.roof),
                ] {
                    block(x, z * sign, height, length, depth, 0.115, tint);
                }
            }
        }
        let back = at(93.2, 0.);
        self.wall(at(93.2, -14.), at(93.2, 14.), 9.5);
        self.spire(at(98., 0.), 4.25, crest);
        self.medallion(at(91.52, 0.) + y(4.9), Vec3::Z, 2.42, crest.glow);
        self.spire(at(63., 0.) + y(5.9), 2.39, crest);
        for x in [60.28, 79.12] {
            self.medallion(at(x, 0.) + y(3.82), Vec3::Z, 1.68, crest.glow);
        }
        for sign in [-1., 1.] {
            let z = sign * 14.18;
            self.wall(at(60.3, z), at(93., z), 6.7);
            self.wall(at(61.55, z), at(61.55, sign * 81.), 6.4);
            self.spire(at(62.5, sign * 16.3), 2.86, crest);
            self.spire(at(63., sign * 32.), 3.6, crest);
            self.spire(back + Vec3::Z * z, 3.45, crest);
            for x in [60.6, 66.5, 72.4, 78.3] {
                self.arch(at(x, 8. * sign) + y(3.28), Vec3::Z, 4.98, 0.47, 0.68);
                self.jewel(at(x, 8. * sign) + y(7.76), 0.33, crest.glow);
                for edge in [2.57, 13.43] {
                    let foot = at(x, edge * sign);
                    self.courses(
                        foot,
                        1.,
                        8,
                        &[
                            (0., 0.46, 0.74, 0.74, SLATE),
                            (0.46, 0.62, 0.68, 0.48, GOLD),
                            (0.62, 3.04, 0.48, 0.41, MARBLE),
                            (3.04, 3.35, 0.54, 0.71, SLATE),
                        ],
                    );
                    self.jewel(
                        foot + y(2.42) + Vec3::Z * (sign * if edge < 5. { 0.56 } else { -0.56 }),
                        0.18,
                        crest.glow,
                    );
                }
            }
            for x in [82.3, 87., 91.4] {
                self.pennant(at(x, sign * 12.25) + y(3.85), 1.15, crest.cloth);
                self.jewel(at(x, sign * 12.5) + y(2.17), 0.29, crest.glow);
            }
            self.pennant(at(91., sign * 4.7) + y(3.82), 1.46, crest.cloth);
        }
        let court = at(keep::FLAG - 77., 0.);
        for (radius, tint) in [
            (5.3, crest.roof),
            (4.9, GOLD),
            (4.76, MARBLE),
            (3.42, crest.roof),
        ] {
            self.mesh
                .ring(court + y(0.065), radius, 0.095, rgb(tint), 10., 48);
        }
        for i in 0..12 {
            let dir = radial(TAU * i as f32 / 12.);
            self.mesh.tube(
                court + y(0.063) + dir * 2.48,
                court + y(0.063) + dir * 4.15,
                0.105,
                0.012,
                rgb(GOLD),
                2.,
                5,
            );
        }
    }

    /// Stone arch built from individually beveled wedge silhouettes.
    pub(super) fn arch(&mut self, center: Vec3, axis: Vec3, radius: f32, depth: f32, band: f32) {
        let facing = axis.cross(Vec3::Y).normalize();
        let arc = |i: f32| {
            let (s, c) = (i * PI / 15.).sin_cos();
            axis * c + y(s)
        };
        for i in 0..15 {
            let a = arc(i as f32);
            let b = arc(i as f32 + 0.995);
            let cap = i == 7;
            let thickness = if cap { band * 1.33 } else { band };
            let offset = facing * (depth + if cap { 0.23 } else { 0. });
            let lo = center + a * radius;
            let hi = center + b * radius;
            let u = lo + thickness * a;
            let v = hi + thickness * b;
            for face in [offset, -offset] {
                let color = if cap {
                    GOLD
                } else if i % 2 == 0 {
                    MARBLE
                } else {
                    0xd4cebe
                };
                let (a, b) = if face.dot(facing) > 0. {
                    ([u, v], [hi, lo])
                } else {
                    ([v, u], [lo, hi])
                };
                self.mesh.quad(
                    a[0] + face,
                    a[1] + face,
                    b[0] + face,
                    b[1] + face,
                    rgb(color),
                    10.,
                );
            }
            self.mesh.quad(
                lo - offset,
                lo + offset,
                hi + offset,
                hi - offset,
                rgb(STONE),
                10.,
            );
            self.mesh.quad(
                u + offset,
                u - offset,
                v - offset,
                v + offset,
                rgb(MARBLE),
                10.,
            );
        }
    }

    fn medallion(&mut self, center: Vec3, axis: Vec3, radius: f32, color: u32) {
        for (n, angle, size) in [(32, 0., 1.), (32, 0., 0.92), (24, 0.8, 0.71)] {
            let basis = Quat::from_rotation_y(angle) * axis;
            let point = |i: i32| {
                let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
                center + (basis * c + y(s)) * radius * size
            };
            for i in 0..n {
                self.mesh.tube(
                    point(i),
                    point(i + 1),
                    radius * 0.028,
                    radius * 0.028,
                    rgb(GOLD),
                    2.,
                    5,
                );
            }
        }
        for i in 0..8 {
            let (s, c) = (i as f32 * PI / 4.).sin_cos();
            let dir = axis * c + y(s);
            let from = center + dir * radius;
            let len = if i % 2 == 0 { 1.43 } else { 1.21 };
            self.mesh.tube(
                from,
                center + dir * radius * len,
                radius * 0.087,
                0.02,
                rgb(GOLD),
                2.,
                5,
            );
            self.jewel(from, radius * 0.095, color);
        }
        self.jewel(center, radius * 0.53, color);
    }

    fn observatory(&mut self, side: f32) {
        // Interrupted arcades give the two approaches different silhouettes.
        let wall = vec3(16. * side, 13., side * 121.);
        for i in -4..=4 {
            let foot = wall + Vec3::X * (i as f32 * side * 13.);
            let intact = !matches!(i, -3 | 3);
            let height = if intact { 8.2 } else { 3.5 };
            self.colonnade(foot, height);
            if matches!(i, -2..=1) {
                let span = foot + Vec3::X * (6.5 * side);
                self.arch(span + y(8.2), Vec3::X, 5.61, 1.05, 1.42);
                self.mesh.box3(
                    span + y(15.67),
                    vec3(6.58, 0.43, 1.3),
                    Quat::IDENTITY,
                    rgb(MARBLE),
                    10.,
                );
                self.mesh.box3(
                    span + y(16.23),
                    vec3(6.58, 0.13, 1.34),
                    Quat::IDENTITY,
                    rgb(GOLD),
                    2.,
                );
            }
        }
        self.medallion(wall + y(22.4), Vec3::X, 5.26, 0xffedbb);
        let temple = vec3(side * 154., 2., 0.);
        for i in -3..=3 {
            let p = temple + Vec3::Z * (i as f32 * 11.);
            let height = if i == 0 { 16. } else { 9. };
            self.colonnade(p, height);
            if i < 3 {
                self.arch(p + Vec3::Z * 5.5 + y(9.), Vec3::Z, 4.52, 1., 0.95);
            }
            self.pennant(p + y(height + 0.9), 2.04, team(side).cloth);
        }
        self.medallion(temple + y(22.), Vec3::Z, 4.34, team(side).glow);
    }

    fn colonnade(&mut self, foot: Vec3, height: f32) {
        self.courses(
            foot,
            1.,
            10,
            &[
                (-3.8, 0.6, 1.78, 1.66, STONE),
                (0.6, 1.02, 1.71, 1.28, MARBLE),
                (1.02, 1.25, 1.32, 1.32, GOLD),
                (1.25, height - 0.47, 1.17, 0.98, MARBLE),
                (height - 0.47, height - 0.27, 1.1, 1.1, GOLD),
                (height - 0.27, height + 0.29, 1.04, 1.72, STONE),
                (height + 0.29, height + 0.68, 1.71, 1.71, MARBLE),
            ],
        );
        self.mesh.box3(
            foot + y(height + 0.82),
            vec3(1.55, 0.15, 1.55),
            Quat::IDENTITY,
            rgb(GOLD),
            2.,
        );
    }
}

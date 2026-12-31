use super::*;

fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let s = b - a;
    (p - a - s * ((p - a).dot(s) / s.length_squared()).clamp(0., 1.)).length()
}

/// Signed distance to the dirt lanes. Negative numbers lie inside.
pub(super) fn road(mode: Mode, p: Vec2) -> f32 {
    let (x, z) = (p.x, p.y);
    let mut center = (z - 2.2 * (x * 0.135).sin() * fade(47., 24., x.abs())).abs() - 2.05;
    if x.abs() > 40. {
        let court = memorial::center(p);
        center = center
            .min(p.distance(court) - 4.36)
            .min(segment(p, court, vec2(47. * x.signum(), 0.)) - 1.11);
    }
    match mode {
        Mode::Flags => {
            if x.abs() > 48. {
                let p = p.abs();
                return (segment(p, vec2(48., 0.), vec2(58., 8.)).min(segment(
                    p,
                    vec2(58., 8.),
                    vec2(82., 8.),
                )) - 2.8)
                    .min(p.distance(vec2(86., 0.)) - 6.8);
            }
            let side = 24. * (1. - (x / 48.).powi(2)).max(0.);
            let branch = (z.abs() - side).abs() - 1.47;
            center
                .min(branch)
                .min(vec2(x.abs() - 48., z).length() - 4.7)
        }
        Mode::Bases => {
            let side = if z < 0. {
                vec2(-3., -24.)
            } else {
                vec2(3., 24.)
            };
            let west = vec2(-36., 0.);
            let east = vec2(36., 0.);
            let outer = segment(p, west, side).min(segment(p, east, side));
            center
                .min(outer - 1.45)
                .min(segment(p, Vec2::ZERO, side) - 1.65)
                .min(p.distance(side) - 5.)
                .min(p.length() - 5.)
                .min(vec2(x.abs() - 36., z).length() - 5.)
        }
    }
}

fn roughness(p: Vec2) -> f32 {
    0.5 + 0.19 * (p.x * 0.52 + (p.y * 0.83).cos()).cos()
        + 0.15 * (p.x * 0.29 + p.y * 0.27).sin()
        + 0.12 * (p.x * 0.11 - p.y * 0.44).cos()
}

impl Arena {
    fn earth_color(&self, p: Vec2, h: f32, rng: &mut Rng) -> Vec3 {
        let v = roughness(p);
        let turf = if self.autumn() {
            rgb(0x749951).lerp(rgb(0xc6ce61), v)
        } else {
            rgb(0x3a9962).lerp(rgb(0xadd960), v)
        };
        let dust = rgb(0xb99068).lerp(rgb(0xf9e2aa), v);
        let lane = road(self.mode, p) + rng.range(-0.32, 0.32) + 0.61 * v - 0.31;
        let grass = dust.lerp(turf, fade(-0.72, 0.87, lane));
        let shore = rgb(0xc9dbac).lerp(rgb(0x658d84), fade(0.05, -0.26, h));
        let color = shore.lerp(grass, fade(0.03, 0.57, h));
        let edge = (p.x.abs() - 60.).max(p.y.abs() - 38.);
        (color.lerp(rgb(0x476952), fade(1., 22., edge)) * rng.range(0.95, 1.04)).min(Vec3::ONE)
    }

    pub(super) fn land(&mut self) {
        let mut rng = Rng(0xc91c_4f32);
        let density = if self.level == 0 { 1i32 } else { 2 };
        let nx = if self.autumn() { 84 } else { 98 } * density;
        let nz = 66 * density;
        let stride = (2 * nx + 1) as u32;
        for j in -nz..=nz {
            for i in -nx..=nx {
                let p = vec2(i as f32, j as f32) / density as f32;
                let position = self.at(p);
                let slope = |axis| ground(self.mode, p - axis) - ground(self.mode, p + axis);
                let normal = vec3(slope(Vec2::X * 0.5), 1., slope(Vec2::Y * 0.5)).normalize();
                let tint = self.earth_color(p, position.y, &mut rng);
                let a = self.mesh.vertex(position, normal, tint, 9.);
                if i < nx && j < nz {
                    self.mesh.indices.extend([
                        a,
                        a + stride,
                        a + 1,
                        a + 1,
                        a + stride,
                        a + stride + 1,
                    ]);
                }
            }
        }

        // Water is clipped by the actual terrain. Drop tiles away from the shore.
        for j in -31..31 {
            for i in -41..41 {
                let cell = vec2(i as f32, j as f32) * 2.;
                if ground(self.mode, cell + Vec2::ONE) > 0.66 {
                    continue;
                }
                let a = self.mesh.vertices.len() as u32;
                for offset in [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X] {
                    let p = cell + offset * 2.;
                    let depth = fade(-0.25, 0.07, ground(self.mode, p));
                    let color = rgb(0x229db2).lerp(rgb(0x99ecdc), depth);
                    self.mesh
                        .vertex(horizontal(p) + Vec3::Y * WATER, Vec3::Y, color, 6.);
                }
                self.mesh.indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
            }
        }
        self.paving();
        self.border();
    }

    fn paving(&mut self) {
        // Flat irregular inset slabs on the approach to each flag or shrine.
        let mut rng = Rng(0x8c36_bac7);
        for j in -56..=56 {
            for i in -74..=74 {
                let p = vec2(i as f32 * 0.84 + (j & 1) as f32 * 0.42, j as f32 * 0.6);
                let lane = road(self.mode, p);
                if lane > 0.35 || p.distance_squared(memorial::center(p)) < 3.88 * 3.88 {
                    continue;
                }
                let near = match self.mode {
                    Mode::Flags => vec2(p.x.abs() - 48., p.y).length(),
                    Mode::Bases => p
                        .length()
                        .min(vec2(p.x.abs() - 36., p.y).length())
                        .min((p - vec2(3., 24.) * p.y.signum()).length()),
                };
                if ground(self.mode, p) < 0.17 || rng.unit() > 0.055 + 0.93 * fade(9., 3., near) {
                    continue;
                }
                let w = if near < 7. {
                    0.398
                } else {
                    rng.range(0.12, 0.34)
                };
                let h = w * 0.69;
                let mut corner =
                    |dx, dz| self.at(p + vec2(dx, dz) + rng.disk(0.02)) + Vec3::Y * 0.028;
                let corners = [corner(-w, -h), corner(-w, h), corner(w, h), corner(w, -h)];
                let tint = rgb(0xb6a48e).lerp(rgb(0xe5d6bd), rng.unit());
                let inset = corners.map(|v| v.lerp(self.at(p), 0.061) + Vec3::Y * 0.014);
                self.mesh
                    .quad(inset[0], inset[1], inset[2], inset[3], tint, 10.);
                for j in 0..4 {
                    let k = (j + 1) % 4;
                    self.mesh
                        .quad(corners[j], corners[k], inset[k], inset[j], tint * 0.87, 10.);
                }
            }
        }

        // Gravel clusters outline the banks and blend paths into the grass.
        let count = [1400, 3800, 7000][self.level as usize];
        for _ in 0..count {
            let p = vec2(rng.range(-60., 60.), rng.range(-38., 38.));
            let start = self.at(p);
            let bank = start.y < 0.31;
            if !bank && road(self.mode, p).abs() > 1.08 {
                continue;
            }
            let tint = if bank { rgb(0x638f88) } else { rgb(0xb5926d) };
            for _ in 0..3 {
                let radius = if bank {
                    rng.range(0.08, 0.35)
                } else {
                    rng.range(0.035, 0.15)
                };
                let center = self.at(p + rng.disk(0.47));
                let rot = Quat::from_rotation_y(rng.range(0., TAU));
                self.mesh.sphere(
                    center,
                    vec3(1., 0.45, 0.78) * radius,
                    rot,
                    tint * rng.range(0.8, 1.31),
                    10.,
                    5,
                );
            }
        }
    }

    fn border(&mut self) {
        // Mark the safe region with a continuous, low curb and inlaid gold studs.
        for axis in [Vec2::X, Vec2::Y] {
            let side = axis.perp();
            let n = if axis == Vec2::X { 60 } else { 38 };
            for sign in [-1., 1.] {
                let edge = side * (98.22 - n as f32) * sign;
                for i in -n..n {
                    let p = edge + axis * i as f32;
                    if !self.autumn() && axis == Vec2::Y && p.y.abs() < 14. {
                        continue;
                    }
                    let a = self.at(p);
                    let b = self.at(p + axis);
                    let delta = b - a;
                    self.mesh.box3(
                        (a + b) * 0.5,
                        vec3(delta.length() * 0.496, 0.14, 0.17),
                        Quat::from_rotation_arc(Vec3::X, delta.normalize()),
                        rgb(0xb7b5a1),
                        10.,
                    );
                    if i % 4 == 0 {
                        let c = a + Vec3::Y * 0.12;
                        self.mesh
                            .tube(c, c + Vec3::Y * 0.22, 0.2, 0.14, rgb(0x966849), 2., 6);
                        self.mesh.tube(
                            c + Vec3::Y * 0.22,
                            c + Vec3::Y * 0.39,
                            0.14,
                            0.02,
                            rgb(0xffcf77),
                            3.,
                            6,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn mountains(&mut self) {
        let mut rng = Rng(0x627f_1d72);
        // Interleaved ridge rings keep the horizon covered even from the map corners.
        for layer in 0..3 {
            let n = 42 + layer * 6;
            for i in 0..n {
                let theta = TAU * (i as f32 + rng.unit() * 0.66) / n as f32;
                let r = radial(theta);
                let jitter = rng.range(0., 11.);
                let radius = rng.range(23., 35.) + 7. * layer as f32;
                // Project the padded play rectangle onto the direction of the
                // peak. Even the widest foot stays behind that support plane.
                let border = (if self.autumn() { 62. } else { 96. }) * r.x.abs() + 40. * r.z.abs();
                let pos = r * (border + radius * 1.22 + layer as f32 * 26. + jitter);
                let elevation = rng.range(14., 29.) + layer as f32 * rng.range(5., 26.);
                let offset = horizontal(rng.disk(radius * 0.33));
                let mut prev = [Vec3::ZERO; 14];
                for band in 0..=7 {
                    let v = band as f32 / 7.;
                    let center = pos + Vec3::Y * (elevation * v - 4.) + offset * v;
                    let width = radius * (1. - v).powf(0.84);
                    let mut row = [Vec3::ZERO; 14];
                    for (k, vertex) in row.iter_mut().enumerate() {
                        let radial = radial(k as f32 * TAU / 14. + v * 0.38);
                        let relief = if k % 2 == 0 { 1. } else { 0.82 };
                        *vertex = center
                            + radial * (width * rng.range(0.87, 1.2) * relief)
                            + Vec3::Y * (rng.range(-0.055, 0.055) * elevation * (1. - v));
                    }
                    if band > 0 {
                        for k in 0..14 {
                            let j = (k + 1) % 14;
                            let stone = [0x658a83, 0x63859d, 0x6682a2][layer];
                            let mut color = rgb(stone) * rng.range(0.88, 1.13);
                            if row[k].y > rng.range(31., 44.) {
                                color = rgb(0xe2f2ff);
                            } else if layer == 0 && band < 4 && rng.unit() < 0.56 {
                                color = rgb(if self.autumn() { 0x889062 } else { 0x548673 });
                            }
                            self.mesh.tri(prev[k], row[k], prev[j], color, 10.);
                            if band < 7 {
                                self.mesh.tri(row[k], row[j], prev[j], color, 10.);
                            }
                        }
                    }
                    prev = row;
                }
            }
        }
    }
}

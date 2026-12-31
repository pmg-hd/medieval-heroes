use super::terrain::road;
use super::*;

fn blade(
    mesh: &mut Mesh,
    root: Vec3,
    facing: Vec3,
    width: f32,
    apex: Vec3,
    color: Vec3,
    curved: bool,
) {
    let side = facing.cross(Vec3::Y) * width;
    let normal = (Vec3::Y + facing * 0.42).normalize();
    let shade = color * vec3(0.54, 0.67, 0.69);
    let i = mesh.vertex(root - side, normal, shade, 5.);
    mesh.vertex(root + side, normal, shade, 5.);
    if curved {
        let middle = root + (apex - root) * vec3(0.29, 0.6, 0.29);
        let midtone = shade.lerp(color, 0.66);
        mesh.vertex(middle - side * 0.61, normal, midtone, 5.45);
        mesh.vertex(middle + side * 0.61, normal, midtone, 5.45);
        mesh.vertex(apex, Vec3::Y, (color * 1.04).min(Vec3::ONE), 5.99);
        mesh.indices
            .extend([i, i + 1, i + 2, i + 2, i + 1, i + 3, i + 2, i + 3, i + 4]);
    } else {
        mesh.vertex(apex, normal, color.min(Vec3::ONE), 5.99);
        mesh.indices.extend([i, i + 1, i + 2]);
    }
}

/// Place a low-poly flower on a bendable stem. Petals and stem both carry
/// the grass-tip weight so they react together to wind and the player.
fn flower(mesh: &mut Mesh, root: Vec3, flower: Vec3, tint: Vec3, rng: &mut Rng) {
    let facing = radial(TAU * rng.unit());
    let bent = flower + facing * 0.054;
    let side = facing * 0.011;
    let stalk = rgb(0x6f9d47);
    let a = mesh.vertex(root - side, Vec3::Y, stalk, 5.);
    mesh.vertex(root + side, Vec3::Y, stalk, 5.);
    mesh.vertex(bent, Vec3::Y, stalk, 5.99);
    mesh.indices.extend([a, a + 1, a + 2]);
    let width = rng.range(0.052, 0.108);
    let n = (Vec3::Y + 0.56 * facing).normalize();
    let base = mesh.vertex(bent, n, rgb(0xffc349), 5.99);
    for k in 0..10 {
        let dir = radial(k as f32 * TAU * 0.1);
        let len = width * if k % 2 == 0 { 1. } else { 0.42 };
        let delta = (dir + Vec3::Y * (0.22 - n.dot(dir))) * len;
        let id = mesh.vertex(bent + delta, n, tint, 5.99);
        mesh.indices
            .extend([base, if k == 9 { base + 1 } else { id + 1 }, id]);
    }
}

impl Arena {
    pub(super) fn meadow(&mut self) {
        let mut rng = Rng(0x242e_4a71);
        let clusters = [31_000, 88_000, 161_000][self.level as usize];
        let palette = if self.autumn() {
            [rgb(0x72a74f), rgb(0xe9d766), rgb(0xffdc7f)]
        } else {
            [rgb(0x3ca361), rgb(0xc0eb58), rgb(0xfeee95)]
        };
        for _ in 0..clusters {
            let p = bounds(self.mode) * vec2(rng.range(-1., 1.), rng.range(-1., 1.));
            let lane = road(self.mode, p);
            if lane < rng.range(-0.66, 0.6) {
                continue;
            }
            let root = self.at(p);
            if root.y < -0.095 {
                continue;
            }

            // Patch boundaries meander independently of the terrain contours.
            let v = (p.x * 0.41 + 0.6 * (p.y * 1.35).sin()).sin() * 0.35
                + (p.y * 0.31 - p.x * 0.18).cos() * 0.21
                + (p.x * 0.18 + p.y * 0.51).sin() * 0.44;
            let green = (0.51 + v * 0.47 + rng.range(-0.25, 0.25)).clamp(0., 1.);
            let grass = palette[0].lerp(palette[1], green);
            let bank = 1. - fade(0., 0.46, root.y);
            let tall = fade(0.49, 0.91, v).max(bank);
            let length =
                (rng.range(0.17, 0.38) + tall * 0.43) * (0.48 + 0.52 * fade(-0.5, 2.3, lane));
            let angle = TAU * rng.unit();
            let fan = if self.level == 0 { 2 } else { 3 };
            for k in 0..fan {
                let facing = radial(angle + 2.1 * k as f32);
                let h = length * rng.range(0.67, 1.19);
                let foot = root - 0.034 * Vec3::Y + facing * 0.057;
                let apex = foot + Vec3::Y * h + facing * (h * rng.range(0.21, 0.65));
                let width = (0.022 + h * 0.059) * [1.58, 1.3, 1.][self.level as usize];
                let wheat = if tall > 0.5 && rng.unit() < 0.39 {
                    0.56
                } else {
                    0.
                };
                blade(
                    &mut self.mesh,
                    foot,
                    facing,
                    width,
                    apex,
                    grass.lerp(palette[2], wheat),
                    k == 0 && self.level == 2 && h > 0.18,
                );
            }
        }

        // Color drifts of clustered wildflowers and taller iris plants by water.
        let flowers = if self.autumn() {
            [0xfffcbe, 0xff7145, 0xffeeca, 0xffb429, 0xdab6ff]
        } else {
            [0xfffded, 0x96b9ff, 0xfffef8, 0xffd64b, 0xfda7ce]
        };
        let count = [210, 560, 930][self.level as usize];
        for patch in 0..count {
            let center = bounds(self.mode) * vec2(rng.range(-1., 1.), rng.range(-1., 1.));
            let tint = rgb(flowers[patch % flowers.len()]);
            for _ in 0..10 {
                let p = center + rng.disk(1.3);
                let root = self.at(p);
                if root.y < 0.015 || road(self.mode, p) < 0.28 {
                    continue;
                }
                let height = if root.y < 0.35 {
                    rng.range(0.54, 0.83)
                } else {
                    rng.range(0.26, 0.51)
                };
                flower(
                    &mut self.mesh,
                    root - Vec3::Y * 0.035,
                    root + Vec3::Y * height,
                    tint,
                    &mut rng,
                );
            }
        }
    }

    pub(super) fn groves(&mut self) {
        let mut rng = Rng(0x1929_514c);
        for (index, &(x, z, r)) in field(self.mode).iter().enumerate() {
            let foot = self.at(vec2(x, z));
            if !(12..20).contains(&index) {
                let hue = self.crown_color(index / 2);
                self.tree(foot, r * 15., hue, true, &mut rng);
                for j in 0..6 {
                    let spread = radial(j as f32 * TAU / 6. + rng.unit()) * r;
                    let size = vec3(0.54, 0.41, 0.39) * rng.range(0.65, 1.1);
                    self.lobe(
                        foot + spread + Vec3::Y * 0.24,
                        size,
                        rgb(0x77b446),
                        false,
                        &mut rng,
                    );
                }
            } else if index < 16 {
                self.crag(foot, vec3(r, r * 1.23, r), &mut rng);
            } else {
                self.marker(foot, r, index);
            }
        }
    }

    pub(super) fn exterior(&mut self) {
        let count = [63, 106, 144][self.level as usize];
        for i in 0..count {
            let mut rng = Rng(0x5cd3_54be ^ (i as u32).wrapping_mul(0x78ba_3121));
            let mut p = vec2(
                rng.range(-157., 157.),
                bounds(self.mode).y + rng.range(9., 23.),
            );
            if i % 3 == 0 {
                p = vec2(
                    rng.range(155., 165.) + if self.autumn() { 0. } else { 30. },
                    rng.range(-104., 104.),
                );
                if p.y.abs() < 17. {
                    continue;
                }
                p.x *= if rng.unit() < 0.5 { -1. } else { 1. };
            }
            p.y *= if rng.unit() < 0.5 { -1. } else { 1. };
            if p.distance_squared(atmosphere::mill_site(self.mode, p.y.signum())) < 9. * 9. {
                continue;
            }
            let foot = self.at(p);
            if i % 4 == 0 {
                let hue = self.crown_color(i / 4);
                let height = rng.range(8., 15.);
                self.tree(foot, height, hue, false, &mut rng);
            } else {
                let height = rng.range(6., 17.);
                self.fir(foot, height, &mut rng);
            }
        }
        let mut rng = Rng(0x1f53_a672);
        for i in 0..180 {
            let s = if i % 2 == 0 { 1. } else { -1. };
            let p = if i % 3 == 0 {
                vec2(
                    s * (rng.range(153., 162.) + if self.autumn() { 0. } else { 30. }),
                    rng.range(-104., 104.),
                )
            } else {
                vec2(
                    rng.range(-157., 157.),
                    s * (bounds(self.mode).y + rng.range(8., 17.)),
                )
            };
            let r = rng.range(1.6, 4.8);
            if p.distance_squared(atmosphere::mill_site(self.mode, p.y.signum())) < (r + 4.).powi(2)
            {
                continue;
            }
            let foot = self.at(p);
            if i % 3 == 0 {
                self.lobe(
                    foot + Vec3::Y * 0.45,
                    vec3(r, r * 0.48, r),
                    rgb(0x609641),
                    false,
                    &mut rng,
                );
            } else {
                self.crag(foot - Vec3::Y, vec3(r, rng.range(2.4, 7.6), r), &mut rng);
            }
        }
    }

    fn crown_color(&self, i: usize) -> Vec3 {
        let shades = if self.autumn() {
            [0xf4a02f, 0xe8612c, 0xffcd40, 0xe34b35, 0xeeba51, 0xfe9338]
        } else {
            [0x7fca45, 0xffabcd, 0x5bc66a, 0x94d439, 0x7dcb46, 0xf9a9bd]
        };
        rgb(shades[i % shades.len()])
    }

    fn trunk(&mut self, foot: Vec3, height: f32, bend: Vec3, bark: Vec3, rng: &mut Rng) {
        let mut profile = [0.; 27];
        for (j, ridge) in profile.iter_mut().enumerate() {
            // Interleaved grooves run up the trunk and taper toward the crown.
            *ridge = if j % 3 == 0 {
                rng.range(-0.26, -0.12)
            } else {
                rng.range(0.02, 0.14)
            };
        }
        for (row, (h, width)) in [
            (-0.05, 0.064),
            (0.02, 0.05),
            (0.11, 0.039),
            (0.25, 0.033),
            (0.36, 0.031),
            (0.47, 0.029),
            (0.58, 0.023),
            (0.72, 0.009),
        ]
        .into_iter()
        .enumerate()
        {
            let position = foot + Vec3::Y * (height * h) + bend * (h / 0.58).powi(2);
            let sides = profile.len() as u32;
            for (j, &ridge) in profile.iter().enumerate() {
                let theta = TAU * j as f32 / sides as f32 + h * 1.64 + rng.range(-0.06, 0.06);
                let n = radial(theta);
                let radius = height * width * (1. + ridge * (0.83 - h));
                let c = bark * (1. + ridge * 1.45 + rng.range(-0.076, 0.076));
                let a = self.mesh.vertex(position + n * radius, n, c, 0.);
                let b = if j + 1 == profile.len() {
                    a + 1 - sides
                } else {
                    a + 1
                };
                if row > 0 {
                    self.mesh
                        .indices
                        .extend([a - sides, a, b - sides, b - sides, a, b]);
                }
            }
        }
    }

    fn tree(&mut self, foot: Vec3, height: f32, hue: Vec3, near: bool, rng: &mut Rng) {
        let h = Vec3::Y * height;
        let bark = rgb(if self.autumn() { 0x754033 } else { 0x785042 });
        let bend = horizontal(rng.disk(height * 0.084));
        let knee = foot + h * 0.25 + bend * 0.32;
        let crown = foot + h * 0.58 + bend;
        if near {
            self.trunk(foot, height, bend, bark, rng);
            // Flared root ridges help the trunk settle onto sloping land.
            for i in 0..7 {
                let spread = radial(i as f32 * TAU / 7.) * (height * rng.range(0.09, 0.15));
                let end = self.at(vec2(foot.x + spread.x, foot.z + spread.z)) - Vec3::Y * 0.08;
                self.mesh.tube(
                    foot + Vec3::Y * rng.range(0.49, 0.93),
                    end,
                    height * 0.027,
                    0.036,
                    bark,
                    0.,
                    6,
                );
            }
        } else {
            self.mesh.tube(
                foot - Vec3::Y * 0.52,
                knee,
                height * 0.053,
                height * 0.033,
                bark,
                0.,
                8,
            );
            self.mesh
                .tube(knee, crown, height * 0.034, height * 0.023, bark, 0., 8);
        }
        let count = if near { 8 } else { 5 };
        for i in 0..count {
            let phase = (i as f32 + rng.range(0., 0.36)) * TAU / count as f32;
            let dir = radial(phase);
            let width = height * rng.range(0.17, 0.36);
            let branch = knee.lerp(crown, rng.range(0.37, 0.92));
            let elbow = branch + dir * (width * rng.range(0.43, 0.63)) + h * rng.range(0.08, 0.15);
            let end = foot + dir * width + h * rng.range(0.68, 0.91);
            self.mesh
                .tube(branch, elbow, height * 0.022, height * 0.015, bark, 0., 6);
            self.mesh
                .tube(elbow, end, height * 0.016, height * 0.006, bark, 0., 6);
            let scale = height * rng.range(0.17, 0.235);
            let color = hue * rng.range(0.86, 1.04);
            self.lobe(end, vec3(1.2, 0.64, 1.08) * scale, color, near, rng);
            if near {
                let fork = radial(phase + 0.64) * (height * rng.range(0.14, 0.21));
                let tips = elbow + fork + h * rng.range(0.05, 0.12);
                self.mesh
                    .tube(elbow, tips, height * 0.014, 0.022, bark, 0., 5);
                self.lobe(tips, vec3(0.72, 0.45, 0.7) * scale, hue * 0.9, false, rng);
                // Small drooping leaf clusters break up the silhouette below the crown.
                for _ in 0..3 {
                    let place =
                        tips + horizontal(rng.disk(0.61 * scale)) - h * rng.range(0.012, 0.058);
                    self.lobe(
                        place,
                        vec3(0.37, 0.26, 0.36) * scale,
                        hue * rng.range(0.85, 1.04),
                        false,
                        rng,
                    );
                }
                let high = end + h * 0.082 + horizontal(rng.disk(scale * 0.38));
                self.lobe(
                    high,
                    vec3(0.84, 0.69, 0.72) * scale,
                    hue.lerp(rgb(0xffdf67), 0.125),
                    false,
                    rng,
                );
            }
        }
        self.lobe(
            foot + h * 0.86 + bend,
            vec3(0.32, 0.235, 0.29) * height,
            hue.lerp(rgb(0xffe68c), 0.13),
            near,
            rng,
        );
    }

    /// Irregular canopy volume with a dark, cool underside. The triangular
    /// leaf sprays around the silhouette catch the same wind as the canopy.
    fn lobe(&mut self, center: Vec3, size: Vec3, tint: Vec3, near: bool, rng: &mut Rng) {
        let (lat, lon) = if near { (7, 12) } else { (4, 7) };
        let shift = rng.unit() * TAU;
        for j in 0..=lat {
            let (r, h) = (PI * j as f32 / lat as f32).sin_cos();
            for i in 0..lon {
                let dir = radial(shift + TAU * (i as f32 + 0.5 * (j & 1) as f32) / lon as f32);
                let outward = dir * r + Vec3::Y * h;
                let scale = if j == 0 || j == lat {
                    1.
                } else {
                    rng.range(0.86, 1.14)
                };
                let pos = center + outward * size * scale;
                let n = (outward + Vec3::Y * 0.3).normalize();
                let shade = vec3(0.49, 0.54, 0.69).lerp(vec3(1.18, 1.13, 0.95), 0.5 + h * 0.5);
                let color = (tint * shade * rng.range(0.93, 1.08)).min(Vec3::ONE);
                let a = self.mesh.vertex(pos, n, color, 7.);
                let b = if i == lon - 1 { a + 1 - lon } else { a + 1 };
                if j > 0 {
                    self.mesh
                        .indices
                        .extend([a - lon, b - lon, a, a, b - lon, b]);
                }
            }
        }
        if near {
            let count = [34, 86, 168][self.level as usize];
            for _ in 0..count {
                let h = rng.range(-0.64, 0.8);
                let direction = radial(TAU * rng.unit());
                let offset = h * Vec3::Y + direction * (1. - h * h).sqrt();
                let root = center + offset * size * rng.range(0.86, 1.08);
                let len = size.x * rng.range(0.095, 0.23);
                let side = direction.cross(Vec3::Y) * len;
                let tip = root + (direction + Vec3::Y * rng.range(-0.9, 0.5)) * len;
                let tint = tint.lerp(rgb(0xffee8e), rng.range(0.05, 0.35)) * (0.93 + h * 0.19);
                let n = (offset + Vec3::Y).normalize();
                let a = self
                    .mesh
                    .vertex(root - side * 0.49, n, tint.min(Vec3::ONE), 7.);
                self.mesh
                    .vertex(root + side * 0.49, n, tint.min(Vec3::ONE), 7.);
                self.mesh.vertex(tip, n, (tint * 1.08).min(Vec3::ONE), 7.);
                self.mesh.indices.extend([a, a + 1, a + 2]);
            }
        }
    }

    fn fir(&mut self, foot: Vec3, height: f32, rng: &mut Rng) {
        let h = Vec3::Y * height;
        self.mesh.tube(
            foot - Vec3::Y,
            foot + h * 0.6,
            height * 0.034,
            0.13,
            rgb(0x715247),
            0.,
            6,
        );
        let tint = rgb(0x22675d).lerp(rgb(0x81a953), rng.unit());
        // Staggered layers of drooping, ridged boughs. The shaded undersides
        // let the distant tree line keep its shape when dynamic shadows fade.
        let tier_count = [4, 6, 7][self.level as usize];
        let fronds = [6, 8, 10][self.level as usize];
        for j in 0..tier_count {
            let t = j as f32 / (tier_count - 1) as f32;
            let r = (0.194 - t * 0.121) * height;
            let center = foot + h * (0.23 + 0.59 * t);
            let top = center + h * (0.32 - 0.115 * t);
            let shift = TAU * rng.unit();
            let shade = tint * (0.74 + 0.38 * t);
            for i in 0..fronds {
                let theta = shift + TAU * i as f32 / fronds as f32;
                let direction = radial(theta);
                let tip =
                    center + direction * (r * rng.range(0.86, 1.22)) + h * rng.range(-0.057, 0.02);
                let midpoint = center + direction * (0.56 * r) + h * (0.126 - 0.06 * t);
                let side = direction.cross(Vec3::Y) * (r * 0.45);
                let left = center + direction * (r * 0.56) + side;
                let right = left - side * 2.;
                let highlight = shade * rng.range(0.96, 1.16);
                self.mesh.tri(tip, midpoint, left, highlight, 7.);
                self.mesh.tri(tip, right, midpoint, shade, 7.);
                self.mesh.tri(midpoint, top, left, highlight, 7.);
                self.mesh.tri(midpoint, right, top, shade, 7.);
                self.mesh.quad(tip, left, center, right, shade * 0.69, 7.);
            }
        }
    }

    fn crag(&mut self, foot: Vec3, size: Vec3, rng: &mut Rng) {
        let mut previous = [Vec3::ZERO; 7];
        let stone = rgb(if self.autumn() { 0x988675 } else { 0x808997 });
        let shift = rng.unit() * TAU;
        let lean = horizontal(rng.disk(0.19));
        for (row, (height, width)) in [(-0.44, 1.), (0.39, 0.88), (0.78, 0.67), (0.91, 0.48)]
            .into_iter()
            .enumerate()
        {
            let mut ring = [Vec3::ZERO; 7];
            for (i, p) in ring.iter_mut().enumerate() {
                let d = radial(shift + i as f32 * TAU / 7.);
                let y = height + rng.range(-0.071, 0.071);
                *p = foot + size * (d * (width * rng.range(0.84, 1.11)) + (Vec3::Y + lean) * y);
            }
            for i in 0..7 {
                let j = (i + 1) % 7;
                let tint = stone * (0.78 + 0.11 * row as f32) * rng.range(0.94, 1.12);
                if row > 0 {
                    self.mesh
                        .quad(previous[i], ring[i], ring[j], previous[j], tint, 10.);
                }
                if row == 3 {
                    let moss = tint.lerp(rgb(0x92bb59), rng.range(0.24, 0.73));
                    self.mesh
                        .tri(ring[i], foot + size * (Vec3::Y + lean), ring[j], moss, 10.);
                }
            }
            previous = ring;
        }
    }
}

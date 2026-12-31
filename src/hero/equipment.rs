//! Equipment is generated around the animated grip and joints, so the same
//! ornaments follow all body sizes, sprint phases and combat poses.
use super::{Palette, Pose, motion::Motion, rig::Rig};
use crate::mesh::{Mesh, rgb};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

fn gold() -> Vec3 {
    rgb(0xf1be6a)
}
fn ink() -> Vec3 {
    rgb(0x25213e)
}

/// A faceted, elongated double pyramid. Vectors are the half-axes.
fn jewel(mesh: &mut Mesh, center: Vec3, x: Vec3, y: Vec3, z: Vec3, color: Vec3, material: f32) {
    for (a, b) in [(x, y), (y, -x), (-x, -y), (-y, x)] {
        mesh.tri(center + a, center + b, center + z, color, material);
        mesh.tri(center + b, center + a, center - z, color, material);
    }
}

fn drape(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    let female = p.female;
    let belt = rig.pivot[0] + Vec3::Y * if female { 0.044 } else { 0.075 };
    let at = |q: Vec3| m.bone[0].transform_point3(belt + q);
    let thigh = |joint: usize| {
        let dir = m.yaw.inverse() * m.bone[joint].transform_vector3(-Vec3::Y);
        (dir.z / (-dir.y).max(0.38)).clamp(-1.45, 1.65)
    };
    let left = thigh(5);
    let right = thigh(10);
    let sectors = if female { 12 } else { 10 };
    let samples = if p.detail { 6 } else { 2 };
    let rows: &[f32] = if p.detail {
        &[0., 0.12, 0.23, 0.46, 0.73, 0.90, 0.965, 1.]
    } else {
        &[0., 0.25, 0.89, 1.]
    };
    // The front opens on the male coat. Each panel carries a bowed, gilded
    // hem. Its forward reach follows both thigh slopes, including dashes.
    for panel in 0..sectors {
        if !female && (panel < 2 || panel >= sectors - 2) {
            continue;
        }
        for x in 0..samples {
            let a = (panel * samples + x) as f32;
            let point = |u: f32, t: f32| {
                let theta = u * TAU / (sectors * samples) as f32;
                let (s, c) = theta.sin_cos();
                let pleat = (PI * (u / samples as f32).fract()).sin();
                let back = (0.5 - 0.5 * c).powi(2);
                let length = if female { 0.215 } else { 0.305 }
                    + [0.075, 0.19, 0.25][p.class.min(2) as usize] * back
                    + 0.024 * pleat;
                let y = t * length;
                let flare = y * (if female { 0.33 } else { 0.27 }) + pleat * t * 0.017;
                let local_x = s * ((if female { 0.155 } else { 0.135 }) + flare);
                let side = (s * 0.88 + 0.5).clamp(0., 1.);
                let slope = if c > 0. {
                    left.max(right)
                } else {
                    left.min(right)
                };
                let own = right + (left - right) * side;
                let reach = (0.60 * slope + 0.40 * own) * (y - 0.04).max(0.);
                let thrust = if c > 0. { reach.max(0.) } else { reach.min(0.) };
                let extra = if c > 0. { 0.008 } else { -0.006 };
                let neck = 0.015 * (1. - t * 6.).max(0.);
                let radius = 0.111 - neck + extra + flare + thrust.abs() * 1.13;
                let z = c * radius - 0.035 * t * back;
                let wind = m.drape(s, t);
                let move_away = vec3(
                    wind.x * 0.26,
                    wind.y * 0.23 + wind.z.max(0.) * back * 0.14,
                    -wind.z * 0.31 * back,
                ) * t
                    * t;
                m.cloth_contact(at(vec3(local_x, -y, z) + move_away), vec3(s, 0., c), t * 3.)
            };
            for pair in rows.windows(2) {
                let (lo, hi) = (pair[0], pair[1]);
                let (color, kind) = if hi == 1. || (hi == 0.23 && p.detail) {
                    (gold(), 2.)
                } else if lo >= 0.89
                    || panel == 0
                    || panel == sectors - 1
                    || (!female && panel % 3 == 0)
                {
                    (paint.team, 0.)
                } else if panel % 2 == 0 {
                    (paint.cloth, 0.)
                } else {
                    (paint.cloth * 0.83, 0.)
                };
                mesh.quad(
                    point(a, lo),
                    point(a, hi),
                    point(a + 1., hi),
                    point(a + 1., lo),
                    color,
                    kind,
                );
            }
        }
    }
}

fn mantle(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    let top = rig.pivot[2] + vec3(0., -0.114, -0.105);
    let at = |pos| m.bone[1].transform_point3(top + pos);
    let (rows, cols): (usize, usize) = if p.detail { (20, 18) } else { (6, 8) };
    let width = if p.female { 0.145 } else { 0.176 };
    let length = [0.52, 0.69, 0.76][p.class.min(2) as usize];
    // Integrate along the warp threads. Each seam keeps its length, while
    // its tangent responds to the delayed motion of the three cape panels.
    let mut grid = [[Vec3::ZERO; 19]; 21];
    for i in 0..=cols {
        let u = 2. * i as f32 / cols as f32 - 1.;
        let span = length - 0.082 * u.abs() + 0.03 * (u * TAU).cos();
        let back = 0.282 + 0.052 * u * u;
        let segment = (span * span + back * back + 0.13 * 0.13 * u * u).sqrt() / rows as f32;
        let rest = back.atan2(span);
        let mut point = vec3(u * width, 0., 0.058 * u * u);
        grid[0][i] = at(point);
        for (j, row) in grid.iter_mut().enumerate().take(rows + 1).skip(1) {
            let t = (j as f32 - 0.5) / rows as f32;
            let wind = m.drape(u, t);
            let fold = (10. * u - 4. * t + 2.25 * p.time).sin();
            let trail = (7. * t - 4.6 * p.time + 2. * u).sin();
            let bend = (rest
                + 0.13 * (1. - 2. * t)
                + 0.10 * fold
                + wind.z * (0.36 + 0.61 * t)
                + t * (wind.y + 0.19 * trail + 0.105 * fold))
                .clamp(0.23, 1.29);
            let (s, c) = bend.sin_cos();
            let lateral = u * 0.13 / span + wind.x * (0.31 + t);
            point += vec3(lateral, -c, -s).normalize() * segment;
            row[i] = m.cloth_contact(at(point), -Vec3::Z, t * 5.);
        }
    }
    for j in 0..=rows {
        for i in 0..=cols {
            let position = grid[j][i];
            let dx = grid[j][(i + 1).min(cols)] - grid[j][i.saturating_sub(1)];
            let dy = grid[(j + 1).min(rows)][i] - grid[j.saturating_sub(1)][i];
            let uv = vec3(
                0.7505 + 0.249 * i as f32 / cols as f32,
                0.5005 + 0.249 * j as f32 / rows as f32,
                if p.team == 0 { 0.125 } else { 0.50 },
            );
            let id = mesh.vertex(position, dx.cross(dy).normalize_or(-Vec3::Z), uv, 15.);
            if j > 0 && i > 0 {
                let up = id - (cols + 1) as u32;
                mesh.indices.extend([up - 1, up, id, up - 1, id, id - 1]);
            }
        }
    }
    for side in [0, cols] {
        let at = grid[0][side];
        mesh.tube(
            at,
            at + m.yaw * vec3(0., 0., 0.061),
            0.022,
            0.023,
            paint.plate,
            2.,
            8,
        );
    }
}

fn plate(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    let segments = if p.detail { 16 } else { 6 };
    let torso = |point: Vec3| m.bone[1].transform_point3(point);
    for (s, arm, shin) in [(1., 3, 6), (-1., 8, 11)] {
        let shoulder = rig.pivot[arm];
        let center = shoulder + vec3(s * 0.024, -0.013, -0.004);
        let size = match p.class {
            0 => 0.105,
            1 => 0.072,
            _ => 0.093,
        };
        let shell = |u: f32, v: f32| {
            let spread = size * (v * 1.35).sin();
            let x = spread * u.cos();
            let y = size * (v * 1.46).cos() * 0.80 - 0.42 * x * s;
            torso(center + vec3(x, y, spread * 1.12 * u.sin()))
        };
        let layers = if p.detail { 5 } else { 3 };
        for i in 0..segments {
            let t = i as f32 * TAU / segments as f32;
            let end = (i + 1) as f32 * TAU / segments as f32;
            for row in 0..layers {
                let top = row as f32 / layers as f32;
                let low = (row + 1) as f32 / layers as f32;
                let paint = if row + 1 == layers {
                    gold()
                } else if row + 2 == layers {
                    paint.team
                } else {
                    paint.plate
                };
                if row == 0 {
                    mesh.tri(shell(t, top), shell(end, low), shell(t, low), paint, 2.);
                } else {
                    mesh.quad(
                        shell(t, top),
                        shell(end, top),
                        shell(end, low),
                        shell(t, low),
                        paint,
                        2.,
                    );
                }
            }
        }
        // The bracers cover the seam between the sleeves and the gloves.
        let elbow = rig.pivot[arm + 1];
        let wrist = rig.pivot[if s > 0. { 13 } else { 14 }];
        let cuff = |t: f32| m.bone[arm + 1].transform_point3(elbow.lerp(wrist, t));
        let radius = if p.female { 0.041 } else { 0.051 };
        let bands = if p.detail { 12 } else { 5 };
        mesh.tube(
            cuff(0.065),
            cuff(0.56),
            radius,
            radius * 0.83,
            paint.cloth,
            0.,
            bands,
        );
        mesh.tube(
            cuff(0.025),
            cuff(0.115),
            radius * 1.16,
            radius * 1.05,
            gold(),
            2.,
            bands,
        );
        mesh.tube(
            cuff(0.49),
            cuff(0.60),
            radius * 0.90,
            radius * 0.86,
            gold(),
            2.,
            bands,
        );
        let greave = |t: f32| {
            m.bone[shin]
                .transform_point3(rig.pivot[shin].lerp(rig.pivot[shin + 1], t) - Vec3::Z * 0.029)
        };
        let boot_radius = if p.female { 0.065 } else { 0.083 };
        // A tapered greave overlaps the boot and provides a mounting surface
        // for the crest. The raised lip follows the knee independently.
        let leather = rgb(0x282341);
        for (t, u, r0, r1) in [
            (0.15, 0.38, 1., 1.05),
            (0.38, 0.84, 1.05, 0.77),
            (0.84, 1.04, 0.77, 0.80),
        ] {
            mesh.tube(
                greave(t),
                greave(u),
                boot_radius * r0,
                boot_radius * r1,
                leather,
                0.,
                bands,
            );
        }
        mesh.tube(
            greave(0.858),
            greave(0.888),
            boot_radius * 0.80,
            boot_radius * 0.80,
            gold(),
            2.,
            bands,
        );
        mesh.tube(
            greave(0.136),
            greave(0.163),
            boot_radius * 1.02,
            boot_radius,
            gold(),
            2.,
            bands,
        );
        mesh.tube(
            greave(0.163),
            greave(0.22),
            boot_radius,
            boot_radius * 1.05,
            paint.cloth,
            0.,
            bands,
        );
        let normal = m.bone[shin].transform_vector3(Vec3::Z);
        let blade = m.bone[shin].transform_vector3(Vec3::Y);
        let width = m.bone[shin].transform_vector3(Vec3::X);
        jewel(
            mesh,
            greave(0.28) + normal * boot_radius,
            width * 0.035,
            blade * 0.088,
            normal * 0.019,
            paint.plate,
            2.,
        );
        if p.detail {
            jewel(
                mesh,
                greave(0.26) + normal * (boot_radius + 0.014),
                width * 0.016,
                blade * 0.032,
                normal * 0.008,
                paint.glow,
                3.,
            );
            let raised = |q: Vec3| torso(center + q * size);
            let tip = raised(vec3(s * 0.44, 0.62, 0.));
            jewel(
                mesh,
                tip,
                m.yaw * Vec3::X * 0.014,
                Vec3::Y * 0.037,
                m.yaw * Vec3::Z * 0.014,
                gold(),
                2.,
            );
            for i in 0..if p.class == 0 { 3 } else { 0 } {
                let shift = i as f32 * 0.043;
                let base = torso(center + vec3(s * 0.043, 0.007, shift - 0.048));
                let peak =
                    torso(center + vec3(s * (0.149 - 0.32 * shift), 0.065 - shift, shift - 0.078));
                mesh.tube(
                    base,
                    peak,
                    0.022,
                    0.002,
                    if i == 1 { gold() } else { paint.plate },
                    2.,
                    6,
                );
            }

            let axis = (cuff(1.) - cuff(0.)).normalize_or(-Vec3::Y);
            let front = m.bone[arm + 1].transform_vector3(Vec3::Z);
            let side = axis.cross(front).normalize_or(Vec3::X);
            let front = side.cross(axis);
            jewel(
                mesh,
                cuff(0.32) + front * (radius * 0.92),
                side * 0.022,
                axis * 0.047,
                front * 0.013,
                gold(),
                2.,
            );
            jewel(
                mesh,
                cuff(0.32) + front * (radius * 0.92 + 0.013),
                side * 0.012,
                axis * 0.030,
                front * 0.007,
                paint.glow,
                3.,
            );
        }
    }
}

pub(super) fn shield_center(rig: &Rig, m: &Motion) -> Vec3 {
    let b = m.bone[4];
    let center =
        b.transform_point3(rig.pivot[4] + vec3(0.15, 0., 0.055)) + m.yaw * vec3(0.068, 0., 0.05);
    let normal = m.yaw * vec3(0.64, 0., 0.77).normalize();
    let grip = m.bone[13].transform_point3(rig.pivot[13] + Vec3::X * 0.126);
    center + normal * ((grip - center).dot(normal) + 0.026).max(0.)
}

pub(super) fn shield(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    let center = shield_center(rig, m);
    let x = (m.yaw * vec3(0.77, 0., -0.64)).normalize();
    let y = Vec3::Y;
    let n = x.cross(y);
    let edge = [
        (0., 0.33),
        (0.235, 0.22),
        (0.21, -0.06),
        (0.13, -0.22),
        (0., -0.35),
        (-0.13, -0.22),
        (-0.21, -0.06),
        (-0.235, 0.22),
    ];
    let point = |i: usize, scale: f32| {
        let (a, b) = edge[i % 8];
        center + (x * a + y * b) * scale + n * (1. - scale) * 0.145
    };
    for i in 0..8 {
        mesh.quad(
            point(i, 1.),
            point(i + 1, 1.),
            point(i + 1, 0.87),
            point(i, 0.87),
            gold(),
            2.,
        );
        mesh.tri(
            point(i, 0.87),
            point(i + 1, 0.87),
            center + n * 0.144,
            if i % 2 == 0 { paint.team } else { paint.cloth },
            0.,
        );
        if p.detail {
            mesh.quad(
                point(i, 1.),
                point(i, 1.) - n * 0.03,
                point(i + 1, 1.) - n * 0.03,
                point(i + 1, 1.),
                ink(),
                2.,
            );
            mesh.sphere(
                point(i, 0.93),
                Vec3::splat(0.011),
                Quat::IDENTITY,
                paint.plate,
                2.,
                6,
            );
        }
    }
    let emblem = center + n * 0.135;
    jewel(mesh, emblem, x * 0.055, y * 0.24, n * 0.025, gold(), 2.);
    jewel(mesh, emblem, x * 0.16, y * 0.061, n * 0.025, gold(), 2.);
    jewel(
        mesh,
        emblem + n * 0.031,
        x * 0.038,
        y * 0.073,
        n * 0.024,
        paint.glow,
        3.,
    );
}

pub(super) fn sword(mesh: &mut Mesh, p: &Pose, m: &Motion, paint: &Palette) {
    let point = |along: f32| m.hand + m.blade * along;
    let w = m.blade.cross(m.yaw * Vec3::Z).normalize_or(Vec3::X);
    let n = w.cross(m.blade);
    let sides = if p.detail { 12 } else { 6 };
    mesh.tube(point(-0.16), point(0.17), 0.017, 0.017, ink(), 0., sides);
    jewel(
        mesh,
        point(-0.14),
        w * 0.036,
        m.blade * 0.058,
        n * 0.032,
        gold(),
        2.,
    );
    mesh.tube(
        point(0.125) - w * 0.15,
        point(0.125) + w * 0.15,
        0.016,
        0.016,
        gold(),
        2.,
        sides,
    );
    for s in [-1., 1.] {
        let side = w * s;
        let end = point(0.13) + side * 0.14;
        mesh.tube(
            end,
            point(0.18) + side * 0.197,
            0.028,
            0.003,
            gold(),
            2.,
            sides,
        );
        for b in [-1., 1.] {
            let normal = n * b;
            let base = point(0.16);
            let top = point(0.92);
            mesh.quad(
                base + normal * 0.022,
                base + side * 0.062,
                top + side * 0.034,
                top + normal * 0.012,
                if s < 0. { rgb(0xb9d1f4) } else { rgb(0xe1e8ff) },
                2.,
            );
            mesh.tri(
                top + normal * 0.012,
                top + side * 0.034,
                point(1.12),
                rgb(0xe5f3ff),
                2.,
            );
            mesh.tri(
                base + normal * 0.025,
                base + side * 0.079 + normal * 0.01,
                point(0.34) + normal * 0.024,
                gold(),
                2.,
            );
            mesh.tri(
                base + normal * 0.026,
                base + side * 0.014 + normal * 0.025,
                top + normal * 0.014,
                paint.glow,
                3.,
            );
        }
    }
    jewel(
        mesh,
        point(0.13),
        w * 0.063,
        m.blade * 0.088,
        n * 0.045,
        gold(),
        2.,
    );
    for s in [-1., 1.] {
        jewel(
            mesh,
            point(0.13) + n * s * 0.04,
            w * 0.031,
            m.blade * 0.046,
            n * 0.017,
            paint.glow,
            3.,
        );
    }
}

pub(super) fn staff(mesh: &mut Mesh, p: &Pose, m: &Motion, paint: &Palette) {
    let at = |along: f32| m.hand + m.blade * along;
    let w = m.blade.cross(m.yaw * Vec3::Z).normalize_or(Vec3::X);
    let n = w.cross(m.blade);
    let sides = if p.detail { 12 } else { 6 };
    let center = at(0.884);
    let priest = p.class == 2;
    mesh.tube(at(-0.8), at(0.84), 0.018, 0.016, ink(), 0., sides);
    mesh.tube(at(-0.88), at(-0.71), 0.002, 0.025, gold(), 2., sides);
    mesh.tube(at(0.54), at(0.80), 0.017, 0.041, gold(), 2., sides);
    mesh.tube(at(0.65), at(0.745), 0.029, 0.037, paint.team, 0., sides);
    let arc = |angle: f32| w * angle.cos() + m.blade * angle.sin();
    let steps = if p.detail { 36 } else { 12 };
    for i in 0..steps {
        let t = i as f32 * TAU / steps as f32;
        let u = (i + 1) as f32 * TAU / steps as f32;
        let a = arc(t);
        let b = arc(u);
        mesh.quad(
            center + a * 0.128,
            center + a * 0.15,
            center + b * 0.15,
            center + b * 0.128,
            gold(),
            2.,
        );
        if p.detail {
            let radius = 0.161;
            mesh.quad(
                center + a * radius,
                center + a * 0.167,
                center + b * 0.167,
                center + b * radius,
                paint.glow,
                3.,
            );
        }
    }
    // Scalloped double corona and a winding gold inlay, laid along
    // the staff rather than billboarded towards the camera.
    if p.detail {
        for i in 0..steps {
            let point = |j: usize| {
                let a = j as f32 * TAU / steps as f32;
                center + arc(a) * (0.158 + 0.025 * (6. * a).cos()) + n * (0.025 * (3. * a).sin())
            };
            mesh.tube(point(i), point(i + 1), 0.0055, 0.0055, gold(), 2., 5);
        }
        for s in [-1., 1.] {
            let strand = |k: usize| {
                let t = k as f32 / 48.;
                at(0.16 + t * 0.57) + arc(t * TAU * 2. + s * PI * 0.5) * (0.019_f32 + t * t * 0.012)
            };
            for k in 0..48 {
                mesh.tube(strand(k), strand(k + 1), 0.003, 0.003, gold(), 2., 4);
            }
        }
        for (h, r) in [(-0.43, 0.021), (-0.12, 0.022), (0.15, 0.024), (0.48, 0.024)] {
            mesh.tube(at(h - 0.012), at(h + 0.012), r, r, gold(), 2., 10);
        }
    }
    let rays = if priest { 8 } else { 6 };
    for i in 0..rays {
        let turn = i as f32 * TAU / rays as f32 + if priest { 0. } else { p.time * 0.84 };
        let ray = arc(turn);
        let width = arc(turn + PI * 0.5);
        jewel(
            mesh,
            center + ray * 0.142,
            width * 0.022,
            ray * if i % 2 == 1 && priest { 0.038 } else { 0.067 },
            n * 0.02,
            if priest { gold() } else { paint.plate },
            2.,
        );
    }
    if priest {
        for s in [-1., 1.] {
            let a = at(0.79) - n * 0.023;
            let b = at(0.86) + w * s * 0.19 - n * 0.023;
            let c = at(0.99) + w * s * 0.26 - n * 0.023;
            let d = at(0.89) + w * s * 0.13 - n * 0.023;
            mesh.quad(a, b, c, d, paint.plate, 2.);
        }
    }
    let t = p.time * 1.57;
    let axis = n * t.cos() + w * t.sin();
    jewel(
        mesh,
        center,
        axis * 0.065,
        m.blade * 0.11,
        m.blade.cross(axis) * 0.065,
        paint.glow,
        3.,
    );
}

pub(super) fn armor(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    if !p.female {
        drape(mesh, p, rig, m, paint);
    }
    mantle(mesh, p, rig, m, paint);
    if p.detail {
        circlet(mesh, p, rig, m, paint);
    }
    plate(mesh, p, rig, m, paint);
    if p.class == 0 {
        crest(mesh, p, rig, m, paint);
    }
}

pub(super) fn draw(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    armor(mesh, p, rig, m, paint);
    if p.class == 0 {
        shield(mesh, p, rig, m, paint);
        sword(mesh, p, m, paint);
    } else {
        staff(mesh, p, m, paint);
    }
}

/// A layered sunbird design fitted to the two breastplate profiles.
fn crest(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    let center = rig.pivot[2];
    let chest = |q: Vec3| m.bone[1].transform_point3(m.surface(center + q));
    let width = if p.female { 0.110 } else { 0.135 };
    let base = if p.female { 0.173 } else { 0.148 };
    let anchor = chest(vec3(0., -0.216, base));
    let x = m.bone[1].transform_vector3(Vec3::X);
    let y = m.bone[1].transform_vector3(Vec3::Y);
    let z = m.bone[1].transform_vector3(Vec3::Z);
    for s in [-1., 1.] {
        let pieces = if p.detail { 10 } else { 4 };
        let wing = |f: f32, v: f32| {
            let bend = if p.female {
                0.018 * f * (1. - f) * 4. - 0.007 * f
            } else {
                -0.046 * f * f * f
            };
            let rise = f * 0.064 - 0.018 * f * f;
            chest(vec3(
                s * f * width,
                -0.246 + rise + v * (0.049 - 0.026 * f),
                base + bend + 0.004 * (PI * v).sin() + 0.006 * f,
            ))
        };
        for step in 0..pieces {
            let (u, t) = (
                step as f32 / pieces as f32,
                (step + 1) as f32 / pieces as f32,
            );
            let bands: &[f32] = if p.detail {
                &[0., 0.12, 0.36, 0.84, 1.]
            } else {
                &[0., 0.4, 1.]
            };
            for strip in bands.windows(2) {
                let (lo, hi) = (strip[0], strip[1]);
                let color = if lo == 0. || hi == 1. {
                    gold()
                } else if lo < 0.35 {
                    paint.team
                } else {
                    paint.plate
                };
                mesh.quad(
                    wing(u, lo),
                    wing(t, lo),
                    wing(t, hi),
                    wing(u, hi),
                    color,
                    2.,
                );
            }
        }
    }
    jewel(
        mesh,
        anchor + z * 0.004,
        x * 0.034,
        y * 0.060,
        z * 0.019,
        gold(),
        2.,
    );
    jewel(
        mesh,
        anchor + z * 0.019,
        x * 0.018,
        y * 0.031,
        z * 0.012,
        paint.glow,
        3.,
    );
    if p.detail {
        let center = rig.pivot[0]
            + if p.female {
                vec3(0., 0.049, 0.124)
            } else {
                vec3(0., 0.079, 0.151)
            };
        let belt = m.bone[0].transform_point3(center);
        jewel(
            mesh,
            belt,
            m.yaw * Vec3::X * 0.030,
            Vec3::Y * 0.028,
            m.yaw * Vec3::Z * 0.015,
            paint.glow,
            3.,
        );
    }
}

/// Laurel combs and pendants ride the skull, with the pendants hinged below
/// each temple. The brow stays clear of the animated eyelids.
fn circlet(mesh: &mut Mesh, p: &Pose, rig: &Rig, m: &Motion, paint: &Palette) {
    let b = m.bone[2];
    let center = rig.pivot[2];
    let x = b.transform_vector3(Vec3::X);
    let y = b.transform_vector3(Vec3::Y);
    let z = b.transform_vector3(Vec3::Z);
    for sign in [-1., 1.] {
        let side = x * sign;
        let base = b.transform_point3(center) + side * 0.105 + y * 0.136 + z * 0.060;
        let mut last = base;
        for i in 1..=7 {
            let a = i as f32 * 0.157;
            let point = base + side * (0.042 * a.sin()) + y * (0.068 * a) - z * (0.101 * a);
            mesh.tube(last, point, 0.0045, 0.004, gold(), 2., 6);
            let length = 0.024 * (1. - 0.35 * a);
            if i % 2 == 1 {
                jewel(
                    mesh,
                    point + y * length * 0.56,
                    (side + z) * 0.007,
                    (y + side * 0.58 - z * 0.38) * length,
                    z * 0.004,
                    gold(),
                    2.,
                );
            }
            last = point;
        }
        jewel(mesh, base, side * 0.020, y * 0.025, z * 0.013, gold(), 2.);
        jewel(
            mesh,
            base + z * 0.008,
            side * 0.012,
            y * 0.017,
            z * 0.011,
            paint.glow,
            3.,
        );
        let strand = base + side * 0.016 - y * 0.035;
        let wind = m.drape(sign, 0.15);
        let axis = -Vec3::Y + x * (0.11 * (p.time * 3. + sign).sin() + wind.x)
            - z * (wind.z + 0.065 * sign);
        let tip = strand + axis.normalize_or(-Vec3::Y) * 0.107;
        mesh.tube(base, strand, 0.002, 0.002, gold(), 2., 5);
        mesh.tube(strand, tip, 0.0016, 0.0016, gold(), 2., 5);
        jewel(
            mesh,
            tip,
            side * 0.008,
            y * 0.021,
            z * 0.007,
            paint.glow,
            3.,
        );
    }
}

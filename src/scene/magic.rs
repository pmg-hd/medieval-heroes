//! Combat animation shares the simulation's windup, flight and impact clocks.
//! All geometry is rebuilt from that state, so a paused match stays still.
use super::*;
use std::f32::consts::PI;

#[derive(Clone, Copy)]
struct Light {
    edge: Vec3,
    core: Vec3,
}

fn light(kind: Fx) -> Light {
    use Fx::*;
    let (edge, core) = match kind {
        Frostbolt | IceLance | Frost | Blink | Bolt => (0x2686ef, 0xb3feff),
        Fireball | Ember | Blast | FlameDash | Fire => (0xef3b12, 0xffbb38),
        Grace | Heal | Ward | Nova => (0x17b58e, 0xa0ffca),
        Smite => (0xff9d2a, 0xffefaf),
        _ => (0xef792e, 0xffda87),
    };
    Light {
        edge: rgb(edge),
        core: rgb(core),
    }
}

fn y(height: f32) -> Vec3 {
    Vec3::Y * height
}
fn xz(p: Vec2) -> Vec3 {
    vec3(p.x, 0., p.y)
}
fn radial(a: f32) -> Vec3 {
    xz(Vec2::from_angle(a))
}
fn ground_top(g: &Game, p: Vec2) -> Vec3 {
    let mut at = ground(g.mode, p);
    at.y = at.y.max(world::WATER) + 0.045;
    at
}

/// A curved stroke with a hot centre and coloured rims, shared by trails,
/// weapon crescents and spell circles. The input is a point and half-width.
fn stroke(m: &mut Mesh, light: Light, steps: usize, point: impl Fn(f32) -> (Vec3, Vec3)) {
    for i in 0..=steps {
        let (p, d) = point(i as f32 / steps as f32);
        let a = m.vertex(p - d, Vec3::Y, light.edge, 3.);
        m.vertex(p, Vec3::Y, light.core, 3.);
        m.vertex(p + d, Vec3::Y, light.edge, 3.);
        if i > 0 {
            m.indices.extend([
                a - 3,
                a - 2,
                a,
                a,
                a - 2,
                a + 1,
                a - 2,
                a - 1,
                a + 1,
                a + 1,
                a - 1,
                a + 2,
            ]);
        }
    }
}

fn spark(m: &mut Mesh, v: &View, p: Vec3, size: f32, color: Vec3) {
    if size < 0.002 || v.eye.distance_squared(p) < 0.184 {
        return;
    }
    let n = (v.eye - p).normalize_or(Vec3::Z);
    let u = n.cross(Vec3::Y).normalize_or(Vec3::X) * size;
    let up = u.cross(n);
    m.quad(p - up, p - u * 0.235, p + up, p + u * 0.235, color, 3.);
    m.quad(
        p - u * 0.78,
        p - up * 0.118,
        p + u * 0.78,
        p + up * 0.118,
        Vec3::ONE,
        3.,
    );
}

fn crystal(m: &mut Mesh, p: Vec3, axis: Vec3, width: f32, light: Light) {
    let n = axis.normalize_or(Vec3::Y);
    let u = n.any_orthonormal_vector();
    let v = n.cross(u);
    let at = |i: usize| {
        let a = i as f32 * TAU / 5.;
        p + axis * 0.26 + (u * a.cos() + v * a.sin()) * width
    };
    for i in 0..5 {
        let a = at(i);
        let b = at(i + 1);
        let tint = light.edge.lerp(light.core, ((i * 3) % 5) as f32 * 0.25);
        m.tri(p, a, b, light.edge, 3.);
        m.tri(a, p + axis, b, tint, 3.);
    }
}

fn sigil(m: &mut Mesh, p: Vec3, rotation: Quat, r: f32, phase: f32, color: Light) {
    let at = |angle: f32| rotation * radial(angle);
    stroke(m, color, 36, |t| {
        let d = at(TAU * t);
        (p + d * r, d * (r * 0.035))
    });
    for i in 0..6 {
        let a = phase + i as f32 * TAU / 6.;
        let tip = at(a) * r;
        let tangent = at(a + FRAC_PI_2) * r;
        let inner = p + tip * 0.78;
        let far = p + at(a + TAU / 3.) * (r * 0.78);
        let edge = (rotation * Vec3::Y).cross(far - inner) * 0.011;
        m.quad(
            inner - edge,
            inner + edge,
            far + edge,
            far - edge,
            color.core,
            3.,
        );
        m.quad(
            p + tip * 0.83,
            p + tip - tangent * 0.098,
            p + tip * 1.23,
            p + tip + tangent * 0.098,
            color.core,
            3.,
        );
        // Outer tracery turns against the inner star.
        stroke(m, color, 5, |t| {
            let d = at(a - phase * 2. + t * 0.68);
            (p + d * r * 1.13, d * r * (0.023 * (PI * t).sin()))
        });
    }
}

/// Eight local emitters, sorted by eye distance. The second vector in
/// each pair carries RGB energy, the first packs position and squared reach.
pub(super) fn lights(g: &Game, eye: Vec3, centers: &[Vec3; 32]) -> [[f32; 4]; 16] {
    let mut data = [[0.; 4]; 16];
    let mut ranges = [64. * 64.; 8];
    let mut insert = |point: Vec3, reach: f32, tint: Vec3| {
        let dist = eye.distance_squared(point);
        if let Some(index) = ranges.iter().position(|&other| dist < other) {
            ranges[index..].rotate_right(1);
            ranges[index] = dist;
            data[index * 2..].rotate_right(2);
            data[index * 2] = point.extend(reach * reach).to_array();
            data[index * 2 + 1] = tint.extend(0.).to_array();
        }
    };
    let cold = vec3(0.055, 0.52, 0.96);
    let fire = vec3(0.97, 0.23, 0.027);
    let holy = vec3(0.065, 0.72, 0.34);
    let tint = |kind: Fx| match kind {
        Fx::Fire | Fx::Fireball | Fx::Ember | Fx::FlameDash | Fx::Blast => fire,
        Fx::Nova | Fx::Grace | Fx::Heal | Fx::Ward | Fx::Smite => holy,
        _ => cold,
    };
    for (i, h) in g.heroes.iter().enumerate() {
        if let Some(c) = h.cast_bar
            && h.class != Class::Warrior
        {
            let p = centers[i + 1] + Quat::from_rotation_y(h.yaw) * vec3(0.36, 1.38, 0.50);
            let color = if h.class == Class::Priest {
                holy
            } else if h.spec == Spec::Fire {
                fire
            } else {
                cold
            };
            insert(
                p,
                2.4,
                color * (0.10 + 0.38 * (1. - c.remaining / c.duration)),
            );
        }
    }
    for p in &g.projectiles {
        let lift = 1.32 + 0.40 * (p.progress * PI).sin();
        insert(ground(g.mode, p.pos) + y(lift), 2.6, tint(p.kind) * 0.57);
    }
    for e in &g.effects {
        let life = 1. - (e.age / e.duration).clamp(0., 1.);
        match e.kind {
            Fx::Fire => insert(
                ground(g.mode, e.to) + y(0.71),
                5.,
                fire * (0.39 + 0.09 * (g.time * 9.).sin()) * (life * 4.).min(1.),
            ),
            Fx::Frost
            | Fx::Blast
            | Fx::Nova
            | Fx::Heal
            | Fx::IceLance
            | Fx::Ember
            | Fx::Bolt
            | Fx::Grace
            | Fx::Frostbolt
            | Fx::Fireball
            | Fx::Blink
            | Fx::FlameDash => insert(
                ground(g.mode, e.to) + y(1.06),
                3.3,
                tint(e.kind) * (life * 0.70),
            ),
            _ => {}
        }
    }
    data
}
fn casting(
    m: &mut Mesh,
    v: &View,
    h: &Hero,
    cast: &Cast,
    feet: Vec3,
    anchors: Option<hero::CastAnchors>,
) {
    let t = (1. - cast.remaining / cast.duration.max(0.001)).clamp(0., 1.);
    let orient = Quat::from_rotation_y(h.yaw);
    if h.class == Class::Warrior {
        let blade = anchors.map_or(feet + orient * vec3(-0.46, 1.15, 0.6), |a| a.tip);
        spark(m, v, blade, 0.23 * (t * PI).sin(), rgb(0xffcd69));
        return;
    }
    let spell = match (h.class, h.spec, cast.slot) {
        (Class::Priest, _, 0) => Fx::Smite,
        (Class::Priest, _, _) => Fx::Heal,
        (_, Spec::Fire, _) => Fx::Fireball,
        _ => Fx::Frostbolt,
    };
    let color = light(spell);
    let palm = anchors.map_or(feet + orient * vec3(0.36, 1.38, 0.5), |a| a.palm);
    if let Some(a) = anchors
        && feet.distance_squared(v.eye) < 22. * 22.
    {
        // Draw energy from the moving focus to the free hand. Two rising
        // strands braid together around a priest's healing gesture.
        let axis = (palm - a.tip).normalize_or(Vec3::Y);
        let side = axis.cross(Vec3::Y).normalize_or(Vec3::X);
        let normal = axis.cross(side);
        let strength = (PI * t).sin().max(0.);
        let heal = spell == Fx::Heal;
        spark(m, v, a.tip, 0.21 * strength, color.core);
        for strand in 0..if heal { 2 } else { 1 } {
            stroke(m, color, 18, |s| {
                let phase = TAU * (s - t * 1.7) + strand as f32 * PI;
                let width = (s * PI).sin().max(0.) * strength;
                let curl = (side * phase.cos() + normal * phase.sin()) * (0.11 * width);
                (
                    a.tip.lerp(palm, s) + curl + y(0.15 * width),
                    side * (0.016 * width),
                )
            });
        }
    }
    let size = 0.07 + 0.14 * t;
    let phase = v.time * 3. + 1.2 * t * t;
    let plane = orient * Quat::from_rotation_x(FRAC_PI_2);
    sigil(
        m,
        palm + orient * Vec3::Z * 0.12,
        plane,
        size * 1.91,
        phase,
        color,
    );
    let shader = match spell {
        Fx::Fireball => 3.75,
        Fx::Frostbolt => 3.5,
        _ => 3.,
    };
    m.sphere(
        palm,
        Vec3::splat(size * 0.78),
        orient,
        color.core,
        shader,
        16,
    );
    if spell == Fx::Fireball {
        flame(m, v, palm - y(size * 0.67), size * 2.51, phase * 0.42);
    }
    if feet.distance_squared(v.eye) < 19. * 19. {
        let base = feet + y(0.174);
        sigil(
            m,
            base,
            Quat::IDENTITY,
            0.61 + t * 0.17,
            -phase * 0.45,
            color,
        );
        for j in 0..17 {
            let k = j as f32;
            let f = (v.time * 1.57 + k * 0.618).fract();
            let q = base.lerp(palm, f) + radial(k * 3.73 + phase + f * 4.2) * ((1. - f) * 0.77);
            spark(m, v, q, 0.079 * (PI * f).sin(), color.core);
        }
    }
}

fn missile(m: &mut Mesh, v: &View, g: &Game, p: &Projectile, anchors: Option<hero::CastAnchors>) {
    let color = light(p.kind);
    let t = p.progress.clamp(0., 1.);
    let delta = p.to - p.pos;
    let dir = xz(delta).normalize_or(Vec3::Z);
    let lateral = Vec3::Y.cross(dir);
    let release = ground(g.mode, p.from) + y(1.38);
    let initial = lateral * 0.36 + dir * 0.5;
    let origin = anchors.map_or(initial, |a| (a.palm - release).clamp_length_max(1.15));
    let tether = origin.lerp(initial, (p.age() / 0.11).clamp(0., 1.));
    let impact = v.centers[p.target + 1] + y(1.03);
    let arc = match p.kind {
        Fx::IceLance => 0.09,
        Fx::Heal => 1.13,
        _ => 0.49,
    };
    // Horizontal position follows the homing simulation. The curved
    // presentation starts at the caster's palm and ends on the moving target.
    let path = |u: f32| {
        let location = xz(p.from.lerp(p.pos, u));
        let f = u * t;
        let height = release.y + (impact.y - release.y) * f + (PI * f).sin() * arc;
        let lift = lateral * (arc * 0.48 * (PI * f).sin());
        location + lift + y(height) + tether * (1. - f).powi(4)
    };
    let head = path(1.);
    let dist = head.distance(v.eye);
    if dist > 50. || (dist > 10. && v.project(head).is_none()) {
        return;
    }
    let radius = match p.kind {
        Fx::Fireball => 0.246,
        Fx::Frostbolt => 0.192,
        Fx::IceLance | Fx::Ember => 0.114,
        _ => 0.14,
    };
    let tail = (3.67 / p.from.distance(p.pos).max(0.01)).min(1.);
    let normal = dir.cross(v.eye - head).normalize_or(lateral);
    let axis = (head - path(0.94)).normalize_or(dir);
    let phase = v.time * 14. + p.source as f32 * 2.69;
    stroke(m, color, 16, |k| {
        (
            path(1. - tail * k),
            normal * (radius * 0.84 * (1. - k).powi(2)),
        )
    });
    for side in [-1., 1.] {
        stroke(m, color, 26, |k| {
            let angle = phase - 1.61 * TAU * k;
            let twist = (lateral * angle.cos() + y(angle.sin())) * side;
            let q = path(1. - tail * k) + twist * (radius * (1.39 - k));
            (q, twist * (0.027 * (1. - k)))
        });
    }
    if matches!(p.kind, Fx::Frostbolt | Fx::IceLance) {
        if p.kind == Fx::Frostbolt {
            m.sphere(
                head,
                Vec3::splat(radius),
                Quat::IDENTITY,
                color.core,
                3.5,
                20,
            );
            snowflake(m, v, head - axis * 0.19, 0.121, phase * 0.41, color.core);
        } else {
            crystal(m, head - axis * 1.04, axis * 1.47, radius * 1.4, color);
        }
        for k in 0..3 {
            let angle = phase + k as f32 * TAU / 3.;
            let spike =
                head + (lateral * angle.cos() + y(angle.sin())) * (radius * 1.28) - axis * 0.55;
            crystal(m, spike, axis * 0.48, radius * 0.48, color);
        }
    } else {
        m.sphere(
            head,
            Vec3::splat(radius),
            Quat::IDENTITY,
            color.core,
            if p.kind == Fx::Fireball { 3.75 } else { 3. },
            16,
        );
        if p.kind == Fx::Fireball {
            for j in 0..5 {
                let k = j as f32 * 0.2;
                flame(
                    m,
                    v,
                    path(1. - tail * k * 0.45) - y(0.19),
                    0.71 * (1. - k),
                    j as f32 * 2.73,
                );
            }
        } else {
            spark(m, v, head, radius * 2.45, color.core);
        }
    }
    for j in 0..17 {
        let k = j as f32;
        let s = (k * 0.61 + v.time * 2.7).fract();
        let q =
            path(1. - tail * s) + (lateral * (k * 5.13).cos() + y(k.sin())) * (radius * (s + 0.57));
        spark(m, v, q, 0.096 * (1. - s), color.core);
    }
}

/// Branches grow from the six primary rays. The plate faces the viewer so
/// the frost status stays readable even with another hero in front of it.
fn snowflake(m: &mut Mesh, v: &View, p: Vec3, size: f32, phase: f32, tint: Vec3) {
    let n = (v.eye - p).normalize_or(Vec3::Z);
    let u = Vec3::Y.cross(n).normalize_or(Vec3::X);
    let w = n.cross(u);
    let at = |a: f32| (u * a.cos() + w * a.sin()) * size;
    for i in 0..6 {
        let d = at(i as f32 * TAU / 6. + phase);
        let side = d.cross(n);
        let mid = p + d * 0.47;
        m.quad(p, mid - side * 0.081, p + d, mid + side * 0.081, tint, 3.);
        for a in [-1., 1.] {
            let branch = side * (0.29 * a) + d * 0.23;
            m.tri(mid - d * 0.08, mid + d * 0.08, mid + branch, tint, 3.);
        }
    }
}

fn frozen(m: &mut Mesh, v: &View, h: &Hero, feet: Vec3) {
    let color = light(Fx::Frost);
    let scale = (h.frozen * 3.74).min(1.);
    for j in 0..10 {
        let a = j as f32 * TAU * 0.1;
        let n = radial(a);
        let start = feet + n * 0.29 - y(0.08);
        let end = (n * 0.34 + y(0.92 + 0.48 * (a * 3.).cos())) * scale;
        crystal(m, start, end, 0.161 * scale, color);
        spark(
            m,
            v,
            start + end,
            (v.time * 5. + a).cos().abs() * 0.075 * scale,
            color.core,
        );
    }
    for j in 0..5 {
        let k = j as f32 * TAU * 0.2;
        let d = radial(k + v.time * 1.52);
        let hit = feet + y(1.22 + 0.27 * (v.time * 2.13 + k).cos()) + d * 0.65;
        snowflake(m, v, hit, 0.139 * scale, k + v.time * 1.21, color.core);
    }
}

pub(super) fn draw(m: &mut Mesh, v: &View, g: &Game, anchors: &[Option<hero::CastAnchors>; 30]) {
    for (i, h) in g.heroes.iter().enumerate() {
        if !h.alive() {
            continue;
        }
        let feet = v.centers[i + 1];
        if v.eye.distance_squared(feet) > 42. * 42.
            || v.project(feet + y(1.)).is_none()
            || (i != 0 && v.obstructs(feet))
        {
            continue;
        }
        if let Some(cast) = h.cast_bar.as_ref() {
            casting(m, v, h, cast, feet, anchors[i]);
        }
        if h.frozen > 0. {
            frozen(m, v, h, feet);
        }
        if h.class == Class::Priest && h.rush_pose > 0. {
            // The feather tips trail the shoulder sweep, then fold into the landing.
            let spread = (PI * h.rush_pose).sin();
            let forward = xz(h.forward());
            let root = feet + y(1.19 + h.leap_height()) - forward * 0.17;
            let tint = light(Fx::Grace);
            for sign in [-1., 1.] {
                let side = forward.cross(Vec3::Y) * sign;
                for feather in 0..8 {
                    let t = feather as f32 / 7.;
                    let base = root + side * (0.12 + t * 0.15);
                    let tip =
                        base + side * ((1.15 - 0.56 * t) * spread) + y((0.87 - 1.32 * t) * spread)
                            - forward * (0.73 + 0.44 * t) * spread;
                    stroke(m, tint, 10, |s| {
                        let curve = (PI * s).sin();
                        (
                            base.lerp(tip, s) + y(0.17 * curve * spread),
                            (y(0.078) - side * 0.032) * curve * spread,
                        )
                    });
                    spark(m, v, tip, 0.079 * spread, tint.core);
                }
            }
        }
        if h.rushing() && h.vel.length_squared() > 25. {
            let f = xz(h.vel.normalize_or_zero());
            let side = f.cross(Vec3::Y);
            let color = light(match (h.class, h.spec) {
                (Class::Mage, Spec::Fire) => Fx::FlameDash,
                (Class::Mage, _) => Fx::Blink,
                (Class::Priest, _) => Fx::Grace,
                _ => Fx::Charge,
            });
            for j in 0..6 {
                let a = v.time * 12. + j as f32 * TAU / 6.;
                let q = feet + y(0.97) + side * (0.47 * a.cos()) + y(0.66 * a.sin());
                stroke(m, color, 7, |k| {
                    (
                        q - f * (k * 2.45) + y(0.07 * (a + k * 5.).sin()),
                        y(0.048 * (1. - k)),
                    )
                });
            }
        }
    }
    for projectile in &g.projectiles {
        missile(m, v, g, projectile, anchors[projectile.source]);
    }
}

fn eruption(m: &mut Mesh, v: &View, center: Vec3, color: Light, k: f32, radius: f32) {
    let s = 1. - k;
    spark(m, v, center, radius * s.powi(3), color.core);
    for i in 0..21 {
        let j = i as f32;
        let azimuth = j * 2.4;
        let elevation = (j * 0.816).sin();
        let dir = radial(azimuth) * (1. - 0.61 * elevation.abs()) + y(elevation);
        let tip = center + dir * (radius * (1. - s * s) * (1. + 0.28 * j.sin())) - y(k * k * 0.67);
        let length = dir * (0.43 * radius * s);
        crystal(m, tip - length, length, radius * 0.033 * s, color);
        if i % 2 == 0 {
            spark(m, v, tip, 0.106 * s, color.core);
        }
    }
}

fn shatter(m: &mut Mesh, v: &View, p: Vec3, k: f32, color: Light) {
    // Split the plate before flinging shards outward. Small glints linger
    // after the ice breaks, without painting over the target's silhouette.
    let n = (v.eye - p).normalize_or(Vec3::Z);
    let u = Vec3::Y.cross(n).normalize_or(Vec3::X);
    let w = n.cross(u);
    let fall = 1. - k;
    let a = p + n * 0.41;
    let lift = k * (2. - k);
    snowflake(m, v, a, 0.96 * fall.powi(2), 0.27 + k * 0.37, color.core);
    for j in 0..13 {
        let f = j as f32;
        let angle = TAU * f / 13. + 0.18;
        let d = w * angle.sin() + u * angle.cos();
        let q = a + d * ((0.35 + 1.27 * lift) * (1. + 0.22 * (7.81 * f).sin())) - y(k * k * 0.62);
        crystal(m, q, d * (0.47 * fall), 0.083 * fall, color);
        if j % 2 == 0 {
            spark(m, v, q, 0.12 * fall, color.core);
        }
    }
}

fn blessing(m: &mut Mesh, v: &View, p: Vec3, k: f32, color: Light) {
    let pulse = (PI * k).sin();
    for side in [-1., 1.] {
        stroke(m, color, 24, |f| {
            let n = radial(TAU * (f + k * 0.73)) * side;
            let d = 0.49 + 0.19 * (PI * f).sin();
            (
                p + n * d + y(0.15 + f * 1.39 + 0.54 * k),
                y((PI * f).sin() * 0.061 * pulse),
            )
        });
    }
    for j in 0..11 {
        let f = j as f32;
        let t = (f * 0.519 + k).fract();
        let c = p + radial(f * 2.39 + k * 3.1) * 0.63 + y(t * 2.14);
        let u = Vec3::Y.cross(v.eye - c).normalize_or(Vec3::X) * 0.083 * pulse;
        let v = y(u.length());
        let a = u * 0.31;
        let b = v * 0.31;
        m.quad(c - a - v, c - a + v, c + a + v, c + a - v, color.core, 3.);
        m.quad(c - u - b, c - u + b, c + u + b, c + u - b, color.core, 3.);
    }
}

fn wave(m: &mut Mesh, v: &View, g: &Game, e: &Effect, k: f32) {
    let radius = if e.kind == Fx::Nova { 10. } else { 8. };
    let r = (1. - (1. - k).powi(2)) * radius;
    let color = light(e.kind);
    let width = 0.18 * (1. - k);
    if r > width {
        contour(m, g.mode, e.to, r, width, color.core);
    }
    let pulse = (PI * k).sin();
    for j in 0..28 {
        let n = Vec2::from_angle(TAU * j as f32 / 28.);
        let start = ground_top(g, e.to + n * r);
        let lateral = xz(n);
        let magnitude = pulse * (0.61 + 0.31 * (j as f32 * 4.37).sin());
        match e.kind {
            Fx::Frost => {
                let across = lateral.cross(Vec3::Y);
                let tilt = (j as f32 * 7.839).sin();
                let anchor = start - lateral * (0.14 + 0.19 * tilt);
                let axis = (y(1.22) + lateral * 0.63 + across * tilt * 0.48) * magnitude;
                crystal(
                    m,
                    anchor - axis * 0.23 - y(0.063),
                    axis,
                    0.198 * pulse,
                    color,
                );
                spark(m, v, anchor + axis * 0.77, 0.13 * pulse, color.core);
                for s in [-1., 1.] {
                    let side = anchor + across * (s * 0.27) + lateral * (0.19 * s);
                    let shard = axis * (0.72 + 0.21 * s * tilt) + across * (0.25 * s * pulse);
                    crystal(
                        m,
                        side - shard * 0.23 - y(0.092),
                        shard,
                        0.129 * pulse,
                        color,
                    );
                }
                snowflake(
                    m,
                    v,
                    anchor + axis * 1.38,
                    0.116 * pulse,
                    j as f32 + k * 3.,
                    color.core,
                );
            }
            Fx::Blast => {
                flame(m, v, start, magnitude * 1.83, j as f32 * 0.917);
                let askew = lateral * (0.91 * magnitude) + y(magnitude * 0.32);
                crystal(m, start, askew, pulse * 0.094, color);
                spark(m, v, start + askew * 1.8, pulse * 0.084, color.core);
            }
            _ => {
                let a = n.perp() * magnitude;
                let end = ground_top(g, e.to + n * (r + 0.64 * magnitude));
                m.quad(
                    start - xz(a) * 0.14,
                    start + y(magnitude * 0.36),
                    start + xz(a) * 0.14,
                    end,
                    color.core,
                    3.,
                );
                spark(m, v, start + y(magnitude), 0.18 * pulse, color.core);
            }
        }
    }
    if e.kind == Fx::Nova {
        blessing(m, v, ground_top(g, e.to), k, color);
    }
}

fn slash(m: &mut Mesh, v: &View, g: &Game, e: &Effect, k: f32) {
    let origin = ground(g.mode, e.from) + y(1.1);
    let whirl = e.kind == Fx::Whirl;
    let color = light(e.kind);
    let forward = xz(e.to - e.from).normalize_or(Vec3::X);
    let angle = forward.z.atan2(forward.x);
    let pulse = (k * PI).sin();
    let span = if whirl { TAU * 0.61 } else { 2.47 };
    let phase = if whirl {
        k * TAU * 1.31
    } else {
        angle - 1.22 + 3.84 * (1. - (1. - k).powi(2))
    };
    let r = if whirl {
        1.43 + 2.91 * k
    } else {
        1.44 + 0.64 * pulse
    };
    for side in 0..if whirl { 2 } else { 1 } {
        stroke(m, color, 22, |t| {
            let a = phase - t * span + PI * side as f32;
            let n = radial(a);
            let p = origin + n * r + y(0.36 * a.sin() - 0.21 * t);
            let w = (PI * t).sin() * 0.22 * pulse;
            (p, (n + y(0.41)) * w)
        });
    }
    if whirl {
        if k > 0.04 {
            contour(m, g.mode, e.to, 5. * k, 0.098 * (1. - k), color.core);
        }
    } else {
        eruption(m, v, ground(g.mode, e.to) + y(1.01), color, k, 0.68);
    }
}

fn trail(m: &mut Mesh, v: &View, g: &Game, e: &Effect, k: f32) {
    let delta = e.to - e.from;
    let normal = delta.normalize_or(Vec2::X).perp();
    let color = light(e.kind);
    if e.kind == Fx::FlameDash {
        let fade = ((1. - k) * 6.).min(1.);
        let count = (delta.length() * 4.8).ceil() as usize + 5;
        for j in 0..count {
            let s = j as f32;
            let p = e.from.lerp(e.to, s / (count - 1) as f32) + normal * (1.17 * (s * 2.41).sin());
            let origin = ground_top(g, p);
            let phase = (s * 0.714 + v.time * 1.63).fract();
            let height = (0.67 + 0.29 * (s + v.time * 4.8).sin()) * fade;
            if origin.distance_squared(v.eye) > 0.86 {
                flame(m, v, origin, height, s * 1.29);
                spark(
                    m,
                    v,
                    origin + y(phase + 0.24),
                    0.082 * (1. - phase) * fade,
                    color.core,
                );
            }
        }
        // Draw the exact capsule tested by Effect::fire_distance.
        let marker = Light {
            edge: team(e.team),
            core: team(e.team).lerp(Vec3::ONE, 0.31),
        };
        for side in [-1., 1.] {
            stroke(m, marker, 16, |f| {
                let p = e.from.lerp(e.to, f) + normal * (side * 1.5);
                (ground_top(g, p), xz(normal) * (0.043 * fade))
            });
            let point = if side > 0. { e.to } else { e.from };
            stroke(m, marker, 16, |f| {
                let n = Vec2::from_angle(-PI * f).rotate(normal) * side;
                (ground_top(g, point + n * 1.5), xz(n) * (0.043 * fade))
            });
        }
        return;
    }
    let end = ground_top(g, e.to) + y(0.97);
    let axis = xz(delta.normalize_or(Vec2::X));
    let angle = Quat::from_rotation_arc(Vec3::Y, axis);
    let remaining = 1. - k;
    for j in 0..4 {
        let seed = TAU * j as f32 * 0.25;
        stroke(m, color, 19, |f| {
            let a = seed + f * TAU * 1.4 + v.time * 8.;
            let n = xz(normal) * a.cos() + y(a.sin());
            let p = ground_top(g, e.from.lerp(e.to, f)) + y(0.97) + n * 0.42;
            (p, n * (0.069 * (PI * f).sin() * remaining))
        });
    }
    if e.kind == Fx::Blink {
        for j in 0..3 {
            let t = j as f32 * 0.33;
            let gate = ground_top(g, e.from.lerp(e.to, t)) + y(0.92);
            stroke(m, color, 23, |f| {
                let n = angle * radial(TAU * f);
                (
                    gate + n * (remaining * (0.61 + t * 0.43)),
                    n * 0.04 * remaining,
                )
            });
        }
    }
    eruption(m, v, end, color, k, 1.12);
}

/// Return true when the effect has been handled here. Ground fires retain
/// their persistent simulation-aligned field in the parent scene pass.
pub(super) fn impact(m: &mut Mesh, v: &View, g: &Game, fx: &Effect, k: f32) -> bool {
    use Fx::*;
    if matches!(fx.kind, Fire | Respawn | Death | Flag | Base) {
        return false;
    }
    let p = ground_top(g, fx.to);
    if p.distance_squared(v.eye) > 60. * 60. {
        return true;
    }
    let color = light(fx.kind);
    match fx.kind {
        Frostbolt | IceLance | Smite | Fireball | Ember | Bolt | Bash => {
            let center = p + y(1.03);
            if fx.kind == Fireball {
                for j in 0..9 {
                    let phase = j as f32 * 2.4;
                    let start = center + radial(phase) * (0.32 * k.sqrt()) - y(0.39);
                    flame(m, v, start, (1. - k) * (1.21 + 0.34 * phase.sin()), phase);
                }
            }
            if matches!(fx.kind, IceLance | Bolt) {
                shatter(m, v, center, k, color);
            }
            eruption(m, v, center, color, k, 1.24);
        }
        Slash | Whirl => slash(m, v, g, fx, k),
        Grace => {
            trail(m, v, g, fx, k);
            blessing(m, v, p, k, color);
        }
        Charge | Blink | FlameDash => trail(m, v, g, fx, k),
        Frost | Nova | Blast => wave(m, v, g, fx, k),
        Heal => blessing(m, v, p, k, color),
        Ward | Guard => {
            let pulse = (PI * k).sin();
            for j in 0..5 {
                let a = j as f32 * TAU / 5. + k * PI;
                let dir = radial(a);
                let q = p + dir * 0.77 + y(0.61 + 0.49 * k);
                let u = dir.cross(Vec3::Y) * 0.21 * pulse;
                let up = y(0.29 * pulse);
                let ridge = q + dir * 0.027 * pulse;
                m.quad(q - up, q - u, q + up, q + u, color.core, 3.);
                let r = u * 0.76;
                let s = up * 0.76;
                m.quad(ridge - s, ridge - r, ridge + s, ridge + r, color.edge, 3.);
                spark(m, v, q + dir * 0.041, 0.164 * pulse, color.core);
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify(m: &Mesh) {
        assert!(!m.vertices.is_empty());
        assert!(m.indices.len().is_multiple_of(3));
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        assert!(m.vertices.iter().all(|p| {
            Vec3::from_array(p.position).is_finite()
                && Vec3::from_array(p.color).is_finite()
                && Vec3::from_array(p.normal).is_finite()
                && (0.0..=11.0).contains(&p.material)
        }));
    }

    fn view(g: &Game) -> View {
        View::new(
            &Camera::default(),
            g,
            &Settings::default(),
            16. / 9.,
            false,
            g.time,
        )
    }

    #[test]
    fn cast_and_flight_visuals_follow_live_projectiles() {
        for (class, spec, slot, expected) in [
            (Class::Mage, Spec::Fire, 0, Fx::Fireball),
            (Class::Mage, Spec::Frost, 0, Fx::Frostbolt),
            (Class::Mage, Spec::Frost, 1, Fx::IceLance),
            (Class::Priest, Spec::Frost, 0, Fx::Smite),
            (Class::Priest, Spec::Frost, 1, Fx::Heal),
        ] {
            let mut g = Game::new_with_spec(Mode::Flags, class, Difficulty::Normal, 42, spec);
            g.step(COUNTDOWN_SECONDS, Input::default());
            for h in &mut g.heroes[1..] {
                h.stun = 5.;
            }
            let target = if expected == Fx::Heal { 1 } else { 10 };
            g.heroes[target].pos = g.heroes[0].pos + Vec2::X * 16.;
            g.heroes[target].hp -= 37.;
            g.select(Some(target));
            let duration = g.heroes[0].cast_times()[slot];
            let mut m = Mesh::default();
            g.step(
                (duration * 0.5).max(0.02),
                Input {
                    skill: Some(slot),
                    yaw: FRAC_PI_2,
                    ..Input::default()
                },
            );
            assert_eq!(g.heroes[0].cast_bar.is_some(), duration > 0.);
            draw(&mut m, &view(&g), &g, &[None; 30]);
            verify(&m);
            m.clear();
            g.step(duration * 0.5 + 0.21, Input::default());
            assert_eq!(g.projectiles[0].kind, expected);
            draw(&mut m, &view(&g), &g, &[None; 30]);
            verify(&m);
            let p = ground(g.mode, g.projectiles[0].pos);
            assert!(
                m.vertices
                    .iter()
                    .any(|v| Vec3::from_array(v.position).distance(p) < 2.7)
            );
        }
    }

    #[test]
    fn impacts_are_finite_at_start_peak_and_completion() {
        use Fx::*;
        let g = Game::new(Mode::Bases, Class::Mage, Difficulty::Easy, 5);
        let v = view(&g);
        let mut m = Mesh::default();
        for kind in [
            Grace, Bash, Ember, Bolt, Slash, Charge, Whirl, Guard, Frostbolt, IceLance, Fireball,
            Blast, FlameDash, Frost, Blink, Smite, Heal, Nova, Ward,
        ] {
            for k in [0., 0.45, 1.] {
                let e = Effect {
                    kind,
                    source: 0,
                    team: 0,
                    age: k,
                    duration: 1.,
                    amount: 0,
                    from: g.heroes[0].pos,
                    to: g.heroes[0].pos + Vec2::X * 6.,
                };
                m.clear();
                assert!(impact(&mut m, &v, &g, &e, k));
                verify(&m);
                assert!(m.indices.len() / 3 < 1800);
            }
        }
    }
}

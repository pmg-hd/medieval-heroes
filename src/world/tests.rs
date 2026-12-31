use super::*;
use crate::sim::{BASE_RADIUS, Class, Difficulty, Game};
use std::time::Instant;

#[test]
fn mirrored_routes_are_playable_and_objectives_stay_clear() {
    for mode in [Mode::Flags, Mode::Bases] {
        let mut max_grade = 0.0_f32;
        let mut deepest = f32::MAX;
        for x in -676..=676 {
            for z in -448..=448 {
                let p = vec2(x as f32, z as f32) * 0.25;
                let h = ground(mode, p);
                assert!((h - ground(mode, -p)).abs() < 0.001);
                assert!((terrain::road(mode, p) - terrain::road(mode, -p)).abs() < 0.001);
                let slope = |axis| (ground(mode, p + axis) - h) * 4.;
                let gradient = vec2(slope(Vec2::X * 0.25), slope(Vec2::Y * 0.25));
                max_grade = max_grade.max(gradient.length());
                deepest = deepest.min(h);
            }
        }
        eprintln!("{mode:?} peak grade {max_grade:.3}, minimum bed {deepest:.3} m");
        assert!((WATER - 0.25..WATER).contains(&deepest));
        assert!(max_grade < 0.72);
        let game = Game::new(mode, Class::Warrior, Difficulty::Normal, 1);
        let objectives: Vec<Vec2> = match mode {
            Mode::Flags => game.flags.iter().map(|flag| flag.home).collect(),
            Mode::Bases => game.bases.iter().map(|base| base.pos).collect(),
        };
        for &(x, z, r) in obstacles(mode) {
            assert!(obstacles(mode).contains(&(-x, -z, r)));
            assert!(
                (vec2(x, z).abs() + Vec2::splat(r))
                    .cmplt(bounds(mode))
                    .all()
            );
            for center in crate::sim::GRAVEYARDS {
                assert!(vec2(x, z).distance(center) > 5. + r);
                for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    assert_eq!(ground(mode, center), ground(mode, center + dir * 3.6));
                }
            }
            for hero in &game.heroes {
                assert!(vec2(x, z).distance(hero.pos) > r + 4.);
                assert!(ground(mode, hero.pos) > WATER);
            }
            for &objective in &objectives {
                assert!(ground(mode, objective) > WATER);
                assert!(terrain::road(mode, objective) <= -4.);
                assert!(vec2(x, z).distance(objective) > r + BASE_RADIUS);
            }
        }
    }
}

#[test]
fn moving_landmarks_are_bounded_and_the_gate_clears_before_release() {
    for mode in [Mode::Flags, Mode::Bases] {
        let mut g = Game::new(mode, Class::Warrior, Difficulty::Normal, 1);
        let mut m = Mesh::default();
        let start = vec3(-133., 5., 0.);
        let mut active = 0;
        let mut elapsed = std::time::Duration::ZERO;
        let mut max_tris = 0;
        for frame in 0..144 {
            let tick = frame as f32 * 0.17 - 5.;
            g.countdown = (-tick).max(0.);
            let eye = match frame {
                0..=40 => start,
                41..=80 => vec3(-53., 5., -13.),
                81..=109 => vec3(0., 3., 0.),
                _ => vec3(50., 5., 13.),
            };
            m.clear();
            let begin = Instant::now();
            animate(&mut m, &g, eye, tick);
            elapsed += begin.elapsed();
            max_tris = max_tris.max(m.indices.len() / 3);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
            assert!(
                m.vertices
                    .iter()
                    .all(|v| Vec3::from_array(v.position).is_finite()
                        && Vec3::from_array(v.normal).is_normalized()
                        && Vec3::from_array(v.color).is_finite())
            );
            let in_opening = m
                .vertices
                .iter()
                .filter(|v| {
                    let [x, _, z] = v.position;
                    (x + memorial::GATE).abs() < 0.19 && z.abs() < 6.3 && v.material == 2.
                })
                .count();
            if frame == 0 {
                active = in_opening;
            }
            if tick >= 0. {
                assert_eq!(in_opening, 0);
            }
        }
        assert!(active > 100);
        assert!(max_tris < 16_000);
        eprintln!(
            "{mode:?} max moving triangles {max_tris}, average CPU build time {:?}",
            elapsed / 144
        );
    }
}

#[test]
fn every_quality_level_builds_valid_bounded_geometry() {
    for mode in [Mode::Flags, Mode::Bases] {
        let mut previous = 0;
        for quality in 0..=2 {
            let start = Instant::now();
            let m = build(mode, quality);
            let count = m.vertices.len();
            let tris = m.indices.len() / 3;
            let mut kinds = [0; 11];
            let elapsed = start.elapsed();
            for v in &m.vertices {
                assert!(Vec3::from_array(v.position).is_finite());
                assert!(Vec3::from_array(v.normal).is_normalized());
                let color = Vec3::from_array(v.color);
                assert!(
                    color.is_finite() && color.min_element() >= 0. && color.max_element() <= 1.
                );
                assert!(v.material.is_finite());
                kinds[v.material as usize] += 1;
            }
            eprintln!("{mode:?} level {quality}, {count} vertices, {tris} triangles, {elapsed:?}");
            assert_eq!(m.indices.len() % 3, 0);
            assert!(m.indices.iter().all(|&i| (i as usize) < count));
            let mut worst = 0.0_f32;
            for tri in m.indices.chunks_exact(3) {
                let a = m.vertices[tri[0] as usize];
                if a.material != 9. {
                    continue;
                }
                let b = m.vertices[tri[1] as usize];
                let c = m.vertices[tri[2] as usize];
                let center = (Vec3::from_array(a.position)
                    + Vec3::from_array(b.position)
                    + Vec3::from_array(c.position))
                    / 3.;
                worst = worst.max((ground(mode, vec2(center.x, center.z)) - center.y).abs());
            }
            eprintln!("{mode:?} level {quality} max surface error {worst:.4} m");
            assert!(worst < 0.055);
            assert!(kinds[5..=10].iter().all(|&k| k > 0));
            assert!(tris > previous);
            assert!(tris <= 1_550_000);
            assert!(count * std::mem::size_of::<crate::mesh::Vertex>() < 128 * 1024 * 1024);
            previous = tris;
        }
    }
}

#[test]
fn perimeter_meshes_stay_outside_the_camera_margin() {
    for mode in [Mode::Flags, Mode::Bases] {
        for level in 0..=2 {
            let mut arena = Arena {
                mode,
                level,
                mesh: Mesh::default(),
            };
            arena.mountains();
            if mode == Mode::Bases {
                arena.skyline();
            } // Flag keeps are playable interiors.
            arena.exterior();
            let m = arena.mesh;
            for tri in m.indices.chunks_exact(3) {
                let vertices = [tri[0], tri[1], tri[2]]
                    .map(|i| Vec3::from_array(m.vertices[i as usize].position));
                let min = vertices[0].min(vertices[1]).min(vertices[2]);
                let max = vertices[0].max(vertices[1]).max(vertices[2]);
                // Tree canopies above the character's orbit may overhang the edge.
                if min.y > 8. {
                    continue;
                }
                let extent = if mode == Mode::Flags { 171. } else { 147. };
                let depth = bounds(mode).y + 2.;
                let outside = min.x >= extent
                    || max.x <= -extent
                    || min.z >= depth
                    || max.z <= -depth
                    || (0..3).any(|i| {
                        let edge = vertices[i] - vertices[(i + 1) % 3];
                        let axis = vec3(edge.z, 0., -edge.x);
                        let support = axis.abs().dot(vec3(extent, 0., depth));
                        axis.length_squared() > 0.
                            && (vertices.iter().all(|p| p.dot(axis) >= support)
                                || vertices.iter().all(|p| p.dot(axis) <= -support))
                    });
                assert!(
                    outside,
                    "{mode:?} perimeter overlaps padded bounds at {vertices:?}"
                );
            }
        }
    }
}

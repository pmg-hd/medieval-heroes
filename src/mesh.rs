use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    pub material: f32,
}
#[derive(Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}
pub fn rgb(h: u32) -> Vec3 {
    Vec3::new(
        (h >> 16 & 255) as f32,
        (h >> 8 & 255) as f32,
        (h & 255) as f32,
    ) / 255.
}
impl Mesh {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }
    pub fn vertex(&mut self, p: Vec3, n: Vec3, color: Vec3, mat: f32) -> u32 {
        let i = self.vertices.len() as u32;
        self.vertices.push(Vertex {
            position: p.into(),
            normal: n.into(),
            color: color.into(),
            material: mat,
        });
        i
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Vec3, mat: f32) {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let i = self.vertex(a, n, color, mat);
        self.vertex(b, n, color, mat);
        self.vertex(c, n, color, mat);
        self.indices.extend([i, i + 1, i + 2]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: Vec3, mat: f32) {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let i = self.vertex(a, n, color, mat);
        for p in [b, c, d] {
            self.vertex(p, n, color, mat);
        }
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn box3(
        &mut self,
        center: Vec3,
        half_extents: Vec3,
        rotation: Quat,
        color: Vec3,
        mat: f32,
    ) {
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| rotation * (v * half_extents));
        for (n, u, v) in [(x, y, z), (y, z, x), (z, x, y)] {
            for sign in [-1., 1.] {
                let o = center + n * sign;
                let v = v * sign;
                self.quad(o - u - v, o + u - v, o + u + v, o - u + v, color, mat);
            }
        }
    }
    pub fn sphere(
        &mut self,
        center: Vec3,
        radii: Vec3,
        rotation: Quat,
        color: Vec3,
        mat: f32,
        sides: usize,
    ) {
        let rings = (sides / 2).max(3);
        for j in 0..=rings {
            let (r, h) = (PI * j as f32 / rings as f32).sin_cos();
            for k in 0..sides {
                let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
                let n = Vec3::new(c * r, h, s * r);
                let i = self.vertex(
                    center + rotation * (n * radii),
                    rotation * (n / radii.max(Vec3::splat(0.00001))).normalize(),
                    color,
                    mat,
                );
                if j > 0 {
                    let v = sides as u32;
                    let b = if k + 1 == sides { i + 1 - v } else { i + 1 };
                    self.indices.extend([i - v, b - v, i, b - v, b, i]);
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tube(
        &mut self,
        a: Vec3,
        b: Vec3,
        r1: f32,
        r2: f32,
        color: Vec3,
        mat: f32,
        sides: usize,
    ) {
        let dir = (b - a).normalize_or(Vec3::Y);
        let u = dir.any_orthonormal_vector();
        let v = dir.cross(u);
        let cap = self.vertex(a, -dir, color, mat);
        self.vertex(b, dir, color, mat);
        for k in 0..sides {
            let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
            let d = u * c + v * s;
            let n = (d * (b - a).length() + dir * (r1 - r2)).normalize_or(d);
            let i = self.vertex(a + d * r1, n, color, mat);
            self.vertex(b + d * r2, n, color, mat);
            self.vertex(a + d * r1, -dir, color, mat);
            self.vertex(b + d * r2, dir, color, mat);
            let j = if k + 1 == sides { cap + 2 } else { i + 4 };
            self.indices.extend([
                i,
                j,
                i + 1,
                j,
                j + 1,
                i + 1,
                cap,
                j + 2,
                i + 2,
                cap + 1,
                i + 3,
                j + 3,
            ]);
        }
    }
    pub fn ring(
        &mut self,
        center: Vec3,
        radius: f32,
        width: f32,
        color: Vec3,
        mat: f32,
        segments: usize,
    ) {
        let start = self.vertices.len() as u32;
        for k in 0..segments {
            let (s, c) = (TAU * k as f32 / segments as f32).sin_cos();
            let dir = Vec3::new(s, 0., c);
            let i = self.vertex(center + dir * (radius - width * 0.5), Vec3::Y, color, mat);
            self.vertex(center + dir * (radius + width * 0.5), Vec3::Y, color, mat);
            let j = if k + 1 == segments { start } else { i + 2 };
            self.indices.extend([i, i + 1, j, j, i + 1, j + 1]);
        }
    }
}

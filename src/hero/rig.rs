//! The v2 pack contains bind geometry, weights, UVs, blink deltas and lock IDs.
use glam::Vec3;
use std::sync::LazyLock;

pub(super) const BONES: usize = 15;
pub(super) const TAILS: usize = 16;
pub(super) const LOCKS: usize = TAILS + 8;
pub(super) const LINKS: usize = 5;
pub(super) const PARENT: [usize; BONES] = [0, 0, 1, 1, 3, 0, 5, 6, 1, 8, 0, 10, 11, 4, 9];
pub(super) struct Point {
    pub position: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
    pub blink: Vec3,
    pub kind: u8,
    /// Zero denotes a static vertex. Other values are one-based guide IDs.
    pub lock: u8,
    pub along: f32,
    pub joint: [u8; 4],
    pub weight: [f32; 4],
}

pub(super) struct Part {
    pub points: Vec<Point>,
    pub indices: Vec<u16>,
}

pub(super) struct Rig {
    pub pivot: [Vec3; BONES],
    pub body: [Part; 2],
    pub guides: [[Vec3; LINKS + 1]; LOCKS],
}

/// Fit the guides once to the dense ribbons. Bind the distant mesh to those
/// same curves so changing level of detail cannot change the simulation.
fn fit_guides(body: &mut [Part; 2]) -> [[Vec3; LINKS + 1]; LOCKS] {
    let mut bottom = [f32::INFINITY; LOCKS];
    let mut top = [f32::NEG_INFINITY; LOCKS];
    for v in &body[0].points {
        if v.lock != 0 {
            let i = v.lock as usize - 1;
            bottom[i] = bottom[i].min(v.position.y);
            top[i] = top[i].max(v.position.y);
        }
    }
    let mut centers = [[Vec3::ZERO; LINKS + 1]; LOCKS];
    let mut weights = [[0.; LINKS + 1]; LOCKS];
    for (lod, part) in body.iter_mut().enumerate() {
        for v in &mut part.points {
            if v.lock == 0 {
                continue;
            }
            let i = v.lock as usize - 1;
            let span = (top[i] - bottom[i]).max(0.001);
            // Keep the knot of each tail and the scalp under the fringe fixed.
            let pin = if i < TAILS { 0.10 } else { 0.34 };
            let depth = (top[i] - v.position.y) / span;
            v.along = ((depth - pin) / (1. - pin)).clamp(0., 1.) * LINKS as f32;
            if lod == 0 && depth > pin * 0.5 {
                for j in 0..=LINKS {
                    let w = (1. - (j as f32 - v.along).abs()).max(0.);
                    centers[i][j] += v.position * w;
                    weights[i][j] += w;
                }
            }
        }
    }
    for (i, curve) in centers.iter_mut().enumerate() {
        if !bottom[i].is_finite() {
            continue;
        }
        for j in 0..=LINKS {
            if weights[i][j] > 0. {
                curve[j] /= weights[i][j];
            } else if j > 0 {
                curve[j] = curve[j - 1];
            }
        }
    }
    centers
}
struct Input(&'static [u8]);
impl Input {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (read, rest) = self
            .0
            .split_first_chunk::<N>()
            .expect("Incomplete hero data");
        self.0 = rest;
        *read
    }
    fn scalar(&mut self) -> f32 {
        f32::from_le_bytes(self.take())
    }
    fn vector(&mut self) -> Vec3 {
        Vec3::new(self.scalar(), self.scalar(), self.scalar())
    }
    fn signed(&mut self) -> Vec3 {
        Vec3::from_array(self.take().map(|v| v as i8 as f32))
    }
    fn point(&mut self) -> Point {
        let position = self.vector();
        let normal = self.signed().normalize_or(Vec3::Y);
        let [kind] = self.take();
        let mut uv = || u16::from_le_bytes(self.take()) as f32 / 65535.;
        let color = Vec3::new(uv(), uv(), 0.);
        let mut joint = self.take::<4>();
        let mut weight = self.take::<4>().map(f32::from);
        // Cloth vertices can have more than one influence. Keep the largest
        // first, so rigid points only require one transform at runtime.
        for i in 1..4 {
            if weight[i] > weight[0] {
                joint.swap(i, 0);
                weight.swap(i, 0);
            }
        }
        let sum = weight.iter().sum::<f32>();
        assert!(sum > 0. && joint.iter().all(|j| (*j as usize) < BONES));
        let blink = self.signed() / 1800.;
        let [lock] = self.take();
        assert!(lock == 0 || (kind == 1 && lock as usize <= LOCKS));
        Point {
            position,
            normal,
            color,
            blink,
            kind,
            lock,
            along: 0.,
            joint,
            weight: weight.map(|v| v / sum),
        }
    }
    fn part(&mut self) -> Part {
        let vertices = u32::from_le_bytes(self.take());
        let indices = u32::from_le_bytes(self.take());
        Part {
            points: (0..vertices).map(|_| self.point()).collect(),
            indices: (0..indices)
                .map(|_| u16::from_le_bytes(self.take()))
                .collect(),
        }
    }
    fn rig(&mut self) -> Rig {
        let pivot = std::array::from_fn(|_| self.vector());
        let mut body = std::array::from_fn(|_| self.part());
        Rig {
            pivot,
            guides: fit_guides(&mut body),
            body,
        }
    }
}
pub(super) static RIGS: LazyLock<[Rig; 2]> = LazyLock::new(|| {
    let mut bytes = Input(include_bytes!("../../assets/heroes/vanguard.mhb"));
    assert_eq!(bytes.take::<4>(), *b"MHV2");
    let rigs = [bytes.rig(), bytes.rig()];
    assert!(bytes.0.is_empty());
    rigs
});

//! Playable end courts and two approaches. Coordinates are mirrored by team.
//! All contact, ray tests and route selection use this same floor plan.
use super::*;
pub const FLAG: f32 = 163.;
pub const FRONT: f32 = 137.38;
pub const END: f32 = 156.;
pub const BACK: f32 = 169.;
pub const INNER: f32 = 3.;
pub const OUTER: f32 = 13.;

pub fn resolve(pos: Vec2, r: f32) -> Vec2 {
    let mut p = pos.abs().min(vec2(BACK - r, 78.));
    if p.x > FRONT - r {
        if p.y > OUTER - r {
            if p.x - FRONT < p.y - OUTER {
                p.x = FRONT - r;
            } else {
                p.y = OUTER - r;
            }
        } else if p.x < END + r && p.y < INNER + r {
            if p.x - FRONT < INNER - p.y {
                p.x = FRONT - r;
            } else if END - p.x < INNER - p.y {
                p.x = END + r;
            } else {
                p.y = INNER + r;
            }
        }
    }
    vec2(p.x.copysign(pos.x), p.y.copysign(pos.y))
}
pub fn blocked(mode: Mode, p: Vec2) -> bool {
    mode == Mode::Flags
        && p.x.abs() >= FRONT
        && (p.y.abs() >= OUTER || p.x.abs() >= BACK || (p.x.abs() <= END && p.y.abs() <= INNER))
}
pub fn trace(a: Vec2, b: Vec2) -> Option<Vec2> {
    if a.x.abs().max(b.x.abs()) < FRONT {
        return None;
    }
    let d = b - a;
    let mut hit = 1.01f32;
    for side in [-1., 1.] {
        for (lo, hi) in [
            (vec2(FRONT, -INNER), vec2(END, INNER)),
            (vec2(FRONT, OUTER), vec2(177., 84.)),
            (vec2(FRONT, -84.), vec2(177., -OUTER)),
        ] {
            let mut first = 0f32;
            let mut last = 1f32;
            for j in 0..2 {
                let x = a[j] * side;
                let v = d[j] * side;
                if v.abs() < 1e-6 {
                    if x < lo[j] || x > hi[j] {
                        last = -1.;
                    }
                } else {
                    let l = (lo[j] - x) / v;
                    let h = (hi[j] - x) / v;
                    first = first.max(l.min(h));
                    last = last.min(l.max(h));
                }
            }
            if last >= first {
                hit = hit.min(first);
            }
        }
    }
    (hit <= 1.).then_some(a + hit * d)
}
pub fn waypoint(mode: Mode, from: Vec2, to: Vec2, seat: usize) -> Vec2 {
    if mode != Mode::Flags {
        return to;
    }
    // Exit the current keep first, regardless of which team owns it.
    let side = from.x.signum();
    for s in [side, -side] {
        let x = from.x * s;
        let tx = to.x * s;
        if x.max(tx) < FRONT - 0.5 {
            continue;
        }
        let lane = if (FRONT - 0.5..END + 0.5).contains(&x) && from.y.abs() > 3. {
            from.y.signum()
        } else if (FRONT..END).contains(&tx) && to.y.abs() > 3. {
            to.y.signum()
        } else if from.y.abs() > 3. {
            from.y.signum()
        } else if seat.is_multiple_of(2) {
            s
        } else {
            -s
        };
        let z = lane * 8.;
        if x < FRONT - 0.5 && tx >= FRONT - 0.5 {
            if x < 133. || (from.y - z).abs() > 3.4 {
                return vec2(134.5 * s, z);
            }
            return vec2(143. * s, z);
        }
        if x >= END + 0.5 && tx < END + 0.5 {
            if x > 160. || (from.y - z).abs() > 3.4 {
                return vec2(159. * s, z);
            }
            return vec2(149. * s, z);
        }
        if (FRONT - 0.5..END + 0.5).contains(&x) {
            if tx < FRONT - 0.5 {
                return vec2(133. * s, z);
            }
            if tx >= END + 0.5 {
                return vec2(160. * s, z);
            }
            if to.y * from.y < 0. {
                return vec2(if x > 147. { 160. } else { 133. } * s, z);
            }
        }
    }
    to
}

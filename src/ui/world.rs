//! Dynamic overhead tags, navigation and radar.
use super::*;
pub(super) const LETTERS: [&str; 5] = ["A", "B", "C", "D", "E"];
pub(super) struct Objective {
    kind: Icon,
    label: String,
    pos: Vec2,
    col: C,
}
impl Canvas {
    pub(super) fn objective(&self, g: &Game) -> Objective {
        let l = self.lang;
        let h = &g.heroes[0];
        if g.mode == Mode::Bases {
            let (i, b) = g
                .bases
                .iter()
                .enumerate()
                .min_by_key(|(_, b)| {
                    let dist = h.pos.distance(b.pos);
                    let taken = b.owner == Some(0) && !b.contested && dist > BASE_RADIUS;
                    (taken, (dist * 100.) as i32)
                })
                .unwrap();
            let action = if b.contested {
                l.t("Contested")
            } else if b.owner == Some(0) {
                l.t("Defending")
            } else if h.pos.distance(b.pos) < BASE_RADIUS {
                l.t("Capturing")
            } else {
                l.t("Capture base")
            };
            Objective {
                kind: Icon::Tower,
                label: format!("{action}   {}", LETTERS[i]),
                pos: b.pos,
                col: team(b.owner.unwrap_or(2)),
            }
        } else {
            let [blue, red] = &g.flags;
            let (label, pos, col) = if red.carrier == Some(0) {
                if blue.at_home() {
                    (l.t("Bring it home"), blue.home, CYAN)
                } else {
                    (l.t("Wait at your stand"), blue.home, CYAN)
                }
            } else if !blue.at_home() {
                (
                    if blue.carrier.is_some() {
                        l.t("Stop their carrier")
                    } else {
                        l.t("Return your flag")
                    },
                    blue.pos,
                    CYAN,
                )
            } else if red.carrier.is_some() {
                (l.t("Escort your carrier"), red.pos, GREEN)
            } else {
                (l.t("Take the red flag"), red.pos, RED)
            };
            Objective {
                kind: Icon::Flag,
                label: label.into(),
                pos,
                col,
            }
        }
    }
    pub(super) fn navigation(&self, a: &App, goal: &Objective) {
        let y = self.full.bottom() - 100.;
        let x = self.full.left() + 50.;
        let g = &a.g;
        let d = goal.pos - g.heroes[0].pos;
        let p = pos2(x, y);
        self.glow(p + vec2(68., 19.), 286., 120., dark(205));
        self.p.circle_filled(p, 25., dark(213));
        self.p.circle_stroke(p, 24., (1., faded(goal.col, 0.60)));
        if d.length() > 2.0 {
            let route =
                medieval_heroes::world::keep::waypoint(g.mode, g.heroes[0].pos, goal.pos, 0);
            self.bearing(p, route - g.heroes[0].pos, a.cam.yaw, 16., goal.col);
        } else {
            self.icon(goal.kind, p, 12., goal.col);
        }
        self.title(x + 38., y - 10., L, 17.5, IVORY, &goal.label);
        self.text(
            x + 38.,
            y + 14.,
            L,
            15.,
            goal.col,
            format!("{:.0} m    ·    {}", d.length(), self.lang.map(g.mode)),
        );
        let support = g.heroes[0].class == Class::Priest;
        self.keycap(
            center(x - 2., y + 56., if support { 78. } else { 43. }, 24.),
            if support { "Ctrl+Tab" } else { "Tab" },
            FAINT,
        );
        self.text(
            x + if support { 48. } else { 29. },
            y + 56.,
            L,
            14.,
            IVORY,
            if support {
                self.lang.t("Cycle allies")
            } else {
                self.lang.t("Cycle enemies")
            },
        );
    }
    pub(super) fn radar(&self, g: &Game, cam: &crate::Camera) {
        let o = pos2(self.full.right() - 138., self.full.top() + 96.);
        let r = center(o.x, o.y, 234., 155.);
        self.p.rect_filled(r, 18, dark(206));
        self.p
            .rect_stroke(r, 18, (1., faded(IVORY, 0.38)), StrokeKind::Inside);
        let point = |p: Vec2| o + vec2(p.x, p.y) * if g.mode == Mode::Flags { 0.63 } else { 0.60 };
        // The main route passes through the heart of both maps. Draw its
        // branches beneath the markers, including the valley's river crossing.
        let lane = faded(GOLD, 0.19);
        self.line(
            point(Vec2::new(-126., 0.)),
            point(Vec2::new(126., 0.)),
            4.,
            lane,
        );
        if g.mode == Mode::Flags {
            for side in [-1., 1.] {
                for z in [-8., 8.] {
                    let a = point(Vec2::new(125. * side, 0.));
                    let b = point(Vec2::new(135. * side, z));
                    let c = point(Vec2::new(159. * side, z));
                    self.line(a, b, 3., lane);
                    self.line(b, c, 5., faded(GOLD, 0.4));
                    self.line(c, point(Vec2::new(163. * side, 0.)), 4., lane);
                }
            }
            let river = (-39..=39)
                .map(|j| {
                    let z = j as f32 * 2.;
                    point(Vec2::new(4.4 * (z * 0.137).sin(), z))
                })
                .collect();
            self.p
                .add(egui::Shape::line(river, (8., faded(CYAN, 0.17))));
            for side in [-1., 1.] {
                let branch = (-12..=12)
                    .map(|j| {
                        let u = j as f32 / 12.;
                        point(Vec2::new(125. * u, side * 52. * (1. - u * u)))
                    })
                    .collect();
                self.p.add(egui::Shape::line(branch, (2., lane)));
            }
        } else {
            for side in [1, 3] {
                for base in [0, 2, 4] {
                    self.line(point(g.bases[side].pos), point(g.bases[base].pos), 2., lane);
                }
            }
        }
        for x in [-100., -50., 0., 50., 100.] {
            self.line(
                point(Vec2::new(x, -78.)),
                point(Vec2::new(x, 78.)),
                1.,
                faded(FAINT, 0.10),
            );
        }
        for y in [-50., 0., 50.] {
            self.line(
                point(Vec2::new(-136., y)),
                point(Vec2::new(136., y)),
                1.,
                faded(FAINT, 0.10),
            );
        }
        for (team_id, &pos) in GRAVEYARDS.iter().enumerate() {
            let p = point(pos);
            self.p.circle_filled(p, 8.5, INK);
            self.icon(Icon::Grave, p, 6., team(team_id));
        }
        for (i, h) in g
            .heroes
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, v)| v.alive())
        {
            let p = point(h.pos);
            self.p.circle_filled(p, 3.7, dark(219));
            self.p.circle_filled(p, 2.4, team(h.team));
            if g.target == Some(i) {
                self.p.circle_stroke(p, 5., (1., IVORY));
            }
        }
        if g.mode == Mode::Flags {
            for (i, f) in g.flags.iter().enumerate() {
                let p = point(f.pos);
                let c = team(i);
                self.p.circle_stroke(point(f.home), 8., (1., c));
                self.icon(Icon::Flag, p + vec2(6., -8.), 10., c);
                if f.carrier.is_some() {
                    self.p
                        .circle_stroke(p, 5. + (self.t * 2.).fract() * 6., (1., GOLD));
                }
            }
        } else {
            for (i, b) in g.bases.iter().enumerate() {
                let p = point(b.pos);
                self.p.circle_filled(p, 9., INK);
                self.title(p.x, p.y, M, 13., team(b.owner.unwrap_or(2)), LETTERS[i]);
            }
        }
        let p = point(g.heroes[0].pos);
        let d = vec2(cam.yaw.sin(), cam.yaw.cos());
        let n = vec2(d.y, -d.x);
        self.poly(
            vec![p, p + (d + n * 0.68) * 38., p + (d - n * 0.68) * 38.],
            faded(IVORY, 0.15),
        );
        self.p.add(egui::Shape::convex_polygon(
            vec![p + d * 10., p - d * 5. + n * 5., p - d * 5. - n * 5.],
            IVORY,
            Stroke::new(1.0_f32, INK),
        ));
    }
    pub(super) fn actors(
        &self,
        a: &App,
        v: &View,
        goal: &Objective,
        fx: &signals::Feedback,
    ) -> Option<usize> {
        let g = &a.g;
        let f = self.full;
        let h = &g.heroes[0];
        let project = |pos: Vec2, height: f32| {
            let q = v.project(ground(g.mode, pos) + glam::Vec3::Y * height)?;
            Some(f.min + vec2(q.x * f.width(), q.y * f.height()))
        };
        let mut possible = None;
        let clearance = flags::reserved(g);
        let mut placed = vec![
            rect(
                f.left(),
                f.top(),
                368.,
                if g.target.is_some() { 176. } else { 98. },
            ),
            rect(f.right() - 267., f.top(), 267., 182.),
            center(
                640.,
                f.top() + clearance * 0.5,
                if clearance > 145. { 550. } else { 431. },
                clearance,
            ),
            center(640., f.bottom() - 71., 532., 142.),
        ];
        if a.s.fps > 0 {
            placed.push(rect(f.left(), f.top() + 184., 332., 81.));
        }
        let distance = h.pos.distance(goal.pos);
        if distance > 5.0
            && let Some(p) = project(goal.pos, 2.9)
        {
            let o = pos2(
                p.x.clamp(f.left() + 66., f.right() - 66.),
                (p.y - 47. + (self.t * 2.).sin() * 4.)
                    .clamp(f.top() + clearance + 23., f.bottom() - 246.),
            );
            let b = center(o.x, o.y, 99., 31.);
            if placed.iter().all(|rect| !rect.intersects(b)) {
                self.line(o, p, 1., faded(goal.col, 0.72));
                self.star(p, 5., goal.col);
                self.p.rect_filled(b, 17, dark(210));
                self.icon(goal.kind, o - vec2(29., 0.), 9., goal.col);
                self.title(o.x + 10., o.y, M, 14., IVORY, format!("{distance:.0} m"));
                placed.push(b.expand(3.));
            }
        }
        let mut order: Vec<_> = g
            .heroes
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, other)| other.alive())
            .collect();
        order.sort_by_key(|(i, other)| {
            (
                Some(*i) != g.target,
                (other.pos.distance(h.pos) * 10.) as i32,
            )
        });
        for (i, other) in order {
            if v.obstructs(ground(g.mode, other.pos)) || !g.line_of_sight(h.pos, other.pos) {
                continue;
            }
            let d = h.pos.distance(other.pos);
            let selected = Some(i) == g.target;
            let carrier = g.mode == Mode::Flags && g.flags.iter().any(|f| f.carrier == Some(i));
            let Some(mut p) = project(other.pos, 2.02) else {
                if selected && project(other.pos, 1.).is_none() {
                    let delta = other.pos - h.pos;
                    let side = if (a.cam.yaw - delta.x.atan2(delta.y)).sin() > 0. {
                        1.
                    } else {
                        -1.
                    };
                    let x = 640. + side * (f.width() * 0.5 - 74.);
                    let o = pos2(x, 360.);
                    let r = center(x, 360., 120., 35.);
                    self.p.rect_filled(r, 17, dark(215));
                    self.icon(
                        if side < 0. { Icon::Back } else { Icon::Next },
                        o + vec2(40. * side, 0.),
                        10.,
                        team(other.team),
                    );
                    self.fit(
                        center(x - 12. * side, 360., 79., 26.),
                        14.,
                        IVORY,
                        other.name,
                    );
                    placed.push(r);
                }
                continue;
            };
            if let Some(at) = project(other.pos, 0.15) {
                let r = Rect::from_two_pos(p, at)
                    .expand2(vec2(((at.y - p.y) * 0.225).clamp(9., 49.), 4.));
                if possible.is_none() && r.contains(self.mouse) {
                    possible = Some(i);
                }
            }
            if (!selected && !carrier && d > 28.)
                || p.y < f.top() + 55.
                || p.y > f.bottom() - 142.
                || p.x < f.left() + 30.
                || p.x > f.right() - 30.
            {
                continue;
            }
            let label = d < 13. || selected || carrier;
            let w = if label { 86. } else { 35. };
            let mut r = if label {
                center(p.x, p.y - 11., w, 27.)
            } else {
                center(p.x, p.y - 3., w, 8.)
            };
            if placed.iter().any(|o| o.intersects(r)) {
                if !(selected || carrier) {
                    continue;
                }
                let Some(step) = [
                    vec2(-102., 0.),
                    vec2(102., 0.),
                    vec2(0., -39.),
                    vec2(0., 38.),
                ]
                .into_iter()
                .find(|offset| {
                    let shifted = r.translate(*offset);
                    f.contains_rect(shifted) && placed.iter().all(|o| !o.intersects(shifted))
                }) else {
                    continue;
                };
                self.line(p, p + step, 1., faded(team(other.team), 0.64));
                r = r.translate(step);
                p += step;
            }
            placed.push(r);
            let c = team(other.team);
            if label {
                self.p.rect_filled(r, 4, dark(195));
                self.title(
                    p.x,
                    p.y - 16.,
                    M,
                    12.,
                    if selected { GOLD } else { IVORY },
                    other.name,
                );
                if carrier {
                    let badge = p + vec2(-44., -13.);
                    self.p.circle_filled(badge, 12., INK);
                    self.icon(Icon::Flag, badge, 8., team(1 - other.team));
                }
                if selected {
                    self.p.rect_stroke(r, 4, (1., GOLD), StrokeKind::Outside);
                }
            }
            fx.health_bar(self, i, center(p.x, p.y - 3., w - 4., 6.), c);
            if r.contains(self.mouse) {
                possible = Some(i);
            }
        }
        for e in &g.effects {
            if e.amount != 0
                && e.source == 0
                && e.age < 0.65
                && let Some(mut p) = project(e.to, 2.12 + e.age * 1.37)
            {
                p.x += 54.;
                for _ in 0..4 {
                    if placed
                        .iter()
                        .all(|r| !r.intersects(center(p.x, p.y, 48., 28.)))
                    {
                        break;
                    }
                    if p.y < 169. {
                        p.y += 42.;
                        p.x += 40.;
                    } else {
                        p.y -= 24.;
                    }
                }
                let fade = (1. - (e.age - 0.45) * 5.).clamp(0., 1.);
                let size = 21. + 7. * (1. - e.age * 4.).max(0.);
                self.title(
                    p.x + 1.,
                    p.y + 2.,
                    M,
                    size,
                    faded(INK, fade),
                    format!("{:+}", e.amount),
                );
                self.title(
                    p.x,
                    p.y,
                    M,
                    size,
                    faded(if e.amount > 0 { CYAN } else { GOLD }, fade),
                    format!("{:+}", e.amount),
                );
            }
        }

        possible
    }
}

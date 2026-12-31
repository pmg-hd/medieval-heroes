//! Vector art, light effects and shared controls.
use super::*;
#[derive(Copy, Clone)]
pub(super) enum Icon {
    Back,
    Next,
    Play,
    Settings,
    Book,
    Quit,
    Globe,
    Sword,
    Star,
    Cross,
    Flag,
    Tower,
    Snow,
    Flame,
    Check,
    Rotate,
    Zoom,
    Grave,
    Shield,
    Target,
    Mouse,
    Sun,
}
impl Icon {
    pub fn class(class: Class) -> Self {
        match class {
            Class::Warrior => Self::Sword,
            Class::Mage => Self::Star,
            Class::Priest => Self::Cross,
        }
    }
}
impl Canvas {
    pub(super) fn special_icon(&self, r: Rect, class: Class, spec: Spec) {
        let col = accent(class, spec);
        let c = r.center();
        let s = r.width() * 0.5;
        self.p.rect_filled(r, 9, C::from_rgb(12, 19, 39));
        let p = self.p.with_clip_rect(r.shrink(2.));
        for i in (1..=12).rev() {
            p.circle_filled(c, s * i as f32 / 12., faded(col, 0.105));
        }
        let point = |x: f32, y: f32| c + vec2(x, y) * s;
        let facet = |a, b, d, tint| {
            p.add(egui::Shape::convex_polygon(
                vec![a, b, d],
                tint,
                Stroke::NONE,
            ));
        };
        match (class, spec) {
            (Class::Mage, Spec::Frost) => {
                for j in 0..6 {
                    let a = j as f32 * PI / 3. + 0.12;
                    let axis = vec2(a.sin(), a.cos());
                    let side = vec2(axis.y, -axis.x);
                    let top = c + axis * s * 0.90;
                    let waist = c + axis * s * 0.41;
                    for sign in [-1., 1.] {
                        let b = waist + side * sign * s * 0.14;
                        facet(c, top, b, if sign > 0. { IVORY } else { col });
                        facet(b, waist, b + side * sign * s * 0.17 + axis * s * 0.18, CYAN);
                    }
                }
                self.star(c, s * 0.33, C::WHITE);
            }
            (Class::Mage, Spec::Fire) => {
                for j in 0..9 {
                    let t = j as f32 / 8.;
                    facet(
                        point(-0.64 + t * 0.94, 0.21 + t * 0.50),
                        point(0.28 + t * 0.61, -0.32 - t * 0.56),
                        point(-0.07, 0.13),
                        if j % 2 == 0 { col } else { GOLD },
                    );
                }
                let o = point(-0.18, 0.22);
                for (radius, color) in [(0.42, col), (0.33, GOLD), (0.22, IVORY)] {
                    p.circle_filled(o, s * radius, color);
                }
                self.star(o, s * 0.54, C::WHITE);
            }
            (Class::Warrior, _) => {
                for j in 0..9 {
                    let a = j as f32 * TAU / 9.;
                    let dir = vec2(a.cos(), a.sin());
                    facet(
                        c,
                        c + dir * 0.93 * s,
                        c + dir * s * 0.42 + vec2(dir.y, -dir.x) * s * 0.13,
                        GOLD,
                    );
                }
                p.line_segment([point(-0.71, 0.77), c], (s * 0.24, C::from_rgb(88, 41, 32)));
                for (radius, color) in [(0.43, IVORY), (0.35, col), (0.26, dark(200))] {
                    p.circle_filled(c, s * radius, color);
                }
                self.star(c, s * 0.23, IVORY);
            }
            (Class::Priest, _) => {
                for side in [-1., 1.] {
                    for j in 0..5 {
                        let t = j as f32 * 0.2;
                        let tip = point(side * (0.94 - 0.36 * t), -0.68 + 1.15 * t);
                        let base = point(side * 0.08, 0.19 + t * 0.6);
                        facet(tip, base, point(side * 0.5, t - 0.03), IVORY);
                        facet(tip, base, point(side * 0.32, t + 0.15), col);
                    }
                }
                self.star(point(0., -0.26), s * 0.44, GOLD);
            }
        }
        for j in 0..5 {
            let a = j as f32 * 2.4 + self.t * 0.36;
            self.star(point(a.cos() * 0.79, a.sin() * 0.79), s * 0.08, IVORY);
        }
    }

    pub(super) fn gradient(&self, r: Rect, from: C, to: C, vertical: bool) {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(r.left_top(), from);
        mesh.colored_vertex(r.right_top(), if vertical { from } else { to });
        mesh.colored_vertex(r.right_bottom(), to);
        mesh.colored_vertex(r.left_bottom(), if vertical { to } else { from });
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        self.p.add(mesh);
    }
    pub(super) fn glow(&self, o: Pos2, rx: f32, ry: f32, col: C) {
        let mut m = egui::Mesh::default();
        m.colored_vertex(o, col);
        for k in 0..32 {
            let a = k as f32 * TAU / 32.;
            m.colored_vertex(o + vec2(a.cos() * rx, a.sin() * ry), C::TRANSPARENT);
        }
        for k in 1..=32 {
            m.add_triangle(0, k, 1 + k % 32);
        }
        self.p.add(m);
    }
    pub(super) fn line(&self, a: Pos2, b: Pos2, w: f32, c: C) {
        self.p.line_segment([a, b], (w, c));
    }
    pub(super) fn poly(&self, points: Vec<Pos2>, c: C) {
        self.p
            .add(egui::Shape::convex_polygon(points, c, Stroke::NONE));
    }
    pub(super) fn arc(&self, o: Pos2, r: f32, a: f32, span: f32, w: f32, c: C) {
        if span.abs() < 0.006 {
            return;
        }
        let count = (span.abs() * r.sqrt() * 2.).ceil().clamp(5., 124.) as u32;
        self.p.add(egui::Shape::line(
            (0..=count)
                .map(|k| {
                    let d = a + span * k as f32 / count as f32;
                    o + vec2(d.cos(), d.sin()) * r
                })
                .collect(),
            Stroke::new(w, c),
        ));
    }
    pub(super) fn star(&self, o: Pos2, r: f32, c: C) {
        for angle in [0., PI * 0.5, PI, PI * 1.5] {
            let n = vec2(angle.cos(), angle.sin());
            let b = vec2(-n.y, n.x);
            self.poly(vec![o + n * r, o + b * r * 0.20, o - b * r * 0.20], c);
        }
    }
    pub(super) fn icon(&self, icon: Icon, o: Pos2, r: f32, c: C) {
        let v = |x: f32, y: f32| o + vec2(x, y) * r;
        let sw = (r * 0.145).max(1.25);
        let line = |pts: &[(f32, f32)]| {
            self.p.add(egui::Shape::line(
                pts.iter().map(|&(x, y)| v(x, y)).collect(),
                Stroke::new(sw, c),
            ));
        };
        let fill = |pts: &[(f32, f32)]| self.poly(pts.iter().map(|&(x, y)| v(x, y)).collect(), c);
        let circle = |scale: f32| {
            self.p.circle_stroke(o, r * scale, (sw, c));
        };
        use Icon::*;
        match icon {
            Back | Next => {
                let s = if matches!(icon, Back) { -1. } else { 1. };
                line(&[(-s * 0.8, 0.), (s * 0.8, 0.)]);
                line(&[(s * 0.18, -0.62), (s * 0.8, 0.), (s * 0.18, 0.62)]);
            }
            Play => fill(&[(-0.43, -0.73), (-0.43, 0.73), (0.76, 0.)]),
            Settings | Sun => {
                let sun = matches!(icon, Sun);
                circle(if sun { 0.42 } else { 0.68 });
                if !sun {
                    circle(0.24);
                }
                for i in 0..8 {
                    let t = i as f32 * TAU / 8.;
                    let n = vec2(t.cos(), t.sin()) * r;
                    self.line(
                        o + n * 0.63,
                        o + n * 0.98,
                        sw * if sun { 0.8 } else { 1.9 },
                        c,
                    );
                }
            }
            Book => {
                for s in [-1., 1.] {
                    line(&[
                        (0., 0.75),
                        (s * 0.44, 0.54),
                        (s * 0.9, 0.54),
                        (s * 0.9, -0.74),
                        (s * 0.4, -0.74),
                        (0., -0.53),
                        (0., 0.75),
                    ]);
                }
            }
            Quit => {
                self.arc(o, r * 0.78, -0.92, PI + 1.84, sw, c);
                line(&[(0., -0.92), (0., 0.05)]);
            }
            Globe => {
                circle(0.9);
                line(&[(-0.9, 0.), (0.9, 0.)]);
                for s in [-1., 1.] {
                    line(&[
                        (0., -0.9),
                        (s * 0.31, -0.5),
                        (s * 0.38, 0.),
                        (s * 0.31, 0.5),
                        (0., 0.9),
                    ]);
                }
            }
            Sword => {
                fill(&[
                    (-0.44, 0.20),
                    (0.50, -0.74),
                    (0.92, -0.91),
                    (0.75, -0.5),
                    (-0.19, 0.45),
                ]);
                line(&[(-0.9, 0.91), (-0.28, 0.29)]);
                line(&[(-0.8, 0.02), (-0.53, 0.17), (-0.14, 0.56), (0.01, 0.78)]);
                self.p.circle_filled(v(-0.81, 0.83), r * 0.15, c);
            }
            Star => {
                self.star(o, r * 1.10, c);
                self.arc(o, 0.66 * r, 0.25, 1.05, sw, c);
                self.arc(o, 0.66 * r, 3.4, 1.05, sw, c);
                self.star(v(0.67, -0.59), r * 0.41, c);
                self.star(v(-0.65, 0.64), r * 0.29, c);
            }
            Cross => {
                for (x, y) in [(0., 1.), (0., -1.), (1., 0.), (-1., 0.)] {
                    let n = vec2(x, y) * r;
                    let s = vec2(-y, x) * r;
                    self.poly(
                        vec![
                            o + n * 0.11,
                            o + n * 0.74 + s * 0.25,
                            o + n * 0.94,
                            o + n * 0.74 - s * 0.25,
                        ],
                        c,
                    );
                }
            }
            Flag => {
                line(&[(-0.64, 0.94), (-0.64, -0.9)]);
                fill(&[
                    (-0.56, -0.79),
                    (0.84, -0.56),
                    (0.53, -0.19),
                    (0.81, 0.23),
                    (-0.56, 0.01),
                ]);
            }
            Tower => {
                line(&[
                    (-0.79, 0.83),
                    (0.79, 0.83),
                    (0.55, -0.23),
                    (0.83, -0.36),
                    (0.83, -0.90),
                    (0.38, -0.90),
                    (0.38, -0.58),
                    (0., -0.58),
                    (0., -0.9),
                    (-0.36, -0.9),
                    (-0.36, -0.58),
                    (-0.79, -0.58),
                    (-0.79, -0.21),
                    (-0.57, -0.18),
                    (-0.79, 0.83),
                ]);
                line(&[(0., 0.83), (0., 0.27)]);
            }
            Snow => {
                for i in 0..6 {
                    let t = TAU * i as f32 / 6. - PI * 0.5;
                    let n = vec2(t.cos(), t.sin());
                    let l = vec2(-n.y, n.x);
                    self.line(o, o + n * r, sw * 0.8, c);
                    for s in [-1., 1.] {
                        self.line(
                            o + n * r * 0.48,
                            o + (n * 0.72 + l * s * 0.26) * r,
                            sw * 0.75,
                            c,
                        );
                    }
                }
            }
            Flame => {
                let wind = 0.1 * (self.t * 7.).sin();
                line(&[
                    (-0.05, 0.89),
                    (-0.55, 0.69),
                    (-0.74, 0.29),
                    (-0.64, -0.27),
                    (-0.37, 0.03),
                    (-0.18, -0.48),
                    (-0.26 + wind, -0.95),
                    (0.18, -0.66),
                    (0.41, -0.24),
                    (0.62, -0.36),
                    (0.76, 0.25),
                    (0.59, 0.67),
                    (0.08, 0.88),
                ]);
                fill(&[
                    (-0.31, 0.60),
                    (-0.04, -0.07),
                    (0.30, 0.42),
                    (0.20, 0.77),
                    (0., 0.94),
                ]);
            }
            Check => line(&[(-0.75, 0.), (-0.21, 0.50), (0.78, -0.55)]),
            Rotate => {
                self.arc(o, 0.79 * r, -1.3, 4.95, sw, c);
                line(&[(-0.68, 0.08), (-0.71, -0.48), (-0.2, -0.4)]);
            }
            Zoom => {
                self.p.circle_stroke(v(-0.22, -0.22), 0.59 * r, (sw, c));
                line(&[(0.21, 0.21), (0.92, 0.92)]);
                line(&[(-0.53, -0.22), (0.09, -0.22)]);
                line(&[(-0.22, -0.53), (-0.22, 0.09)]);
            }
            Grave => {
                line(&[(-0.89, 0.85), (0.89, 0.85)]);
                line(&[(0., 0.84), (0., -0.93)]);
                line(&[(-0.55, -0.39), (0.55, -0.39)]);
            }
            Shield => {
                line(&[
                    (0., 0.88),
                    (-0.62, 0.35),
                    (-0.77, -0.6),
                    (0., -0.87),
                    (0.77, -0.6),
                    (0.62, 0.35),
                    (0., 0.88),
                ]);
                self.star(o, r * 0.5, c);
            }
            Target => {
                circle(0.74);
                self.star(o, r * 0.52, c);
                for d in [vec2(1., 0.), vec2(0., 1.)] {
                    for s in [-1., 1.] {
                        self.line(o + d * s * r * 0.61, o + d * s * r, sw, c);
                    }
                }
            }
            Mouse => {
                self.p.rect_stroke(
                    center(o.x, o.y, r * 1.26, r * 1.83),
                    (r * 0.6) as u8,
                    (sw, c),
                    StrokeKind::Inside,
                );
                line(&[(0., -0.52), (0., -0.08)]);
            }
        }
    }
    pub(super) fn motes(&self, depth: f32, col: C) {
        let count = (self.full.area() / 13100.) as i32;
        let drift = (self.mouse - self.full.center()) * depth * 0.025;
        for i in 1..=count {
            let f = i as f32 + depth * 817.;
            let clock = self.t * (0.45 + 0.35 * depth);
            let x = self.full.left() - 10.
                + (f * 111.27 + clock * 17. + 26. * (clock * 0.69 + f * 3.4).sin())
                    .rem_euclid(self.full.width() + 20.);
            let y = self.full.top() - 10.
                + (f * f * 13.37 - clock * (14. + f % 25.)).rem_euclid(self.full.height() + 20.);
            let a = (0.52 + 0.46 * (clock * 2. + f).cos()).powi(2);
            let o = pos2(x, y) - drift;
            let r = (1.45 + 0.95 * (f * 17.).sin()) * depth;
            self.glow(o, 5. * r, 5. * r, faded(col, a * 0.27));
            if i % 5 == 0 {
                self.star(o, r * 2.1, faded(IVORY, a));
            } else {
                self.p.circle_filled(o, r, faded(col, a));
            }
        }
    }
    pub(super) fn backdrop(&self) {
        let size = self.full.size();
        let k = (size.x / 1280.).max(size.y / 720.) * (1.036 + 0.014 * (self.t * 0.27).sin());
        let s = vec2(1280., 720.) * k;
        let d = (self.mouse - self.full.center()) * 0.012;
        let anchor = self.full.min + vec2((size.x - s.x) * 0.86, (size.y - s.y) * 0.15) - d;
        self.p.image(
            self.art[0],
            Rect::from_min_size(anchor, s),
            rect(0., 0., 1., 1.),
            C::WHITE,
        );
        self.gradient(self.full, dark(118), dark(0), false);
        let r = self.full;
        self.gradient(
            rect(r.left(), r.bottom() - 192., r.width(), 192.),
            dark(0),
            dark(177),
            true,
        );
        self.motes(0.72, GOLD);
    }
    pub(super) fn primary(&mut self, r: Rect, label: &str, icon: Icon) -> bool {
        let hot = self.hover(r);
        let b = r.translate(vec2(4. * hot, 0.));
        let p = b.center();
        let h = b.height();
        self.glow(
            p,
            b.width() * 0.69,
            h * (1.05 + hot * 0.25),
            faded(GOLD, 0.18 + hot * 0.18),
        );
        self.p
            .rect_filled(b, 32, if hot > 0.5 { C::WHITE } else { IVORY });
        self.p.rect_stroke(
            b.expand(4. + hot * 2.),
            36,
            (1., faded(IVORY, 0.34 + 0.30 * hot)),
            StrokeKind::Outside,
        );
        let frame = self.p.with_clip_rect(b.shrink2(vec2(h * 0.5, 0.)));
        let shine = b.left() + (self.t * 0.40).fract() * b.width() * 2.;
        for x in -15i32..=15 {
            frame.line_segment(
                [
                    pos2(shine + x as f32, b.top()),
                    pos2(shine + x as f32 - 33., b.bottom()),
                ],
                (1., faded(GOLD, 0.38 - x.abs() as f32 * 0.025)),
            );
        }
        self.icon(icon, pos2(b.left() + h * 0.58, p.y), h * 0.25, INK);
        self.title(b.left() + h, p.y, L, 18., INK, label);
        let arrow = pos2(b.right() - h * 0.5, p.y);
        self.p.circle_filled(arrow, h * 0.375, INK);
        self.icon(
            Icon::Next,
            arrow + vec2(hot * 1.4 + (self.t * 2.7).sin(), 0.),
            h * 0.21,
            IVORY,
        );
        self.hit(r)
    }
    pub(super) fn plain(&mut self, r: Rect, label: &str, icon: Icon) -> bool {
        let a = self.hover(r);
        let x = r.left() + 9. * a;
        let y = r.center().y;
        if a > 0.01 {
            self.gradient(r, faded(CYAN, 0.08 * a), C::TRANSPARENT, false);
        }
        self.icon(
            icon,
            pos2(x + 22., y),
            11.5 + 1.5 * a,
            if a > 0.2 { IVORY } else { GOLD },
        );
        self.title(
            x + 49.,
            y,
            L,
            16.5,
            if a > 0.05 { GOLD } else { IVORY },
            label,
        );
        self.hit(r)
    }
    pub(super) fn keycap(&self, r: Rect, label: &str, col: C) {
        self.p.rect_filled(r, 6, dark(196));
        self.p
            .rect_stroke(r, 6, (1., faded(col, 0.52)), StrokeKind::Inside);
        self.fit(r.shrink(4.), 12.5, col, label);
    }
    pub(super) fn loading(&self, a: &App) {
        self.p.rect_filled(self.full, 0, dark(190));
        let o = pos2(640., 314.);
        for (i, r) in [49., 57., 67.].into_iter().enumerate() {
            let d = self.t * (1.2 + i as f32 * 0.7) * if i == 1 { -1. } else { 1. };
            self.arc(o, r, d, 3.92, 1.5, faded(GOLD, 0.75));
            self.star(o + vec2(d.cos(), d.sin()) * r, 5., IVORY);
        }
        self.star(o, 33. + (self.t * 3.).cos() * 6., GOLD);
        self.title(640., 430., M, 31., IVORY, self.lang.map(a.s.mode));
        self.text(640., 470., M, 18., FAINT, self.lang.t("Preparing arena"));
        self.motes(1.3, GOLD);
    }
}

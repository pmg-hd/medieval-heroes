//! Front-end choreography, loadout and hero preview.
use super::*;
impl Canvas {
    /// A pair of light trails follows the preview plinth on a class change.
    /// The UI clock remains live even when the battleground is not running.
    fn summon(&self, class: Class, spec: Spec, female: bool) {
        let id = egui::Id::new("preview-change");
        let key = (class as u8, spec as u8, female);
        let start = self.p.ctx().data_mut(|state| {
            if let Some((old, time)) = state.get_temp::<((u8, u8, bool), f32)>(id)
                && old == key
            {
                return time;
            }
            let t = if state.get_temp::<((u8, u8, bool), f32)>(id).is_some() {
                self.t
            } else {
                self.t - self.age
            };
            state.insert_temp(id, (key, t));
            t
        });
        let progress = ((self.t - start).min(self.age) / 0.72).clamp(0., 1.);
        if progress >= 1. {
            return;
        }
        let col = accent(class, spec);
        let phase = 1. - (1. - progress).powi(2);
        let alpha = (progress * PI).sin();
        let origin = pos2(918., 360. + self.full.height() * 0.363);
        self.glow(origin, 289., 94., faded(col, 0.39 * alpha));
        for sign in [-1., 1.] {
            let curve = |p: f32| {
                let a = p * TAU * 1.26;
                let spread = 115. + 84. * p;
                origin + vec2(sign * spread * a.cos(), 33. * sign * a.sin() - 527. * p)
            };
            for i in 1..=28 {
                let step = i as f32 / 28.;
                let p = phase - 0.35 * (1. - step);
                if p < 0. {
                    continue;
                }
                let o = curve(p);
                self.line(curve(p - 0.0125), o, step * 2.25, faded(col, alpha * step));
                if i % 4 == 0 {
                    self.glow(o, 12., 12., faded(col, alpha * step * 0.7));
                    self.star(o, step * 8., faded(IVORY, alpha * step));
                }
            }
        }
    }
    fn wordmark(&self, x: f32, y: f32) {
        let o = pos2(x, y + (self.t * 1.35).cos() * 2.);
        let light = (self.t * 2.2).sin();
        self.glow(o, 119., 88., faded(GOLD, 0.25 + light * 0.09));
        self.arc(o, 31., PI + 0.25, PI - 0.50, 1., GOLD);
        for s in [-1., 1.] {
            for k in 0..3 {
                let a = k as f32;
                let v = |u: f32, h: f32| o + vec2(u * s, h);
                let d = 6. + a * 5.;
                self.poly(
                    vec![
                        v(14. + a * 4., -6. + a * 6.),
                        v(87. - a * 14., -29. + a * 14.),
                        v(65. - a * 8., -13. + a * 10.),
                        v(d, -1. + a * 6.),
                    ],
                    faded(GOLD, 1. - 0.17 * a),
                );
            }
            self.line(
                o + vec2(s * 54., 5.),
                o + vec2(s * 164., 5.),
                1.,
                faded(GOLD, 0.48),
            );
            self.star(o + vec2(s * 114., 5.), 4. + s * light * 1.5, IVORY);
            for i in 1..4 {
                let d = i as f32 * 0.33;
                self.p
                    .circle_filled(o + vec2(s * d.sin(), -d.cos()) * 37., 1.2, GOLD);
            }
        }
        self.star(o, 31. + 3. * light, IVORY);
        self.star(o + vec2(0., -38.), 6., GOLD);
        for (text, size, spacing, cy, col) in [
            ("MEDIEVAL", 50., 6., 65., IVORY),
            ("HEROES", 94., 0., 130., GOLD),
        ] {
            let mut job = egui::text::LayoutJob::default();
            job.append(
                text,
                0.,
                egui::TextFormat {
                    font_id: FontId::new(size, FontFamily::Name("wordmark".into())),
                    color: col,
                    extra_letter_spacing: spacing,
                    ..Default::default()
                },
            );
            let g = self.p.layout_job(job);
            let p = o + vec2(spacing * 0.5, cy) - g.size() * 0.5;
            for (dy, shadow) in [
                (4., dark(156)),
                (1.5, C::from_rgb(117, 78, 45)),
                (-0.65, IVORY),
            ] {
                self.p
                    .galley_with_override_text_color(p + vec2(0., dy), g.clone(), shadow);
            }
            self.p.galley(p, g.clone(), col);
            let shine = x + ((self.t * 0.20).fract() * 2.0 - 0.5) * 430.;
            for i in -5..=5_i32 {
                let left = shine + 8. * (i as f32) - cy * 0.43;
                let clip = rect(left, y, 8., 215.);
                self.p.with_clip_rect(clip).galley_with_override_text_color(
                    p,
                    g.clone(),
                    faded(C::WHITE, 0.76 - 0.15 * i.abs() as f32),
                );
            }
        }
    }
    pub(super) fn home(&mut self, a: &mut App) {
        let l = self.lang;
        let x = 108. + self.full.left() * 0.60;
        self.gradient(
            Rect::from_min_max(self.full.min, pos2(x + 543., self.full.bottom())),
            dark(183),
            dark(0),
            false,
        );
        self.wordmark(x + 175., 111. - 40. * (1. - self.enter(0.)));
        self.motes(1.31, GOLD);
        let bx = |t: f32| x - 124. * (1. - self.enter(t));
        let b = rect(bx(0.07), 359., 350., 58.);
        let rows = [
            rect(bx(0.13) + 4., 437., 340., 49.),
            rect(bx(0.18) + 4., 490., 340., 49.),
            rect(bx(0.23) + 4., 543., 340., 49.),
        ];
        if self.primary(b, l.t("Play"), Icon::Sword) {
            a.go(Page::Roster);
        }
        if self.plain(rows[0], l.t("Settings"), Icon::Settings) {
            a.go(Page::Options);
        }
        if self.plain(rows[1], l.t("How to play"), Icon::Book) {
            a.go(Page::Guide);
        }
        if self.plain(rows[2], l.t("Quit"), Icon::Quit) {
            a.quit = true;
        }
        let h = self.full.bottom() - 40.;
        let lang = center(self.full.right() - 105., h, 146., 40.);
        self.p.rect_filled(lang, 22, dark(209));
        self.p.rect_stroke(
            lang,
            22,
            (1., faded(IVORY, 0.24 + self.hover(lang) * 0.68)),
            StrokeKind::Inside,
        );
        self.icon(Icon::Globe, lang.center() - vec2(48., 0.), 11., GOLD);
        self.title(
            lang.center().x - 6.,
            h,
            M,
            14.,
            if l.0 { IVORY } else { FAINT },
            "ES",
        );
        self.line(
            lang.center() + vec2(15., -7.),
            lang.center() + vec2(15., 7.),
            1.,
            faded(FAINT, 0.52),
        );
        self.title(
            lang.center().x + 39.,
            h,
            M,
            14.,
            if l.0 { FAINT } else { IVORY },
            "EN",
        );
        if self.hit(lang) {
            let dx = self.mouse.x - lang.center().x;
            a.s.spanish = if dx < -28. { !a.s.spanish } else { dx < 15. };
        }
        self.cap(
            x + 8.,
            h,
            FAINT,
            concat!("Pablo Medina    /    v", env!("CARGO_PKG_VERSION")),
        );
    }
    pub(super) fn back(&mut self, x: f32, y: f32) -> bool {
        let r = center(x, y, 45., 45.);
        let k = self.hover(r);
        self.p
            .circle_filled(r.center(), 21., faded(FAINT, 0.15 + 0.19 * k));
        self.icon(Icon::Back, pos2(x - k * 2., y), 11., IVORY);
        self.hit(r)
    }
    fn choices(
        &mut self,
        r: Rect,
        items: &[(&str, Option<Icon>)],
        selected: usize,
        col: C,
    ) -> usize {
        let mut chosen = selected;
        let w = (r.width() + 7.) / items.len() as f32;
        for (i, &(label, icon)) in items.iter().enumerate() {
            let button = rect(r.left() + i as f32 * w, r.top(), w - 7., r.height());
            let hot = self.hover(button);
            let active = i == selected;
            let b = button.translate(vec2(0., -2. * hot));
            let ink = if active { INK } else { IVORY };
            self.p.rect_filled(
                b,
                10,
                if active {
                    col
                } else {
                    faded(C::WHITE, 0.085 + 0.13 * hot)
                },
            );
            if active {
                self.glow(
                    b.center(),
                    b.width() * 0.62,
                    b.height() * 0.82,
                    faded(col, 0.16),
                );
            }
            let size = if b.height() < 40. { 14. } else { 15. };
            let mut area = b.shrink(7.);
            if let Some(ic) = icon {
                let text_width = self
                    .p
                    .layout_no_wrap(label.to_owned(), bold(size), ink)
                    .size()
                    .x;
                let cx = b.center().x - (text_width * 0.5 + 8.).min(b.width() * 0.5 - 19.);
                let tone = match ic {
                    Icon::Snow => CYAN,
                    Icon::Flame => accent(Class::Mage, Spec::Fire),
                    _ => col,
                };
                self.icon(
                    ic,
                    pos2(cx, b.center().y),
                    10.5,
                    if active { INK } else { tone },
                );
                area.min.x += 26.;
            }
            self.fit(area, size, ink, label);
            if self.hit(button) {
                chosen = i;
            }
        }
        chosen
    }
    pub(super) fn roster(&mut self, a: &mut App) {
        let l = self.lang;
        let x = 54. + self.full.left() * 0.45 - 128. * (1. - self.enter(0.));
        let f = self.full;
        let w = 498.;
        let end = x + w;
        self.p.rect_filled(
            Rect::from_min_max(f.min, pos2(end - 38., f.bottom())),
            0,
            dark(242),
        );
        self.gradient(
            rect(end - 38., f.top(), 190., f.height()),
            dark(242),
            dark(0),
            false,
        );
        self.gradient(
            rect(f.left(), f.bottom() - 122., f.width(), 122.),
            dark(0),
            dark(127),
            true,
        );
        self.motes(0.95, accent(a.s.class, a.s.spec));
        if self.back(x + 20., 52.) {
            a.go(Page::Title);
        }
        self.title(x + 61., 52., L, 28., IVORY, l.t("Choose your hero"));
        let classes = [Class::Warrior, Class::Mage, Class::Priest];
        let items = classes.map(|c| (l.class(c), Some(Icon::class(c))));
        a.s.class = classes[self.choices(rect(x, 94., w, 44.), &items, a.s.class as usize, IVORY)];
        let class = a.s.class;
        if class == Class::Mage {
            self.cap(x, 170., FAINT, l.t("Specialization"));
            let items = [
                (l.t("Frost"), Some(Icon::Snow)),
                (l.t("Fire"), Some(Icon::Flame)),
            ];
            a.s.spec = [Spec::Frost, Spec::Fire][self.choices(
                rect(x + 192., 152., 306., 36.),
                &items,
                usize::from(a.s.spec == Spec::Fire),
                accent(class, a.s.spec),
            )];
        } else {
            self.cap(x, 170., GOLD, l.role(class, a.s.spec));
            self.text(
                end,
                170.,
                R,
                16.,
                IVORY,
                if class == Class::Warrior {
                    l.t("Melee and defense")
                } else {
                    l.t("Healing and shields")
                },
            );
        }
        let spec = a.s.spec;
        let col = accent(class, spec);
        let mut tip = l.combo(class, spec);
        for (key, i) in class.bindings(spec).into_iter().enumerate() {
            let label = l.names(class, spec)[i];
            let cx = x + (key as f32 + 0.5) * w * 0.2;
            let pop = self.enter(0.06 + 0.04 * key as f32);
            let side = 38. + 20. * pop;
            let area = center(cx, 244., w * 0.2, 91.);
            let b = center(cx, 234. - self.hover(area) * 4., side, side);
            self.skill(b, class, spec, i);
            self.p.rect_stroke(
                b,
                9,
                (1.5, faded(col, 0.51 + self.hover(area) * 0.48)),
                StrokeKind::Inside,
            );
            self.keycap(
                center(
                    b.left() + 5.,
                    b.bottom() - 5.,
                    if key == 4 { 43. } else { 23. },
                    21.,
                ),
                HOTKEYS[key],
                IVORY,
            );
            self.fit(center(cx, 278., w * 0.2 - 6., 19.), 14., IVORY, label);
            if area.contains(self.mouse) {
                tip = l.tip(class, spec, i);
            }
        }
        self.fit(center(x + w * 0.5, 307., w, 22.), 14.5, col, tip);
        self.line(pos2(x, 330.), pos2(end, 330.), 1., faded(FAINT, 0.23));
        self.cap(x, 365., GOLD, l.t("Appearance"));
        a.s.female = self.choices(
            rect(x + 192., 347., 306., 36.),
            &[(l.t("Female"), None), (l.t("Male"), None)],
            usize::from(!a.s.female),
            IVORY,
        ) == 0;
        for (k, (name, palette, idx)) in [
            (l.t("Skin"), hero::SKIN, &mut a.s.skin),
            (l.t("Eyes"), hero::EYES, &mut a.s.eyes),
        ]
        .into_iter()
        .enumerate()
        {
            let cx = x + 255. * k as f32;
            self.text(cx, 415., L, 15., FAINT, name);
            for (i, c) in palette.iter().enumerate() {
                let o = pos2(cx + 67. + 39.5 * i as f32, 415.);
                let r = center(o.x, o.y, 37., 37.);
                self.p.circle_filled(
                    o,
                    12. + self.hover(r),
                    C::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8),
                );
                if i == *idx as usize || r.contains(self.mouse) {
                    self.p.circle_stroke(o, 15.5, (1.75, IVORY));
                }
                if self.hit(r) {
                    *idx = i as u8;
                }
            }
        }
        self.line(pos2(x, 449.), pos2(end, 449.), 1., faded(FAINT, 0.23));
        self.cap(x, 475., GOLD, l.t("Battleground"));
        self.title(end, 475., R, 14.5, IVORY, l.map(a.s.mode));
        let fields = [
            (l.t("Flags   10 v 10"), Some(Icon::Flag)),
            (l.t("Bases   15 v 15"), Some(Icon::Tower)),
        ];
        a.s.mode = [Mode::Flags, Mode::Bases]
            [self.choices(rect(x, 495., w, 42.), &fields, a.s.mode as usize, IVORY)];
        self.cap(x, 573., FAINT, l.t("Bot difficulty"));
        let levels = [(l.t("Easy"), None), ("Normal", None), (l.t("Hard"), None)];
        a.s.difficulty = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard][self.choices(
            rect(x + 180., 555., 318., 36.),
            &levels,
            a.s.difficulty as usize,
            GOLD,
        )];
        if self.primary(
            rect(x + 3., 623., w - 6., 56.),
            l.t("Enter battle"),
            Icon::Sword,
        ) {
            a.start();
        }
        self.summon(class, spec, a.s.female);
        let b = center(918., f.bottom() - 54., 384., 42.);
        self.p.rect_filled(b, 24, dark(193));
        self.icon(Icon::Rotate, b.center() - vec2(164., 0.), 10., IVORY);
        self.fit(
            b.shrink2(vec2(48., 1.)),
            13.,
            IVORY,
            l.t("Drag to rotate   ·   Scroll to zoom"),
        );
        self.icon(Icon::Zoom, b.center() + vec2(164., 0.), 10., IVORY);
    }
}

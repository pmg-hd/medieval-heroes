//! Settings, rules and match reports.
use super::*;

// Use familiar monitor families for commercially named ultrawide formats.
fn ratio(width: u32, height: u32) -> &'static str {
    match (width as f32 / height as f32 * 100.) as u32 {
        330.. => "32:9",
        228..=241 => "21:9",
        177..=178 => "16:9",
        160 => "16:10",
        133 => "4:3",
        _ => "",
    }
}

impl Canvas {
    fn veil(&self) {
        self.p.rect_filled(self.full, 0, dark(231));
        self.glow(pos2(30., 20.), 942., 650., faded(CYAN, 0.10));
        self.glow(pos2(1220., 708.), 664., 544., faded(GOLD, 0.08));
        self.motes(0.49, GOLD);
    }
    fn header(&mut self, label: &str) -> bool {
        self.title(152., 75., L, 34., IVORY, label);
        self.back(107., 75.)
    }
    fn row(&mut self, x: f32, y: f32, label: &str, value: &str) -> i32 {
        let r = rect(x - 15., y - 20., 518., 40.);
        let hot = self.hover(r);
        let a = self.enter(y * 0.00045);
        let b = r.translate(vec2(0., 8. * (1. - a)));
        self.p
            .rect_filled(b, 8, faded(FAINT, (0.066 + 0.11 * hot) * a));
        self.text(x, b.center().y, L, 16., IVORY, label);
        self.fit(
            center(x + 349., b.center().y, 180., 28.),
            15.,
            if hot > 0.2 { CYAN } else { IVORY },
            value,
        );
        for sign in [-1., 1.] {
            let p = pos2(x + 349. + sign * 121., y);
            let target = center(p.x, p.y, 48., 40.);
            let k = self.hover(target);
            self.p.circle_filled(p, 15., faded(CYAN, 0.08 + k * 0.28));
            for d in [-1., 1.] {
                self.line(
                    p + vec2(-sign * 2.5, d * 5.),
                    p + vec2(sign * 2.5, 0.),
                    2.,
                    if k > 0.1 { IVORY } else { CYAN },
                );
            }
            if self.hit(target) {
                return sign as i32;
            }
        }
        if self.hit(r) {
            if self.mouse.x < x + 349. { -1 } else { 1 }
        } else {
            0
        }
    }
    fn resolution_row(&mut self, x: f32, y: f32, index: usize) -> bool {
        let r = rect(x - 15., y - 20., 518., 40.);
        let hot = self.hover(r);
        let (width, height) = RESOLUTIONS[index];
        self.p.rect_filled(r, 8, faded(FAINT, 0.075 + 0.12 * hot));
        self.text(x, y, L, 16., IVORY, self.lang.t("Window size"));
        self.fit(
            center(x + 349., y, 180., 28.),
            15.,
            IVORY,
            format!("{width} × {height}   {}", ratio(width, height)),
        );
        let o = pos2(x + 228., y);
        let monitor = center(o.x, o.y, 22., 22. * height as f32 / width as f32);
        self.p
            .rect_stroke(monitor, 2, (1.5, CYAN), StrokeKind::Inside);
        let arrow = pos2(x + 470., y);
        self.p
            .circle_filled(arrow, 15., faded(CYAN, 0.10 + 0.25 * hot));
        for d in [-1., 1.] {
            self.line(arrow + vec2(5. * d, -2.), arrow + vec2(0., 3.), 2., CYAN);
        }
        self.hit(r)
    }
    fn volume(&mut self, x: f32, y: f32, label: &str, value: &mut f32) {
        let r = rect(x - 15., y - 20., 518., 40.);
        let track = center(x + 314., y, 198., 6.);
        let hot = self.hover(r);
        self.p.rect_filled(r, 8, faded(FAINT, 0.066 + 0.11 * hot));
        self.text(x, y, L, 16., IVORY, label);
        let key = egui::Id::new("volume-track");
        let pressed = self.hit(track.expand2(vec2(9., 15.)));
        if pressed {
            self.p.ctx().data_mut(|d| d.insert_temp(key, y as i32));
        }
        let active = self.p.ctx().data(|d| d.get_temp::<i32>(key)) == Some(y as i32);
        if active {
            self.hand = true;
            let ratio = (self.mouse.x - track.left()) / track.width();
            *value = (ratio.clamp(0., 1.) * 100.).round() * 0.01;
        }
        self.bar(track, *value, CYAN);
        let pos = track.left_center() + vec2(track.width() * *value, 0.);
        self.p
            .circle_filled(pos, if active { 9. } else { 7. + hot }, IVORY);
        self.p.circle_filled(pos, 3., INK);
        self.title(
            x + 481.,
            y,
            R,
            15.,
            IVORY,
            format!("{:.0} %", 100. * *value),
        );
    }
    fn resolution_list(&mut self, a: &mut App, opened: f32) -> bool {
        let l = self.lang;
        let mut closed = self.header(l.t("Window size"));
        self.text(
            92.,
            134.,
            L,
            17.,
            FAINT,
            l.t("Borderless mode always uses your desktop resolution."),
        );
        let mut screens = std::collections::BTreeMap::new();
        for (i, &(width, height)) in RESOLUTIONS.iter().enumerate() {
            screens
                .entry(ratio(width, height))
                .or_insert_with(Vec::new)
                .push((width, height, i));
        }
        let width = 1120. / screens.len() as f32;
        for (column, (aspect, mut sizes)) in screens.into_iter().enumerate() {
            sizes.sort_unstable();
            let x = 80. + (column as f32 + 0.5) * width;
            let (w, h, _) = sizes[0];
            let monitor = center(x, 210., 102., 102. * h as f32 / w as f32);
            self.p.rect_filled(monitor, 6, faded(CYAN, 0.065));
            self.p
                .rect_stroke(monitor, 6, (1.6, CYAN), StrokeKind::Inside);
            self.title(x, 210., M, 16., IVORY, aspect);
            for (row, (w, h, index)) in sizes.into_iter().enumerate() {
                let t = (self.t - opened - 0.026 * (row + column) as f32).clamp(0., 0.23) / 0.23;
                let y = 292. + row as f32 * 52.;
                let r = center(x, y, width - 22., 42.);
                let selected = index == a.s.resolution;
                let b = r.translate(vec2(0., 10. * (1. - t).powi(3)));
                let hot = self.hover(r);
                self.p.rect_filled(
                    b,
                    10,
                    if selected {
                        IVORY
                    } else {
                        faded(FAINT, 0.12 + hot * 0.20)
                    },
                );
                self.fit(
                    b,
                    16.,
                    if selected { INK } else { IVORY },
                    format!("{w} × {h}"),
                );
                if selected {
                    self.icon(
                        Icon::Check,
                        b.center() + vec2(width * 0.5 - 38., 0.),
                        9.,
                        INK,
                    );
                }
                if self.hit(r) {
                    a.s.resolution = index;
                    closed = true;
                }
            }
        }
        self.text(
            92.,
            634.,
            L,
            16.,
            GOLD,
            l.t("Larger windows scale to fit the display."),
        );
        self.text(
            92.,
            659.,
            L,
            16.,
            IVORY,
            l.t("Choosing the desktop resolution automatically enables borderless mode."),
        );
        if self.primary(center(1024., 646., 295., 51.), l.t("Back"), Icon::Back) {
            closed = true;
        }
        closed
    }
    pub(super) fn options(&mut self, a: &mut App) {
        let l = self.lang;
        self.veil();
        let id = egui::Id::new("window-size");
        let picker = self.p.ctx().data(|memory| memory.get_temp::<f32>(id));
        if let Some(opened) = picker {
            if self.resolution_list(a, opened) {
                self.p.ctx().data_mut(|memory| memory.remove::<f32>(id));
            }
            return;
        }
        if self.header(l.t("Settings")) {
            a.escape();
        }
        self.icon(Icon::Sun, pos2(116., 142.), 11., GOLD);
        self.icon(Icon::Settings, pos2(689., 142.), 10., GOLD);
        let s = &mut a.s;
        let toggle = |b: bool| {
            if b { l.t("On") } else { l.t("Off") }
        };
        let cycle = |n: i32, inc: i32, total: i32| (n + inc).rem_euclid(total);
        let x = 108.;
        let r = 681.;
        let y = 184.;
        let h = 46.;
        self.cap(x + 30., 142., GOLD, l.t("DISPLAY & GRAPHICS"));
        self.cap(r + 30., 142., GOLD, l.t("GAME & AUDIO"));
        if self.row(
            x,
            y,
            l.t("Screen mode"),
            if s.fullscreen {
                l.t("Borderless")
            } else {
                l.t("Window")
            },
        ) != 0
        {
            s.fullscreen = !s.fullscreen;
        }
        if self.resolution_row(x, y + h, s.resolution) {
            self.p
                .ctx()
                .data_mut(|memory| memory.insert_temp(id, self.t));
        }
        let delta = self.row(
            x,
            y + 2. * h,
            l.t("Render scale"),
            &format!("{} %", s.scale),
        );
        s.scale = (s.scale as i32 + delta * 5).clamp(50, 125) as u32;
        let delta = self.row(
            x,
            y + 3. * h,
            l.t("Scenery detail"),
            [l.t("Low"), l.t("Medium"), l.t("High")][s.quality as usize],
        );
        s.quality = cycle(s.quality as i32, delta, 3) as u8;
        if self.row(x, y + 4. * h, l.t("Soft shadows"), toggle(s.shadows)) != 0 {
            s.shadows = !s.shadows;
        }
        if self.row(x, y + 5. * h, l.t("Edge smoothing"), toggle(s.aa)) != 0 {
            s.aa = !s.aa;
        }
        if self.row(x, y + 6. * h, "VSync", toggle(s.vsync)) != 0 {
            s.vsync = !s.vsync;
        }
        let caps = [0, 30, 60, 75, 90, 120, 144, 165, 180, 240];
        let delta = self.row(
            x,
            y + 7. * h,
            l.t("Frame limit"),
            &if s.cap == 0 {
                l.t("Unlimited").to_owned()
            } else {
                s.cap.to_string()
            },
        );
        s.cap = caps[cycle(
            caps.iter().position(|v| *v == s.cap).unwrap_or(0) as i32,
            delta,
            caps.len() as i32,
        ) as usize];
        if self.row(
            x,
            y + 8. * h,
            l.t("Frame generation"),
            if s.fg { "2×" } else { toggle(false) },
        ) != 0
        {
            s.fg = !s.fg;
        }
        if self.row(r, y, l.t("Language"), l.t("English")) != 0 {
            s.spanish = !s.spanish;
        }
        let delta = self.row(
            r,
            y + h,
            l.t("Frame counter"),
            [toggle(false), "FPS", l.t("Detailed")][s.fps as usize],
        );
        s.fps = cycle(s.fps as i32, delta, 3) as u8;
        let delta = self.row(
            r,
            y + 2. * h,
            l.t("Field of view"),
            &format!("{:.0}°", s.fov),
        );
        s.fov = (s.fov + delta as f32 * 2.).clamp(45., 85.);
        for (i, (label, val, lo, hi)) in [
            (l.t("Brightness"), &mut s.brightness, 0.7, 1.3),
            (l.t("Mouse sensitivity"), &mut s.sensitivity, 0.3, 2.),
            (l.t("Music"), &mut s.music, 0., 1.),
            (l.t("Effects"), &mut s.sfx, 0., 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let delta = self.row(
                r,
                y + (3. + i as f32) * h,
                label,
                &format!("{:.0} %", *val * 100.),
            );
            *val = (*val + delta as f32 * 0.05).clamp(lo, hi);
        }

        self.volume(r, y + 7. * h, l.t("Ambient"), &mut s.ambient);
        self.volume(r, y + 8. * h, l.t("Alerts"), &mut s.alerts);
        self.text(
            x,
            599.,
            L,
            15.,
            FAINT,
            l.t("2× adds intermediate frames during combat."),
        );
        self.text(
            x,
            622.,
            L,
            15.,
            FAINT,
            l.t("It can add latency and blur moving edges."),
        );
        self.text(
            x,
            645.,
            L,
            15.,
            GOLD,
            l.t("Borderless mode always uses your desktop resolution."),
        );
        self.text(x, 670., L, 14., FAINT, &a.stats.adapter);
        if self.primary(center(1024., 629., 295., 51.), l.t("Done"), Icon::Check) {
            a.escape();
        }
    }
    pub(super) fn guide(&mut self, a: &mut App) {
        let l = self.lang;
        self.veil();
        if self.header(l.t("Field guide")) {
            a.escape();
        }
        let rows = [
            ("W A S D", l.t("Move")),
            (l.t("Right drag"), l.t("Rotate camera")),
            (l.t("Wheel"), l.t("Zoom")),
            ("Tab / Ctrl+Tab", l.t("Enemies / Allies (priest)")),
            (l.t("Left click"), l.t("Select ally or enemy")),
            ("F1", l.t("Target yourself")),
            ("1  2  3  4", l.t("Use skill · hold to repeat")),
            ("Shift", l.t("Class movement")),
            (
                l.t("Space"),
                l.t("Jump or release your spirit after defeat"),
            ),
            ("M", l.t("Hold for scores")),
            ("F3 / F11 / F12", l.t("FPS / Fullscreen / Photo")),
            ("Esc", l.t("Pause or return")),
        ];
        for (i, (key, label)) in rows.iter().enumerate() {
            let y = 154. + 37. * i as f32;
            let x = 92. - 50. * (1. - self.enter(i as f32 * 0.018));
            self.keycap(center(x + 71., y, 140., 29.), key, GOLD);
            if i == 3 || i == 2 {
                self.icon(
                    if i == 2 { Icon::Mouse } else { Icon::Target },
                    pos2(x + 24., y),
                    8.,
                    GOLD,
                );
            }

            self.text(x + 162., y, L, 16., IVORY, label);
        }
        self.p.line_segment(
            [pos2(636., 139.), pos2(636., 575.)],
            (1., faded(GOLD, 0.36)),
        );
        for (i, (name, lines)) in [
            (
                l.t("Capture the flag   ·   10 v 10"),
                [
                    l.t("Touch the red flag and bring it to the blue stand."),
                    l.t("Your flag must be home. Touch it to return it."),
                    l.t("First team to three captures wins."),
                ],
            ),
            (
                l.t("Hold the bases   ·   15 v 15"),
                [
                    l.t("Stand inside a ring to claim it for your team."),
                    l.t("Enemies in the ring block capture progress."),
                    l.t("Hold more bases to reach 1,500 points first."),
                ],
            ),
            (
                l.t("Battle tips"),
                [
                    l.t("Blue team · Flags 15 min / Bases 10 min"),
                    l.t("Stand still until your spell finishes casting."),
                    l.t("A wave revives allies at your graveyard every 12 s."),
                ],
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = 152. + 151. * i as f32;
            self.icon(
                [Icon::Flag, Icon::Tower, Icon::Shield][i],
                pos2(686., y),
                13.,
                CYAN,
            );
            self.text(712., y, L, 20., CYAN, name);
            for (j, line) in lines.iter().enumerate() {
                self.text(677., y + 39. + j as f32 * 26., L, 16., IVORY, line);
            }
        }

        if self.primary(center(1024., 646., 295., 51.), l.t("Back"), Icon::Back) {
            a.escape();
        }
    }
    pub(super) fn pause(&mut self, a: &mut App) {
        let l = self.lang;
        self.gradient(self.full, dark(232), dark(102), false);
        self.motes(0.85, GOLD);
        let x = 137. - 64. * (1. - self.enter(0.));
        self.cap(x, 153., GOLD, l.map(a.g.mode));
        self.title(x, 210., L, 49., IVORY, l.t("Paused"));
        if self.primary(rect(x, 279., 328., 56.), l.t("Resume"), Icon::Play) {
            a.go(Page::Match);
        }
        for (i, (icon, label, page)) in [
            (Icon::Book, l.t("Field guide"), Page::Guide),
            (Icon::Settings, l.t("Settings"), Page::Options),
            (Icon::Quit, l.t("Leave battle"), Page::Title),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 381. + 57. * i as f32;
            if self.plain(center(x + 167., y, 324., 51.), label, icon) {
                a.go(page);
            }
        }
        self.text(
            x,
            595.,
            L,
            17.,
            CYAN,
            l.combo(a.g.heroes[0].class, a.g.heroes[0].spec),
        );
    }
    pub(super) fn scores(&mut self, a: &mut App) {
        let l = self.lang;
        self.veil();
        let g = &a.g;
        let title = if g.finished {
            match g.winner {
                Some(0) => l.t("Victory"),
                Some(_) => l.t("Defeat"),
                None => l.t("Draw"),
            }
        } else {
            l.t("Scoreboard")
        };
        let k = self.enter(0.);
        self.glow(pos2(640., 65.), 447., 106., faded(GOLD, 0.16));
        self.title(640., 56. - 26. * (1. - k), M, 40., IVORY, title);
        self.text(640., 96., M, 16., FAINT, l.map(g.mode));
        let n = g.heroes.len() / 2;
        for t in 0..2 {
            let x = 86. + t as f32 * 570.;
            self.icon(
                if g.mode == Mode::Flags {
                    Icon::Flag
                } else {
                    Icon::Tower
                },
                pos2(x + 13., 129.),
                12.,
                team(t),
            );
            self.gradient(rect(x - 7., 151., 540., 1.), team(t), dark(0), false);
            self.title(
                x + 38.,
                129.,
                L,
                21.,
                team(t),
                format!(
                    "{}     {}",
                    if t == 0 { l.t("Blue") } else { l.t("Red") },
                    g.score[t]
                ),
            );
            let head = [
                l.t("Hero"),
                l.t("Class"),
                l.t("K / D / A"),
                "Obj.",
                l.t("Damage"),
                l.t("Healing"),
            ];
            let col = [0., 106., 212., 307., 375., 455.];
            for (j, label) in head.iter().enumerate() {
                self.text(x + col[j], 173., L, 14., FAINT, label);
            }
            for i in 0..n {
                let y = 202. + i as f32 * 27.5 + 16. * (1. - self.enter(i as f32 * 0.016));
                let h = &g.heroes[t * n + i];
                if i % 2 == 0 {
                    self.p.rect_filled(
                        rect(x - 6., y - 11., 535., 24.),
                        5,
                        faded(team(t), if i == 0 && t == 0 { 0.24 } else { 0.065 }),
                    );
                }
                let labels = [
                    if i == 0 && t == 0 {
                        l.t("You").into()
                    } else {
                        h.name.to_owned()
                    },
                    if h.class == Class::Mage {
                        l.role(h.class, h.spec).into()
                    } else {
                        l.class(h.class).into()
                    },
                    format!("{} / {} / {}", h.kills, h.deaths, h.assists),
                    h.objectives.to_string(),
                    h.damage.to_string(),
                    h.healing.to_string(),
                ];
                for (j, value) in labels.iter().enumerate() {
                    self.text(
                        x + col[j],
                        y,
                        L,
                        14.,
                        if i == 0 && t == 0 {
                            CYAN
                        } else if h.alive() {
                            IVORY
                        } else {
                            faded(FAINT, 0.68)
                        },
                        value,
                    );
                }
            }
        }

        if g.finished {
            if self.plain(center(489., 647., 240., 51.), l.t("Main menu"), Icon::Back) {
                a.go(Page::Title);
            }
            if self.primary(
                center(805., 647., 312., 51.),
                l.t("Play again"),
                Icon::Rotate,
            ) {
                a.start();
            }
        } else {
            self.title(640., 650., M, 16., FAINT, l.t("Release M to return"));
        }
    }
}

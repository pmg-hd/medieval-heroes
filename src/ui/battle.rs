//! Combat overlay. Keep interventions near the skill bar, the player's
//! sight line free, and the next objective within reach of the radar.
use super::signals::Feedback;
use super::world::LETTERS;
use super::*;
fn combo_slot(g: &Game) -> Option<usize> {
    let h = &g.heroes[0];
    let i = g.target?;
    let other = &g.heroes[i];
    if !h.alive()
        || h.class != Class::Mage
        || !other.alive()
        || other.team == h.team
        || h.gcd > 0.
        || h.stun > 0.
        || h.cast_bar.is_some()
        || h.rushing()
    {
        return None;
    }
    let slot = match h.spec {
        Spec::Fire if g.burning(i) => 0,
        Spec::Frost if other.frozen.max(other.slow) > 0. => 1,
        _ => return None,
    };
    (h.cd[slot] <= 0.
        && h.pos.distance(other.pos) <= h.ranges()[slot]
        && g.line_of_sight(h.pos, other.pos))
    .then_some(slot)
}
fn tenths(seconds: f32) -> f32 {
    (seconds * 10.).ceil() * 0.1
}
impl Canvas {
    fn scoreboard_strip(&self, g: &Game, yaw: f32) {
        let l = self.lang;
        let y = self.full.top() + 42.;
        let remaining = g.remaining.ceil() as u32;
        let r = center(640., y, 396., 56.);
        self.p.rect_filled(r, 16, dark(212));
        self.title(
            640.,
            y - 6.,
            M,
            20.,
            IVORY,
            format!("{:02}:{:02}", remaining / 60, remaining % 60),
        );
        self.text(
            640.,
            y + 15.,
            M,
            13.,
            FAINT,
            format!("{}  {}", l.t("GOAL"), g.mode.goal()),
        );
        for i in 0..2 {
            let x = 508. + i as f32 * 264.;
            self.title(x, y - 5., M, 25., team(i), g.score[i].to_string());
            self.bar(
                center(x, y + 15., 99., 5.),
                g.score[i] as f32 / g.mode.goal() as f32,
                team(i),
            );
        }
        let h = &g.heroes[0];
        if g.mode == Mode::Flags {
            self.flag_strip(g, y, yaw);
        } else {
            for (i, b) in g.bases.iter().enumerate() {
                let x = 503. + i as f32 * 68.5;
                let col = team(b.owner.unwrap_or(2));
                let r = center(x, y + 53., 61., 36.);
                self.p.rect_filled(r, 9, dark(218));
                if b.contested {
                    self.p.rect_stroke(
                        r,
                        9,
                        (1., faded(GOLD, 0.62 + 0.33 * (self.t * 6.).sin())),
                        StrokeKind::Inside,
                    );
                }
                self.title(x, y + 49., M, 16., col, LETTERS[i]);
                self.bar(
                    center(x, y + 63., 47., 4.),
                    b.progress.abs(),
                    if b.progress < 0. { CYAN } else { RED },
                );
                if h.alive() && h.pos.distance(b.pos) < BASE_RADIUS {
                    let action = if b.contested {
                        l.t("Contested")
                    } else if b.owner == Some(0) {
                        l.t("Defending")
                    } else {
                        l.t("Capturing")
                    };
                    self.p
                        .rect_filled(center(640., y + 101., 260., 47.), 10, dark(220));
                    self.title(
                        640.,
                        y + 95.,
                        M,
                        16.,
                        IVORY,
                        format!("{action}    {}", LETTERS[i]),
                    );
                    self.bar(
                        center(640., y + 113., 225., 7.),
                        (1. - b.progress) * 0.5,
                        CYAN,
                    );
                }
            }
        }
    }
    fn vitals(&self, g: &Game, fx: &Feedback) {
        let l = self.lang;
        for (i, idx) in [Some(0), g.target].into_iter().enumerate() {
            let Some(index) = idx else { continue };
            let h = &g.heroes[index];
            let x = self.full.left() + 21.;
            let y = self.full.top() + 19. + i as f32 * 81.;
            let col = team(h.team);
            let r = rect(x, y, 277., 73.);
            self.p.rect_filled(r, 15, dark(213));
            if i == 0 {
                fx.incoming(self, r, h);
            }
            let o = pos2(x + 33., y + 36.);
            self.p.circle_filled(o, 22., faded(col, 0.12));
            self.arc(o, 22., PI * 0.25, PI * 1.5, 1.5, faded(col, 0.77));
            let kind = if h.class != Class::Mage {
                Icon::class(h.class)
            } else if h.spec == Spec::Frost {
                Icon::Snow
            } else {
                Icon::Flame
            };
            self.icon(kind, o, 11., col);
            self.title(
                x + 65.,
                y + 18.,
                L,
                16.,
                IVORY,
                if index == 0 { l.t("You") } else { h.name },
            );
            let hidden = index != 0 && !g.line_of_sight(g.heroes[0].pos, h.pos);
            let status = if hidden {
                l.t("No line of sight")
            } else if h.frozen > 0. {
                l.t("Frozen")
            } else if h.stun > 0. {
                l.t("Stunned")
            } else if g.burning(index) {
                l.t("Burning")
            } else if h.slow > 0. {
                l.t("Slowed")
            } else if h.shield > 0. {
                l.t("Shielded")
            } else {
                l.role(h.class, h.spec)
            };
            self.text(
                x + 261.,
                y + 18.,
                R,
                14.,
                if hidden || h.frozen.max(h.stun).max(h.slow) > 0. || g.burning(index) {
                    GOLD
                } else {
                    col
                },
                status,
            );
            fx.health_bar(self, index, rect(x + 65., y + 33., 196., 9.), col);
            if index != 0
                && !hidden
                && let Some(cast) = h.cast_bar
            {
                let fill = 1. - cast.remaining / cast.duration;
                let tone = accent(h.class, h.spec);
                self.arc(o, 24., -PI * 0.5, TAU * fill, 3., tone);
                self.cast_meter(rect(x + 65., y + 46., 196., 4.), fill, tone);
                self.title(
                    x + 65.,
                    y + 60.,
                    L,
                    13.,
                    IVORY,
                    l.names(h.class, h.spec)[cast.slot],
                );
                self.title(
                    x + 261.,
                    y + 60.,
                    R,
                    13.,
                    tone,
                    format!("{:.1} s", tenths(cast.remaining)),
                );
                continue;
            }
            self.title(
                x + 65.,
                y + 56.,
                L,
                13.,
                FAINT,
                format!("{:.0} / {:.0}", h.hp.max(0.), h.max_hp),
            );
            if i == 0 {
                if h.class == Class::Priest {
                    self.bar(rect(x + 65., y + 66., 196., 4.), h.mana / 100., CYAN);
                    self.title(
                        x + 261.,
                        y + 55.,
                        R,
                        13.,
                        CYAN,
                        format!("{} {}", l.t("Mana"), h.mana.floor()),
                    );
                } else {
                    self.text(x + 261., y + 55., R, 14., IVORY, l.class(h.class));
                }
            } else {
                self.text(
                    x + 261.,
                    y + 55.,
                    R,
                    14.,
                    IVORY,
                    format!(
                        "{}    {:.0} m",
                        l.class(h.class),
                        h.pos.distance(g.heroes[0].pos)
                    ),
                );
            }
        }
    }
    fn feed(&self, g: &Game) {
        if g.mode == Mode::Flags {
            self.flag_alert(g);
            return;
        }
        let l = self.lang;
        if let Some(event) = g.announcements.last().filter(|e| e.age < 3.6) {
            let who = event.hero.map(|i| g.heroes[i].name).unwrap_or_default();
            let what = match event.kind {
                Notice::Secured => l.t("secured base"),
                Notice::Neutralized => l.t("neutralized base"),
                _ => return,
            };
            let base = event
                .base
                .map(|i| ["A", "B", "C", "D", "E"][i])
                .unwrap_or("");

            let y = self.full.top() + 196.;
            let k = (1. - event.age / 0.35).max(0.).powi(3);
            let x = self.full.right() - 139. + 260. * k;
            let b = center(x, y, 237., 30.);
            self.p.rect_filled(b, 10, dark(214));
            self.fit(
                b.shrink(7.),
                13.,
                team(event.team),
                format!("{who}   {what} {base}"),
            );
        }
    }
    fn intro(&self, g: &Game) {
        let l = self.lang;
        let t = g.countdown;
        let h = &g.heroes[0];
        self.p.rect_filled(self.full, 0, dark(82));
        self.glow(pos2(640., 330.), 738., 429., dark(247));
        self.title(640., 174., M, 34., IVORY, l.map(g.mode));
        self.title(640., 214., M, 18., CYAN, l.goal(g.mode));
        let p = pos2(640., 319.);
        let k = 1. - (t.ceil() - t);
        self.p.circle_filled(p, 61., dark(201));
        self.arc(p, 60., 0., TAU, 1., faded(FAINT, 0.29));
        self.arc(p, 60., -PI * 0.5, k * TAU, 3., GOLD);
        self.arc(p, 60. + (1. - k) * 31., 0., TAU, 1., faded(GOLD, k * 0.72));
        for d in [-1., 1.] {
            self.star(p + vec2(d * 89., 0.), 7., GOLD);
            self.line(
                p + vec2(d * 98., 0.),
                p + vec2(d * 175., 0.),
                1.,
                faded(GOLD, 0.46),
            );
        }
        self.title(
            640.,
            319.,
            M,
            55. + k.powi(4) * 14.,
            IVORY,
            t.ceil().to_string(),
        );
        self.title(640., 424., M, 18., GOLD, l.t("Blue team   ·   Get ready"));
        self.text(
            640.,
            459.,
            M,
            17.,
            IVORY,
            if g.mode == Mode::Flags {
                l.t("Your flag must be home. Touch it to return it.")
            } else {
                l.t("Enemies in the ring block capture progress.")
            },
        );
        let mut keys = vec![
            ("WASD", l.t("Move")),
            ("Tab", l.t("Cycle enemies")),
            ("1 – 4", l.t("Use a skill")),
        ];
        if h.class == Class::Priest {
            keys.push(("F1", l.t("Target yourself")));
        }
        let mut width = 0.;
        let mut groups = vec![];
        for (key, msg) in keys {
            let label = self
                .p
                .layout_no_wrap(msg.to_owned(), FontId::proportional(16.), IVORY);
            groups.push((width, key, label.clone()));
            width += 110. + label.size().x;
        }
        let y = if self.mouse.y > self.full.bottom() - 134. {
            490.
        } else {
            507.
        };
        self.p
            .rect_filled(center(640., y, width + 8., 42.), 21, dark(150));
        for (offset, key, label) in groups {
            let x = 640. - width * 0.5 + offset + 18.;
            self.keycap(center(x + 30., y, 61., 28.), key, IVORY);
            self.p
                .galley(pos2(x + 71., y - label.size().y * 0.5), label, IVORY);
        }
    }
    fn graveyard(&self, h: &Hero) {
        let l = self.lang;
        self.p.rect_filled(self.full, 0, dark(119));
        self.glow(pos2(640., 361.), 499., 264., dark(239));
        self.motes(0.90, CYAN);
        let p = pos2(640., 251.);
        self.arc(
            p,
            44.,
            -PI * 0.5,
            TAU * (h.respawn / WAVE_SECONDS as f32).clamp(0., 1.),
            2.,
            CYAN,
        );
        self.icon(Icon::Grave, p, 22., IVORY);
        self.title(640., 343., M, 33., IVORY, l.t("Blue graveyard"));
        self.title(
            640.,
            400.,
            M,
            27.,
            CYAN,
            format!("{}  {:.0} s", l.t("Respawning in"), h.respawn.ceil()),
        );
        self.text(
            640.,
            450.,
            M,
            17.,
            FAINT,
            l.t("A wave revives allies at your graveyard every 12 s."),
        );
    }
    fn abilities(&mut self, a: &mut App, fx: &Feedback) {
        let l = self.lang;
        let g = &a.g;
        let h = &g.heroes[0];
        let names = l.names(h.class, h.spec);
        let col = accent(h.class, h.spec);
        let y = self.full.bottom() - 81.;
        let panel = center(640., y + 8., 539., 114.);
        self.p.rect_filled(panel, 21, dark(211));
        self.p
            .rect_stroke(panel, 21, (1., faded(FAINT, 0.24)), StrokeKind::Inside);
        let enabled = h.alive() && g.countdown <= 0.;
        let empowered = combo_slot(g);
        let mut tip = None;
        for (key, i) in h.bindings().into_iter().enumerate() {
            let name = names[i];
            let x = 430. + 106. * key as f32;
            let region = center(x, y + 8., 101., 106.);
            let k = self.hover(region);
            let r = center(x, y - k * 3., 67., 67.);
            let cd = h.cd[i].max(h.gcd);
            let ready = enabled && cd <= 0. && h.mana >= h.mana_cost(i);
            let power = empowered == Some(i) && ready;
            if power || k > 0.1 {
                self.glow(
                    r.center(),
                    64.,
                    63.,
                    faded(if power { GOLD } else { col }, 0.45),
                );
            }
            self.skill(r, h.class, h.spec, i);
            if h.mana < h.mana_cost(i) {
                self.p.rect_filled(r, 9, dark(173));
            }
            if h.mana_cost(i) > 0. {
                let badge = center(r.right() - 7., r.bottom() - 6., 26., 19.);
                self.p.rect_filled(badge, 6, dark(242));
                self.title(
                    badge.center().x,
                    badge.center().y,
                    M,
                    12.,
                    if h.mana < h.mana_cost(i) { RED } else { CYAN },
                    format!("{}", h.mana_cost(i)),
                );
            }
            let outline = if power || k > 0.3 {
                IVORY
            } else if ready {
                col
            } else {
                FAINT
            };
            self.p.rect_stroke(
                r,
                9,
                (if power { 3. } else { 1.4 }, outline),
                StrokeKind::Outside,
            );
            if let Some(cast) = h.cast_bar.filter(|cast| cast.slot == i) {
                self.p
                    .rect_stroke(r.expand(3.), 12, (1.5, IVORY), StrokeKind::Outside);
                self.arc(
                    r.center(),
                    27.,
                    -PI * 0.5,
                    TAU * (1. - cast.remaining / cast.duration),
                    2.,
                    IVORY,
                );
            } else {
                fx.recharge(self, i, r, col);
            }
            if power {
                self.star(r.right_top(), 10. + (self.t * 7.).sin() * 3., GOLD);
            }
            if h.cd[i] > 0. {
                self.p.rect_filled(r, 9, dark(162));
                self.arc(
                    r.center(),
                    25.,
                    -PI * 0.5,
                    TAU * (cd / h.cooldowns()[i]).min(1.),
                    2.5,
                    GOLD,
                );
                self.title(x, r.center().y, M, 18., IVORY, format!("{:.1}", tenths(cd)));
            }
            if h.gcd > 0. && h.cd[i] <= 0. {
                let length = r.width() * (h.gcd / 0.60).clamp(0., 1.);
                self.p
                    .rect_filled(center(r.center().x, r.bottom() - 2., length, 3.), 2, col);
            }
            self.keycap(
                center(
                    r.left() + 4.,
                    r.top() + 6.,
                    if key == 4 { 46. } else { 25. },
                    24.,
                ),
                HOTKEYS[key],
                IVORY,
            );
            self.fit(
                center(x, y + 49., 101., 19.),
                13.,
                if power { GOLD } else { IVORY },
                name,
            );
            if region.contains(self.mouse) {
                tip = Some(i);
            }
            if self.hit(region) && enabled {
                if key == 4 {
                    a.dash = true;
                } else {
                    a.skill = Some(i);
                }
            }
        }
        if let Some(i) = tip {
            let range = h.ranges()[i];
            let reach = if h.class == Class::Warrior && i == 1 {
                "6–16 m".to_owned()
            } else if range == 0. {
                l.t("Self").to_owned()
            } else {
                format!("{range} m")
            };
            self.p
                .rect_filled(center(640., y - 91., 581., 68.), 13, dark(244));
            self.fit(
                center(640., y - 103., 551., 22.),
                15.,
                col,
                format!(
                    "{}   ·   {}   ·   {} {} s   ·   {} {} s",
                    names[i],
                    reach,
                    l.t("Cast"),
                    h.cast_times()[i],
                    l.t("Cooldown"),
                    h.cooldowns()[i]
                ),
            );
            self.text(640., y - 76., M, 16., IVORY, l.tip(h.class, h.spec, i));
        } else if h.cast_bar.is_none() {
            let target = g.target.map(|i| &g.heroes[i]);
            let waiting = h.gcd > 0.
                || h.cd[1] > 0.
                || match (h.class, h.spec) {
                    (Class::Mage, Spec::Frost) => h.cd[2] > 0.,
                    (Class::Mage, Spec::Fire) => h.cd[0] > 0.,
                    (Class::Warrior, _) => h.cd[0] > 0. || h.cd[3] > 0.,
                    (Class::Priest, _) => h.cd[3] > 0.,
                };
            let help = if empowered.is_some() {
                if h.spec == Spec::Frost {
                    l.t("Use 1 now for bonus Ice Lance damage!")
                } else {
                    l.t("Burning target! Stand still and cast 3.")
                }
            } else if enabled && target.is_some_and(|other| !g.line_of_sight(h.pos, other.pos)) {
                l.t("Move around cover to get a clear shot.")
            } else if enabled && waiting {
                l.t("Hold a skill key to repeat it when ready.")
            } else if h.class == Class::Mage
                && enabled
                && target.is_some_and(|other| h.pos.distance(other.pos) > 8.)
            {
                l.t("Stop to cast 3 from up to 24 m. Moving cancels the cast.")
            } else {
                l.combo(h.class, h.spec)
            };
            let b = center(640., y - 72., 538., 32.);
            self.p.rect_filled(b, 15, dark(208));
            self.fit(
                b.shrink(8.),
                14.,
                if empowered.is_some() { GOLD } else { IVORY },
                help,
            );
        }
        let cy = y - if tip.is_some() { 155. } else { 79. };
        if let Some(cast) = h.cast_bar {
            let r = center(640., cy, 382., 50.);
            self.p.rect_filled(r, 12, dark(230));
            let instruction = if h.stationary(cast.slot) {
                l.t("Stand still")
            } else {
                l.t("Casting")
            };
            self.title(
                640.,
                cy - 8.,
                M,
                15.,
                IVORY,
                format!(
                    "{}    ·    {}    {:.1} s",
                    names[cast.slot],
                    instruction,
                    tenths(cast.remaining)
                ),
            );
            self.cast_meter(
                center(640., cy + 12., 350., 8.),
                1. - cast.remaining / cast.duration,
                col,
            );
        } else if enabled {
            let message = if h.stun > 0. {
                Some(l.t("Stunned"))
            } else if h.frozen > 0. {
                Some(l.t("Frozen"))
            } else {
                g.error.map(|e| match e {
                    Fail::Moving => l.t("Stop moving to cast"),
                    Fail::NoLineOfSight => l.t("No line of sight"),
                    Fail::Interrupted => l.t("Cast interrupted"),
                    Fail::NoTarget => l.t("No target"),
                    Fail::InvalidTarget => l.t("Invalid target"),
                    Fail::OnCooldown => l.t("Not ready"),
                    Fail::NoMana => l.t("Not enough mana"),
                    Fail::TooClose => l.t("Too close to charge (6 m minimum)"),
                    Fail::OutOfRange => l.t("Out of range"),
                })
            };
            if let Some(msg) = message {
                let cy = cy - if tip.is_some() { 0. } else { 34. };
                self.p
                    .rect_filled(center(640., cy, 300., 32.), 14, dark(227));
                self.title(640., cy, M, 16., GOLD, msg);
            }
        }
    }
    pub(super) fn hud(&mut self, a: &mut App, v: &View) {
        let g = &a.g;
        let l = self.lang;
        let h = &g.heroes[0];
        let f = self.full;
        self.gradient(
            rect(f.left(), f.top(), f.width(), 181.),
            dark(136),
            dark(0),
            true,
        );
        self.gradient(
            rect(f.left(), f.bottom() - 224., f.width(), 224.),
            dark(0),
            dark(224),
            true,
        );
        let enabled = h.alive() && g.countdown <= 0.;
        let goal = self.objective(g);
        let fx = Feedback::read(self.p.ctx(), g);
        let possible = if enabled {
            self.hurt(h);
            self.actors(a, v, &goal, &fx)
        } else {
            None
        };
        if g.countdown > 0. {
            self.intro(g);
        } else if h.awaiting_release {
            if self.fallen(h) {
                a.release = true;
            }
        } else if !h.alive() {
            self.graveyard(h);
        } else if g.time < 1. && g.announcements.is_empty() {
            let alpha = (1. - g.time).powf(0.5);
            self.glow(
                pos2(640., 237. - 33. * g.time),
                223.,
                71.,
                faded(dark(219), alpha),
            );
            self.title(
                640.,
                237. - 33. * g.time,
                M,
                45. + g.time * 14.,
                faded(IVORY, alpha),
                l.t("Fight!"),
            );
        }
        self.radar(g, &a.cam);
        self.scoreboard_strip(g, a.cam.yaw);
        self.vitals(g, &fx);
        self.feed(g);
        if h.alive() {
            self.navigation(a, &goal);
        }
        self.glow(
            pos2(f.right() - 59., f.bottom() - 56.),
            242.,
            121.,
            dark(177),
        );
        for (i, (key, label)) in [("M", l.t("Scoreboard")), ("Esc", l.t("Pause"))]
            .into_iter()
            .enumerate()
        {
            let y = f.bottom() - 86. + i as f32 * 42.;
            self.keycap(center(f.right() - 51., y, 49., 25.), key, IVORY);
            self.text(f.right() - 89., y, R, 15., IVORY, label);
        }
        if h.alive() {
            self.abilities(a, &fx);
        }
        if !enabled {
            return;
        }
        if let Some(i) = possible {
            self.hand = true;
            if self.click {
                a.g.select(Some(i));
            }
        } else if self.click && self.mouse.y < f.bottom() - 142. {
            a.g.select(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combo_callout_needs_a_ready_in_range_spell() {
        let mut game = Game::new_with_spec(
            Mode::Flags,
            Class::Mage,
            Difficulty::Normal,
            73,
            Spec::Frost,
        );
        game.step(COUNTDOWN_SECONDS, Input::default());
        game.heroes[0].pos = Vec2::ZERO;
        game.heroes[10].pos = Vec2::new(6., 0.);
        game.select(Some(10));
        game.heroes[10].frozen = 1.8;
        assert_eq!(combo_slot(&game), Some(1));
        game.heroes[0].cd[1] = 0.013;
        assert_eq!(combo_slot(&game), None);
        assert_eq!(format!("{:.1}", tenths(game.heroes[0].cd[1])), "0.1");
        game.heroes[0].cd[1] = 0.;
        game.heroes[0].gcd = 0.03;
        assert_eq!(combo_slot(&game), None);
        game.heroes[0].gcd = 0.;
        game.heroes[10].pos = Vec2::new(25., 0.);
        assert_eq!(combo_slot(&game), None);
    }
}

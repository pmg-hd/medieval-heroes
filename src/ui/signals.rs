//! Short-lived combat feedback. All timers are driven by match time, so pausing
//! never advances a damage trail or fires an ability-ready effect.
use super::*;

#[derive(Clone, Copy, Default)]
struct Health {
    amount: f32,
    peak: f32,
    age: f32,
    healed: bool,
    delta: f32,
}
impl Health {
    fn trail(self) -> f32 {
        let remaining = 1. - ((self.age - 0.12) / 0.46).clamp(0., 1.);
        self.amount + (self.peak - self.amount).max(0.) * remaining * remaining
    }
    fn update(&mut self, fraction: f32, dt: f32, reset: bool) {
        self.age += dt;
        if reset {
            *self = Self {
                amount: fraction,
                peak: fraction,
                age: 1.,
                healed: false,
                delta: 0.,
            };
        } else if fraction != self.amount {
            let healed = fraction > self.amount;
            let peak = if healed { fraction } else { self.trail() };
            *self = Self {
                amount: fraction,
                peak,
                age: 0.,
                healed,
                delta: fraction - self.amount,
            };
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Feedback {
    clock: f32,
    health: [Health; 32],
    spent: [bool; 5],
    pulse: [f32; 5],
}
impl Feedback {
    fn advance(&mut self, g: &Game) {
        let dt = g.time - self.clock;
        let reset = g.time == 0. || self.clock == 0. || !(0.0..=0.65).contains(&dt);
        self.clock = g.time;
        for (trace, h) in self.health.iter_mut().zip(&g.heroes) {
            trace.update((h.hp / h.max_hp).clamp(0., 1.), dt, reset);
        }
        let h = &g.heroes[0];
        for (i, cd) in h.cd.into_iter().enumerate() {
            self.pulse[i] = (self.pulse[i] - dt / 0.50).max(0.);
            if reset || !h.alive() || cd > 0. {
                self.spent[i] = h.alive() && cd > 0.;
                self.pulse[i] = 0.;
            } else if self.spent[i]
                && h.stun <= 0.
                && h.gcd <= 0.
                && h.cast_bar.is_none()
                && h.mana >= h.mana_cost(i)
                && !(h.class == Class::Warrior && i == 1 && h.frozen > 0.)
            {
                self.spent[i] = false;
                self.pulse[i] = 1.;
            }
        }
    }
    pub(super) fn read(ctx: &egui::Context, g: &Game) -> Self {
        ctx.data_mut(|memory| {
            let key = egui::Id::new("combat-feedback");
            let mut state = memory.get_temp::<Self>(key).unwrap_or_default();
            state.advance(g);
            memory.insert_temp(key, state);
            state
        })
    }
    pub(super) fn health_bar(&self, c: &Canvas, index: usize, r: Rect, color: C) {
        let hp = self.health[index];
        let anim = (1. - hp.age / 0.24).max(0.);
        c.bar(r, if hp.amount > 0. { hp.trail() } else { 0. }, GOLD);
        let mut current = r;
        current.set_width(r.width() * hp.amount);
        if current.width() > 0.1 {
            c.p.rect_filled(current, 5, color);
            if anim > 0. {
                let tone = if hp.healed { GREEN } else { IVORY };
                c.p.rect_filled(current, 5, faded(tone, 0.53 * anim));
                c.glow(
                    current.right_center(),
                    11.,
                    r.height() * 1.5,
                    faded(tone, anim),
                );
            }
        }
    }
    pub(super) fn incoming(&self, c: &Canvas, r: Rect, hero: &Hero) {
        let hp = self.health[0];
        let amount = (hp.delta * hero.max_hp).round();
        if hp.age >= 0.64 || !hero.alive() || amount.abs() < 1. || (hp.healed && amount < 5.) {
            return;
        }
        let fade = (1. - (hp.age - 0.32) / 0.32).clamp(0., 1.);
        let o = r.right_center() + vec2(34., 4. - hp.age * 31.);
        let b = center(o.x, o.y, 58., 32.);
        let col = if hp.healed { GREEN } else { RED };
        c.p.rect_filled(b, 13, faded(dark(229), fade));
        c.fit(
            b.shrink(4.),
            16. + 3. * (1. - hp.age * 6.).max(0.),
            faded(col, fade),
            format!("{amount:+.0}"),
        );
    }
    pub(super) fn recharge(&self, c: &Canvas, i: usize, area: Rect, color: C) {
        let phase = self.pulse[i];
        if phase <= 0. {
            return;
        }
        let flare = (PI * phase).sin();
        let b = area.expand(1. + (1. - phase) * 8.);
        let radius = if i == 4 { 42 } else { 12 };
        c.p.rect_stroke(b, radius, (1.4, faded(color, phase)), StrokeKind::Inside);
        let spark = if i == 4 {
            let t = TAU * phase;
            b.center() + vec2(t.cos(), t.sin()) * b.width() * 0.5
        } else {
            pos2(b.left() + b.width() * (1. - phase * phase), b.top() + 4.)
        };
        c.glow(spark, 26., 18., faded(color, flare * 0.7));
        c.star(spark, 10. * flare, IVORY);
    }
}

impl Canvas {
    pub(super) fn cast_meter(&self, bar: Rect, fill: f32, color: C) {
        let progress = fill.clamp(0., 1.);
        self.bar(bar, progress, color);
        let tip = bar.left_center() + vec2(progress * bar.width(), 0.);
        let size = bar.height() * 1.12;
        self.glow(tip, 2.8 * size, 1.8 * size, faded(color, 0.76));
        self.star(tip, size, IVORY);
        for i in 0..4 {
            let k = (self.t * 1.9 + 0.25 * i as f32).fract();
            let tail = tip - vec2(k * 43., size * (k * 6. + i as f32).sin() * 0.6);
            if tail.x > bar.left() {
                self.p.circle_filled(tail, 1.3, faded(IVORY, 1. - k));
            }
        }
    }
    pub(super) fn hurt(&self, h: &Hero) {
        let low = (1. - h.hp / h.max_hp / 0.33).max(0.);
        let pulse = low * (0.44 + 0.23 * (self.t * 4.8).sin());
        let alpha = h.hit * 0.32 + pulse;
        if alpha < 0.01 {
            return;
        }
        let f = self.full;
        for x in [f.left(), f.right()] {
            self.glow(
                pos2(x, 360.),
                f.width() * 0.17,
                f.height() * 0.92,
                faded(C::from_rgb(228, 40, 74), alpha),
            );
        }
        self.gradient(
            rect(f.left(), f.top(), f.width(), 188.),
            faded(RED, alpha * 0.60),
            C::TRANSPARENT,
            true,
        );
    }
    pub(super) fn fallen(&mut self, h: &Hero) -> bool {
        let l = self.lang;
        let f = self.full;
        let enter = 1. - (1. - h.death_age / 0.48).clamp(0., 1.).powi(3);
        // Keep the fall and the resting pose visible above the action strip.
        let bottom = f.bottom();
        self.p.rect_filled(f, 0, dark((24. * enter) as u8));
        let wine = faded(C::from_rgb(113, 27, 52), 0.18 + 0.17 * (1. - enter));
        self.gradient(
            rect(f.left(), f.top(), f.width(), 156.),
            wine,
            C::TRANSPARENT,
            true,
        );
        for x in [f.left(), f.right()] {
            self.glow(pos2(x, 360.), f.width() * 0.24, f.height(), dark(118));
        }
        self.gradient(
            rect(f.left(), bottom - 272., f.width(), 272.),
            dark(0),
            dark(225),
            true,
        );
        self.glow(pos2(640., bottom - 106.), 510., 166., dark(211));
        let cy = bottom - 183.;
        let o = pos2(640., cy);
        for side in [-1., 1.] {
            let ray = |d: f32| o + vec2(side * d, 0.);
            self.line(ray(151.), ray(151. + enter * 90.), 1., faded(RED, 0.76));
            self.star(ray(151. + enter * 45.), 5., GOLD);
        }
        let badge = pos2(529., cy);
        self.p.circle_filled(badge, 20., dark(182));
        self.arc(badge, 21., -PI * 0.5, TAU, 1., faded(FAINT, 0.36));
        self.arc(badge, 21., -PI * 0.5, TAU * enter, 1.6, RED);
        self.icon(Icon::Grave, badge, 11., IVORY);
        self.glow(o, 263., 45., dark(163));
        self.fit(
            center(667., cy, 212., 35.),
            29.,
            IVORY,
            l.t("You have fallen"),
        );
        let label = if h.respawn > 0. {
            format!(
                "{}   {:.0} s",
                l.t("Next revival wave in"),
                h.respawn.ceil()
            )
        } else {
            l.t("You can revive immediately").to_owned()
        };
        self.title(640., bottom - 144., M, 17., CYAN, label);
        let area = center(640., bottom - 96., 344., 54.);
        let k = self.hover(area);
        let r = area.translate(vec2(0., -2. * k));
        self.glow(
            r.center(),
            263.,
            60. + 10. * k,
            faded(GOLD, 0.22 + k * 0.15),
        );
        self.p
            .rect_filled(r, 32, if k > 0.2 { C::WHITE } else { IVORY });
        self.p.rect_stroke(
            r.expand(4.),
            34,
            (1., faded(IVORY, 0.5 + k * 0.28)),
            StrokeKind::Inside,
        );
        let cy = r.center().y;
        let key = center(r.left() + 56., cy, 89., 36.);
        self.p.rect_filled(key, 24, INK);
        self.fit(key.shrink(7.), 14., IVORY, l.t("Space").to_uppercase());
        self.fit(center(678., cy, 202., 30.), 18., INK, l.t("Release spirit"));
        self.icon(Icon::Next, pos2(r.right() - 28. + k * 3., cy), 10., INK);
        self.text(
            640.,
            bottom - 42.,
            M,
            16.,
            IVORY,
            l.t("Release to return to the blue graveyard."),
        );
        self.hit(area)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trail_drops_after_damage_and_is_cleared_on_heal() {
        let mut hp = Health::default();
        hp.update(1., 0., true);
        hp.update(0.45, 0.01, false);
        assert_eq!(hp.trail(), 1.);
        hp.update(0.45, 0.35, false);
        assert!(hp.trail() < 1. && hp.trail() > hp.amount);
        hp.update(0.68, 0.1, false);
        assert!(hp.healed);
        assert_eq!(hp.trail(), 0.68);
    }
    #[test]
    fn only_the_expired_ability_pulses_after_global_cooldown() {
        let mut g = Game::new(Mode::Flags, Class::Mage, Difficulty::Easy, 1);
        let mut f = Feedback::default();
        g.time = 2.;
        g.heroes[0].cd[2] = 0.19;
        g.heroes[0].gcd = 0.35;
        f.advance(&g);
        g.time += 0.2;
        g.heroes[0].cd[2] = 0.;
        f.advance(&g);
        assert_eq!(f.pulse, [0.; 5]);
        g.time += 0.2;
        g.heroes[0].gcd = 0.;
        f.advance(&g);
        assert_eq!(f.pulse, [0., 0., 1., 0., 0.]);
        g.time += 0.55;
        f.advance(&g);
        assert_eq!(f.pulse, [0.; 5]);
    }
}

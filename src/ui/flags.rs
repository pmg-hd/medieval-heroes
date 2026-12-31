//! Capture-the-flag strip and objective announcements. Flag colors describe
//! ownership, while a red pulse signifies danger for the local blue team.
use super::*;

const LIFETIME: f32 = 3.35;

fn owner(event: &Announcement) -> usize {
    if event.kind == Notice::Returned {
        event.team
    } else {
        1 - event.team
    }
}

// A later return, drop or score cancels an obsolete theft alert immediately.
// Simultaneous pickups favor the one that needs an interception.
fn alert(g: &Game) -> Option<&Announcement> {
    if g.mode != Mode::Flags {
        return None;
    }
    let mut seen = [false; 2];
    let mut latest = None;
    for event in g
        .announcements
        .iter()
        .rev()
        .take_while(|e| e.age < LIFETIME)
    {
        let side = owner(event);
        if seen[side] {
            continue;
        }
        seen[side] = true;
        if side == 0 && event.kind == Notice::PickedUp {
            return Some(event);
        }
        if latest.is_none() {
            latest = Some(event);
        }
    }
    latest
}

pub(super) fn reserved(g: &Game) -> f32 {
    if alert(g).is_some() {
        207.
    } else if g.mode == Mode::Bases
        && g.bases
            .iter()
            .any(|base| g.heroes[0].pos.distance(base.pos) < BASE_RADIUS)
    {
        172.
    } else if g.mode == Mode::Flags && g.flags.iter().any(|f| !f.at_home()) {
        134.
    } else {
        118.
    }
}

impl Canvas {
    pub(super) fn bearing(&self, p: Pos2, delta: Vec2, yaw: f32, size: f32, color: C) {
        let angle = yaw - delta.x.atan2(delta.y);
        let direction = vec2(angle.sin(), -angle.cos()) * size;
        let side = vec2(direction.y, -direction.x);
        for sign in [-1., 1.] {
            self.poly(
                vec![
                    p + direction,
                    p - direction * 0.56 + side * 0.61 * sign,
                    p - direction * 0.29,
                ],
                color,
            );
        }
    }
    pub(super) fn flag_strip(&self, g: &Game, y: f32, yaw: f32) {
        let l = self.lang;
        let expanded = g.flags.iter().any(|f| !f.at_home());
        let hero = &g.heroes[0];
        for (i, flag) in g.flags.iter().enumerate() {
            let x = 538. + i as f32 * 204.;
            let center_y = y + if expanded { 58. } else { 51. };
            let b = center(x, center_y, 196., if expanded { 47. } else { 32. });
            let owned = team(i);
            let live = flag.carrier.is_some();
            let col = if !live {
                GOLD
            } else if i == 0 {
                RED
            } else {
                GREEN
            };
            self.p.rect_filled(b, 12, dark(227));
            let o = pos2(x - 78., center_y);
            if flag.at_home() {
                self.icon(Icon::Flag, o, 10., owned);
                self.fit(
                    center(x + 9., center_y, 134., 24.),
                    14.,
                    IVORY,
                    l.t("At home"),
                );
                continue;
            }
            let pulse = 0.5 + 0.5 * (self.t * 5.4).sin();
            self.p.rect_stroke(
                b,
                12,
                (1.4, faded(col, 0.42 + pulse * 0.5)),
                StrokeKind::Inside,
            );
            self.glow(o, 36., 23., faded(col, 0.12 + pulse * 0.14));
            self.icon(Icon::Flag, o, 11., owned);
            let (status, label) = if let Some(carrier) = flag.carrier {
                (
                    if i == 0 {
                        l.t("Stolen")
                    } else {
                        l.t("Carried")
                    },
                    if carrier == 0 {
                        l.t("You")
                    } else {
                        g.heroes[carrier].name
                    },
                )
            } else {
                (l.t("Dropped"), l.t("Return"))
            };
            self.title(x - 59., center_y - 9., L, 13., col, status);
            self.title(x - 59., center_y + 9., L, 13., IVORY, label);
            // Once you carry their flag the useful bearing is your own stand.
            let delta = if flag.carrier == Some(0) {
                g.flags[0].home
            } else {
                flag.pos
            } - hero.pos;
            let arrow = pos2(x + 76., center_y);
            let metric = if live {
                format!("{:.0} m", delta.length())
            } else {
                format!("{:.0} s", flag.return_in.ceil())
            };
            self.fit(center(x + 34., center_y + 9., 47., 19.), 12., FAINT, metric);
            if !live {
                self.arc(
                    o,
                    15.,
                    -PI * 0.5,
                    TAU * (flag.return_in / 12.).clamp(0., 1.),
                    1.6,
                    GOLD,
                );
            }
            self.p.circle_filled(arrow, 15., faded(col, 0.13));
            if delta.length() > 0.7 {
                self.bearing(arrow, delta, yaw, 9., col);
            } else {
                self.icon(Icon::Target, arrow, 8., col);
            }
        }
    }
    pub(super) fn flag_alert(&self, g: &Game) {
        let Some(e) = alert(g) else {
            return;
        };
        let l = self.lang;
        let blue = owner(e) == 0;
        let who = e.hero.map(|i| g.heroes[i].name).unwrap_or_default();
        let (heading, detail, tone) = match e.kind {
            Notice::PickedUp if blue => (
                l.t("They have our flag!"),
                format!("{}  {who}", l.t("Intercept")),
                RED,
            ),
            Notice::PickedUp if e.hero == Some(0) => (
                l.t("You have the red flag!"),
                l.t("Reach the blue stand.").to_owned(),
                GOLD,
            ),
            Notice::PickedUp => (
                l.t("We have their flag!"),
                format!("{}  {who}", l.t("Escort")),
                CYAN,
            ),
            Notice::Returned if blue => (
                l.t("Our flag is safe"),
                l.t("Back at the blue stand.").to_owned(),
                CYAN,
            ),
            Notice::Returned => (
                l.t("Red flag returned"),
                l.t("Take the red flag").to_owned(),
                GOLD,
            ),
            Notice::Dropped if blue => (
                l.t("Blue flag dropped!"),
                l.t("Touch it to send it home.").to_owned(),
                GOLD,
            ),
            Notice::Dropped => (
                l.t("Red flag dropped!"),
                l.t("Pick it up before it returns.").to_owned(),
                GOLD,
            ),
            Notice::Scored => (
                if e.team == 0 {
                    l.t("Blue scores!")
                } else {
                    l.t("Red scores!")
                },
                format!(
                    "{}   {}   –   {}   {}",
                    l.t("Blue"),
                    g.score[0],
                    g.score[1],
                    l.t("Red")
                ),
                team(e.team),
            ),
            Notice::Secured | Notice::Neutralized => return,
        };
        let t = e.age;
        let enter = 1. - (1. - t / 0.31).clamp(0., 1.).powi(3);
        let leave = ((LIFETIME - t) / 0.40).clamp(0., 1.);
        let alpha = (0.45 + enter * 0.55) * leave;
        let y = self.full.top() + 165. - 7. * (1. - enter) - 6. * (1. - leave);
        let pulse = (self.t * 5.5).cos() * 0.5 + 0.5;
        let w = 193. + 29. * enter;
        let o = pos2(640., y);
        self.glow(o, 340., 73., faded(tone, (0.15 + 0.14 * pulse) * alpha));
        self.p
            .rect_filled(center(640., y, 2. * w, 63.), 16, faded(dark(236), alpha));
        for side in [-1., 1.] {
            let mark = o + vec2((w - 32.) * side, 0.);
            self.glow(mark, 44., 32., faded(tone, (0.18 + pulse * 0.16) * alpha));
            if e.kind == Notice::Scored {
                self.icon(Icon::Star, mark, 13., faded(tone, alpha));
            } else {
                self.icon(Icon::Flag, mark, 13., faded(team(owner(e)), alpha));
            }
            let p = o + vec2((w + 30. * enter) * side, 0.);
            for i in 0..3 {
                let dst = p + vec2((i as f32 * 9. - 6. * pulse) * side, 0.);
                for direction in [-1., 1.] {
                    self.line(
                        dst,
                        dst + vec2(side * 8., direction * 9.),
                        2.,
                        faded(tone, alpha * (0.84 - i as f32 * 0.21)),
                    );
                }
            }
            let start = pos2(640. - w + 18., y + side * 31.);
            self.line(
                start,
                pos2(640. + w - 18., start.y),
                1.7,
                faded(tone, alpha * 0.86),
            );
            let spark = start + vec2((2. * w - 36.) * (t * 0.48).fract(), 0.);
            self.glow(spark, 59., 4., faded(IVORY, alpha * 0.72));
            self.star(spark, 4., faded(IVORY, alpha));
        }
        self.fit(
            center(640., y - 10., 2. * w - 119., 24.),
            21.,
            faded(IVORY, alpha),
            heading,
        );
        self.fit(
            center(640., y + 14., 2. * w - 112., 21.),
            14.,
            faded(tone, alpha),
            detail,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_frame_retaliation_does_not_mask_a_theft() {
        let mut g = Game::new(Mode::Flags, Class::Mage, Difficulty::Normal, 2);
        let taken = Announcement {
            kind: Notice::PickedUp,
            team: 1,
            hero: Some(10),
            base: None,
            age: 0.2,
        };
        g.announcements.push(taken);
        g.announcements.push(Announcement {
            team: 0,
            hero: Some(2),
            ..taken
        });
        assert_eq!(alert(&g).unwrap().hero, Some(10));
        g.announcements.push(Announcement {
            kind: Notice::Dropped,
            ..taken
        });
        assert_eq!(alert(&g).unwrap().kind, Notice::Dropped);
        g.announcements.push(Announcement {
            kind: Notice::Returned,
            team: 0,
            hero: None,
            ..taken
        });
        assert_eq!(alert(&g).unwrap().kind, Notice::Returned);
        for event in &mut g.announcements {
            event.age = 4.;
        }
        assert!(alert(&g).is_none());
    }
}

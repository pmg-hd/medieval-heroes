use super::*;

const TOUCH: f32 = 2.15;

impl Flag {
    fn reset(&mut self) {
        self.pos = self.home;
        self.carrier = None;
        self.return_in = 0.0;
    }
}

impl Game {
    pub(super) fn update_objectives(&mut self) {
        match self.mode {
            Mode::Flags => self.capture_flags(),
            Mode::Bases => self.control_bases(),
        }
        if self.remaining <= 0.0 || self.score.iter().any(|s| *s >= self.mode.goal()) {
            self.finished = true;
            self.winner = match self.score[0].cmp(&self.score[1]) {
                std::cmp::Ordering::Less => Some(1),
                std::cmp::Ordering::Greater => Some(0),
                std::cmp::Ordering::Equal => None,
            };
        }
    }

    fn capture_flags(&mut self) {
        // Resolve returns before scoring. A carrier at home can immediately
        // score when a teammate recovers their own dropped standard.
        for side in 0..2 {
            let flag = &mut self.flags[side];
            if let Some(i) = flag.carrier {
                flag.pos = self.heroes[i].pos;
                continue;
            }
            if flag.return_in > 0.0 {
                flag.return_in = countdown(flag.return_in);
                if flag.return_in <= 0.0 {
                    flag.reset();
                    self.announce(Notice::Returned, side, None, None);
                    continue;
                }
            }
            let claimant = self
                .heroes
                .iter()
                .enumerate()
                .filter(|(_, h)| {
                    h.alive()
                        && (!flag.at_home() || h.team != side)
                        && h.pos.distance_squared(flag.pos) <= TOUCH * TOUCH
                })
                // Defenders have priority on a simultaneous touch.
                .min_by(|(_, a), (_, b)| {
                    (a.team != side).cmp(&(b.team != side)).then_with(|| {
                        a.pos
                            .distance_squared(flag.pos)
                            .total_cmp(&b.pos.distance_squared(flag.pos))
                    })
                })
                .map(|(i, _)| i);
            if let Some(i) = claimant {
                let h = &mut self.heroes[i];
                let pos = h.pos;
                let team = h.team;
                let kind = if team == side {
                    flag.reset();
                    h.objectives += 1;
                    Notice::Returned
                } else {
                    if flag.at_home() {
                        flag.taken_at = self.time;
                    }
                    flag.carrier = Some(i);
                    flag.pos = pos;
                    flag.return_in = 0.0;
                    Notice::PickedUp
                };
                self.announce(kind, team, Some(i), None);
                self.effect(i, Fx::Flag, pos, pos, 1.2, 0);
            }
        }
        for team in 0..2 {
            let own = self.flags[team];
            let enemy = &mut self.flags[1 - team];
            if let Some(i) = enemy.carrier
                && own.at_home()
                && enemy.pos.distance_squared(own.home) <= TOUCH * TOUCH
            {
                self.score[team] += 1;
                self.heroes[i].objectives += 1;
                enemy.reset();
                self.announce(Notice::Scored, team, Some(i), None);
                self.effect(i, Fx::Flag, own.home, own.home, 1.6, 0);
            }
        }
    }

    fn control_bases(&mut self) {
        let mut owned = [0usize; 2];
        for index in 0..self.bases.len() {
            let base = &mut self.bases[index];
            let in_range =
                |h: &Hero| h.alive() && h.pos.distance_squared(base.pos) <= BASE_RADIUS.powi(2);
            let mut occupants = [0usize; 2];
            for h in self.heroes.iter().filter(|h| in_range(h)) {
                occupants[h.team] += 1;
            }
            let [blue, red] = occupants;
            base.contested = blue > 0 && red > 0;
            let mut change = None;
            if !base.contested && blue + red > 0 {
                let side = usize::from(red > 0);
                let sign = if side == 0 { -1.0 } else { 1.0 };
                // One hero needs five seconds. The third helper caps the bonus.
                let rate = 0.2 + 0.045 * ((blue + red).min(4) - 1) as f32;
                base.progress = (base.progress + sign * rate * DT).clamp(-1.0, 1.0);
                if base.progress.abs() < 0.00001 {
                    base.progress = 0.0;
                } else if base.progress.abs() > 0.99999 {
                    base.progress = base.progress.signum();
                }
                if base.owner != Some(side) && base.progress * sign >= 0.0 {
                    if base.owner.is_some() {
                        change = Some((side, Notice::Neutralized));
                    }
                    base.owner = None;
                    if base.progress.abs() >= 1.0 {
                        base.owner = Some(side);
                        change = Some((side, Notice::Secured));
                        for h in self.heroes.iter_mut().filter(|h| in_range(h)) {
                            h.objectives += 1;
                        }
                    }
                }
            }
            if let Some(side) = base.owner {
                owned[side] += 1;
            }
            if let Some((side, kind)) = change {
                let pos = base.pos;
                if let Some(i) = self.heroes.iter().position(in_range) {
                    self.announce(kind, side, Some(i), Some(index));
                    self.effect(i, Fx::Base, pos, pos, 1.5, 0);
                }
            }
        }
        if self.tick.is_multiple_of(TICK_RATE) {
            for (points, count) in self.score.iter_mut().zip(owned) {
                *points = (*points + [0, 2, 4, 7, 12, 25][count]).min(Mode::Bases.goal());
            }
        }
    }
}

//! Travel, collision, impact and recovery. No offensive spell applies its
//! payload at cast start. Launched spells retain their original source.
use super::*;

impl Effect {
    /// Closest point on the burning segment and the distance to its edge.
    /// A negative distance means the point is inside the hazard.
    pub fn fire_distance(&self, point: Vec2) -> Option<(Vec2, f32)> {
        let (center, radius) = match self.kind {
            Fx::Fire => (self.to, 4.5),
            Fx::FlameDash => {
                let path = self.to - self.from;
                let along = ((point - self.from).dot(path) / path.length_squared().max(0.0001))
                    .clamp(0.0, 1.0);
                (self.from + path * along, 1.5)
            }
            _ => return None,
        };
        Some((center, center.distance(point) - radius))
    }
}

impl Game {
    pub fn burning(&self, i: usize) -> bool {
        let h = &self.heroes[i];
        self.effects
            .iter()
            .any(|e| e.team != h.team && e.fire_distance(h.pos).is_some_and(|(_, d)| d <= 0.0))
    }

    pub(super) fn launch(&mut self, source: usize, target: usize, kind: Fx, speed: f32) {
        let from = self.heroes[source].pos;
        self.projectiles.push(Projectile {
            kind,
            source,
            target,
            from,
            pos: from,
            to: self.heroes[target].pos,
            progress: 0.0,
            speed,
            travelled: 0.0,
        });
    }

    pub(super) fn advance_projectiles(&mut self) {
        let mut index = 0;
        while index < self.projectiles.len() {
            let p = &mut self.projectiles[index];
            let t = &self.heroes[p.target];
            if !t.alive() {
                self.projectiles.swap_remove(index);
                continue;
            }
            p.to = t.pos;
            let delta = p.to - p.pos;
            let dist = delta.length();
            let step = p.speed * DT;
            let next = if dist <= step {
                p.to
            } else {
                p.pos + delta * (step / dist)
            };
            if let Some(contact) = cover::obstruction(self.mode, p.pos, next) {
                let shot = self.projectiles.swap_remove(index);
                self.effect(shot.source, shot.kind, contact, contact, 0.3, 0);
                if shot.source == 0 && self.heroes[0].alive() {
                    self.error = Some(Fail::NoLineOfSight);
                    self.error_until = self.time + 1.2;
                }
            } else if dist <= step {
                let shot = self.projectiles.swap_remove(index);
                self.impact(shot);
            } else {
                p.travelled += step;
                p.pos = next;
                p.progress = p.travelled / (p.travelled + dist - step);
                index += 1;
            }
        }
    }

    fn impact(&mut self, shot: Projectile) {
        let source = shot.source;
        let target = shot.target;
        let h = &self.heroes[target];
        let pos = h.pos;
        let amount = match shot.kind {
            Fx::Frostbolt => {
                let dealt = self.damage(source, target, 37.0);
                if dealt > 0 && self.heroes[target].alive() {
                    self.heroes[target].slow = 3.0;
                }
                -dealt
            }
            Fx::IceLance => {
                let hit = if h.frozen > 0.0 {
                    62.0
                } else if h.slow > 0.0 {
                    31.0
                } else {
                    19.0
                };
                let dealt = self.damage(source, target, hit);
                if dealt > 0 {
                    self.heroes[target].frozen = 0.0;
                }
                -dealt
            }
            Fx::Fireball => {
                let hit = if self.burning(target) { 55.0 } else { 43.0 };
                -self.damage(source, target, hit)
            }
            Fx::Ember => {
                let hit = if self.burning(target) { 31. } else { 18. };
                -self.damage(source, target, hit)
            }
            Fx::Smite => -self.damage(source, target, 21.0),
            Fx::Heal => self.heal(source, target, 46.0),
            _ => unreachable!(),
        };
        self.effect(source, shot.kind, pos, pos, 0.44, amount);
    }

    pub(super) fn update_effects(&mut self) {
        // A hazard survives its caster. Check positions at each pulse rather
        // than applying a precomputed total to the initial occupants.
        for index in 0..self.effects.len() {
            let e = &mut self.effects[index];
            let old_age = e.age;
            e.age += DT;
            if matches!(e.kind, Fx::Fire | Fx::FlameDash)
                && (e.age + 0.0001).floor() > (old_age + 0.0001).floor()
            {
                let amount = if e.kind == Fx::Fire { 7.0 } else { 6.0 };
                let effect = *e;
                self.burn_area(effect, amount);
            }
        }
        self.effects.retain(|e| e.age + 0.0001 < e.duration);
    }

    fn burn_area(&mut self, effect: Effect, damage: f32) {
        for i in 0..self.heroes.len() {
            let h = &self.heroes[i];
            if h.team != effect.team
                && h.alive()
                && effect.fire_distance(h.pos).is_some_and(|(_, d)| d <= 0.0)
            {
                self.damage(effect.source, i, damage);
            }
        }
    }

    pub(super) fn burst(&mut self, source: usize, center: Vec2, kind: Fx) {
        let team = self.heroes[source].team;
        let (radius, damage) = match kind {
            Fx::Whirl => (5.0, 38.0),
            Fx::Fire => (4.5, 24.0),
            Fx::Frost => (8.0, 16.0),
            Fx::Blast => (8.0, 26.0),
            Fx::Nova => (10.0, 17.0),
            _ => unreachable!(),
        };
        for i in 0..self.heroes.len() {
            let h = &self.heroes[i];
            let delta = h.pos - center;
            if !h.alive()
                || delta.length_squared() > radius * radius
                || (self.mode == Mode::Flags && crate::world::keep::trace(center, h.pos).is_some())
            {
                continue;
            }
            if h.team == team {
                if kind == Fx::Nova {
                    self.heal(source, i, 21.0);
                }
                continue;
            }
            if self.damage(source, i, damage) == 0 || !self.heroes[i].alive() {
                continue;
            }
            if kind == Fx::Frost {
                self.heroes[i].frozen = 2.6;
                self.heroes[i].charge = None;
            } else if kind == Fx::Blast {
                let away = delta
                    .try_normalize()
                    .unwrap_or_else(|| self.heroes[source].forward());
                self.push(i, away, 3.5, 17.5, None);
            }
        }
    }

    pub(super) fn push(
        &mut self,
        i: usize,
        direction: Vec2,
        distance: f32,
        speed: f32,
        effect: Option<Fx>,
    ) {
        self.cancel_cast(i, Fail::Interrupted);
        let h = &mut self.heroes[i];
        h.charge = None;
        if effect.is_some() {
            h.rush_pose = 1.;
            h.face(direction);
        }
        h.impulse = Some(Impulse {
            from: h.pos,
            direction,
            distance_left: distance,
            speed,
            effect,
        });
    }

    /// Sweep short sub-steps against the same obstacle field used for walking.
    /// Stop rather than tunnelling or sliding around the back of an obstacle.
    fn displace(&mut self, i: usize, direction: Vec2, distance: f32) -> bool {
        let h = &mut self.heroes[i];
        let old = h.pos;
        let count = (distance / 0.2).ceil().max(1.0) as usize;
        let mut blocked = false;
        for _ in 0..count {
            let desired = h.pos + direction * (distance / count as f32);
            h.pos = resolve(self.mode, desired);
            if desired.distance_squared(h.pos) > 0.000001 {
                blocked = true;
                break;
            }
        }
        h.vel = (h.pos - old) / DT;
        blocked
    }

    pub(super) fn advance_impulse(&mut self, i: usize) {
        let Some(mut motion) = self.heroes[i].impulse.take() else {
            return;
        };
        let step = motion.distance_left.min(DT * motion.speed);
        let blocked = self.displace(i, motion.direction, step);
        motion.distance_left -= step;
        if !blocked && motion.distance_left > 0.0001 {
            self.heroes[i].impulse = Some(motion);
        } else if let Some(kind) = motion.effect {
            let end = self.heroes[i].pos;
            let duration = if kind == Fx::FlameDash { 3.0 } else { 0.5 };
            self.effect(i, kind, motion.from, end, duration, 0);
            if kind == Fx::Grace {
                let team = self.heroes[i].team;
                for j in 0..self.heroes.len() {
                    let ally = &self.heroes[j];
                    if ally.alive()
                        && ally.team == team
                        && ally.pos.distance(end) <= 4.
                        && self.line_of_sight(end, ally.pos)
                    {
                        let pos = ally.pos;
                        let restored = self.heal(i, j, 12.);
                        if restored > 0 {
                            self.effect(i, Fx::Heal, end, pos, 0.52, restored);
                        }
                    }
                }
            }
            if kind == Fx::FlameDash {
                let trail = *self.effects.last().unwrap();
                self.burn_area(trail, 15.0);
            }
        }
    }

    pub(super) fn advance_charge(&mut self, i: usize) {
        let Some(mut charge) = self.heroes[i].charge.take() else {
            return;
        };
        let h = &self.heroes[i];
        let t = &self.heroes[charge.target];
        if !t.alive() || h.frozen > 0.0 || h.stun > 0.0 {
            self.heroes[i].vel = Vec2::ZERO;
            return;
        }
        let delta = t.pos - h.pos;
        let step = (delta.length() - 1.3)
            .max(0.0)
            .min(charge.distance_left)
            .min(30.0 * DT);
        self.heroes[i].face(delta);
        let blocked = self.displace(i, delta.normalize_or_zero(), step);
        let end = self.heroes[i].pos;
        charge.distance_left -= step;
        let hit = end.distance_squared(self.heroes[charge.target].pos) <= 1.5 * 1.5;
        if !blocked && !hit && charge.distance_left > 0.0001 {
            self.heroes[i].charge = Some(charge);
            return;
        }
        let mut amount = 0;
        if hit && !blocked && self.line_of_sight(end, self.heroes[charge.target].pos) {
            let target = charge.target;
            amount = -self.damage(i, target, 24.0);
            if amount < 0 && self.heroes[target].alive() {
                self.cancel_cast(target, Fail::Interrupted);
                self.heroes[target].stun = 0.75;
                self.heroes[target].charge = None;
                self.heroes[target].impulse = None;
            }
        }
        self.effect(i, Fx::Charge, charge.from, end, 0.38, amount);
    }

    pub(super) fn heal(&mut self, source: usize, target: usize, amount: f32) -> i32 {
        let power = if source == 0 {
            1.0
        } else {
            0.40 + self.heroes[source].skill * 0.56
        };
        let t = &mut self.heroes[target];
        let received = if self.flags[1 - t.team].carrier == Some(target) {
            0.61
        } else {
            1.
        };
        let actual = (amount * power * received).round().min(t.max_hp - t.hp);
        t.hp += actual;
        self.heroes[source].healing += actual.round() as u32;
        if source != target {
            self.heroes[source].ally_healing += actual.round() as u32;
            #[cfg(test)]
            if self.flags[1 - self.heroes[source].team].carrier == Some(target) {
                self.runner_healed += actual.round() as u32;
            }
        }
        actual.round() as i32
    }

    pub(super) fn damage(&mut self, source: usize, target: usize, amount: f32) -> i32 {
        let h = &self.heroes[target];
        if !h.alive() {
            return 0;
        }
        let power = if source == 0 {
            1.0
        } else {
            0.33 + self.heroes[source].skill * 0.52
        };
        let shield = if h.shield <= 0.0 {
            1.
        } else if self.flags[1 - h.team].carrier == Some(target) {
            0.70
        } else {
            0.40
        };
        let flag = &self.flags[1 - h.team];
        let power = if flag.carrier == Some(target) {
            power * if source == 0 { 0.80 } else { 0.54 }
        } else {
            power
        };
        let exposed = if flag.carrier == Some(target) && !self.flags[h.team].at_home() {
            1.0 + ((self.time - flag.taken_at - 62.0) * 0.10).clamp(0.0, 3.0)
        } else {
            1.0
        };
        let t = &mut self.heroes[target];
        let actual = (amount * power * shield * exposed)
            .round()
            .max(1.0)
            .min(t.hp);
        t.hp -= actual;
        t.hit = 1.0;
        t.attackers[source] = self.time;
        t.last_combat = self.time;
        let dead = !t.alive();
        self.heroes[source].damage += actual.round() as u32;
        if dead {
            self.defeat(source, target);
        }
        actual.round() as i32
    }

    fn defeat(&mut self, source: usize, target: usize) {
        let attacker = self.heroes[source].pos;
        let t = &mut self.heroes[target];
        let death_pos = t.pos;
        let attackers = t.attackers;
        let team = t.team;
        t.deaths += 1;
        t.awaiting_release = target == 0;
        t.death_age = 0.;
        t.fall = Some(Fall {
            origin: death_pos,
            velocity: t.vel,
            at: self.time,
            cast: t.cast,
            charge: t.cast_bar.map(|c| 1. - c.remaining / c.duration),
            rush_pose: t.rush_pose,
            impulse: (t.pos - attacker).normalize_or(-t.forward()) * 2.9,
        });
        // Join the first twelve-second wave at least two seconds in the future.
        let wave = WAVE_SECONDS * TICK_RATE;
        t.revive_tick = (self.tick + 2 * TICK_RATE).div_ceil(wave) * wave;
        t.respawn = (t.revive_tick - self.tick) as f32 / TICK_RATE as f32;
        t.cast = 0.0;
        t.swing = 0.;
        t.swing_target = None;
        t.next_swing = 0.;
        t.cast_bar = None;
        t.charge = None;
        t.impulse = None;
        t.cd = [0.0; 5];
        t.gcd = 0.0;
        t.hit = 0.0;
        t.rush_pose = 0.0;
        t.shield = 0.0;
        t.stun = 0.0;
        t.frozen = 0.0;
        t.slow = 0.0;
        t.vel = Vec2::ZERO;
        self.heroes[source].kills += 1;
        for (i, ally) in self.heroes.iter_mut().enumerate() {
            if i != source && self.time - attackers[i] <= 8.0 {
                ally.assists += 1;
            }
        }
        if target == 0 || self.target == Some(target) {
            self.target = None;
        }
        if target == 0 {
            self.error = None;
        }
        let flag = &mut self.flags[1 - team];
        if flag.carrier == Some(target) {
            flag.carrier = None;
            flag.pos = death_pos;
            flag.return_in = 12.0;
            self.announce(Notice::Dropped, team, Some(target), None);
        }
        self.effect(target, Fx::Death, death_pos, death_pos, 1.1, 0);
        if target != 0 {
            self.heroes[target].pos = graveyard_position(target, self.mode.size());
        }
    }
}

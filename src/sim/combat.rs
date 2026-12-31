//! Slot definitions and cast lifecycle. Delivery is resolved separately to keep
//! windup, travel, impact and persistent ground effects on their own clocks.
use super::*;

impl Class {
    /// Physical order: 1, 2, 3, 4, Shift. Simulation IDs are stable across rebindings.
    pub fn bindings(self, spec: Spec) -> [usize; 5] {
        match (self, spec) {
            (Class::Mage, Spec::Frost) => [1, 4, 0, 2, 3],
            (Class::Mage, Spec::Fire) => [4, 1, 0, 2, 3],
            (Class::Warrior, _) => [0, 4, 2, 3, 1],
            (Class::Priest, _) => [0, 1, 2, 3, 4],
        }
    }
}
impl Hero {
    pub fn bindings(&self) -> [usize; 5] {
        self.class.bindings(self.spec)
    }

    pub fn mana_cost(&self, slot: usize) -> f32 {
        if self.class == Class::Priest {
            [0., 20., 28., 16., 12.][slot]
        } else {
            0.
        }
    }

    /// Successful casts measure the cooldown from the start of the windup.
    pub fn cooldowns(&self) -> [f32; 5] {
        match (self.class, self.spec) {
            (Class::Warrior, _) => [0.85, 8.0, 5.0, 15.0, 10.0],
            (Class::Mage, Spec::Frost) => [1.65, 3.0, 10.0, 12.0, 11.0],
            (Class::Mage, Spec::Fire) => [1.65, 7.0, 9.0, 12.0, 3.0],
            (Class::Priest, _) => [1.0, 3.2, 8.0, 13.0, 14.0],
        }
    }

    pub fn cast_times(&self) -> [f32; 5] {
        match (self.class, self.spec) {
            (Class::Warrior, _) => [0.28, 0.18, 0.36, 0.0, 0.0],
            (Class::Mage, Spec::Frost) => [1.4, 0.0, 0.0, 0.0, 0.0],
            (Class::Mage, Spec::Fire) => [1.4, 0.5, 0.0, 0.0, 0.0],
            (Class::Priest, _) => [0.65, 0.90, 0.0, 0.0, 0.0],
        }
    }

    pub fn ranges(&self) -> [f32; 5] {
        match (self.class, self.spec) {
            (Class::Warrior, _) => [3.5, 16.0, 5.0, 0.0, 3.5],
            (Class::Mage, Spec::Frost) => [24.0, 22.0, 8.0, 8.0, 20.0],
            (Class::Mage, Spec::Fire) => [24.0, 20.0, 8.0, 8.0, 20.0],
            (Class::Priest, _) => [20.0, 22.0, 10.0, 22.0, 6.0],
        }
    }

    pub fn stationary(&self, slot: usize) -> bool {
        self.cast_times().get(slot).is_some_and(|&t| t > 0.)
    }

    pub fn leap_height(&self) -> f32 {
        if self.class == Class::Priest {
            1.92 * self.rush_pose * (1. - self.rush_pose)
        } else {
            0.
        }
    }

    pub fn rushing(&self) -> bool {
        self.charge.is_some() || self.impulse.is_some()
    }
}

impl Game {
    fn auto_enemy(&self, i: usize, range: f32) -> Option<usize> {
        let h = &self.heroes[i];
        let mut visible = None;
        let mut fallback = None;
        for (j, other) in self.heroes.iter().enumerate() {
            if other.team == h.team || !other.alive() {
                continue;
            }
            let dist = h.pos.distance_squared(other.pos);
            if fallback.is_none_or(|(d, _)| dist < d) {
                fallback = Some((dist, j));
            }
            if dist <= range * range
                && visible.is_none_or(|(d, _)| dist < d)
                && self.line_of_sight(h.pos, other.pos)
            {
                visible = Some((dist, j));
            }
        }
        // If no shot is possible, report the actual reason for the nearest
        // enemy without locking onto a target behind cover.
        visible.or(fallback).map(|(_, i)| i)
    }

    /// Target selection stays independent from a cast already underway. A priest
    /// can keep an ally selected while attacking the nearest enemy.
    pub(super) fn use_skill(
        &mut self,
        i: usize,
        slot: usize,
        selected: Option<usize>,
        movement: Vec2,
    ) -> Result<(), Fail> {
        let h = &self.heroes[i];
        if slot >= h.cd.len() || !h.alive() {
            return Err(Fail::InvalidTarget);
        }
        // A ready elemental dash can replace the current windup immediately.
        let escape = h.class != Class::Warrior && slot == h.bindings()[4];
        if h.cd[slot] > 0.0
            || h.gcd > 0.0
            || h.stun > 0.0
            || (h.cast_bar.is_some() && !escape)
            || h.rushing()
            || (h.frozen > 0.0 && h.class == Class::Warrior && slot == 1)
        {
            return Err(Fail::OnCooldown);
        }
        if h.mana < h.mana_cost(slot) {
            return Err(Fail::NoMana);
        }
        if h.stationary(slot) && movement.length_squared() > 0.0001 {
            return Err(Fail::Moving);
        }
        let enemy_cast = slot == 0 || (matches!(slot, 1 | 4) && h.class != Class::Priest);
        let ally_cast = h.class == Class::Priest && matches!(slot, 1 | 3);
        let selected = selected.filter(|&t| self.heroes.get(t).is_some_and(Hero::alive));
        let target = if h.class == Class::Warrior && slot == 1 {
            Some(
                selected
                    .filter(|&j| self.heroes[j].team != h.team)
                    .ok_or(Fail::NoTarget)?,
            )
        } else if enemy_cast {
            Some(
                selected
                    .filter(|&t| self.heroes[t].team != h.team)
                    .or_else(|| self.auto_enemy(i, h.ranges()[slot]))
                    .ok_or(Fail::NoTarget)?,
            )
        } else if ally_cast {
            Some(
                selected
                    .filter(|&t| self.heroes[t].team == h.team)
                    .unwrap_or(i),
            )
        } else {
            None
        };
        let duration = h.cast_times()[slot];
        let cast = Cast {
            slot,
            target,
            duration,
            remaining: duration,
            direction: movement.try_normalize().unwrap_or_else(|| h.forward()),
        };
        self.check_target(i, cast)?;
        if i == 0 && enemy_cast && selected.is_none() {
            self.target = target;
        }
        if escape {
            self.cancel_cast(i, Fail::Interrupted);
        }
        let h = &mut self.heroes[i];
        h.last_slot = slot;
        h.swing = 0.;
        h.swing_target = None;
        h.last_combat = self.time;
        if duration > 0.0 {
            h.cast_bar = Some(cast);
            if h.stationary(slot) {
                h.vel = Vec2::ZERO;
            }
        } else {
            self.release(i, cast);
        }
        Ok(())
    }

    fn check_target(&mut self, i: usize, cast: Cast) -> Result<(), Fail> {
        if let Some(target) = cast.target {
            let t = &self.heroes[target];
            if !t.alive() {
                return Err(Fail::InvalidTarget);
            }
            let delta = t.pos - self.heroes[i].pos;
            if self.heroes[i].class == Class::Warrior
                && cast.slot == 1
                && delta.length_squared() < CHARGE_MIN * CHARGE_MIN
            {
                return Err(Fail::TooClose);
            }
            if delta.length_squared() > self.heroes[i].ranges()[cast.slot].powi(2) {
                return Err(Fail::OutOfRange);
            }
            if !self.line_of_sight(self.heroes[i].pos, t.pos) {
                return Err(Fail::NoLineOfSight);
            }
            self.heroes[i].face(delta);
        }
        Ok(())
    }

    pub(super) fn cancel_cast(&mut self, i: usize, reason: Fail) {
        if self.heroes[i].cast_bar.take().is_some() && i == 0 {
            self.error = Some(reason);
            self.error_until = self.time + 1.2;
        }
    }

    pub(super) fn advance_cast(&mut self, i: usize, moved: bool) {
        let h = &self.heroes[i];
        let Some(mut cast) = h.cast_bar else {
            return;
        };
        if h.stun > 0.0
            || !h.alive()
            || (h.stationary(cast.slot) && moved)
            || (h.class == Class::Warrior && cast.slot == 1 && h.frozen > 0.0)
        {
            self.cancel_cast(i, Fail::Interrupted);
            return;
        }
        if let Err(failure) = self.check_target(i, cast) {
            self.cancel_cast(i, failure);
            return;
        }
        cast.remaining = countdown(cast.remaining);
        if cast.remaining == 0.0 {
            self.release(i, cast);
        } else {
            self.heroes[i].cast_bar = Some(cast);
        }
    }

    fn release(&mut self, i: usize, cast: Cast) {
        use Class::*;
        let h = &mut self.heroes[i];
        h.cast_bar = None;
        h.mana -= h.mana_cost(cast.slot);
        h.cd[cast.slot] = (h.cooldowns()[cast.slot] - cast.duration).max(0.0);
        h.gcd = (0.6 - cast.duration).max(0.15);
        h.cast = 1.0;
        h.last_combat = self.time;
        let target = cast.target.unwrap_or(i);
        let from = h.pos;
        let mut to = self.heroes[target].pos;
        let mut duration = 0.5;
        let mut amount = 0;
        let kind = match (self.heroes[i].class, cast.slot, self.heroes[i].spec) {
            (Warrior, 0, _) => {
                amount = -self.damage(i, target, 32.0);
                Fx::Slash
            }
            (Warrior, 1, _) => {
                self.heroes[i].rush_pose = 1.;
                self.heroes[i].charge = Some(Charge {
                    from,
                    target,
                    distance_left: 16.0,
                });
                return;
            }
            (Warrior, 2, _) => {
                self.burst(i, from, Fx::Whirl);
                Fx::Whirl
            }
            (Warrior, 3, _) => {
                self.heroes[i].shield = 4.0;
                duration = 0.85;
                Fx::Guard
            }
            (Warrior, 4, _) => {
                amount = -self.damage(i, target, 14.);
                if self.heroes[target].alive() && self.heroes[target].cast_bar.is_some() {
                    self.cancel_cast(target, Fail::Interrupted);
                    self.heroes[target].stun = 0.65;
                }
                Fx::Bash
            }
            (Mage, 4, Spec::Frost) => {
                self.heroes[target].slow = 4.;
                self.cancel_cast(target, Fail::Interrupted);
                Fx::Bolt
            }
            (Mage, 4, Spec::Fire) => {
                self.launch(i, target, Fx::Ember, 34.);
                return;
            }
            (Priest, 4, _) => {
                let h = &mut self.heroes[i];
                h.slow = 0.;
                h.frozen = 0.;
                self.push(i, cast.direction, 6., 20., Some(Fx::Grace));
                return;
            }
            (Mage, 0, spec) => {
                let (kind, speed) = match spec {
                    Spec::Frost => (Fx::Frostbolt, 19.0),
                    Spec::Fire => (Fx::Fireball, 22.0),
                };
                self.launch(i, target, kind, speed);
                return;
            }
            (Mage, 1, Spec::Frost) => {
                self.launch(i, target, Fx::IceLance, 34.0);
                return;
            }
            (Mage, 1, Spec::Fire) => {
                let hp = self.heroes[target].hp;
                self.burst(i, to, Fx::Fire);
                amount = (self.heroes[target].hp - hp).round() as i32;
                duration = 4.0;
                Fx::Fire
            }
            (Mage, 2, spec) => {
                let kind = if spec == Spec::Fire {
                    Fx::Blast
                } else {
                    Fx::Frost
                };
                self.burst(i, from, kind);
                kind
            }
            (Mage, 3, spec) => {
                let h = &mut self.heroes[i];
                h.slow = 0.0;
                h.frozen = 0.0;
                h.shield = h.shield.max(if spec == Spec::Frost { 3.5 } else { 2.5 });
                let kind = if spec == Spec::Fire {
                    Fx::FlameDash
                } else {
                    Fx::Blink
                };
                self.push(i, cast.direction, 8.0, 36.0, Some(kind));
                return;
            }
            (Priest, 0, _) => {
                self.launch(i, target, Fx::Smite, 28.0);
                return;
            }
            (Priest, 1, _) if i != target => {
                self.launch(i, target, Fx::Heal, 30.0);
                return;
            }
            (Priest, 1, _) => {
                amount = self.heal(i, target, 46.0);
                to = from;
                Fx::Heal
            }
            (Priest, 2, _) => {
                self.burst(i, from, Fx::Nova);
                Fx::Nova
            }
            (Priest, 3, _) => {
                self.heroes[target].shield = 4.0;
                duration = 0.85;
                Fx::Ward
            }
            _ => unreachable!(),
        };
        self.effect(i, kind, from, to, duration, amount);
    }
}

impl Game {
    /// A basic attack has its own clock. Spells always have priority.
    /// Commit to one opponent and recheck contact on the impact frame.
    pub(super) fn weapon_swing(&mut self, i: usize, selected: Option<usize>) {
        let h = &self.heroes[i];
        if !h.alive() {
            return;
        }
        if h.stun > 0. || h.cast_bar.is_some() || h.rushing() {
            self.heroes[i].swing = 0.;
            return;
        }
        let sword = h.class == Class::Warrior;
        let previous = h.swing;
        let remaining = (previous - DT / 0.62).max(0.);
        let impact = previous > 0.55 && remaining <= 0.55;
        let start = previous == 0. && self.time >= h.next_swing && h.cast <= 0.;
        let committed = h.swing_target;
        self.heroes[i].swing = remaining;
        if !start && remaining == 0. {
            return;
        }
        let Some(j) = selected.filter(|&j| start || committed == Some(j)) else {
            return;
        };
        let h = &self.heroes[i];
        let t = &self.heroes[j];
        let (from, to) = (h.pos, t.pos);
        if t.team == h.team
            || !t.alive()
            || from.distance_squared(to) > 2.75 * 2.75
            || (crate::world::ground(self.mode, from) - crate::world::ground(self.mode, to)).abs()
                > 1.75
            || !self.line_of_sight(from, to)
        {
            return;
        }
        let h = &mut self.heroes[i];
        if start {
            h.swing_target = Some(j);
            h.swing = 1.;
            h.next_swing = self.time + if sword { 1.85 } else { 2.15 };
        }
        if start || remaining > 0.35 {
            h.face(to - from);
        }
        if impact {
            h.last_combat = self.time;
            let hit = self.damage(i, j, if sword { 15. } else { 10. });
            self.effect(i, Fx::Slash, from, to, 0.24, -hit);
        }
    }
}

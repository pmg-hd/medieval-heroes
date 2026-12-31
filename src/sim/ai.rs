//! Objective roles are assigned by team seat, independently of combat targeting.
//! A priest can keep following a runner while healing a third teammate.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Brain {
    pub(super) opponent: Option<usize>,
    next_think: f32,
    direction: Vec2,
}

impl Brain {
    pub(super) fn new(delay: f32) -> Self {
        Self {
            opponent: None,
            next_think: delay * 0.36,
            direction: Vec2::ZERO,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Order {
    destination: Vec2,
    /// How far a fighter may leave the formation to chase an opponent.
    leash: f32,
}

impl Order {
    fn run(destination: Vec2) -> Self {
        Self {
            destination,
            leash: 0.0,
        }
    }
    fn defend(destination: Vec2) -> Self {
        Self {
            destination,
            leash: 11.0,
        }
    }
}

impl Game {
    pub(super) fn bot_turn(&mut self, i: usize) {
        let hero = &self.heroes[i];
        if hero.brain.next_think <= self.time {
            let delay = (0.48 - hero.skill * 0.32) * (0.85 + sample(&mut self.rng) * 0.30);
            let order = match self.mode {
                Mode::Flags => self.flag_order(i),
                Mode::Bases => self.base_order(i),
            };
            let opponent = self.preferred_opponent(i);
            let bearing = self.steer(i, order, opponent);
            self.heroes[i].brain = Brain {
                opponent,
                next_think: self.time + delay,
                direction: bearing,
            };
            self.bot_cast(i, opponent, bearing, order);
        }
        self.move_hero(i, self.heroes[i].brain.direction);
    }

    /// Split support between the flanking pair and the central assault. A
    /// surviving attacker can take over either group after a wipe.
    pub(super) fn support_destination(&self, i: usize) -> Vec2 {
        let h = &self.heroes[i];
        let size = self.mode.size();
        let flank = i % size == 2;
        let side = if h.team == 0 { 1. } else { -1. };
        let away = self.flags[1 - h.team];
        let lateral = if flank { 1. } else { -1. };
        let leader = away.carrier.or_else(|| {
            self.heroes
                .iter()
                .enumerate()
                .filter(|(j, a)| {
                    let seat = j % size;
                    a.team == h.team
                        && a.alive()
                        && a.class != Class::Priest
                        && ((1..=6).contains(&seat) || (seat == 0 && a.pos.x * side > 0.))
                })
                .min_by_key(|(j, a)| {
                    let same_lane = (*j % size <= 3) == flank;
                    // Keep a group together through initial formation changes.
                    let lane_cost = if same_lane { 0. } else { 26. };
                    let progress = (away.pos - a.pos).length();
                    ((lane_cost + 0.58 * progress + 0.42 * h.pos.distance(a.pos)) * 2.) as i32
                })
                .map(|(j, _)| j)
        });
        let Some(j) = leader else {
            // Rally on our half instead of entering an empty hostile keep.
            return Vec2::new(-21., lateral * 7.) * side;
        };
        let ally = &self.heroes[j];
        let escort = away.carrier.is_some();
        let heading = if escort {
            ally.vel.try_normalize().unwrap_or(-Vec2::X * side)
        } else {
            (away.pos - ally.pos).normalize_or(Vec2::X * side)
        };
        // Lead a running carrier so a planted heal can finish without
        // losing the group on the long return leg.
        let behind = if escort {
            2. - ally.vel.length() * 1.20
        } else {
            5.
        };
        let offset = ally.pos - heading * behind + heading.perp() * lateral * 2.6;
        // Do not aim through the partition or stand in the pickup circle.
        // Approach the leader's lane until there is a clear healing line.
        let mut goal =
            if !self.line_of_sight(h.pos, ally.pos) || !self.line_of_sight(ally.pos, offset) {
                ally.pos
            } else {
                offset
            };
        if !escort && goal.distance(away.pos) < 4.5 {
            goal = away.pos + (goal - away.pos).normalize_or(-Vec2::X * side) * 4.5;
        }
        resolve(self.mode, goal)
    }

    fn flag_order(&self, i: usize) -> Order {
        let h = &self.heroes[i];
        let seat = i % self.mode.size();
        let own = self.flags[h.team];
        let away = self.flags[1 - h.team];
        let side = if h.team == 0 { 1.0 } else { -1.0 };
        let x = h.pos.x * side;
        let formation = Vec2::from_angle(seat as f32 * 2.4) * 2.4;

        // The runner turns towards the quiet bank instead of running back through
        // midfield. At home they stay inside scoring distance until recovery.
        if away.carrier == Some(i) {
            return Order::run(if x > -56.0 && x < 121.0 {
                Vec2::new(-70.0, 48.0) * side
            } else {
                own.home
            });
        }
        if h.class == Class::Priest {
            return Order::run(self.support_destination(i));
        }
        if own.return_in > 0.0 && (h.pos.distance(own.pos) < 13.0 || seat >= 7) {
            return Order::run(own.pos);
        }
        if away.return_in > 0.0 && (h.pos.distance(away.pos) < 11.0 || (1..=3).contains(&seat)) {
            return Order::run(away.pos);
        }
        // Hunters intercept ahead of the thief. Home defenders join the chase
        // until the standard is safe again.
        if let Some(thief) = own.carrier
            && (seat >= 7 || seat == 0 || (away.carrier.is_some() && (4..=5).contains(&seat)))
        {
            let runner = &self.heroes[thief];
            return Order::run(runner.pos + runner.vel * 0.42 + formation * 0.5);
        }
        if let Some(runner) = away.carrier
            && (1..=7).contains(&seat)
        {
            let ally = &self.heroes[runner];
            return Order {
                destination: ally.pos + formation + ally.vel * 0.95,
                leash: 7.5,
            };
        }

        match seat {
            8 | 9 => {
                Order::defend(own.home + Vec2::new(4.0, if seat == 8 { 4.0 } else { -4.0 }) * side)
            }
            0 | 7 => Order::defend(Vec2::new(-6.0, if seat == 0 { 5.0 } else { -5.0 }) * side),
            1..=3 => {
                // Flanking party commits to the flag even under pressure.
                let destination = if x < 48.0 {
                    Vec2::new(65.0, 50.0) * side + formation
                } else {
                    away.pos
                };
                Order::run(destination)
            }
            _ => Order {
                destination: away.pos,
                leash: 8.0,
            },
        }
    }

    fn base_order(&self, i: usize) -> Order {
        let h = &self.heroes[i];
        let seat = i % self.mode.size();
        let home = h.team * 4;
        let flank = if h.team == 0 { 1 } else { 3 };
        let target = match seat {
            1..=3 => flank,
            4..=6 => 4 - flank,
            7 | 10 | 11 => 2,
            8 => home,
            9 if self.bases[home].owner != Some(h.team) || self.bases[home].contested => home,
            _ => {
                // The reserve reinforces a threatened home first, then rotates
                // among unsecured positions. Staggering the waves breaks mirrors.
                let wave = (self.tick as usize / (TICK_RATE as usize * 50) + h.team * 2) % 4;
                let objectives = [flank, 2, 4 - flank, 4 - home];
                if self.bases[home].contested || self.bases[home].owner == Some(1 - h.team) {
                    home
                } else {
                    (0..4)
                        .map(|step| objectives[(wave + step) % 4])
                        .find(|&index| self.bases[index].owner != Some(h.team))
                        .unwrap_or(2)
                }
            }
        };
        let base = self.bases[target];
        let offset = Vec2::from_angle(i as f32 * 2.4) * (1.5 + (i % 3) as f32);
        Order {
            destination: base.pos + offset,
            leash: if base.owner == Some(h.team) && !base.contested {
                9.0
            } else {
                3.0
            },
        }
    }

    fn tactical_fire(&self, i: usize) -> bool {
        #[cfg(test)]
        if self.basic_fire == Some(i) {
            return false;
        }
        self.heroes[i].class == Class::Mage && self.heroes[i].spec == Spec::Fire
    }

    fn preferred_opponent(&self, i: usize) -> Option<usize> {
        let h = &self.heroes[i];
        let mut best = None;
        let mut best_cost = f32::INFINITY;
        let range = h.ranges()[0];
        for (j, other) in self.heroes.iter().enumerate() {
            if other.team == h.team || !other.alive() {
                continue;
            }
            let dist = h.pos.distance(other.pos);
            if dist > 24.0 || !self.line_of_sight(h.pos, other.pos) {
                continue;
            }
            let mut cost = dist;
            if dist <= range {
                cost -= 14.0;
            }
            if self.flags[h.team].carrier == Some(j) {
                cost -= 21.0;
            }
            if other.class == Class::Priest {
                cost -= h.skill * 4.0;
            }
            if h.class == Class::Mage
                && h.spec == Spec::Frost
                && h.cd[1] == 0.0
                && dist <= h.ranges()[1]
            {
                if other.frozen > 0.0 {
                    cost -= 16.0;
                } else if other.slow > 0.0 {
                    cost -= 4.0;
                }
            }
            if self.tactical_fire(i) && self.burning(j) {
                cost -= 5. * h.skill;
            }
            if h.class == Class::Warrior
                && h.cd[1] == 0.0
                && dist >= CHARGE_MIN
                && dist < h.ranges()[1]
                && other
                    .cast_bar
                    .is_some_and(|cast| cast.remaining > dist / 30.0 + 0.18)
            {
                cost -= 7.0 * h.skill;
            }
            if other.shield > 0.0 {
                cost += 3.0;
            }
            cost -= (1.0 - other.hp / other.max_hp) * h.skill * 9.0;
            if cost < best_cost {
                best_cost = cost;
                best = Some(j);
            }
        }
        best
    }

    fn steer(&self, i: usize, order: Order, opponent: Option<usize>) -> Vec2 {
        let h = &self.heroes[i];
        let mut goal = order.destination;
        if let Some(enemy) = opponent {
            let enemy = &self.heroes[enemy];
            if h.class == Class::Warrior && enemy.pos.distance(goal) <= order.leash {
                goal = enemy.pos + enemy.vel * 0.2;
            } else if h.class != Class::Warrior
                && h.pos.distance(goal) < order.leash
                && h.pos.distance(enemy.pos) < 5.0
            {
                // Ranged defenders step back within the objective radius.
                goal += (h.pos - enemy.pos).normalize_or_zero() * 2.1;
            }
        }
        goal = crate::world::keep::waypoint(self.mode, h.pos, goal, i);
        let direct = (goal - h.pos).clamp_length_max(2.0) * 0.5;
        let mut drift = Vec2::ZERO;
        for (j, other) in self.heroes.iter().enumerate() {
            if !other.alive() || i == j {
                continue;
            }
            let away = h.pos - other.pos;
            if away.length_squared() < 1.7 * 1.7 {
                let separation = away
                    .try_normalize()
                    .unwrap_or_else(|| Vec2::from_angle(i as f32));
                drift += separation * (1.7 - away.length()) * 0.85;
                // Collinear agents can otherwise reach a stationary equilibrium
                // behind the player. Give them a consistent side to pass on.
                if separation.dot(direct) < -0.93 {
                    drift += direct.perp() * 0.75;
                }
            }
        }
        for e in &self.effects {
            if e.team != h.team
                && let Some((nearest, remaining)) = e.fire_distance(h.pos)
                && remaining < 0.4
            {
                let away = (h.pos - nearest)
                    .try_normalize()
                    .unwrap_or_else(|| Vec2::from_angle(i as f32));
                drift += away * (0.6 + h.skill * 1.1);
            }
        }
        let mut dir = (direct + drift).clamp_length_max(1.0);
        if dir.length_squared() < 0.007 {
            return Vec2::ZERO;
        }
        // Pick the tangent on the side with the shorter detour. The added
        // clearance accounts for the time between two steering decisions.
        let direction = dir.normalize();
        let mut nearest = 4.2;
        for &(x, z, r) in obstacles(self.mode) {
            let delta = Vec2::new(x, z) - h.pos;
            let forward = delta.dot(direction);
            let clearance = r + RADIUS + 0.23;
            if forward <= 0.0 || forward > nearest {
                continue;
            }
            let side = direction.perp_dot(delta);
            if side.abs() >= clearance {
                continue;
            }
            let sign = if side >= 0.0 { -1.0 } else { 1.0 };
            let tangent = delta.normalize_or_zero();
            let sine = (clearance / delta.length()).min(1.0);
            dir = tangent * (1.0 - sine * sine).sqrt() + tangent.perp() * sign * sine;
            nearest = forward;
        }
        dir
    }

    fn bot_cast(&mut self, i: usize, opponent: Option<usize>, dir: Vec2, order: Order) {
        let h = &self.heroes[i];
        if h.stun > 0.0 || h.rushing() || h.gcd > 0.0 || h.cast_bar.is_some() {
            return;
        }
        let dist = opponent
            .map(|j| self.heroes[j].pos.distance(h.pos))
            .unwrap_or(f32::INFINITY);
        let carrying = self.flags[1 - h.team].carrier == Some(i);
        let health = h.hp / h.max_hp;
        let ready = |slot: usize| h.cd[slot] <= 0.0 && h.mana >= h.mana_cost(slot);
        let ranges = h.ranges();
        let enemy = opponent.map(|j| &self.heroes[j]);
        let rooted = enemy.is_some_and(|e| e.frozen > 0.20 + dist / 34.0);
        let objective_near = h.pos.distance(order.destination) <= 8.0;
        // Keep running when carrying a flag, racing for an uncontested point
        // or escaping a hazard. Mobile abilities remain available.
        let plant = !carrying
            && !self.burning(i)
            && (objective_near
                || self.flags[h.team].carrier == opponent && opponent.is_some()
                || (order.leash > 0.0 && dist < 15.0));
        // Runners do not stop for melee swings, heals or long windups.
        // Let a flank cross midfield without repeatedly charging back into pursuers.
        let sprint = self.mode == Mode::Flags
            && order.leash == 0.
            && !objective_near
            && !(opponent.is_some() && self.flags[h.team].carrier == opponent);
        // A blast from behind would propel the thief toward the enemy goal.
        let tactical = self.tactical_fire(i);
        let assist_escape = tactical
            && opponent.is_some_and(|j| {
                let thief = &self.heroes[j];
                self.flags[h.team].carrier == Some(j)
                    && (thief.pos - h.pos).dot(self.flags[1 - h.team].home - thief.pos) > 0.
            });
        let (slot, target) = match h.class {
            Class::Warrior if ready(3) && (health < 0.55 || carrying) && dist < 17.0 => (3, None),
            Class::Warrior if carrying || sprint => return,
            Class::Warrior
                if ready(1)
                    && !carrying
                    && h.frozen == 0.0
                    && dist >= CHARGE_MIN
                    && dist < ranges[1]
                    && enemy.is_some_and(|e| {
                        e.cast_bar.is_some_and(|c| c.remaining > 0.18 + dist / 30.0)
                    }) =>
            {
                (1, opponent)
            }
            Class::Warrior
                if ready(4) && dist < ranges[4] && enemy.is_some_and(|e| e.cast_bar.is_some()) =>
            {
                (4, opponent)
            }
            Class::Warrior if ready(2) && dist < ranges[2] => (2, None),
            Class::Warrior
                if ready(1)
                    && h.frozen == 0.0
                    && !carrying
                    && dist >= CHARGE_MIN
                    && dist < ranges[1] =>
            {
                (1, opponent)
            }
            Class::Mage if h.spec == Spec::Frost && ready(1) && dist < ranges[1] && rooted => {
                (1, opponent)
            }
            Class::Mage
                if h.spec == Spec::Frost
                    && ready(4)
                    && dist < ranges[4]
                    && !rooted
                    && enemy.is_some_and(|e| {
                        e.cast_bar.is_some() || (e.slow <= 0. && ready(1) && dist > 8.)
                    }) =>
            {
                (4, opponent)
            }
            Class::Mage
                if h.spec == Spec::Fire
                    && ready(4)
                    && dist < ranges[4]
                    && (tactical && opponent.is_some_and(|j| self.burning(j))
                        || !plant
                        || (!ready(1) && (tactical || !ready(0)))) =>
            {
                (4, opponent)
            }
            Class::Mage
                if ready(2)
                    && dist < ranges[2]
                    && !rooted
                    && !assist_escape
                    && (!tactical || dist < 3.5 || !opponent.is_some_and(|j| self.burning(j))) =>
            {
                (2, None)
            }
            Class::Mage
                if ready(3)
                    && dir.length_squared() > 0.7
                    && (h.frozen > 0.0
                        || (carrying && !objective_near)
                        || (health < 0.45 && dist < 5.0)) =>
            {
                (3, None)
            }
            Class::Mage
                if ready(1)
                    && dist < ranges[1]
                    && (h.spec == Spec::Fire
                        || !plant
                        || !ready(0)
                        || enemy.is_some_and(|e| e.slow > 0.0 || e.hp < 20.0)) =>
            {
                (1, opponent)
            }
            Class::Mage if ready(4) && h.spec == Spec::Fire && dist < ranges[4] && !ready(0) => {
                (4, opponent)
            }
            Class::Priest
                if !carrying
                    && self.mode == Mode::Flags
                    && self.flags[1 - h.team].carrier.is_some() =>
            {
                let runner = self.flags[1 - h.team].carrier.unwrap();
                let ally = &self.heroes[runner];
                let gap = h.pos.distance(ally.pos);
                let sight = self.line_of_sight(h.pos, ally.pos);
                if ready(3)
                    && gap <= ranges[3]
                    && sight
                    && ally.shield <= 0.
                    && (ally.hit > 0.
                        || ally.hp < ally.max_hp * 0.8
                        || self.heroes.iter().any(|e| {
                            e.team != h.team
                                && e.alive()
                                && e.pos.distance_squared(ally.pos) < 22. * 22.
                        }))
                    && (h.mana >= 36. || !ready(1) || ally.hp > ally.max_hp * 0.8)
                {
                    (3, Some(runner))
                } else if ready(1) && sight && gap <= ranges[1] && self.need_heal(runner) > 0.14 {
                    (1, Some(runner))
                } else if ready(4)
                    && (gap > 10. || h.frozen > 0.)
                    && dir.length_squared() > 0.7
                    && h.mana >= 32.
                {
                    (4, None)
                } else if gap > 8. || !sight || self.burning(i) {
                    return;
                } else {
                    self.support_cast(i, dist, opponent, true)
                }
            }
            Class::Priest
                if ready(4)
                    && dir.length_squared() > 0.7
                    && (h.frozen > 0.
                        || (carrying && !objective_near)
                        || (health < 0.38 && dist < 5.)) =>
            {
                (4, None)
            }
            Class::Priest => self.support_cast(i, dist, opponent, false),
            _ => (0, opponent),
        };
        if slot == 0 && (dist > ranges[0] || h.class != Class::Warrior && !plant) {
            return;
        }
        if h.stationary(slot) && (carrying || (sprint && h.class != Class::Priest)) {
            return;
        }
        if ready(slot) {
            let motion = if h.stationary(slot) { Vec2::ZERO } else { dir };
            let _ = self.use_skill(i, slot, target, motion);
        }
    }

    /// Estimate health after airborne and already committed heals arrive.
    fn need_heal(&self, j: usize) -> f32 {
        let ally = &self.heroes[j];
        let inbound = self
            .projectiles
            .iter()
            .filter(|p| p.kind == Fx::Heal && p.target == j)
            .count()
            + self
                .heroes
                .iter()
                .filter(|u| {
                    u.class == Class::Priest
                        && u.cast_bar
                            .is_some_and(|c| c.slot == 1 && c.target == Some(j))
                })
                .count();
        1.0 - (ally.hp + 32. * inbound as f32) / ally.max_hp
    }

    fn support_cast(
        &self,
        i: usize,
        dist: f32,
        opponent: Option<usize>,
        escorting: bool,
    ) -> (usize, Option<usize>) {
        let h = &self.heroes[i];
        let ranges = h.ranges();
        let ready = |slot: usize| h.cd[slot] <= 0. && h.mana >= h.mana_cost(slot);
        let mut patient = None;
        let mut urgency = 0.0;
        let mut wounded = 0;
        for (j, ally) in self.heroes.iter().enumerate() {
            if ally.team != h.team || !ally.alive() {
                continue;
            }
            let d = h.pos.distance(ally.pos);
            if d > ranges[1] || !self.line_of_sight(h.pos, ally.pos) {
                continue;
            }
            // Triage against expected health to avoid both priests
            // spending their last cast on the same minor wound.
            if ally.max_hp - ally.hp < 14. {
                continue;
            }
            let missing = self.need_heal(j);
            if missing <= 0. {
                continue;
            }
            if d <= ranges[2] && missing > 0.10 {
                wounded += 1;
            }
            let priority = missing
                + if self.flags[1 - h.team].carrier == Some(j) {
                    0.18
                } else {
                    0.0
                };
            if priority > urgency {
                urgency = priority;
                patient = Some(j);
            }
        }
        if !escorting && ready(2) && wounded >= 3 && urgency < 0.56 {
            (2, None)
        } else if ready(1)
            && (!escorting || h.mana >= 40. || urgency > 0.65)
            && urgency > if h.mana < 45. { 0.34 } else { 0.19 }
        {
            (1, patient)
        } else if !escorting
            && ready(3)
            && urgency > 0.35
            && patient.is_some_and(|j| self.heroes[j].shield == 0.0)
        {
            (3, patient)
        } else if ready(2)
            && (!escorting || h.mana >= 48.)
            && (wounded >= 2 || (dist < ranges[2] && h.mana >= 70.))
        {
            (2, None)
        } else {
            (0, opponent)
        }
    }
}

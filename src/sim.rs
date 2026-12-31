//! Deterministic battleground simulation. The local player always occupies slot zero.
//! Positions are horizontal (X, Z), in metres. All public timers use seconds.
use crate::world::obstacles;
use glam::Vec2;
use serde::{Deserialize, Serialize};

mod ai;
mod combat;
mod cover;
mod delivery;
mod objectives;
#[cfg(test)]
mod tests;

pub const BASE_RADIUS: f32 = 6.0;
pub const COUNTDOWN_SECONDS: f32 = 5.0;
pub const WAVE_SECONDS: u32 = 12;
pub const GRAVEYARDS: [Vec2; 2] = [Vec2::new(-129., -13.), Vec2::new(129., 13.)];
const TICK_RATE: u32 = 60;
const DT: f32 = 1.0 / TICK_RATE as f32;
const LIMIT: Vec2 = crate::world::GARDEN_LIMIT;
pub const CHARGE_MIN: f32 = 6.;
const RADIUS: f32 = 0.38;
const ROSTER: [&str; 30] = [
    "Aster", "Kellan", "Seren", "Mira", "Gareth", "Nox", "Emrys", "Vesper", "Arden", "Lyra",
    "Silas", "Elowen", "Bram", "Sage", "Rin", "Rowan", "Aya", "Reeve", "Faye", "Leon", "Kira",
    "Valen", "Isla", "Flint", "Iris", "Ash", "Lys", "Orion", "Aurelia", "Gwyn",
];

fn countdown(seconds: f32) -> f32 {
    // Avoid a one-tick delay from repeatedly subtracting fractional seconds.
    if seconds <= DT + 0.0001 {
        0.0
    } else {
        seconds - DT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    Warrior,
    Mage,
    Priest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spec {
    #[default]
    Frost,
    Fire,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Flags,
    Bases,
}

impl Mode {
    pub fn seconds(self) -> f32 {
        match self {
            Self::Flags => 900.,
            Self::Bases => 600.,
        }
    }
    pub fn goal(self) -> u32 {
        match self {
            Self::Flags => 3,
            Self::Bases => 1500,
        }
    }

    fn size(self) -> usize {
        match self {
            Self::Flags => 10,
            Self::Bases => 15,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub movement: Vec2,
    /// Zero faces +Z, with positive angles rotating towards +X.
    pub yaw: f32,
    /// Ability ID mapped from the physical key by Class::bindings.
    pub skill: Option<usize>,
    pub mobility: bool,
    /// True on takeoff and while airborne. Cancels stationary spells.
    pub jump: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Cast {
    pub slot: usize,
    pub target: Option<usize>,
    pub duration: f32,
    pub remaining: f32,
    direction: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub kind: Fx,
    pub source: usize,
    pub target: usize,
    pub from: Vec2,
    pub pos: Vec2,
    pub to: Vec2,
    pub progress: f32,
    speed: f32,
    travelled: f32,
}
impl Projectile {
    pub fn speed(&self) -> f32 {
        self.speed
    }
    pub fn age(&self) -> f32 {
        self.travelled / self.speed
    }
}

#[derive(Clone, Copy, Debug)]
struct Charge {
    from: Vec2,
    target: usize,
    distance_left: f32,
}

#[derive(Clone, Copy, Debug)]
struct Impulse {
    from: Vec2,
    direction: Vec2,
    distance_left: f32,
    speed: f32,
    effect: Option<Fx>,
}

/// Kinematics at the lethal hit, separate from the graveyard queue.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub origin: Vec2,
    pub velocity: Vec2,
    pub impulse: Vec2,
    pub cast: f32,
    pub charge: Option<f32>,
    pub rush_pose: f32,
    pub at: f32,
}

#[derive(Clone, Debug)]
pub struct Hero {
    pub name: &'static str,
    pub team: usize,
    pub class: Class,
    pub spec: Spec,
    pub pos: Vec2,
    pub vel: Vec2,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub mana: f32,
    pub ally_healing: u32,
    pub low_mana_seconds: f32,
    pub respawn: f32,
    pub awaiting_release: bool,
    pub death_age: f32,
    pub fall: Option<Fall>,
    pub cd: [f32; 5],
    pub gcd: f32,
    /// Windup is separate from the release animation and projectile flight.
    pub cast_bar: Option<Cast>,
    pub last_slot: usize,
    /// Normalized time remaining in the weapon animation.
    pub swing: f32,
    swing_target: Option<usize>,
    next_swing: f32,
    /// Normalized animation weights. Each decays from one to zero.
    pub cast: f32,
    pub hit: f32,
    pub rush_pose: f32,
    pub shield: f32,
    pub slow: f32,
    pub frozen: f32,
    pub stun: f32,
    pub stride: f32,
    pub skill: f32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub objectives: u32,
    pub damage: u32,
    pub healing: u32,
    /// Last hit time by opponent. Entries cannot survive a respawn.
    attackers: [f32; 30],
    last_combat: f32,
    revive_tick: u32,
    charge: Option<Charge>,
    impulse: Option<Impulse>,
    brain: ai::Brain,
}

impl Hero {
    pub fn alive(&self) -> bool {
        self.hp > 0.0
    }

    fn face(&mut self, direction: Vec2) {
        if direction.length_squared() > 0.0001 {
            self.yaw = direction.x.atan2(direction.y);
        }
    }

    pub fn forward(&self) -> Vec2 {
        let (x, z) = self.yaw.sin_cos();
        Vec2::new(x, z)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fx {
    Slash,
    Charge,
    Whirl,
    Guard,
    Bolt,
    Frostbolt,
    IceLance,
    Fireball,
    Blast,
    FlameDash,
    Fire,
    Frost,
    Blink,
    Smite,
    Heal,
    Nova,
    Ward,
    Death,
    Respawn,
    Flag,
    Base,
    Grace,
    Ember,
    Bash,
}

#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub kind: Fx,
    pub from: Vec2,
    pub to: Vec2,
    pub source: usize,
    pub team: usize,
    pub age: f32,
    pub duration: f32,
    /// Signed change in health. The primary target is used for area spells.
    pub amount: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    NoTarget,
    NoLineOfSight,
    NoMana,
    TooClose,
    OutOfRange,
    OnCooldown,
    InvalidTarget,
    Moving,
    Interrupted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    PickedUp,
    Returned,
    Dropped,
    Scored,
    Secured,
    Neutralized,
}

#[derive(Clone, Copy, Debug)]
pub struct Announcement {
    pub kind: Notice,
    /// The acting side. A dropped flag identifies the carrier's side, a return
    /// identifies its owners, and a neutralization identifies the attackers.
    pub team: usize,
    /// None for an automatic return after the dropped flag timer expires.
    pub hero: Option<usize>,
    /// Some only when control of a base changes.
    pub base: Option<usize>,
    pub age: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Flag {
    pub pos: Vec2,
    pub home: Vec2,
    pub carrier: Option<usize>,
    pub return_in: f32,
    taken_at: f32,
}

impl Flag {
    pub fn at_home(&self) -> bool {
        self.carrier.is_none() && self.return_in == 0.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Base {
    pub pos: Vec2,
    pub owner: Option<usize>,
    /// Full blue control is -1, full red control is +1.
    pub progress: f32,
    pub contested: bool,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub mode: Mode,
    pub difficulty: Difficulty,
    pub heroes: Vec<Hero>,
    pub score: [u32; 2],
    pub flags: [Flag; 2],
    pub bases: [Base; 5],
    pub countdown: f32,
    pub time: f32,
    pub remaining: f32,
    pub finished: bool,
    /// A finished match with no winner is a draw.
    pub winner: Option<usize>,
    pub effects: Vec<Effect>,
    pub projectiles: Vec<Projectile>,
    /// Newest last. Announcements persist for five seconds of match time.
    pub announcements: Vec<Announcement>,
    pub error: Option<Fail>,
    pub target: Option<usize>,
    error_until: f32,
    rng: u64,
    tick: u32,
    accumulated: f64,
    pending: Input,
    #[cfg(test)]
    runner_healed: u32,
    #[cfg(test)]
    bot_pilot: bool,
    #[cfg(test)]
    basic_fire: Option<usize>,
    held: Option<usize>,
}

fn spawn_point(i: usize, size: usize) -> Vec2 {
    let side = if i < size { -1.0 } else { 1.0 };
    let seat = i % size;
    // Place the player at the front of a staggered formation.
    let column = [0.0, -1.0, 1.0, -2.0, 2.0][seat % 5];
    Vec2::new(
        side * (128.5 + (seat / 5) as f32 * 2.1),
        side * column * 2.3,
    )
}

fn graveyard_position(i: usize, size: usize) -> Vec2 {
    let team = i / size;
    let seat = i % size;
    let column = [0.0, -1.0, 1.0, -2.0, 2.0][seat % 5];
    let row = [0.0, 1.0, -1.0][seat / 5];
    GRAVEYARDS[team] + Vec2::new(row, column) * if team == 0 { 1.55 } else { -1.55 }
}

// A local repeatable random stream keeps bot choices independent from graphics.
fn sample(rng: &mut u64) -> f32 {
    *rng = rng
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*rng >> 40) as f32 / 16777216.0
}

impl Game {
    pub fn new(mode: Mode, class: Class, difficulty: Difficulty, seed: u64) -> Self {
        Self::new_with_spec(mode, class, difficulty, seed, Spec::Frost)
    }

    pub fn new_with_spec(
        mode: Mode,
        class: Class,
        difficulty: Difficulty,
        seed: u64,
        spec: Spec,
    ) -> Self {
        use Class::*;
        let classes = [
            Warrior, Warrior, Priest, Mage, Warrior, Mage, Priest, Warrior, Warrior, Mage, Priest,
            Mage, Warrior, Priest, Mage,
        ];
        let mut rng = seed;
        let size = mode.size();
        let heroes = (0..size * 2)
            .map(|i| {
                let team = i / size;
                let class = if i == 0 {
                    class
                } else if mode == Mode::Flags && i == 6 && class == Priest {
                    Warrior
                } else {
                    classes[i % size]
                };
                let max_hp = match class {
                    Warrior => 235.0,
                    Mage => 155.0,
                    Priest => 175.0,
                } * if i == 0 { 1.2 } else { 1.0 };
                let competence = match (team, difficulty) {
                    (0, _) => 0.60,
                    (_, Difficulty::Easy) => 0.43,
                    (_, Difficulty::Normal) => 0.65,
                    (_, Difficulty::Hard) => 0.75,
                };
                let competence = if mode == Mode::Flags {
                    match (team, difficulty) {
                        (0, _) => 0.60,
                        (_, Difficulty::Easy) => 0.46,
                        (_, Difficulty::Normal) => 0.635,
                        (_, Difficulty::Hard) => 0.705,
                    }
                } else {
                    competence
                };
                let skill = if i == 0 {
                    1.0
                } else {
                    competence + (sample(&mut rng) - 0.5) * 0.30
                };
                Hero {
                    name: ROSTER[i],
                    team,
                    class,
                    spec: if i == 0 {
                        spec
                    } else if matches!(i % size, 5 | 11) {
                        Spec::Fire
                    } else {
                        Spec::Frost
                    },
                    pos: spawn_point(i, size),
                    vel: Vec2::ZERO,
                    yaw: if team == 0 { 1.0 } else { -1.0 } * std::f32::consts::FRAC_PI_2,
                    hp: max_hp,
                    max_hp,
                    mana: 100.,
                    ally_healing: 0,
                    low_mana_seconds: 0.,
                    respawn: 0.0,
                    awaiting_release: false,
                    death_age: 0.,
                    fall: None,
                    cd: [0.0; 5],
                    gcd: 0.0,
                    cast_bar: None,
                    last_slot: 0,
                    swing: 0.,
                    swing_target: None,
                    next_swing: 0.,
                    cast: 0.0,
                    hit: 0.0,
                    rush_pose: 0.0,
                    shield: 0.0,
                    slow: 0.0,
                    frozen: 0.0,
                    stun: 0.0,
                    stride: 0.0,
                    skill,
                    kills: 0,
                    deaths: 0,
                    assists: 0,
                    objectives: 0,
                    damage: 0,
                    healing: 0,
                    attackers: [f32::NEG_INFINITY; 30],
                    last_combat: f32::NEG_INFINITY,
                    revive_tick: 0,
                    charge: None,
                    impulse: None,
                    brain: ai::Brain::new(sample(&mut rng)),
                }
            })
            .collect();
        let stand = if mode == Mode::Flags {
            crate::world::keep::FLAG
        } else {
            48.
        };
        let flags = [-stand, stand].map(|x| {
            let home = Vec2::new(x, 0.0);
            Flag {
                pos: home,
                home,
                carrier: None,
                return_in: 0.0,
                taken_at: 0.0,
            }
        });
        let bases = crate::world::BASE_SITES.map(|pos| Base {
            pos,
            owner: None,
            progress: 0.0,
            contested: false,
        });
        Self {
            mode,
            difficulty,
            heroes,
            score: [0; 2],
            flags,
            bases,
            countdown: COUNTDOWN_SECONDS,
            time: 0.0,
            remaining: mode.seconds(),
            finished: false,
            winner: None,
            effects: Vec::with_capacity(96),
            projectiles: Vec::with_capacity(32),
            announcements: Vec::with_capacity(12),
            error: None,
            target: None,
            error_until: 0.0,
            rng,
            tick: 0,
            accumulated: 0.0,
            pending: Input::default(),
            #[cfg(test)]
            runner_healed: 0,
            #[cfg(test)]
            bot_pilot: false,
            #[cfg(test)]
            basic_fire: None,
            held: None,
        }
    }

    pub fn select(&mut self, target: Option<usize>) {
        self.target = target
            .filter(|&i| self.heroes[0].alive() && self.heroes.get(i).is_some_and(Hero::alive));
    }

    /// The headless objective script has no camera. Cycle its opponents by distance.
    #[cfg(test)]
    pub fn cycle_target(&mut self) {
        let player = &self.heroes[0];
        if !player.alive() {
            return;
        }
        let key = |i: usize| (player.pos.distance_squared(self.heroes[i].pos), i);
        let last = self
            .target
            .filter(|&i| {
                self.heroes[i].team != player.team
                    && self.line_of_sight(player.pos, self.heroes[i].pos)
            })
            .map(key);
        self.target = self
            .heroes
            .iter()
            .enumerate()
            .filter(|(_, h)| {
                h.team != player.team && h.alive() && self.line_of_sight(player.pos, h.pos)
            })
            .map(|(i, _)| i)
            .min_by(|&a, &b| {
                let rank = |i| (last.is_some_and(|l| key(i) <= l), key(i));
                rank(a)
                    .partial_cmp(&rank(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
    }

    /// Simulate fixed ticks even on variable refresh displays. Retain one-shot inputs
    /// between sub-tick frames. Held skill slots repeat as cooldowns permit.
    pub fn step(&mut self, dt: f32, input: Input) {
        if !dt.is_finite() || dt <= 0.0 || self.finished {
            return;
        }
        self.pending = Input {
            // A repeating held slot must not overwrite a different one-shot
            // between two simulation ticks on a high refresh display.
            skill: if input.skill == self.held {
                self.pending.skill.or(input.skill)
            } else {
                input.skill.or(self.pending.skill)
            },
            mobility: input.mobility || self.pending.mobility,
            jump: input.jump || self.pending.jump,
            ..input
        };
        self.accumulated += dt as f64 * TICK_RATE as f64;
        if self.accumulated < 1.0 {
            return;
        }
        let mut current = std::mem::take(&mut self.pending);
        while self.accumulated >= 1.0 && !self.finished {
            self.accumulated -= 1.0;
            self.update(current);
            self.held = current.skill;
            current.skill = input.skill;
            current.mobility = false;
            current.jump = input.jump;
        }
    }

    fn update(&mut self, input: Input) {
        if self.countdown > 0.0 {
            self.countdown = countdown(self.countdown);
            return;
        }
        self.tick += 1;
        self.time = self.tick as f32 / TICK_RATE as f32;
        self.remaining = (self.mode.seconds() - self.time).max(0.0);
        if self.time >= self.error_until {
            self.error = None;
        }
        self.announcements.retain_mut(|a| {
            a.age += DT;
            a.age < 5.0
        });
        for i in 0..self.heroes.len() {
            self.update_timers(i);
        }
        self.update_effects();
        let direction = if input.movement.is_finite() {
            input.movement.clamp_length_max(1.0)
        } else {
            Vec2::ZERO
        };
        self.advance_projectiles();
        // Resolve existing windups before admitting new requests. Projectiles
        // launched here begin moving on the next tick.
        for i in 0..self.heroes.len() {
            self.advance_cast(
                i,
                i == 0
                    && (input.jump
                        || (self.heroes[i].class != Class::Warrior
                            && direction.length_squared() > 0.0001)),
            );
        }
        #[cfg(test)]
        let pilot = self.bot_pilot;
        #[cfg(not(test))]
        let pilot = false;
        if pilot && self.heroes[0].alive() {
            self.bot_turn(0);
        } else if self.heroes[0].alive() {
            let hero = &mut self.heroes[0];
            if hero.cast_bar.is_none() && hero.cast < 0.25 && input.yaw.is_finite() {
                hero.yaw = input.yaw;
            }
            if let Some(slot) = if input.mobility {
                Some(hero.bindings()[4])
            } else {
                input.skill
            } {
                let melee = hero.class == Class::Warrior;
                let result = if input.jump && hero.stationary(slot) {
                    Err(Fail::Moving)
                } else {
                    self.use_skill(
                        0,
                        slot,
                        self.target,
                        if melee { Vec2::ZERO } else { direction },
                    )
                };
                match result {
                    Ok(()) => self.error = None,
                    Err(Fail::OnCooldown) if !input.mobility && input.skill == self.held => {}
                    Err(error) => {
                        self.error = Some(error);
                        self.error_until = self.time + 1.2;
                    }
                }
            }
            self.move_hero(0, direction);
        }
        // Rotate initiative so simultaneous duels do not always favor the first team.
        let bots = self.heroes.len() - 1;
        for offset in 0..bots {
            let i = 1 + (self.tick as usize + offset) % bots;
            if self.heroes[i].alive() {
                self.bot_turn(i);
            }
        }
        for offset in 0..self.heroes.len() {
            let i = (self.tick as usize + offset) % self.heroes.len();
            let target = if i == 0 && !pilot {
                self.target
            } else {
                self.heroes[i].brain.opponent
            };
            self.weapon_swing(i, target);
        }
        self.update_objectives();
    }

    /// Confirm once per defeat. A wave that elapsed while the player was
    /// inspecting the battle grants immediate eligibility on the next tick.
    pub fn release_spirit(&mut self) -> bool {
        let h = &mut self.heroes[0];
        if self.finished || !h.awaiting_release || h.alive() {
            return false;
        }
        h.awaiting_release = false;
        h.pos = graveyard_position(0, self.mode.size());
        self.pending = Input::default();
        self.held = None;
        true
    }

    fn update_timers(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        if !h.alive() {
            h.death_age += DT;
            h.respawn = h.revive_tick.saturating_sub(self.tick) as f32 / TICK_RATE as f32;
            if !h.awaiting_release && self.tick >= h.revive_tick {
                h.fall = None;
                h.death_age = 0.;
                h.vel = Vec2::ZERO;
                h.hp = h.max_hp;
                h.mana = 100.;
                h.cd = [0.0; 5];
                h.gcd = 0.0;
                h.shield = 2.0;
                h.brain = ai::Brain::new(0.0);
                h.attackers.fill(f32::NEG_INFINITY);
                let pos = h.pos;
                self.effect(i, Fx::Respawn, pos, pos, 1.0, 0);
            }
            return;
        }
        for timer in h.cd.iter_mut().chain([
            &mut h.gcd,
            &mut h.shield,
            &mut h.slow,
            &mut h.frozen,
            &mut h.stun,
        ]) {
            *timer = countdown(*timer);
        }
        h.cast = (h.cast - DT / 0.48).max(0.0);
        h.hit = (h.hit - DT / 0.25).max(0.0);
        if self.flags[1 - h.team].carrier == Some(i) {
            h.frozen = countdown(h.frozen);
            h.stun = countdown(h.stun);
        }
        let span = match h.class {
            Class::Warrior => 0.49,
            Class::Mage => 0.25,
            Class::Priest => 0.30,
        };
        h.rush_pose = (h.rush_pose - DT / span).max(0.0);
        if h.class == Class::Priest {
            let rate = if self.time - h.last_combat > 5. {
                12.
            } else {
                5.5
            };
            h.mana = (h.mana + rate * DT).min(100.);
            if h.mana < h.mana_cost(1) {
                h.low_mana_seconds += DT;
            }
        }
        if self.time - h.last_combat > 6.0 {
            h.hp = (h.hp + h.max_hp * 0.06 * DT).min(h.max_hp);
        }
    }

    fn effect(
        &mut self,
        source: usize,
        kind: Fx,
        from: Vec2,
        to: Vec2,
        duration: f32,
        amount: i32,
    ) {
        self.effects.push(Effect {
            kind,
            from,
            to,
            source,
            team: self.heroes[source].team,
            age: 0.0,
            duration,
            amount,
        });
    }

    fn announce(&mut self, kind: Notice, team: usize, hero: Option<usize>, base: Option<usize>) {
        self.announcements.push(Announcement {
            kind,
            team,
            hero,
            base,
            age: 0.0,
        });
    }

    fn move_hero(&mut self, i: usize, direction: Vec2) {
        if self.heroes[i].impulse.is_some() {
            self.advance_impulse(i);
            return;
        }
        if self.heroes[i].charge.is_some() {
            self.advance_charge(i);
            return;
        }
        let h = &mut self.heroes[i];
        let mut speed = if i == 0 { 6.0 } else { 4.85 + h.skill * 1.05 };
        let carrying = self.flags[1 - h.team].carrier == Some(i);
        if h.slow > 0.0 {
            speed *= if carrying { 0.78 } else { 0.53 };
        }
        let planted = h.cast_bar.is_some_and(|c| h.stationary(c.slot));
        let velocity = if h.stun > 0.0 || h.frozen > 0.0 || planted {
            Vec2::ZERO
        } else {
            direction * speed
        };
        let old = h.pos;
        h.pos = resolve(self.mode, old + velocity * DT);
        h.vel = (h.pos - old) / DT;
        h.stride = (h.stride + (h.pos - old).length() * 1.92) % std::f32::consts::TAU;
        if i != 0 && h.cast_bar.is_none() && h.cast < 0.25 {
            h.face(h.vel);
        }
    }
}

fn resolve(mode: Mode, mut pos: Vec2) -> Vec2 {
    for &(x, z, r) in obstacles(mode) {
        let center = Vec2::new(x, z);
        let v = pos - center;
        if v.length_squared() < (r + RADIUS).powi(2) {
            pos = center + v.try_normalize().unwrap_or(Vec2::X) * (r + RADIUS);
        }
    }
    if mode == Mode::Flags {
        crate::world::keep::resolve(pos, RADIUS)
    } else {
        pos.clamp(-LIMIT, LIMIT)
    }
}

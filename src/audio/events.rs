//! Route simulation events exactly once, even across several ticks in a frame.
use super::*;
use crate::scene::Camera;
use medieval_heroes::world;

impl Mixer {
    fn hud(&mut self, clip: Clip, volume: f32, rate: f32, delay: f32, objective: bool) {
        let mut voice = Voice::new(clip, volume, rate, delay, Path::CENTER);
        voice.objective = objective;
        // Prioritize objective information over repeated UI input.
        if self.ui.len() >= 16 {
            if let Some(i) = self.ui.iter().position(|v| !v.objective || v.fade) {
                self.ui.remove(i);
            } else if objective {
                self.ui.remove(0);
            } else {
                return;
            }
        }
        self.ui.push(voice);
    }
    fn notice(&mut self, kind: Notice, ally: bool) {
        // UI sounds never enter the propagation model or the world voice pool.
        use Notice::*;
        let (clip, gain, pitch) = match (kind, ally) {
            (PickedUp, false) => (ALARM, 0.62, 1.),
            (PickedUp, true) => (RALLY, 0.43, 1.10),
            (Dropped, true) => (STEEL, 0.46, 0.68),
            (Dropped, false) => (STEEL, 0.42, 1.24),
            (Returned, true) => (CHIME, 0.48, 1.07),
            (Returned, false) => (THUMP, 0.48, 0.89),
            (Scored | Secured, true) => (RALLY, 0.50, 0.89),
            (Scored | Secured, false) => (LOSS, 0.48, 0.94),
            (Neutralized, _) => (SPARK, 0.38, 0.75),
        };
        // A return can follow a drop almost immediately. Fade the previous
        // alert for that flag only. Concurrent steals must both be heard.
        let flag = match kind {
            PickedUp | Dropped | Scored => Some(!ally),
            Returned => Some(ally),
            _ => None,
        };
        if let Some(local) = flag {
            for v in &mut self.ui {
                if v.local_flag == Some(local) {
                    v.fade = true;
                }
            }
        }
        self.hud(clip, gain, pitch, 0., true);
        if let Some(last) = self.ui.last_mut() {
            last.local_flag = flag;
        }
        if matches!(kind, Scored | Secured) {
            self.hud(if ally { CHIME } else { THUMP }, 0.42, 1.26, 0.08, true);
        }
        self.duck = RATE as usize * 17 / 10;
    }
    pub fn controls(&mut self, click: bool, old: &Settings, s: &Settings, released: bool) {
        if click {
            self.hud(STEEL, 0.13, 2.1, 0., false);
        }
        if released {
            self.hud(CHIME, 0.36, 0.78, 0., false);
        }
        if old.alerts != s.alerts && self.preview == 0 {
            self.hud(ALARM, 0.35, 1.32, 0., true);
            self.preview = RATE as usize * 2;
        }
    }
    fn insert(&mut self, v: Voice) {
        if v.importance() < 0.004 {
            return;
        }
        if self.world.len() < 48 {
            self.world.push(v);
            return;
        }
        let (i, quiet) = self
            .world
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.importance().total_cmp(&b.1.importance()))
            .unwrap();
        if v.importance() > quiet.importance() {
            self.world[i] = v;
        }
    }
    fn play(&mut self, ears: Ears, at: Vec2, clip: Clip, gain: f32, rate: f32, delay: f32) {
        if at.distance_squared(ears.pos) > 3600. {
            return;
        }
        let path = ears.direct(at, Vec2::ZERO);
        let mut v = Voice::new(clip, gain, rate, delay, path);
        v.position = Some(at);
        self.insert(v);
        if gain > 0.29
            && let Some(echo) = ears.echo(at)
        {
            self.insert(Voice::new(clip, gain, rate, delay, echo));
        }
    }
    fn sustain(&mut self, key: Source, path: Path, hz: f32, gain: f32, rough: bool) {
        if path.strength() < 0.025 {
            return;
        }
        if let Some(v) = self.loops.iter_mut().find(|v| v.source == key) {
            v.set(path, hz, gain, rough);
        } else {
            let mut v = Sustain::new(key, path, self.rand());
            v.set(path, hz, gain, rough);
            self.loops.push(v);
        }
    }
    fn step(&mut self, ears: Ears, i: usize, land: bool) {
        let h = &ears.g.heroes[i];
        if h.pos.distance_squared(ears.pos) > 17. * 17. {
            return;
        }
        let water = world::ground(ears.g.mode, h.pos) < world::WATER;
        let bank: &[Clip] = if water {
            &WATER
        } else if GRAVEYARDS.iter().any(|p| p.distance_squared(h.pos) < 19.) {
            &STONE
        } else {
            &GRASS
        };
        let r = self.rand();
        let clip = bank[((r >> 8) as usize) % bank.len()];
        let rate = 0.91 + (r & 255) as f32 * 0.00082;
        let gain = if i == 0 { 0.22 } else { 0.122 };
        self.play(
            ears,
            h.pos,
            clip,
            gain * if water { 1.42 } else { 1. },
            rate,
            0.,
        );
        if land {
            self.play(ears, h.pos, THUMP, 0.24, 1.16, 0.);
        }
    }
    fn impact(&mut self, ears: Ears, e: &Effect) {
        use Fx::*;
        let at = e.to;
        let (clip, vol, pitch) = match e.kind {
            Flag | Base => return, // The corresponding Announcement owns the sound.
            Slash => {
                self.play(ears, e.from, SWING, 0.29, 1.36, 0.);
                (STEEL, 0.43, 1.)
            }
            Whirl => {
                self.play(ears, at, STEEL, 0.36, 0.92, 0.1);
                (SWING, 0.46, 0.86)
            }
            Charge => {
                self.play(ears, at, STEEL, 0.34, 0.79, 0.);
                (THUMP, 0.47, 0.83)
            }
            Guard => (STEEL, 0.4, 0.68),
            Bolt | Smite => (SPARK, 0.43, 0.93),
            Frostbolt => {
                self.play(ears, at, SPARK, 0.38, 0.93, 0.);
                (ICE, 0.39, 1.06)
            }
            IceLance => {
                self.play(ears, at, SPARK, 0.35, 1.48, 0.);
                (ICE, 0.35, 1.51)
            }
            Frost => {
                self.play(ears, at, THUMP, 0.40, 1.11, 0.);
                (ICE, 0.52, 0.83)
            }
            Fireball | Blast => (FLAME, 0.55, if e.kind == Blast { 0.76 } else { 1.0 }),
            FlameDash | Fire => (FLAME, 0.43, 1.28),
            Blink => {
                self.play(ears, e.from, SWING, 0.4, 0.95, 0.);
                (SPARK, 0.43, 1.22)
            }
            Heal => (CHIME, 0.34, 1.08),
            Nova => (CHIME, 0.45, 0.74),
            Ward => (CHIME, 0.29, 1.29),
            Death => {
                self.play(ears, at, FALL, 0.52, 0.94, 0.37);
                (THUMP, 0.42, 0.72)
            }
            Respawn => (CHIME, 0.44, 0.88),
            Grace => (SPARK, 0.48, 1.31),
            Ember => (FLAME, 0.4, 1.38),
            Bash => (SWING, 0.51, 0.7),
        };
        let variation = 0.95 + (self.rand() % 100) as f32 * 0.001;
        self.play(ears, at, clip, vol, pitch * variation, 0.);
    }
    pub fn simulate(&mut self, g: &Game, cam: &Camera, was: f32, count: f32) {
        if g.countdown > 0. && self.clock > g.time {
            self.reset_match();
        }
        self.clock = g.time;
        if count > g.countdown.ceil() {
            if g.countdown <= 0. {
                self.hud(RALLY, 0.32, 1.23, 0., false);
            } else {
                self.hud(STEEL, 0.23, 1.85, 0., false);
            }
        }
        let dt = g.time - was;
        let ears = Ears::new(g, cam.yaw);
        self.water = ears.bank();
        if dt <= 0. {
            return;
        }
        let new = |age: f32| age < dt - 0.0001;
        for v in &mut self.world {
            if let Some(at) = v.position {
                v.target = ears.direct(at, Vec2::ZERO);
            }
        }
        for v in &mut self.loops {
            v.active = false;
        }
        let local = &g.heroes[0];
        for h in &g.announcements {
            if new(h.age) {
                self.notice(h.kind, h.team == local.team);
                self.reminder = g.time + 14.;
            }
        }
        if g.mode == Mode::Flags && g.flags[local.team].carrier.is_some() && g.time >= self.reminder
        {
            self.hud(ALARM, 0.31, 1.2, 0., true);
            if let Some(v) = self.ui.last_mut() {
                v.local_flag = Some(true);
            }
            self.reminder = g.time + 14.;
        }
        if self.selected != g.target
            && let Some(i) = g.target
        {
            let ally = g.heroes[i].team == local.team;
            self.hud(
                if ally { CHIME } else { STEEL },
                0.145,
                if ally { 1.8 } else { 1.45 },
                0.,
                false,
            );
        }
        self.selected = g.target;
        if g.error != self.error && g.error.is_some() && g.time >= self.retry {
            self.hud(THUMP, 0.22, 1.68, 0., false);
            self.retry = g.time + 0.62;
        }
        self.error = g.error;
        if local.alive() && local.hp < local.max_hp * 0.24 && g.time >= self.heartbeat {
            self.hud(THUMP, 0.16, 0.65, 0., false);
            self.hud(THUMP, 0.13, 0.7, 0.21, false);
            self.heartbeat = g.time + 1.45;
        }
        for e in &g.effects {
            if new(e.age) {
                self.impact(ears, e);
            }
            if let Some((p, _)) = e.fire_distance(ears.pos) {
                self.sustain(
                    Source::Fire(e.source),
                    ears.direct(p, Vec2::ZERO),
                    53.,
                    0.066,
                    true,
                );
            }
        }
        self.steps.resize(g.heroes.len(), false);
        let jumping = cam.jump > 0.;
        for (i, h) in g.heroes.iter().enumerate() {
            let phase = h.stride >= std::f32::consts::PI;
            if h.alive() && (i != 0 || !jumping) {
                let landing = i == 0 && self.jumping;
                if landing || (phase != self.steps[i] && h.vel.length_squared() > 0.3) {
                    self.step(ears, i, landing);
                }
            }
            self.steps[i] = phase;
            if let Some(c) = h.cast_bar
                && h.class != Class::Warrior
            {
                let t = 1. - c.remaining / c.duration;
                let fire = h.class == Class::Mage && h.spec == Spec::Fire;
                let pitch = if fire {
                    65. + 33. * t
                } else {
                    265. + 412. * t * t
                };
                self.sustain(
                    Source::Cast(i),
                    ears.direct(h.pos, h.vel),
                    pitch,
                    0.047 + 0.075 * t,
                    fire,
                );
            }
        }
        self.jumping = jumping;
        for p in &g.projectiles {
            let fire = matches!(p.kind, Fx::Fireball | Fx::Ember);
            if new(p.age()) {
                self.play(
                    ears,
                    p.from,
                    SWING,
                    0.36,
                    if fire { 0.87 } else { 1.58 },
                    0.,
                );
            }
            let vel = (p.to - p.pos).normalize_or_zero() * p.speed();
            let hz = if fire { 78. } else { 510. - 240. * p.progress };
            self.sustain(
                Source::Flight(p.source, p.kind),
                ears.direct(p.pos, vel),
                hz,
                0.112,
                fire,
            );
        }
        if g.finished
            && !g
                .announcements
                .iter()
                .any(|n| new(n.age) && n.kind == Notice::Scored)
        {
            self.notice(Notice::Scored, g.winner == Some(local.team));
        }
    }
}

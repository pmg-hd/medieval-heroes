//! Offline capture direction. Drive the normal input and simulation paths once
//! per 60 Hz frame. Even frames are exported at 30 fps.

use super::*;
use std::f32::consts::FRAC_PI_2;

const SHOWCASE: u32 = 48 * 60;
const END: u32 = 60 * 60;
const RELEASE: u32 = 1720;
const REVIVAL: u32 = 2160;

fn ease(n: u32, start: u32, end: u32) -> f32 {
    let t = (n.saturating_sub(start) as f32 / (end - start) as f32).min(1.);
    t * t * (3. - 2. * t)
}

/// Cut to a duel at the river. Keep the clock and tracks
/// continuous. Stage the other squads away from the casting lane so they
/// cannot interrupt the combination or heal either participant.
fn duel(a: &mut App) {
    a.keys.clear();
    a.g.heroes[0].pos = vec2(-20., 0.);
    a.g.heroes[0].hp = 3.;
    for (i, h) in a.g.heroes.iter_mut().enumerate().skip(1) {
        let side = if h.team == 0 { -1. } else { 1. };
        h.pos = vec2(
            side * (34. + i as f32 % 5. * 2.),
            side * (24. + (i % 3) as f32 * 2.),
        );
        h.vel = Vec2::ZERO;
        h.stun = 8.;
    }
    let opponent = &mut a.g.heroes[10];
    opponent.pos = vec2(-4., 0.);
    opponent.yaw = -FRAC_PI_2;
    // The red flanking party is on the far bank. Their normal orders lead
    // them to the banner, where the blue defenders will try to intercept.
    for (slot, at) in [
        (11, vec2(-22., 22.)),
        (12, vec2(-20., 18.)),
        (13, vec2(-18., 24.)),
    ] {
        a.g.heroes[slot].pos = at;
        a.g.heroes[slot].stun = 13.6;
    }
    for h in &mut a.g.heroes[8..10] {
        h.stun = 17.5;
    }
    a.g.select(Some(10));
}

/// Four three-second takes. Stage the encounter and trigger each class
/// movement through the same input path as an interactive match.
fn mobility_take(a: &mut App, n: u32) {
    let scene = (n / 180) as usize;
    let frame = n % 180;
    if frame == 0 {
        a.s.class = [Class::Warrior, Class::Mage, Class::Mage, Class::Priest][scene];
        a.s.female = scene != 0;
        a.s.spec = if scene == 2 { Spec::Fire } else { Spec::Frost };
        a.start();
        a.g.step(8.6, Input::default());
        for h in &mut a.g.heroes[1..] {
            h.stun = 10.;
            h.vel = Vec2::ZERO;
        }
        a.g.heroes[0].pos = vec2(-16., -2.);
        a.g.heroes[10].pos = vec2(-3., -2.);
        a.g.heroes[1].pos = vec2(-8., 0.);
        a.g.heroes[1].hp -= 50.;
        a.g.select(Some(10));
    }
    a.cam.distance = 5.65 - 0.72 * ease(frame, 104, 176);
    a.cam.pitch = 0.18 + 0.08 * ease(frame, 75, 171);
    a.cam.yaw = 0.68 + 0.34 * ease(frame, 0, 79) + 0.55 * ease(frame, 94, 170);
    if frame == 62 {
        a.key(Key::LShift);
    }
    if frame == 116 {
        a.skill = Some(
            a.g.heroes[0].bindings()[if scene == 0 {
                1
            } else if scene == 3 {
                2
            } else {
                0
            }],
        );
    }
}
/// Stage a wounded flag runner and a single active priest. No healing,
/// targeting, movement or cooldowns are scripted for the escort.
pub fn escort(a: &mut App, n: u32) {
    if n == 0 {
        a.s.mode = Mode::Flags;
        a.s.class = Class::Warrior;
        a.s.spanish = true;
        a.s.female = false;
        a.start();
        a.g.step(8.6, Input::default());
        for (idx, h) in a.g.heroes.iter_mut().enumerate().skip(1) {
            if idx != 2 {
                h.stun = 15.;
            }
        }
        a.g.heroes[0].pos = a.g.flags[1].home;
        a.g.step(1. / 60., Input::default());
        a.g.heroes[0].pos = vec2(14., 0.);
        a.g.heroes[0].hp = 50.;
        a.g.heroes[2].pos = vec2(18., -2.6);
        a.g.select(Some(2));
        a.cam.yaw = FRAC_PI_2;
        a.cam.pitch = 0.17;
        a.cam.distance = 5.2;
    }
    if n == 100 {
        a.keys.insert(Key::S);
    }
    if n == 370 {
        a.keys.clear();
    }
    if n >= 480 {
        a.quit = true;
    }
    a.cam.distance = 4.3 + 2.4 * ease(n, 65, 180);
    a.cam.pitch = 0.12 + 0.19 * ease(n, 40, 180);
    a.cam.yaw = FRAC_PI_2 + 0.55 * (1. - ease(n, 0, 99)) - 0.55 * ease(n, 371, 478);
}

pub fn frame(a: &mut App, n: u32) {
    if (SHOWCASE..END).contains(&n) {
        mobility_take(a, n - SHOWCASE);
        return;
    }
    match n {
        0 => {
            a.s.mode = Mode::Flags;
            a.s.spanish = true;
            a.s.female = true;
            a.s.class = Class::Mage;
            a.s.spec = Spec::Fire;
        }
        // Load the map between output frames.
        119 => a.go(Page::Roster),
        246 => a.cam.zoom = true,
        288 => a.s.spec = Spec::Frost,
        354 => a.cam.zoom = false,
        420 => a.start(),
        720 | 1200 => {
            a.keys.insert(Key::W);
        }
        1036 => duel(a),
        1050 => a.skill = Some(0),
        1300 => a.keys.clear(),
        1310 => a.skill = Some(2),
        1390 => a.skill = Some(1),
        1460 => {
            a.keys.insert(Key::A);
            a.skill = Some(3);
        }
        1464 => a.keys.clear(),
        // Let the warrior counterattack a wounded mage. Defeat, the transition
        // to spirit form and the resurrection clock all belong to the game.
        1500 => a.g.heroes[10].stun = 0.,
        RELEASE => a.key(Key::Space),
        // Cut to the red approach. Run into the southern arcade and
        // round the dividing wall. The player must actually touch the flag.
        2240 => {
            a.g.heroes[0].pos = vec2(120., 8.);
            for (i, h) in a.g.heroes.iter_mut().enumerate().skip(1) {
                h.pos = vec2(18. + (i % 5) as f32, 20. + (i / 5) as f32);
                h.stun = 16.;
                h.vel = Vec2::ZERO;
            }
            a.keys.insert(Key::W);
        }
        2740 => a.keys.clear(),
        END.. => a.quit = true,
        _ => {}
    }

    match n {
        119..420 => {
            a.cam.turn = -1.34 + 1.82 * ease(n, 119, 259) - 0.97 * ease(n, 242, 396);
        }
        420..1036 => {
            let settle = ease(n, 420, 715);
            a.cam.yaw = FRAC_PI_2 + 0.64 * (1. - settle);
            a.cam.pitch = 0.43 - 0.20 * settle + 0.07 * ease(n, 747, 1010);
            a.cam.distance = 7.6 - 2.5 * settle + 0.85 * ease(n, 747, 1010);
        }
        1036..RELEASE if a.g.heroes[0].alive() => {
            let approach = ease(n, 1036, 1199);
            let nova = ease(n, 1240, 1340);
            let counter = ease(n, 1440, 1525);
            a.cam.yaw = FRAC_PI_2 + 0.54 * (1. - approach) - 0.30 * nova - 0.18 * counter;
            a.cam.pitch = 0.19 + 0.06 * approach + 0.22 * nova - 0.12 * counter;
            a.cam.distance = 3.7 + 0.8 * approach + 1.4 * nova + 0.65 * counter;
        }
        RELEASE..REVIVAL => {
            let drift = ease(n, RELEASE, 1930);
            let turn = ease(n, 1920, 2150);
            a.cam.yaw = 2.52 + 0.32 * drift + (FRAC_PI_2 - 2.84) * turn;
            a.cam.distance = 6. - 1.3 * drift + 1.85 * turn;
            a.cam.pitch = 0.27 - 0.10 * drift + 0.18 * turn;
        }
        REVIVAL..2240 => {
            a.cam.yaw = FRAC_PI_2;
            a.cam.distance = 6.55;
            a.cam.pitch = 0.35;
        }
        2240.. => {
            a.cam.yaw = FRAC_PI_2 * (1. + ease(n, 2635, 2685)) + 1.7 * ease(n, 2740, 2878);
            a.cam.distance = 5.8 - 1.6 * ease(n, 2470, 2660);
            a.cam.pitch = 0.099 + 0.15 * ease(n, 2480, 2650);
        }
        _ => {}
    }
}

/// Reproducible profile-to-rear motion study. The spectator camera orbits
/// independently of the running direction. All six actors use the same path.
pub fn motion_study(a: &mut App, n: u32) -> Option<(u32, u32)> {
    let hero = n / 211;
    let tick = n % 211;
    if hero >= 6 {
        a.quit = true;
        return None;
    }
    if tick == 0 {
        a.s.class = [Class::Mage, Class::Priest, Class::Warrior][hero as usize / 2];
        a.s.female = hero.is_multiple_of(2);
        a.s.mode = Mode::Flags;
        a.start();
        a.g.step(8.6, Input::default());
        let player = &mut a.g.heroes[0];
        player.pos = vec2(-23., -2.);
        player.stride = 0.;
        for h in &mut a.g.heroes[1..] {
            h.stun = 10.;
        }
        return None;
    }
    let t = tick - 1;
    let movement = if (18..188).contains(&t) {
        Vec2::X
    } else {
        Vec2::ZERO
    };
    a.g.step(
        1. / 60.,
        Input {
            movement,
            yaw: FRAC_PI_2,
            ..Default::default()
        },
    );
    a.tracks.update(1. / 60., &a.g, false);
    a.cam.pitch = 0.13;
    a.cam.distance = 3.5;
    a.cam.yaw = 0.08 + 1.7 * ease(t, 76, 178);
    Some((hero, t))
}

#[cfg(test)]
#[test]
fn showcase_reaches_each_impact_releases_revives_and_shows_flag_theft() {
    let mut a = App::new(Settings::default(), 4);
    let mut impacts = Vec::new();
    let mut theft = None;
    for n in 0..=END {
        frame(&mut a, n);
        if a.quit {
            assert_eq!(n, END);
            break;
        }
        a.update(1. / 60., &mut None);
        assert_eq!(a.g.mode, Mode::Flags);
        if a.page == Page::Match {
            let v = View::new(&a.cam, &a.g, &a.s, 16. / 9., false, a.time);
            assert!(v.eye.distance(v.focus) > 3.3, "Blocked camera at {n}");
            if (2440..2570).contains(&n) {
                let pos = a.g.heroes[0].pos;
                assert!(pos.x > 137. && pos.x < 156. && pos.y > 3.);
            }
            if (2760..SHOWCASE).contains(&n) {
                assert_eq!(
                    a.g.flags[1].carrier,
                    Some(0),
                    "at {n} {:?}",
                    a.g.heroes[0].pos
                );
            }
        }
        if n == 1380 {
            assert!(a.g.heroes[10].frozen > 0.);
        }
        if n == 1440 {
            assert_eq!(a.g.heroes[0].damage, 37 + 16 + 62);
        }
        if n == RELEASE - 1 {
            assert!(a.g.heroes[0].awaiting_release && a.g.heroes[0].fall.is_some());
        }
        if (RELEASE..REVIVAL - 1).contains(&n) {
            assert!(!a.g.heroes[0].alive() && !a.g.heroes[0].awaiting_release);
            assert_eq!(a.g.heroes[0].pos, GRAVEYARDS[0]);
        }
        if a.g
            .announcements
            .iter()
            .any(|e| e.kind == Notice::PickedUp && e.team == 0 && e.hero == Some(0))
        {
            theft.get_or_insert(n);
        }
        for fx in &a.g.effects {
            if fx.source == 0 && !impacts.contains(&fx.kind) {
                impacts.push(fx.kind);
            }
        }
    }
    for fx in [
        Fx::Frostbolt,
        Fx::Frost,
        Fx::IceLance,
        Fx::Blink,
        Fx::Respawn,
        Fx::Charge,
        Fx::FlameDash,
        Fx::Grace,
        Fx::Ember,
        Fx::Nova,
        Fx::Bash,
    ] {
        assert!(impacts.contains(&fx), "{impacts:?}");
    }
    assert!(a.quit && a.g.heroes[0].alive());
    assert!(a.g.heroes[0].pos.distance(GRAVEYARDS[0]) > 9.);
    assert!(
        theft.is_some_and(|n| (2635..SHOWCASE - 60).contains(&n)),
        "{theft:?}"
    );
}

#[test]
fn escort_take_shows_the_ai_ward_heal_and_follow_the_player() {
    let mut a = App::new(Settings::default(), 4);
    let mut ward = false;
    let mut heal = false;
    for n in 0..480 {
        escort(&mut a, n);
        a.update(1. / 60., &mut None);
        assert_eq!(a.g.flags[1].carrier, Some(0));
        for e in &a.g.effects {
            if e.source == 2 {
                ward |= e.kind == Fx::Ward;
                heal |= e.kind == Fx::Heal && e.amount > 0;
            }
        }
    }
    assert!(ward && heal);
    assert!(a.g.heroes[0].pos.x < -10.);
    assert!(a.g.heroes[2].pos.distance(a.g.heroes[0].pos) < 9.);
}

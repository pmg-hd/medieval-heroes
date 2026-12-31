use super::*;
use crate::Camera;
use glam::Vec2;

fn fixture() -> Game {
    let mut g = Game::new(Mode::Flags, Class::Mage, Difficulty::Normal, 33);
    g.countdown = 0.;
    g.time = 0.1;
    g.heroes[0].pos = Vec2::ZERO;
    g
}
fn pcm(m: &mut Mixer, s: &Settings) -> Vec<f32> {
    let mut data = vec![0.; 48000];
    for block in data.chunks_mut(800) {
        m.mix(block, s, true);
    }
    data
}

fn isolated() -> Settings {
    Settings {
        music: 0.,
        ambient: 0.,
        sfx: 0.,
        alerts: 1.,
        ..Default::default()
    }
}

#[test]
fn every_flag_event_is_centered_immediate_and_ignores_camera_distance_and_cover() {
    for kind in [
        Notice::PickedUp,
        Notice::Dropped,
        Notice::Returned,
        Notice::Scored,
    ] {
        for team in 0..2 {
            let mut reference = None;
            for (yaw, x) in [(0., -49.), (2.4, 54.)] {
                let mut g = fixture();
                g.heroes[0].pos = vec2(x, 0.);
                g.heroes[10].pos = vec2(-49., 0.);
                g.announcements.push(Announcement {
                    kind,
                    team,
                    age: 0.,
                    hero: Some(10),
                    base: None,
                });
                g.effects.push(Effect {
                    kind: Fx::Flag,
                    from: Vec2::ZERO,
                    to: g.heroes[10].pos,
                    source: 10,
                    team,
                    age: 0.,
                    duration: 1.,
                    amount: 0,
                });
                let mut m = Mixer::default();
                let c = Camera {
                    yaw,
                    ..Camera::default()
                };
                m.simulate(&g, &c, 0., 0.);
                assert!(m.world.is_empty() && m.loops.is_empty());
                let voices = m.ui.len();
                m.simulate(&g, &c, g.time, 0.);
                assert_eq!(m.ui.len(), voices);
                let data = pcm(&mut m, &isolated());
                assert!(data.chunks_exact(2).all(|p| p[0] == p[1]));
                assert!(data[..4800].iter().any(|x| x.abs() > 0.01), "{kind:?}");
                if let Some(prev) = reference {
                    assert!(data == prev);
                }
                reference = Some(data);
                let mut muted = Mixer::default();
                muted.simulate(&g, &c, 0., 0.);
                let s = Settings {
                    alerts: 0.,
                    sfx: 1.,
                    ..isolated()
                };
                assert!(pcm(&mut muted, &s).iter().all(|x| *x == 0.));
            }
        }
    }
}

#[test]
fn crowded_world_does_not_steal_the_flag_horn() {
    let mut g = fixture();
    g.heroes[10].pos = vec2(-12., 0.);
    for _ in 0..70 {
        g.effects.push(Effect {
            kind: Fx::Frostbolt,
            from: Vec2::ZERO,
            to: g.heroes[10].pos,
            source: 10,
            team: 1,
            age: 0.,
            duration: 1.,
            amount: -37,
        });
    }
    g.announcements.push(Announcement {
        kind: Notice::PickedUp,
        team: 1,
        age: 0.,
        hero: Some(10),
        base: None,
    });
    let mut m = Mixer::default();
    m.simulate(&g, &Camera::default(), 0., 0.);
    assert_eq!(m.world.len(), 48);
    assert_eq!(m.ui.len(), 1);
    let data = pcm(&mut m, &isolated());
    assert!(data.iter().any(|x| x.abs() > 0.1));
    let mut m = Mixer::default();
    m.simulate(
        &g,
        &Camera {
            yaw: 0.,
            ..Default::default()
        },
        0.,
        0.,
    );
    let data = pcm(
        &mut m,
        &Settings {
            alerts: 0.,
            sfx: 1.,
            ..isolated()
        },
    );
    assert!(data[..1500].iter().all(|x| *x == 0.));
    assert!(data.iter().all(|x| x.is_finite() && x.abs() <= 1.));
    assert!(data.chunks_exact(2).any(|p| p[1].abs() > p[0].abs() + 0.05));
}

#[test]
fn motion_distance_interaural_delay_and_trunk_occlusion_change_world_audio() {
    let mut g = fixture();
    let ears = Ears::new(&g, 0.);
    let right = ears.direct(-Vec2::X * 10., Vec2::X * 20.);
    let left = ears.direct(Vec2::X * 10., Vec2::X * 20.);
    assert!(right.pitch > 1. && left.pitch < 1.);
    assert!(right.level.y > right.level.x && right.delay.x > right.delay.y);
    assert_eq!(right.level.x, left.level.y);
    assert!((right.delay.y - 10. * RATE / 343.).abs() < 0.1);
    assert!(ears.direct(Vec2::Y * 28., Vec2::ZERO).strength() < left.strength());
    g.heroes[0].pos = vec2(-46., -21.);
    let blocked = Ears::new(&g, 0.).direct(vec2(-42., -21.), Vec2::ZERO);
    let clear = Ears::new(&g, 0.).direct(vec2(-50., -21.), Vec2::ZERO);
    assert!(blocked.strength() < clear.strength() * 0.5);
    assert!(blocked.cutoff.max_element() < clear.cutoff.max_element() * 0.5);
}

#[test]
fn ambient_channel_is_independent_and_water_follows_the_bank() {
    let mut g = fixture();
    assert_eq!(Ears::new(&g, 0.).bank(), Vec2::ONE);
    g.heroes[0].pos = Vec2::X * 40.;
    assert_eq!(Ears::new(&g, 0.).bank(), Vec2::ZERO);
    let s = Settings {
        alerts: 0.,
        ambient: 1.,
        ..isolated()
    };
    let audio = pcm(&mut Mixer::default(), &s);
    assert!(audio.iter().any(|x| x.abs() > 0.01));
    assert!(audio.chunks_exact(2).any(|p| p[0] != p[1]));
}

#[test]
fn concurrent_thefts_and_recoveries_supersede_only_the_affected_flag() {
    let mut g = fixture();
    let mut m = Mixer::default();
    let mut emit = |m: &mut Mixer, kind, team| {
        g.announcements.clear();
        g.announcements.push(Announcement {
            kind,
            team,
            hero: None,
            base: None,
            age: 0.,
        });
        m.simulate(&g, &Camera::default(), g.time - 0.017, 0.);
        g.time += 0.017;
    };
    emit(&mut m, Notice::PickedUp, 1);
    emit(&mut m, Notice::PickedUp, 0);
    assert!(m.ui.iter().all(|v| !v.fade));
    emit(&mut m, Notice::Dropped, 1);
    assert!(m.ui[0].fade && !m.ui[1].fade && !m.ui[2].fade);
    emit(&mut m, Notice::Returned, 0);
    assert!(m.ui[2].fade && !m.ui[1].fade && !m.ui[3].fade);
}

#[test]
fn idle_player_hears_live_bots_at_a_distance_and_without_music_or_ambient() {
    let mut g = Game::new(Mode::Flags, Class::Warrior, Difficulty::Normal, 81);
    g.step(COUNTDOWN_SECONDS, Input::default());
    let mut m = Mixer::default();
    let s = Settings {
        alerts: 0.,
        sfx: 1.,
        ..isolated()
    };
    let mut seconds = 0;
    let mut left = 0.;
    let mut right = 0.;
    let mut actual_hits = 0;
    let mut pcm = [0.; 800];
    // Allow the first assault to reach the distant home keep.
    for tick in 0..60 * 70 {
        let t = g.time;
        g.step(1. / 60., Input::default());
        m.simulate(&g, &Camera::default(), t, 0.);
        m.mix(&mut pcm, &s, true);
        if tick < 5 * 60 {
            continue;
        }
        for e in &g.effects {
            if e.age == 0. && e.amount < 0 && e.source != 0 && e.to.distance(g.heroes[0].pos) > 2.5
            {
                actual_hits += 1;
            }
        }
        for p in pcm.chunks_exact(2) {
            left += p[0] * p[0];
            right += p[1] * p[1];
        }
        if tick % 60 == 59 {
            if left > 0.025 && right > 0.025 {
                seconds += 1;
            }
            left = 0.;
            right = 0.;
        }
    }
    assert!(actual_hits > 5, "{actual_hits} remote hits");
    assert!(seconds > 5, "{seconds} seconds of audible battle");
}

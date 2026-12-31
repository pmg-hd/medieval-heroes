//! Exercise the rendered HUD with the same hit testing used by SDL input.
use super::*;
use crate::settings::Settings;
use egui::{Context, FullOutput, epaint::Shape};

fn frame(ctx: &Context, a: &mut App, pointer: Vec2) -> FullOutput {
    let view = View::new(&a.cam, &a.g, &a.s, 16. / 9., false, a.time);
    let out = ctx.run(Default::default(), |ctx| {
        paint(
            ctx,
            a,
            Some(&view),
            [TextureId::default(); 3],
            vec2(1280., 720.),
            pointer,
            false,
        );
    });
    a.click = false;
    out
}
fn verify_text(out: &FullOutput, limit: f32) {
    let mut labels = Vec::new();
    for shape in &out.shapes {
        let Shape::Text(text) = &shape.shape else {
            continue;
        };
        if text.pos.y > limit {
            continue;
        }
        let label = text.galley.text();
        if label.trim().is_empty() {
            continue;
        }
        let r = Rect::from_min_size(text.pos, text.galley.size()).shrink(1.5);
        for &(other, other_bounds) in &labels {
            assert!(
                !r.intersects(other_bounds),
                "{label:?} at {r:?} overlaps {other:?} at {other_bounds:?}"
            );
        }
        labels.push((label, r));
    }
    assert!(!labels.is_empty());
}

#[test]
fn release_button_only_handles_death_and_never_selects_a_target() {
    let ctx = Context::default();
    let _title = install(&ctx, image::RgbaImage::new(1, 1));
    let mut a = App::new(Settings::default(), 47);
    a.start();
    a.g.step(COUNTDOWN_SECONDS, Input::default());
    {
        let h = &mut a.g.heroes[0];
        h.hp = 0.;
        h.awaiting_release = true;
        h.death_age = 0.55;
        h.respawn = 6.;
    }
    let button = Vec2::new(640., 624.);
    a.click = true;
    frame(&ctx, &mut a, Vec2::new(430., 639.));
    assert!(!a.release && a.skill.is_none() && a.g.target.is_none());
    a.board = true;
    a.click = true;
    frame(&ctx, &mut a, button);
    assert!(!a.release);
    a.board = false;
    for spanish in [true, false] {
        a.s.spanish = spanish;
        a.click = true;
        let out = frame(&ctx, &mut a, button);
        verify_text(&out, 720.);
        assert!(a.release);
        a.release = false;
    }
    a.g.heroes[0].awaiting_release = false;
    a.click = true;
    frame(&ctx, &mut a, button);
    assert!(!a.release && a.g.target.is_none());
}

#[test]
fn concurrent_flag_alerts_and_timers_have_room_in_both_languages() {
    let ctx = Context::default();
    let _title = install(&ctx, image::RgbaImage::new(1, 1));
    let mut a = App::new(Settings::default(), 48);
    a.start();
    a.g.step(COUNTDOWN_SECONDS, Input::default());
    a.g.time = 10.;
    for spanish in [true, false] {
        a.s.spanish = spanish;
        for age in [0., 0.7, 3.3] {
            for kind in [
                Notice::PickedUp,
                Notice::Dropped,
                Notice::Returned,
                Notice::Scored,
            ] {
                a.g.announcements.clear();
                for team in 0..2 {
                    let i = if team == 1 { 11 } else { 8 };
                    let flag = &mut a.g.flags[1 - team];
                    flag.pos = a.g.heroes[i].pos;
                    flag.carrier = (kind == Notice::PickedUp).then_some(i);
                    flag.return_in = if kind == Notice::Dropped { 12. } else { 0. };
                    a.g.announcements.push(Announcement {
                        kind,
                        hero: Some(i),
                        team,
                        base: None,
                        age,
                    });
                }
                let out = frame(&ctx, &mut a, Vec2::ZERO);
                verify_text(&out, 195.);
            }
        }
    }
}

#[test]
fn ambience_and_alerts_change_independently_of_other_buses() {
    let ctx = Context::default();
    let _title = install(&ctx, image::RgbaImage::new(1, 1));
    let mut a = App::new(Settings::default(), 49);
    a.go(Page::Options);
    a.time += 1.;
    let before = a.s;
    a.left_down = true;
    a.click = true;
    frame(&ctx, &mut a, Vec2::new(896., 506.));
    assert_eq!(a.s.ambient, 0.);
    assert_eq!(a.s.alerts, before.alerts);
    // Crossing the neighboring track while held must not switch the bus.
    frame(&ctx, &mut a, Vec2::new(995., 552.));
    assert_eq!(a.s.ambient, 0.5);
    assert_eq!(a.s.alerts, before.alerts);
    a.left_down = false;
    a.click = true;
    frame(&ctx, &mut a, Vec2::new(1094., 552.));
    assert_eq!(a.s.alerts, 1.);
    assert_eq!(a.s.ambient, 0.5);
    assert_eq!(a.s.music, before.music);
    assert_eq!(a.s.sfx, before.sfx);
}

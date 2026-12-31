use super::*;
use egui::{Context, TextureId};

#[test]
fn mouse_selects_loadout_and_returns_to_title() {
    let mut a = App::new(Settings::default(), 123);
    let ctx = Context::default();
    let _ = ui::install(&ctx, image::RgbaImage::new(1, 1));
    let click = |a: &mut App, x: f32, y: f32| {
        let _ = ctx.run(Default::default(), |ctx| {
            a.click = true;
            a.opened = a.time - 1.;
            ui::paint(
                ctx,
                a,
                None,
                [TextureId::default(); 3],
                egui::vec2(1280., 720.),
                vec2(x, y),
                false,
            );
        });
        a.click = false;
    };
    click(&mut a, 298., 390.);
    assert_eq!(a.page, Page::Roster);
    click(&mut a, 303., 116.);
    click(&mut a, 476., 170.);
    assert_eq!(a.s.spec, Spec::Fire);
    click(&mut a, 322., 170.);
    assert_eq!(a.s.spec, Spec::Frost);
    click(&mut a, 468., 116.);
    click(&mut a, 477., 365.);
    click(&mut a, 442., 516.);
    click(&mut a, 121., 415.);
    click(&mut a, 455., 415.);
    click(&mut a, 499., 573.);
    click(&mut a, 302., 650.);
    assert_eq!(a.page, Page::Match);
    assert_eq!(a.g.mode, Mode::Bases);
    assert_eq!(a.g.heroes.len(), 30);
    assert_eq!(a.g.heroes[0].class, Class::Priest);
    assert_eq!(a.g.difficulty, Difficulty::Hard);
    assert!(!a.s.female);
    assert_eq!((a.s.skin, a.s.eyes), (0, 2));
    a.key(Key::Escape);
    assert_eq!(a.page, Page::Pause);
    click(&mut a, 300., 438.);
    assert_eq!(a.page, Page::Options);
    click(&mut a, 1151., 184.);
    assert!(!a.s.spanish);
    a.escape();
    assert_eq!(a.page, Page::Pause);
    click(&mut a, 300., 495.);
    assert_eq!(a.page, Page::Title);
}

#[test]
fn short_presses_and_movement_survive_fast_presentation() {
    let mut a = App::new(Settings::default(), 23);
    a.key(Key::Return);
    a.key(Key::Return);
    a.g.step(COUNTDOWN_SECONDS, Input::default());
    a.key(Key::Tab);
    assert_eq!(a.g.target, None);
    a.key(Key::_3);
    a.key(Key::LShift);
    a.keys.insert(Key::W);
    a.update(1. / 144., &mut None);
    a.held_slots.pop();
    let start = a.g.heroes[0].pos;
    for _ in 0..4 {
        a.update(1. / 144., &mut None);
    }
    assert!(a.g.heroes[0].cd[3] > 0.);
    assert!(a.g.heroes[0].pos.x > start.x);
    a.key(Key::Escape);
    let now = a.g.time;
    a.update(1., &mut None);
    assert_eq!(a.g.time, now);
}
#[test]
fn camera_is_clear_at_spawn_and_along_tree_trunks() {
    let settings = Settings::default();
    let cam = Camera::default();
    for mode in [Mode::Flags, Mode::Bases] {
        let mut g = Game::new(mode, Class::Mage, Difficulty::Normal, 10);
        let v = View::new(&cam, &g, &settings, 16. / 9., false, 0.);
        assert!(v.obstructs(scene::ground(mode, g.heroes[5].pos)));
        for &(x, z, r) in world::obstacles(mode) {
            g.heroes[0].pos = vec2(x + r + 0.38, z);
            let v = View::new(&cam, &g, &settings, 16. / 9., false, 0.);
            assert!(v.eye.x > x + r);
            assert!(v.clip.is_finite());
        }
    }
}

#[test]
fn settings_round_trip_and_default_when_extended() {
    let s: Settings = serde_json::from_str(r#"{"quality":1,"fg":true,"mode":"Bases"}"#).unwrap();
    assert!(s.fg && s.aa);
    assert_eq!(s.mode, Mode::Bases);
    assert_eq!(
        serde_json::from_str::<Settings>(&serde_json::to_string(&s).unwrap()).unwrap(),
        s
    );
}

#[test]
fn viewport_mouse_and_ability_locks_stay_aligned() {
    for (width, height) in [(1280., 960.), (1720., 720.), (2560., 720.)] {
        let ctx = Context::default();
        let _title = ui::install(&ctx, image::RgbaImage::new(1, 1));
        let mut app = App::new(Settings::default(), 42);
        let click = |app: &mut App, x: f32, y: f32| {
            let view = if app.page == Page::Match {
                Some(View::new(
                    &app.cam,
                    &app.g,
                    &app.s,
                    width / height,
                    false,
                    app.time,
                ))
            } else {
                None
            };
            let _ = ctx.run(Default::default(), |ctx| {
                app.click = true;
                app.opened = app.time - 1.;
                ui::paint(
                    ctx,
                    app,
                    view.as_ref(),
                    [TextureId::default(); 3],
                    egui::vec2(width, height),
                    vec2(width / 2. - 640. + x, height / 2. - 360. + y),
                    false,
                );
            });
            app.click = false;
        };
        let roster_x = 0.45 * (1280. - width) * 0.5;
        app.go(Page::Roster);
        click(&mut app, 303. + roster_x, 116.);
        click(&mut app, 479. + roster_x, 170.);
        click(&mut app, 303. + roster_x, 645.);
        assert_eq!(app.page, Page::Match);
        assert_eq!(app.g.heroes[0].spec, Spec::Fire);
        let bar_y = height * 0.5 + 360. - 81.;
        click(&mut app, 430., bar_y);
        assert_eq!(app.skill, None);
        app.g.step(COUNTDOWN_SECONDS, Input::default());
        click(&mut app, 430., bar_y);
        assert_eq!(app.skill, Some(4));
        click(&mut app, 642., bar_y);
        assert_eq!(app.skill, Some(0));
        click(&mut app, 851., bar_y);
        assert!(app.dash);
        app.go(Page::Options);
        click(&mut app, 450., 230.);
        // Standard, wide, ultrawide and super ultrawide are grouped by ratio.
        click(&mut app, 780., 344.);
        assert_eq!(RESOLUTIONS[app.s.resolution], (3440, 1440));
    }
}

#[test]
fn menu_text_fits_the_safe_area_in_both_languages() {
    use egui::epaint::Shape;
    let ctx = Context::default();
    let _title = ui::install(&ctx, image::RgbaImage::new(1, 1));
    let size = egui::vec2(1280., 720.);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    for spanish in [false, true] {
        let mut app = App::new(
            Settings {
                spanish,
                mode: Mode::Bases,
                ..Settings::default()
            },
            23,
        );
        for (page, class) in [
            (Page::Roster, Class::Mage),
            (Page::Roster, Class::Priest),
            (Page::Roster, Class::Warrior),
            (Page::Options, Class::Mage),
            (Page::Guide, Class::Mage),
            (Page::Pause, Class::Mage),
            (Page::Results, Class::Mage),
            (Page::Match, Class::Mage),
        ] {
            app.go(page);
            app.s.class = class;
            app.time += 1.;
            let view = if page == Page::Match {
                Some(View::new(
                    &app.cam,
                    &app.g,
                    &app.s,
                    16. / 9.,
                    false,
                    app.time,
                ))
            } else {
                None
            };
            let out = ctx.run(Default::default(), |ctx| {
                ui::paint(
                    ctx,
                    &mut app,
                    view.as_ref(),
                    [TextureId::default(); 3],
                    size,
                    Vec2::ZERO,
                    false,
                );
            });
            let mut bounds = Vec::new();
            for shape in &out.shapes {
                let Shape::Text(text) = &shape.shape else {
                    continue;
                };
                let label = text.galley.text();
                if label.trim().is_empty() {
                    continue;
                }
                let r = egui::Rect::from_min_size(text.pos, text.galley.size()).shrink(2.);
                assert!(screen.contains_rect(r), "{page:?}: {label:?} at {r:?}");
                for &(other, other_bounds) in &bounds {
                    assert!(
                        !r.intersects(other_bounds),
                        "{page:?}: {label:?} overlaps {other:?}"
                    );
                }
                bounds.push((label, r));
            }
            assert!(!bounds.is_empty());
        }
    }
}

#[test]
fn desktop_sizes_keep_existing_indices_and_oversize_windows_preserve_aspect() {
    assert_eq!(RESOLUTIONS[1], (1280, 720));
    assert_eq!(RESOLUTIONS[5], (3840, 2160));
    assert!(RESOLUTIONS.contains(&(3440, 1440)));
    assert!(RESOLUTIONS.contains(&(5120, 1440)));
    for request in RESOLUTIONS {
        for desktop in [(1366, 712), (1920, 1024), (3440, 1382), (5120, 1420)] {
            let (w, h) = fit(request, desktop);
            assert!(w <= desktop.0 && h <= desktop.1 && w <= request.0 && h <= request.1);
            assert!(((w * request.1) as i64 - (h * request.0) as i64).abs() <= request.0 as i64);
        }
    }
}

#[test]
fn intro_eats_taps_and_input_interrupts_the_cast_at_high_refresh() {
    let mut a = App::new(Settings::default(), 5);
    a.start();
    a.key(Key::Space);
    a.skill = Some(2);
    a.update(1. / 240., &mut None);
    assert_eq!(a.cam.jump, 0.);
    assert!(a.skill.is_none());
    a.g.step(5., Input::default());
    assert!(a.g.heroes[0].cast_bar.is_none());
    a.g.heroes[0].pos = vec2(-20., 0.);
    a.g.heroes[10].pos = vec2(-4., 0.);
    a.g.heroes[10].stun = 4.;
    a.g.select(Some(10));
    a.skill = Some(0);
    for _ in 0..80 {
        a.update(1. / 240., &mut None);
    }
    assert!(a.g.heroes[0].cast_bar.is_some());
    a.key(Key::Space);
    for _ in 0..6 {
        a.update(1. / 240., &mut None);
    }
    assert_eq!(a.g.error, Some(Fail::Interrupted));
    assert!(a.g.heroes[0].cast_bar.is_none());
    assert_eq!(a.g.heroes[0].cd[0], 0.);
    assert!(!a.g.projectiles.iter().any(|p| p.source == 0));
}

#[test]
fn number_keys_follow_the_same_layout_as_the_hud() {
    for (class, spec, want) in [
        (Class::Mage, Spec::Frost, [1, 4, 0, 2, 3]),
        (Class::Mage, Spec::Fire, [4, 1, 0, 2, 3]),
        (Class::Priest, Spec::Frost, [0, 1, 2, 3, 4]),
        (Class::Warrior, Spec::Frost, [0, 4, 2, 3, 1]),
    ] {
        let mut a = App::new(
            Settings {
                class,
                spec,
                ..Default::default()
            },
            5,
        );
        a.start();
        assert_eq!(a.g.heroes[0].bindings(), want);
        for (index, key) in [Key::_1, Key::_2, Key::_3, Key::_4].into_iter().enumerate() {
            a.key(key);
            assert_eq!(a.skill, Some(want[index]));
        }
        a.key(Key::RShift);
        assert!(a.dash);
    }
}

#[test]
fn tab_filters_by_camera_cover_team_and_usable_range() {
    let mut a = App::new(Settings::default(), 23);
    a.s.class = Class::Priest;
    a.s.mode = Mode::Flags;
    a.start();
    a.g.heroes[0].pos = vec2(-100., 0.);
    a.g.heroes[10].pos = vec2(-109., 0.);
    a.g.heroes[11].pos = vec2(-79., 0.);
    a.g.heroes[12].pos = vec2(-92., 2.);
    a.g.heroes[13].pos = vec2(-86., -3.);
    a.g.heroes[14].pos = vec2(-100., 18.);
    a.g.heroes[1].pos = vec2(-79., 0.);
    a.g.heroes[2].pos = vec2(-77., 0.);
    a.key(Key::Tab);
    let first = a.g.target;
    assert!(matches!(first, Some(12 | 13)));
    a.key(Key::Tab);
    assert!(matches!(a.g.target, Some(12 | 13)) && a.g.target != first);
    a.key(Key::Tab);
    assert_eq!(a.g.target, first);
    a.keys.insert(Key::RCtrl);
    a.key(Key::Tab);
    assert_eq!(a.g.target, Some(1));
    a.keys.clear();
    a.cam.yaw = -std::f32::consts::FRAC_PI_2;
    a.key(Key::Tab);
    assert_eq!(a.g.target, Some(10));
    a.cam.yaw = std::f32::consts::FRAC_PI_2;
    for h in &mut a.g.heroes[10..] {
        h.pos = Vec2::ZERO;
    }
    a.g.heroes[0].pos = vec2(133., 0.);
    a.g.heroes[10].pos = vec2(145., 5.);
    a.key(Key::Tab);
    assert_eq!(a.g.target, None);
    a.g.heroes[0].class = Class::Warrior;
    a.g.heroes[10].pos = vec2(127.5, 0.);
    a.cam.yaw = -std::f32::consts::FRAC_PI_2;
    a.key(Key::Tab);
    assert_eq!(a.g.target, None);
    a.g.heroes[10].pos = vec2(126., 0.);
    a.key(Key::Tab);
    assert_eq!(a.g.target, Some(10));
    a.keys.insert(Key::LCtrl);
    a.key(Key::Tab);
    assert_eq!(a.g.target, Some(10));
}

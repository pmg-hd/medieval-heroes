use super::*;

/// Keep all normal rules active while preventing tactical orders in unit tests.
fn quiet_match(mode: Mode, class: Class) -> Game {
    let mut game = Game::new(mode, class, Difficulty::Normal, 42);
    for hero in game.heroes.iter_mut().skip(1) {
        hero.brain = ai::Brain::new(10_000.0);
    }
    game.step(COUNTDOWN_SECONDS, Input::default());
    game
}

#[test]
fn pre_match_locks_everyone_and_preserves_the_entire_clock() {
    let mut g = Game::new(Mode::Flags, Class::Warrior, Difficulty::Normal, 11);
    let roster = g.heroes.clone();
    let actions = Input {
        movement: Vec2::X,
        skill: Some(2),
        jump: true,
        mobility: true,
        ..Default::default()
    };
    g.step(4.0, actions);
    assert!((g.countdown - 1.0).abs() < 0.001);
    g.step(1.0, actions);
    assert_eq!(g.countdown, 0.0);
    assert_eq!(g.remaining, g.mode.seconds());
    assert_eq!(g.time, 0.0);
    for (before, now) in roster.iter().zip(&g.heroes) {
        assert_eq!(before.pos, now.pos);
        assert_eq!(now.cd, [0.0; 5]);
        assert!(now.cast_bar.is_none());
    }
    g.step(DT, Input::default());
    assert!(g.effects.is_empty());
    assert_eq!(g.heroes[0].pos, roster[0].pos);
    g.step(
        0.5,
        Input {
            movement: Vec2::X,
            ..Default::default()
        },
    );
    assert!(g.heroes[0].pos.x > roster[0].pos.x + 2.9);
}

#[test]
fn teams_are_full_and_difficulty_changes_enemy_skill_only() {
    for (mode, count) in [(Mode::Flags, 10), (Mode::Bases, 15)] {
        let easy = Game::new(mode, Class::Mage, Difficulty::Easy, 0);
        let hard = Game::new(mode, Class::Mage, Difficulty::Hard, 0);
        assert_eq!(easy.heroes.len(), count * 2);
        assert_eq!(easy.heroes[0].class, Class::Mage);
        assert_ne!(easy.heroes[1].skill, easy.heroes[2].skill);
        for (i, (a, b)) in easy.heroes.iter().zip(&hard.heroes).enumerate() {
            assert_eq!(a.team, i / count);
            assert_eq!(a.pos, b.pos);
            if a.team == 0 {
                assert_eq!(a.skill, b.skill);
            } else {
                assert!(a.skill < b.skill);
            }
        }
    }
}

#[test]
fn target_cycle_starts_at_closest_and_wraps_without_dead_or_friendly_units() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 2.0;
    g.heroes[11].pos = Vec2::X;
    for i in 12..20 {
        g.heroes[i].hp = 0.0;
    }
    g.select(Some(1));
    for expected in [11, 10, 11] {
        g.cycle_target();
        assert_eq!(g.target, Some(expected));
    }
    g.select(Some(12));
    assert_eq!(g.target, None);
    g.select(Some(99));
    assert_eq!(g.target, None);
    g.select(Some(11));
    g.damage(0, 11, 1000.0);
    assert_eq!(g.target, None);
}

#[test]
fn invalid_casts_leave_resources_intact_and_held_attacks_repeat() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = Vec2::ZERO;
    assert_eq!(
        g.use_skill(0, 5, None, Vec2::ZERO),
        Err(Fail::InvalidTarget)
    );
    assert_eq!(g.use_skill(0, 0, None, Vec2::ZERO), Err(Fail::OutOfRange));
    assert_eq!(g.heroes[0].cd, [0.0; 5]);
    g.heroes[10].pos = Vec2::X * 3.0;
    g.select(None);
    let attack = Input {
        skill: Some(0),
        ..Default::default()
    };
    g.step(DT / 2.0, attack);
    assert_eq!(g.time, 0.0);
    g.step(DT / 2.0, Input::default());
    assert_eq!(g.target, Some(10));
    assert_eq!(g.heroes[0].damage, 0);
    assert_eq!(g.heroes[0].cast_bar.unwrap().slot, 0);
    g.step(0.3, attack);
    assert_eq!(g.heroes[0].damage, 32);
    assert_eq!(g.use_skill(0, 0, None, Vec2::ZERO), Err(Fail::OnCooldown));
    g.step(0.85, attack);
    assert_eq!(g.heroes[0].damage, 64);
    assert_eq!(g.error, None);
}

#[test]
fn a_released_key_cannot_cast_when_a_target_enters_range_later() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 4.0;
    g.step(
        DT,
        Input {
            skill: Some(0),
            ..Default::default()
        },
    );
    assert_eq!(g.error, Some(Fail::OutOfRange));
    g.heroes[10].pos = Vec2::X * 2.0;
    g.step(DT, Input::default());
    assert_eq!(g.heroes[0].damage, 0);
    assert_eq!(g.heroes[0].cd[0], 0.0);
}

#[test]
fn charge_stuns_and_whirl_hits_only_nearby_enemies() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 13.0;
    g.heroes[11].pos = Vec2::X * 15.0;
    g.heroes[12].pos = Vec2::X * 19.0;
    g.heroes[1].pos = Vec2::X * 12.0;
    g.use_skill(0, 1, Some(10), Vec2::ZERO).unwrap();
    assert_eq!(g.heroes[0].pos, Vec2::ZERO);
    g.step(0.3, Input::default());
    assert!(g.heroes[0].rushing());
    assert_eq!(g.heroes[0].damage, 0);
    g.step(0.4, Input::default());
    assert!(g.heroes[0].pos.distance(g.heroes[10].pos) <= 1.5);
    assert!(g.heroes[10].stun > 0.0);
    g.step(0.6, Input::default());
    g.use_skill(0, 2, None, Vec2::ZERO).unwrap();
    g.step(0.4, Input::default());
    assert_eq!(g.heroes[0].damage, 24 + 38 * 2);
    assert_eq!(g.heroes[1].hp, g.heroes[1].max_hp);
    assert_eq!(g.heroes[12].hp, g.heroes[12].max_hp);
    g.step(0.6, Input::default());
    g.use_skill(0, 3, None, Vec2::ZERO).unwrap();
    assert_eq!(g.heroes[0].shield, 4.0);
}

#[test]
fn fire_pulses_in_place_and_stops_after_four_seconds() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].spec = Spec::Fire;
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 12.0;
    g.heroes[11].pos = Vec2::X * 13.0;
    g.use_skill(0, 1, Some(10), Vec2::ZERO).unwrap();
    assert!(!g.burning(10));
    g.step(0.5, Input::default());
    assert!(g.burning(10));
    g.heroes[11].pos += Vec2::X * 8.0;
    g.step(5.0, Input::default());
    assert_eq!(g.heroes[10].max_hp - g.heroes[10].hp, 24.0 + 4.0 * 7.0);
    assert_eq!(g.heroes[11].max_hp - g.heroes[11].hp, 24.0);
    assert!(g.effects.is_empty());
    g.heroes[10].pos = Vec2::X * 6.0;
    g.use_skill(0, 2, None, Vec2::ZERO).unwrap();
    g.step(0.6, Input::default());
    assert!((g.heroes[10].pos.x - 9.5).abs() < 0.01);
    assert_eq!(g.heroes[11].pos.x, 21.0);
}

#[test]
fn priest_can_heal_ward_and_damage_without_losing_the_friendly_selection() {
    let mut g = quiet_match(Mode::Flags, Class::Priest);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[1].pos = Vec2::X * 4.0;
    g.heroes[1].hp -= 65.0;
    g.heroes[1].last_combat = g.time;
    g.heroes[10].pos = Vec2::X * 5.0;
    g.select(Some(1));
    for slot in [1, 3, 0, 2] {
        g.use_skill(0, slot, g.target, Vec2::ZERO).unwrap();
        g.step(1.1, Input::default());
        assert_eq!(g.target, Some(1));
    }
    assert!(g.heroes[1].shield > 0.0);
    assert_eq!(g.heroes[1].hp, g.heroes[1].max_hp);
    assert_eq!(g.heroes[0].healing, 65);
    assert_eq!(g.heroes[0].damage, 21 + 17);
}

#[test]
fn blink_dash_and_movement_respect_map_boundaries_and_colliders() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    let (x, z, r) = obstacles(g.mode)[0];
    g.heroes[0].pos = Vec2::new(x - 3.0, z);
    g.use_skill(0, 3, None, Vec2::X).unwrap();
    g.step(0.35, Input::default());
    assert!(g.heroes[0].pos.x <= x - (r + RADIUS) + 0.0001);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[0].slow = 1.0;
    g.heroes[0].cd[3] = 0.;
    g.heroes[0].gcd = 0.;
    g.use_skill(0, 3, None, Vec2::X).unwrap();
    assert_eq!(g.heroes[0].slow, 0.0);
    assert!(g.damage(10, 0, 20.) > 0);
    g.step(0.4, Input::default());
    assert!(g.heroes[0].pos.x > 3.0);
    let limit = crate::world::bounds(g.mode);
    g.heroes[0].pos = limit - Vec2::ONE;
    g.step(
        1.0,
        Input {
            movement: Vec2::ONE,
            ..Default::default()
        },
    );
    assert!(g.heroes[0].pos.abs_diff_eq(limit, 0.0001));
}

#[test]
fn dropped_flag_requires_recovery_before_scoring_and_awards_assists() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = g.flags[1].home;
    g.heroes[10].pos = g.flags[0].home;
    g.update_objectives();
    assert_eq!(g.flags.map(|f| f.carrier), [Some(10), Some(0)]);
    g.heroes[0].pos = g.flags[0].home;
    g.heroes[10].pos = Vec2::ZERO;
    g.update_objectives();
    assert_eq!(g.score, [0, 0]);
    g.damage(1, 10, 10.0);
    g.damage(2, 10, 1000.0);
    assert_eq!(g.heroes[10].pos, GRAVEYARDS[1]);
    assert_eq!(g.flags[0].pos, Vec2::ZERO);
    assert_eq!(g.heroes[1].assists, 1);
    assert_eq!(g.heroes[2].kills, 1);
    assert_eq!(g.flags[0].return_in, 12.0);
    assert_eq!(g.announcements.last().unwrap().kind, Notice::Dropped);
    g.update_objectives();
    assert_eq!(g.score, [0, 0]);
    g.heroes[1].pos = Vec2::ZERO;
    g.update_objectives();
    assert_eq!(g.score, [1, 0]);
    assert!(g.flags.iter().all(Flag::at_home));
    assert_eq!(g.heroes[0].objectives, 1);
    assert_eq!(g.heroes[1].objectives, 1);
    assert_eq!(g.announcements.last().unwrap().kind, Notice::Scored);
    g.step(12.0, Input::default());
    assert!(g.heroes[10].alive());
    // A bot can start moving on its first tick back in play.
    assert!(g.heroes[10].pos.distance(GRAVEYARDS[1]) <= 6.0 * DT);
}

#[test]
fn abandoned_flag_and_fallen_player_return_on_separate_timers() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.step(6.0, Input::default());
    g.heroes[0].pos = g.flags[1].home;
    g.update_objectives();
    g.heroes[0].pos = Vec2::ZERO;
    g.damage(10, 0, 1000.0);
    assert!(g.release_spirit());
    g.step(6.0, Input::default());
    assert!(g.heroes[0].alive());
    assert!(!g.flags[1].at_home());
    g.step(6.0, Input::default());
    assert!(g.flags[1].at_home());
    let event = g.announcements.last().unwrap();
    assert_eq!(
        (event.kind, event.hero, event.team),
        (Notice::Returned, None, 1)
    );
}

#[test]
fn missing_a_wave_does_not_relocate_the_player_or_keep_the_flag() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    assert!(!g.release_spirit());
    g.heroes[0].pos = g.flags[1].home;
    g.update_objectives();
    let origin = Vec2::new(-5., 0.);
    g.heroes[0].pos = origin;
    g.damage(10, 0, 1000.);
    assert_eq!(g.flags[1].carrier, None);
    assert_eq!(g.flags[1].pos, origin);
    g.step(
        15.,
        Input {
            movement: Vec2::X,
            skill: Some(2),
            mobility: true,
            ..Input::default()
        },
    );
    let h = &g.heroes[0];
    assert_eq!(h.pos, origin);
    assert!(!h.alive() && h.awaiting_release && h.fall.is_some() && h.respawn == 0.);
    assert!(g.flags[1].at_home());
    assert!(g.release_spirit());
    assert!(!g.release_spirit());
    g.step(DT, Input::default());
    let h = &g.heroes[0];
    assert!(h.alive() && !h.awaiting_release && h.fall.is_none());
    assert_eq!(h.pos, GRAVEYARDS[0]);
    assert!(!g.release_spirit());
}

#[test]
fn contest_freezes_control_and_a_takeover_must_first_neutralize() {
    let mut g = quiet_match(Mode::Bases, Class::Priest);
    g.heroes[0].pos = Vec2::ZERO;
    g.step(5.0, Input::default());
    assert_eq!(g.bases[2].owner, Some(0));
    assert_eq!(g.score[0], 2);
    g.heroes[15].pos = Vec2::ZERO;
    g.step(5.0, Input::default());
    assert!(g.bases[2].contested);
    assert_eq!(g.bases[2].progress, -1.0);
    g.heroes[0].pos = Vec2::X * 10.0;
    g.step(5.0, Input::default());
    assert_eq!(g.bases[2].owner, None);
    let event = g.announcements.last().unwrap();
    assert_eq!(
        (event.kind, event.base, event.team),
        (Notice::Neutralized, Some(2), 1)
    );
    g.step(5.0, Input::default());
    assert_eq!(g.bases[2].owner, Some(1));
    assert_eq!(g.heroes[15].objectives, 1);
    assert_eq!(g.score[1], 2);
}

#[test]
fn timeout_tiebreak_and_match_end_are_final() {
    for (score, winner) in [([1, 1], None), ([1, 2], Some(1)), ([2, 0], Some(0))] {
        let mut g = quiet_match(Mode::Flags, Class::Priest);
        g.tick = g.mode.seconds() as u32 * TICK_RATE - 1;
        g.score = score;
        g.step(2.0, Input::default());
        assert!(g.finished);
        assert_eq!(g.winner, winner);
        assert_eq!(g.remaining, 0.0);
        let start = g.heroes[0].pos;
        g.step(
            1.0,
            Input {
                movement: Vec2::Y,
                ..Default::default()
            },
        );
        assert_eq!(g.heroes[0].pos, start);
    }
}

#[test]
fn rendering_cadence_does_not_change_simulation_or_trap_bots_behind_idle_player() {
    let mut g = Game::new(Mode::Flags, Class::Mage, Difficulty::Normal, 2);
    let mut reference = g.clone();
    g.step(5.0 + COUNTDOWN_SECONDS, Input::default());
    assert!(g.heroes[5].pos.x > -114.0);
    g.step(55.0, Input::default());
    for _ in 0..7800 {
        reference.step(1.0 / 120.0, Input::default());
    }
    assert_eq!(g.tick, reference.tick);
    assert_eq!(g.score, reference.score);
    for (a, b) in g.heroes.iter().zip(&reference.heroes) {
        assert_eq!((a.pos, a.hp, a.damage), (b.pos, b.hp, b.damage));
    }
}

#[test]
fn autonomous_teams_complete_both_objectives_in_live_matches() {
    for mode in [Mode::Flags, Mode::Bases] {
        let mut score_wins = 0;
        for (seed, difficulty) in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard]
            .into_iter()
            .enumerate()
        {
            let mut g = Game::new(mode, Class::Warrior, difficulty, seed as u64);
            g.step(g.mode.seconds() + COUNTDOWN_SECONDS, Input::default());
            assert!(g.finished);
            assert!(g.score.into_iter().all(|s| s <= mode.goal()));
            if g.score.contains(&mode.goal()) {
                score_wins += 1;
                assert!(g.time <= g.mode.seconds());
            }
            assert!(g.heroes.iter().any(|h| h.healing > 0));
            assert!(g.heroes.iter().any(|h| h.assists > 0));
            assert!(g.heroes.iter().all(|h| {
                h.pos.is_finite()
                    && h.pos
                        .abs()
                        .cmple(if mode == Mode::Flags {
                            Vec2::new(169., 78.)
                        } else {
                            LIMIT
                        })
                        .all()
                    && (0.0..=h.max_hp).contains(&h.hp)
            }));
        }
        assert!(score_wins >= 2, "{mode:?} stalled too frequently");
    }
}

/// A simple test driver, intentionally limited to public game state and the same
/// input interface as a player. It retargets every 200 ms and prioritizes goals.
fn scripted_turn(g: &mut Game) {
    g.release_spirit();
    g.select(None);
    g.cycle_target();
    let h = &g.heroes[0];
    let gap = g
        .target
        .map(|j| h.pos.distance(g.heroes[j].pos))
        .unwrap_or(f32::INFINITY);
    let carrying = g.flags[1].carrier == Some(0);
    let focus = match g.mode {
        Mode::Flags if carrying => g.flags[0].home,
        Mode::Flags if h.class == Class::Priest => g.support_destination(0),
        Mode::Flags if g.flags[0].carrier.is_some() => g.flags[0].pos,
        Mode::Flags => g.flags[1].pos,
        Mode::Bases => g
            .bases
            .iter()
            .filter(|b| b.owner != Some(0) || b.contested)
            .min_by(|a, b| a.pos.distance(h.pos).total_cmp(&b.pos.distance(h.pos)))
            .map(|b| b.pos)
            .unwrap_or_default(),
    };
    let focus = crate::world::keep::waypoint(g.mode, h.pos, focus, 0);
    let mut movement = (focus - h.pos).normalize_or_zero();
    let ranges = h.ranges();
    let patient = if h.class == Class::Priest {
        g.heroes
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.alive()
                    && a.team == 0
                    && a.hp < a.max_hp * 0.78
                    && a.pos.distance(h.pos) <= 22.
                    && g.line_of_sight(h.pos, a.pos)
            })
            .min_by(|(i, a), (j, b)| {
                let rank = |idx: usize, h: &Hero| {
                    h.hp / h.max_hp
                        - if g.flags[1].carrier == Some(idx) {
                            1.
                        } else {
                            0.
                        }
                };
                rank(*i, a).total_cmp(&rank(*j, b))
            })
            .map(|(i, _)| i)
    } else {
        None
    };
    // The input script has no access to the bot triage routine. Shield the
    // runner when exposed, close a gap before attacking and budget for Heal.
    let support = h.class == Class::Priest && g.mode == Mode::Flags;
    let runner = g.flags[1].carrier.filter(|_| support);
    let guard = runner.filter(|&j| {
        let ally = &g.heroes[j];
        ally.shield <= 0.
            && (gap < 22. || ally.hp < ally.max_hp * 0.8)
            && h.pos.distance(ally.pos) <= ranges[3]
            && g.line_of_sight(h.pos, ally.pos)
    });
    let ward = guard.or(patient);
    let regroup = support && h.pos.distance(focus) > 10.;
    let secondary = match h.class {
        Class::Warrior => gap >= CHARGE_MIN && gap < ranges[1] && !carrying,
        Class::Mage => gap < ranges[1],
        Class::Priest => patient.is_some() && h.mana >= 20.,
    };
    let skill = if h.gcd > 0.0 || h.cast_bar.is_some() {
        None
    } else if h.cd[3] == 0.0
        && (!support || h.mana >= h.mana_cost(3))
        && (guard.is_some() || h.hp < h.max_hp * 0.55 || h.class == Class::Mage && carrying)
    {
        Some(3)
    } else if h.class == Class::Priest
        && (carrying || (regroup && h.mana >= 32. && (runner.is_none() || patient != runner)))
        && h.cd[4] == 0.
        && h.mana >= 12.
        || h.class == Class::Mage
            && h.cd[4] == 0.
            && gap < ranges[4]
            && g.target.is_some_and(|j| match h.spec {
                Spec::Fire => g.burning(j) || carrying || h.cd[1] > 0.,
                Spec::Frost => {
                    g.heroes[j].cast_bar.is_some()
                        || (gap > 8. && h.cd[1] == 0. && g.heroes[j].slow == 0.)
                }
            })
    {
        Some(4)
    } else if carrying {
        None
    } else if h.class == Class::Mage && h.spec == Spec::Frost && gap < ranges[2] && h.cd[2] == 0.0 {
        Some(2)
    } else if h.cd[1] == 0.0 && secondary {
        Some(1)
    } else if h.cd[2] == 0.0 && gap < ranges[2] && (!support || !regroup && h.mana >= 48.) {
        Some(2)
    } else if !regroup
        && gap < ranges[0]
        && h.cd[0] == 0.0
        && (!h.stationary(0) || !carrying && (gap < 15.0 || h.pos.distance(focus) < BASE_RADIUS))
    {
        Some(0)
    } else {
        None
    };
    if h.class == Class::Priest && matches!(skill, Some(1 | 3)) {
        g.target = if skill == Some(3) { ward } else { patient };
    }
    if h.cast_bar.is_some_and(|cast| h.stationary(cast.slot))
        || skill.is_some_and(|s| h.stationary(s))
    {
        movement = Vec2::ZERO;
    }
    g.step(
        0.2,
        Input {
            movement,
            yaw: movement.x.atan2(movement.y),
            skill,
            mobility: false,
            jump: false,
        },
    );
}

#[test]
#[ignore = "Full 1440-match balance sweep. Run explicitly when tuning combat or encounters."]
fn scripted_balance_trials() {
    std::thread::scope(|scope| {
        for mode in [Mode::Flags, Mode::Bases] {
            for (class, spec) in [
                (Class::Warrior, Spec::Frost),
                (Class::Mage, Spec::Frost),
                (Class::Mage, Spec::Fire),
                (Class::Priest, Spec::Frost),
            ] {
                scope.spawn(move ||{ for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
                let (mut wins, mut draws, mut timeouts, mut duration) = (0, 0, 0, 0.0);
                let mut active = 0.;
                let mut allies = 0;
                let mut low = 0.;
                let mut heals = 0;
                let mut deaths = 0;
                let seeds = 60;
                for seed in 0..seeds {
                    let mut g = Game::new_with_spec(mode, class, difficulty, seed, spec);
                    g.step(COUNTDOWN_SECONDS, Input::default());
                    for _ in 0..=(g.mode.seconds()*5.) as u32 {
                        if g.finished {
                            break;
                        }
                        active += g.heroes[1..]
                            .iter()
                            .filter(|h| h.alive() && h.class == Class::Priest)
                            .count() as f32
                            * 0.2;
                        scripted_turn(&mut g);
                    }
                    assert!(g.finished);
                    assert!(
                        g.heroes[0].damage > 0
                            || g.heroes[0].objectives > 0
                            || g.heroes[0].ally_healing > 0
                    );
                    wins += u32::from(g.winner == Some(0));
                    draws += u32::from(g.winner.is_none());
                    timeouts += u32::from(!g.score.contains(&mode.goal()));
                    duration += g.time;
                    allies += g.heroes[1..].iter().map(|h| h.ally_healing).sum::<u32>();
                    low += g.heroes[1..]
                        .iter()
                        .map(|h| h.low_mana_seconds)
                        .sum::<f32>();
                    heals += g.heroes[1..]
                        .iter()
                        .filter(|h| h.class == Class::Priest)
                        .map(|h| h.healing)
                        .sum::<u32>();
                    deaths += g.heroes.iter().map(|h| h.deaths).sum::<u32>();
                }
                let specialization = if class == Class::Mage {
                    format!(" {spec:?}")
                } else {
                    String::new()
                };
                println!(
                    "{mode:?} {class:?}{specialization} {difficulty:?} | {wins} wins | {draws} draws | {timeouts} timeouts | {:.0}s mean | {heals} healed | {allies} allies | {low:.0}s low | {active:.0}s active | {deaths} deaths",
                    duration / seeds as f32
                );
            }});
            }
        }
    });
}

fn casting_mage(spec: Spec) -> Game {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].spec = spec;
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 19.0;
    g.select(Some(10));
    g.use_skill(0, 0, g.target, Vec2::ZERO).unwrap();
    g
}

#[test]
fn mage_requires_footing_and_releases_a_real_projectile_before_damage() {
    for (spec, kind, damage) in [
        (Spec::Frost, Fx::Frostbolt, 37),
        (Spec::Fire, Fx::Fireball, 43),
    ] {
        let mut g = casting_mage(spec);
        let cast = g.heroes[0].cast_bar.unwrap();
        assert_eq!(cast.target, Some(10));
        assert_eq!(cast.duration, 1.4);
        g.step(1.35, Input::default());
        assert!(g.heroes[0].cast_bar.is_some());
        assert!(g.projectiles.is_empty());
        assert_eq!(g.heroes[0].damage, 0);
        g.step(0.1, Input::default());
        assert!(g.heroes[0].cast_bar.is_none());
        assert_eq!(g.projectiles.len(), 1);
        assert_eq!(g.projectiles[0].kind, kind);
        assert_eq!(g.heroes[0].damage, 0);
        g.step(0.5, Input::default());
        let shot = g.projectiles[0];
        assert!(shot.progress > 0.4 && shot.progress < 0.8);
        assert!((7.0..14.0).contains(&shot.pos.x));
        assert_eq!(g.heroes[0].damage, 0);
        assert_eq!(g.heroes[10].slow, 0.0);
        g.step(0.55, Input::default());
        assert!(g.projectiles.is_empty());
        assert_eq!(g.heroes[0].damage, damage);
        assert_eq!(g.heroes[10].slow > 0.0, spec == Spec::Frost);
        assert_eq!(g.effects.last().unwrap().kind, kind);
    }
}

#[test]
fn walk_jump_dash_stun_target_loss_and_death_cancel_stationary_casts() {
    for spec in [Spec::Frost, Spec::Fire] {
        let mut base = casting_mage(spec);
        base.step(1.3, Input::default());
        for event in 0..7 {
            let mut g = base.clone();
            let mut input = Input::default();
            match event {
                0 => input.movement = Vec2::Y,
                1 => input.jump = true,
                2 => input.mobility = true,
                3 => g.heroes[0].stun = 0.5,
                4 => g.heroes[10].pos = Vec2::X * 27.0,
                5 => {
                    g.damage(0, 10, 1000.0);
                }
                _ => {
                    g.damage(10, 0, 1000.0);
                }
            }
            let damage = g.heroes[0].damage;
            g.step(0.2, input);
            assert!(g.heroes[0].cast_bar.is_none(), "event {event}");
            assert_eq!(g.heroes[0].cd[0], 0.);
            assert!(g.projectiles.is_empty());
            g.step(1.5, Input::default());
            assert_eq!(g.heroes[0].damage, damage);
        }
        let mut g = quiet_match(Mode::Flags, Class::Mage);
        g.heroes[0].spec = spec;
        assert_eq!(g.use_skill(0, 0, Some(10), Vec2::Y), Err(Fail::Moving));
        g.step(
            DT,
            Input {
                jump: true,
                skill: Some(0),
                ..Default::default()
            },
        );
        assert_eq!(g.error, Some(Fail::Moving));
        assert!(g.heroes[0].cast_bar.is_none());
    }
}

#[test]
fn launched_spells_follow_the_original_target_and_can_be_blocked() {
    let mut g = casting_mage(Spec::Frost);
    g.select(Some(11));
    g.step(1.5, Input::default());
    g.heroes[10].pos = Vec2::new(21.0, 1.5);
    g.step(0.9, Input::default());
    assert_eq!(g.projectiles[0].to, g.heroes[10].pos);
    g.use_skill(10, 3, None, Vec2::ZERO).unwrap();
    g.step(0.5, Input::default());
    assert_eq!(g.heroes[0].damage, 15);
    assert!(g.projectiles.is_empty());
    assert_eq!(g.target, Some(11));
    assert!(g.heroes[10].slow > 0.);
    let mut other = casting_mage(Spec::Fire);
    other.step(1.5, Input::default());
    other.damage(1, 10, 1000.0);
    other.step(DT, Input::default());
    assert!(other.projectiles.is_empty());
    assert_eq!(other.heroes[0].damage, 0);
}

#[test]
fn ice_lance_distinguishes_chill_and_consumes_a_freeze_on_impact() {
    for (slow, frozen, expected) in [(0.0, 0.0, 19), (1.0, 0.0, 31), (1.0, 1.0, 62)] {
        let mut g = quiet_match(Mode::Flags, Class::Mage);
        g.heroes[0].pos = Vec2::ZERO;
        g.heroes[10].pos = Vec2::X * 10.0;
        g.heroes[10].slow = slow;
        g.heroes[10].frozen = frozen;
        g.use_skill(0, 1, Some(10), Vec2::X).unwrap();
        g.step(0.25, Input::default());
        assert_eq!(g.heroes[0].damage, 0);
        assert_eq!(g.heroes[10].frozen > 0.0, frozen > 0.0);
        g.step(0.4, Input::default());
        assert_eq!(g.heroes[0].damage, expected);
        assert_eq!(g.heroes[10].frozen, 0.0);
    }
}

#[test]
fn a_frozen_runner_cannot_move_until_shattered_or_rescued_by_ice_dash() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 5.0;
    g.use_skill(0, 2, None, Vec2::ZERO).unwrap();
    g.step(0.7, Input::default());
    assert!(g.heroes[10].frozen > 1.8);
    let original = g.heroes[10].pos;
    g.move_hero(10, Vec2::X);
    assert_eq!(g.heroes[10].pos, original);
    g.use_skill(0, 1, Some(10), Vec2::ZERO).unwrap();
    g.step(0.6, Input::default());
    assert_eq!(g.heroes[0].damage, 16 + 62);
    g.move_hero(10, Vec2::X);
    assert_ne!(g.heroes[10].pos, original);
    g.heroes[0].frozen = 1.0;
    g.heroes[0].slow = 2.0;
    g.use_skill(0, 3, None, Vec2::Y).unwrap();
    g.step(0.3, Input::default());
    assert_eq!(g.heroes[0].frozen, 0.0);
    assert_eq!(g.heroes[0].slow, 0.0);
    assert!(g.heroes[0].shield > 1.0);
    assert!((g.heroes[0].pos.y - 8.0).abs() < 0.01);
}

#[test]
fn flame_dash_is_a_finite_trail_and_empowers_fireball_only_inside_it() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].spec = Spec::Fire;
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::new(4.0, 0.7);
    g.heroes[11].pos = Vec2::new(4.0, 2.0);
    g.use_skill(0, 3, None, Vec2::X).unwrap();
    g.step(0.7, Input::default());
    assert!(g.burning(10));
    assert!(!g.burning(11));
    assert!(!g.burning(0));
    assert_eq!(g.heroes[0].damage, 15);
    g.use_skill(0, 0, Some(10), Vec2::ZERO).unwrap();
    g.step(1.8, Input::default());
    assert_eq!(g.heroes[0].damage, 15 + 55 + 2 * 6);
    g.step(1.0, Input::default());
    assert!(!g.burning(10));
    assert_eq!(g.heroes[0].damage, 15 + 55 + 3 * 6);
}

#[test]
fn late_entrants_wait_for_the_next_graveyard_wave() {
    let mut g = quiet_match(Mode::Bases, Class::Warrior);
    g.step(2.0, Input::default());
    g.select(Some(15));
    g.damage(15, 0, 1000.0);
    assert_eq!(g.target, None);
    assert!(g.heroes[0].awaiting_release);
    assert!(g.release_spirit());
    assert_eq!(g.heroes[0].pos, GRAVEYARDS[0]);
    assert_eq!(g.heroes[0].respawn, 10.0);
    g.step(6.0, Input::default());
    g.damage(15, 1, 1000.0);
    assert_eq!(g.heroes[1].respawn, g.heroes[0].respawn);
    g.step(3.0, Input::default());
    g.damage(15, 2, 1000.0);
    assert_eq!(g.heroes[2].respawn, 13.0);
    g.step(1.0, Input::default());
    assert!(g.heroes[0].alive());
    assert!(g.heroes[1].alive());
    assert!(!g.heroes[2].alive());
    assert_eq!(g.heroes[2].respawn, 12.0);
    assert!(g.heroes[0].shield > 0.0);
    assert_ne!(g.heroes[0].pos, g.heroes[1].pos);
}

#[test]
fn bot_mages_use_both_schools_in_live_battles() {
    let mut g = Game::new(Mode::Bases, Class::Warrior, Difficulty::Normal, 7);
    let mut seen = [false; 4];
    for _ in 0..1200 {
        g.step(0.1, Input::default());
        for p in &g.projectiles {
            match p.kind {
                Fx::Frostbolt => seen[0] = true,
                Fx::IceLance => seen[1] = true,
                Fx::Fireball => seen[2] = true,
                _ => {}
            }
        }
        seen[3] |= g.effects.iter().any(|e| e.kind == Fx::Fire);
        if seen.iter().all(|s| *s) {
            break;
        }
    }
    assert_eq!(seen, [true; 4]);
}

#[test]
fn emergency_dash_replaces_a_windup_without_firing_the_canceled_spell() {
    for spec in [Spec::Frost, Spec::Fire] {
        let mut g = casting_mage(spec);
        g.step(0.3, Input::default());
        g.step(
            DT,
            Input {
                skill: Some(3),
                ..Default::default()
            },
        );
        assert!(g.heroes[0].cast_bar.is_none());
        assert!(g.heroes[0].rushing());
        assert_eq!(g.heroes[0].cd[0], 0.0);
        assert!(g.heroes[0].cd[3] > 0.0);
        g.step(2.0, Input::default());
        assert!(g.projectiles.is_empty());
        assert_eq!(g.heroes[0].damage, 0);
    }
}

#[test]
fn fast_display_preserves_a_tapped_spell_over_a_held_primary() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    let primary = Input {
        skill: Some(0),
        ..Default::default()
    };
    g.step(DT, primary);
    assert_eq!(g.error, Some(Fail::OutOfRange));
    g.step(
        DT * 0.5,
        Input {
            skill: Some(2),
            ..Default::default()
        },
    );
    g.step(DT * 0.5, primary);
    assert!(g.heroes[0].cast_bar.is_none() && g.heroes[0].cd[2] > 0.);
}

#[test]
fn an_incoming_charge_interrupts_frostbolt_at_contact() {
    let mut g = casting_mage(Spec::Frost);
    g.heroes[10].pos = Vec2::X * 12.0;
    g.use_skill(10, 1, Some(0), Vec2::ZERO).unwrap();
    g.step(0.3, Input::default());
    assert!(g.heroes[10].rushing());
    assert!(g.heroes[0].cast_bar.is_some());
    g.step(0.4, Input::default());
    assert!(g.heroes[0].stun > 0.0);
    assert_eq!(g.error, Some(Fail::Interrupted));
    assert!(g.heroes[0].cast_bar.is_none());
    g.step(1.0, Input::default());
    assert!(g.projectiles.is_empty());
    assert_eq!(g.heroes[0].cd[0], 0.0);
}

#[test]
fn priest_projectiles_deliver_healing_and_damage_only_when_they_arrive() {
    let mut g = quiet_match(Mode::Flags, Class::Priest);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[1].pos = Vec2::X * 18.0;
    g.heroes[10].pos = Vec2::Y * 18.0;
    g.heroes[1].last_combat = g.time;
    g.heroes[1].hp -= 50.0;
    g.use_skill(0, 1, Some(1), Vec2::ZERO).unwrap();
    g.step(1.1, Input::default());
    assert_eq!(g.projectiles[0].kind, Fx::Heal);
    assert_eq!(g.heroes[0].healing, 0);
    g.step(0.5, Input::default());
    assert_eq!(g.heroes[0].healing, 46);
    g.use_skill(0, 0, Some(10), Vec2::ZERO).unwrap();
    g.step(0.8, Input::default());
    assert_eq!(g.projectiles[0].kind, Fx::Smite);
    assert_eq!(g.heroes[0].damage, 0);
    g.step(0.6, Input::default());
    assert_eq!(g.heroes[0].damage, 21);
}

#[test]
fn cover_uses_solid_cores_and_ignores_small_vegetation_low_rocks() {
    for (mode, center, solid) in [
        (Mode::Flags, Vec2::new(-32., 9.), true),
        (Mode::Flags, Vec2::new(-13., 8.), false),
        (Mode::Flags, Vec2::new(-14., -12.), false),
        (Mode::Flags, Vec2::new(-44., -21.), true),
        (Mode::Bases, Vec2::new(-12., 24.), true),
        (Mode::Bases, Vec2::new(-34., -16.), true),
        (Mode::Bases, Vec2::new(-123.6, 7.25), true),
        (Mode::Bases, Vec2::ZERO, false),
    ] {
        let g = quiet_match(mode, Class::Mage);
        let a = center - Vec2::X * 2.0;
        let b = center + Vec2::X * 2.0;
        assert_eq!(g.line_of_sight(a, b), !solid, "{center:?}");
        assert_eq!(g.line_of_sight(b, a), !solid, "{center:?}");
        assert!(g.line_of_sight(a, a));
        assert!(g.line_of_sight(a, a - Vec2::X));
        assert!(g.line_of_sight(a + Vec2::Y, b + Vec2::Y));
    }
}

#[test]
fn projectiles_cannot_skip_thin_cover_between_ticks() {
    let center = Vec2::new(-32., 9.);
    // The first tall rock has a solid radius of 0.5888 m. Both endpoints
    // lie outside, but the short segment grazes the core.
    let a = center + Vec2::new(-0.2, 0.58);
    let b = center + Vec2::new(0.2, 0.58);
    let contact = cover::obstruction(Mode::Flags, a, b).unwrap();
    assert!(a.x < contact.x && contact.x < center.x);
    assert!((contact.distance(center) - 0.5888).abs() < 0.001);
}

#[test]
fn targeted_spells_need_clear_sight_for_the_whole_windup() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].pos = Vec2::new(-38., 9.);
    g.heroes[10].pos = Vec2::new(-26., 9.);
    g.select(Some(10));
    assert_eq!(
        g.use_skill(0, 0, g.target, Vec2::ZERO),
        Err(Fail::NoLineOfSight)
    );
    assert_eq!(g.heroes[0].cd, [0.; 5]);
    g.heroes[10].pos.y = 12.;
    g.use_skill(0, 0, g.target, Vec2::ZERO).unwrap();
    g.step(1.25, Input::default());
    assert!(g.heroes[0].cast_bar.is_some());
    g.heroes[10].pos.y = 9.;
    g.step(0.3, Input::default());
    assert!(g.heroes[0].cast_bar.is_none());
    assert_eq!(g.heroes[0].cd, [0.; 5]);
    assert_eq!(g.error, Some(Fail::NoLineOfSight));
    assert!(g.projectiles.is_empty());
    assert_eq!(g.heroes[0].damage, 0);
}

#[test]
fn moving_behind_cover_after_release_spends_the_cooldown_but_blocks_the_hit() {
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].pos = Vec2::new(-38., 9.);
    g.heroes[10].pos = Vec2::new(-26., 11.);
    g.use_skill(0, 1, Some(10), Vec2::ZERO).unwrap();
    g.step(0.02, Input::default());
    assert_eq!(g.projectiles[0].kind, Fx::IceLance);
    g.heroes[10].pos.y = 9.;
    g.step(0.25, Input::default());
    assert!(g.projectiles.is_empty());
    assert_eq!(g.error, Some(Fail::NoLineOfSight));
    assert_eq!(g.heroes[0].damage, 0);
    assert!(g.heroes[0].cd[1] > 2.0);
    let impact = g.effects.last().unwrap();
    assert_eq!(impact.kind, Fx::IceLance);
    assert_eq!(impact.amount, 0);
    assert!(impact.to.x < -32. && impact.to.x > -33.);
}

#[test]
fn friendly_casts_need_sight_and_direct_attacks_prefer_visible_targets() {
    let mut g = quiet_match(Mode::Flags, Class::Priest);
    g.heroes[0].pos = Vec2::new(-38., 9.);
    g.heroes[1].pos = Vec2::new(-26., 9.);
    g.heroes[10].pos = Vec2::new(-27., 9.);
    g.heroes[11].pos = Vec2::new(-24., 14.);
    for index in [1, 3] {
        assert_eq!(
            g.use_skill(0, index, Some(1), Vec2::ZERO),
            Err(Fail::NoLineOfSight)
        );
    }
    g.cycle_target();
    assert_eq!(g.target, Some(11));
    g.select(None);
    g.use_skill(0, 0, None, Vec2::ZERO).unwrap();
    assert_eq!(g.target, Some(11));
    g.heroes[3].pos = g.heroes[0].pos + Vec2::new(0.0, 0.1);
    g.heroes[3].brain = ai::Brain::new(0.0);
    g.heroes[3].cd[4] = 5.;
    g.step(DT, Input::default());
    assert!(
        g.projectiles
            .iter()
            .any(|p| p.source == 3 && p.target == 11)
    );
}

#[test]
fn charge_requires_a_run_up_even_at_release() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = Vec2::ZERO;
    for d in [1., 3.5, 5.99] {
        g.heroes[10].pos = Vec2::X * d;
        assert_eq!(g.use_skill(0, 1, Some(10), Vec2::ZERO), Err(Fail::TooClose));
    }
    g.heroes[10].pos = Vec2::X * 6.;
    g.use_skill(0, 1, Some(10), Vec2::ZERO).unwrap();
    g.heroes[10].pos = Vec2::X * 2.;
    g.step(0.24, Input::default());
    assert!(!g.heroes[0].rushing());
    assert_eq!(g.heroes[0].damage, 0);
    assert_eq!(g.heroes[0].cd[1], 0.);
}

#[test]
fn support_spends_mana_once_on_release_and_keeps_smite_at_zero() {
    let mut g = quiet_match(Mode::Flags, Class::Priest);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 5.;
    g.use_skill(0, 1, Some(0), Vec2::ZERO).unwrap();
    g.cancel_cast(0, Fail::Interrupted);
    assert_eq!(g.heroes[0].mana, 100.);
    g.use_skill(0, 1, Some(0), Vec2::ZERO).unwrap();
    g.step(0.92, Input::default());
    assert!((80.0..81.).contains(&g.heroes[0].mana));
    assert_eq!(g.use_skill(0, 1, None, Vec2::ZERO), Err(Fail::OnCooldown));
    g.heroes[0].mana = 0.;
    g.step(0.25, Input::default());
    for slot in [2, 3] {
        assert_eq!(g.use_skill(0, slot, None, Vec2::ZERO), Err(Fail::NoMana));
    }
    g.use_skill(0, 0, Some(10), Vec2::ZERO).unwrap();
    g.step(1., Input::default());
    assert!(g.heroes[0].damage > 0 && g.heroes[0].mana < 10.);
    g.step(16., Input::default());
    assert_eq!(g.heroes[0].mana, 100.);
}

#[test]
fn priests_split_incoming_heals_and_preserve_support_reserves() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    for i in [1, 2, 3, 6] {
        g.heroes[i].pos = Vec2::new(i as f32, 0.);
    }
    for i in [1, 3] {
        g.heroes[i].hp -= 60.;
        g.heroes[i].last_combat = g.time;
    }
    for i in [2, 6] {
        g.heroes[i].brain = ai::Brain::new(0.);
    }
    g.step(DT, Input::default());
    let targets = [2, 6].map(|i| g.heroes[i].cast_bar.unwrap().target);
    assert!(
        targets.contains(&Some(1)) && targets.contains(&Some(3)),
        "{targets:?}"
    );
    g.step(1.3, Input::default());
    assert!([2, 6].iter().all(|&i| g.heroes[i].ally_healing > 0));
}

#[test]
fn both_keep_lanes_accept_runners_and_block_shortcuts_and_projectiles() {
    use crate::world::keep;
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    for s in [-1., 1.] {
        for lane in [-8., 8.] {
            let a = Vec2::new(131. * s, lane);
            let b = Vec2::new(161. * s, lane);
            assert!(g.line_of_sight(a, b));
            assert!(!g.line_of_sight(Vec2::new(147. * s, lane), Vec2::new(147. * s, -lane)));
            for (from, to) in [(a, Vec2::new(163. * s, 0.)), (Vec2::new(163. * s, 0.), a)] {
                let mut p = from;
                for _ in 0..180 {
                    let way = keep::waypoint(g.mode, p, to, 1);
                    p = resolve(g.mode, p + (way - p).clamp_length_max(0.3));
                    assert!(!keep::blocked(g.mode, p));
                }
                assert!(p.distance(to) < 0.5, "{from:?}->{to:?}: {p:?}");
            }
        }
    }
    g.heroes[0].pos = Vec2::new(135., 0.);
    g.use_skill(0, 3, None, Vec2::X).unwrap();
    g.step(0.5, Input::default());
    assert!(g.heroes[0].pos.x <= 137.01);
}
#[test]
fn elemental_dashes_both_raise_a_timed_barrier() {
    for spec in [Spec::Frost, Spec::Fire] {
        let mut g = casting_mage(spec);
        g.use_skill(0, 3, None, Vec2::X).unwrap();
        let t = g.heroes[0].shield;
        assert_eq!(t, if spec == Spec::Frost { 3.5 } else { 2.5 });
        let blocked = g.damage(10, 0, 30.);
        g.step(t + 0.1, Input::default());
        let plain = g.damage(10, 0, 30.);
        assert!(blocked > 0 && blocked < plain);
    }
}

#[test]
fn runner_can_route_between_both_stands_in_either_direction() {
    use crate::world::keep;
    for side in [-1., 1.] {
        for seat in 0..10 {
            let mut p = Vec2::new(side * keep::FLAG, 0.);
            let goal = -p;
            for _ in 0..800 {
                let next = keep::waypoint(Mode::Flags, p, goal, seat);
                p = resolve(Mode::Flags, p + (next - p).clamp_length_max(0.5));
                if p.distance(goal) < 1. {
                    break;
                }
            }
            assert!(p.distance(goal) < 1., "seat {seat} stopped at {p:?}");
        }
    }
}

#[test]
#[ignore = "Matched CTF controller and healer experiments"]
fn matched_trials() {
    use Class::*;
    use Spec::*;
    let seeds = std::env::var("MH_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(100u64);
    let mut rows = String::from("seed,case,win,draw,diff,damage,ally_healing,seconds,deaths\n");
    std::thread::scope(|scope| {
        let jobs: Vec<_> = [
            ("script_ice", Mage, Frost, false),
            ("script_fire", Mage, Fire, false),
            ("bot_ice", Mage, Frost, true),
            ("bot_fire", Mage, Fire, true),
            ("seat_ice", Warrior, Frost, false),
            ("seat_fire", Warrior, Fire, false),
            ("seat_basic", Warrior, Fire, false),
            ("two", Warrior, Frost, false),
            ("three", Warrior, Frost, false),
            ("priest_two", Priest, Frost, false),
            ("priest_three", Priest, Frost, false),
            ("ai_priest_two", Priest, Frost, true),
            ("ai_priest_three", Priest, Frost, true),
        ]
        .into_iter()
        .map(|(name, class, spec, pilot)| {
            scope.spawn(move || {
                use std::fmt::Write;
                let mut out = String::new();
                for seed in 0..seeds {
                    let mut g =
                        Game::new_with_spec(Mode::Flags, class, Difficulty::Normal, seed, spec);
                    g.bot_pilot = pilot;
                    let mut seat = 0;
                    if name.starts_with("seat_") {
                        seat = [3, 5, 9][seed as usize % 3];
                        if name == "seat_basic" {
                            g.basic_fire = Some(seat);
                        }
                        g.heroes[seat].spec = spec;
                        g.heroes[0].spec = Frost;
                    }
                    if name == "three" {
                        let h = &mut g.heroes[[1, 4, 7, 8][seed as usize % 4]];
                        h.class = Priest;
                        h.max_hp = 175.;
                        h.hp = h.max_hp;
                    }
                    if class == Priest {
                        let h = &mut g.heroes[6];
                        (h.class, h.max_hp) = if name.ends_with("_two") {
                            (Warrior, 235.)
                        } else {
                            (Priest, 175.)
                        };
                        h.hp = h.max_hp;
                    }
                    g.countdown = 0.;
                    for _ in 0..=(g.mode.seconds() * 5.) as u32 {
                        if g.finished {
                            break;
                        }
                        if pilot {
                            g.release_spirit();
                            g.step(0.2, Input::default());
                        } else {
                            scripted_turn(&mut g);
                        }
                    }
                    assert!(g.finished);
                    writeln!(
                        out,
                        "{seed},{name},{},{},{},{},{},{:.1},{}",
                        u8::from(g.winner == Some(0)),
                        u8::from(g.winner.is_none()),
                        g.score[0] as i32 - g.score[1] as i32,
                        g.heroes[seat].damage,
                        g.heroes[..10].iter().map(|h| h.ally_healing).sum::<u32>(),
                        g.time,
                        g.heroes[seat].deaths
                    )
                    .unwrap();
                }
                out
            })
        })
        .collect();
        for job in jobs {
            rows.push_str(&job.join().unwrap());
        }
    });
    std::fs::create_dir_all("qa").unwrap();
    std::fs::write("qa/matched.csv", rows).unwrap();
}

#[test]
fn every_windup_stays_planted_even_with_an_ai_steering_order() {
    for (class, spec) in [
        (Class::Warrior, Spec::Frost),
        (Class::Mage, Spec::Frost),
        (Class::Mage, Spec::Fire),
        (Class::Priest, Spec::Frost),
    ] {
        for slot in 0..5 {
            let mut g = quiet_match(Mode::Flags, class);
            g.heroes[0].spec = spec;
            if g.heroes[0].cast_times()[slot] == 0. {
                continue;
            }
            g.heroes[1].class = class;
            g.heroes[1].spec = spec;
            g.heroes[1].pos = Vec2::ZERO;
            g.heroes[1].vel = Vec2::X * 5.;
            g.heroes[10].pos = Vec2::X
                * if class == Class::Warrior && slot == 1 {
                    9.
                } else {
                    2.
                };
            g.use_skill(1, slot, Some(10), Vec2::ZERO).unwrap();
            while g.heroes[1].cast_bar.is_some() {
                g.move_hero(1, Vec2::X);
                assert_eq!(g.heroes[1].pos, Vec2::ZERO);
                assert_eq!(g.heroes[1].vel, Vec2::ZERO);
                g.step(DT, Input::default());
            }
            assert!(g.heroes[1].cd[slot] > 0.);
            if class != Class::Warrior {
                g.heroes[0].pos = Vec2::ZERO;
                let mana = g.heroes[0].mana;
                g.use_skill(0, slot, Some(10), Vec2::ZERO).unwrap();
                g.step(
                    DT,
                    Input {
                        movement: Vec2::Y,
                        ..Default::default()
                    },
                );
                assert!(g.heroes[0].cast_bar.is_none());
                assert_eq!(g.heroes[0].mana, mana);
                assert_eq!(g.heroes[0].cd[slot], 0.);
            }
        }
    }
}

#[test]
fn shift_charge_demands_an_explicit_enemy_even_when_one_is_nearby() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 10.;
    let shift = Input {
        mobility: true,
        movement: Vec2::X,
        ..Default::default()
    };
    for selection in [None, Some(1)] {
        g.select(selection);
        g.step(DT, shift);
        assert_eq!(g.error, Some(Fail::NoTarget));
        assert_eq!(g.heroes[0].cd[1], 0.);
    }
    g.select(Some(10));
    g.step(DT, shift);
    assert_eq!(g.heroes[0].cast_bar.unwrap().slot, 1);
    g.step(
        0.6,
        Input {
            movement: Vec2::X,
            ..Default::default()
        },
    );
    assert!(g.heroes[10].stun > 0.);
}

#[test]
fn priest_leap_is_paid_once_and_only_heals_at_landing() {
    let mut g = quiet_match(Mode::Flags, Class::Priest);
    for (i, x) in [(0, 0.), (1, 6.), (2, 0.), (10, 6.)] {
        g.heroes[i].pos = Vec2::X * x;
        g.heroes[i].hp -= 30.;
        g.heroes[i].last_combat = g.time;
    }
    let before = g.heroes.clone();
    let shift = Input {
        movement: Vec2::X,
        mobility: true,
        ..Default::default()
    };
    g.step(0.15, shift);
    assert!(g.heroes[0].leap_height() > 0.4);
    assert_eq!(g.heroes[1].hp, before[1].hp);
    g.step(0.2, Input::default());
    assert!((g.heroes[0].pos.x - 6.).abs() < 0.01);
    for (i, delta) in [(0, 12.), (1, 12.), (2, 0.), (10, 0.)] {
        assert_eq!(g.heroes[i].hp, before[i].hp + delta);
    }
    assert!(g.heroes[0].cd[4] > 13. && g.heroes[0].mana < 91.);
    assert_eq!(g.use_skill(0, 4, None, Vec2::X), Err(Fail::OnCooldown));
    for team in g.heroes.chunks_exact(10) {
        assert_eq!(team.iter().filter(|h| h.class == Class::Priest).count(), 2);
    }
}

#[test]
fn cold_snap_interrupts_and_empowers_lance_and_ember_checks_on_impact() {
    let mut g = casting_mage(Spec::Frost);
    g.heroes[10].class = Class::Mage;
    g.heroes[10].pos = Vec2::X * 12.;
    g.use_skill(10, 4, Some(0), Vec2::ZERO).unwrap();
    assert!(g.heroes[0].cast_bar.is_none() && g.heroes[0].slow > 0.);
    assert_eq!(g.error, Some(Fail::Interrupted));
    for burning in [false, true] {
        let mut g = quiet_match(Mode::Flags, Class::Mage);
        g.heroes[0].spec = Spec::Fire;
        g.heroes[0].pos = Vec2::ZERO;
        let at = Vec2::X * 10.;
        g.heroes[10].pos = at;
        g.use_skill(0, 4, Some(10), Vec2::X).unwrap();
        assert_eq!(g.heroes[0].damage, 0);
        if burning {
            g.effect(0, Fx::Fire, at, at, 4., 0);
        }
        g.step(0.4, Input::default());
        assert_eq!(g.heroes[0].damage, if burning { 31 } else { 18 });
    }
}

/// Sample both teams every 200 ms. Include unescorted seconds after a wipe.
#[test]
#[ignore = "CTF carrier support across 100 full matches"]
fn escort_trials() {
    let mut supported = 0;
    let mut samples = [0u32; 3];
    let mut falls = [0u32; 3];
    let mut timed_out = 0;
    let mut carried = 0;
    let mut healed = 0;
    let mut pickups = 0;
    let mut priest_pickups = 0;
    let mut scored = 0;
    let mut draws = 0;
    for seed in 0..100 {
        let mut g = Game::new(Mode::Flags, Class::Warrior, Difficulty::Normal, seed);
        g.countdown = 0.;
        g.bot_pilot = true;
        let mut last: [Option<usize>; 2] = [None; 2];
        let mut nearby = [0; 2];
        while !g.finished {
            g.release_spirit();
            g.step(0.2, Input::default());
            for ((flag, prev), count) in g.flags.iter().zip(&mut last).zip(&mut nearby) {
                if let Some(i) = *prev
                    && !g.heroes[i].alive()
                {
                    falls[*count] += 1;
                }
                if let Some(i) = flag.carrier {
                    let runner = &g.heroes[i];
                    if *prev != Some(i) {
                        pickups += 1;
                        priest_pickups += u32::from(runner.class == Class::Priest);
                    }
                    carried += 1;
                    *count = g
                        .heroes
                        .iter()
                        .enumerate()
                        .filter(|&(j, h)| {
                            j != i
                                && h.team == runner.team
                                && h.class == Class::Priest
                                && h.alive()
                                && h.pos.distance(runner.pos) <= h.ranges()[1]
                                && g.line_of_sight(h.pos, runner.pos)
                        })
                        .count();
                    samples[*count] += 1;
                    supported += u32::from(*count > 0);
                }
                *prev = flag.carrier;
            }
        }
        timed_out += u32::from(g.remaining <= 0.);
        healed += g.runner_healed;
        scored += g.score.iter().sum::<u32>();
        draws += u32::from(g.winner.is_none());
    }
    println!(
        "Escort: {supported}/{carried} in sight, {healed} healed, {priest_pickups}/{pickups} priest pickups, {scored} scores, {draws} draws"
    );
    println!(
        "Carrier exposure: {samples:?} samples, {falls:?} falls by previous sample, {timed_out} timeouts"
    );
    assert!(carried > 0 && healed > 0);
    assert!(supported * 10 > carried * 7, "escort coverage regressed");
    assert!(
        priest_pickups * 20 < pickups,
        "support is running the flag too often"
    );
}

#[test]
fn priest_follows_the_party_until_a_runner_takes_over_and_falls_back_after_a_wipe() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    for (base, sign) in [(0, 1.), (10, -1.)] {
        let priest = base + 2;
        g.heroes[priest].pos = Vec2::ZERO;
        for seat in [1, 3, 4, 5] {
            g.heroes[base + seat].pos = Vec2::new(10., if seat < 4 { 9. } else { -9. }) * sign;
        }
        let goal = g.support_destination(priest) * sign;
        assert!(goal.x < 10. && goal.y > 6.);
        let team = base / 10;
        g.heroes[base + 7].pos = Vec2::new(-6., 0.) * sign;
        g.flags[1 - team].carrier = Some(base + 7);
        for slot in [2, 6] {
            let p = g.support_destination(base + slot);
            assert!(p.distance(g.heroes[base + 7].pos) < 4.);
        }
        g.flags[1 - team].carrier = None;
        for seat in [1, 3, 4, 5] {
            g.heroes[base + seat].hp = 0.;
        }
        assert!(g.support_destination(priest).x * sign < 0.);
    }
}

#[test]
fn escort_reserves_mana_and_prioritizes_the_wounded_carrier_over_lower_health_allies() {
    for (mana, protected, slot) in [(100., false, 3), (100., true, 1), (27., false, 1)] {
        let mut g = quiet_match(Mode::Flags, Class::Warrior);
        g.heroes[0].pos = Vec2::ZERO;
        g.heroes[0].hp *= 0.57;
        g.heroes[1].pos = Vec2::X;
        g.heroes[1].hp = 5.;
        g.heroes[2].pos = Vec2::X * 6.;
        g.heroes[2].mana = mana;
        g.heroes[2].brain = ai::Brain::new(0.);
        g.flags[1].carrier = Some(0);
        if protected {
            g.heroes[0].shield = 3.;
        }
        g.step(DT, Input::default());
        if slot == 3 {
            assert!(g.heroes[0].shield > 3. && g.heroes[1].shield == 0.);
            assert!(g.heroes[2].mana < 85.);
        } else {
            let cast = g.heroes[2].cast_bar.unwrap();
            assert_eq!((cast.slot, cast.target), (1, Some(0)));
            assert_eq!(g.heroes[2].vel, Vec2::ZERO);
            g.step(1.25, Input::default());
            assert!(g.runner_healed > 0);
        }
    }
}

#[test]
fn a_partition_between_priest_and_runner_requires_repositioning() {
    let mut g = quiet_match(Mode::Flags, Class::Warrior);
    g.flags[1].carrier = Some(0);
    g.heroes[0].pos = Vec2::new(148., -7.);
    g.heroes[0].hp = 40.;
    g.heroes[2].pos = Vec2::new(148., 7.);
    g.heroes[2].brain = ai::Brain::new(0.);
    g.step(DT, Input::default());
    assert_eq!(g.heroes[0].shield, 0.);
    assert!(g.heroes[2].vel.x > 0. && g.heroes[2].cast_bar.is_none());
}

/// Fixed firing lane. Use the live priest AI and real windups, projectiles,
/// shields, mana and cooldowns. No passive damage, retaliation or handoffs.
#[test]
#[ignore = "Carrier survivability under coordinated fire"]
fn carrier_pressure() {
    for attackers in [2, 3, 4] {
        for healers in [0, 1, 2] {
            let mut kills = 0;
            let mut elapsed = 0.;
            for seed in 0..60 {
                let mut g = Game::new(Mode::Flags, Class::Warrior, Difficulty::Normal, seed);
                g.countdown = 0.;
                for (j, h) in g.heroes.iter_mut().enumerate() {
                    h.brain = ai::Brain::new(10000.);
                    h.pos = Vec2::new(if j < 10 { -40. } else { 40. }, 16.);
                }
                g.heroes[1].pos = Vec2::ZERO;
                g.flags[1].carrier = Some(1);
                for &j in [2, 6].iter().take(healers) {
                    g.heroes[j].pos = Vec2::new(-4., if j == 2 { 3. } else { -3. });
                    g.heroes[j].brain = ai::Brain::new(0.);
                }
                for j in 10..10 + attackers {
                    let h = &mut g.heroes[j];
                    h.pos = Vec2::new(12., (j - 10) as f32 - 1.);
                    h.class = Class::Mage;
                    h.spec = Spec::Fire;
                }
                for _ in 0..200 {
                    for j in 10..10 + attackers {
                        let _ = g.use_skill(j, 0, Some(1), Vec2::ZERO);
                    }
                    g.step(0.2, Input::default());
                    if !g.heroes[1].alive() {
                        kills += 1;
                        break;
                    }
                }
                elapsed += g.time;
            }
            if attackers == 4 && healers == 2 {
                assert!(kills >= 54, "Four focused mages should break two escorts");
            }
            if attackers == 2 && healers == 2 {
                assert!(kills <= 6, "Two escorts should resist a pair of mages");
            }
            println!(
                "Pressure: {attackers} attackers {healers} priests {kills}/60 kills at {:.1}s capped mean",
                elapsed / 60.
            );
        }
    }
}

#[test]
fn instant_abilities_fire_while_running_for_every_class() {
    for (class, spec) in [
        (Class::Warrior, Spec::Frost),
        (Class::Mage, Spec::Frost),
        (Class::Mage, Spec::Fire),
        (Class::Priest, Spec::Frost),
    ] {
        for slot in 0..5 {
            let mut g = quiet_match(Mode::Flags, class);
            g.heroes[0].spec = spec;
            if g.heroes[0].stationary(slot) {
                continue;
            }
            g.heroes[0].pos = Vec2::ZERO;
            g.heroes[10].pos = Vec2::new(2., 0.);
            g.select(Some(10));
            g.step(
                DT,
                Input {
                    movement: Vec2::X,
                    skill: Some(slot),
                    ..Default::default()
                },
            );
            let h = &g.heroes[0];
            assert!(
                h.cast_bar.is_none() && h.cd[slot] > 0. && (h.pos.x > 0. || h.rushing()),
                "{class:?} {spec:?} slot {slot}"
            );
            if class == Class::Mage && spec == Spec::Frost && slot == 2 {
                assert!(g.heroes[10].frozen > 2.5);
            }
        }
    }
}

#[test]
fn basic_attacks_require_contact_repeat_and_yield_to_spells() {
    for class in [Class::Warrior, Class::Mage, Class::Priest] {
        let mut g = quiet_match(Mode::Flags, class);
        g.heroes[0].pos = Vec2::ZERO;
        g.heroes[10].pos = Vec2::X * 2.;
        g.select(Some(10));
        g.step(0.18, Input::default());
        assert!(g.heroes[0].swing > 0.);
        assert_eq!(g.heroes[0].damage, 0);
        g.step(0.2, Input::default());
        let hit = g.heroes[0].damage;
        assert_eq!(hit, if class == Class::Warrior { 15 } else { 10 });
        assert_eq!(g.heroes[0].gcd, 0.);
        g.step(2.2, Input::default());
        assert_eq!(g.heroes[0].damage, hit * 2);
        g.select(Some(1));
        g.heroes[1].pos = Vec2::X;
        g.step(2.2, Input::default());
        assert_eq!(g.heroes[0].damage, hit * 2);
        g.select(Some(10));
        g.step(0.1, Input::default());
        g.heroes[10].pos = Vec2::X * 5.;
        g.step(0.5, Input::default());
        assert_eq!(g.heroes[0].damage, hit * 2);
    }
    let mut g = quiet_match(Mode::Flags, Class::Mage);
    g.heroes[0].pos = Vec2::ZERO;
    g.heroes[10].pos = Vec2::X * 2.;
    g.select(Some(10));
    g.step(0.1, Input::default());
    g.use_skill(0, 0, Some(10), Vec2::ZERO).unwrap();
    g.step(1., Input::default());
    assert!(g.heroes[0].cast_bar.is_some());
    assert_eq!(g.heroes[0].damage, 0);
}

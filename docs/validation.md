# Windows x64 validation

Medieval Heroes 0.7.0 was tested on Windows x64 with Rust 1.97.1 MSVC, SDL3 and wgpu Vulkan on a GeForce RTX 5060 Ti. Native Linux and macOS testing remains outstanding.

## Reproduce the checks

Run these commands from the repository root on a graphical desktop. Including ignored tests enables the longer match sweep. The 0.7 run uses the default 100 matched seeds. Set `$env:MH_SEEDS` in PowerShell to change the size of the matched experiment.

```sh
cargo fmt --all -- --check
cargo clippy --release --locked --all-targets -- -D warnings
cargo test --release --locked --all-targets -- --include-ignored --nocapture
cargo run --release --locked -- --qa --qa-audio --silent
cargo run --release --locked -- --benchmark
```

All 100 tests passed, including 70 library checks and 30 application checks. Formatting and Clippy passed with warnings treated as errors. The checks exercise 233 translation entries and hit testing from 4:3 to 32:9. A test at 240 updates per second checks that the countdown consumes a tapped ability and jumping interrupts an active Frostbolt. The simulation suite separately covers walking, class movement, stuns, cover, projectile travel, blocked healing, flame zones, freezes, shattering, collision, respawn waves and team objectives.

The character checks exercise 512 seeded falls, recovery after a camera cut, pose continuity, lock length, inertia at 30, 60 and 120 Hz and foot contact. Simulation and UI checks cover confirmation by Space or click, waiting past a wave, dropping a carried flag on death, and turning off the alert and ambient channels independently.

The [audio tests](../src/audio/tests.rs) compare the samples for each flag event on both sides from different distances and angles. They also test competing thefts, the full 48-voice transient pool, arrival time, obstruction, pitch and an idle player hearing bot combat with the other three buses switched off.

## Carrier pressure in 0.7

Run `cargo test --release --lib carrier_pressure -- --ignored --nocapture`. A stationary warrior in the first bot seat carries the enemy flag. Two to four mages repeatedly launch Fireball from 12 m away. Zero, one or two live priest bots can support the runner. Each cell uses the same 60 Normal seeds, with a 40-second limit. The target stays still and never counters. These are controlled damage tests.

| Fire mages | Kills without support | Kills with one priest | Kills with two priests | Mean time with two priests, capped at 40 s |
| --- | --- | --- | --- | --- |
| 2 | 60 | 60 | 0 | 40.0 s |
| 3 | 60 | 60 | 18 | 36.8 s |
| 4 | 60 | 60 | 60 | 14.5 s |

Under 0.6 rules even four mages scored zero kills against two priests. The new carrier rule reduces healing received to 61% and changes shield mitigation from 60% to 30%. Four attackers now take 7.5 seconds on average against an unsupported carrier and 10.5 seconds against one escort.

The 100 live escort games produced 397 scores, 6 timeouts and 5 draws. With a 10-minute limit the same seeds produced 21 draws. At least one priest was in range and sight in 187,658 of 256,479 carrier samples (73.2%). Priests accounted for 9 of 1,620 pickups. The last 200 ms sample before a carrier death showed zero, one and two priests in reach for 431, 401 and 387 deaths respectively. Each group accounted for 68,821, 80,029 and 107,629 samples. Coverage does not guarantee available mana, ready spells or protection at the exact moment of death.

The 1,300 matched simulations on 100 seeds produced 62 Frost and 56 Fire wins with the objective script and 85 Frost and 87 Fire wins under bot control of the local slot. Switching from two to three priests changed wins from 62 to 61 for a scripted priest and 83 to 74 for a bot-controlled local priest. The default roster keeps two priests.

## Scripted matches in 0.7

The 1,440-match sweep runs each build at every difficulty on seeds 0–59. The script targets by distance without a camera. The tables report blue wins out of 60, with draws excluded from wins. The 720 flag matches ended with 709 score victories and 11 timeouts including 10 draws. All 720 base games reached the score limit. One had a simultaneous tie. Mean durations across builds on Normal were about 9 min 26 s in flags and 4 min 35 s in bases. Tests overlap in seeds and do not measure human win rates.

| Arena | Build | Easy | Normal | Hard |
| --- | --- | ---: | ---: | ---: |
| Flags | Warrior | 60 | 34 | 26 |
| Flags | Frost | 59 | 37 | 23 |
| Flags | Fire | 57 | 34 | 25 |
| Flags | Priest | 57 | 39 | 27 |
| Bases | Warrior | 60 | 39 | 21 |
| Bases | Frost | 59 | 33 | 18 |
| Bases | Fire | 59 | 39 | 22 |
| Bases | Priest | 57 | 37 | 15 |

## Flag escort in 0.6

Run `cargo test --release --lib escort_trials -- --ignored --nocapture` for 100 complete 10v10 Normal matches. The same 0–99 seeds were used before and after changing the priest orders. Both teams use live bot decisions. The local slot is a warrior with the usual player bonuses. Both flag carriers are sampled every 200 ms. A carrier is covered when another living allied priest is within 22 m and has line of sight. Coverage includes time when Heal is on cooldown or the priest has low mana. A captured interval counts a pickup whenever the observed carrier changes. Very short handoffs can fall between samples.

| Metric | Previous routing | Escort routing |
| --- | ---: | ---: |
| Covered carrier samples | 87,992 / 186,483 (47.2%) | 133,883 / 164,675 (81.3%) |
| Effective healing delivered by allies to carriers | 114,151 | 246,168 |
| Priest pickups / all observed pickups | 994 / 2,936 | 7 / 1,247 |
| Captures, both teams | 310 | 403 |
| Draws | 9 | 0 |

The healing counter runs on impact, excludes self-healing, shields, passive recovery and overhealing, and checks current flag ownership. No health, mana, recovery, power or cooldown values changed. A living priest stays behind the assault party, can switch to another attacker and returns to friendly territory if the assault collapses. The runner takes priority once the flag changes hands. An incidental pickup still works.

Use `cargo run --locked --release -- --escort` for a staged eight-second close-up in `qa/escort`. A wounded player retreats across the river, with the other combatants held back. The AI priest chooses its movement, shield and heals. The replay test checks the actual Ward and Heal effects, flag possession and closing distance. Additional motion checks sample shortest-arc turns at 30, 60 and 120 Hz and track staff continuity through healing and landing. Spell effects follow the animated wrist and weapon tip.

## Historical scripted matches in 0.6

The 840-match sweep samples every build and difficulty with seeds 0–59 in capture the flag and 0–9 in bases. The scripted side won 233/240 Easy, 164/240 Normal and 124/240 Hard flag games. Of 720 flag matches, 715 reached three captures and 5 timed out, including 2 draws. All 120 base matches reached the score goal.

| Mode | Build | Easy wins | Normal wins | Hard wins |
| --- | --- | ---: | ---: | ---: |
| Flags | Warrior | 58/60 | 38/60 | 30/60 |
| Flags | Frost | 59/60 | 41/60 | 26/60 |
| Flags | Fire | 59/60 | 46/60 | 37/60 |
| Flags | Priest | 57/60 | 39/60 | 31/60 |
| Bases | Warrior | 10/10 | 7/10 | 3/10 |
| Bases | Frost | 10/10 | 4/10 | 3/10 |
| Bases | Fire | 10/10 | 8/10 | 5/10 |
| Bases | Priest | 10/10 | 9/10 | 5/10 |

In flag matches, AI priests restored 5,049,296 health. Of this, 3,997,993 (79.2%) went to other heroes. The totals exclude overhealing and passive recovery. The priests spent about 10.8% of their living time below the 20 mana cost of Heal. Ward costs 16, Grace Leap costs 12 and Smite is free. The local slot is excluded from the healing and mana statistics. Live time is sampled every 200 ms.

The separate 0.6 matched experiment ran 13 scenarios with 100 seeds each. The local priest script now follows the assault and prioritizes the exposed carrier for Ward. With that script, the two-priest team won 66/100 matches and the experimental three-priest team won 79/100. With the live bot controller piloting the same local priest slot, the counts were 83 and 94. This is a reason to keep the two-priest roster. The two controllers use different movement and cast priorities. These are simulated games, and seeds overlap between experiments.

## Historical 0.5 comparison of specialization, decisions and team composition

The 0.4 reference run used 100 seeds. The objective script won 49 matches as Fire and 68 as Frost. With the actual bot controller operating the local slot, both builds won 65. That sensitivity to the controller motivated a test of the same kit with different priorities. The 0.5 script now uses the new abilities and selects injured allies in range. Raw differences across versions include changes to the script, roster and rules.

The 0.5 [matched experiment](../src/sim/tests.rs) ran 13 cases on each of 300 Normal seeds, giving 3,900 simulations. The same seed keeps initial skill rolls, opposition and formation fixed within a comparison. Later events can diverge. The sweep and matched experiment overlap on some seeds. Both use blue as the test side. Local health and damage advantages remain in place when a bot pilots slot zero. For ordinary bots the tested mage rotates through seats 3, 5 and 9, leaving the local warrior unchanged. The basic Fire policy omits burning-target preference, changes Ember priority and allows a knockback toward the thief's goal. Both policies use the same spells and stats.

Run `cargo test --release --lib matched_trials -- --ignored` to write current results to `qa/matched.csv`. The [historical run](ctf-0.5.csv) includes score difference, effective team healing of other heroes and damage and deaths for the tested seat. The table gives wins out of 300 per case. A draw contributes zero wins. Changes and approximate 95% intervals are in percentage points, using the mean paired win difference plus or minus 1.96 times its sample standard error.

| Comparison | First | Second | Change | Approximate interval |
| --- | ---: | ---: | ---: | ---: |
| Objective script, Frost to Fire | 224 | 219 | −1.7 | −8.0 to +4.7 |
| Bot pilot, Frost to Fire | 232 | 250 | +6.0 | −0.4 to +12.4 |
| Ordinary mage, Frost to Fire | 199 | 182 | −5.7 | −13.2 to +1.9 |
| Ordinary Fire, basic to tactical | 183 | 182 | −0.3 | −7.4 to +6.7 |
| Warrior script, two to three priests | 191 | 203 | +4.0 | −2.9 to +10.9 |
| Priest script, two to three priests | 117 | 183 | +22.0 | +15.0 to +29.0 |
| Priest bot pilot, two to three priests | 140 | 215 | +25.0 | +17.3 to +32.7 |

Fire dealt more damage per minute in all three mage comparisons. Its win advantage changes sign with the role and every mage interval includes zero. Keep the projectile damage unchanged. Tactical Fire avoids helping a runner escape and uses Ember on burning enemies. Its overall win effect remains uncertain.

The warrior experiment replaces one warrior in a rotating seat (1, 4, 7 or 8) with a priest. In the local priest comparison only seat 6 changes between warrior and priest. The clearest advantage came from adding a third healer when the player also heals. The live game therefore keeps two priests per flag team. The local priest still struggles on solo flag runs. The script pursues objectives directly and only heals nearby allies. A human escort or coordinated healer can play differently. Intervals describe repeatability over these seeds and do not predict human win rates.

## Rendering and audio review

The packaged Windows executable ran `--qa --qa-audio` with the SDL dummy driver. It wrote 70 GPU frames into `qa` at fixed simulation steps without writing preferences. The first SDL surface appeared after 53 ms and the first GPU presentation after 985 ms, excluding OS process startup. SDL accepted 89,159 stereo frames. Hardware output levels and device latency were not measured.

| Scene | Review |
| --- | --- |
| Title, settings and guides | Check both languages, accent marks, buttons and legibility. Inspect the grid of sixteen resolutions. |
| Hero selection | Inspect the face, eye and hair shading, thumb and fingers around the staff, shoulder pieces, hem, cape and moving ornaments. |
| Ultrawide | The window and options captures at 3440 × 1440 verify the centered controls with expanded scenery. |
| Both spawns | Check gate clearance, countdown, time, objective, team markers and starting formations. |
| Combat | Compare stationary charge, interruption, in-flight ball, frozen spikes, shatter damage and a back-to-back cooldown. Check burning ground and its boundary. |
| Class movement | Inspect the four Shift captures for the charge stance, two elemental trails, barriers, leap height, wing spread and cooldown labels. |
| Defeat and graveyard | Follow the fall, dropped weapon, release prompt, spirit view, respawn timer and live hero on the compass. |
| Flag events | Verify the theft banner, persistent carrier bearing, drop, recovery and scoring messages. |
| Low settings | Check the 960 × 540 window at 75% render scale, shadows disabled and native-resolution UI. |
| Generated view and scores | Inspect the map, counters, character edges and both fifteen-player columns. |

## Capture a short demonstration

Run `cargo run --locked --release -- --replay` to capture a 60-second Spanish walkthrough to `qa/replay`. Use a 1280 × 720 or larger available window area and a GPU backend with surface copy support. The game exports every other frame at a fixed 60 Hz and writes the mixer output in stereo, 24 kHz, 32-bit little-endian floating point. The video shows a staged encounter with one isolated opponent and a wounded mage. The same runtime resolves casting, movement, damage, counterattack and defeat. The replay test requires three successful hits totaling 115 damage, an ice dash, an unobstructed camera and the release, resurrection and flag pickup sequence. The fall starts around 26 seconds. Release follows around 29 seconds. The wave occurs at 36 seconds. The preview then cuts to a run through the red keep and a pickup inside the court. The last 12 seconds demonstrate Charge, Ice Dash, Flame Dash and Grace Leap in four staged takes with a follow-up ability. The output has 1,800 video frames.

```sh
ffmpeg -framerate 30 -i qa/replay/%05d.png -f f32le -ar 24000 -ac 2 -i qa/replay/mix.f32 -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p -c:a aac -ar 48000 -b:a 160k -movflags +faststart -shortest preview.mp4
```

Review `staff-draw.png`, `staff-hit.png`, `staff-recover.png` and their sword counterparts for reach and impact timing. Check `overlook.png` for the drop from the southern plateau to the central lanes.

## Locomotion review

Run `cargo run --release --locked -- --motion-study` to export 210 silent profile-to-rear views of each class and body type in `qa/motion`. Even indices show the female body. The pairs are mage, priest and warrior in that order. Each sequence starts from rest, crosses a grade and brakes by the river.

## Presentation throughput in 0.5

The benchmark replays the same approach toward midfield in each configuration at 1920 × 1080, 100% render scale, high detail, shadows and edge smoothing enabled, with VSync and the FPS cap off. Each sample covers 240 presentations after 36 warmup frames. It measures application submission cadence. Physical monitor refresh, loading and heavy fights are outside the sample. The output is in `qa/benchmark.txt`.

| Arena | Frame generation | Presented FPS | Full renders per second | 95th percentile interval |
| --- | --- | ---: | ---: | ---: |
| Crownfall Vale | Off | 142.1 | 142.1 | 9.39 ms |
| Crownfall Vale | 2× | 264.3 | 132.2 | 7.46 ms |
| Amber Gardens | Off | 88.1 | 88.1 | 13.58 ms |
| Amber Gardens | 2× | 153.3 | 76.7 | 13.54 ms |

The table reports the repeat run after encoding and compilation finished. The earlier run delivered 106.8 and 115.0 presented FPS in Flags and 37.4 and 81.0 in Bases. The large variation warrants a controlled performance run before drawing conclusions about frame generation. Each 2× measurement produced 120 full renders and 120 intermediate images. Intervals alternate between scene renders and presentation passes. Rapid limb motion, hair, small particles and disoccluded edges can still show interpolation artifacts. The character motion vectors approximate rigid translation for each hero. Hair and cloth can intersect during extreme poses. Additional native driver and input checks are needed on other platforms.

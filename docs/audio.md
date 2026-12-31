# Audio design

Medieval Heroes mixes stereo float samples in Rust at 24 kHz. SDL3 handles live playback and device conversion. The offline recorder writes 400 stereo frames for each 60 Hz simulation step through the same mixer. No runtime network service is involved.

## Player controls

| Control | Content | Default |
| --- | --- | ---: |
| Alerts | Flag and base events, timer, selection, low health, failed actions, spirit release and clicks | 85% |
| Effects | Steps, landings, armor, weapons, attacks, fields, projectiles and resurrection | 78% |
| Ambient | Birds, wind and nearby running water | 55% |
| Music | Original stereo instrumental theme | 48% |

The [event router](../src/audio/events.rs) listens to match announcements for both sides. Pickup, drop, return and capture sounds have identical left and right samples. Their only volume control is Alerts. Their level and timing are independent of the carrier, listener, obstacles and camera. The visible flag effect has no world sound. This prevents a second cue from playing at the flag stand. A new event fades an earlier notification for that flag while leaving the other flag's cue intact.

A double horn warns that an enemy has taken the local flag. A softer reminder plays during a long theft. A different call marks a friendly pickup. Team-specific impacts signal a drop. The return cue identifies which flag reached its stand. Scoring layers a short accent with a horn. Objective alerts briefly lower the three other buses. Setting Alerts to zero also disables this attenuation.

## World playback

The player position is the listening point and camera yaw defines left and right. World one-shots travel at a modeled 343 m/s. Direct gain uses a 5.5 m reference radius with [inverse distance falloff](https://developer.mozilla.org/en-US/docs/Web/API/PannerNode/distanceModel), then fades to zero at 60 m. The model includes a 19 cm ear separation, equal-power stereo placement and a low-pass filter on the far ear. The [spatial model](../src/audio/spatial.rs) checks the same solid cores as combat and samples the terrain for obstruction. A quiet reflection from a nearby stone feature uses the length of the indirect route. The simulated radial velocities of the listener and flying spells affect pitch through the [Doppler model](https://www.openal.org/documentation/openal-1.1-specification.pdf).

These are real-time approximations. The engine does not trace diffraction, solve a wave field or use personalized ear responses. Moving voices follow the current simulation. A one-shot retains its emission delay while its direction and gain change with the listener. Forty-eight simultaneous world one-shots compete on audible level and age. Sustained voices and sixteen interface voices have separate storage.

Footfalls track stride phase and use terrain-specific variants for shallow water and the graveyard. Landings add low impact. The moving stream bed in the valley and the four garden pools use the same centerlines as the terrain model. Windups, projectile travel and lingering fire use synthesized filtered noise and oscillators. Launch, impact, armor contact and falling gear use edited samples.

## Sound sources

Sound generated five original recordings for the project. The dry masters contain horn calls, battle effects, footfalls, running water with splashes, and wind with birds. [The editing script](../tools/bake_audio.py) low-pass filters and downsamples them, cuts and normalizes the events, and crossfades the environmental loops. It writes signed little-endian 16-bit PCM to `assets/sound`. The meadow loop is stereo. The remaining samples are mono. The edited assets are the sources for normal Rust builds. The optional script expects 48 kHz stereo masters named `horn.wav`, `battle.wav`, `foley.wav`, `brook.wav` and `vale.wav` in the supplied directory. The separate minute-long theme in `assets/theme.pcm` is stereo.

## Checks

Run `cargo test --release --locked --bin medieval-heroes audio::tests`. The checks compare both sides of each flag event across camera positions, silence Alerts independently, crowd the world voice pool, exercise simultaneous thefts, check spatial response and listen for bot activity during an idle player's match. The scripted preview covers a theft near its end. For a silent device smoke test, run `cargo run --release --locked -- --qa --qa-audio --silent`. This computes the mix, submits zeroed samples to the default SDL stream and checks that the queue drains. The test leaves system volume untouched.

# Medieval Heroes

**An offline third-person battleground game by Pablo Medina.**

Play a warrior, mage or priest in two original arenas. Pick a target, manage four abilities and a class movement skill and fight alongside AI teammates. Version 0.7 supports one local player with bots occupying every other slot. Mages choose a Frost or Fire specialization.

| Battleground | Teams | Goal |
| --- | --- | --- |
| Crownfall Vale | 10 vs 10 | Carry the red flag back to your blue stand three times |
| Amber Gardens | 15 vs 15 | Capture and defend five bases to earn 1,500 points |

Capture the flag lasts up to 15 minutes. Base control lasts up to 10 minutes. Choose Easy, Normal or Hard to change enemy decision speed and combat skill. Bots also differ within each team.

## Play on Windows x64

Open **Medieval Heroes.exe** from the extracted Windows package. The executable embeds both maps' generation code, the character models, artwork, fonts, translations, sound effects and music. It needs no server, installer or asset download.

Select **Jugar** or **Play**. Choose a class, body, skin and eye colour, a battleground and bot difficulty. Drag the hero to inspect the equipment and scroll to inspect the face. Press **Enter** to join the blue team. Use the language switch on the title screen or change Language under Settings. The initial language is neutral Spanish. New profiles start with a Frost mage. Existing profiles keep their selected class.

**First fight.** A five-second countdown gives you time to check your objective before the gates open. Press **Tab** to select an opponent. As a Frost mage, stop within 24 m and press **3** for Frostbolt. Moving or jumping during its 1.4-second cast interrupts it. Once the bolt leaves your hand you can run again. At close range, press **4** to freeze nearby enemies, then **1** to shatter a frozen target. Use **2** to interrupt a spell and slow a distant enemy. Both mage builds cast their main projectile with **3** and dash with **Shift**.

| Class | 1 | 2 | 3 | 4 | Shift |
| --- | --- | --- | --- | --- | --- |
| Frost Mage | Ice Lance | Cold Snap | Frostbolt | Frost Nova | Ice Dash |
| Fire Mage | Ember | Ignite | Fireball | Blast Wave | Flame Dash |
| Warrior | Slash | Pommel | Whirl | Guard | Charge |
| Priest | Smite | Heal | Nova | Ward | Grace Leap |

**Close combat.** Keep an enemy selected within 2.75 m to swing your weapon automatically. Abilities take priority. All instant abilities, including Frost Nova, can be used on the move.

**Capture the flag.** The stands are 326 m apart. Run through either arcade to reach the opposing flag court. Both routes meet behind the wall. The objective arrow guides you through the entrances. Select an enemy 6–16 m away before using Charge. Both mage dashes raise a protective bubble.

**Playing support.** Each team in Crownfall Vale has two priests, including the player if they choose Priest. Bot priests trail the flanking and central groups. When a teammate steals the flag, the priests switch to escort duty and prioritize that runner for shields and healing. If the attack collapses they regroup on their own side. You still control your own movement and can carry the flag as any class. Heal costs 20 mana, Nova costs 28, Ward costs 16 and Grace Leap costs 12. Watch the blue resource bar and the costs on the spell icons. Smite stays available at zero mana.

On defeat, the camera stays with your fallen hero. Press **Space** or click **Release spirit** to go to the graveyard. Waves run every 12 seconds. If your wave has already passed, you revive when you release. Keyboard and mouse are currently required.

| Input | Action |
| --- | --- |
| W A S D | Move relative to the camera |
| Hold right mouse and drag, or use the arrow keys | Orbit and tilt |
| Mouse wheel | Zoom |
| Tab | Cycle visible enemies in ability range |
| Ctrl + Tab | Cycle visible allies in support range as a priest |
| Left click | Select a hero or nameplate, or trigger an ability |
| F1 | Target yourself |
| 1 through 4 | Use class abilities. Hold to repeat |
| Shift / Space | Class movement / jump while alive. Space releases your spirit after defeat |
| M | Hold to view the match scoreboard |
| Escape | Pause, resume or return |
| F3 | Cycle the frame counter between off, basic and detailed |
| F11 | Toggle borderless fullscreen |
| F12 | Write a PNG to the current working directory's `captures` folder when surface capture is available |

The [field guide](docs/rules.md) explains abilities, cooldowns, scoring, healing and tactics. The portable archive also includes this guide as `rules.md`.

## Graphics and sound

Settings include window size, fullscreen, render scale, scenery and character detail, soft shadows, edge smoothing, vertical sync, frame limit, field of view, brightness, mouse sensitivity and four volume controls. Click the window size to choose among 16 presets, including 3440 × 1440, 3840 × 1600 and 5120 × 1440. Oversized windows fit the work area proportionally. Choosing the exact desktop dimensions removes window borders. Fullscreen always uses the desktop dimensions.

Use **Alerts** for flag notifications, countdowns, targeting and UI sounds. A double horn means the enemy took your flag. Look at the carrier's name and bearing below the score to intercept. The horn plays at the center of the stereo image anywhere on the map. **Effects** controls spatial combat and footsteps. **Ambient** controls wind, birds and water. **Music** controls the instrumental theme.

Settings persist in `MedievalHeroes/settings.json` under %APPDATA%, $XDG_CONFIG_HOME or ~/.config. Removing this file while the game is closed restores defaults.

Optional **2× frame generation** uses the game's own GPU interpolation shader during matches. It combines two rendered views with scene depth, camera motion and per-hero movement. UI graphics are drawn separately on every presentation. It adds up to one presentation interval of delay in normal operation and can distort fine details around moving hair, equipment, water or particles. The FPS limit and VSync apply to total presentations. The detailed counter distinguishes these from full scene renders. Frame generation starts disabled.

## Build from source

Install Rust stable, CMake and a native C/C++ toolchain. See [platform setup](docs/build.md) and [validation notes](docs/validation.md).

```sh
cargo run --locked --release
```

On a Windows x64 MSVC development machine, run `./tools/package-windows.ps1` from PowerShell to assemble an archive in `dist`. Windows x64 is the tested target. Linux and macOS have CI configurations and still need native playtesting.

## Project structure

- [Simulation](src/sim.rs) advances at 60 Hz. Combat, team strategy and objectives run independently of the presentation rate.
- [SDL application](src/main.rs) handles input, early display, map loading, menus and the play loop. [Audio](src/audio.rs) mixes the embedded theme, samples and procedural voices into an SDL3 stream. See the [audio design and tests](docs/audio.md).
- [Renderer](src/gpu.rs) uses wgpu on the SDL3 native window. [Scene shading](src/scene.wgsl) covers materials, sunlight, vegetation and water. [Post processing](src/post.wgsl) handles edge smoothing, character contours, preview focus and intermediate frames.
- [Arenas](docs/arenas.md) share height and obstacle data with simulation and camera collision. Fire and footsteps leave temporary traces in vegetation.
- [Hero assets](assets/heroes/README.md) include source links for the CC0 VRM meshes and a reproducible atlas and geometry bake. The runtime combines a 15-joint rig, layered casting poses, foot planting, articulated falls and independent motion of cloth and hair.
- [Interface](src/ui.rs) uses English keys and a bundled [Spanish catalog](assets/i18n/es.json). [Artwork notes](docs/art.md) record the prompts used for the title and ability illustrations.

## Scope and credits

This is a playable development build. The two face and body bases share rigs across classes. Hair uses shaded geometric locks with spring motion. Each foot samples the ground height and slope. Hair and cloth use moving collision proxies. Equipment can intersect cloth or hair during extreme poses. The game does not yet include weather, network sessions, split-screen play or a final production art pass.

The game code and original game-specific assets are released under the [MIT license](LICENSE). The archive includes the hero source notices. The adapted sprint and jogging tracks are from [Quaternius Universal Animation Library](https://quaternius.itch.io/universal-animation-library) under CC0. Montserrat comes from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/montserrat) under its [SIL Open Font License](assets/Display-OFL.txt). Cinzel comes from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/cinzel) under its [SIL Open Font License](assets/Cinzel-OFL.txt). The title artwork and original skill icons were created with ImageGen. The additional ability icons use procedural vector shapes. Sound generated the original 60-second instrumental theme and five banks of dry effects and ambience. The game embeds the edited samples as 24 kHz signed 16-bit PCM. Dependencies and fonts retain their respective terms.

# Battlegrounds

One metre equals one world unit. Y is up. Crownfall Vale spans 338 × 156 m including its two keeps. The gardens span 290 × 224 m. Blue starts to the west at negative X. Red starts to the east. A low stone curb with gold studs marks the boundary. A half turn around the map centre exchanges the two sides while preserving heights, routes and solid obstacles.

## Crownfall Vale

In this 10v10 capture-the-flag map, royal towers frame two elevated flag courts 326 m apart. Each keep has two parallel arcades about 19 m long. A solid central spine separates them from the outer gate to the flag court. The [floor plan](../src/world/keep.rs) drives movement, camera clearance, line of sight, projectile obstruction, navigation arrows and bot routing. Players can identify their own end of the valley by the colour of the tiled roofs, pennants and gateway crystals. The direct route descends through open grassland to a shallow river. The two longer lanes pass between stands of trees and cross the river further upstream or downstream. The deepest part of the river bed lies 23 cm below the still water level.

## Amber Gardens

In this 15v15 control map, five capture points lie among autumn groves, arcades and four shallow pools. The closest shrines are 87.5 m apart, about 15 seconds of unobstructed running at 6 m/s. The northern and southern plateaus rise about 22 m above the surrounding lowlands. The centre shrine overlooks the east–west route. Its two side paths connect to the northern and southern gardens. Diagonal lanes give each team a route from the nearest point to either garden without going over the central hill. Each capture circle has a 6 m radius. The deepest pool bed lies 25 cm below the still water level.

## Opening gates and graveyards

Both teams assemble behind gilded gates. During the final second of the opening countdown, the ironwork retracts into the stone threshold. Movement starts when the countdown reaches zero.

Follow the side path to the [graveyard](../src/world/memorial.rs) marked by the team's floating crystal. The blue memorial lies at (−129, −13) and the red memorial at (129, 13). A winged arch, cypresses and carved headstones surround each compass mosaic. The floor is level throughout the respawn formation and solid props stay more than five metres from its centre.

## Geometry and interaction

- [World generation](../src/world.rs) defines the elevation function and the solid trunks, rock outcrops and lanterns shared with collision detection. Terrain, foliage and architecture are original procedural assets. Generation uses fixed seeds and requires no downloaded data.
- [Terrain](../src/world/terrain.rs) samples the same surface used for movement. All settings use a 1 m grid with a checked centre interpolation error below 5.5 cm. Higher settings add more gravel, grass, flowers and distant trees. The routes and colliders are identical at all three settings.
- [Plants](../src/world/flora.rs) carry a per-vertex bending weight from root to tip. The [scene update](../src/scene.rs) records foot contact, scorch, embers and pressure from fallen heroes in a 704 × 480 field. The [vertex shader](../src/scene.wgsl) samples the field when drawing vegetation and its shadows. Grass springs back after footsteps. A falling hero presses taller vegetation down on impact until the body leaves the field. Fire darkens the surface and leaves a longer-lived trace. The effect is temporary and does not propagate between plants.
- [Architecture](../src/world/architecture.rs) builds towers, observatories and arcades around the boundary. The keeps are playable. Fish swim and leap along the river bends, dragonflies hover over the banks, butterflies drift over the meadow and birds flap and glide in formation. Players can wade across the water and through tall grass. Neither water nor vegetation changes movement speed.
- [Environmental animation](../src/world/atmosphere.rs) drives windmill sails, swaying bells, circling flocks, butterflies, falling petals, airborne pollen and ripples near reeds and lilies. The moving parts use continuous paths and fixed seeds. Local particles and ripples are culled by camera distance.

## Verification

Run `cargo test --release --lib world::` to check both maps and all three quality settings. The tests sample the playable surface at 25 cm intervals, check rotational symmetry, verify objective and spawn clearance, detect intrusions into the perimeter camera margin, and inspect every generated vertex and index. The static mesh budget for each map is 1.55 million triangles and 128 MiB of vertex data.

For a visual pass, compare the following views on both maps.

1. Face the opposing stronghold from spawn. Check that silhouettes, paths and team colours remain legible at long range.
2. Cross a bank at a shallow angle and circle an objective while looking down. Check for gaps, floating slabs, depth flicker or a broken capture ring.
3. Walk through dense grass, then cast an area fire spell beside the path. Watch the blades bend, the orange glow fade and the darkened ground recover.
4. Orbit the camera beside the boundary, a trunk and a rock. Check that the character remains visible and that distant scenery stays outside the playable area.
5. Watch the gate through the full countdown, then inspect a respawn wave. Check the coloured crystal, rising spirit lights and clearance around each hero.
6. Follow the river or circle a pond. Look for ripples, windblown leaves, butterflies and turning sails. Pause and resume the match to check continuity.

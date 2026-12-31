# Hero mesh and material sources

The Windows executable embeds the `vanguard.mhb` rig pack and `vanguard.png` texture atlas. Runtime skinning, animation, eyes, material palettes, a floating staff crystal, weapon meshes, laurel combs, pauldrons, boots and cape simulation are part of Medieval Heroes.

## Provenance

The VRoid Project provides the source body, face, hair and garment geometry under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). See the [publisher’s sample model terms](https://vroid.pixiv.help/hc/en-us/articles/4402614652569-Do-VRoid-Studio-sample-models-come-with-conditions-of-use). The table gives download pages and SHA-256 digests of the files used for this release. The exporter checks the embedded VRM license before processing the data.

| Source | Use | SHA-256 |
| --- | --- | --- |
| [HairSample_Female](https://handy.moe/3d/hair-sample-female/) | Body, face, garment, reshaped locks | `D9EF39F04E54B3684D31A8DB47EFE4C2537B80F1BC15DEDCE3AE3D1D2ACEBDA2` |
| [Base_Male](https://handy.moe/3d/base-male/) | Body, face and clothing | `AB9AF434A229283C192546486F9E6EB9CD855BF7D8D45B5037AC211938CB903C` |
| [HairSample_Male](https://handy.moe/3d/hair-sample-male/) | Hair | `4AF2194F90BA846F3B13C00B50B14262419062D2171D17DE922BCCE2F89979C7` |

The textures in `tools/heroes` were made for this game with ImageGen. The two tunics follow the original UV islands. The cape uses a separate texture and a deforming grid. The accessory mesh, hair length, hand grip and joint hierarchy differ from the sources. See `docs/art.md` for the art process.

## Rebuild the game assets

Rebuilding is optional. Normal Rust builds use the packed files directly. For an offline rebuild, save the three VRM files in `target/studio` under the exact names `hair-sample-female.vrm`, `base-male.vrm` and `hair-sample-male.vrm`. In a Python 3.12 environment run the following from the project root.

```sh
python -m pip install Pillow numpy meshoptimizer==0.2.30a0
python tools/heroes/bake.py
```

The importer supports the listed VRM 0.x files with unrotated rest nodes. It reads each primitive’s referenced points, normalizes axes to +Z forward, collects per-joint influences, retains eyelid morphs and prepares two levels of detail. The high-detail bodies and hair use 26,728 and 24,280 triangles. The simplified versions use 4,243 and 4,966 triangles before equipment. Runtime joints use cyclic cubic interpolation for locomotion. Windup, release, recoil, strafe and jump poses are layered over each stride. The pack retains a lock identifier for each hair point at both detail levels. Each of 16 ponytail locks and each fringe guide uses a five-link chain with damped motion and a fixed root. Three cape panels lag the shoulders. The two-link leg solver samples height and the terrain gradient under each ankle. It adjusts pelvic height to respect limb reach and blends the sole normal out during flight. Moving capsules on the limbs and torso displace cloth and hair. Three swept mantle seams give the long locks clearance behind the shoulders. The contact solver is approximate and does not simulate every strand or cloth self-collision.

## Locomotion source

[Universal Animation Library](https://quaternius.itch.io/universal-animation-library) by Quaternius is released under [CC0](https://creativecommons.org/publicdomain/zero/1.0/). We sampled Sprint_Loop, Jog_Bwd_Loop, Jog_Left_Loop and Jog_Right_Loop from [UAL1.glb](https://github.com/tilakpatell/tilakverse-assets/blob/main/quaternius/universal-animation-library/Unreal-Godot/UAL1.glb), SHA-256 `D1CB4537EFA4C06A953CA951E5935062F88C2580AC68E45045592D587BDDB43D`. The game embeds the derived `locomotion.bin` tracks. Rebuilding them is optional. Place the source at `target/studio/UAL1.glb`, install NumPy and SciPy, then run `python tools/heroes/stride.py`. The converter evaluates the source hierarchy and samples ankle travel, foot pitch, pelvis height, arm swing and elbow flexion at 32 phases per cycle. The runtime blends by direction, adjusts the weapon arm and locks forward contact to the distance traveled.

At defeat the current pose, velocity and hit direction seed an articulated simulation. Distance, joint and contact constraints keep the body together as it settles against the terrain. Loose equipment has independent motion. The same fixed-step solver can catch up after an off-camera fall. The local pose stays visible until the player releases their spirit.

The 4096² atlas packs eye, face, body, hair and costume regions. A vertex stores its two texture coordinates and palette index in the color attribute when using materials 12–15. The shader samples six mip levels, clips transparent texels and shades highlights separately for hair, eyes and cloth. The geometry pack starts with `MHV2`, followed by two rigs with 15 pivots and two level-of-detail records each. Each record contains point and index counts, 32-byte points and unsigned 16-bit indices.

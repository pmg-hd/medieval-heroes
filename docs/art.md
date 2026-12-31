# Title art

The built-in ImageGen tool created [the title illustration](../assets/title.png) for this project. The full generation prompt follows.

```text
Use case: stylized-concept
Asset type: Full-bleed 16:9 landscape 2048x1152 main menu key art for an original high-end anime action RPG, no typography.
Primary request: Stunning luminous painterly anime fantasy illustration, sophisticated crisp cel-shaded faces, rich warm sunlight, soft sky-blue haze in the distance, gossamer strands caught by the wind, gilded metal with delicate engraving and enamel, warm jewel blue and amber. This is a beautiful lively scene from a polished fantasy game.
Composition: Very important: leave the LEFT 46% as uninterrupted quiet, shadowed, atmospheric deep blue mountain valley with distant waterfalls/trees, for a future overlay. Cluster the two heroes entirely on the RIGHT half, dynamic triangular composition. Foreground right from hips up: the protagonist, an attractive adult 26-year-old female knight with striking turquoise eyes, long windswept copper-red ponytail with small braids, tasteful ornate navy enameled and champagne-gold light fitted armor, bare midriff, gauntlets, ivory sash and a luminous sword held diagonally down across the bottom right. Gentle confident smile, looking back at us over her shoulder in an active three-quarter turn. Behind her further right a taller handsome adult male mage with long midnight indigo hair tied back, sharp face in profile gazing into the distance, white and indigo regal coat and gold filigree, holding a delicate crystalline staff. Atmospheric high alpine afternoon valley and pale castle towers rising above clouds on the center horizon, grassy hill strewn with tiny golden flowers, a few floating gold leaves caught in shafts of sunlight. Dramatic layered depth, unique designs, artbook-quality intricately drawn hair and eyes, elegant silhouette clarity, delicate linework, rich brushwork. Keep faces within middle 65 percent vertically. No words, no UI, no borders, no logo, no watermarks, no existing characters.
```

## Ability icons

The built-in ImageGen tool generated the [ability atlas](../assets/skills.png) in one pass with this prompt.

```text
Use case: stylized-concept
Asset type: An exact rectangular 4 by 3 sprite sheet of 12 square ability icons for an original anime medieval high fantasy multiplayer RPG. Required image size 1536x1152, width to height ratio 4:3. A perfect regular grid of FOUR COLUMNS and THREE ROWS, edge to edge tiles of EQUAL SIZE. No padding or outer margin, zero gaps. No frames, no outline around tiles. No letters, numbers or written words.
Style: beautifully hand painted game inventory icons with extremely clear silhouettes, one centered symbol per tile on its own dark jewel-toned background with luminous magic trails, dramatic contrast and cel shaded fantasy illustration. Color the backgrounds independently so the tiles are clearly separated. Keep each main subject in the center 65% of its square with equal breathing space on all sides. All twelve visually distinct. No humans.
Top row from left to right: a silver sword with a warm orange slash on navy, a golden arrow speeding forward on red, a spinning white whirlwind on teal, an ornate blue and gold kite shield.
Middle row from left to right: a magical violet lightning bolt, a vivid orange flaming fireball, a six-point crystalline ice snowflake on rich blue, a violet teleportation portal with streaks of light.
Bottom row from left to right: a radiant gold solar star on burnt orange, a bright emerald green healing plus with shimmering flecks, a burst of white sacred rays emanating from a cyan orb, angelic golden feathered wings shielding a bright white crystal against deep teal.
```

## Specialization icons and costume maps

The artist references for the gown and tunic were the garment UV maps from the [CC0 base models](../assets/heroes/README.md). The source PNGs for the new garments are retained in [tools/heroes](../tools/heroes). The mage uses the new two-row [atlas](../assets/mage.png). Only the warrior and priest rows of the older sheet are shown.

The art pipeline review included [GameRig](https://github.com/Arminando/GameRig), [Charbaby](https://github.com/directed-games/charbaby) and the [Blender procedural animation workflow](https://github.com/remi-kailli/blender-procedural-animation-skill). The selected VRM files already include a skeleton, skin weights and shape keys. Importing those directly kept eyelid motion, facial detail and the original texture coordinates intact. The animation review checks hand contact, preparation, release and follow-through using real frames exported by the game.

### Spell atlas

```text
A perfectly tiled game asset atlas, exactly 2:1 aspect ratio. Exactly EIGHT perfectly square FULL BLEED icons arranged as EXACTLY 4 columns and 2 rows. NO GAPS, NO MARGINS, NO TEXT, NO borders, NO frames, NO letters, no title. All square cells must fill the entire canvas, regular even grid with straight divisions exactly on the quarters. Stylish polished hand-painted high fantasy anime RPG magic ability art with rich dark backgrounds, brilliant bright clear central motifs, explosive light, bold readable silhouettes at button size, professional illustration and painterly brushwork. Original icon design.
Top row left to right, exclusively BLUE FROST school: 1 large glowing spherical ice ball, facets and whorls, trailing a comet tail, 2 a long single sharp slender crystalline ice spear lancing diagonally up to the right with little shards, 3 radial icy ground nova with spiky ice crystals shooting up in circle, 4 a sprinting mage silhouette dashing right in a trail of icy blue magic.
Bottom row left to right, exclusively red orange FIRE school: 1 giant round orange fireball flying diagonally with streaking comet tail, 2 a pillar of blazing orange fire shooting up from a magic burning patch on ground, 3 radial shockwave blast of explosive lava radiating outward in a ring, 4 a sprinting mage silhouette dashing right in a trail of orange flames. Each of eight icons has its own dark richly tinted ground.
```

### Gown

```text
Repaint this exact square 1:1 game costume FLAT UV TEXTURE MAP for a regal adult anime fantasy frost battlemage. Output a square opaque image. CRITICAL respect the UV layout and positions down to the pixel. Do not show character or illustration. Keep every single shape and edge exactly in the same place, same fabric shading folds and same periwinkle negative space at top. Overlay ornate professionally hand-painted GACHA fantasy RPG costume details and contrasting rich colors onto the existing fabric regions. Intricate, expensive, striking design. The bottom region starting at 52% height is a contiguous pleated skirt strip, paint the whole width with deep blue sapphire and dark midnight navy fading to lilac, luminous cyan diamonds stars, finely embroidered sculpted gold scrollwork embroidery and pointed art nouveau border, memorable gold leaf motifs at the hem, graceful white tapered accents. The middle bodice in the top half (x=27-73%, y=26-51%) is a sculpted navy corset with ornate raised bright gold filigree shaping, celestial glowing aqua diamond brooch at center (x=50%,y=38%) and a gold belt across the bottom. Keep the upper side sleeves white with soft periwinkle shading, golden bracers, luxe gold ornamental trim. Keep UV edges where they are. No text or lines. High detail, fine painterly highlights.
```

### Tunic

```text
Edit this 1:1 flat GAME UV TEXTURE MAP. Keep all UV shapes and seams in the identical coordinates. Keep background intact. Do not show character. Repaint the tunic as exquisite premium anime fantasy royal knight mage ornate armor with gold embossed sculpted details. The chest (in lower 63% of image with central v neck, center at x50%,y65%) is a deep royal midnight blue fitted armored breastplate, the v-neck in the existing position with white fabric and a gold-trimmed high collar, glowing cyan diamond brooch, raised elaborate gold leaf scrollwork gilded borders and accents, navy armor panels with slashes of sapphire, a leather belt at y=92% with ornate gold diamond buckle in middle, vest tails. The upper left and right sleeve UV islands are white and periwinkle with gold and blue-white trimmed bracers. Preserve exact position and edges of sleeves and all pieces, render design completely filling inside existing shapes. Hand-painted highly detailed professional AAA JRPG costume texture. Square image, no text.
```

### Mantle

```text
Generate a high-end, beautiful square game TEXTURE MAP that fills entire 1:1 canvas. A single flat rectangular rich midnight sapphire blue flowing silk heraldic banner texture. Strictly straight-on, edge-to-edge, square, full bleed, no background, no outside edges or perspective. Hand painted high quality colorful stylized anime fantasy RPG. Blue silk with subtle vertical folds and cobalt shadows. In the central area one exceptionally beautiful large symmetrical GOLDEN WINGED STAR crest with pale gold and white feathered wings swept upwards, framing a large radiant four point star with glowing cyan with sparkling diamond core. Delicate thin gold celestial filigree and little scattered stars and constellations on the surrounding navy. Fine ornate golden embroidered double borders and tiny accents of ivory foliage run just inside the left right bottom edges, perfectly level across the bottom edge. Symmetrical. Remain entirely dark blue to the outside edges. Clear silhouette, elegant noble design, celestial magic. No text letters characters or objects.
```

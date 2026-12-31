# Medieval Heroes field guide

You lead one hero on the blue team. Every other hero plays locally under AI control. A five-second countdown holds both teams at their starting positions. When the gates open, the clock starts at 15 minutes for flags or 10 minutes for bases. Reaching the score limit ends the match immediately. If time runs out, the higher score wins. Equal scores produce a draw.

## Crownfall Vale — Capture the flag

**10 vs 10 • First to three captures**

Follow the lower-left compass to either of the two entrances. Stay on the carpet to pass the central wall and turn toward the inner court. The flags are 326 m apart. Cross the arena, touch the red flag and bring it to the blue flag stand. Your own flag must be home to score. If both flags are away, protect your carrier and intercept the enemy runner. A carrier already at the stand scores as soon as their own flag returns.

- Walk within 2.15 m of a flag to interact. No extra key is required.
- Defeating a carrier drops the flag. The owners can touch it to return it, and the opposing team can pick it back up. The owners have priority if both teams touch it on the same tick.
- An abandoned flag returns automatically after 12 seconds.
- A double horn and an animated warning signal the theft of your blue flag. Read the runner's name, distance and bearing below the score. Follow the indicator to intercept. If you have the red flag, head back to your blue stand.
- **Alerts** controls both teams' pickup, drop, return and capture sounds. They are centered UI cues wherever you stand. **Effects** controls nearby footsteps, spells, impacts and equipment.
- When both flags are away, a carrier becomes more vulnerable after 62 seconds. Damage taken rises by 10% of the usual amount per second, up to four times the usual damage. Passing a dropped flag to a teammate preserves the timer. Carriers take 46% less damage from bots and 20% less from the local player. Carriers receive 61% of healing and shields reduce incoming damage by 30% while carrying. A slow reduces carrier speed by 22%. Freeze and stun timers run twice as fast while carrying.
- The scoreboard credits one objective for each capture or manual return.

**First match tip.** Travel with a flanking group. If a teammate takes the flag first, escort them home. A warrior can stop a pursuer with Charge, a frost mage can root the group with Frost Nova and a priest can protect the runner with Ward.

## Amber Gardens — Capture and defend

**15 vs 15 • First to 1,500 points**

Stand within 6 m of any of the five bases to capture it. One hero takes five seconds to secure a neutral base. Each additional teammate speeds up capture, up to four heroes. Taking an enemy base requires neutralizing it first and then securing it.

When both teams are in the circle, progress freezes. An empty circle retains its progress. A controlled base earns points until the enemy neutralizes it, even when both sides are inside the circle. Every teammate in the circle when it becomes secure earns one objective.

| Bases held | 0 | 1 | 2 | 3 | 4 | 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Points per second | 0 | 2 | 4 | 7 | 12 | 25 |

**First match tip.** Holding three bases gives your team a steady lead. Defend the edge of the circle to stall a takeover while reinforcements arrive. Leave a defender behind when you rotate.

## Targeting and combat

Press **Tab** to cycle through visible enemies in reach of at least one attack. The first choice favors the middle of the screen and shorter distances. Cooldowns do not remove a target from the cycle. As a priest, use **Ctrl+Tab** for allies within 22 m. You can also select a hero with the mouse. **F1** selects yourself. Hold **M** to view the scoreboard.

Use **1–4** for your class abilities. Hold a key to repeat it as cooldowns permit. Except for Charge, offensive single-target attacks choose the nearest visible enemy in range if you have no enemy selected. A selected ally stays selected during these attacks. Heal and Ward affect a selected ally or default to yourself.

**Weapon attacks.** With an enemy selected, the hero swings automatically within 2.75 m. Swords deal 15 base damage every 1.85 seconds. Staves deal 10 every 2.15 seconds. Contact occurs about 0.28 seconds into the swing. Moving out of reach or breaking sight before contact avoids the hit. Using a skill interrupts the swing without delaying that skill.

**Watch the cast bar.** Instant abilities work while moving. Every windup plants the hero, including bots. Moving or jumping cancels a spell. Warriors brace automatically through a swing or Charge windup while a direction is held. Jumping still cancels preparation. A cast keeps its original target even if you select another unit. Leaving range, losing the target, getting stunned or getting knocked back interrupts it without consuming mana or cooldown.

After release, projectiles follow their target and apply damage, healing or a slow on arrival. You can move as soon as a projectile leaves your hands. A defeated target loses incoming projectiles. Spells already in flight can still land after their caster falls.

**Use cover.** Large tree trunks, tall rocks, stone lantern columns and gate or arch posts block targeted attacks and support spells. Moving behind cover during the windup interrupts the cast without spending its cooldown. After release, a projectile that strikes cover bursts harmlessly on the obstacle and the cooldown still applies. Grass, foliage and low rocks leave the shot clear. Ridges can block target acquisition and interrupt windups. Keep walls block bursts through the partition.

**Shift** activates a class movement ability. Charge needs a selected enemy. A ready mage dash or priest leap can interrupt your current spell, clears slows and freezes and travels in the direction of movement or forward when still. Obstacles can shorten the distance. None of these moves grants immunity. A freeze blocks walking and charging. A stun also prevents attacks and spells.

Cooldowns for successful actions count from the start of the windup. Allow at least 0.6 seconds between abilities and a brief recovery after longer casts. All ranges are horizontal. Damage and healing values below are for the local hero before defenses and health limits.

### Warrior

Charge a mage during their windup to interrupt the spell. Follow with Slash in a duel or Whirl in a crowd.

| Key | Ability | Reach | Windup | Cooldown | Effect |
| --- | --- | --- | --- | --- | --- |
| 1 | Slash | 3.5 m | 0.28 s | 0.85 s | Deal 32 damage to one enemy. |
| 2 | Pommel | 3.5 m | Instant | 10 s | Deal 14 damage. Interrupting a windup also stuns the enemy for 0.65 s. |
| 3 | Whirl | 5 m radius | 0.36 s | 5 s | Deal 38 damage to every nearby enemy. |
| 4 | Guard | Self | Instant | 15 s | Reduce incoming damage by 60% for four seconds. |
| Shift | Charge | 6–16 m | 0.18 s | 8 s | Keep that distance until the rush begins. On contact, deal 24 damage and stun for 0.75 s. Obstacles can stop the rush. |

### Mage — Frost

Choose a specialization before battle. Frost rewards timing and control. Open from range with Frostbolt. When enemies close in, use Frost Nova and then Ice Lance to shatter one of them. Ice Lance checks for a freeze on impact, so leave time for the projectile to arrive.

| Key | Ability | Reach | Windup | Cooldown | Effect |
| --- | --- | --- | --- | --- | --- |
| 1 | Ice Lance | 22 m | Instant | 3 s | Launch a shard at 34 m/s. Deal 19 damage, 31 against a slowed target or 62 against a frozen target. The last hit breaks the freeze. |
| 2 | Cold Snap | 20 m | Instant | 11 s | Interrupt a cast and slow the target for four seconds. |
| 3 | Frostbolt | 24 m | 1.4 s, stationary | 1.65 s | Launch an ice projectile at 19 m/s. Deal 37 damage and slow the target by 47% for three seconds. |
| 4 | Frost Nova | 8 m radius | Instant | 10 s | Deal 16 damage to nearby enemies and freeze them in place for 2.6 seconds. |
| Shift | Ice Dash | 8 m | Instant | 12 s | Break free of slows and freezes, dash and raise a frost barrier that reduces damage by 60% for 3.5 seconds. |

### Mage — Fire

Ignite a crowded objective, then aim Fireball at anyone still standing in the flames. Blast Wave can push enemies off a base. A Fireball gets its bonus if the target is inside any hostile fire zone when it lands.

| Key | Ability | Reach | Windup | Cooldown | Effect |
| --- | --- | --- | --- | --- | --- |
| 1 | Ember | 20 m | Instant | 3 s | Launch a spark at 34 m/s for 18 damage or 31 against a burning target. |
| 2 | Ignite | 20 m | 0.5 s | 7 s | Burn a 4.5 m radius at the target's position on release. Deal 24 damage, then 7 per second for four seconds to enemies still inside. |
| 3 | Fireball | 24 m | 1.4 s, stationary | 1.65 s | Launch a projectile at 22 m/s. Deal 43 damage or 55 to a burning target. |
| 4 | Blast Wave | 8 m radius | Instant | 9 s | Deal 26 damage to nearby enemies and knock them back up to 3.5 m. |
| Shift | Flame Dash | 8 m | Instant | 12 s | Break free of slows and freezes. Raise a fire barrier that reduces damage by 60% for 2.5 seconds. Leave a burning trail 3 m wide that deals 15 damage on arrival and 6 per second for three seconds. |

Both elemental dashes travel along your movement direction, or forward while still. A ready dash can cancel a windup. Solid obstacles can shorten the dash.

### Priest

Priests have 100 mana. Heal costs 20, Nova costs 28, Ward costs 16 and Grace Leap costs 12. Smite is free. Mana is spent when the cast completes. An interrupted cast costs nothing. A launched heal that hits cover still costs mana. Priests recover 5.5 mana per second, increasing to 12 after five seconds without combat. Resurrection restores full mana.

Capture the flag assigns two priests per side. Choosing Priest replaces one friendly bot priest with a warrior. AI priests trail living attackers on the flank and in midfield. They regroup after a wipe and switch to the allied runner as soon as the flag is taken. They protect the runner with Ward when threatened, count pending heals and save mana for Heal. They can use Grace Leap to catch up or reposition to restore line of sight. A priest who picks up the flag still runs home. They use group healing when teammates cluster within range. The blue number on each support ability is its cost.

Select your flag carrier, give them Ward and stop within range to cast Heal. Use Smite without changing your friendly selection.

| Key | Ability | Reach | Windup | Cooldown | Effect |
| --- | --- | --- | --- | --- | --- |
| 1 | Smite | 20 m | 0.65 s | 1 s | Send a holy projectile at 28 m/s. Deal 21 damage on arrival. |
| 2 | Heal | 22 m | 0.9 s | 3.2 s | Restore up to 46 health. Healing travels to an ally at 30 m/s. Self-healing resolves at release. |
| 3 | Nova | 10 m radius | Instant | 8 s | Restore up to 21 health to each nearby ally and yourself. Deal 17 damage to nearby enemies. |
| 4 | Ward | 22 m | Instant | 13 s | Reduce damage to one friendly hero by 60% for four seconds. Defensive shields share one timer. |
| Shift | Grace Leap | 6 m | Instant | 14 s | On landing, restore up to 12 health to yourself and allies within 4 m in sight. |

## Recovery and difficulty

Warriors have 235 base health, mages 155 and priests 175. The local player retains a 20% bonus.

After six seconds without casting or taking damage, heroes recover 6% of maximum health per second. The final attacker gets the kill. Other attackers who damaged the defeated hero in the previous eight seconds earn assists.

**Graveyard waves.** A fallen hero drops any carried flag at the point of defeat. The local camera stays on the fallen hero until you press **Space** or click **Release spirit**. This moves you to the blue graveyard. Bots release automatically. Resurrection waves occur every 12 seconds of match time. You join the first wave at least two seconds away. For example, if you fall at nine seconds, you return at twelve. Falling at eleven seconds puts you in the wave at twenty-four. Waiting to release does not restart the clock. If the wave passes first, you revive at the graveyard on the first simulation tick after confirmation. Resurrection restores full health, clears cooldowns and grants two seconds of protection.

Bots vary individually in movement speed, decision timing, damage, healing and tactical priorities. Easy, Normal and Hard change the enemy team's skill distribution. Friendly bots retain the same distribution at every setting.

Flag teams divide into flankers, escorts, interceptors and defenders. Base teams send groups to the flanks and center, post a home guard and rotate reserves toward vulnerable objectives. Priests weigh missing health and flag possession when choosing patients and shield exposed runners. Warriors look for opportunities to interrupt casts. Frost mages prioritize frozen enemies, and both mage specializations favor mobile abilities while carrying flags. Bots choose targets with clear sight, steer around solid obstacles, spread out and try to escape burning ground. Fire mages favor burning enemies and avoid knocking flag thieves toward their goal.

## Reproducing the simulation checks

The simulation advances at 60 fixed ticks per second independently of rendering. Run the regular checks from the repository root.

```sh
cargo test --release --lib sim::
```

These tests cover team sizes, countdowns, targeting, cooldowns, cover during casting and flight, projectile impacts, elemental combinations, collision, graveyard waves, flag recovery, base contests, timeouts, render cadence and complete matches with an idle local player.

Run the longer balance sweep after changing combat values, navigation or objectives.

```sh
cargo test --release --lib scripted_balance_trials -- --ignored --nocapture
```

The driver plays 1,440 matches across two battlegrounds, four builds and three difficulty levels. It uses 60 seeds per build and difficulty on each battleground. It chooses a nearby opponent every 200 ms, moves toward an objective and uses a simple ability priority. It stops for windups and uses class movement. In capture the flag the support script follows the assault party, then the carrier, and selects wounded allies in sight. The report gives wins, draws, timeouts and mean duration for each group. A draw at the time limit counts in both the draw and timeout columns. Compare the same seeds and build target across revisions. Assess camera handling, readability, combat feel and human difficulty separately in live play.

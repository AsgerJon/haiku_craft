# haiku_player

Status: plan (wave W3). Contract: `docs/architecture.md` section 3.6.

## Purpose

The single player: shared `Body` physics (also used by mobs), poses,
movement and flight, survival stats, air and drowning, falls,
experience, game modes, sleeping, death and respawn, damage intake and
invulnerability, melee, bow and shield, eating, and block interaction.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 1.6, 4.1.1 | MUST | sleeping, mining progress |
| 5.2.7, 5.3.1 to 5.3.4, 5.5.4, 5.13.3, 5.13.5 | MUST | |
| 6.2.5 to 6.2.7, 6.4, 6.6.1, 6.6.2, 6.8.1, 6.8.2, 6.8.4 | MUST | |
| 9.1 to 9.10, 9.16 | MUST | 9.6.2 and 9.7.2 not built (R19) |
| 10.2, 10.3.1, 10.3.2, 10.3.4, 10.4, 10.5, 10.6.2, 10.9 (v1) | MUST | |
| 10.3.3, 10.3.5, 10.9 (other effects) | SHOULD | |

Required tests: the worked examples of Spec 9.17.

## Public API outline

`Player`, `PlayerInput`, `PlayerTickContext`, `PlayerEvent`, `Body`,
`BodyParams`, `TravelOutcome`, `Pose`, `GameMode`, `Abilities`,
`FoodData`, `FoodPulse`, `Experience`, `ExperienceError`,
`SleepState`, `SleepRefusal`,
`RespawnPoint`, `RespawnOutcome`, `ActiveEffects`, `EffectInstance`,
`EffectPulse`, `DamageWindow`, `HurtOutcome`, `MeleeHit`,
`MiningState`, `ItemUseState`, `EntityTarget`, `Perspective`, `Guard`,
`GuardCue`.

From R580, the pop of a totem (`src/totem/`): `Player::take_popped` tells
the hand of a totem that was spent, and the module holds the animations of
a pop as data and pure functions, for haiku_game and haiku_render alike.
`TotemAnimation` has every field of the file of an animation, whose format
is that of the owner's mod, and `TotemAnimation::track_at` picks one of its
clips by weight; `TotemLibrary` puts those of the packs in the order of
their turns, and `check_tracks` takes out the clips that do not load;
`TotemPlay` is one pop on the clock of the game, and says what it asks of
the sounds (`TotemCue`) and which pictures to draw (`TotemView`); a view
gives the number of the picture and where it goes (`TotemPose`).
`TotemKeyframe` and `TotemFlight` are the two motions.

From R597 (suspicious stew document, section 9): an effect that runs out
leaves its icon for 100 ticks. `ActiveEffects` keeps it beside the effects,
in ticks and not in the save, and `Player::shown_effects` lists what the
corner of the screen and the inventory show, in the order of the icons.
`EffectInstance::is_spent` tells the ones that have ended. Nothing else
reads them: they are no effects. A Milk Bucket is drunk like a potion: it
removes every effect with its icon and leaves a Bucket (L2692).

From R695 a use of a shut gate before a challenge room (`TallyGate`) is
`PlayerEvent::TallyTouched`, when both hands are empty. With anything in a
hand the gate takes no use, and the item does its work.

From R618 (docs/aether_design.md, 7) a player keeps his `Homes`: each bed
and each anchor that he made his respawn point, with the day of its last
use, at most 64. `Player::settle` sets both, and a death still goes by
`Player::respawn` alone. `waking_spot` says where he stands when a dream has
led him back to one: it never sets him into lava, fire or anything that
pricks, and asks an anchor for no charge. `Player::dreaming` and the homes
stand behind the tag 0xD1 at the end of the record, and only when they say
something new. `Player::sheltered` keeps harm away on the way home and until
his eyes are open there. He picks up nothing meanwhile, and no creature
notices him.

From R650 the shield has a state beside its use (`src/guard.rs`), which is
not saved. `Player::take_blow` is `hurt` for a blow whose weapon may disable
shields: an axe, by `ToolKind::disables_shield`. It puts a cooldown of 100
ticks on every shield. `Player::cooldown_share` is what is left of it, and of
those of the Ender Pearl and the Wind Charge, for the veils over the icons.
The attack button keeps the shield down, and for 3 ticks more. `Guard::share`
and `Guard::jolt` are for the pictures, and `Player::take_guard_cue` for the
sounds.

From R676 `Player::collect_orb` takes in the points of an orb: they mend one
damaged item with Mending, drawn at random from the two hands and the armour
slots, and only the rest goes to `Experience`. From R678 Haste raises the
mining speed (`ActiveEffects::haste`) and the attack speed. Everything that
asks for the rest between two attacks asks `Player::attack_delay`.

From R693 there is the Super Ender Pearl, which cannot leave its player.
`Player::has_super_pearl` says whether he has it, on the cursor of an open
screen too. The drop key, a death under any rule, a pedestal and a block that
is picked in Creative leave it with him. From R694 both hands throw an ender
pearl; the super one is not used up, and the two share the pause of 20 ticks.
In the record it stands behind the tag 0xD2 at the end, wherever it lies, so
that an older version refuses the file and does not lose the pearl.

From R640 (docs/dragon_design.md, 8 and 11.3) `Player::spared` keeps all harm
away but that of the kill command, the void's too, from the hit that ends the
dragon to the landing. A blow of his own does not end it. `Player::revive` is
the part of a respawn before the place is looked for; `respawn` calls it.

From R626 a body falls by the share of gravity that its dimension leaves
(`DimensionType::pull` of haiku_core): on foot, in the air, in water and in
lava (`Body::travel`) and on wings (`Player::glide`). `BodyParams::gravity`
stays 0.08 everywhere, in the save too. In the End, with a share of 0.8:

- A jump rises 1.495 blocks instead of 1.252, still less than the 1.5 of a
  fence, a wall or a rail. From a carpet beside one, or with Jump Boost, a
  player gets over it.
- The fastest fall is 3.136 blocks a tick instead of 3.92, since it is the
  pull times 0.98 / 0.02. A glider with a level look sinks 0.12 instead of
  0.15. Slow Falling limits the pull of a glider to 0.01 as before.
- No fall hurts (`ruled_out`), nor does the arrival of an ender pearl, which
  counts as a fall (L3843). A landing that would have hurt is still told by
  `PlayerEvent::Fell`, so it is heard (APPROX). With the game rule
  `fall_damage` off it is silent there, as it is everywhere. A crash of a
  glider into a wall and the void hurt as before.

In the dream (`DimensionType::dream`, docs/aether_design.md, 6.2; R616)
nothing hurts the player but the kill command, so nothing pushes him and
nothing wears his armour (`ruled_out`). He breathes under water, and what a
tick costs him in food is given back at its end. Every bed asks for a sleep
(`PlayerEvent::SleepRequested`), the warded one too, and none explodes; the
session decides what comes of it. A Respawn Anchor takes glowstone and no
other use.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.

# haiku_audio

Status: sound bank done (R378); playback done (R379), the default
output device and the silent handle; the game's five sound events
done (R380), in `crates/game/src/sound_event.rs`; stereo output and
positioned sounds done (R381), in `src/listener.rs`; the ambient,
hurt, and death voices of the twelve v1 creatures done (R383), in
`src/mob_voice.rs`; three seamless ambient loops and their choice
done (R384), in `src/ambient_choice.rs`; footsteps wired to walking
done (R385): the block kind map in `src/block_sound_map.rs`, and the
game's walk in `crates/game/src/footsteps.rs`; the mob voices played
at each creature done (R386): hurt, death, and an ambient voice on an
APPROX timer, in `crates/game/src/sound_event.rs` and the session;
the ambient loops played and faded with the surroundings done (R387),
in `src/ambient_track.rs` and `src/device_output.rs`, with the
surroundings read in `crates/game/src/ambient.rs`.
Contract: `docs/architecture.md` rows R378 to R387.

## Purpose

A procedural sound bank, and the handle that plays it. Every sound is
generated in code as mono PCM at 44,100 Hz from sine, square, and noise
waves, shaped by an attack and a decay envelope and faded to silence at
the end. The generator is a pure function, so it needs no sound device.
`SoundBank` renders each `Sound` once and keeps the buffer. No audio
file is read or added to the repository.

## Playback (R379)

`Audio` is the one type the game holds. It has two variants:

- `Audio::Device`: the default output device, opened once by
  `Audio::open_default` in two channels (R381). The bank is rendered at
  open. Each `play` and `play_at` mixes the sound into the rodio mixer,
  so sounds overlap.
- `Audio::Silent`: from `Audio::silent`. It accepts every `Sound` and
  plays nothing. The window builds it with `--no-audio`.

`Audio::open_with` takes the opener as a parameter, so a test can make
the open fail without a device. Opening never falls back to the silent
handle: without a device and without `--no-audio`, the app returns
`AppError::Audio`, which the binary prints before it exits with
status 1. The message names the `--no-audio` flag.

The crate uses rodio 0.23.0 with `default-features = false` and
`features = ["playback"]`, so no decoder is built in. On Linux the
ALSA backend needs the ALSA development package (`alsa-sys` finds it
with pkg-config, for example `libasound2-dev` on Debian and Ubuntu).
The build scripts of this crate and of `haiku_craft` pass the directory
that pkg-config reports for ALSA to the linker as an rpath, so the
binaries find `libasound.so.2` at run time from that directory, without
`LD_LIBRARY_PATH`. Test binaries that link the device layer need the
same library at run time.

## Game events (R380)

The game plays five events through the handle. The session holds an
`Rc<Audio>` that the app opened, and `SoundEvent` (in `haiku_game`)
maps each event to its `Sound`:

| Event | Source | Sound |
|---|---|---|
| The player breaks a block | `PlayerEvent::BlockBroken` | `BlockBreak` |
| The player places a block from the held item | `PlayerEvent::BlockPlaced` | `BlockPlace` |
| A hit passes the invulnerability window | `Player::take_landed_hit`, once per tick | `Hurt` |
| The player takes an item stack | `EntityEvent::ItemPickedUp` | `ItemPickup` |
| The player collects an experience orb | `EntityEvent::ExperiencePickedUp` | `ExperiencePickup` |

The two block events play at the centre of their block through
`Audio::play_at` (R381). The three other events are the player's own
and play centred through `Audio::play`. A shield block does not play
`Hurt`, since the spec's shield sound is not built (L2547).

## Spatial playback (R381)

`Audio::play` is the centred, full-volume call: the sound goes to both
channels at level 1 (L6263, non-attenuating). `Audio::play_at(sound,
source, &listener)` places a sound. `Listener::new(position, yaw)` takes
the player's eye and yaw, with the camera's convention: yaw 0 faces +Z,
and the listener's right is its forward direction crossed with up. The
session builds the listener from `Player::eye_pos` and `body.yaw`
(`crates/game/src/session.rs`, `play_at`). The listener is passed with
each call, so the handle holds no position and the silent handle needs
none.

- Pan: the horizontal offset from the listener is projected on the
  listener's right, giving a pan from -1 (left) to +1 (right). The
  channels take the equal-power law: the angle `(pan + 1) * pi / 4`
  gives a left level of its cosine and a right level of its sine
  (APPROX; the spec gives no pan law, L6263). A source ahead or behind
  pans centre at about 0.707 in each channel. A source with no
  horizontal offset, above or below, is centred.
- Attenuation: the level is `1 - d / 16` for a distance `d` in blocks
  (APPROX), linear to zero at 16 blocks (L6263 names a linear fall-off
  and an audible range, and L6358 says the range was not confirmed).
  A source at or beyond 16 blocks plays nothing.
- The distance is the full three-dimensional distance; the pan uses only
  the horizontal part.
- The level of a source at zero distance straight ahead is 0.707, three
  decibels under `play`, which is the cost of the equal-power centre.

Gaps (R381): the directional audio setting that is on, which uses
head-related transfer function audio (L5753, L6259), is not built; there
is no front and back cue, no interaural delay, and no vertical pan. The
audible range is one value for all sounds, since the bank has no
per-sound volume to scale it by (L6263 says a larger volume carries
farther). The listener is the player's eye, not the third-person camera.
The mob voices are played through `play_at` at the creature's feet
(R386). The other creature sounds (the extra sets of L6270 and L6271)
are not built.

## Sound events

The spec names sounds by subtitle only (L5960), so each `Sound` stands
for one subtitle group. The variants and their spec lines are in
`src/sound.rs`; their recipes are in `src/recipe_table.rs`.

| Group | Sounds |
|---|---|
| Player and creature | Hurt, Death, BigFall, SmallFall, Splash, Explode, ExtinguishFire, Eat, Burp |
| Items and experience | ItemPickup, ItemBreak, ExperiencePickup, LevelUp, Teleport |
| Attacks | AttackWeak, AttackStrong, AttackCritical, AttackSweep, AttackKnockback, AttackNoDamage |
| Blocks | BlockPlace, BlockBreak, BlockStep, BlockHit, BlockFall |
| Machines and redstone | ChestOpen, ChestClose, Door, Click, PistonMove, AnvilLand, Fizz, ShieldBreak |
| Fluids and portals | BubblePop, PortalTravel |
| Weather and ambience | Thunder, LightningImpact, CaveMood |
| Mob voices (R383) | Pig, Cow, Sheep, Chicken, Zombie, Skeleton, Creeper, Spider, Villager, Wolf, Cat, Horse: each `<Mob>Ambient`, `<Mob>Hurt`, `<Mob>Death` (36) |
| Ambient loops (R384) | RainLoop, WindLoop, CaveDrone |

`MobVoice::of(kind)` maps a `haiku_content::MobKind` to its three
sounds (R383). The mob voices are the last 36 sounds of `Sound::ALL`,
in `MobKind::ALL` order. The spec gives each creature the three sounds
(L6269), with no interval, file, pitch, or timbre.

Mob voices in play (R386): a blow that dealt health plays the hurt
voice, a killing blow plays the death voice instead, and a living
mob's ambient timer plays its ambient voice every 90 ticks (APPROX; the
spec gives no creature interval). Each plays at the mob's feet through
`play_at`, from the event the mob raises in `crates/mobs`. The timer is
not saved, so a loaded mob starts a fresh interval.

## Ambient loops (R384)

Three loops are seamless: the last sample flows into the first, since
every tone has a whole number of cycles in the 4 second loop and noise
is averaged over a window that wraps round it (`src/loop_synth.rs`,
recipes in `src/loop_table.rs`). `Sound::is_loop` tells a loop from a
one-shot, and the R378 one-shot rules do not apply to a loop.

`AmbientChoice::choose(Surroundings)` picks the loop and its level:

- Sky light 0 and depth above 0: `CaveDrone`, at a level that grows
  from 0.3 to 1 over 64 blocks of depth (APPROX).
- Sky light above 0, rain above 0, and not a desert: `RainLoop`, at
  the rain level times sky light over 15 (APPROX; rain under a roof is
  quieter, L6350).
- Sky light above 0, a desert, and depth 0 or less: `WindLoop`, at 0.6
  times sky light over 15 (APPROX).
- Otherwise silent.

`LoopFader` moves each loop's gain toward the choice by at most 1/40
per tick, so a loop fades in or out over 40 ticks (L6339). `fade_toward`
is the rule for one gain.

Gaps (R384): the underwater water loop (L6342) and the Nether biome
loops (L6339) are not built, since the choice takes no submersion or
Nether input. The additions (L6340) and the dry grass and sand ambience
(L6344) are not built. The mood counter and its 6000 tick delay
(L6341) are not built, so the one-shot `CaveMood` is never chosen, and
`CaveDrone` stands in for it as a continuous loop. Thunder enters no
loop rule: a strike is a one-shot (L6350). Block light is not an input,
so a lit cave is still a cave. The game plays the loops (R387), below.

## Ambient playback (R387)

`Audio::set_ambient(Surroundings)` is called once a tick by the session,
with the surroundings of the player's cell (`crates/game/src/ambient.rs`:
the biome, the depth below the motion-blocking surface, the cell's sky
light, and the rain where it rains). The silent handle accepts the call
and plays nothing; `Audio::ambient_loops` returns the number of loops
playing (0 for the silent handle).

`AmbientTrack` (`src/ambient_track.rs`, no rodio types) runs the choice
and the fader each tick and returns `LoopCommand`s (`src/loop_command.rs`):
`Start` a loop the choice newly picks, `Gain` for each playing loop, and
`Stop` a loop whose gain has faded to 0. `DeviceOutput` applies them. A
loop is one rodio `Player` with the loop buffer repeated, built once when
it starts; a tick only sets its volume. Dropping a player stops its loop.

Rules: a loop plays until the choice replaces it, and the old loop fades
out over 40 ticks while the new one fades in (L6339). A loop picked again
while it fades out keeps playing and rises from its gain (a choice). A
loop starts from its first sample (APPROX). The loops are centred at full
level in both channels, through the non-attenuating path of `Audio::play`
(L6263; the spec says some ambient loops are non-attenuating, not which).
The game ticks the session only when it is not paused, so a paused game
holds the loop at its gain.

Gaps (R387): the spec defines its only loop rule for the five Nether
biomes (L6339), so the three Overworld loops are our R384 choice. The
choice has no dimension input, so the cave drone plays in any enclosed
cell, the Nether and the End included (the Nether biome moods, L6341,
are not built). Snow has no
loop, since the spec names only the rain sound (L6350). The category and
master volumes (L6259) are not applied. An unloaded chunk at the player's
cell keeps the loops as they are that tick (APPROX).

## Spec sections covered

| Sections | Label | What is here |
|---|---|---|
| 13.7.3 | DEFER lifted (R378), subset | the 38 one-shot `Sound` variants above, one per subtitle group |
| 13.7.6, 13.7.7 | DEFER lifted (R384), three loops | `RainLoop`, `WindLoop`, `CaveDrone`, the choice, and the 40 tick fade (APPROX where noted) |
| 13.7.6 (L6339), 13.7.2 (L6263) | DEFER lifted (R387), loops played | `Audio::set_ambient` once a tick, the old loop fades out as the new one fades in over 40 ticks; the loops are centred and non-attenuating (APPROX where noted) |
| 13.7.4 | DEFER lifted (R378), generic only | block place, break, step (volume 0.15), hit, fall |
| 13.7.4 (L6297 to L6299) | DEFER lifted (R385), plain walking steps | one step per block of walked distance (APPROX stride), at the feet, heard from the eye; the group comes from `BlockSound::of_kind`, a map we chose (APPROX); sprint steps at the walking stride (a choice); pitch not applied (a gap) |
| 9.7.2 | MUST (sound part, R378) | `LevelUp` at peak 0.75 (L4078) |
| 13.7.7 | DEFER lifted (R378), one-shot only | `Thunder`, `LightningImpact` as one-shot buffers |
| 12.9.2, 13.7.1 | DEFER lifted (R379), default device only | the default output device opens once; no picker, no volume |
| 13.7.3, 13.7.4, 9.1.3 | DEFER lifted (R380), five events | `BlockBreak`, `BlockPlace`, `Hurt`, `ItemPickup`, `ExperiencePickup` |
| 13.7.2, 12.9.2 | DEFER lifted (R381), world-positioned, stereo | `Audio::play_at` with a `Listener`: equal-power pan and linear fall-off to 16 blocks (APPROX); the default `play` stays centred |
| 13.7.3 (L6269 to L6271) | DEFER lifted (R383), twelve creatures | 36 generated mob voices (ambient, hurt, death) with a per-mob pitch and timbre (APPROX); no interval, no category volume, no extra sounds (eat, milk, egg, and so on) |
| 13.7.3 (L6269), 9.1.3 (L3942) | DEFER lifted (R386), voices in play | hurt on a blow that dealt health, death on a killing blow, ambient every 90 ticks (APPROX); each at the mob's feet through `play_at` |

## APPROX values

Every duration, attack, decay, frequency, and gain is APPROX, since
the spec gives none (L5960). The same holds for the sample rate and
the noise filter. The peak is APPROX (0.8, our headroom) except where
the spec gives a volume: 0.15 for footsteps (L6299), 0.3 for the anvil
sound type (L6295), 0.5 for the first bubble pop (L5576), and 0.75 for
the level-up sound (L4078).

- Sample rate: 44,100 Hz (APPROX; the spec names none).
- Envelope: a linear attack, then an exponential decay with a time
  constant, then a 10 ms linear fade to exact silence (APPROX).
- Noise: white noise through a one-pole low-pass whose cutoff sweeps
  with the layer frequency (APPROX; the spec names no noise filter).
- Normalisation: each buffer is scaled so its largest sample equals
  its peak, then faded. Every sample is inside [-1, 1].
- Noise seeds: each sound and voice takes its own `Rng` stream from a
  domain tag, so generation is repeatable.
- Channel count: the bank is mono, and the device output is stereo
  (two channels, R381; L6259 names classic stereo for the off setting).
- Sink drop message: turned off (APPROX; our choice, so quitting prints
  nothing from rodio).

## Not built (gaps)

- Looping sounds: underwater loop (L6342), Nether additions (L6340),
  portal swirl (L145), lava, fire, water, and campfire ambience
  (L1910, L6278, L6345). The rain, wind, and cave loops are built
  and played (R384, R387); the rest of these are not.
- Music: ambient and creative music tracks (L91).
- Material variants: the 131 block sound types (L6295) share the
  generic place, break, step, hit, and fall sounds.
- Other block sounds: doors other than the wooden door, trapdoors,
  gates, barrels, dispensers, vaults, trial spawners, shelves, bells,
  sculk, sniffer, and the rest of L6276 to L6281.
- Creature sounds: the extra sets of L6270 and L6271 (eat, milk, egg,
  and so on) are not built. The ambient, hurt, and death voices are
  played (R386), but with no random phase between mobs of one kind,
  no limit on simultaneous voices (L6358), and no category volume.
  Fire and drowning hurts use the generic hurt voice, not the spec's
  own hurt sets (L6272).
- Items: drink and milk (L6271), crossbow (L2607, L6285), spear and
  lunge (L4868), mace (L2532), trident (L6285), goat horn (L2735), note
  block and instruments (L6354), jukebox discs (L6354), and the other
  item sets of L6285.
- Walking: the walking gaps are listed below, under the game events.
- Output device: only the default device opens, once at start. The
  device picker (L5751, L6259) and the reaction when the device
  disappears or the default changes (L6259) are not built; a lost
  device is not reopened.
- Volume: the master volume and the ten category sliders (L5750,
  L6247 to L6258). The default is 100% (L5750), and no volume is
  applied yet.
- Playback: pitch clamp 0.5 to 2.0 (L6259), captions (L5752), the
  level-up scale (L4078), the bubble-pop rise (L5576), and the shield's
  block sound pitch 0.8 to 1.2 (L2547, mapped to `BlockHit`, which is not
  wired yet). Attenuation and panning are built (R381); the directional
  audio setting that is on (HRTF, L5753, L6259) is not.
- Walking gaps (R385): the muffled, combination, and inside-block steps
  (L6300 to L6302), the crystal chime (L6303), the swimming sounds and
  splash (L6304), the camel sand steps (L6305), the climbing interval
  (L6306), and the sculk vibrations of the steps (L6298). The group's
  pitch is recorded but not applied to the sound (R382).
- Game events not wired (R380): the mining
  hit (`BlockHit`), the player's death (L6271), eating and drinking,
  attacks, arrow hits, and the other creature and block sounds of the
  list above. Bucket fills and empties and the other item sounds are
  gaps too. Arrow pickups and hopper pickups play no
  sound: the spec names none for them (L6272). Explosion breaks play no
  sound: a player's break only is wired. The note block (session.rs
  R305), the piston, the click, the dispenser, the tripwire, and the
  note sounds keep their gap comments.

## Tests

All in `src/`, named `r378_...`, `r379_...`, `r381_...`, or `r385_...`.
R387: the track's rules in `src/ambient_track.rs` (`r387_...`, no device
needed), and the silent handle's loops in `src/audio.rs`; the surroundings
of a cell in `crates/game/src/ambient.rs` (`r387_...`).
R386: the mob event mapping and its distinct voices in
`crates/game/src/sound_event.rs`, the ambient timer in
`crates/mobs/src/ambient_timer.rs`, and the store's hurt, death, and
ambient events in `crates/mobs/src/entity_store.rs` (`r386_...`).
R385: the block kind map, which names every kind (no wildcard over the
kind itself), in `block_sound_map.rs`; the footstep gain in `gains.rs` and `audio.rs`;
and the walk plan and its three tests in `crates/game/src/footsteps.rs`
(`r385_...`, with the body's `ground_kind` in `crates/player/src/body.rs`).
R381: the pan, the fall-off, and the range in `listener.rs`, the interleaving
and the levels in `gains.rs`, the stereo channel count in
`device_output.rs`, and the silent handle's positions in `audio.rs`.
R378: the sound count
and order (`sound.rs`), the sample length, the start from silence, the
peak, the release, and the envelope (`synth.rs`), the table rules
(`recipe_table.rs`), and the bank tests (`sound_bank.rs`): non-empty,
every sample in [-1, 1], the same samples on each call, each sound ends
in silence, and one cached buffer per sound. R379: the error text
(`audio_error.rs`); the missing-device reason, the channel count, and
the sample rate (`device_output.rs`); and the handle (`audio.rs`): the
silent handle accepts every sound and is silent, an injected open
failure is returned as it is, and the opener runs exactly once. R380:
the handle's `Debug` names its variant (`audio.rs`), and the event
mapping is tested in `crates/game/src/sound_event.rs` (`r380_...`). No
test needs a sound device: the device path is covered only through its
error mapping and the injected opener.

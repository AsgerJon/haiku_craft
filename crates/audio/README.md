# haiku_audio

Status: footsteps done (R385, R452), with the footstep clips of
`textures/sounds`, decoded when the device opens; the default output
device and the silent handle done (R379); stereo output and positioned
sounds done (R381); block sounds and sound effects done from the same
folder (R523). Contract: `docs/architecture.md` rows R379, R381, R385,
R452, R461, R523, and R524.

## Purpose

The sound output of the window. Every sound is an Ogg clip of the sound
folder (`textures/sounds`), played through the default output device in
stereo: the footsteps of a walk, the sounds of blocks that are broken,
placed, or struck, and a set of effects (R523).

No sound is generated in code. The synthesized sound bank, its loops,
the mob voices, and the ambient choice of earlier rounds are removed
(R461), with the game events that played them.

## Playback (R379)

`Audio` is the one type the game holds. It has two variants:

- `Audio::Device`: the default output device, opened once by
  `Audio::open_default(steps)` in two channels (R381). The footstep clips
  of the folder `steps` load first (R452), so a missing folder fails
  before the device is touched. Each `play_footstep_at` mixes its clip
  into the rodio mixer, so footsteps overlap.
- `Audio::Silent`: from `Audio::silent`. It accepts every footstep and
  plays nothing. The window builds it with `--no-audio`.

`Audio::open_with` takes the opener as a parameter, so a test can make
the open fail without a device. Opening never falls back to the silent
handle: without a device and without `--no-audio`, the app returns
`AppError::Audio`, which the binary prints before it exits with
status 1. The message names the `--no-audio` flag.

The crate uses rodio 0.23.0 with `default-features = false` and
`features = ["playback", "vorbis"]`. The vorbis decoder reads the
footstep clips. On Linux the ALSA backend needs the ALSA development
package (`alsa-sys` finds it with pkg-config, for example
`libasound2-dev` on Debian and Ubuntu). The build scripts of this crate
and of `haiku_craft` pass the directory that pkg-config reports for ALSA
to the linker as an rpath, so the binaries find `libasound.so.2` at run
time from that directory, without `LD_LIBRARY_PATH`. Test binaries that
link the device layer need the same library at run time.

## Block sounds and effects (R523)

No sound is generated in code (R461). Every sound is an Ogg clip of the
sound folder. `SoundBank` finds the clip files of each sound when the
device opens and decodes a clip the first time it plays.

Block sounds, through `Audio::play_block_at`:

| Event | Source | Sound |
|---|---|---|
| The player breaks a block | `PlayerEvent::BlockBroken` | the break of the block's group |
| The player places a block | `PlayerEvent::BlockPlaced` | the place of the block's group |
| A block is struck while mined | every 4th tick of progress | the hit of the block's group |

Which clip files a sound has, and the volume and range of each file,
come from the owner's sound table, `textures/sounds/sound_volumes.json`,
by the name of the sound's event (R524). A block group plays the events
`block.<group>.break`, `.place`, and `.hit`; a group with no event of
that name for an action plays that of the classic material of its
footstep family (stone, wood, grass, gravel, sand, snow, or wool). The
volumes are those of the owner's sound volume spec in the same folder:
`(V + 1) / 2` for a break and a place and `(V + 1) / 8` for a mining
hit, with the group's volume `V`; the gain at the source is the play
volume times the file volume, held to 1; a play volume above 1 carries
farther, 16 blocks times the volume.

Effects, through `Audio::play_sound_at` (`Sound`):

| Event | Sound | Sound event and play volume |
|---|---|---|
| A bite, every 4th tick of a meal | `Eat` | `entity.generic.eat`, 1.0 |
| The end of a meal | `Burp` | `entity.player.burp`, 0.5 |
| A gulp, every 4th tick of a drink | `Drink` | `entity.generic.drink`, 1.0 |
| The player's health dropped | `Hurt` | `entity.player.hurt`, 1.0 |
| An item stack is picked up | `Pop` | `entity.item.pickup`, 0.2 |
| An explosion | `Explode` | `entity.generic.explode`, 4.0 |
| TNT is primed | `Fuse` | `entity.tnt.primed`, 1.0 |
| An arrow is shot | `Bow` | `entity.arrow.shoot`, 1.0 |

Later sounds: `ItemBreak` (R560), `PotionBreak` (R548) and `Bell`
(R576), each appended to `Sound::ALL`.

Not built yet: the sounds of mobs, doors, chests, and other block
entities, the fall sounds, experience orbs and the level up, water,
fire, the interface clicks, ambient sounds, and music.

## Footsteps (R382, R385, R452)

`footsteps_for_walk` plans the steps of a walk: one step for each
stride of walked distance (APPROX, one block), with the group's gain and
pitch (L6299). `BlockSound` is the group of a block kind, and
`block_sound_map.rs` maps every kind to its group (APPROX, R385). The
family of a group (`StepSet`) names the folders of its clips.

`StepPack` holds a walk pool and a run pool for each family. A step
picks its clip by the splitmix64 mix of its step number, modulo the pool
size, and never repeats the clip it played last in that pool (APPROX).
A sprint plays a run clip where the family has any, and a walk clip
otherwise (APPROX: the spec gives no sprint sound). A clip is mono at
`SAMPLE_RATE_HZ`, 44,100 Hz (APPROX), and the pitch is read at the
group's pitch, clamped to 0.5 to 2.0 (L6259).

`Audio::play_footstep_at(step, source, &listener)` places a step. The
game plans the steps of a walk in `crates/game/src/footsteps.rs`, and
`Session::play_footsteps` plays them at the player's feet, heard from
the eye.

## Spatial playback (R381)

`Listener::new(position, yaw)` takes the player's eye and yaw, with the
camera's convention: yaw 0 faces +Z, and the listener's right is its
forward direction crossed with up. The session builds the listener from
`Player::eye_pos` and `body.yaw`, and passes it with each call, so the
handle holds no position and the silent handle needs none.

- Pan: the horizontal offset from the listener is projected on the
  listener's right, giving a pan from -1 (left) to +1 (right). The
  channels take the equal-power law: the angle `(pan + 1) * pi / 4`
  gives a left level of its cosine and a right level of its sine
  (APPROX; the spec gives no pan law, L6263). A source ahead or behind
  pans centre at about 0.707 in each channel. A source with no
  horizontal offset, above or below, is centred.
- Attenuation: the level is `1 - d / 16` for a distance `d` in blocks
  (APPROX), linear to zero at 16 blocks (L6263 names a linear fall-off
  and an audible range, and L6358 says the range was not confirmed). A
  source at or beyond 16 blocks plays nothing.
- The distance is the full three-dimensional distance; the pan uses only
  the horizontal part.

Gaps (R381): the directional audio setting that is on, which uses
head-related transfer function audio (L5753, L6259), is not built; there
is no front and back cue, no interaural delay, and no vertical pan. The
listener is the player's eye, not the third-person camera.

## APPROX values

Every duration, gain, and rate that the spec does not give is APPROX
(L5960). The clip rate is 44,100 Hz. The downmix to mono is the mean of
the channels, and the resampling is linear. The step stride is one
block (L6298, L6358). The footstep gain is 0.15 times the group's volume
(L6299), and the pitch is the group's (L6295).

## Not built (gaps)

- Block break, block place, and item pickup sounds: silent (R461). They
  wait for clips of their own. The spec gives the break and place a
  sound type each (L6281, L6295), but the sound folder holds no clip for
  them.
- Every other sound event of the spec: hurt, death, attacks, machines,
  weather, and the rest of L6269 to L6285. None is made (R461).
- Looping sounds and music (L91, L6339 to L6354). None is made (R461).
- Creature sounds and the mob voices (L6269 to L6271): none is made.
- Volume: the master volume and the category sliders (L5750, L6247 to
  L6258). The default is 100% (L5750), and no volume is applied.
- Output device: only the default device opens, once at start. The
  device picker (L5751, L6259) and the reaction when the device
  disappears or the default changes (L6259) are not built; a lost
  device is not reopened.
- The footstep families: the muffled, combination, and inside-block
  steps (L6300 to L6302), the crystal chime (L6303), the swimming sounds
  and splash (L6304), the camel sand steps (L6305), the climbing interval
  (L6306), and the sculk vibrations of the steps (L6298). The group's
  pitch is applied to the footstep clip (R452).
- The shield's block sound pitch 0.8 to 1.2 (L2547) is not applied.
- Captions (L5752) are not built.

## Tests

All in `src/`, named `r379_...`, `r380_...`, `r381_...`, `r382_...`,
`r385_...`, or `r452_...`.

- R379: the error text (`audio_error.rs`); the missing-device reason, the
  channel count, and the sample rate (`device_output.rs`); the silent
  handle, the injected open failure, and the opener that runs once
  (`audio.rs`).
- R380: the handle's `Debug` names its variant (`audio.rs`).
- R381: the pan, the fall-off, and the range in `listener.rs`, the
  interleaving and the levels in `gains.rs`, and the silent handle's
  positions in `audio.rs`.
- R382: the step sets and groups (`step_set.rs`, `block_sound.rs`), and
  the walk plan in `footstep.rs`.
- R385: the block kind map, which names every kind (no wildcard over the
  kind itself), in `block_sound_map.rs`; the footstep gain in `gains.rs`;
  the silent handle's footstep in `audio.rs`; and the walk plan and its
  tests in `crates/game/src/footsteps.rs`.
- R452: the footstep clips in `step_pack.rs` (the real folder found from
  the crate's manifest, a scratch folder for the errors, the clip names
  by kind and number, the no-repeat rule, the pitch and its clamp, and the
  resampling), the families and folder table in `step_set.rs`, and the
  gait and step in `footstep.rs`.

No test needs a sound device: the device path is covered only through
its error mapping and the injected opener.
